#!/usr/bin/env bash
# ci_static_pr.sh — acceptance harness for #4833 (static-only PR path) and #4848 (the suites).
#
# @verify=CISTATIC.1 any pull request including a project-branch base runs pr-static.yml fast
# @verify=CISTATIC.2 pr-static runs shell/python syntax, JSON/TOML/YAML, actionlint, signoff, contract, route and inventory checks
# @verify=CISTATIC.3 compile jobs skip on an ordinary PR; static jobs run and checks pass
# @verify=CISTATIC.4 project/tranche roll-up PRs, merge_group and an unproven push main keep the full selection
# @verify=CISTATIC.5 project-branch PRs use only pr-static and the live eight required contexts stay unchanged
# @verify=CISTATIC.6 an edited run is deferred while the suite runs and a failed contract is still refused
# @verify=CISTATIC.7 workflow inventory and branch_model CI plan describe the static path
# @verify=CISTATIC.8 no pull request starts a browser, game, proof or parity suite
# @verify=CISTATIC.9 web-gate and walk-gate report on a pull request and claim no result
# @verify=CISTATIC.10 only a change of real source is a reason to run a suite
# @verify=CISTATIC.11 a push is compared with the last green push run, and an unreadable range runs the suite
# @verify=CISTATIC.12 every push to main is judged, no suite is cancelled there, and the proof routes stay
#
# Usage: bash scripts/ci/tests/ci_static_pr.sh CISTATIC.1|..|CISTATIC.12|all
# Offline; reads the committed workflow/scripts/tests. No compile, no network.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT" || exit 2

ID="${1:-all}"
case "$ID" in
  all|CISTATIC.1|CISTATIC.2|CISTATIC.3|CISTATIC.4|CISTATIC.5|CISTATIC.6|CISTATIC.7|CISTATIC.8|CISTATIC.9|CISTATIC.10|CISTATIC.11|CISTATIC.12) ;;
  *) echo "usage: $0 CISTATIC.1|CISTATIC.2|CISTATIC.3|CISTATIC.4|CISTATIC.5|CISTATIC.6|CISTATIC.7|CISTATIC.8|CISTATIC.9|CISTATIC.10|CISTATIC.11|CISTATIC.12|all" >&2; exit 2 ;;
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
        "service_matrix": '{"include":[]}',
        "shard_plan": "full",
        "shard_of": "8",
    }, **ctx.get("outputs", {}))
    results = dict({
        "policy": "success", "no-private-refs": "success", "secret-scan": "success",
        "pr-contract": "success", "checks-early": "success", "checks-fast": "success",
        "checks-lint": "success", "checks-build": "success", "checks-build-cache": "skipped",
        "checks-shard": "success", "checks-doc": "success", "shard-plan": "success",
        "scenario-attest": "skipped", "checks-merge": "skipped",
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
            "image": "skipped", "service-image": "skipped",
            "lean-model": "skipped", "scenario-attest": "skipped", "shard-plan": "success",
            "branch-model": "skipped", "checks-merge": "skipped", "checks-build-cache": "skipped",
        },
    }
    skipped_jobs = ("checks-build", "checks-shard", "checks-doc", "checks-lint", "checks-fast",
                    "checks-early", "image", "service-image", "scenario-attest")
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
            "SHARD_PLAN_RESULT": "success",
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

# ── #4848: the suites run on no pull request, and on main only for a reason ──────────────────
SUITE_JOBS = {
    "proof": ("proof",), "parity": ("parity",),
    "bevy": ("native", "wasm", "e2e", "walk-game-touch"),
}
GATES = {"web": ("web-gate", "ui"), "walk": ("walk-gate", "walk")}
suites = {name: read(f".github/workflows/{name}.yml") for name in (*SUITE_JOBS, *GATES)}


def steps_of(block):
    """The steps of a job, each as its text."""
    body = block.split("\n    steps:\n", 1)[1]
    return [step for step in re.split(r"(?m)^(?=      - )", body) if step.startswith("      - ")]


def step_if(step):
    m = re.search(r"(?m)^(?:      - |        )if:\s*(.+?)\s*$", step)
    return m.group(1) if m else ""


