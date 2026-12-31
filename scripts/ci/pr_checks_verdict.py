#!/usr/bin/env python3
"""The pull-request half of the required `checks` context: contract freshness and the edited run.

GitHub reads the newest check run per name on a commit. An `edited` run (a PR title/body edit)
skips every test job, so on its own it proves only the PR contract; reported as a green `checks`
it hid a failed suite on the same commit (measured on d60e57b256: suite `checks`, `checks-fast`,
`policy` and `image` failed, the next body edit turned `checks` green).

    --mode edited   green only when the newest real suite run on this SHA passed every job AND the
                    newest pr-contract verdict on this SHA is a success. A missing, running,
                    failed or cancelled suite is red; the suite's own later `checks` replaces it.
    --mode suite    green only when the newest pr-contract verdict on this SHA is a success: a
                    body edited while the suite ran is judged on the edit's verdict, both ways.

A PR of the branch hierarchy (`wp/`, `project/`, `tranche/` head, or a `project/`, `tranche/` base) also
needs a `branch-model` job that ran and passed in its suite. No ruleset requires that context, so only
`checks` can hold it; a skip counts for any other PR alone (#4626).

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

WORKFLOW = "ci-public.yml"
SUITE_STEP = "the gates for this event passed"
CONTRACT_JOB = "pr-contract"
CHECKS_JOB = "checks"
BRANCH_JOB = "branch-model"
GOOD = {"success", "skipped"}
# What the aggregate has always tolerated for its own pr-contract: `cancelled` is a superseded
# run, not a verdict.
SUITE_OWN_CONTRACT_OK = {"success", "skipped", "cancelled"}


class ApiError(RuntimeError):
    pass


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


def contract_problem(runs: list[dict], own_id: int, own_result: str, mode: str) -> str | None:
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
    if not any(run_id == own_id for _, run_id, _ in found):
        return f"this run's own {CONTRACT_JOB} job is not in the API answer"
    _, run_id, newest = max(found, key=lambda item: item[:2])
    if run_id == own_id:
        allowed = SUITE_OWN_CONTRACT_OK if mode == "suite" else {"success"}
        if own_result in allowed:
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


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--mode", choices=["suite", "edited"], required=True)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--sha", required=True, help="the pull request head SHA")
    parser.add_argument("--run-id", type=int, required=True)
    parser.add_argument("--contract-result", required=True, help="needs.pr-contract.result")
    parser.add_argument("--head-ref", required=True)
    parser.add_argument("--base-ref", required=True)
    parser.add_argument("--branch-model-result", required=True, help="needs.branch-model.result")
    parser.add_argument("--wait", type=float, default=0, help="seconds a finishing suite may take")
    parser.add_argument("--interval", type=float, default=15)
    args = parser.parse_args()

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
                problems.append(
                    f"{reason}. A body edit cannot pass `checks` before the suite does; the "
                    f"suite reports `checks` itself when it ends. If this red is still the newest "
                    f"`checks` after that: gh run rerun {args.run_id} --failed"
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
        problem = contract_problem(runs, args.run_id, args.contract_result, args.mode)
        if problem:
            problems.append(problem)
    except ApiError as exc:
        print(f"::error title=checks::{exc}; rerun with: gh run rerun {args.run_id} --failed")
        return 2
    for problem in problems:
        print(f"::error title=checks::{problem}")
    if not problems:
        print(f"{args.mode} run: the pull-request verdict holds on {args.sha[:10]}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
