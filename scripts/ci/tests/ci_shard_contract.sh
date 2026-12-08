#!/usr/bin/env bash
# Fixture matrix for the per-event gate split (conveyor#1489, conveyor#1885).
#
# Three halves, all offline and read from the workflow at the head:
#   1. the `checks-shard` job condition selects a code pull request, skips docs-only,
#      generated-only and body-edit PRs, still selects push and workflow_dispatch, and now
#      EXPECTS `merge_group` to be false (the queue runs `checks-merge`); it must NOT wait on
#      `pr-contract` (#1910: a red contract once skipped the shards, so a DoD citing CI-produced
#      evidence deadlocked — PR #1909);
#   2. the `checks-merge` job condition selects a `merge_group` on a public repository and
#      nothing else;
#   3. the extracted `checks` aggregate refuses a pull-request run whose shards were skipped
#      without a docs-only/generated-only classification, passes the same run with the shards
#      successful, and on `merge_group` requires `checks-merge` success while allowing the
#      shards to be skipped.
#
# The live half of P1.1 is the delivering PR's own job list:
#   gh run view <run-id> --json jobs --jq '[.jobs[]|select(.name|startswith("checks-merge"))|.name]'
# The fixture also pins the step-level exemption on `checks-shard`: no `if:` inside that job may
# name `pull_request`, so the job cannot select and still run no tests.
# No network, no clock, no GitHub context.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WF=.github/workflows/ci-public.yml
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# ── extraction and the condition matrix (P1.1 / P3.1) ───────────────────────────────────────
# @verify=shard-contract.1
# @verify=shard-contract.3
# @verify=merge-gate.1
# @verify=merge-gate.2
# @verify=shard-no-deadlock.1
if python3 - "$WF" "$tmp" <<'PY'
import json
import re
import sys
from pathlib import Path


def fail(message: str) -> "NoReturn":
    print(f"FAIL: {message}")
    raise SystemExit(1)


workflow, outdir = Path(sys.argv[1]), Path(sys.argv[2])
lines = workflow.read_text(encoding="utf-8").splitlines()


def job_condition(job: str, *, require_if: bool = True) -> tuple[str | None, int]:
    """The job's `if:` expression and its end line, skipping the comment block above it.

    A missing or duplicated anchor is a failure: a test that cannot see its subject supports no
    answer.
    """
    starts = [i for i, line in enumerate(lines) if line.strip() == f"{job}:"]
    if len(starts) != 1:
        fail(f"expected one `{job}:` job, found {len(starts)}")
    condition = None
    for line in lines[starts[0] + 1 :]:
        stripped = line.strip()
        if stripped.startswith("#"):
            continue
        if stripped.startswith("if:"):
            match = re.search(r"\$\{\{\s*(.*?)\s*\}\}", line)
            if not match:
                fail(f"the {job} `if:` is not a GitHub expression")
            condition = match.group(1)
            break
        if stripped and not line.startswith("    "):
            break
    if condition is None and require_if:
        fail(f"the {job} job has no `if:`")
    job_end = next(
        (
            index
            for index in range(starts[0] + 1, len(lines))
            if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[index])
        ),
        len(lines),
    )
    return condition, job_end


shard_condition, shard_end = job_condition("checks-shard")
merge_condition, _merge_end = job_condition("checks-merge")

# No `if:` inside the shard job may re-introduce a pull_request exemption: a step that skips the
# suite on a PR would make the job's selection a lie. The job ends at the next two-space key.
shard_start = next(
    i for i, line in enumerate(lines) if line.strip() == "checks-shard:"
)
exemptions = [
    f"line {shard_start + 1 + offset}: {line.strip()}"
    for offset, line in enumerate(lines[shard_start:shard_end])
    if line.strip().startswith("if:") and "pull_request" in line
]
if exemptions:
    fail("a checks-shard `if:` still exempts pull_request: " + "; ".join(exemptions))

