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
# CI-COST.2 also pins the compile-once archive: checks-build runs `cargo nextest archive
# --locked` once, generates the runtime-balanced shard plan (#3374), uploads `nextest-archive`
# and `shard-plan` with one-day retention, and every one of the eight `checks-shard` legs
# downloads them and runs its balanced filter list without compiling.
# CI-COST.4 pins the eight-shard matrix and the queue aggregate that reds unless build + all
# eight shards + doctest job succeed.
#
# The live half of P1.1 is the delivering PR's own job list:
#   gh run view <run-id> --json jobs --jq '[.jobs[]|select(.name|startswith("checks-merge"))|.name]'
# The fixture also pins the step-level exemption on `checks-shard`: no `if:` inside that job may
# name `pull_request`, so the job cannot select and still run no tests.
# No network, no clock, no GitHub context.
#
# @verify=shard8.1 — the archive is built once and eight shards consume it (upload once, 1-day
#                     retention, balanced shard-plan artifact + filter list in every leg, no shard compile)
# @verify=shard8.2 — doctests run in their own checks-doc job against Postgres/Redis; checks-shard
#                     carries no doctest step
# @verify=CI-COST.2 — checks-shard consumes the archive with its balanced shard filter list and
#                     never compiles the workspace or selects package args
# @verify=CI-COST.3 — a push to main skips checks-shard, the other push-main gates still run,
#                     and the checks aggregate is green when they pass
# @verify=CI-COST.4 — a merge_group runs the eight checks-shard legs and checks-merge is red
#                     unless the archive build, all eight shards and doctests succeed
# @verify=ci-flow.push-proof.3 — a proven push main skips the proven gate jobs and checks names merge-verdict
# @verify=ci-flow.push-proof.4 — an unproven push keeps every gate and lean-model is never skipped
# @verify=ci-flow.push-proof.6 — a generated-only merge_group skip of checks-fast is accepted; otherwise it is required
# @verify=ci-flow.affected-shards.5 — every code run keeps the full eight-leg plan and the
#                                      plan marker names the expected set; mutation controls
#                                      dropping a planned leg, changing the plan or an unknown
#                                      plan are refused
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
# @verify=ci-followup.classify.2 — an owned diff emits the full eight-shard plan (no affected selection)
# @verify=ci-followup.classify.3 — classify emits the full eight-shard defaults even when the diff metadata is unusable
# @verify=MQLAT-RES.3 — the shard contract passes, the eight-leg matrix is unchanged, the per-shard
#                        setup runs in parallel and the merge_group peak concurrency stays within the
#                        Free org's 20-job cap (checks-build starts at classify; #4509)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

WF=.github/workflows/ci-public.yml
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fail=0
export DOCS_ONLY=false GENERATED_ONLY=false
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
build_condition, _ = job_condition("checks-build")
build_cache_condition, _ = job_condition("checks-build-cache")
doc_condition, doc_end = job_condition("checks-doc")
merge_condition, _merge_end = job_condition("checks-merge")
checks_fast_condition, _ = job_condition("checks-fast")
checks_early_condition, _ = job_condition("checks-early")
policy_condition, _ = job_condition("policy")
design_precheck_condition, _ = job_condition("design-precheck")
design_pack_condition, _ = job_condition("design-pack")
secret_scan_condition, _ = job_condition("secret-scan")
no_private_refs_condition, _ = job_condition("no-private-refs")
lean_model_condition, _ = job_condition("lean-model")
wp_evidence_condition, wp_evidence_end = job_condition("wp-evidence-github")
image_condition, _ = job_condition("image")
service_image_condition, _ = job_condition("service-image")
publish_images_condition, _ = job_condition("publish-service-images")

# #4451: a changed named-test receipt is compared with GitHub, with a read-only token, and `checks`
# reads the result.
wp_evidence_start = next(i for i, line in enumerate(lines) if line.strip() == "wp-evidence-github:")
wp_evidence_text = "\n".join(lines[wp_evidence_start:wp_evidence_end])
if "    permissions:\n      contents: read\n      actions: read\n    steps:" not in wp_evidence_text:
    fail("wp-evidence-github must hold exactly contents: read and actions: read")
if 'run: python3 -I scripts/ci/wp_evidence_github.py --base "$PR_BASE" --head "$PR_HEAD"' not in wp_evidence_text:
    fail("wp-evidence-github does not compare the receipts of the pull request")
if "continue-on-error" in wp_evidence_text:
    fail("wp-evidence-github must not be allowed to fail")
if not re.search(r"^    needs: \[[^\]]*\bwp-evidence-github\b", workflow_text.split("\n  checks:\n", 1)[1], re.M):
    fail("checks does not depend on wp-evidence-github")

# #1893: `checks-merge` is the queue's thin aggregate over the archive build, shards and doctests.
merge_start = next(
    i for i, line in enumerate(lines) if line.strip() == "checks-merge:"
)
merge_block = lines[merge_start:_merge_end]
merge_text = "\n".join(merge_block)
if "needs: [classify, policy, checks-build, checks-shard, checks-doc, checks-early, shard-plan]" not in merge_text:
    fail("checks-merge does not depend on checks-build, checks-shard, checks-doc, checks-early and shard-plan")
if "gate-affected.sh" in merge_text or "nextest" in merge_text or "cargo " in merge_text:
    fail("checks-merge still carries a compile/gate step; it must be a thin aggregate")

# #1893: classify emits the full eight-shard plan, the scan marker job names the expected shard
# set, and no job selects packages or affected shards.
for needle, message in (
    ("shard_plan: ${{ steps.classify.outputs.shard_plan }}",
     "classify does not emit shard_plan"),
    ("shard_of: ${{ steps.classify.outputs.shard_of }}",
     "classify does not emit shard_of"),
    ("shard_matrix: ${{ steps.classify.outputs.shard_matrix }}",
     "classify does not emit shard_matrix"),
    ("shard_plan_matrix: ${{ steps.classify.outputs.shard_plan_matrix }}",
     "classify does not emit shard_plan_matrix"),
    ("name: shard-plan (${{ matrix.label }})",
     "the shard-plan marker job does not name the plan label"),
    ("matrix: ${{ fromJSON(needs.classify.outputs.shard_plan_matrix) }}",
     "the shard-plan marker job matrix is not from classify"),
):
    if needle not in workflow_text:
        fail(message)
