#!/usr/bin/env bash
# ci_static_pr.sh — acceptance harness for #4833 (static-only PR path).
#
# @verify=CISTATIC.1 any pull request including a project-branch base runs pr-static.yml fast
# @verify=CISTATIC.2 pr-static runs shell/python syntax, JSON/TOML/YAML, actionlint, signoff, contract, route and inventory checks
# @verify=CISTATIC.3 compile jobs skip on an ordinary PR; static jobs run and checks pass
# @verify=CISTATIC.4 project/tranche roll-up PRs, merge_group and an unproven push main keep the full selection
# @verify=CISTATIC.5 project-branch PRs use only pr-static and the live eight required contexts stay unchanged
# @verify=CISTATIC.6 an edited run is deferred while the suite runs and a failed contract is still refused
# @verify=CISTATIC.7 workflow inventory and branch_model CI plan describe the static path
#
# Usage: bash scripts/ci/tests/ci_static_pr.sh CISTATIC.1|..|CISTATIC.7|all
# Offline; reads the committed workflow/scripts/tests. No compile, no network.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT" || exit 2

ID="${1:-all}"
case "$ID" in
  all|CISTATIC.1|CISTATIC.2|CISTATIC.3|CISTATIC.4|CISTATIC.5|CISTATIC.6|CISTATIC.7) ;;
  *) echo "usage: $0 CISTATIC.1|CISTATIC.2|CISTATIC.3|CISTATIC.4|CISTATIC.5|CISTATIC.6|CISTATIC.7|all" >&2; exit 2 ;;
esac

want() { [ "$ID" = "all" ] || [ "$ID" = "$1" ]; }

if want CISTATIC.6; then
  out="$(bash scripts/ci/tests/pr_checks_verdict.sh 2>&1)" || {
    printf '%s\n' "$out" | tail -30 >&2
    echo "FAIL: CISTATIC.6 pr_checks_verdict fixture failed" >&2
    exit 1
  }
  printf '%s\n' "$out" | grep -q "edited: a running suite is deferred" || {
    echo "FAIL: CISTATIC.6 pr_checks_verdict fixture lacks the deferred edited-run case" >&2
    exit 1
  }
  printf '%s\n' "$out" | grep -q "edited: a bad contract blocks after a green suite" || {
    echo "FAIL: CISTATIC.6 pr_checks_verdict fixture lacks the failed-contract case" >&2
    exit 1
  }
  echo "ok: CISTATIC.6 an edited run is deferred while the suite runs and a failed contract is still refused"
  [ "$ID" = "CISTATIC.6" ] && exit 0
fi

python3 -I - "$ID" <<'PY'
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ONLY = sys.argv[1]


def wanted(case):
    return ONLY == "all" or ONLY == case


failures = []


def check(label, ok, detail=""):
    if not ok:
        failures.append(f"{label}: {detail}" if detail else label)


def read(path):
    return Path(path).read_text(encoding="utf-8")


def strip_comments(text):
    return "\n".join(
        line for line in text.splitlines() if not line.lstrip().startswith("#")
    )


pr_static = read(".github/workflows/pr-static.yml")
ci_public = read(".github/workflows/ci-public.yml")
gates = json.loads(read("scripts/ci/workflow_gates.json"))["workflows"]
REQUIRED_EIGHT = {
    "checks", "checks-fast", "no-private-refs", "secret-scan",
    "image", "service-image", "web-gate", "walk-gate",
}


def trigger_block(text, name):
    m = re.search(r"(?m)^on:\s*\n((?:[ \t].*\n|\s*\n)*)", text)
    if not m:
        return ""
    on = m.group(1)
    tm = re.search(rf"(?m)^  {re.escape(name)}:(.*(?:\n(?:    .*|\s*))*)$", on)
    return tm.group(0) if tm else ""


def jobs_text(text):
    parts = re.split(r"(?m)^jobs:\s*$", text, maxsplit=1)
    return parts[1] if len(parts) == 2 else ""


def job_names(text):
    return re.findall(r"(?m)^  ([A-Za-z0-9_-]+):\s*(?:#.*)?$", jobs_text(text))


