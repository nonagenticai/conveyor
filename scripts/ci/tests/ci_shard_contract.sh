#!/usr/bin/env bash
# Fixture matrix for the per-event gate split (conveyor#1489, conveyor#1885, conveyor#2635).
#
# Three halves, all offline and read from the workflow at the head:
#   1. the `checks-shard` job condition selects a code pull request, skips docs-only and
#      generated-only PRs, a generated-only merge_group and a push to main (#2635: the merge
#      queue already proved the four shards on the merged tree), and selects workflow_dispatch
#      and `merge_group` (#2575: the queue runs the same package-partitioned four shards); it
#      must NOT wait on `pr-contract` (#1910: a red contract once skipped the shards, so a DoD
#      citing CI-produced evidence deadlocked — PR #1909); checks-fast, policy, design-pack and
#      image still select a push (#2635), and service-image selects a push only when the publish
#      matrix is empty or the push is generated-only (#2938);
#   2. the `checks-merge` job condition selects a `merge_group` on a public repository and
#      nothing else, and the job is a thin aggregate over `checks-shard` (no compile);
#   3. the extracted `checks` aggregate refuses a pull-request run whose shards were skipped
#      without a docs-only/generated-only classification, accepts a skipped shard on push main
#      (the merge queue proved it), passes the same run with the shards successful, and on
#      `merge_group` requires `checks-merge` success while tolerating a shard skip only where
#      classify short-circuits. The extracted `checks-merge` aggregate reds unless checks-shard
#      succeeded (or the diff is generated-only).
#
# CI-COST.2 also executes shard_packages.py for every shard leg and proves its argv lines pass
# only that shard's packages and explicit test targets, and that an empty shard fails.
# CI-COST.4 pins the four-shard matrix and the queue aggregate that reds unless all succeed.
#
# The live half of P1.1 is the delivering PR's own job list:
#   gh run view <run-id> --json jobs --jq '[.jobs[]|select(.name|startswith("checks-merge"))|.name]'
# The fixture also pins the step-level exemption on `checks-shard`: no `if:` inside that job may
# name `pull_request`, so the job cannot select and still run no tests.
# No network, no clock, no GitHub context.
#
# @verify=CI-COST.2 — checks-shard builds and runs only shard S's package and test-target args,
#                     and a shard that selects no test fails rather than passes
# @verify=CI-COST.3 — a push to main skips checks-shard, the other push-main gates still run,
#                     and the checks aggregate is green when they pass
# @verify=CI-COST.4 — a merge_group runs the four checks-shard legs and checks-merge is red
#                     unless all four succeed
# @verify=ci-flow.push-proof.3 — a proven push main skips the proven gate jobs and checks names merge-verdict
# @verify=ci-flow.push-proof.4 — an unproven push keeps every gate and lean-model is never skipped
# @verify=ci-flow.push-proof.6 — a generated-only merge_group skip of checks-fast is accepted; otherwise it is required
# @verify=ci-flow.affected-shards.5 — full/global diffs keep four legs; affected diffs run only their
#                                      planned legs with the selection passed to shard_packages.py;
#                                      the plan marker names the expected set; mutation controls
#                                      dropping a planned leg, forcing affected on a global path or
#                                      ignoring a failed selection are refused
# @verify=ci-flow.early-format.2 — checks-early selects the static-gate events and skips the fast paths
# @verify=ci-flow.early-format.3 — a failed checks-early skips checks-shard and a generated-only diff still skips shards legitimately
# @verify=ci-flow.early-format.4 — checks-merge names a failed checks-early; a generated-only queue run with early skipped stays green
# @verify=ci-flow.early-format.5 — checks names a failed checks-early and tolerates its legitimate skip
# @verify=CI-LATENCY.5 — doctests run in checks-doc with Postgres/Redis; checks-shard has no doctest
#                         step; checks-merge and checks require it and accept its path-gated skip
# @verify=ci-flow.service-image-push.1 a push with a non-empty publish matrix skips service-image and keeps publish-service-images
# @verify=ci-flow.service-image-push.2 a push with an empty publish matrix keeps service-image
# @verify=ci-flow.service-image-push.3 the pull_request service_image_needed gate is preserved
# @verify=ci-flow.service-image-push.4 merge_group skips service-image at job level
# @verify=ci-followup.classify.2 — a readable owned single-package diff yields an affected plan with selected packages, not a silent full fallback
# @verify=ci-followup.classify.3 — an affected-selection failure is surfaced (warning + step summary) and still falls back to full defaults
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
workflow_text = workflow.read_text(encoding="utf-8")
lines = workflow_text.splitlines()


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
checks_doc_condition, checks_doc_end = job_condition("checks-doc")
merge_condition, _merge_end = job_condition("checks-merge")
checks_fast_condition, _ = job_condition("checks-fast")
checks_early_condition, _ = job_condition("checks-early")
policy_condition, _ = job_condition("policy")
design_precheck_condition, _ = job_condition("design-precheck")
design_pack_condition, _ = job_condition("design-pack")
secret_scan_condition, _ = job_condition("secret-scan")
no_private_refs_condition, _ = job_condition("no-private-refs")
lean_model_condition, _ = job_condition("lean-model")
image_condition, _ = job_condition("image")
service_image_condition, _ = job_condition("service-image")
publish_images_condition, _ = job_condition("publish-service-images")

# #2575: `checks-merge` is the queue's thin aggregate over the planned `checks-shard` jobs.
merge_start = next(
    i for i, line in enumerate(lines) if line.strip() == "checks-merge:"
)
merge_block = lines[merge_start:_merge_end]
merge_text = "\n".join(merge_block)
if "needs: [classify, policy, checks-shard, checks-doc, checks-early, shard-plan]" not in merge_text:
    fail("checks-merge does not depend on checks-shard, checks-early and shard-plan")
if "gate-affected.sh" in merge_text or "nextest" in merge_text or "cargo " in merge_text:
    fail("checks-merge still carries a compile/gate step; it must be a thin aggregate")

# #2805: classify emits the fail-closed plan, the scan marker job names the expected shard set,
# and the shard matrix comes from the plan instead of a literal [1, 2, 3, 4].
for needle, message in (
    ("shard_plan: ${{ steps.classify.outputs.shard_plan }}",
     "classify does not emit shard_plan"),
    ("shard_of: ${{ steps.classify.outputs.shard_of }}",
     "classify does not emit shard_of"),
    ("shard_matrix: ${{ steps.classify.outputs.shard_matrix }}",
     "classify does not emit shard_matrix"),
    ("shard_plan_matrix: ${{ steps.classify.outputs.shard_plan_matrix }}",
     "classify does not emit shard_plan_matrix"),
    ("shard_packages: ${{ steps.classify.outputs.shard_packages }}",
     "classify does not emit shard_packages"),
    ("name: shard-plan (${{ matrix.label }})",
     "the shard-plan marker job does not name the plan label"),
    ("matrix: ${{ fromJSON(needs.classify.outputs.shard_plan_matrix) }}",
     "the shard-plan marker job matrix is not from classify"),
    ('python3 scripts/ci/affected.py --fail-closed --range "$diff_range"',
     "classify does not run the fail-closed affected selection"),
    ("python3 scripts/ci/shard_packages.py --plan --github-output",
     "classify does not build the shard plan from the selection"),
    ('--packages "$selection"',
     "classify does not pass the selection into the shard plan"),
):
    if needle not in workflow_text:
        fail(message)

# No `if:` inside the shard job may re-introduce a pull_request exemption: a step that skips the
# suite on a PR would make the job's selection a lie. The job ends at the next two-space key.
shard_start = next(
    i for i, line in enumerate(lines) if line.strip() == "checks-shard:"
)
shard_text = "\n".join(lines[shard_start:shard_end])
if "matrix: ${{ fromJSON(needs.classify.outputs.shard_matrix) }}" not in shard_text:
    fail("checks-shard does not take its matrix from classify's shard plan")
if re.search(r"^\s+shard:\s*\[1,\s*2,\s*3,\s*4\]\s*$", shard_text, re.M):
    fail("checks-shard still hard-codes the four matrix shards")