# The aggregate step, by its exact name, dedented by the block's own indentation.
names = [
    i
    for i, line in enumerate(lines)
    if line.strip() == "- name: the gates for this event passed"
]
if len(names) != 1:
    fail(f"expected one aggregate step, found {len(names)}")
runs = [
    i
    for i in range(names[0], min(names[0] + 20, len(lines)))
    if lines[i].strip() == "run: |"
]
if not runs:
    fail("the aggregate step has no `run: |` block")
block = []
for line in lines[runs[0] + 1 :]:
    if line.strip() and not line.startswith("          "):
        break
    block.append(line[10:] if len(line) >= 10 else "")
if not block:
    fail("the aggregate `run:` block is empty")
(outdir / "conditions.json").write_text(
    json.dumps(
        {"checks-shard": shard_condition, "checks-merge": merge_condition}
    ),
    encoding="utf-8",
)
(outdir / "aggregate.sh").write_text("\n".join(block) + "\n", encoding="utf-8")

# A token evaluator for the GitHub condition subset the workflow uses. No `eval`: the workflow
# is data, and an unknown token is a failure rather than a Python expression.
TOKEN = re.compile(r"\s*(?:(&&|\|\||==|!=|[()!])|'([^']*)'|([A-Za-z_][A-Za-z0-9_.\-]*))")


def tokens(text):
    pos = 0
    out = []
    while pos < len(text):
        match = TOKEN.match(text, pos)
        if not match:
            fail(f"unknown token at {pos}: {text[pos : pos + 20]!r}")
        op, string, ident = match.groups()
        if op is not None:
            out.append(("op", op))
        elif string is not None:
            out.append(("str", string))
        else:
            out.append(("id", ident))
        pos = match.end()
    return out


def evaluate(expr, case):
    stream = tokens(expr)
    index = 0

    def peek():
        return stream[index] if index < len(stream) else None

    def take():
        nonlocal index
        if index >= len(stream):
            fail("the condition ended early")
        index += 1
        return stream[index - 1]

    def value():
        kind, payload = peek() or (None, None)
        if kind == "op" and payload == "!":
            take()
            return not value()
        if kind == "op" and payload == "(":
            take()
            result = or_expr()
            if take() != ("op", ")"):
                fail("unbalanced parentheses")
            return result
        if kind == "str":
            take()
            return payload
        if kind == "id":
            take()
            if payload == "true":
                return True
            if payload == "false":
                return False
            # The workflow uses `always()` to keep a job runnable when an upstream need failed
            # or was skipped (#B3); the condition matrix models it as a constant true.
            if payload == "always":
                if take() != ("op", "(") or take() != ("op", ")"):
                    fail("always() must be called with no arguments")
                return True
            if payload not in case:
                fail(f"unknown identifier {payload!r}")
            return case[payload]
        fail(f"unexpected token {payload!r}")

    def compare():
        left = value()
        kind, payload = peek() or (None, None)
        if kind == "op" and payload in ("==", "!="):
            take()
            right = value()
            return (left == right) if payload == "==" else (left != right)
        return left

    def and_expr():
        left = compare()
        while peek() == ("op", "&&"):
            take()
            right = compare()
            left = bool(left) and bool(right)
        return left

    def or_expr():
        left = and_expr()
        while peek() == ("op", "||"):
            take()
            right = and_expr()
            left = bool(left) or bool(right)
        return left

    result = or_expr()
    if index != len(stream):
        fail(f"trailing tokens: {stream[index:]}")
    return bool(result)