if "shard_packages" in workflow_text:
    fail("the workflow still references shard_packages; the compile-once archive has no package split")
if "shard_packages.py --plan" in workflow_text:
    fail("classify still builds a package-partitioned shard plan")

# No `if:` inside the shard job may re-introduce a pull_request exemption: a step that skips the
# suite on a PR would make the job's selection a lie. The job ends at the next two-space key.
shard_start = next(
    i for i, line in enumerate(lines) if line.strip() == "checks-shard:"
)
shard_text = "\n".join(lines[shard_start:shard_end])
if "matrix: ${{ fromJSON(needs.classify.outputs.shard_matrix) }}" not in shard_text:
    fail("checks-shard does not take its matrix from classify's shard plan")
if re.search(r"^\s+shard:\s*\[[0-9,]+\]\s*$", shard_text, re.M):
    fail("checks-shard still hard-codes the matrix shards")
# #2657: the shards wait on the fast precheck, never on the full design pack. #1893: the archive
# build. #1893 shard8.2: the doc job never depends on checks-build.
if "needs: [classify, policy, no-private-refs, design-precheck, checks-early, shard-plan, checks-build]" not in shard_text:
    fail("checks-shard does not need design-precheck, checks-early, shard-plan and checks-build")
if "(needs.checks-early.result == 'success' || needs.checks-early.result == 'skipped')" not in shard_condition:
    fail("checks-shard does not gate on checks-early success/skipped")
if "needs.shard-plan.result == 'success'" not in (shard_condition or ""):
    fail("checks-shard does not require the shard-plan marker job to succeed")
if "needs.checks-build.result == 'success'" not in (shard_condition or ""):
    fail("checks-shard does not gate on checks-build success")
if "needs.design-pack.result" in shard_condition:
    fail("checks-shard still waits on the full design-pack")
exemptions = [
    f"line {shard_start + 1 + offset}: {line.strip()}"
    for offset, line in enumerate(lines[shard_start:shard_end])
    if line.strip().startswith("if:") and "pull_request" in line
]
if exemptions:
    fail("a checks-shard `if:` still exempts pull_request: " + "; ".join(exemptions))

# CI-LATENCY.5: doctests live in their own checks-doc job, not inside checks-shard (shard 1).
doc_start = next(i for i, line in enumerate(lines) if line.strip() == "checks-doc:")
doc_text = "\n".join(lines[doc_start:doc_end])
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
# #3374: the push-main cache seed only runs on a non-docs, non-generated push to main.
for clause in (
    "!github.event.repository.private",
    "github.event_name == 'push'",
    "github.ref == 'refs/heads/main'",
    "needs.classify.result == 'success'",
    "needs.classify.outputs.docs_only != 'true'",
    "needs.classify.outputs.generated_only != 'true'",
):
    if clause not in (build_cache_condition or ""):
        fail(f"checks-build-cache condition lacks {clause!r}")
if not re.search(r"^    needs: \[[^\]]*checks-build-cache", checks_block_text, re.M):
    fail("checks does not depend on checks-build-cache")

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
            "checks-build-cache": build_cache_condition,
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
    if line.strip() == "- name: the queue's archive build, shards and doctests passed"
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
    # #2635: a push to main skips the shard suite: the merge queue already proved it on
    # the merged tree, and merge-verdict verifies the push against that queue run.
    ("checks-shard", "a push skips checks-shard", False, "false", "false", "push", False),
    ("checks-shard", "a generated-only push skips checks-shard too", False, "false", "true", "push", False),
    # #1893: checks-build and checks-doc select the same code events as checks-shard.
    ("checks-build", "a code pull request selects checks-build", False, "false", "false", "pull_request", True),
    ("checks-build", "a docs-only pull request skips checks-build", False, "true", "false", "pull_request", False),
    ("checks-build", "a generated-only pull request skips checks-build", False, "false", "true", "pull_request", False),
    ("checks-build", "a push skips checks-build", False, "false", "false", "push", False),
    ("checks-build", "a merge_group selects checks-build", False, "false", "false", "merge_group", True),
    ("checks-build", "a generated-only merge_group skips checks-build", False, "false", "true", "merge_group", False),
    ("checks-build", "a workflow_dispatch selects checks-build", False, "false", "false", "workflow_dispatch", True),
    ("checks-build", "a private repository skips checks-build", True, "false", "false", "pull_request", False),
    ("checks-doc", "a code pull request selects checks-doc", False, "false", "false", "pull_request", True),
    ("checks-doc", "a docs-only pull request skips checks-doc", False, "true", "false", "pull_request", False),
    ("checks-doc", "a docs-only merge_group skips checks-doc", False, "true", "false", "merge_group", False),
    ("checks-doc", "a generated-only pull request skips checks-doc", False, "false", "true", "pull_request", False),
    ("checks-doc", "a push skips checks-doc", False, "false", "false", "push", False),
    ("checks-doc", "a merge_group selects checks-doc", False, "false", "false", "merge_group", True),
    ("checks-doc", "a generated-only merge_group skips checks-doc", False, "false", "true", "merge_group", False),
    ("checks-doc", "a workflow_dispatch selects checks-doc", False, "false", "false", "workflow_dispatch", True),
    ("checks-doc", "a private repository skips checks-doc", True, "false", "false", "pull_request", False),
    # #1893: a failed checks-build skips checks-shard (shard8.1).
    (
        "checks-shard",
        "a failed checks-build skips checks-shard",
        False,
        "false",
        "false",
        "pull_request",
        False,
        "success",
        "success",
        "success",
        "success",
        "success",
        "failure",
    ),
    # #4509: checks-build no longer waits on each cheap gate; it starts at classify's verdict,
    # and the gates still skip `checks-shard` (cases above) and red `checks-merge`/`checks`.
    (
        "checks-build",
        "a failed checks-early still selects checks-build (the shards gate on it)",
        False,
        "false",
        "false",
        "pull_request",
        True,
        "success",
        "success",
        "success",
        "failure",
    ),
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
    # #3374: the push-main cache-seeding job runs only on a non-docs, non-generated push to main.
    ("checks-build-cache", "a main push selects checks-build-cache", False, "false", "false", "push", True),
    ("checks-build-cache", "a pull request skips checks-build-cache", False, "false", "false", "pull_request", False),
    ("checks-build-cache", "a merge_group skips checks-build-cache", False, "false", "false", "merge_group", False),
    ("checks-build-cache", "a docs-only main push skips checks-build-cache", False, "true", "false", "push", False),
    ("checks-build-cache", "a generated-only main push skips checks-build-cache", False, "false", "true", "push", False),
    ("checks-build-cache", "a private repository skips checks-build-cache", True, "false", "false", "push", False),
]
for name, overrides, want in (
    ("a pull request that changes a receipt", {}, True),
    ("a docs-only pull request that changes a receipt",
     {"needs.classify.outputs.docs_only": "true", "needs.classify.outputs.generated_only": "true"}, True),
    ("a pull request that changes no receipt", {"needs.classify.outputs.wp_evidence_needed": "false"}, False),
    ("a body edit", {"github.event.action": "edited"}, False),
    ("a merge_group", {"github.event_name": "merge_group"}, False),
    ("a push", {"github.event_name": "push"}, False),
    ("a private repository", {"github.event.repository.private": True}, False),
):
    got = evaluate(wp_evidence_condition, {
        "github.event.repository.private": False,
        "github.event_name": "pull_request",
        "github.event.action": "synchronize",
        "needs.classify.outputs.wp_evidence_needed": "true",
        **overrides,
    })
    if got is not want:
        fail(f"wp-evidence-github on {name}: expected {want}, got {got}")
    print(f"ok: wp-evidence-github on {name}: {'runs' if want else 'skips'}")