# #2657: the shards wait on the fast precheck, never on the full design pack.
if "needs: [classify, policy, no-private-refs, design-precheck, checks-early, shard-plan]" not in shard_text:
    fail("checks-shard does not need design-precheck, checks-early and shard-plan")
if "(needs.checks-early.result == 'success' || needs.checks-early.result == 'skipped')" not in shard_condition:
    fail("checks-shard does not gate on checks-early success/skipped")
if "needs.shard-plan.result == 'success'" not in (shard_condition or ""):
    fail("checks-shard does not require the shard-plan marker job to succeed")
if "needs.design-pack.result" in shard_condition:
    fail("checks-shard still waits on the full design-pack")
exemptions = []
_shard_slice = lines[shard_start:shard_end]
for _offset, _line in enumerate(_shard_slice):
    if not (_line.strip().startswith("if:") and "pull_request" in _line):
        continue
    # The PR-scoped rust-cache restore/save step legitimately names the pull_request context
    # to keep same-repo PR saves in a PR-scoped key; it never skips the test suite.
    _ctx = "".join(_shard_slice[max(0, _offset - 3):_offset])
    if "rust-cache PR scope" in _ctx:
        continue
    exemptions.append(f"line {shard_start + 1 + _offset}: {_line.strip()}")
if exemptions:
    fail("a checks-shard `if:` still exempts pull_request: " + "; ".join(exemptions))

# CI-LATENCY.5: doctests live in their own checks-doc job, not inside checks-shard (shard 1).
doc_start = next(i for i, line in enumerate(lines) if line.strip() == "checks-doc:")
doc_text = "\n".join(lines[doc_start:checks_doc_end])
if "run: cargo test --doc --locked" not in doc_text:
    fail("checks-doc does not run the workspace doctests")
if "postgres:19" not in doc_text or "redis:8.10.1-alpine" not in doc_text:
    fail("checks-doc does not start Postgres 19 and Redis")
if "cargo test --doc" in shard_text:
    fail("checks-shard still carries a doctest step")
if not re.search(r"needs: \[[^\]]*checks-doc", "\n".join(lines[merge_start:_merge_end])):
    fail("checks-merge does not depend on checks-doc")
# The required aggregate context needs checks-doc too.
checks_start = next(i for i, line in enumerate(lines) if line.strip() == "checks:")
checks_block_text = "\n".join(lines[checks_start:])
if not re.search(r"^    needs: \[[^\]]*checks-doc", checks_block_text, re.M):
    fail("checks does not depend on checks-doc")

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
    for i in range(names[0], min(names[0] + 40, len(lines)))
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
        {
            "checks-shard": shard_condition,
            "checks-doc": checks_doc_condition,
            "checks-merge": merge_condition,
            "checks-fast": checks_fast_condition,
            "checks-early": checks_early_condition,
            "policy": policy_condition,
            "design-precheck": design_precheck_condition,
            "design-pack": design_pack_condition,
            "secret-scan": secret_scan_condition,
            "no-private-refs": no_private_refs_condition,
            "lean-model": lean_model_condition,
            "image": image_condition,
            "service-image": service_image_condition,
            "publish-service-images": publish_images_condition,
        }
    ),
    encoding="utf-8",
)
(outdir / "aggregate.sh").write_text("\n".join(block) + "\n", encoding="utf-8")

# The queue aggregate's run block, by its exact step name, same dedent rule.
merge_names = [
    i
    for i, line in enumerate(lines)
    if line.strip() == "- name: the queue's package-partitioned shards passed"
]
if len(merge_names) != 1:
    fail(f"expected one checks-merge aggregate step, found {len(merge_names)}")
merge_runs = [
    i
    for i in range(merge_names[0], min(merge_names[0] + 40, len(lines)))
    if lines[i].strip() == "run: |"
]
if not merge_runs:
    fail("the checks-merge aggregate step has no `run: |` block")
merge_block_lines = []
for line in lines[merge_runs[0] + 1 :]:
    if line.strip() and not line.startswith("          "):
        break
    merge_block_lines.append(line[10:] if len(line) >= 10 else "")
if not merge_block_lines:
    fail("the checks-merge aggregate `run:` block is empty")