CASES = [
    # job, name, private, docs_only, generated_only, edited_only, event, expected selection,
    # optional pr-contract result (default: success on a PR, skipped elsewhere)
    ("checks-shard", "a code pull request selects checks-shard", False, "false", "false", "false", "pull_request", True),
    # #1910: the shards no longer wait on the PR contract — a red contract must still run them.
    (
        "checks-shard",
        "a code pull request with a red pr-contract still selects checks-shard",
        False,
        "false",
        "false",
        "false",
        "pull_request",
        True,
        "failure",
    ),
    ("checks-shard", "a docs-only pull request skips checks-shard", False, "true", "false", "false", "pull_request", False),
    (
        "checks-shard",
        "a generated-only pull request skips checks-shard",
        False,
        "false",
        "true",
        "false",
        "pull_request",
        False,
    ),
    (
        "checks-shard",
        "a body edit skips checks-shard",
        False,
        "false",
        "false",
        "true",
        "pull_request",
        False,
    ),
    ("checks-shard", "a push still selects checks-shard", False, "false", "true", "false", "push", True),
    # #1885: the queue no longer runs the four shards; `checks-merge` replaces them there.
    ("checks-shard", "a merge_group skips checks-shard", False, "false", "false", "false", "merge_group", False),
    (
        "checks-shard",
        "a workflow_dispatch still selects checks-shard",
        False,
        "false",
        "false",
        "false",
        "workflow_dispatch",
        True,
    ),
    ("checks-shard", "a private repository selects nothing", True, "false", "false", "false", "pull_request", False),
    # #1885: the compile-once gate is the queue's alone.
    ("checks-merge", "a merge_group selects checks-merge", False, "false", "false", "false", "merge_group", True),
    ("checks-merge", "a pull request skips checks-merge", False, "false", "false", "false", "pull_request", False),
    ("checks-merge", "a push skips checks-merge", False, "false", "true", "false", "push", False),
    ("checks-merge", "a workflow_dispatch skips checks-merge", False, "false", "false", "false", "workflow_dispatch", False),
    ("checks-merge", "a private repository skips checks-merge", True, "false", "false", "false", "merge_group", False),
]
conditions = {"checks-shard": shard_condition, "checks-merge": merge_condition}
problems = 0
for job, name, private, docs, gen, edited, event, expected, *contract in CASES:
    case = {
        "github.event.repository.private": private,
        "needs.classify.result": "success",
        "needs.classify.outputs.docs_only": docs,
        "needs.classify.outputs.generated_only": gen,
        "needs.classify.outputs.edited_only": edited,
        "github.event_name": event,
        # The shard waits on the fast gates (#B3) — `lint` and `no-private-refs` only.
        # `pr-contract` is deliberately NOT a need (#1910, the PR #1909 deadlock), so a red
        # contract must leave the shard's selection alone. The value is still modelled, with the
        # per-event default, so the matrix would fail if the clause were ever re-added.
        "needs.pr-contract.result": contract[0] if contract else ("success" if event == "pull_request" else "skipped"),
        # #1893: the shards run from the archive `checks-build` produced, so they select only on
        # its success. On the queue both build and shards are skipped by design.
        "needs.checks-build.result": "skipped" if event == "merge_group" else "success",
        "needs.lint.result": "success",
        "needs.no-private-refs.result": "success",
    }
    actual = evaluate(conditions[job], case)
    if actual != expected:
        print(f"FAIL: {name}: expected {expected}, got {actual}")
        problems += 1
    else:
        print(f"ok: {name}")
if problems:
    raise SystemExit(1)
PY
then
  ok "the condition matrix: the PR/push select the shards, the queue selects the compile-once gate"
else
  bad "the condition matrix (P1.1/P3.1/merge-gate) -- see the FAIL lines above"
fi

# ── the aggregate matrix (P2.1) ─────────────────────────────────────────────────────────────
# @verify=shard-contract.2
# @verify=merge-gate.1
# @verify=merge-gate.2
# @verify=shard-no-deadlock.2
run_case() {
  local expected_rc=$1 name=$2 expect_text=$3
  shift 3
  local rc out
  set +e
  out=$(env "$@" bash "$tmp/aggregate.sh" 2>&1)
  rc=$?
  set -e
  if [ "$rc" -ne "$expected_rc" ]; then
    bad "$name: expected exit $expected_rc, got $rc: $out"
    return
  fi
  if [ -n "$expect_text" ] && [[ "$out" != *"$expect_text"* ]]; then
    bad "$name: expected the output to name '$expect_text': $out"
    return
  fi
  ok "$name"
}