conditions = {
    "checks-shard": shard_condition,
    "checks-build": build_condition,
    "checks-build-cache": build_cache_condition,
    "checks-doc": doc_condition,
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
        "github.event.action": "opened",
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
        "needs.checks-build.result": contract[5] if len(contract) > 5 else "success",
        "needs.policy.result": "success",
        "needs.no-private-refs.result": "success",
    }
    actual = evaluate(conditions[job], case)
    if actual != expected:
        print(f"FAIL: {name}: expected {expected}, got {actual}")
        problems += 1
    else:
        print(f"ok: {name}")
    # #3561: a pull_request `edited` run skips every code gate; only classify/pr-contract/checks
    # run, so each of these job conditions is false whatever the event.
    edited = evaluate(conditions[job], dict(case, **{"github.event.action": "edited"}))
    if edited is not False:
        print(f"FAIL: {name}: a PR body edit must skip {job}, got {edited}")
        problems += 1
    else:
        print(f"ok: a PR body edit skips {job} ({name})")
def base_case(event: str = "push", **overrides):
    case = {
        "github.event.repository.private": False,
        "needs.classify.result": "success",
        "needs.classify.outputs.docs_only": "false",
        "needs.classify.outputs.generated_only": "false",
        "github.event_name": event,
        "github.event.action": "opened",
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
        "needs.checks-build.result": "success",
        "needs.policy.result": "success",
        "needs.no-private-refs.result": "success",
    }
    case.update(overrides)
    return case

# The cache-seeding job is a main-branch push job: another ref must not select it.
for ref, want in (("refs/heads/main", True), ("refs/heads/release", False)):
    actual = evaluate(conditions["checks-build-cache"], base_case(event="push", **{"github.ref": ref}))
    if actual != want:
        print(f"FAIL: checks-build-cache ref {ref}: expected {want}, got {actual}")
        problems += 1
    else:
        print(f"ok: checks-build-cache push ref {ref} -> {want}")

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
  VERIFY_KEY_RESULT=skipped
  BUILD_RESULT=success
  BUILD_CACHE_RESULT=skipped
  SHARD_RESULT=skipped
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
  SECRET_SCAN_RESULT=success
  IMAGE_RESULT=skipped
  SERVICE_IMAGE_RESULT=skipped
  SHARD_PLAN_RESULT=success
  SHARD_PLAN=full
  SHARD_OF=8
  WP_EVIDENCE_RESULT=skipped
  WP_EVIDENCE_NEEDED=false
)

# #4451: a changed receipt that GitHub does not confirm blocks, also on a docs-only or generated-only
# pull request; a skip is legitimate only when no receipt changed.
for only in DOCS_ONLY GENERATED_ONLY SHARD_RESULT; do
  value=true
  [ "$only" = SHARD_RESULT ] && value=success
  for result in failure cancelled skipped ""; do
    run_case 1 "a changed receipt whose comparison is '${result}' is red ($only=$value)" \
      "wp-evidence-github finished '${result}'" \
      "${BASE[@]}" "$only=$value" WP_EVIDENCE_NEEDED=true "WP_EVIDENCE_RESULT=${result}"
  done
  run_case 1 "an unknown receipt verdict is not a legitimate skip ($only=$value)" "wp-evidence-github finished 'skipped'" \
    "${BASE[@]}" "$only=$value" WP_EVIDENCE_NEEDED=
  run_case 0 "a changed receipt that GitHub confirms is green ($only=$value)" "" \
    "${BASE[@]}" "$only=$value" WP_EVIDENCE_NEEDED=true WP_EVIDENCE_RESULT=success
  run_case 0 "a skipped comparison is green when no receipt changed ($only=$value)" "" "${BASE[@]}" "$only=$value"
done
run_case 0 "a merge_group skips the receipt comparison, also when a receipt is queued" "merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped WP_EVIDENCE_NEEDED=true

run_case 1 "a failed verify-key gap job reds checks and names itself" "verify-key" "${BASE[@]}" VERIFY_KEY_RESULT=failure
run_case 0 "a skipped verify-key gap job is legitimate on a docs-only PR" "" "${BASE[@]}" DOCS_ONLY=true VERIFY_KEY_RESULT=skipped
run_case 1 "a PR whose shards were skipped is red" "checks-shard" "${BASE[@]}"
# The shard now waits on the fast gates (#B3), so a skip must name the upstream cause.
# @verify=ci-throughput.3
run_case 1 "a skipped shard names the failed fast gate" "policy failed and its report could not be read" \
  "${BASE[@]}" POLICY_RESULT=failure
run_case 0 "a PR whose shards passed is green" "" "${BASE[@]}" SHARD_RESULT=success
# #4353: a later `edited` run posts `skipped` over these required contexts, so `checks` reads them.
for required in SECRET_SCAN:secret-scan IMAGE:image SERVICE_IMAGE:service-image; do
  for result in failure cancelled; do
    run_case 1 "a PR whose ${required#*:} job is ${result} is red" "${required#*:} finished '${result}'" \
      "${BASE[@]}" SHARD_RESULT=success "${required%%:*}_RESULT=${result}"
  done