def job_block(text, name):
    body = jobs_text(text)
    m = re.search(rf"(?m)^  {re.escape(name)}:\s*$", body)
    if not m:
        return ""
    lines = body[m.end():].splitlines()
    out = []
    for line in lines:
        if re.match(r"^  [A-Za-z0-9_-]+:\s*(?:#.*)?$", line):
            break
        out.append(line)
    return "\n".join(out)


def job_if(block):
    m = re.search(r"(?m)^    if:\s*(.+?)\s*$", block)
    return m.group(1) if m else ""


def eval_if(expr, ctx):
    e = expr.strip()
    if e.startswith("${{") and e.endswith("}}"):
        e = e[3:-2].strip()
    outputs = dict({
        "docs_only": "false",
        "generated_only": "false",
        "merge_proven": "false",
        "image_needed": "true",
        "service_image_needed": "true",
        "lean_needed": "true",
        "game_touch": "true",
        "service_matrix": '{"include":[]}',
        "shard_plan": "full",
        "shard_of": "8",
    }, **ctx.get("outputs", {}))
    results = dict({
        "policy": "success", "no-private-refs": "success", "secret-scan": "success",
        "pr-contract": "success", "checks-early": "success", "checks-fast": "success",
        "checks-lint": "success", "checks-build": "success", "checks-build-cache": "skipped",
        "checks-shard": "success", "checks-doc": "success", "shard-plan": "success",
        "walk-game-touch": "skipped", "scenario-attest": "skipped", "checks-merge": "skipped",
        "branch-model": "skipped", "lean-model": "skipped", "image": "success",
        "service-image": "success", "classify": "success",
    }, **ctx.get("results", {}))
    e = re.sub(r"github\.event\.repository\.private", lambda _: "False", e)
    e = re.sub(r"github\.event_name", lambda _: repr(ctx.get("event", "pull_request")), e)
    e = re.sub(r"github\.event\.action", lambda _: repr(ctx.get("action", "synchronize")), e)
    e = re.sub(r"github\.ref", lambda _: repr(ctx.get("ref", "refs/pull/1/merge")), e)
    e = re.sub(r"github\.event\.pull_request\.base\.ref",
               lambda _: repr(ctx.get("base", "main")), e)
    e = re.sub(r"github\.event\.pull_request\.head\.ref",
               lambda _: repr(ctx.get("head", "issue/1-demo")), e)
    e = re.sub(r"github\.event\.pull_request\.head\.repo\.full_name",
               lambda _: repr(ctx.get("head_repo", "nonagenticai/conveyor")), e)
    e = re.sub(r"github\.event\.pull_request\.number", lambda _: "1", e)
    e = re.sub(r"needs\.classify\.result", lambda _: repr(results["classify"]), e)
    e = re.sub(r"needs\.classify\.outputs\.([a-z0-9_]+)",
               lambda m: repr(outputs.get(m.group(1), "")), e)
    e = re.sub(r"needs\.([a-z0-9-]+)\.result",
               lambda m: repr(results.get(m.group(1), "skipped")), e)
    e = e.replace("always()", "True").replace("success()", "True")
    e = e.replace("failure()", "False").replace("cancelled()", "False")
    e = e.replace("&&", " and ").replace("||", " or ")
    e = re.sub(r"!(?!=)", " not ", e)
    try:
        return bool(eval(e, {"__builtins__": {}}, {}))
    except Exception as exc:  # noqa: BLE001
        raise SystemExit(f"cannot evaluate condition {expr!r}: {exc} ({e!r})")


if wanted("CISTATIC.1"):
    trig = trigger_block(pr_static, "pull_request")
    check("CISTATIC.1 pr-static triggers on pull_request", bool(trig))
    check("CISTATIC.1 no branches/paths filter on pull_request",
          not re.search(r"(?m)^\s+(branches|branches-ignore|paths|paths-ignore):", trig), trig)
    names = job_names(pr_static)
    check("CISTATIC.1 one job", names == ["pr-static"], names)
    body = strip_comments(jobs_text(pr_static))
    check("CISTATIC.1 runs on ubuntu-latest", "runs-on: ubuntu-latest" in body)
    check("CISTATIC.1 no compile/docker/browser/test suite",
          not re.search(r"\b(cargo|docker|playwright|nextest|apt-get|npm|pytest)\b", body),
          re.findall(r"\b(cargo|docker|playwright|nextest|apt-get|npm|pytest)\b", body))
    uses = re.findall(r"(?m)^\s*(?:-\s+)?uses:\s*([^\s#]+)", pr_static)
    check("CISTATIC.1 every action is SHA-pinned",
          bool(uses) and all(re.search(r"@[0-9a-f]{40}$", u) for u in uses), uses)
    check("CISTATIC.1 checkout keeps persist-credentials false",
          "persist-credentials: false" in pr_static)
    check("CISTATIC.1 no write permissions",
          not re.search(r"(?m)^\s+[a-z-]+:\s*write\s*$", strip_comments(pr_static)))
    if not failures:
        print("ok: CISTATIC.1 any pull request including a project-branch base runs the fast static workflow")