(outdir / "merge_aggregate.sh").write_text(
    "\n".join(merge_block_lines) + "\n", encoding="utf-8"
)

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
    # job, name, private, docs_only, generated_only, event, expected selection,
    # optional pr-contract result (default: success on a PR, skipped elsewhere)
    ("checks-shard", "a code pull request selects checks-shard", False, "false", "false", "pull_request", True),
    # #1910: the shards no longer wait on the PR contract — a red contract must still run them.
    (
        "checks-shard",
        "a code pull request with a red pr-contract still selects checks-shard",
        False,
        "false",
        "false",
        "pull_request",
        True,
        "failure",
    ),
    ("checks-shard", "a docs-only pull request skips checks-shard", False, "true", "false", "pull_request", False),
    (
        "checks-shard",
        "a generated-only pull request skips checks-shard",
        False,
        "false",
        "true",
        "pull_request",
        False,
    ),
    # #2635: a push to main skips the four-shard suite: the merge queue already proved it on
    # the merged tree, and merge-verdict verifies the push against that queue run.
    ("checks-shard", "a push skips checks-shard", False, "false", "false", "push", False),
    ("checks-shard", "a generated-only push skips checks-shard too", False, "false", "true", "push", False),
    # The push-main jobs that still run: checks-fast, policy, design-pack, image and the
    # service-image publish; service-image skips when that publish matrix is non-empty (#2938).
    # CI-COST.3.
    ("checks-fast", "a push still selects checks-fast", False, "false", "false", "push", True),
    ("policy", "a push still selects policy", False, "false", "false", "push", True),
    ("design-pack", "a push to main still selects design-pack", False, "false", "false", "push", True),
    ("image", "a push still selects image", False, "false", "false", "push", True),
    ("service-image", "a push with a non-empty publish matrix skips service-image (#2938)", False, "false", "false", "push", False),
    ("service-image", "a generated-only push keeps service-image (#2938)", False, "false", "true", "push", True),
    # #2803: on a PR the service-image job runs only when service_image_needed is true (the
    # default in these inputs is false, so the PR case skips it); merge_group and private skip.
    ("service-image", "a pull request skips service-image when service_image_needed is false", False, "false", "false", "pull_request", False),
    ("service-image", "a merge_group skips service-image at job level", False, "false", "false", "merge_group", False),
    ("service-image", "a private repository skips service-image", True, "false", "false", "pull_request", False),
    (
        "publish-service-images",
        "a push to main still selects publish-service-images",
        False,
        "false",
        "false",
        "push",
        True,
    ),
    # #2575: the queue runs the SAME package-partitioned four shards as a PR; a generated-only
    # merged diff still skips them (classify computes generated_only on merge_group).
    ("checks-shard", "a merge_group selects checks-shard", False, "false", "false", "merge_group", True),
    (
        "checks-shard",
        "a generated-only merge_group skips checks-shard",
        False,
        "false",
        "true",
        "merge_group",
        False,
    ),
    (
        "checks-shard",
        "a workflow_dispatch still selects checks-shard",
        False,
        "false",
        "false",
        "workflow_dispatch",
        True,
    ),
    ("checks-shard", "a private repository selects nothing", True, "false", "false", "pull_request", False),
    # #2804: checks-early selects the static-gate events and skips the fast paths.
    ("checks-early", "a code pull request selects checks-early", False, "false", "false", "pull_request", True),
    ("checks-early", "a code merge_group selects checks-early", False, "false", "false", "merge_group", True),
    ("checks-early", "a workflow_dispatch selects checks-early", False, "false", "false", "workflow_dispatch", True),
    ("checks-early", "an unproven push selects checks-early", False, "false", "false", "push", True),
    ("checks-early", "a docs-only pull request skips checks-early", False, "true", "false", "pull_request", False),
    ("checks-early", "a generated-only pull request skips checks-early", False, "false", "true", "pull_request", False),
    ("checks-early", "a generated-only merge_group skips checks-early", False, "false", "true", "merge_group", False),
    ("checks-early", "a private repository skips checks-early", True, "false", "false", "pull_request", False),
    # CI-LATENCY.5: checks-doc selects the same code events as checks-shard and skips fast paths.
    ("checks-doc", "a code pull request selects checks-doc", False, "false", "false", "pull_request", True),
    ("checks-doc", "a code merge_group selects checks-doc", False, "false", "false", "merge_group", True),
    ("checks-doc", "a docs-only pull request skips checks-doc", False, "true", "false", "pull_request", False),
    ("checks-doc", "a docs-only merge_group skips checks-doc", False, "true", "false", "merge_group", False),
    ("checks-doc", "a generated-only merge_group skips checks-doc", False, "false", "true", "merge_group", False),
    ("checks-doc", "a push skips checks-doc", False, "false", "false", "push", False),
    ("checks-doc", "a private repository skips checks-doc", True, "false", "false", "pull_request", False),
    # #2804: a failed checks-early skips the shards; a skipped early is tolerated and a
    # generated-only diff still skips the shards legitimately.
    (
        "checks-shard",
        "a red checks-early skips checks-shard on a pull request",
        False,
        "false",
        "false",
        "pull_request",
        False,
        "success",
        "success",
        "success",
        "failure",
    ),
    (
        "checks-shard",
        "a red checks-early skips checks-shard on merge_group",
        False,
        "false",
        "false",
        "merge_group",
        False,
        "success",
        "success",
        "success",
        "failure",
    ),
    (
        "checks-shard",
        "a skipped checks-early is tolerated by checks-shard",
        False,
        "false",
        "false",
        "pull_request",
        True,
        "success",
        "success",
        "success",
        "skipped",
    ),
    (
        "checks-shard",
        "a generated-only merge_group skips checks-shard with checks-early skipped",
        False,
        "false",
        "true",
        "merge_group",
        False,
        "skipped",
        "success",
        "success",
        "skipped",
    ),
    # #2101/#2657: a red design precheck skips the shards — `checks` is already red for that PR
    # through the skipped-shard branch. A red full design-pack after the precheck passed leaves
    # the shards selected: the pack is no longer a shard need.
    (
        "checks-shard",
        "a red design-precheck skips the shards",
        False,
        "false",
        "false",
        "pull_request",
        False,
        "success",
        "failure",
    ),
    (
        "checks-shard",
        "a red design-pack does not skip the shards once the precheck passed",
        False,
        "false",
        "false",
        "pull_request",
        True,
        "success",
        "success",
        "failure",
    ),
    # #2805: a red shard-plan marker job skips the shards before any compile is paid.
    (
        "checks-shard",
        "a failed shard-plan skips checks-shard",
        False,
        "false",
        "false",
        "pull_request",
        False,
        "success",
        "success",
        "success",
        "success",
        "failure",
    ),
    # #2684: checks-fast runs on the merge queue and on a proven push main the gate jobs skip.
    ("checks-fast", "a merge_group selects checks-fast", False, "false", "false", "merge_group", True),
    (
        "checks-fast",
        "a generated-only merge_group skips checks-fast",
        False,
        "false",
        "true",
        "merge_group",
        False,
    ),
    # #1885: the compile-once gate is the queue's alone.
    ("checks-merge", "a merge_group selects checks-merge", False, "false", "false", "merge_group", True),
    ("checks-merge", "a pull request skips checks-merge", False, "false", "false", "pull_request", False),
    ("checks-merge", "a push skips checks-merge", False, "false", "true", "push", False),
    ("checks-merge", "a workflow_dispatch skips checks-merge", False, "false", "false", "workflow_dispatch", False),
    ("checks-merge", "a private repository skips checks-merge", True, "false", "false", "merge_group", False),
]
conditions = {
    "checks-shard": shard_condition,
    "checks-doc": checks_doc_condition,
    "checks-merge": merge_condition,
    "checks-fast": checks_fast_condition,
    "checks-early": checks_early_condition,
    "policy": policy_condition,
    "design-precheck": design_precheck_condition,
    "design-pack": design_pack_condition,
    "secret-scan": secret_scan_condition,
    "no-private-refs": no_private_refs_condition,
    "lean-model": lean_model_condition,
    "image": image_condition,
    "service-image": service_image_condition,
    "publish-service-images": publish_images_condition,
}
problems = 0
for job, name, private, docs, gen, event, expected, *contract in CASES:
    case = {
        "github.event.repository.private": private,
        "needs.classify.result": "success",
        "needs.classify.outputs.docs_only": docs,
        "needs.classify.outputs.generated_only": gen,
        "github.event_name": event,
        "github.ref": "refs/heads/main",
        "needs.classify.outputs.design_needed": "false",
        "needs.classify.outputs.merge_proven": "false",
        "needs.classify.outputs.image_needed": "false",
        "needs.classify.outputs.service_image_needed": "false",
        "needs.classify.outputs.service_matrix": '{"include":[{"image":"conveyor-licences"}]}',
        # The shard waits on the fast gates (#B3) — `policy` and `no-private-refs` only;
        # #2470 folded lint, dco, the ratchet and the governance gate into `policy`.
        # `pr-contract` is deliberately NOT a need (#1910, the PR #1909 deadlock), so a red
        # contract must leave the shard's selection alone. The value is still modelled, with the
        # per-event default, so the matrix would fail if the clause were ever re-added.
        "needs.pr-contract.result": contract[0] if contract else ("success" if event == "pull_request" else "skipped"),
        # `design-precheck` has been the shard need since #2657: a red precheck skips the shards
        # (#2101's admission control), while the full `design-pack` runs in parallel. contract[1]
        # is the precheck result, contract[2] the design-pack result (default success).
        "needs.design-precheck.result": contract[1] if len(contract) > 1 else "success",
        "needs.design-pack.result": contract[2] if len(contract) > 2 else "success",
        "needs.checks-early.result": contract[3] if len(contract) > 3 else "success",
        "needs.shard-plan.result": contract[4] if len(contract) > 4 else "success",
        "needs.policy.result": "success",
        "needs.no-private-refs.result": "success",
    }
    actual = evaluate(conditions[job], case)
    if actual != expected:
        print(f"FAIL: {name}: expected {expected}, got {actual}")
        problems += 1
    else:
        print(f"ok: {name}")
def base_case(event: str = "push", **overrides):
    case = {
        "github.event.repository.private": False,
        "needs.classify.result": "success",
        "needs.classify.outputs.docs_only": "false",
        "needs.classify.outputs.generated_only": "false",
        "github.event_name": event,
        "github.ref": "refs/heads/main",
        "needs.classify.outputs.design_needed": "false",
        "needs.classify.outputs.lean_needed": "false",
        "needs.classify.outputs.merge_proven": "false",
        "needs.classify.outputs.image_needed": "false",
        "needs.classify.outputs.service_image_needed": "false",
        "needs.classify.outputs.service_matrix": '{"include":[{"image":"conveyor-licences"}]}',
        "needs.pr-contract.result": "skipped",
        "needs.design-precheck.result": "success",
        "needs.design-pack.result": "success",
        "needs.checks-early.result": "success",
        "needs.shard-plan.result": "success",
        "needs.policy.result": "success",
        "needs.no-private-refs.result": "success",
    }
    case.update(overrides)
    return case

# Mutation control (#2805): removing the shard-plan result clause from checks-shard must let
# the failed-marker case select the shards, so the condition case above is load-bearing.
mutated_shard = (shard_condition or "").replace(" && needs.shard-plan.result == 'success'", "")
if "needs.shard-plan.result" in mutated_shard:
    print("FAIL: mutation control could not remove the shard-plan clause")
    problems += 1
elif evaluate(mutated_shard, base_case(**{
    "github.event_name": "pull_request",
    "needs.shard-plan.result": "failure",
})) is not True:
    print("FAIL: mutation control removing the shard-plan clause was not detected")
    problems += 1
else:
    print("ok: mutation control: removing checks-shard's shard-plan clause is refused")

