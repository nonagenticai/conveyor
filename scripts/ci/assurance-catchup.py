#!/usr/bin/env python3
"""assurance-catchup.py — dispatch a daily workflow whose scheduled fire is stale.

WHY THIS EXISTS
---------------
GitHub's scheduler has measurably dropped and delayed this repository's daily crons (#314 is the
earlier precedent; measured again 2026-12-09: acceptance's 06:20Z fire absent, the 2026-12-08
18:39Z schedule run failed, and schedule events landing 9-13 h late). The two daily workflows —
acceptance.yml and pmo-review.yml — cannot self-heal within the hour the way the hourly ones do,
so this catch-up runs every hour, reads each target's newest run and dispatches the workflow when
nothing has started within the staleness horizon (default 26 h: one missed daily fire plus
scheduling slack). An in-flight run always suppresses the dispatch; the operator can force both.

Every decision is named on stdout. `gh` is the only external call, so the fixture puts a stub on
PATH and serves the run lists itself; no network, no database.

Exit codes: 0 every decision completed; 3 a gh call failed.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from datetime import datetime, timedelta, timezone

# The daily workflows this catch-up owns. `dispatch_args` is what the dispatch adds: the
# acceptance schedule passes `skip_commands=true`, so a catch-up fire costs what the schedule
# costs. The hourly workflows are out of scope — they self-heal within the hour.
TARGETS = (
    {"workflow": "acceptance.yml", "dispatch_args": ["-f", "skip_commands=true"]},
    {"workflow": "pmo-review.yml", "dispatch_args": []},
)

# gh's run statuses that mean the workflow is already running or waiting to: dispatching over
# them would queue a duplicate, so they suppress regardless of the run's age.
IN_FLIGHT = {"queued", "in_progress", "waiting", "requested", "pending"}

DEFAULT_STALE_HOURS = 26


def fail(message: str) -> None:
    print(f"assurance-catchup: REFUSED — {message}", file=sys.stderr)
    sys.exit(3)


def gh(args: list[str]) -> subprocess.CompletedProcess[str]:
    """One `gh` call. Any failure is exit 3: a decision this script cannot read is not a pass."""
    try:
        return subprocess.run(["gh", *args], capture_output=True, text=True, check=True)
    except FileNotFoundError:
        fail("gh is not on PATH")
    except subprocess.CalledProcessError as error:
        detail = (error.stderr or error.stdout or "").strip()
        fail(f"gh {' '.join(args)} failed ({error.returncode}): {detail}")


def parse_ts(value: str) -> datetime:
    """An ISO 8601 instant; a value without an offset is UTC (gh always sends Z)."""
    parsed = datetime.fromisoformat(value.replace("Z", "+00:00"))
    return parsed if parsed.tzinfo else parsed.replace(tzinfo=timezone.utc)


def newest_run(workflow: str) -> dict | None:
    """The workflow's newest run, or None when it has none."""
    result = gh(
        ["run", "list", "--workflow", workflow, "--limit", "1", "--json", "createdAt,status"]
    )
    try:
        rows = json.loads(result.stdout or "[]")
    except json.JSONDecodeError as error:
        fail(f"gh run list --workflow {workflow} returned unreadable JSON: {error}")
    if not isinstance(rows, list):
        fail(f"gh run list --workflow {workflow} returned a {type(rows).__name__}, not a list")
    return rows[0] if rows else None


def decide(
    workflow: str, now: datetime, stale_after_hours: float, force: bool
) -> tuple[bool, str]:
    """(dispatch?, the named decision) for one target."""
    if force:
        return True, "forced by the operator -> dispatch"
    run = newest_run(workflow)
    if run is None:
        return True, "no run recorded -> dispatch"
    status = str(run.get("status") or "").lower()
    created = run.get("createdAt")
    if not isinstance(created, str):
        fail(f"{workflow}'s newest run carries no createdAt")
    hours = (now - parse_ts(created)).total_seconds() / 3600
    if status in IN_FLIGHT:
        return False, f"newest run started {hours:.1f} h ago and is {status} (in flight) -> suppressed"
    if hours >= stale_after_hours:
        return True, f"newest run started {hours:.1f} h ago (>= {stale_after_hours:g} h) -> dispatch"
    return False, f"newest run started {hours:.1f} h ago (< {stale_after_hours:g} h) -> suppressed"


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Dispatch the daily workflows whose newest run is stale."
    )
    parser.add_argument(
        "--stale-after-hours",
        type=float,
        default=DEFAULT_STALE_HOURS,
        help=f"dispatch when no run started within this many hours (default {DEFAULT_STALE_HOURS})",
    )
    parser.add_argument(
        "--force", action="store_true", help="dispatch every target regardless of its newest run"
    )
    parser.add_argument(
        "--now", default=None, help="the decision instant (ISO 8601; default: now UTC)"
    )
    args = parser.parse_args()

    now = parse_ts(args.now) if args.now else datetime.now(timezone.utc)
    for target in TARGETS:
        workflow = target["workflow"]
        dispatch, decision = decide(workflow, now, args.stale_after_hours, args.force)
        print(f"{workflow}: {decision}")
        if dispatch:
            gh(["workflow", "run", workflow, *target["dispatch_args"]])
    return 0


if __name__ == "__main__":
    sys.exit(main())