if wanted("CISTATIC.2"):
    body = strip_comments(pr_static)
    for label, needle in (
        ("shell syntax", "bash -n"),
        ("python syntax", "ast.parse"),
        ("json validity", "json.loads"),
        ("toml validity", "tomllib"),
        ("yaml validity", "yaml"),
        ("actionlint", "actionlint"),
        ("signoff", "Signed-off-by"),
        ("admission", "pr_admission.py"),
        ("pr contract", "pr_contract.py"),
        ("branch route", "pr_route.py"),
        ("workflow gates", "check-workflow-gates.py --check"),
        ("workflow job names", "check-workflow-job-names.py"),
        ("ci manifest", "check_ci_manifest.py --check"),
    ):
        check(f"CISTATIC.2 {label}", needle in body, needle)
    check("CISTATIC.2 no heavy fixture wall",
          not any(x in body for x in ("ci_wiring.sh", "early-gate.sh", "work_package_ci_budget.sh", "cargo test")))
    if not failures:
        print("ok: CISTATIC.2 pr-static runs the cheap repo contract checks and actionlint")

if wanted("CISTATIC.3"):
    ctx = {
        "event": "pull_request", "action": "synchronize", "base": "main", "head": "issue/1-demo",
        "outputs": {"static_only": "true"},
        "results": {
            "checks-early": "skipped", "checks-fast": "skipped", "checks-lint": "skipped",
            "checks-build": "skipped", "checks-shard": "skipped", "checks-doc": "skipped",
            "walk-game-touch": "skipped", "image": "skipped", "service-image": "skipped",
            "lean-model": "skipped", "scenario-attest": "skipped", "shard-plan": "success",
            "branch-model": "skipped", "checks-merge": "skipped", "checks-build-cache": "skipped",
        },
    }
    skipped_jobs = ("checks-build", "checks-shard", "checks-doc", "checks-lint", "checks-fast",
                    "checks-early", "image", "service-image", "walk-game-touch", "scenario-attest")
    for job in skipped_jobs:
        block = job_block(ci_public, job)
        check(f"CISTATIC.3 {job} condition exists", bool(job_if(block)), job)
        check(f"CISTATIC.3 {job} skips on an ordinary PR", not eval_if(job_if(block), ctx), job_if(block))
    for job in ("policy", "secret-scan", "no-private-refs", "pr-contract", "checks"):
        block = job_block(ci_public, job)
        check(f"CISTATIC.3 {job} runs on an ordinary PR", bool(job_if(block)) and eval_if(job_if(block), ctx),
              job_if(block))
    check("CISTATIC.3 classify emits static_only output",
          "static_only: ${{ steps.classify.outputs.static_only }}" in ci_public)
    # Execute the aggregator's own script for the ordinary PR path and its negatives.
    checks = job_block(ci_public, "checks")
    m = re.search(r"(?ms)^      - name: the gates for this event passed\n(.*?)(?=^      - name: |\Z)", checks)
    check("CISTATIC.3 checks aggregate step exists", bool(m))
    script = ""
    if m:
        step = m.group(1)
        run = re.search(r"(?ms)^        run: \|\n(.*)$", step)
        if run:
            script = "\n".join(line[10:] if line.startswith("          ") else line
                               for line in run.group(1).splitlines()) + "\n"
    check("CISTATIC.3 checks aggregate script extracted", "static_only" in script or "STATIC_ONLY" in script)
    if script:
        base_env = {
            "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
            "EVENT_NAME": "pull_request", "STATIC_ONLY": "true", "DOCS_ONLY": "false",
            "GENERATED_ONLY": "false", "MERGE_PROVEN": "false", "POLICY_RESULT": "success",
            "SECRET_SCAN_RESULT": "success", "NO_PRIVATE_REFS_RESULT": "success",
            "IMAGE_RESULT": "skipped", "SERVICE_IMAGE_RESULT": "skipped",
            "LEAN_RESULT": "skipped", "EARLY_RESULT": "skipped", "LINT_RESULT": "skipped",
            "FAST_RESULT": "skipped", "BUILD_RESULT": "skipped", "SHARD_RESULT": "skipped",
            "DOC_RESULT": "skipped", "SHARD_PLAN": "full", "SHARD_OF": "8",
            "SHARD_PLAN_RESULT": "success", "TOUCH_RESULT": "skipped",
            "BUILD_CACHE_RESULT": "skipped", "SCENARIO_RESULT": "skipped",
            "CHECKS_MERGE_RESULT": "skipped", "PR_CONTRACT_RESULT": "success",
        }
        done = subprocess.run(["bash", "-c", script], env=base_env, capture_output=True, text=True)
        check("CISTATIC.3 checks passes on the static path", done.returncode == 0,
              done.stdout + done.stderr)
        check("CISTATIC.3 checks names the static path", "ordinary PR: the static path passed" in done.stdout,
              done.stdout)
        for name, value in (("SECRET_SCAN_RESULT", "failure"), ("NO_PRIVATE_REFS_RESULT", "failure"),
                            ("BUILD_RESULT", "failure"), ("LINT_RESULT", "failure")):
            env = dict(base_env, **{name: value})
            bad = subprocess.run(["bash", "-c", script], env=env, capture_output=True, text=True)
            check(f"CISTATIC.3 checks refuses {name}={value}", bad.returncode != 0,
                  bad.stdout + bad.stderr)
    if not failures:
        print("ok: CISTATIC.3 compile jobs skip on an ordinary PR; static jobs run and checks passes")

