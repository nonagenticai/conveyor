#!/usr/bin/env python3
"""check_exemptions.py — every coverage exemption names an OPEN slice, with a live review date.

`standards_coverage.py` proves a declared category's zero is exempted by a *dated* entry and fails
an undated or expired one. That check cannot see GitHub: this one proves each entry's owning issue
is still OPEN, so an exemption cannot outlive the slice that was delivering it (P3.3). The
record-agreement workflow runs it after a successful design-pack publish and on its hourly tick.

Exit codes: 0 every exemption is live; 1 at least one exemption is closed, unknown, undated or
expired (each named); 2 input trouble (a malformed table, no gh, no repository) — never a pass.

Usage:
    python3 -I scripts/ci/check_exemptions.py
    python3 -I scripts/ci/check_exemptions.py --exemptions E --repo owner/name
    python3 -I scripts/ci/check_exemptions.py --self-test
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
from datetime import date, timedelta
from pathlib import Path

# -I removes the script's directory from sys.path; both checks read one exemption table and one
# date rule, so the loader is imported from beside this file.
sys.path.insert(0, str(Path(__file__).resolve().parent))
import standards_coverage  # noqa: E402 — the coverage gate's single source (#1776 P1)

SCHEMA = "standards-exemptions/v1"

EXIT_OK = 0
EXIT_FAIL = 1
EXIT_INPUT = 2

OWNER_RE = re.compile(r"^#(\d+)$")


class InputError(Exception):
    """The exemption table cannot be read, or the check cannot run."""


def load_table(path: str | None) -> dict[str, dict[str, str]]:
    try:
        return standards_coverage.load_exemptions(Path(path) if path else None)
    except standards_coverage.InputError as error:
        raise InputError(str(error)) from None


def issue_state(number: int, repo: str) -> str | None:
    """The issue's state via gh, or None when the read failed or the number is not an issue."""
    result = subprocess.run(
        [
            "gh", "issue", "view", str(number), "--repo", repo,
            "--json", "state", "--jq", ".state",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        return None
    state = result.stdout.strip().upper()
    return state or None


def check(
    table: dict[str, dict[str, str]],
    state_of,
    today: date,
) -> tuple[bool, list[str], list[str]]:
    """(ok, live lines, failures): every exemption names an open issue and a live review date."""
    lines: list[str] = []
    failures: list[str] = []
    for category in sorted(table):
        entry = table[category]
        owner = str(entry.get("owner") or "")
        match = OWNER_RE.match(owner)
        if not match:
            failures.append(f"{category}: owner {owner!r} is not an issue number (#N)")
            continue
        if not standards_coverage.exemption_active(entry, today):
            failures.append(
                f"{category}: the exemption is not live "
                f"(review_at {entry.get('review_at') or 'missing'}; owner {owner})"
            )
            continue
        number = int(match.group(1))
        state = state_of(number)
        if state != "OPEN":
            failures.append(
                f"{category}: owning issue {owner} is {state or 'unreadable'}, not OPEN"
            )
            continue
        lines.append(f"{category}: {owner} OPEN; review {entry['review_at']}")
    return not failures, lines, failures


def self_test(today: date) -> int:
    failures = 0

    def check_case(label: str, passed: bool, detail: str = "") -> None:
        nonlocal failures
        if passed:
            print(f"PASS {label}")
        else:
            failures += 1
            print(f"FAIL {label}{': ' + detail if detail else ''}")

    # The fixtures are relative to the review clock: a hardcoded date silently becomes
    # "expired" the day after it is written, reddening the design-pack gate for every PR
    # (measured 2026-12-11, the day after the previous fixtures' review_at).
    live_review = (today + timedelta(days=30)).isoformat()
    expired_review = (today - timedelta(days=1)).isoformat()
    live = {"reason": "fixture", "owner": "#1925", "review_at": live_review}
    closed = {"reason": "fixture", "owner": "#9001", "review_at": live_review}
    expired = {"reason": "fixture", "owner": "#1925", "review_at": expired_review}
    undated = {"reason": "fixture", "owner": "#1925"}
    malformed = {"reason": "fixture", "owner": "1925", "review_at": live_review}
    states = {1925: "OPEN", 9001: "CLOSED"}

    ok, lines, problems = check({"decision": live}, states.get, today)
    check_case(
        "a live exemption naming an open slice passes",
        ok and any("#1925 OPEN" in line for line in lines),
        str(lines + problems),
    )
    ok, _lines, problems = check({"hollow": closed}, states.get, today)
    check_case(
        "a closed owning issue fails and is named",
        not ok and any("CLOSED" in problem for problem in problems),
        str(problems),
    )
    ok, _lines, problems = check({"expired": expired}, states.get, today)
    check_case(
        "an expired exemption fails and is named",
        not ok and any("not live" in problem for problem in problems),
        str(problems),
    )
    ok, _lines, problems = check({"undated": undated}, states.get, today)
    check_case(
        "an undated exemption fails and is named",
        not ok and any("not live" in problem for problem in problems),
        str(problems),
    )
    ok, _lines, problems = check({"malformed": malformed}, states.get, today)
    check_case(
        "a malformed owner fails and is named",
        not ok and any("not an issue number" in problem for problem in problems),
        str(problems),
    )
    ok, _lines, problems = check({"hollow": closed}, lambda _number: None, today)
    check_case(
        "an unreadable owning issue fails",
        not ok and any("unreadable" in problem for problem in problems),
        str(problems),
    )

    print(f"check-exemptions: self-test {'OK' if failures == 0 else f'FAILED ({failures})'}")
    return EXIT_OK if failures == 0 else EXIT_FAIL


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--exemptions", help="JSON {category: {reason, owner, review_at}} replacing the baseline"
    )
    parser.add_argument(
        "--repo", default=os.environ.get("GITHUB_REPOSITORY", ""),
        help="owner/name whose issues are read (default: GITHUB_REPOSITORY)",
    )
    parser.add_argument(
        "--today", type=date.fromisoformat,
        help="the review clock as YYYY-MM-DD (default: the UTC day the check runs on)",
    )
    parser.add_argument("--self-test", action="store_true", help="prove the verdicts on fixtures")
    args = parser.parse_args(argv)

    today = args.today or standards_coverage.utc_today()
    if args.self_test:
        return self_test(today)
    if not args.repo:
        print(
            "check-exemptions: no repository (pass --repo or set GITHUB_REPOSITORY)",
            file=sys.stderr,
        )
        return EXIT_INPUT
    try:
        table = load_table(args.exemptions)
    except InputError as error:
        print(f"check-exemptions: {error}", file=sys.stderr)
        return EXIT_INPUT
    ok, lines, problems = check(table, lambda number: issue_state(number, args.repo), today)
    for line in lines:
        print(f"check-exemptions: {line}")
    for problem in problems:
        print(f"check-exemptions: FAIL: {problem}", file=sys.stderr)
    if not ok:
        print(
            f"check-exemptions: FAIL: {len(problems)} exemption(s) are not live",
            file=sys.stderr,
        )
        return EXIT_FAIL
    print(f"check-exemptions: OK ({len(lines)} live exemption(s))")
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