done
run_case 1 "a docs-only PR still fails a red secret-scan" "secret-scan" \
  "${BASE[@]}" DOCS_ONLY=true SECRET_SCAN_RESULT=failure
# #3374: checks-build-cache is skipped on a PR and must be green when it is the seed job; a
# failed seed is red and named instead of silently leaving the merge queue cold.
run_case 0 "a skipped checks-build-cache is legitimate on a PR" "" "${BASE[@]}" SHARD_RESULT=success
run_case 1 "a failed checks-build-cache is red and named" "checks-build-cache" \
  "${BASE[@]}" SHARD_RESULT=success BUILD_CACHE_RESULT=failure
run_case 0 "a cancelled checks-build-cache is tolerated" "" \
  "${BASE[@]}" SHARD_RESULT=success BUILD_CACHE_RESULT=cancelled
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
run_case 0 "a push whose build and doctest jobs were skipped is green" \
  "push: checks-shard skipped" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped \
  BUILD_RESULT=skipped DOC_RESULT=skipped
run_case 0 "a workflow_dispatch with scenario-attest skipped is green" "" \
  "${BASE[@]}" EVENT_NAME=workflow_dispatch SHARD_RESULT=success \
  PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped
run_case 1 "a workflow_dispatch with a failed scenario-attest is red" "scenario-attest" \
  "${BASE[@]}" EVENT_NAME=workflow_dispatch SHARD_RESULT=success \
  PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=failure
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

# #1893: the required aggregate requires the plan marker on non-push events; a full plan with
# eight legs is green; a missing/unknown marker or a wrong count is red and named.
run_case 0 "a PR with a full eight-shard plan marker is green" "" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_case 0 "a merge_group with a full eight-shard plan marker is green" "merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_case 1 "a PR whose shard-plan marker failed is red and named" "shard-plan" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN_RESULT=failure
run_case 1 "a PR with an unknown shard plan is red and named" "unknown shard plan" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN=affected:2
run_case 1 "a full shard plan with the wrong shard count is red and named" "full shard plan" \
  "${BASE[@]}" SHARD_RESULT=success SHARD_PLAN=full SHARD_OF=4
run_case 1 "a docs-only PR with a failed shard-plan is red and named" "shard-plan" \
  "${BASE[@]}" DOCS_ONLY=true SHARD_RESULT=skipped SHARD_PLAN_RESULT=failure
run_case 1 "a generated-only PR with a failed shard-plan is red and named" "shard-plan" \
  "${BASE[@]}" GENERATED_ONLY=true SHARD_RESULT=skipped SHARD_PLAN_RESULT=failure
# #1893: the code PR / queue aggregate requires build and doctest results too.
run_case 1 "a PR whose archive build failed is red and named" "checks-build" \
  "${BASE[@]}" BUILD_RESULT=failure SHARD_RESULT=success
run_case 1 "a PR whose doctest job failed is red and named" "checks-doc" \
  "${BASE[@]}" DOC_RESULT=failure SHARD_RESULT=success
run_case 1 "a PR whose archive build was skipped names checks-build" "checks-build" \
  "${BASE[@]}" BUILD_RESULT=skipped SHARD_RESULT=skipped
run_case 1 "a PR whose doctest job was skipped names checks-doc" "checks-doc" \
  "${BASE[@]}" DOC_RESULT=skipped SHARD_RESULT=success
run_case 1 "a merge_group whose archive build failed is red and named" "checks-build" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped BUILD_RESULT=failure SHARD_RESULT=success
run_case 1 "a merge_group whose doctest job failed is red and named" "checks-doc" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped DOC_RESULT=failure SHARD_RESULT=success
run_case 1 "a push whose archive build failed is red and named" "checks-build" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped BUILD_RESULT=failure
run_case 1 "a push whose doctest job failed is red and named" "checks-doc" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped DOC_RESULT=failure

# CI-LATENCY.1 / CI-LATENCY.5: docs-only merge_group and checks-doc on the required aggregate.
run_case 0 "a docs-only merge_group with valid docs-only marker and skipped shards/docs is green" "docs-only merge queue" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=skipped FAST_RESULT=skipped EARLY_RESULT=skipped BUILD_RESULT=skipped \
  SHARD_PLAN=docs-only SHARD_PLAN_RESULT=skipped SHARD_OF=8 SCENARIO_RESULT=skipped
run_case 1 "a docs-only merge_group with a failed checks-doc is red and named" "checks-doc" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=failure FAST_RESULT=skipped EARLY_RESULT=skipped BUILD_RESULT=skipped \
  SHARD_PLAN=docs-only SHARD_PLAN_RESULT=skipped SHARD_OF=8 SCENARIO_RESULT=skipped
run_case 1 "a docs-only merge_group with a failed checks-merge is red and named" "checks-merge" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=failure PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=skipped FAST_RESULT=skipped EARLY_RESULT=skipped BUILD_RESULT=skipped \
  SHARD_PLAN=docs-only SHARD_PLAN_RESULT=skipped SHARD_OF=8 SCENARIO_RESULT=skipped
run_case 1 "a docs-only merge_group without the docs-only marker is red" "shard-plan" \
  "${BASE[@]}" EVENT_NAME=merge_group DOCS_ONLY=true CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=skipped DOC_RESULT=skipped FAST_RESULT=skipped EARLY_RESULT=skipped BUILD_RESULT=skipped \
  SHARD_PLAN=full SHARD_PLAN_RESULT=skipped SHARD_OF=8 SCENARIO_RESULT=skipped
run_case 1 "a merge_group code run with a failed checks-doc is red and named" "checks-doc" \
  "${BASE[@]}" EVENT_NAME=merge_group CHECKS_MERGE_RESULT=success PR_CONTRACT_RESULT=skipped \
  SHARD_RESULT=success DOC_RESULT=failure SHARD_PLAN=full SHARD_PLAN_RESULT=success SHARD_OF=8
run_case 1 "a PR code run with a failed checks-doc is red and named" "checks-doc" \
  "${BASE[@]}" SHARD_RESULT=success DOC_RESULT=failure