BASE=(
  FAST_RESULT=success
  BUILD_RESULT=success
  SHARD_RESULT=skipped
  DOC_RESULT=success
  CHECKS_MERGE_RESULT=skipped
  RATCHET_RESULT=success
  GOVERNANCE_RESULT=success
  PR_CONTRACT_RESULT=success
  LEAN_RESULT=success
  EDITED_ONLY=false
  DOCS_ONLY=false
  GENERATED_ONLY=false
  EVENT_NAME=pull_request
  LINT_RESULT=success
  NO_PRIVATE_REFS_RESULT=success
)

run_case 1 "a PR whose shards were skipped is red" "checks-shard" "${BASE[@]}"
# The shard now waits on the fast gates (#B3), so a skip must name the upstream cause.
# @verify=ci-throughput.3
run_case 1 "a skipped shard names the failed fast gate" "lint=failure" \
  "${BASE[@]}" LINT_RESULT=failure
run_case 0 "a PR whose shards passed is green" "" "${BASE[@]}" SHARD_RESULT=success
run_case 0 "a docs-only PR still passes on the classify short-circuit" "" \
  "${BASE[@]}" DOCS_ONLY=true FAST_RESULT=skipped
run_case 0 "a generated-only PR still passes on the classify short-circuit" "" \
  "${BASE[@]}" GENERATED_ONLY=true FAST_RESULT=skipped
run_case 1 "a docs-only PR still fails a red ratchet" "evidence-ratchet" \
  "${BASE[@]}" DOCS_ONLY=true FAST_RESULT=skipped RATCHET_RESULT=failure
# #1885: the queue's verdict is `checks-merge`; the shards are skipped there by design.
run_case 0 "a merge_group with checks-merge successful is green" "merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  BUILD_RESULT=skipped DOC_RESULT=skipped
run_case 1 "a merge_group whose checks-merge was skipped is red" "checks-merge" \
  "${BASE[@]}" EVENT_NAME=merge_group PR_CONTRACT_RESULT=skipped
run_case 1 "a merge_group whose checks-merge failed is red" "checks-merge" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=failure PR_CONTRACT_RESULT=skipped
run_case 1 "a merge_group whose shards ran and failed is red" "checks-shard" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success SHARD_RESULT=failure PR_CONTRACT_RESULT=skipped
run_case 1 "a push whose shards were skipped is red" "checks-shard" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped
run_case 1 "a generated-only push whose shards were skipped is red" "checks-shard" \
  "${BASE[@]}" EVENT_NAME=push GENERATED_ONLY=true PR_CONTRACT_RESULT=skipped
run_case 1 "a failed fast gate is red" "checks-fast" \
  "${BASE[@]}" FAST_RESULT=failure
run_case 1 "a failed lean-model aggregate is red" "lean-model" \
  "${BASE[@]}" LEAN_RESULT=failure
run_case 0 "a body edit is green on the contract alone" "body edit" \
  "${BASE[@]}" EDITED_ONLY=true FAST_RESULT=skipped SHARD_RESULT=skipped \
  RATCHET_RESULT=skipped GOVERNANCE_RESULT=skipped LEAN_RESULT=skipped
run_case 1 "a body edit whose contract broke is red" "pr-contract" \
  "${BASE[@]}" EDITED_ONLY=true PR_CONTRACT_RESULT=failure FAST_RESULT=skipped \
  SHARD_RESULT=skipped RATCHET_RESULT=skipped GOVERNANCE_RESULT=skipped LEAN_RESULT=skipped
run_case 0 "a superseded need cancelled is not a verdict" "" \
  "${BASE[@]}" RATCHET_RESULT=cancelled FAST_RESULT=cancelled SHARD_RESULT=cancelled