def step_runs(step, event, outputs):
    """Does GitHub start this step? A step output that no earlier step wrote is ''."""
    expr = re.sub(r"steps\.([a-z_]+)\.outputs\.([a-z_]+)",
                  lambda m: repr(outputs.get(m.group(1), {}).get(m.group(2), "")), step_if(step) or "True")
    return eval_if(expr, {"event": event, "ref": "refs/heads/main" if event == "push" else "refs/pull/1/merge"})


def run_script(step):
    m = re.search(r"(?ms)^        run: \|\n(.*)\Z", step)
    return "\n".join(line[10:] for line in m.group(1).splitlines()) + "\n" if m else ""


if wanted("CISTATIC.8"):
    for name, jobs in SUITE_JOBS.items():
        for event in ("pull_request", "pull_request_target", "merge_group"):
            check(f"CISTATIC.8 {name}.yml has no {event} trigger", not trigger_block(suites[name], event))
        for job in jobs:
            check(f"CISTATIC.8 {name}.yml has the job {job}", bool(job_block(suites[name], job)))
    for name, (job, output) in GATES.items():
        check(f"CISTATIC.8 {name}.yml starts on every pull request: {job} is a required context",
              bool(trigger_block(suites[name], "pull_request"))
              and "paths" not in trigger_block(suites[name], "pull_request"))
        steps = steps_of(job_block(suites[name], job))
        started = [step for step in steps if step_runs(step, "pull_request", {})]
        check(f"CISTATIC.8 {job} starts one step on a pull request", len(started) == 1, [s[:80] for s in started])
        check(f"CISTATIC.8 {job} checks nothing out there", all("uses:" not in step for step in started))
        on_push = [s for s in steps if step_runs(s, "push", {"changed": {output: "true"}, "mergeproven": {"merge_proven": "false"}})]
        check(f"CISTATIC.8 {job} runs the browser suite on a push that changed its source",
              any("npx playwright test" in step for step in on_push))
        idle = [s for s in steps if step_runs(s, "push", {"changed": {output: "false"}, "mergeproven": {"merge_proven": "false"}})]
        check(f"CISTATIC.8 {job} runs no suite on a push that did not",
              not any(re.search(r"playwright|cargo |docker", step) for step in idle), [s[:80] for s in idle])
    check("CISTATIC.8 ci-public.yml runs no game suite", "playwright" not in strip_comments(ci_public).lower().replace(
        "junit of the browser", ""), "")
    if not failures:
        print("ok: CISTATIC.8 no pull request starts a browser, game, proof or parity suite")

if wanted("CISTATIC.9"):
    for name, (job, _) in GATES.items():
        first = [s for s in steps_of(job_block(suites[name], job)) if step_runs(s, "pull_request", {})][0]
        done = subprocess.run(["bash", "-c", run_script(first)], env={"PATH": "/usr/bin:/bin"},
                              capture_output=True, text=True)
        said = done.stdout.lower()
        check(f"CISTATIC.9 {job} reports success at once", done.returncode == 0, done.stderr)
        check(f"CISTATIC.9 {job} says that the suite is not run", "is not run on a pull request" in said, said)
        check(f"CISTATIC.9 {job} says that it has no result", "no result for the " + name in said, said)
        check(f"CISTATIC.9 {job} claims no pass", not re.search(r"\bpass(ed|es)?\b|\bgreen\b|\bok\b", said), said)
        # Off a pull request the decision script still refuses a suite that did not pass.
        key = "CLASSIFY_UI" if name == "web" else "CLASSIFY_WALK"
        result = "WEB_RESULT" if name == "web" else "WALK_RESULT"
        for value, want in (("success", 0), ("skipped", 1), ("failure", 1), ("cancelled", 1)):
            ran = subprocess.run(["bash", f"scripts/ci/{name}-gate-decision.sh"], capture_output=True, text=True,
                                 env={"PATH": os.environ["PATH"], "CLASSIFY_RESULT": "success", key: "true",
                                      "CENSUS_RESULT": "success", result: value})
            check(f"CISTATIC.9 {job} decides a suite that ended {value}", ran.returncode == want, ran.stdout)
    if not failures:
        print("ok: CISTATIC.9 web-gate and walk-gate report on a pull request and claim no result")

