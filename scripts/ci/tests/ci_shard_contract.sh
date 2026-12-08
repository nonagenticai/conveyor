#!/usr/bin/env bash
# Fixture matrix for the PR/queue gate equivalence (conveyor#1489).
#
# Two halves, both offline and read from the workflow at the head:
#   1. the `checks-shard` job condition selects a code pull request, skips docs-only and
#      generated-only PRs, and still selects push and merge_group (P1.1/P3.1);
#   2. the extracted `checks` aggregate refuses a pull-request run whose shards were skipped
#      without a docs-only/generated-only classification, and passes the same run with the
#      shards successful (P2.1).
#
# The live half of P1.1 is the delivering PR's own job list:
#   gh run view <run-id> --json jobs --jq '[.jobs[]|select(.name|startswith("checks-shard"))|.name]'
# The fixture also pins the step-level exemption: no `if:` inside the `checks-shard` job may name
# `pull_request`, so the job cannot select and still run no tests.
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
if python3 - "$WF" "$tmp" <<'PY'
import re
import sys
from pathlib import Path


def fail(message: str) -> "NoReturn":
    print(f"FAIL: {message}")
    raise SystemExit(1)


workflow, outdir = Path(sys.argv[1]), Path(sys.argv[2])
lines = workflow.read_text(encoding="utf-8").splitlines()

# The checks-shard job's `if:`, skipping the comment block above it. A missing or duplicated
# anchor is a failure: a test that cannot see its subject supports no answer.
starts = [i for i, line in enumerate(lines) if line.strip() == "checks-shard:"]
if len(starts) != 1:
    fail(f"expected one `checks-shard:` job, found {len(starts)}")
condition = None
for line in lines[starts[0] + 1 :]:
    stripped = line.strip()
    if stripped.startswith("#"):
        continue
    if stripped.startswith("if:"):
        match = re.search(r"\$\{\{\s*(.*?)\s*\}\}", line)
        if not match:
            fail("the checks-shard `if:` is not a GitHub expression")
        condition = match.group(1)
        break
    if stripped and not line.startswith("    "):
        break
if condition is None:
    fail("the checks-shard job has no `if:`")

# No `if:` inside the job may re-introduce a pull_request exemption: a step that skips the
# suite on a PR would make the job's selection a lie. The job ends at the next two-space key.
job_end = next(
    (
        index
        for index in range(starts[0] + 1, len(lines))
        if re.match(r"^  [A-Za-z0-9_-]+:\s*$", lines[index])
    ),
    len(lines),
)
exemptions = [
    f"line {starts[0] + 1 + offset}: {line.strip()}"
    for offset, line in enumerate(lines[starts[0] : job_end])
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
(outdir / "condition").write_text(condition, encoding="utf-8")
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
    # name, private, docs_only, generated_only, edited_only, event, expected selection
    ("a code pull request selects checks-shard", False, "false", "false", "false", "pull_request", True),
    ("a docs-only pull request skips checks-shard", False, "true", "false", "false", "pull_request", False),
    (
        "a generated-only pull request skips checks-shard",
        False,
        "false",
        "true",
        "false",
        "pull_request",
        False,
    ),
    (
        "a body edit skips checks-shard",
        False,
        "false",
        "false",
        "true",
        "pull_request",
        False,
    ),
    ("a push still selects checks-shard", False, "false", "true", "false", "push", True),
    ("a merge_group still selects checks-shard", False, "false", "false", "false", "merge_group", True),
    (
        "a workflow_dispatch still selects checks-shard",
        False,
        "false",
        "false",
        "false",
        "workflow_dispatch",
        True,
    ),
    ("a private repository selects nothing", True, "false", "false", "false", "pull_request", False),
]
problems = 0
for name, private, docs, gen, edited, event, expected in CASES:
    case = {
        "github.event.repository.private": private,
        "needs.classify.result": "success",
        "needs.classify.outputs.docs_only": docs,
        "needs.classify.outputs.generated_only": gen,
        "needs.classify.outputs.edited_only": edited,
        "github.event_name": event,
        # The shard waits on the fast gates (#B3). pr-contract is pull_request-only, so off a
        # PR it is `skipped`, which the condition allows; lint and no-private-refs run on every
        # event the shard runs on.
        "needs.pr-contract.result": "success" if event == "pull_request" else "skipped",
        "needs.lint.result": "success",
        "needs.no-private-refs.result": "success",
    }
    actual = evaluate(condition, case)
    if actual != expected:
        print(f"FAIL: {name}: expected {expected}, got {actual}")
        problems += 1
    else:
        print(f"ok: {name}")
if problems:
    raise SystemExit(1)
PY
then
  ok "the condition matrix selects a code PR and skips docs/generated PRs"
else
  bad "the condition matrix (P1.1/P3.1) -- see the FAIL lines above"
fi

# ── the aggregate matrix (P2.1) ─────────────────────────────────────────────────────────────
# @verify=shard-contract.2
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
  SHARD_RESULT=skipped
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
run_case 0 "a merge_group with every shard successful is green" "" \
  "${BASE[@]}" EVENT_NAME=merge_group SHARD_RESULT=success PR_CONTRACT_RESULT=skipped
run_case 1 "a merge_group whose shards were skipped is red" "checks-shard" \
  "${BASE[@]}" EVENT_NAME=merge_group PR_CONTRACT_RESULT=skipped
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

if [ "$fail" -ne 0 ]; then
  echo "ci_shard_contract: FAILED"
  exit 1
fi
echo "ci_shard_contract: passed"