if wanted("CISTATIC.4"):
    full_results = {
        "checks-early": "success", "checks-fast": "success", "checks-lint": "success",
        "checks-build": "success", "checks-shard": "success", "checks-doc": "success",
        "policy": "success", "no-private-refs": "success", "shard-plan": "success",
        "image": "success", "service-image": "success", "lean-model": "success",
        "branch-model": "success", "pr-contract": "success",
    }
    cases = [
        ("project PR", {"event": "pull_request", "action": "synchronize", "head": "project/T1",
                        "base": "tranche/1-x", "outputs": {"static_only": "false"},
                        "results": full_results},
         {"checks-build": True, "checks-shard": True, "checks-doc": True, "checks-lint": True,
          "checks-fast": True, "image": True}),
        ("tranche PR", {"event": "pull_request", "action": "synchronize", "head": "tranche/2-tranche-2",
                        "base": "main", "outputs": {"static_only": "false"},
                        "results": full_results},
         {"checks-build": True, "checks-shard": True, "checks-doc": True, "checks-lint": True,
          "image": True}),
        ("merge_group", {"event": "merge_group", "action": "synchronize", "head": "gh-readonly-queue/main/pr-1-a",
                         "base": "main", "ref": "refs/heads/gh-readonly-queue/main/pr-1-a",
                         "outputs": {"static_only": "false"}, "results": full_results},
         {"checks-build": True, "checks-shard": True, "checks-doc": True, "checks-lint": True,
          "image": False}),
        # #4845: ordinary PRs are static-only, so a push that no queue run proved runs the full suite.
        ("push main, unproven", {"event": "push", "action": "synchronize", "head": "main", "base": "main",
                                 "ref": "refs/heads/main", "outputs": {"static_only": "false"},
                                 "results": full_results},
         {"checks-build": True, "checks-shard": True, "checks-doc": True,
          "checks-lint": True, "checks-fast": True, "image": True}),
        ("push main, proven by the queue", {"event": "push", "action": "synchronize", "head": "main", "base": "main",
                       "ref": "refs/heads/main", "outputs": {"static_only": "false", "merge_proven": "true"},
                       "results": dict(full_results, **{"checks-build": "skipped",
                                                        "checks-shard": "skipped",
                                                        "checks-doc": "skipped"})},
         {"checks-build": False, "checks-shard": False, "checks-doc": False,
          "checks-lint": False, "checks-fast": False, "image": True}),
    ]
    for label, ctx, expect in cases:
        for job, should_run in expect.items():
            block = job_block(ci_public, job)
            expr = job_if(block)
            got = eval_if(expr, ctx)
            check(f"CISTATIC.4 {label}: {job} full selection", got == should_run, f"got {got}: {expr}")
            # Removing only the static_only clause leaves the event selection identical.
            without = re.sub(r"needs\.classify\.outputs\.static_only != 'true' && ", "", expr)
            if without != expr:
                base_ctx = json.loads(json.dumps(ctx))
                base_ctx["outputs"]["static_only"] = "false"
                check(f"CISTATIC.4 {label}: {job} unaffected by static_only",
                      eval_if(without, base_ctx) == got, without)
    if not failures:
        print("ok: CISTATIC.4 project/tranche roll-up PRs, merge_group and an unproven push main keep the full selection")

