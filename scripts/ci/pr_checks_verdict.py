#!/usr/bin/env python3
"""The pull-request half of the required `checks` context: contract freshness and the edited run.

GitHub reads the newest check run per name on a commit. An `edited` run (a PR title/body edit)
skips every test job, so on its own it proves only the PR contract; reported as a green `checks`
it hid a failed suite on the same commit (measured on d60e57b256: suite `checks`, `checks-fast`,
`policy` and `image` failed, the next body edit turned `checks` green).

    --mode edited   green when the newest real suite run on this SHA passed every job AND the
                    newest pr-contract verdict on this SHA is a success. A running or settling
                    suite is deferred (exit 0: the suite's own `checks` reports the verdict when
                    it ends); a missing, failed or cancelled suite is red; a failed contract
                    verdict is still refused.
    --mode suite    green only when the newest pr-contract verdict on this SHA is a success: a
                    body edited while the suite ran is judged on the edit's verdict, both ways.
    --mode queue    the same questions for every PR of a merge group, at the head that was enqueued:
                    a passed suite, a pr-contract that ended in success, and the attested list.

A PR of the branch hierarchy (`wp/`, `project/`, `tranche/` head, or a `project/`, `tranche/` base) also
needs a `branch-model` job that ran and passed in its suite. No ruleset requires that context, so only
`checks` can hold it; a skip counts for any other PR alone (#4626).

The scenarios of such a PR ran once, on the list its text had then. `scenario-attest` recorded a digest of
that list (`rollup_scenarios.list_digest`). When the live text gives another digest, or the suite left
none, the attestation has to run again. A sync of main has no list.

A run is an edited run when `classify` succeeded and `policy` was skipped: `policy` runs on every
other pull_request event. Anything unreadable is red. Read-only: `gh api` GETs.

Exit 0 pass, 1 refused, 2 the API could not be read or bad usage.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import branch_model  # noqa: E402
import pr_facts  # noqa: E402
import pr_route  # noqa: E402
import rollup_scenarios  # noqa: E402

WORKFLOW = "ci-public.yml"
SUITE_STEP = "the gates for this event passed"
CONTRACT_JOB = "pr-contract"
CHECKS_JOB = "checks"
BRANCH_JOB = "branch-model"
GOOD = {"success", "skipped"}
# The step that judges the body. An edited run skips it when it leaves the body to a suite that has yet to start.
JUDGE_STEP = "the PR carries the issue's story, scenarios, INVEST and per-scenario evidence"


class ApiError(RuntimeError):
    pass


UNREADABLE = (pr_facts.Unreadable, OSError, subprocess.SubprocessError, zipfile.BadZipFile, ValueError, KeyError, TypeError)


def gh_lines(path: str, jq: str) -> list[dict]:
    """One paginated GET as JSON lines, retried: a flake must not red a finished suite."""
    error = ""
    for attempt in range(3):
        if attempt:
            time.sleep(float(os.environ.get("PR_CHECKS_RETRY_DELAY", "5")))
        try:
            proc = subprocess.run(
                ["gh", "api", "--paginate", path, "--jq", jq],
                capture_output=True,
                text=True,
                timeout=60,
            )
            if proc.returncode == 0:
                return [json.loads(line) for line in proc.stdout.splitlines() if line.strip()]
            error = proc.stderr.strip()
        except (OSError, subprocess.TimeoutExpired, json.JSONDecodeError) as exc:
            error = str(exc)
    raise ApiError(f"cannot read {path}: {error}")


def branch_problem(head: str, base: str, result: str | None) -> str | None:
    """Why the branch-model result does not let this PR pass; None when it does."""
    hierarchy = head.startswith(("wp/", "project/", "tranche/")) or base.startswith(("project/", "tranche/"))
    if result == "success" or (not hierarchy and result == "skipped"):
        return None
    return f"{BRANCH_JOB} finished '{result}', not 'success', on {head} -> {base}"


def attestation_problem(repo: str, sha: str, pull: dict, run: int | None) -> str | None:
    """Why the scenarios that ran are not those of the live text; None when they are, or none are asked for."""
    head, base = pull["head"]["ref"], pull["base"]["ref"]
    if not (head.startswith(rollup_scenarios.LEVELS) or base.startswith(rollup_scenarios.LEVELS)) or branch_model.is_sync(head, base):
        return None
    tested = rollup_scenarios.attested_digest(repo, run, sha) if run else None
    if tested == rollup_scenarios.list_digest(repo, pull):
        return None
    if tested is None:
        return f"`attestation_missing`: the suite left no attested list of scenarios at {sha[:10]}: gh run rerun {run}"
    return ("`attestation_outdated`: the text now has other packages, scenarios or closed issues than the ones that "
            f"were tested; the attestation has to run again: gh run rerun {run}")


def load_runs(repo: str, sha: str) -> list[dict]:
    """Every pull_request `ci` run on this SHA, newest first, each with its latest jobs."""
    runs = gh_lines(
        f"repos/{repo}/actions/workflows/{WORKFLOW}/runs?head_sha={sha}&event=pull_request&per_page=100",
        ".workflow_runs[] | {id, status, conclusion}",
    )
    runs.sort(key=lambda r: r["id"], reverse=True)
    for run in runs:
        run["jobs"] = gh_lines(
            f"repos/{repo}/actions/runs/{run['id']}/jobs?per_page=100",
            ".jobs[] | {name, status, conclusion, created_at, started_at, "
            "steps: [(.steps // [])[] | {name, status, conclusion}]}",
        )
    return runs


def job(run: dict, name: str) -> dict:
    return next((j for j in run["jobs"] if j["name"] == name), {})


def is_edited_run(run: dict) -> bool:
    return (
        job(run, "classify").get("conclusion") == "success"
        and job(run, "policy").get("conclusion") == "skipped"
    )


def newest_suite(runs: list[dict], own_id: int) -> dict | None:
    return next((r for r in runs if r["id"] != own_id and not is_edited_run(r)), None)


def suite_state(runs: list[dict], own_id: int) -> tuple[str, str]:
    """(`passed`|`failed`|`running`|`settling`|`missing`, reason) of the newest real suite run.

    `settling`: only the suite's own `checks` is outstanding, or a run too young to tell apart
    from another body edit. Both resolve within a minute or two, so the caller may wait briefly.
    """
    suite = newest_suite(runs, own_id)
    if suite is None:
        return "missing", "no suite run exists for this commit"
    label = f"suite run {suite['id']}"
    others = [j for j in suite["jobs"] if j["name"] not in (CONTRACT_JOB, CHECKS_JOB)]
    bad = [
        f"{j['name']}={j['conclusion']}"
        for j in others
        if j["status"] == "completed" and j["conclusion"] not in GOOD
    ]
    if bad:
        return "failed", f"{label}: {', '.join(sorted(bad))}"
    step = next((s for s in job(suite, CHECKS_JOB).get("steps", []) if s["name"] == SUITE_STEP), {})
    if step.get("status") == "completed" and step.get("conclusion") != "success":
        return "failed", f"{label}: step '{SUITE_STEP}' finished {step.get('conclusion')}"
    pending = sorted(j["name"] for j in others if j["status"] != "completed")
    if step.get("conclusion") == "success" and not pending:
        return "passed", label
    if suite["status"] == "completed":
        return "failed", f"{label} finished {suite['conclusion']} without a suite verdict"
    if not pending or not job(suite, "policy"):
        return "settling", f"{label} has not reported its verdict yet"
    return "running", f"{label} is still running: {', '.join(pending)}"


def contract_problem(runs: list[dict], own_id: int | None, own_result: str = "") -> str | None:
    """Why the newest pr-contract verdict on this SHA is not a pass; None when it is.

    The job reads the live body when it runs, so the one that started last judged the body
    closest to now, whichever run it belongs to.
    """
    found = [
        (j.get("started_at") or j.get("created_at") or "", r["id"], j)
        for r in runs
        for j in [job(r, CONTRACT_JOB)]
        if j
    ]
    if own_id is not None and not any(run_id == own_id for _, run_id, _ in found):
        return f"this run's own {CONTRACT_JOB} job is not in the API answer"
    # The redundant-edit path skips the judging step because an in-flight code run at the same
    # head will read the live body when its pr-contract starts (#3561). Defer to that verdict
    # instead of calling its queued/running job a failure.
    own_rows = [row for row in found if own_id is not None and row[1] == own_id]
    own_deferred = bool(own_rows) and own_result == "success" and all(
        any(s["name"] == JUDGE_STEP and s["conclusion"] == "skipped" for s in row[2].get("steps", []))
        for row in own_rows
    )
    # A repeat that skipped the judging step says nothing about the body.
    found = [
        row for row in found
        if not any(s["name"] == JUDGE_STEP and s["conclusion"] == "skipped" for s in row[2]["steps"])
        or row[2]["conclusion"] != "success"
    ]
    if own_deferred:
        others = [row for row in found if row[1] != own_id]
        if not others:
            return None
        _, run_id, newest = max(others, key=lambda item: item[:2])
        if newest["status"] != "completed":
            return None
        if newest["conclusion"] != "success":
            verdict = newest["conclusion"]
            return f"{CONTRACT_JOB} finished '{verdict}' on a newer body edit (run {run_id})"
        return None
    if not found:
        return f"no {CONTRACT_JOB} job judged the body on this commit"
    _, run_id, newest = max(found, key=lambda item: item[:2])
    if run_id == own_id:
        if own_result == "success":
            return None
        return f"{CONTRACT_JOB} finished '{own_result}', not 'success'"
    if newest["status"] != "completed":
        return (
            f"{CONTRACT_JOB} is still judging a newer body edit in run {run_id}; "
            "that run reports `checks`"
        )
    if newest["conclusion"] != "success":
        verdict = newest["conclusion"]
        return f"{CONTRACT_JOB} finished '{verdict}' on a newer body edit (run {run_id})"
    return None


def queue_problems(repo: str, number: int) -> list[str]:
    """Why a PR of a merge group no longer has the verdict on which it was enqueued."""
    pull = pr_facts.gh_object(f"PR #{number}", f"repos/{repo}/pulls/{number}")
    sha, head, base = pull["head"]["sha"], pull["head"]["ref"], pull["base"]["ref"]
    runs = load_runs(repo, sha)
    suite = newest_suite(runs, None)
    if suite is None:
        return [f"no suite run exists for {sha[:10]}"]
    problems = [branch_problem(head, base, job(suite, BRANCH_JOB).get("conclusion")), contract_problem(runs, None),
                attestation_problem(repo, sha, pull, suite["id"])]
    # The gates of the group run again on the merged tree; here counts that the PR's own suite reached its verdict.
    gate = next((s for s in job(suite, CHECKS_JOB).get("steps", []) if s["name"] == SUITE_STEP), {})
    if gate.get("conclusion") != "success":
        problems.append(f"suite run {suite['id']}: step '{SUITE_STEP}' did not succeed")
    return [problem for problem in problems if problem]


def judge_queue(args: argparse.Namespace) -> int:
    worst = 0
    try:
        for number in pr_route.group(args.repo, args.ref, args.head):
            problems = queue_problems(args.repo, number)
            for problem in problems:
                pr_route.annotate("error", f"PR #{number}: {problem}")
            if not problems:
                print(f"PR #{number} still has its verdict")
            worst = max(worst, bool(problems))
    except (ApiError, *UNREADABLE) as exc:
        pr_route.annotate("error", f"`pr_fact_unreadable`: {type(exc).__name__}: {exc}")
        return 2
    return worst


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mode", choices=["suite", "edited", "queue"], required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--ref", help="with --mode queue: the ref of the merge group")
    parser.add_argument("--head", help="with --mode queue: its commit")
    parser.add_argument("--pr", type=int)
    parser.add_argument("--sha", help="the pull request head SHA")
    parser.add_argument("--run-id", type=int)
    parser.add_argument("--contract-result", help="needs.pr-contract.result")
    parser.add_argument("--head-ref")
    parser.add_argument("--base-ref")
    parser.add_argument("--branch-model-result", help="needs.branch-model.result")
    parser.add_argument("--wait", type=float, default=0, help="seconds a finishing suite may take")
    parser.add_argument("--interval", type=float, default=15)
    args = parser.parse_args()
    wanted = ("ref", "head") if args.mode == "queue" else (
        "pr", "sha", "run_id", "contract_result", "head_ref", "base_ref", "branch_model_result")
    missing = [name for name in wanted if getattr(args, name) in (None, "")]
    if missing:
        parser.error(f"--mode {args.mode} also needs {', '.join(missing)}")
    if args.mode == "queue":
        return judge_queue(args)
    # Cap the API clock below the 5-minute job timeout even when the step asks for a long wait.
    pr_facts.BUDGET = 60 + min(args.wait, 120)  # the wait for the suite comes out of the same clock

    deadline = time.monotonic() + args.wait
    problems: list[str] = []
    try:
        runs = load_runs(args.repo, args.sha)
        if args.mode == "edited":
            state, reason = suite_state(runs, args.run_id)
            while state == "settling" and time.monotonic() < deadline:
                time.sleep(args.interval)
                runs = load_runs(args.repo, args.sha)
                state, reason = suite_state(runs, args.run_id)
            print(f"suite on {args.sha[:10]}: {state} ({reason})")
            if state in ("running", "settling"):
                print(
                    f"deferred: {reason}; the suite's own `checks` reports the verdict when it "
                    "ends, and a failed contract verdict is still refused below"
                )
            elif state != "passed":
                problems.append(f"the suite did not pass on this commit: {reason}")
        # An edited run skips the job; the suite it stands on must have run it. A PR moved into the
        # hierarchy by an edit of its base has no such suite.
        result = args.branch_model_result
        if args.mode == "edited":
            result = job(newest_suite(runs, args.run_id) or {"jobs": []}, BRANCH_JOB).get("conclusion")
        if args.mode == "suite" or state == "passed":
            wrong = branch_problem(args.head_ref, args.base_ref, result)
            if wrong:
                problems.append(wrong)
            suite = args.run_id if args.mode == "suite" else newest_suite(runs, args.run_id)["id"]
            pull = pr_facts.gh_object("the pull request", f"repos/{args.repo}/pulls/{args.pr}")
            stale = attestation_problem(args.repo, args.sha, pull, suite)
            if stale:
                problems.append(stale)
        problem = contract_problem(runs, args.run_id, args.contract_result)
        if problem:
            problems.append(problem)
    except (ApiError, *UNREADABLE) as exc:
        print(f"::error title=checks::{exc}; rerun with: gh run rerun {args.run_id} --failed")
        return 2
    for problem in problems:
        print(f"::error title=checks::{problem}")
    if not problems:
        print(f"{args.mode} run: the pull-request verdict holds on {args.sha[:10]}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