# #2684 P2: a push main with merge_proven=true skips the six proven gate jobs; an unproven
# push (merge_proven false) keeps them; lean-model is never gated on merge_proven.
for job in ("checks-early", "checks-fast", "policy", "design-pack", "secret-scan", "no-private-refs"):
    proven = evaluate(conditions[job], base_case(**{"needs.classify.outputs.merge_proven": "true"}))
    unproven = evaluate(conditions[job], base_case())
    if proven is not False or unproven is not True:
        print(f"FAIL: proven push {job}: proven={proven} unproven={unproven}")
        problems += 1
    else:
        print(f"ok: a proven push skips {job}; an unproven push runs it")
pre_proven = evaluate(conditions["design-precheck"],
                      base_case(**{"needs.classify.outputs.merge_proven": "true",
                                   "needs.classify.outputs.design_needed": "true"}))
pre_unproven = evaluate(conditions["design-precheck"],
                        base_case(**{"needs.classify.outputs.design_needed": "true"}))
if pre_proven is not False or pre_unproven is not True:
    print(f"FAIL: proven push design-precheck: proven={pre_proven} unproven={pre_unproven}")
    problems += 1
else:
    print("ok: a proven push skips design-precheck; an unproven design push runs it")
lean_proven = evaluate(conditions["lean-model"],
                       base_case(**{"needs.classify.outputs.merge_proven": "true"}))
if lean_proven is not True:
    print(f"FAIL: lean-model must still run on a proven push: {lean_proven}")
    problems += 1
else:
    print("ok: lean-model is never skipped by merge_proven")
# #2803: service_image_needed gates service-image on a pull request only; merge_group skips at
# job level and non-PR events keep their own selection. #2938: a push to main skips service-image
# when publish-service-images selects rows, and keeps it when the publish matrix is empty.
# @verify=ci-flow.service-image-gate.4 a pull request selects service-image only when service_image_needed is true
# @verify=ci-flow.service-image-gate.5 merge_group skips service-image and workflow_dispatch keeps its selection
# @verify=ci-flow.service-image-push.1 a push with a non-empty publish matrix skips service-image and keeps publish-service-images
# @verify=ci-flow.service-image-push.2 a push with an empty publish matrix keeps service-image
# @verify=ci-flow.service-image-push.3 the pull_request service_image_needed gate is preserved
# @verify=ci-flow.service-image-push.4 merge_group skips service-image at job level
service_image_cases = [
    (
        "a pull request selects service-image when service_image_needed is true",
        {
            "github.event_name": "pull_request",
            "needs.classify.outputs.service_image_needed": "true",
        },
        True,
    ),
    (
        "a pull request skips service-image when service_image_needed is false",
        {
            "github.event_name": "pull_request",
            "needs.classify.outputs.service_image_needed": "false",
        },
        False,
    ),
    (
        "a docs-only pull request skips service-image even when service_image_needed is true",
        {
            "github.event_name": "pull_request",
            "needs.classify.outputs.docs_only": "true",
            "needs.classify.outputs.service_image_needed": "true",
        },
        False,
    ),
    (
        "a private repository skips service-image even when service_image_needed is true",
        {
            "github.event.repository.private": True,
            "github.event_name": "pull_request",
            "needs.classify.outputs.service_image_needed": "true",
        },
        False,
    ),
    (
        "a push with a non-empty publish matrix skips service-image even when service_image_needed is false",
        {
            "github.event_name": "push",
            "needs.classify.outputs.service_image_needed": "false",
        },
        False,
    ),
    (
        "a push with an empty include-list publish matrix keeps service-image",
        {
            "github.event_name": "push",
            "needs.classify.outputs.service_matrix": '{"include":[]}',
        },
        True,
    ),
    (
        "a push with an empty-string publish matrix keeps service-image",
        {
            "github.event_name": "push",
            "needs.classify.outputs.service_matrix": "",
        },
        True,
    ),
    (
        "a generated-only push with a non-empty publish matrix keeps service-image",
        {
            "github.event_name": "push",
            "needs.classify.outputs.generated_only": "true",
        },
        True,
    ),
    (
        "a merge_group skips service-image at job level even when service_image_needed is true",
        {
            "github.event_name": "merge_group",
            "needs.classify.outputs.service_image_needed": "true",
        },
        False,
    ),
    (
        "a workflow_dispatch selects service-image even when service_image_needed is false",
        {
            "github.event_name": "workflow_dispatch",
            "needs.classify.outputs.service_image_needed": "false",
        },
        True,
    ),
]
for name, overrides, want in service_image_cases:
    actual = evaluate(conditions["service-image"], base_case(**overrides))
    if actual != want:
        print(f"FAIL: #2803/#2938 service-image: {name}: expected {want}, got {actual}")
        problems += 1
    else:
        print(f"ok: #2803/#2938 service-image: {name}")
# .1: on the same push inputs that skip service-image, publish-service-images is selected.
publish_selected = evaluate(conditions["publish-service-images"], base_case())
if publish_selected is not True:
    print(f"FAIL: ci-flow.service-image-push.1 publish-service-images is not selected on a push with rows: {publish_selected}")
    problems += 1
# Mutation control: a push with an empty matrix must NOT be skipped (the skip says publish ran).
empty_mutated = base_case(**{
    "github.event_name": "push",
    "needs.classify.outputs.service_matrix": '{"include":[]}',
})
if evaluate(conditions["service-image"], empty_mutated) is not True:
    print("FAIL: ci-flow.service-image-push.2 empty-matrix push does not keep service-image")
    problems += 1
if problems:
    raise SystemExit(1)
PY
then
  ok "the condition matrix: the PR/push/queue select the shards, the queue selects the aggregate"
  echo "ok: ci-flow.service-image-gate.4 a pull request selects service-image only when service_image_needed is true"
  echo "ok: ci-flow.service-image-gate.5 merge_group skips service-image and workflow_dispatch keeps its selection"
  echo "ok: ci-flow.service-image-push.1 a push with a non-empty publish matrix skips service-image and keeps publish-service-images"
  echo "ok: ci-flow.service-image-push.2 a push with an empty publish matrix keeps service-image"
  echo "ok: ci-flow.service-image-push.3 the pull_request service_image_needed gate is preserved"
  echo "ok: ci-flow.service-image-push.4 merge_group skips service-image at job level"
else
  bad "the condition matrix (P1.1/P3.1/merge-gate) -- see the FAIL lines above"
fi