if wanted("CISTATIC.5"):
    cp_trig = trigger_block(ci_public, "pull_request")
    check("CISTATIC.5 ci-public pull_request ignores base project/**",
          "branches-ignore:" in cp_trig and "'project/**'" in cp_trig, cp_trig)
    ps_trig = trigger_block(pr_static, "pull_request")
    check("CISTATIC.5 pr-static triggers for project/** and main",
          bool(ps_trig) and not re.search(r"(?m)^\s+(branches|branches-ignore|paths|paths-ignore):", ps_trig))
    entry = gates.get("pr-static.yml", {})
    check("CISTATIC.5 pr-static is a non-required PR workflow",
          entry.get("class") == "pr-path-non-required" and entry.get("required_contexts") == [], entry)
    got = set()
    for row in gates.values():
        got.update(row.get("required_contexts") or [])
    check("CISTATIC.5 live eight required contexts unchanged", got == REQUIRED_EIGHT, sorted(got))
    if not failures:
        print("ok: CISTATIC.5 project-branch PRs use only pr-static and the eight required contexts stay unchanged")

if wanted("CISTATIC.7"):
    ran = subprocess.run([sys.executable, "-I", "scripts/ci/check-workflow-gates.py", "--check"],
                         capture_output=True, text=True)
    check("CISTATIC.7 check-workflow-gates passes", ran.returncode == 0, ran.stdout + ran.stderr)
    sys.path.insert(0, "scripts/ci")
    import branch_model  # noqa: E402
    check("CISTATIC.7 branch_model required contexts are the live eight",
          set(branch_model.REQUIRED_CONTEXTS) == REQUIRED_EIGHT,
          sorted(branch_model.REQUIRED_CONTEXTS))
    wp = branch_model.ci_plan("wp/T1-11111111-smoke", "pull_request")
    check("CISTATIC.7 ordinary wp PR names pr-static.yml",
          wp.get("workflow") == "pr-static.yml" and wp.get("base") == "project/T1"
          and wp.get("required_contexts") == [], wp)
    wp_push = branch_model.ci_plan("wp/T1-11111111-smoke", "push")
    check("CISTATIC.7 wp branch push runs no compile CI",
          wp_push.get("workflow") is None and wp_push.get("runs") == 0, wp_push)
    issue_push = branch_model.ci_plan("issue/7-demo", "push")
    check("CISTATIC.7 legacy issue branch push runs no compile CI",
          issue_push.get("workflow") is None and issue_push.get("runs") == 0, issue_push)
    project = branch_model.ci_plan("project/T1", "pull_request")
    tranche = branch_model.ci_plan("tranche/2-tranche-2", "pull_request")
    main_push = branch_model.ci_plan("main", "push")
    check("CISTATIC.7 project roll-up keeps the full plan",
          project.get("workflow") == "ci-public.yml" and "branch-model" in project.get("required_contexts", []),
          project)
    check("CISTATIC.7 tranche roll-up keeps the full plan",
          tranche.get("workflow") == "ci-public.yml" and tranche.get("merge_queue") is True,
          tranche)
    check("CISTATIC.7 push main keeps the full plan",
          main_push.get("workflow") == "ci-public.yml" and main_push.get("push_main_runs") == 1,
          main_push)
    if not failures:
        print("ok: CISTATIC.7 workflow inventory and branch_model CI plan describe the static path")

if failures:
    for item in failures:
        print(f"FAIL: {item}", file=sys.stderr)
    raise SystemExit(1)
PY
rc=$?
[ "$rc" -eq 0 ] || exit "$rc"