run_case 0 "a push with checks-doc skipped is green" "push: checks-shard skipped" \
  "${BASE[@]}" EVENT_NAME=push PR_CONTRACT_RESULT=skipped SCENARIO_RESULT=skipped DOC_RESULT=skipped

# #1893: the queue's thin aggregate requires the archive build, all eight shards and the
# doctest job to pass. #2635 CI-COST.4: the eight matrix legs (full plan) run on the merged
# tree and their aggregate, `checks-merge`, is red unless all succeed.
run_script_case "$tmp/merge_aggregate.sh" 0 "a merge_group whose shards passed is green" "" \
  BUILD_RESULT=success SHARD_RESULT=success DOC_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose archive build failed is red" "checks-build" \
  BUILD_RESULT=failure SHARD_RESULT=success DOC_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose shards failed is red" "checks-shard" \
  BUILD_RESULT=success SHARD_RESULT=failure DOC_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose doctest job failed is red" "checks-doc" \
  BUILD_RESULT=success SHARD_RESULT=success DOC_RESULT=failure EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose shards were skipped is red" "checks-shard" \
  BUILD_RESULT=success SHARD_RESULT=skipped DOC_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 0 "a generated-only merge_group passes with skipped jobs" "" \
  BUILD_RESULT=skipped SHARD_RESULT=skipped DOC_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=true SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a generated-only merge_group with a failed shard-plan is red" "shard-plan" \
  BUILD_RESULT=skipped SHARD_RESULT=skipped DOC_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=true SHARD_PLAN_RESULT=failure SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group with a failed shard-plan is red" "shard-plan" \
  BUILD_RESULT=success SHARD_RESULT=success DOC_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=failure SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group with an unknown shard plan is red" "unknown shard plan" \
  BUILD_RESULT=success SHARD_RESULT=success DOC_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=affected:2 SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group full plan with the wrong count is red" "full shard plan" \
  BUILD_RESULT=success SHARD_RESULT=success DOC_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=4
# CI-LATENCY.1 / CI-LATENCY.5: docs-only merge_group aggregate cases.
run_script_case "$tmp/merge_aggregate.sh" 0 "a docs-only merge_group passes with docs-only marker and skipped shard/doc" "" \
  DOCS_ONLY=true DOC_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=docs-only SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a docs-only merge_group with a failed checks-doc is red" "checks-doc" \
  DOCS_ONLY=true DOC_RESULT=failure SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=docs-only SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a docs-only merge_group without the docs-only marker is red" "shard-plan" \
  DOCS_ONLY=true DOC_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a docs-only marker on a non-docs-only diff is red" "non-docs-only" \
  DOCS_ONLY=false DOC_RESULT=skipped SHARD_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=false SHARD_PLAN_RESULT=skipped SHARD_PLAN=docs-only SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a code merge_group with a failed checks-doc is red" "checks-doc" \
  DOCS_ONLY=false BUILD_RESULT=success DOC_RESULT=failure SHARD_RESULT=success EARLY_RESULT=success GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8

# #2804: the queue aggregate names a failed checks-early; a generated-only queue run with
# checks-early skipped stays green.
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose checks-early failed is red and named" \
  "checks-early finished 'failure'" \
  BUILD_RESULT=success SHARD_RESULT=skipped DOC_RESULT=success EARLY_RESULT=failure GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 1 "a merge_group whose checks-early was cancelled is red and named" \
  "checks-early" \
  BUILD_RESULT=success SHARD_RESULT=skipped DOC_RESULT=success EARLY_RESULT=cancelled GENERATED_ONLY=false SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8
run_script_case "$tmp/merge_aggregate.sh" 0 "a generated-only merge_group with checks-early skipped is green" "" \
  BUILD_RESULT=skipped SHARD_RESULT=skipped DOC_RESULT=skipped EARLY_RESULT=skipped GENERATED_ONLY=true SHARD_PLAN_RESULT=success SHARD_PLAN=full SHARD_OF=8

# ── #1893 shard8.1/shard8.2: one archive, eight shards, separate doctests ───────────────────
if python3 - "$WF" <<'PY'
import json
import re
import sys
from pathlib import Path


def fail(message: str) -> "NoReturn":
    print(f"FAIL: shard8 {message}")
    raise SystemExit(1)


workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
lines = workflow.splitlines()