# ── the aggregate matrix (P2.1) ─────────────────────────────────────────────────────────────
# @verify=shard-contract.2
# @verify=merge-gate.1
# @verify=merge-gate.2
# @verify=shard-no-deadlock.2
run_script_case() {
  local script=$1 expected_rc=$2 name=$3 expect_text=$4
  shift 4
  local rc out
  set +e
  out=$(env "$@" bash "$script" 2>&1)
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
run_case() {
  local expected_rc=$1 name=$2 expect_text=$3
  shift 3
  run_script_case "$tmp/aggregate.sh" "$expected_rc" "$name" "$expect_text" "$@"
}

BASE=(
  EARLY_RESULT=success
  FAST_RESULT=success
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=skipped
  DOC_RESULT=success
  SCENARIO_RESULT=success
  TOUCH_RESULT=skipped
  CHECKS_MERGE_RESULT=skipped
  POLICY_RESULT=success
  PR_CONTRACT_RESULT=success
  LEAN_RESULT=success
  DOCS_ONLY=false
  GENERATED_ONLY=false
  MERGE_PROVEN=false
  EVENT_NAME=pull_request
  NO_PRIVATE_REFS_RESULT=success
  DESIGN_PRECHECK_RESULT=success
  DESIGN_PACK_RESULT=success
  SHARD_PLAN_RESULT=success
  SHARD_PLAN=full
  SHARD_OF=4
)

run_case 1 "a PR whose shards were skipped is red" "checks-shard" "${BASE[@]}"
# The shard now waits on the fast gates (#B3), so a skip must name the upstream cause.
# @verify=ci-throughput.3
run_case 1 "a skipped shard names the failed fast gate" "policy failed and its report could not be read" \
  "${BASE[@]}" POLICY_RESULT=failure
run_case 0 "a PR whose shards passed is green" "" "${BASE[@]}" SHARD_RESULT=success
# The attestation is a pull_request gate (#2472): a failed one is red, a skipped one is tolerated
# only where the event does not run it (the merge queue, a push to main).
run_case 1 "a PR whose scenario attestation failed is red" "scenario-attest" \
  "${BASE[@]}" SHARD_RESULT=success SCENARIO_RESULT=failure
# The walk-game touch JUnit job is path-gated: a skip is legitimate on a non-game PR, a
# failure is red even when the issue carries no `test:web` scenario.
run_case 1 "a PR whose walk-game touch job failed is red" "walk-game-touch" \
  "${BASE[@]}" SHARD_RESULT=success TOUCH_RESULT=failure
run_case 0 "a skipped walk-game touch job is legitimate on a non-game PR" "" \
  "${BASE[@]}" SHARD_RESULT=success
run_case 0 "a docs-only PR still passes on the classify short-circuit" "" \
  "${BASE[@]}" DOCS_ONLY=true FAST_RESULT=skipped EARLY_RESULT=skipped
run_case 0 "a generated-only PR still passes on the classify short-circuit" "" \
  "${BASE[@]}" GENERATED_ONLY=true FAST_RESULT=skipped EARLY_RESULT=skipped
run_case 1 "a docs-only PR still fails a red policy job" "policy" \
  "${BASE[@]}" DOCS_ONLY=true FAST_RESULT=skipped POLICY_RESULT=failure
# #2470: `policy` is not advisory. A skipped job would leave lint, dco, the ratchet and the
# governance gate unrun, so it is a red aggregate, never a pass.
run_case 1 "a skipped policy job is red, not a pass" "policy" \
  "${BASE[@]}" POLICY_RESULT=skipped
# #1885: the queue's verdict is `checks-merge`; the shards are skipped there by design.
run_case 0 "a merge_group with checks-merge successful is green" "merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped
run_case 1 "a merge_group whose checks-merge was skipped is red" "checks-merge" \
  "${BASE[@]}" EVENT_NAME=merge_group PR_CONTRACT_RESULT=skipped
run_case 1 "a merge_group whose checks-merge failed is red" "checks-merge" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=failure PR_CONTRACT_RESULT=skipped
run_case 1 "a merge_group whose shards ran and failed is red" "checks-shard" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success SHARD_RESULT=failure PR_CONTRACT_RESULT=skipped
run_case 0 "a merge_group with the attestation skipped is green" "merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped
# `design-pack` is path-gated, so a skip is legitimate on any event; a failure is not,
# including on merge_group where the shards skip by design (#789/#2101).
run_case 0 "a merge_group with design-pack skipped is green" "merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped DESIGN_PACK_RESULT=skipped
run_case 1 "a merge_group whose design-pack failed is red" "design-pack" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped DESIGN_PACK_RESULT=failure
# #2684: the fast static gate now runs on the queue and must pass there; only the generated-only
# short-circuit may skip it.
run_case 1 "a merge_group whose checks-fast was skipped is red" "checks-fast" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped FAST_RESULT=skipped
run_case 1 "a merge_group whose checks-fast failed is red" "checks-fast" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped FAST_RESULT=failure
run_case 0 "a generated-only merge_group with checks-fast skipped is green" "generated-only" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped GENERATED_ONLY=true FAST_RESULT=skipped SHARD_RESULT=skipped
run_case 1 "a pull request whose design-pack failed is red" "design-pack" \
  "${BASE[@]}" SHARD_RESULT=success DESIGN_PACK_RESULT=failure
# #2657: a red precheck reds `checks` and names itself even when the shards were skipped.
run_case 1 "a red design-precheck is red and named" "design-precheck" \
  "${BASE[@]}" DESIGN_PRECHECK_RESULT=failure
run_case 0 "a skipped design-precheck is legitimate on a non-design change" "" \
  "${BASE[@]}" SHARD_RESULT=success DESIGN_PRECHECK_RESULT=skipped
run_case 1 "a merge_group whose attestation ran and failed is red" "scenario-attest" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=failure
# #2635 CI-COST.3: a push to main skips checks-shard; checks is green when the other gates pass
# and still red when any of them fails. The merge queue already proved the merged tree.
run_case 0 "a push whose shards were skipped is green (the merge queue proved them)" \
  "push: checks-shard skipped" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped
run_case 0 "a generated-only push whose shards were skipped is green" \
  "push: checks-shard skipped" \
  "${BASE[@]}" EVENT_NAME=push GENERATED_ONLY=true PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped
run_case 1 "a push whose shards failed is red" "checks-shard" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped SHARD_RESULT=failure
run_case 1 "a push whose checks-fast failed is red" "checks-fast" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped FAST_RESULT=failure
run_case 1 "a push whose policy failed is red" "policy" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped POLICY_RESULT=failure
run_case 1 "a push whose design-pack failed is red" "design-pack" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped DESIGN_PACK_RESULT=failure
# #2684 P2: a merge-proven push accepts the skipped gate jobs and names merge-verdict; a red
# policy still reds; an unproven push with a skipped policy is red.
run_case 0 "a proven push with the gate jobs skipped is green and names the proof" "merge_proven=true" \
  "${BASE[@]}" EVENT_NAME=push MERGE_PROVEN=true PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped \
  EARLY_RESULT=skipped FAST_RESULT=skipped POLICY_RESULT=skipped DESIGN_PACK_RESULT=skipped DESIGN_PRECHECK_RESULT=skipped SHARD_RESULT=skipped
run_case 1 "a proven push whose policy failed is still red" "policy" \
  "${BASE[@]}" EVENT_NAME=push MERGE_PROVEN=true PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped POLICY_RESULT=failure
run_case 1 "an unproven push with a skipped policy is red" "policy" \
  "${BASE[@]}" EVENT_NAME=push MERGE_PROVEN=false PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped POLICY_RESULT=skipped
run_case 1 "a failed fast gate is red" "checks-fast" \
  "${BASE[@]}" FAST_RESULT=failure
# #2804: checks names a failed checks-early, before the classify short-circuit; a skipped
# early is legitimate on the docs-only, generated-only and proven-push paths.
run_case 1 "a failed checks-early gate is red and named" "checks-early finished 'failure', not 'success'" \
  "${BASE[@]}" EARLY_RESULT=failure
run_case 1 "a merge_group whose checks-early failed is red and named" "checks-early finished 'failure', not 'success'" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped EARLY_RESULT=failure
run_case 1 "a failed checks-early is red even on a docs-only PR" "checks-early finished 'failure', not 'success'" \
  "${BASE[@]}" DOCS_ONLY=true FAST_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=failure
run_case 0 "a docs-only PR with checks-early skipped is green" "" \
  "${BASE[@]}" DOCS_ONLY=true FAST_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped
run_case 0 "a generated-only PR with checks-early skipped is green" "" \
  "${BASE[@]}" GENERATED_ONLY=true FAST_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped
run_case 0 "a proven push with checks-early skipped is green" "merge_proven=true" \
  "${BASE[@]}" EVENT_NAME=push MERGE_PROVEN=true PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped \
  EARLY_RESULT=skipped FAST_RESULT=skipped POLICY_RESULT=skipped DESIGN_PACK_RESULT=skipped \
  DESIGN_PRECHECK_RESULT=skipped SHARD_RESULT=skipped
run_case 1 "a skipped shard names checks-early in the upstream gate list" "checks-early=skipped" \
  "${BASE[@]}" EARLY_RESULT=skipped
run_case 1 "a failed lean-model aggregate is red" "lean-model" \
  "${BASE[@]}" LEAN_RESULT=failure
run_case 0 "a superseded need cancelled is not a verdict" "" \
  "${BASE[@]}" POLICY_RESULT=cancelled FAST_RESULT=cancelled SHARD_RESULT=cancelled EARLY_RESULT=cancelled

# #2805: the required aggregate requires the plan marker on non-push events; an affected plan
# with its planned shard count is green; a missing/unknown marker or a full plan with a wrong
# count is red and named.
run_case 0 "a PR with an affected plan marker is green" "" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN=affected:2 SHARD_OF=2
run_case 0 "a merge_group with an affected plan marker is green" "merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=success SHARD_PLAN=affected:2 SHARD_OF=2
run_case 1 "a PR whose shard-plan marker failed is red and named" "shard-plan" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN_RESULT=failure
run_case 1 "a PR with an unknown shard plan is red and named" "unknown shard plan" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN=affected:9
run_case 1 "a full shard plan with the wrong shard count is red and named" "full shard plan" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN=full SHARD_OF=2
run_case 1 "an affected shard plan with a mismatched shard count is red and named" "disagrees" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN=affected:2 SHARD_OF=3
run_case 1 "a docs-only PR with a failed shard-plan is red and named" "shard-plan" \
  "${BASE[@]}" DOCS_ONLY=true SHARD_RESULT=skipped SHARD_PLAN_RESULT=failure
run_case 1 "a generated-only PR with a failed shard-plan is red and named" "shard-plan" \
  "${BASE[@]}" GENERATED_ONLY=true SHARD_RESULT=skipped SHARD_PLAN_RESULT=failure

# CI-LATENCY.1 / CI-LATENCY.5: docs-only merge_group and checks-doc on the required aggregate.
run_case 0 "a docs-only merge_group with valid docs-only marker and skipped shards/docs is green" "docs-only merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=skipped FAST_RESULT=skipped EARLY_RESULT=skipped \
  SHARD_PLAN=docs-only SHARD_PLAN_RESULT=skipped SHARD_OF=4 SCENARIO_RESULT=skipped
run_case 1 "a docs-only merge_group with a failed checks-doc is red and named" "checks-doc" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=failure FAST_RESULT=skipped EARLY_RESULT=skipped \
  SHARD_PLAN=docs-only SHARD_PLAN_RESULT=skipped SHARD_OF=4 SCENARIO_RESULT=skipped
run_case 1 "a docs-only merge_group with a failed checks-merge is red and named" "checks-merge" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=failure PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=skipped FAST_RESULT=skipped EARLY_RESULT=skipped \
  SHARD_PLAN=docs-only SHARD_PLAN_RESULT=skipped SHARD_OF=4 SCENARIO_RESULT=skipped
run_case 1 "a docs-only merge_group without the docs-only marker is red" "shard-plan" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=skipped FAST_RESULT=skipped EARLY_RESULT=skipped \
  SHARD_PLAN=full SHARD_PLAN_RESULT=skipped SHARD_OF=4 SCENARIO_RESULT=skipped
run_case 1 "a merge_group code run with a failed checks-doc is red and named" "checks-doc" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=success DOC_RESULT=failure SHARD_PLAN=full SHARD_PLAN_RESULT=success SHARD_OF=4
run_case 1 "a PR code run with a failed checks-doc is red and named" "checks-doc" \
  "${BASE[@]}" SHARD_RESULT=success DOC_RESULT=failure
run_case 0 "a push with checks-doc skipped is green" "push: checks-shard skipped" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped DOC_RESULT=skipped

# #2575: the queue's thin aggregate requires the planned package-partitioned shards to pass.
# #2635 CI-COST.4: the four matrix legs (full plan) run on the merged tree and their aggregate,
# `checks-merge`, is red unless all succeeded; #2805 allows an affected plan's planned count.
run_script_case "$tmp/merge_aggregate.sh" 0 "a merge_group whose shards passed is green" "" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose shards failed is red" "checks-shard" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=failure EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose shards were skipped is red" "checks-shard" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=skipped EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 0 "a generated-only merge_group passes with skipped shards" "" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=true SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a generated-only merge_group with a failed shard-plan is red" "shard-plan" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=true SHARD_PLAN_RESULT=failure SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 0 "an affected merge_group plan is green" "" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=affected:2 SHARD_OF=2
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group with a failed shard-plan is red" "shard-plan" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=failure SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group with an unknown shard plan is red" "unknown shard plan" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=affected:9 SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group full plan with the wrong count is red" "full shard plan" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=2
# #2804: the queue aggregate names a failed checks-early; a generated-only queue run with
# checks-early skipped stays green.
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose checks-early failed is red and named" \
  "checks-early finished 'failure'" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=skipped EARLY_RESULT=failure GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose checks-early was cancelled is red and named" \
  "checks-early" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=skipped EARLY_RESULT=cancelled GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 0 "a generated-only merge_group with checks-early skipped is green" "" \
  DOCS_ONLY=false DOC_RESULT=success SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=true SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 0 "a docs-only merge_group passes with docs-only marker and skipped shard/doc" "" \
  DOCS_ONLY=true DOC_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=docs-only SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a docs-only merge_group with a failed checks-doc is red" "checks-doc" \
  DOCS_ONLY=true DOC_RESULT=failure SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=docs-only SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a docs-only merge_group without the docs-only marker is red" "shard-plan" \
  DOCS_ONLY=true DOC_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=full SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a docs-only marker on a non-docs-only diff is red" "non-docs-only" \
  DOCS_ONLY=false DOC_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=docs-only SHARD_OF=4
run_script_case "$tmp/merge_aggregate.sh" 1 "a code merge_group with a failed checks-doc is red" "checks-doc" \
  DOCS_ONLY=false DOC_RESULT=failure SHARD_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4

# ── CI-COST.2: each shard leg passes only its assigned package and test-target arguments ─────
if python3 - "$WF" <<'PY'
import json
import re
import subprocess
import sys
from pathlib import Path


def fail(message: str) -> "NoReturn":
    print(f"FAIL: CI-COST.2 {message}")
    raise SystemExit(1)


workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
lines = workflow.splitlines()
starts = [
    i
    for i, line in enumerate(lines)
    if line.lstrip().startswith("- name:") and "cargo nextest" in line
]
if len(starts) != 1:
    fail(f"expected one cargo nextest step, found {len(starts)}")
start = starts[0]
end = next(
    (j for j in range(start + 1, len(lines)) if re.match(r"^      - ", lines[j])),
    len(lines),
)
step = "\n".join(lines[start:end])
required = [
    (
        'scripts/ci/shard_packages.py --shard "$SHARD" --of "$SHARD_OF"',
        "the step does not ask the splitter for its planned shard",
    ),
    (
        '--packages "$SHARD_PACKAGES"',
        "the step does not pass the affected package selection",
    ),
    ("SHARD_OF: ${{ needs.classify.outputs.shard_of }}",
     "the step does not take the planned shard count"),
    ("SHARD_PACKAGES: ${{ needs.classify.outputs.shard_packages }}",
     "the step does not take the selected packages"),
    ("--no-tests=fail", "the step dropped --no-tests=fail"),
    (
        'for arg_line in "${arg_lines[@]}"',
        "the step does not loop over the splitter's argv lines",
    ),
    ("read -r -a nextest_args", "the step does not split an argv line into an array"),
    ("SHARD: ${{ matrix.shard }}", "the step does not take the matrix shard"),
]
if '"${nextest_args[@]}"' not in step:
    fail("the nextest command does not pass the splitter's argv line")
for needle, message in required:
    if needle not in step:
        fail(message)
if re.search(r"--partition\s+\"?count:", "\n".join(
    line for line in step.splitlines() if not line.lstrip().startswith("#")
)):
    fail("the step still partitions test cases")

completed = subprocess.run(
    [sys.executable, "-I", "scripts/ci/shard_packages.py", "--json", "--of", "4"],
    capture_output=True,
    text=True,
    check=False,
)
if completed.returncode != 0:
    fail(f"shard_packages.py --json failed: {completed.stderr.strip()[:200]}")
assignment = json.loads(completed.stdout)
if len(assignment.get("groups") or []) != 4:
    fail(f"expected 4 shard groups, got {len(assignment.get('groups') or [])}")

for group in assignment["groups"]:
    shard = group["shard"]
    completed = subprocess.run(
        [sys.executable, "-I", "scripts/ci/shard_packages.py", "--shard", str(shard), "--of", "4"],
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        fail(f"shard {shard} produced no argv: {completed.stderr.strip()[:200]}")
    argv_lines = [line for line in completed.stdout.splitlines() if line.strip()]
    if not argv_lines:
        fail(f"shard {shard} produced no nextest argv line")
    whole = sorted(group.get("packages") or [])
    slices = {slice_["package"]: slice_ for slice_ in (group.get("slices") or [])}
    seen_whole: set[str] = set()
    seen_slices: set[str] = set()
    seen_packages: set[str] = set()
    for line in argv_lines:
        tokens = line.split()
        pkgs: list[str] = []
        tests: list[str] = []
        lib = 0
        i = 0
        while i < len(tokens):
            token = tokens[i]
            if token == "-p":
                i += 1
                if i >= len(tokens):
                    fail(f"shard {shard} has -p without a package: {line}")
                pkgs.append(tokens[i])
            elif token == "--test":
                i += 1
                if i >= len(tokens):
                    fail(f"shard {shard} has --test without a target: {line}")
                tests.append(tokens[i])
            elif token == "--lib":
                lib += 1
            else:
                fail(f"shard {shard} passes an unexpected nextest argument {token!r}: {line}")
            i += 1
        if not pkgs:
            fail(f"shard {shard} has a line with no package: {line}")
        for name in pkgs:
            if name in seen_packages:
                fail(f"shard {shard} names package {name} on two lines")
            seen_packages.add(name)
        if tests or lib:
            # Cargo's --test/--lib are global target selectors: a line with them may name only
            # one split-package slice, never the shard's whole packages.
            if len(pkgs) != 1:
                fail(f"shard {shard} mixes target selection with several packages: {line}")
            name = pkgs[0]
            if name not in slices:
                fail(f"shard {shard} selects targets from an unassigned package {name}: {line}")
            if name in seen_slices:
                fail(f"shard {shard} emits two target lines for {name}")
            seen_slices.add(name)
            slice_ = slices[name]
            if sorted(tests) != sorted(slice_.get("tests") or []):
                fail(f"shard {shard} --test arguments for {name} do not equal its slice")
            if bool(lib) != bool(slice_.get("lib")) or lib > 1:
                fail(f"shard {shard} --lib presence for {name} does not equal its slice")
        else:
            if sorted(pkgs) != whole:
                fail(f"shard {shard} whole-package line {pkgs} != assignment {whole}")
            seen_whole.update(pkgs)
    if seen_whole != set(whole):
        fail(f"shard {shard} does not emit its whole packages exactly once")
    if seen_slices != set(slices):
        fail(f"shard {shard} does not emit its split slice(s)")

# A shard that selects no test must fail, not silently pass.
empty = subprocess.run(
    [sys.executable, "-I", "scripts/ci/shard_packages.py", "--shard", "4", "--of", "4",
     "--packages", '["conveyor-actions-derive"]'],
    capture_output=True,
    text=True,
    check=False,
)
if empty.returncode == 0:
    fail("a shard with no selected target exited 0")
# #2805 fail-closed: a global/CI/empty selection yields the full four-leg plan, never an
# affected plan that drops legs; a selection failure leaves classify's full defaults.
affected = "scripts/ci/affected.py"
for path in (".github/workflows/ci-public.yml", "scripts/ci/classify_paths.py",
             "crates/platform/src/lib.rs", "seed/programme.json", ""):
    selection = subprocess.run(
        [sys.executable, affected, "--fail-closed", "--files", path],
        capture_output=True, text=True, check=False,
    )
    if selection.returncode != 0:
        fail(f"fail-closed selection failed for {path!r}: {selection.stderr.strip()[:200]}")
    plan = subprocess.run(
        [sys.executable, "-I", "scripts/ci/shard_packages.py", "--plan",
         "--packages", selection.stdout.strip()],
        capture_output=True, text=True, check=False,
    )
    if plan.returncode != 0:
        fail(f"plan failed for {path!r}: {plan.stderr.strip()[:200]}")
    data = json.loads(plan.stdout)
    if data.get("mode") != "full" or data.get("of") != 4 \
            or data.get("shards") != [1, 2, 3, 4]:
        fail(f"forcing affected on global/unowned/empty path {path!r} was accepted: {data}")
# A failed selection (unreadable workspace metadata / git range) is surfaced by classify: the
# fail-safe defaults stay full, and the reason goes to a warning annotation and the step summary.
# #2964: no silent `2>/dev/null || true` discard remains on the affected.py/shard_packages.py calls.
classify_block = workflow.split("      - id: classify", 1)[1].split("      # #2684:", 1)[0]
for needle in ('echo "shard_plan=full"', 'echo "shard_of=4"',
               'echo \'shard_matrix={"shard":[1,2,3,4]}\'',
               '::warning title=classify affected selection fallback::',
               'GITHUB_STEP_SUMMARY'):
    if needle not in classify_block:
        fail(f"classify block lost the fail-safe plan defaults or failure surfacing: {needle}")
if "|| true" in classify_block:
    fail("classify block still discards a selection failure with `|| true`")
if re.search(r"affected\.py[^\n]*2>/dev/null", classify_block):
    fail("classify block still discards affected.py stderr to /dev/null")
if re.search(r"shard_packages\.py[^\n]*2>/dev/null", classify_block):
    fail("classify block still discards shard_packages.py stderr to /dev/null")
print("ok: every shard leg passes only its assigned package and test-target arguments; an empty shard fails")
print("ok: ci-flow.affected-shards.5 full/global/CI/unowned/empty diffs keep four legs and a failed selection keeps full defaults")
PY
then
  :
else
  fail=1
fi

# ── #2964 P3: classify affected selection emits an affected plan, and failures are surfaced ──
if python3 - "$WF" "$tmp" <<'PYCLASSIFY'
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

workflow_path, tmp = Path(sys.argv[1]), Path(sys.argv[2])
workflow = workflow_path.read_text(encoding="utf-8")
problems = []


def fail(message: str) -> None:
    print(f"FAIL: {message}")
    problems.append(message)


def extract_classify(text: str) -> str:
    lines = text.splitlines()
    starts = [i for i, l in enumerate(lines) if l.strip() == "- id: classify"]
    if len(starts) != 1:
        raise SystemExit(f"expected one classify step, found {len(starts)}")
    j = starts[0]
    while j < len(lines) and lines[j].strip() != "run: |":
        j += 1
    indent = len(lines[j]) - len(lines[j].lstrip())
    out = []
    k = j + 1
    while k < len(lines) and (lines[k].strip() == "" or len(lines[k]) - len(lines[k].lstrip()) > indent):
        out.append(lines[k][indent + 2:] if lines[k].strip() else "")
        k += 1
    return "\n".join(out) + "\n"


def make_repo(name: str, fake_cargo: bool = False, no_selection: bool = False):
    work = tmp / name
    if work.exists():
        shutil.rmtree(work)
    scripts = work / "scripts" / "ci"
    scripts.mkdir(parents=True)
    for script in ("classify_paths.py", "service-images-affected.py", "affected.py", "shard_packages.py"):
        shutil.copy2(Path("scripts/ci") / script, scripts / script)
    if no_selection:
        (scripts / "affected.py").write_text(
            "#!/usr/bin/env python3\nimport sys\nsys.exit(0)\n", encoding="utf-8"
        )
    (work / "classify.sh").write_text(extract_classify(workflow), encoding="utf-8")
    (work / "Cargo.toml").write_text(
        '[workspace]\nmembers = ["crates/domain", "crates/util", "crates/other", "apps/server"]\nresolver = "2"\n',
        encoding="utf-8",
    )
    for crate in ("domain", "util", "other"):
        pkg = work / "crates" / crate
        (pkg / "src").mkdir(parents=True)
        (pkg / "Cargo.toml").write_text(
            f'[package]\nname = "conveyor-{crate}"\nversion = "0.0.0"\nedition = "2021"\n',
            encoding="utf-8",
        )
        (pkg / "src" / "lib.rs").write_text("pub fn x() {}\n", encoding="utf-8")
    server = work / "apps" / "server"
    (server / "src").mkdir(parents=True)
    (server / "Cargo.toml").write_text(
        '[package]\nname = "conveyor-server"\nversion = "0.0.0"\nedition = "2021"\n'
        '[dependencies]\nconveyor-domain = { path = "../../crates/domain" }\n',
        encoding="utf-8",
    )
    (server / "src" / "lib.rs").write_text("pub fn y() {}\n", encoding="utf-8")
    # Mirror the outer repository's pinned toolchain: a temp workspace without rust-toolchain.toml
    # and without the toolchain home env fails `cargo metadata` in scenario_attest's stripped env.
    shutil.copy2("rust-toolchain.toml", work / "rust-toolchain.toml")
    env = {
        "PATH": os.environ.get("PATH", ""),
        "HOME": os.environ.get("HOME", ""),
        "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
        "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
    }
    for key in ("RUSTUP_HOME", "CARGO_HOME", "RUSTUP_TOOLCHAIN"):
        if os.environ.get(key):
            env[key] = os.environ[key]
    subprocess.run(["git", "init", "-q"], cwd=work, env=env, check=True)
    subprocess.run(["git", "add", "-A"], cwd=work, env=env, check=True)
    subprocess.run(["git", "commit", "-qm", "base"], cwd=work, env=env, check=True)
    base = subprocess.run(["git", "rev-parse", "HEAD"], cwd=work, env=env,
                          capture_output=True, text=True, check=True).stdout.strip()
    domain = work / "crates" / "domain" / "src" / "lib.rs"
    domain.write_text("pub fn x() { /* owned change */ }\n", encoding="utf-8")
    subprocess.run(["git", "add", "-A"], cwd=work, env=env, check=True)
    subprocess.run(["git", "commit", "-qm", "owned change"], cwd=work, env=env, check=True)
    head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=work, env=env,
                          capture_output=True, text=True, check=True).stdout.strip()
    if fake_cargo:
        fakebin = work / "fakebin"
        fakebin.mkdir()
        fake = fakebin / "cargo"
        fake.write_text("#!/bin/sh\necho 'fake cargo failure' >&2\nexit 1\n", encoding="utf-8")
        fake.chmod(0o755)
        env["PATH"] = f"{fakebin}:{env['PATH']}"
    outfile = work / "github-output.txt"
    summary = work / "summary.md"
    outfile.write_text("", encoding="utf-8")
    summary.write_text("", encoding="utf-8")
    run_env = {
        **env,
        "EVENT_NAME": "pull_request",
        "PR_BASE": base, "PR_HEAD": head,
        "PUSH_BEFORE": base, "PUSH_HEAD": head,
        "MQ_BASE": base, "MQ_HEAD": head, "MQ_BASE_REF": "refs/heads/main",
        "GITHUB_OUTPUT": str(outfile),
        "GITHUB_STEP_SUMMARY": str(summary),
    }
    cp = subprocess.run(["bash", "classify.sh"], cwd=work, env=run_env,
                        capture_output=True, text=True, check=False)
    values = {}
    for line in outfile.read_text(encoding="utf-8").splitlines():
        if "=" in line:
            key, value = line.split("=", 1)
            values[key] = value
    return cp, values, summary.read_text(encoding="utf-8")


# ci-followup.classify.2 — an owned single-package diff yields an affected plan with packages.
cp, values, _summary = make_repo("classify-affected")
if cp.returncode != 0:
    fail(f"classify.2 fixture exited {cp.returncode}: {cp.stdout[-300:]}{cp.stderr[-300:]}")
elif values.get("shard_plan", "full") == "full" or not values.get("shard_plan", "").startswith("affected:"):
    fail(f"classify.2 owned diff silently fell back to full: {values}")
else:
    try:
        packages = json.loads(values.get("shard_packages") or "[]")
    except json.JSONDecodeError as exc:
        packages = []
        fail(f"classify.2 shard_packages is not JSON: {exc}")
    if values.get("shard_of") != values.get("shard_plan", "").split(":")[-1]:
        fail(f"classify.2 shard_of {values.get('shard_of')} disagrees with plan {values.get('shard_plan')}")
    if "conveyor-domain" not in packages or "conveyor-server" not in packages:
        fail(f"classify.2 selected packages missing the affected closure: {packages}")
    if "::warning title=classify affected selection fallback::" in cp.stdout:
        fail("classify.2 emitted a fallback warning for a readable owned diff")
if not problems:
    print("ok: ci-followup.classify.2 a readable owned single-package diff yields an affected plan with the selected packages")

# ci-followup.classify.3 — a failing or empty selection is surfaced and the full defaults stand.
phase2 = []
for name, kwargs, want_reason in (
    ("classify-failing", {"fake_cargo": True}, "affected.py exited 2"),
    ("classify-empty", {"no_selection": True}, "affected.py emitted no selection"),
):
    cp, values, summary = make_repo(name, **kwargs)
    joined = cp.stdout + cp.stderr
    if cp.returncode != 0:
        fail(f"classify.3 {name} classify exited {cp.returncode}: {joined[-300:]}")
    for key, want in (
        ("shard_plan", "full"),
        ("shard_of", "4"),
        ("shard_matrix", '{"shard":[1,2,3,4]}'),
        ("shard_packages", ""),
    ):
        if values.get(key) != want:
            fail(f"classify.3 {name} lost full fail-closed default {key}: got {values.get(key)!r}, want {want!r}")
    if "::warning title=classify affected selection fallback::" not in joined:
        fail(f"classify.3 {name} did not surface the fallback warning: {joined[-300:]}")
    if want_reason not in joined:
        fail(f"classify.3 {name} warning does not name the reason {want_reason!r}: {joined[-300:]}")
    if want_reason not in summary:
        fail(f"classify.3 {name} step summary does not name the reason {want_reason!r}: {summary!r}")
if problems:
    # The earlier failing cases and this phase share the same failure list.
    pass
if not any("classify.3" in p for p in problems):
    print("ok: ci-followup.classify.3 an affected-selection failure is surfaced in a warning and step summary and the full four-shard defaults stand")

if problems:
    raise SystemExit(1)
PYCLASSIFY
then
  :
else
  fail=1
fi

if [ "$fail" -ne 0 ]; then
  echo "ci_shard_contract: FAILED"
  exit 1
fi
echo "ok: CI-COST.2 checks-shard passes only shard S's package and test-target arguments and fails when it selects none"
echo "ok: CI-COST.3 a push to main skips checks-shard; checks-fast, policy, design-pack and image still run, service-image runs when no publish row is selected, and checks is green"
echo "ok: CI-COST.4 a merge_group runs the four checks-shard legs and checks-merge is red unless all four succeed"
# #2657 @verify=ci-flow.precheck.1 — a design change selects the precheck; checks-shard needs it
# and not design-pack; design-pack still selects in parallel.
# @verify=ci-flow.precheck.2 — a red precheck skips the shards and names itself; a red pack
# after the precheck passed still reds checks and leaves the shards selected.
if [ "$fail" -eq 0 ]; then
  echo "ok: ci-flow.precheck.1 a design change selects design-precheck and checks-shard needs it, not design-pack"
  echo "ok: ci-flow.precheck.2 a red design-precheck skips the shards; a red pack after shard start still reds checks"
  echo "ok: ci-flow.push-proof.3 a proven push skips the gate jobs and checks names merge-verdict"
  echo "ok: ci-flow.push-proof.4 an unproven push keeps every gate and lean-model is never skipped"
  echo "ok: ci-flow.push-proof.6 a generated-only merge queue skips checks-fast; otherwise checks-fast is required"
  echo "ok: ci-flow.early-format.2 checks-early selects the static-gate events and skips the fast paths"
  echo "ok: ci-flow.early-format.3 a failed checks-early skips checks-shard and a generated-only diff still skips shards legitimately"
  echo "ok: ci-flow.early-format.4 checks-merge names a failed checks-early; a generated-only queue run with early skipped stays green"
  echo "ok: ci-flow.early-format.5 checks names a failed checks-early and tolerates its legitimate skip"
  echo "ok: CI-LATENCY.5 doctests run in checks-doc with Postgres/Redis; checks-shard has no doctest step; checks-merge and checks require it"
  echo "ok: CI-LATENCY.1 docs-only merge_group skips shards and doctests with the valid docs-only marker while every required context reports"
fi
echo "ci_shard_contract: passed"