if wanted("CISTATIC.10") or wanted("CISTATIC.11"):
    import tempfile
    sys.path.insert(0, "scripts/ci")
    import suite_scope as scope  # noqa: E402

    def lock(**versions):
        """A lockfile: both apps use `shared`, only the web app uses `leptos`, the server uses `redis`."""
        row = lambda name, deps, extra="": (
            f'[[package]]\nname = "{name}"\nversion = "{versions.get(name.replace("-", "_"), "1.0.0")}"\n{extra}'
            f'dependencies = {json.dumps(deps)}\n')
        reg = 'source = "registry+https://x"\nchecksum = "c"\n'
        return "\n".join((
            "version = 4", row("conveyor-web", ["leptos"]), row("walk-world", ["shared"]), row("walk-game", ["shared"]),
            row("conveyor-spec-ir", ["conveyor-proof-core", "shared"]), row("conveyor-proof-core", []),
            row("conveyor-server", ["redis"]), row("leptos", ["shared", "windows-sys"], reg), row("shared", [], reg),
            row("redis", [], reg), row("windows-sys", [], reg)))

    with tempfile.TemporaryDirectory() as tmp:
        repo = Path(tmp) / "repo"
        repo.mkdir()
        here = os.getcwd()

        def git(*argv):
            return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.invalid", "-c",
                                   "commit.gpgsign=false", *argv], cwd=repo, check=True, capture_output=True,
                                  text=True).stdout.strip()

        def commit(files, parent=None):
            if parent:
                git("checkout", "-q", "--detach", parent)
            for name, text in files.items():
                path = repo / name
                if text is None:
                    path.unlink()
                    continue
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
            git("add", "-A")
            git("commit", "-qm", "x", "--allow-empty")
            return git("rev-parse", "HEAD")

        git("init", "-q")
        base = commit({"Cargo.lock": lock(), "apps/web/src/moved.rs": "fn moved() {}\n", "readme": "x"})
        os.chdir(repo)
        try:
            if wanted("CISTATIC.10"):
                every = set(scope.SUITES)
                table = (
                    ("apps/web/src/app.rs", {"web"}), ("apps/web/e2e/login.spec.ts", {"web"}),
                    ("apps/web/Cargo.toml", {"web"}), ("apps/web/playwright.config.ts", {"web"}),
                    ("apps/web/tests/fixtures/action_inputs.json", set()), ("apps/web/README.md", set()),
                    ("docs/contracts/tenant-services/v1/catalogue.json", {"web"}),
                    ("apps/walk/src/main.js", {"walk"}), ("apps/walk/data/world.json", set()),
                    ("crates/walk-world/src/lib.rs", {"walk", "bevy"}), ("crates/api/src/web.rs", {"walk"}),
                    ("crates/actions/src/coach.rs", set()), ("docs/evidence/walk-census.json", set()),
                    ("crates/walk-game/src/main.rs", {"bevy"}), ("web/assets/look/manifest.json", {"bevy"}),
                    ("web/assets/look/LICENSES.md", set()),
                    ("crates/proof-core/src/board.rs", {"proof"}), ("proof/lean/Conveyor.lean", {"proof"}),
                    ("proof/verifier/record.json", set()), ("proof/README.md", set()),
                    ("crates/store/src/approval.rs", set()), ("scripts/ci/issue_contract.py", set()),
                    ("parity/parity.yaml", {"parity"}), ("parity/SUMMARY.md", {"parity"}),
                    ("Cargo.toml", set()), ("docs/plans/x.md", set()), ("crates/store/src/lib.rs", set()),
                )
                for path, want in table:
                    head = commit({path: "changed\n"}, base)
                    got = {name for name in every if scope.reason_between(scope.SUITES[name], base, head)}
                    check(f"CISTATIC.10 {path}", got == want, f"got {sorted(got)}, want {sorted(want)}")
                for name in every:
                    head = commit({f".github/workflows/{name}.yml": "x\n"}, base)
                    check(f"CISTATIC.10 {name}.yml itself", bool(scope.reason_between(scope.SUITES[name], base, head)))
                git("checkout", "-q", "--detach", base)
                git("mv", "apps/web/src/moved.rs", "elsewhere.rs")
                git("commit", "-qm", "move")
                check("CISTATIC.10 a file that leaves the web app counts",
                      bool(scope.reason_between(scope.SUITES["web"], base, git("rev-parse", "HEAD"))))
                for versions, want in (
                    ({"redis": "2.0.0"}, set()), ({"windows_sys": "2.0.0"}, set()),
                    ({"leptos": "2.0.0"}, {"web"}), ({"shared": "2.0.0"}, {"web", "walk", "bevy", "proof"}),
                    ({"conveyor_server": "2.0.0"}, set()),
                ):
                    head = commit({"Cargo.lock": lock(**versions)}, base)
                    got = {name for name in every if scope.reason_between(scope.SUITES[name], base, head)}
                    check(f"CISTATIC.10 a lockfile with {versions}", got == want, f"got {sorted(got)}, want {sorted(want)}")
                broken = commit({"Cargo.lock": "not a lockfile"}, base)
                try:
                    scope.reason_between(scope.SUITES["web"], base, broken)
                    check("CISTATIC.10 a broken lockfile is unreadable", False)
                except scope.Unreadable:
                    pass
                if not failures:
                    print("ok: CISTATIC.10 only a change of real source is a reason to run a suite")

            if wanted("CISTATIC.11"):
                green = base
                changed = commit({"apps/web/src/app.rs": "x\n"}, green)      # its run was replaced or red
                later = commit({"crates/store/src/lib.rs": "x\n"}, changed)  # does not touch the web app
                # Holds the same web change but is not in the history of `later`.
                aside = commit({"apps/web/src/app.rs": "x\n", "readme": "aside"}, green)
                fixed = commit({"readme": "y"}, later)
                fake = Path(tmp) / "bin"
                fake.mkdir()
                (fake / "gh").write_text('#!/usr/bin/env bash\n[ -z "${GH_FAIL:-}" ] || exit 1\nprintf "%s" "$GH_RUNS"\n')
                (fake / "gh").chmod(0o755)
                script = Path(here) / "scripts/ci/suite_scope.py"

                def ask(head, runs, event="push", suite="web", **extra):
                    rows = [{"head_sha": sha, "event": "push", "head_branch": "main", "conclusion": end} for sha, end in runs]
                    done = subprocess.run(
                        [sys.executable, "-I", str(script), "--suite", suite], capture_output=True, text=True,
                        env={"PATH": f"{fake}:{os.environ['PATH']}", "HOME": tmp, "EVENT_NAME": event, "REPO": "o/r",
                             "HEAD_SHA": head, "GH_RUNS": json.dumps({"workflow_runs": rows}), **extra})
                    check(f"CISTATIC.11 the script answers for {event}", done.returncode == 0, done.stderr)
                    return done.stdout.strip()

                for label, got, want in (
                    ("a later push still runs the suite of a replaced or red push", ask(later, [(green, "success")]), "true"),
                    ("a red run is no base", ask(later, [(changed, "failure"), (green, "success")]), "true"),
                    ("after a green run nothing is left to prove", ask(fixed, [(changed, "success"), (green, "success")]), "false"),
                    ("a green commit outside this history is no base", ask(later, [(aside, "success"), (green, "success")]), "true"),
                    ("a rerun of a green commit tests it again", ask(changed, [(changed, "success"), (green, "success")]), "true"),
                    ("no green run yet", ask(fixed, []), "true"),
                    ("GitHub gives no answer", ask(fixed, [], GH_FAIL="1"), "true"),
                    ("GitHub gives a broken answer", ask(fixed, [], GH_RUNS="{}"), "true"),
                    ("a commit that is not here", ask("f" * 40, [(green, "success")]), "true"),
                    ("a dispatch", ask(later, [], event="workflow_dispatch"), "true"),
                    ("a pull request", ask(later, [], event="pull_request"), "false"),
                ):
                    check(f"CISTATIC.11 {label}", got == want, f"got {got!r}, want {want!r}")
                queue = {"event": "merge_group"}
                check("CISTATIC.11 the queue sees a red or replaced push below it",
                      ask(later, [(green, "success")], **queue) == "true")
                check("CISTATIC.11 the queue skips a suite without a reason",
                      ask(later, [(green, "success")], suite="proof", **queue) == "false"
                      and ask(fixed, [(changed, "success")], **queue) == "false")
                check("CISTATIC.11 the queue runs the suite without an answer", ask(fixed, [], GH_FAIL="1", **queue) == "true")
                if not failures:
                    print("ok: CISTATIC.11 a push is compared with the last green push run, and an unreadable range runs the suite")
        finally:
            os.chdir(here)

