#!/usr/bin/env python3
"""The hosted compile/lint verdict for one exact commit.

    python3 -I scripts/ci/preflight_verdict.py --sha <40-hex sha> [--repo owner/name]

`preflight.yml` runs the format check and clippy (all targets, warnings denied) over the whole
workspace on a GitHub-hosted runner. No Rust compile runs on local hardware (owner direction
2026-11-20), so the local gate asks for that run's verdict instead of compiling. This command
answers for ONE commit and fails closed:

* exit 0: the newest run for exactly this SHA, started by a push or a dispatch, concluded
  `success`, and its clippy step ran and passed;
* exit 1: no run, a run for another SHA only, a run still in progress, a red, skipped or
  cancelled run, or a green run whose clippy step did not run;
* exit 2: the verdict could not be read (bad arguments, `gh` missing or failing, or an answer
  that is not a list of runs or jobs).

Only 0 is a pass. It never starts a run and never waits.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys

WORKFLOW = "preflight.yml"
CLIPPY_STEP = "cargo clippy --all-targets -D warnings"
RUN_FIELDS = "databaseId,headSha,event,status,conclusion,url"
EVENTS = ("push", "workflow_dispatch")


class Unreadable(Exception):
    """The verdict could not be read; the caller must not treat this as a pass."""


def gh_json(args: list[str]) -> object:
    try:
        done = subprocess.run(["gh", *args], capture_output=True, text=True, timeout=60, check=False)
    except (OSError, subprocess.TimeoutExpired) as error:
        raise Unreadable(f"gh could not run: {error}") from error
    if done.returncode != 0:
        detail = (done.stderr or done.stdout).strip().splitlines()
        raise Unreadable(f"gh exited {done.returncode}: {detail[-1] if detail else 'no output'}")
    try:
        return json.loads(done.stdout)
    except json.JSONDecodeError as error:
        raise Unreadable(f"gh returned no JSON: {error}") from error


def records(value: object, what: str) -> list[dict]:
    if not isinstance(value, list) or not all(isinstance(item, dict) for item in value):
        raise Unreadable(f"gh did not return a list of {what}")
    return value


def clippy_passed(answer: object) -> bool:
    """True when a green job ran the clippy step to success; a skipped job proves nothing."""
    jobs = records(answer.get("jobs") if isinstance(answer, dict) else None, "jobs")
    return any(
        step.get("name") == CLIPPY_STEP and step.get("conclusion") == "success"
        for job in jobs
        if job.get("conclusion") == "success"
        for step in records(job.get("steps") or [], "steps")
    )


def verdict(sha: str, runs: object, jobs_of) -> tuple[bool, str]:
    """(passed, reason) for `sha`. `jobs_of(run_id)` reads one run's jobs."""
    exact = [run for run in records(runs, "runs") if run.get("headSha") == sha]
    if not exact:
        others = sorted({str(run.get("headSha"))[:12] for run in runs})
        if others:
            return False, f"no {WORKFLOW} run for this commit (runs exist only for {', '.join(others)})"
        return False, f"no {WORKFLOW} run for this commit; push the branch or dispatch the workflow"
    # The newest run decides. An older green run does not outvote a newer one that is still
    # running, was cancelled or failed: someone asked again, and that answer is not in yet.
    run = max(exact,key=lambda item: int(item.get("databaseId") or 0))
    where = f"run {run.get('databaseId')} {run.get('url') or ''}".strip()
    if run.get("status") != "completed":
        return False, f"{where} is still {run.get('status')}; it is not a verdict yet"
    if run.get("event") not in EVENTS:
        return False, f"{where} was started by {run.get('event')}, not by a push or a dispatch"
    if run.get("conclusion") == "cancelled":
        return False, f"{where} was cancelled; dispatch {WORKFLOW} on the branch again"
    if run.get("conclusion") != "success":
        return False, f"{where} concluded {run.get('conclusion')}"
    if not clippy_passed(jobs_of(run.get("databaseId"))):
        return False, f"{where} is green but its step `{CLIPPY_STEP}` did not pass"
    return True, where


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description="the hosted compile/lint verdict for one commit")
    parser.add_argument("--sha", required=True)
    parser.add_argument("--repo", default="")
    args = parser.parse_args(argv)
    sha = args.sha.strip().lower()
    if not re.fullmatch(r"[0-9a-f]{40}", sha):
        print(f"preflight-verdict: UNREADABLE — not a full commit SHA: {args.sha!r}", file=sys.stderr)
        return 2
    repo = ["--repo", args.repo] if args.repo else []
    try:
        runs = gh_json(
            ["run", "list", "--workflow", WORKFLOW, "--commit", sha, "--limit", "50",
             "--json", RUN_FIELDS, *repo]
        )
        passed, reason = verdict(
            sha, runs, lambda run_id: gh_json(["run", "view", str(run_id), "--json", "jobs", *repo])
        )
    except Unreadable as error:
        print(f"preflight-verdict: UNREADABLE for {sha} — {error}", file=sys.stderr)
        return 2
    print(f"preflight-verdict: {'PASS' if passed else 'REFUSED'} for {sha} — {reason}")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