# #1893: the archive build and the doctest job are part of the non-queue verdict.
run_case 1 "a PR whose archive build failed is red" "checks-build" \
  "${BASE[@]}" BUILD_RESULT=failure
run_case 1 "a PR whose archive build was skipped names the upstream gate" "checks-build" \
  "${BASE[@]}" BUILD_RESULT=skipped
run_case 1 "a PR whose doctest job failed is red" "checks-doc" \
  "${BASE[@]}" DOC_RESULT=failure
run_case 1 "a push whose doctest job was skipped is red" "checks-doc" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped DOC_RESULT=skipped

# ── the compile-once archive and the doctest job (#1893) ────────────────────────────────────
# @verify=shard8.1
# @verify=shard8.2
if python3 - "$WF" <<'PY'
import re
import sys
from pathlib import Path

lines = Path(sys.argv[1]).read_text(encoding="utf-8").splitlines()
problems = []


def job_block(name):
    starts = [i for i, line in enumerate(lines) if line.strip() == f"{name}:"]
    if len(starts) != 1:
        problems.append(f"expected one `{name}:` job, found {len(starts)}")
        return []
    end = next(
        (
            i
            for i in range(starts[0] + 1, len(lines))
            if re.match(r"^  (?:[A-Za-z0-9_-]+:\s*$|#)", lines[i])
        ),
        len(lines),
    )
    return lines[starts[0]:end]


build = job_block("checks-build")
shard = job_block("checks-shard")
doc = job_block("checks-doc")
if not build or not shard or not doc:
    print("FAIL: " + "; ".join(problems))
    raise SystemExit(1)


def has(block, needle, label):
    if not any(needle in line for line in block):
        problems.append(f"{label}: no line contains {needle!r}")


# shard8.1: one archive is built and eight shards consume it.
has(build, "nextest archive", "checks-build")
has(build, "uses: actions/upload-artifact@", "checks-build")
has(build, "retention-days: 1", "checks-build")
has(build, "runs-on: ubuntu-latest", "checks-build")
has(build, "timeout-minutes: 60", "checks-build")
has(shard, "uses: actions/download-artifact@", "checks-shard")
has(shard, "--archive-file", "checks-shard")
has(shard, "--workspace-remap", "checks-shard")
has(shard, "count:${SHARD}/8", "checks-shard")
has(shard, "shard: [1, 2, 3, 4, 5, 6, 7, 8]", "checks-shard")
# No shard compiles the workspace or runs doctests any more.
command_lines = [line for line in shard if not line.strip().startswith("#")]
for forbidden in ("cargo nextest archive", "nextest run --no-tests=fail --color never --locked", "cargo test --doc"):
    if any(forbidden in line for line in command_lines):
        problems.append(f"checks-shard still contains {forbidden!r}")

# shard8.2: doctests own a job and that job runs them.
has(doc, "cargo test --doc --locked", "checks-doc")
has(doc, "TEST_DATABASE_URL", "checks-doc")
has(doc, "REDIS_URL", "checks-doc")

# Both artifact actions are pinned by a full 40-hex SHA with a version comment.
for block, action in ((build, "upload-artifact"), (shard, "download-artifact")):
    pins = [line for line in block if f"uses: actions/{action}@" in line]
    if len(pins) != 1 or not re.search(r"@[0-9a-f]{40} # v\d", pins[0]):
        problems.append(f"{action} is not pinned by one full 40-hex SHA with a version comment: {pins}")

if problems:
    print("FAIL: " + "; ".join(problems))
    raise SystemExit(1)
print("ok: one archive, eight shards, and a separate doctest job")
PY
then
  ok "the archive is built once, eight shards consume it, doctests own a job (shard8.1/shard8.2)"
else
  bad "the compile-once archive / doctest job fixture (shard8.1/shard8.2) -- see the FAIL lines above"
fi

if [ "$fail" -ne 0 ]; then
  echo "ci_shard_contract: FAILED"
  exit 1
fi
echo "ci_shard_contract: passed"