if wanted("CISTATIC.12"):
    sys.path.insert(0, "scripts/ci")
    import suite_scope as scope  # noqa: E402

    check("CISTATIC.12 every suite has its workflow", {s.workflow for s in scope.SUITES.values()} == {f"{n}.yml" for n in suites})
    for name, text in suites.items():
        active = strip_comments(text)
        push = strip_comments(trigger_block(text, "push"))
        check(f"CISTATIC.12 {name}.yml judges every push to main", "branches: [main]" in push and "paths" not in push, push)
        check(f"CISTATIC.12 {name}.yml can be dispatched", bool(trigger_block(text, "workflow_dispatch")))
        check(f"CISTATIC.12 {name}.yml asks suite_scope.py", f"scripts/ci/suite_scope.py --suite {name}" in active)
        check(f"CISTATIC.12 {name}.yml reads the whole history for it", "fetch-depth: 0" in active)
        check(f"CISTATIC.12 {name}.yml may read its own runs", "actions: read" in active)
        asks = [s for s in steps_of(job_block(text, GATES[name][0] if name in GATES else f"{name}-scope")) if "suite_scope.py --suite" in s]
        check(f"CISTATIC.12 {name}.yml gives the script what it reads",
              len(asks) == 1 and all(f"{key}: ${{{{ {value} }}}}" in asks[0] for key, value in (
                  ("GH_TOKEN", "github.token"), ("REPO", "github.repository"),
                  ("EVENT_NAME", "github.event_name"), ("HEAD_SHA", "github.sha"))), asks)
        m = re.search(r"(?m)^concurrency:\n  group: (.+)\n(?:  #.*\n)*  cancel-in-progress: (.+)$", text)
        check(f"CISTATIC.12 {name}.yml has a concurrency rule", bool(m))
        if m:
            group, cancel = m.groups()
            check(f"CISTATIC.12 {name}.yml: pushes to main share one group",
                  "github.ref" in group and "run_id" not in group and "sha" not in group, group)
            stops = cancel == "true" or (cancel != "false" and eval_if(cancel, {"event": "push", "ref": "refs/heads/main"}))
            check(f"CISTATIC.12 {name}.yml cancels no run on main", not stops, cancel)
    for name, jobs in SUITE_JOBS.items():
        for job in jobs:
            block = job_block(suites[name], job)
            needs = re.search(r"(?m)^    needs: (.+)$", block)
            check(f"CISTATIC.12 {name}.yml: {job} waits for the scope", bool(needs) and needs.group(1) in (f"{name}-scope", "wasm"))
            if needs and needs.group(1) == "wasm":
                check(f"CISTATIC.12 {name}.yml: {job} is skipped with the wasm job", job_if(block) == "", job_if(block))
            if needs and needs.group(1) == f"{name}-scope":
                check(f"CISTATIC.12 {name}.yml: {job} runs only for a reason",
                      job_if(block) == f"${{{{ needs.{name}-scope.outputs.run == 'true' }}}}", job_if(block))
    # A `test:web` scenario of a pull request is proven by a run dispatched at its exact head.
    attest = job_block(ci_public, "scenario-attest")
    check("CISTATIC.12 the attestation reads the three browser suites", "for suite in web walk bevy; do" in attest)
    check("CISTATIC.12 only a run dispatched at this head counts",
          '--event workflow_dispatch --commit "$HEAD_SHA"' in attest and "--event pull_request" not in attest)
    check("CISTATIC.12 the JUnit comes from that run", "actions/runs/$run_id/artifacts?name=" in attest
          and "actions/artifacts?name=" not in attest)
    for name in ("web", "walk", "bevy"):
        check(f"CISTATIC.12 {name}.yml names its JUnit with the commit",
              f"name: {name}-junit-${{{{ github.sha }}}}" in suites[name])
    if not failures:
        print("ok: CISTATIC.12 every push to main is judged, no suite is cancelled there, and the proof routes stay")

if failures:
    for item in failures:
        print(f"FAIL: {item}", file=sys.stderr)
    raise SystemExit(1)
PY
rc=$?
[ "$rc" -eq 0 ] || exit "$rc"