def job_block(name: str) -> list[str]:
    starts = [i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"]
    if len(starts) != 1:
        fail(f"expected one `{name}:` job, found {len(starts)}")
    start = starts[0]
    end = next(
        (
            i
            for i in range(start + 1, len(lines))
            if re.match(r"^  \S", lines[i]) and not lines[i].startswith("    ")
        ),
        len(lines),
    )
    return lines[start:end]


def active(block: list[str]) -> str:
    return "\n".join(line for line in block if not line.lstrip().startswith("#"))


build = job_block("checks-build")
# #4509: the compile starts at classify's verdict, not after the cheap gates. Measured
# 2026-12-29 on runs 52543024166 / 52549267396: policy 94–250 s + checks-early 45–50 s +
# no-private-refs 42–67 s + design-precheck 75 s pushed checks-build start out by 94–257 s.
build_needs = next(
    (line.strip() for line in build if line.strip().startswith("needs:")), ""
)
if build_needs != "needs: [classify]":
    fail(f"checks-build must need classify only (#4509), found {build_needs!r}")
build_condition_text = next(
    (line.strip() for line in build if line.strip().startswith("if:")), ""
)
for clause in (
    "needs.policy.result",
    "needs.no-private-refs.result",
    "needs.design-precheck.result",
    "needs.checks-early.result",
    "needs.shard-plan.result",
):
    if clause in build_condition_text:
        fail(f"checks-build condition still waits on {clause} (#4509)")
shard = job_block("checks-shard")
doc = job_block("checks-doc")
merge = job_block("checks-merge")
checks = job_block("checks")
build_code = active(build)
shard_code = active(shard)
doc_code = active(doc)
merge_code = active(merge)
checks_code = active(checks)

# classify defaults: full plan, eight legs, no package selection.
classify_block = workflow.split("      - id: classify", 1)[1].split("      # #2684:", 1)[0]
if 'echo "shard_plan=full"' not in classify_block:
    fail("classify default lost shard_plan=full")
if 'echo "shard_of=8"' not in classify_block:
    fail("classify default does not emit shard_of=8")
matrix_match = re.search(r"echo 'shard_matrix=(\{[^']*\})'", classify_block)
if not matrix_match:
    fail("classify default does not emit shard_matrix")
matrix = json.loads(matrix_match.group(1))
if matrix.get("shard") != [1, 2, 3, 4, 5, 6, 7, 8]:
    fail(f"classify shard_matrix is not the eight-entry matrix: {matrix}")
if "shard_packages" in classify_block:
    fail("classify still emits or builds a package-partitioned shard plan")
if "scripts/ci/affected.py" in classify_block:
    fail("classify still runs the affected shard selection")

# shard-plan marker job: full, eight legs.
plan = job_block("shard-plan")
plan_code = active(plan)
if 'not 8' not in plan_code or '"8"' not in plan_code:
    fail("shard-plan marker job does not require shard_of=8")
if "unknown shard plan" not in plan_code:
    fail("shard-plan marker job does not refuse an unknown plan")

# checks-build: one archive, pinned nextest, runtime-balanced plan, upload once with one-day retention.
for needle in (
    "cargo nextest archive --locked",
    "nextest archive --locked --profile ci",
    "--archive-file nextest-archive.tar.zst",
    "--profile ci",
    "CARGO_PROFILE_TEST_DEBUG",
    "CARGO_PROFILE_TEST_STRIP",
    "CARGO_INCREMENTAL",
    "CARGO_BUILD_JOBS",
    "actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9",
    "scripts/ci/shard_plan.py",
    "--tests \"$RUNNER_TEMP/nextest-list.json\"",
    "--weights scripts/ci/shard_runtimes.json",
    "--of 8 --out shard-plan.json",
    # #4509: the shard list comes from the binaries just built in this job (a cargo
    # fingerprint check), not from extracting the 1.47 GB archive a second time.
    "nextest list --locked --workspace --profile ci",
    "--message-format json > \"$RUNNER_TEMP/nextest-list.json\"",
    "name: shard-plan",
):
    if needle not in build_code:
        fail(f"checks-build lacks {needle!r}")
if "nextest list \\\n            --archive-file" in build_code:
    fail("checks-build still extracts the archive to list tests (#4509)")
upload_start = next((i for i, line in enumerate(build) if "upload the nextest archive" in line), None)
if upload_start is None:
    fail("checks-build has no archive upload step")
upload_text = active(build[upload_start : upload_start + 12])
for needle in (
    "name: nextest-archive",
    "path: nextest-archive.tar.zst",
    "retention-days: 1",
    # #4509: the archive is already Zstandard-compressed; store it (no Zlib) for faster upload.
    "compression-level: 0",
):
    if needle not in upload_text:
        fail(f"archive upload step lacks {needle!r}")
if build_code.count("name: nextest-archive") != 1:
    fail("checks-build names the nextest-archive artifact other than once")
archive_uploads = 0
for index, line in enumerate(lines):
    if "uses: actions/upload-artifact@" in line:
        window = "\n".join(lines[index : index + 10])
        if re.search(r"(?m)^\s+name: nextest-archive\s*$", window):
            archive_uploads += 1
if archive_uploads != 1:
    fail(f"expected exactly one upload of nextest-archive, found {archive_uploads}")

# checks-shard: every one of eight legs downloads the archive and balanced shard plan, runs its
# balanced filter list and never compiles, selects package args, or falls back to count:N/8.
if "actions/download-artifact@" not in shard_code or "name: nextest-archive" not in shard_code:
    fail("checks-shard does not download the nextest archive")
if shard_code.count("name: nextest-archive") != 1:
    fail("checks-shard does not name exactly one nextest-archive download")
if "name: shard-plan" not in shard_code:
    fail("checks-shard does not download the balanced shard-plan artifact")
if "--partition" in shard_code or "count:${SHARD}" in shard_code or "count:N/8" in shard_code:
    fail("checks-shard still falls back to a count partition")
for needle in (
    '--archive-file "$RUNNER_TEMP/nextest-archive.tar.zst"',
    '--workspace-remap "$GITHUB_WORKSPACE"',
    'mkdir -p "$RUNNER_TEMP/nextest-archive-extract"',
    'ln -s "$RUNNER_TEMP/nextest-archive-extract/target" "$GITHUB_WORKSPACE/target"',
    '--extract-to "$RUNNER_TEMP/nextest-archive-extract"',
    'scripts/ci/shard_plan.py --plan "$RUNNER_TEMP/shard-plan.json"',
    '--shard "$SHARD" --filterset-out "$RUNNER_TEMP/shard-filter.expr"',
    'filter_expr="$(cat "$RUNNER_TEMP/shard-filter.expr")"',
    '-E "$filter_expr"',
    "--no-tests=fail",
    "SHARD: ${{ matrix.shard }}",
    "name: junit-${{ matrix.shard }}",
    "path: target/nextest/ci/junit-*.xml",
    "retention-days: 1",
):
    if needle not in shard_code:
        fail(f"checks-shard lacks {needle!r}")
shard_exec = "\n".join(
    line for line in shard_code.splitlines() if not line.strip().startswith("- name:")
)
if re.search(r"\bcargo\s+(?:build|test|nextest|clippy|fmt|audit|run)\b", shard_exec):
    fail("checks-shard still invokes a compiling cargo command")
if "nextest archive" in shard_exec or "--locked" in shard_exec:
    fail("checks-shard still runs a cargo compile/archive step")
if "shard_packages" in shard_code or "--packages" in shard_code:
    fail("checks-shard still generates package-partitioned arguments")
if "nextest run" not in shard_code:
    fail("checks-shard does not run nextest against the archive")
if 'matrix: ${{ fromJSON(needs.classify.outputs.shard_matrix) }}' not in shard_code:
    fail("checks-shard matrix is not from classify")

# #4509: the per-shard fixed setup runs in the background/parallel instead of four serial
# steps (media 17.6 s + Postgres/Redis 15.6 s + RustFS 11.2 s + archive download 39 s,
# measured run 52543024166). The service setup script is written and launched in the start
# step, overlaps the toolchain and downloads, and is awaited before `disk account (before
# the suite)`; the old serial media/RustFS steps are gone. The matrix stays eight legs.
if "start-shard-services.sh" not in shard_code or "nohup" not in shard_code:
    fail("checks-shard does not launch the shard services setup in the background (#4509)")
if "wait for shard services and media prerequisites" not in shard_code:
    fail("checks-shard does not wait for the background services setup (#4509)")
if "- name: install media test prerequisites" in shard_code:
    fail("checks-shard still runs the media install as a serial step (#4509)")
if "- name: start RustFS" in shard_code:
    fail("checks-shard still runs RustFS as a separate serial step (#4509)")
for needle in (
    "apt-get install -y --no-install-recommends ffmpeg",
    "RUSTFS_SSE_S3_MASTER_KEY",
    "docker-pull-retry.sh \"$PG_IMAGE\" \"$REDIS_IMAGE\"",
    "docker-pull-retry.sh \"$RUSTFS_IMAGE\"",
    "docker run -d --rm --name ci-rustfs",
):
    if needle not in shard_code:
        fail(f"checks-shard parallel setup lacks {needle!r} (#4509)")
shard_step_names = [
    line.strip()
    for line in shard
    if line.lstrip().startswith("- name:")
]
wait_at = next(
    (i for i, name in enumerate(shard_step_names) if "wait for shard services" in name), None
)
run_at = next(
    (i for i, name in enumerate(shard_step_names) if name.startswith("- name: nextest run")),
    None,
)
if wait_at is None or run_at is None or wait_at > run_at:
    fail("checks-shard does not await the shard services before the suite runs (#4509)")
# A leg-count or setup change must stay within the Free org's 20 concurrent-job cap: the
# eight archive legs are the only matrix; the setup changes add no job and no leg (measured
# peak concurrent jobs in run 52543024166 = 10, run 52549267396 = 9; the 26-min shard-3 wait
# in 52549267396 came from other org workflows filling the shared cap, not from this job).
if matrix.get("shard") != [1, 2, 3, 4, 5, 6, 7, 8]:
    fail("checks-shard leg count changed away from the eight-leg matrix (#4509)")
if "matrix:" in shard_code and shard_code.count("  matrix:") > 1:
    fail("checks-shard added a second matrix (#4509)")
# shard8.2: no doctest step in checks-shard.
if "--doc" in shard_code or "doctest" in shard_code.lower():
    fail("checks-shard still carries a doctest step")

# shard8.2: checks-doc runs the doctests in its own job against Postgres and Redis.
if "cargo test --doc --locked" not in doc_code:
    fail("checks-doc does not run cargo test --doc --locked")
for needle in (
    "start Postgres 19 and Redis",
    "docker run -d --rm --name ci-doc-pg",
    "ci-doc-redis",
    "ci-doc-redis-private",
    "TEST_DATABASE_URL: postgres://postgres:postgres@127.0.0.1:5432/postgres",
    "REDIS_URL: redis://127.0.0.1:6379/",
    "TEST_REDIS_PRIVATE_URL: redis://127.0.0.1:6380/",
):
    if needle not in doc_code:
        fail(f"checks-doc lacks {needle!r}")
doc_needs = re.search(r"(?m)^    needs:\s*(\[[^\]]*\])", "\n".join(doc))
if doc_needs is None:
    fail("checks-doc has no needs line")
if "checks-build" in doc_needs.group(1):
    fail("checks-doc depends on checks-build; it must not")
if "timeout-minutes:" not in "\n".join(doc):
    fail("checks-doc has no timeout-minutes")


# same gating/event selection as checks-shard (minus the checks-build need).
def first_if(block: list[str]) -> str:
    line = next((l for l in block if l.lstrip().startswith("if:")), None)
    if line is None:
        fail("job has no if")
    return line.strip()


shard_if = first_if(shard)
doc_if = first_if(doc)
if shard_if.replace(" && needs.checks-build.result == 'success'", "") != doc_if:
    fail("checks-doc condition differs from checks-shard (apart from checks-build)")

# checks-merge thin aggregate over build + shards + doctests.
merge_needs = re.search(r"(?m)^    needs:\s*\[([^\]]*)\]", "\n".join(merge))
if merge_needs is None:
    fail("checks-merge has no needs line")
for need in ("checks-build", "checks-shard", "checks-doc", "shard-plan"):
    if need not in merge_needs.group(1):
        fail(f"checks-merge does not need {need}")
for forbidden in ("gate-affected.sh", "nextest", "cargo "):
    if forbidden in merge_code:
        fail(f"checks-merge carries a compile/gate step: {forbidden!r}")
for needle in (
    "checks-build finished",
    "checks-shard finished",
    "checks-doc finished",
    "not 8",
):
    if needle not in merge_code:
        fail(f"checks-merge aggregate does not name {needle!r}")

# checks aggregate needs build + shards + doctests and consults their results.
checks_needs = re.search(r"(?m)^    needs:\s*\[([^\]]*)\]", "\n".join(checks))
if checks_needs is None:
    fail("checks has no needs line")
for need in ("checks-build", "checks-build-cache", "checks-shard", "checks-doc"):
    if need not in checks_needs.group(1):
        fail(f"checks aggregate does not need {need}")
for needle in (
    "BUILD_RESULT: ${{ needs.checks-build.result }}",
    "BUILD_CACHE_RESULT: ${{ needs.checks-build-cache.result }}",
    "SHARD_RESULT: ${{ needs.checks-shard.result }}",
    "DOC_RESULT: ${{ needs.checks-doc.result }}",
    "checks-build finished",
    "checks-build-cache finished",
    "checks-doc finished",
    "not 8",
):
    if needle not in checks_code:
        fail(f"checks aggregate lacks {needle!r}")


# Mutation controls: the assertions above must refuse each removed clause.
def violations(text: str) -> list[str]:
    out = []
    if "--partition" in text:
        out.append("partition")
    if '            -E "$filter_expr" \\\n' not in text:
        out.append("balanced-filter")
    if 'scripts/ci/shard_plan.py --plan "$RUNNER_TEMP/shard-plan.json"' not in text:
        out.append("plan-filter")
    if "--of 8 --out shard-plan.json" not in text:
        out.append("plan-generation")
    if (
        "        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n"
        "        with:\n"
        "          name: shard-plan\n"
    ) not in text:
        out.append("plan-download")
    if "nextest archive --locked --profile ci" not in text:
        out.append("archive")
    if "retention-days: 1" not in text:
        out.append("retention")
    if "cargo test --doc --locked" not in text:
        out.append("doctest")
    if 'mkdir -p "$RUNNER_TEMP/nextest-archive-extract"' not in text:
        out.append("extract-dir")
    if 'ln -s "$RUNNER_TEMP/nextest-archive-extract/target" "$GITHUB_WORKSPACE/target"' not in text:
        out.append("target-link")
    return out


if violations(workflow) != []:
    fail("the positive workflow sanity check failed")
mutants = {
    "count:N/8 fallback restored": workflow.replace(
        '            -E "$filter_expr" \\\n',
        '            -E "$filter_expr" \\\n            --partition "count:${SHARD}/8" \\\n',
        1,
    ),
    "balanced filter removed": workflow.replace(
        '            -E "$filter_expr" \\\n', '            -E "all()" \\\n', 1
    ),
    "shard plan generation removed": workflow.replace(
        "--of 8 --out shard-plan.json", "--of 8 --out other-plan.json", 1
    ),
    "shard plan download removed": workflow.replace(
        "        uses: actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333 # v8.0.2\n"
        "        with:\n"
        "          name: shard-plan\n",
        "",
        1,
    ),
    "archive command removed": workflow.replace("nextest archive --locked", "nextest list"),
    "archive retention drifted": workflow.replace("retention-days: 1", "retention-days: 7"),
    "doctest job command removed": workflow.replace(
        "cargo test --doc --locked", "cargo test --doc"
    ),
    "extract destination directory not created": workflow.replace(
        '          mkdir -p "$RUNNER_TEMP/nextest-archive-extract"\n', ""
    ),
    "compile-time target path not linked": workflow.replace(
        '          ln -s "$RUNNER_TEMP/nextest-archive-extract/target" "$GITHUB_WORKSPACE/target"\n',
        "",
    ),
}
for name, mutant in mutants.items():
    if mutant == workflow:
        fail(f"mutation anchor missing: {name}")
    if not violations(mutant):
        fail(f"mutation control was not refused: {name}")

print("ok: shard8.1 checks-build archives once and eight checks-shard legs consume it with the balanced shard plan and no compile")
print("ok: shard8.2 checks-doc runs cargo test --doc --locked against Postgres and Redis; checks-shard carries no doctest step")
print("ok: CI-COST.2 checks-shard consumes the archive with its balanced shard filter list and never selects package args")
print("ok: ci-flow.affected-shards.5 every code run keeps the full eight-leg plan; mutation controls refuse a drift")
PY
then
  :
else
  fail=1
fi

# ── ci-followup.classify.2/.3: classify always emits the full eight-shard plan ───────────────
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


def make_repo(name: str, unusable_range: bool = False):
    work = tmp / name
    if work.exists():
        shutil.rmtree(work)
    scripts = work / "scripts" / "ci"
    scripts.mkdir(parents=True)
    for script in ("classify_paths.py", "service-images-affected.py"):
        shutil.copy2(Path("scripts/ci") / script, scripts / script)
    (work / "classify.sh").write_text(extract_classify(workflow), encoding="utf-8")
    env = {
        "PATH": os.environ.get("PATH", ""),
        "HOME": os.environ.get("HOME", ""),
        "GIT_AUTHOR_NAME": "t", "GIT_AUTHOR_EMAIL": "t@example.invalid",
        "GIT_COMMITTER_NAME": "t", "GIT_COMMITTER_EMAIL": "t@example.invalid",
    }
    subprocess.run(["git", "init", "-q"], cwd=work, env=env, check=True)
    (work / "crates" / "domain" / "src").mkdir(parents=True)
    (work / "crates" / "domain" / "src" / "lib.rs").write_text("pub fn x() {}\n", encoding="utf-8")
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
    outfile = work / "github-output.txt"
    summary = work / "summary.md"
    outfile.write_text("", encoding="utf-8")
    summary.write_text("", encoding="utf-8")
    run_env = {
        **env,
        "EVENT_NAME": "pull_request",
        "PR_BASE": "" if unusable_range else base,
        "PR_HEAD": "" if unusable_range else head,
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


def check_full_plan(label: str, values: dict) -> None:
    want_matrix = json.dumps({"shard": [1, 2, 3, 4, 5, 6, 7, 8]}, separators=(",", ":"))
    for key, want in (
        ("shard_plan", "full"),
        ("shard_of", "8"),
        ("shard_matrix", want_matrix),
        ("shard_plan_matrix", '{"include":[{"label":"full"}]}'),
    ):
        if values.get(key) != want:
            fail(f"{label} lost full eight-shard output {key}: got {values.get(key)!r}, want {want!r}")
    if "shard_packages" in values:
        fail(f"{label} still emits shard_packages: {values.get('shard_packages')!r}")


# ci-followup.classify.2 — an owned single-package diff emits the full eight-shard plan.
cp, values, _summary = make_repo("classify-owned")
if cp.returncode != 0:
    fail(f"classify.2 fixture exited {cp.returncode}: {cp.stdout[-300:]}{cp.stderr[-300:]}")
else:
    check_full_plan("classify.2", values)
    joined = cp.stdout + cp.stderr
    if "::warning title=classify affected selection fallback::" in joined:
        fail("classify.2 emitted an affected-selection fallback warning")
if not any("classify.2" in p for p in problems):
    print("ok: ci-followup.classify.2 an owned diff emits the full eight-shard plan with no affected selection")

# ci-followup.classify.3 — an unusable diff still emits the full eight-shard defaults.
cp, values, _summary = make_repo("classify-unusable", unusable_range=True)
if cp.returncode != 0:
    fail(f"classify.3 fixture exited {cp.returncode}: {cp.stdout[-300:]}{cp.stderr[-300:]}")
else:
    check_full_plan("classify.3", values)
if not any("classify.3" in p for p in problems):
    print("ok: ci-followup.classify.3 an unusable diff keeps the full eight-shard defaults")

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
echo "ok: CI-COST.2 checks-shard consumes the archive with its balanced shard filter list and never compiles or selects package args"
echo "ok: CI-COST.3 a push to main skips checks-shard; checks-fast, policy, design-pack and image still run, service-image runs when no publish row is selected, and checks is green"
echo "ok: CI-COST.4 a merge_group runs the eight checks-shard legs plus checks-build and checks-doc, and checks-merge is red unless all succeed"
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
  echo "ok: MQLAT-RES.3 the shard contract passes, the eight-leg matrix is unchanged, the per-shard setup runs in parallel and the merge_group peak concurrency stays within the Free org's 20-job cap"
fi
echo "ci_shard_contract: passed"
