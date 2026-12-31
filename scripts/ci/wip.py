#!/usr/bin/env python3
"""wip.py — the work-in-progress cap on active delivery lanes.

WHY THIS EXISTS
---------------
The owner asked for a WIP cap on 2026-12-07 (four lanes), raised it to eight on 2026-12-08, to
twenty-four on 2026-12-10, to thirty on 2026-12-13, to fifty on 2026-12-15, and to one hundred on
2026-12-30: the live queue
measured 26 lanes on 2026-12-13 (admitted by audited overrides at twenty-four), so the owner
raised the cap rather than keep a number the queue routinely exceeds; on 2026-12-15 the live
queue measured 34 active lanes at cap thirty with 14 ready units, so the owner raised the cap to
fifty; on 2026-12-30 the live queue measured 74 active lanes at cap fifty, so the owner raised the
cap to one hundred, permanently and for all sessions, accepting that more work runs side by side on
a Mac and CI that are already overloaded; the cap reports the queue instead of refusing every
claim. The four-lane limit had been withdrawn on 2026-11-29
because the owner had not asked for it (#993), and the Build Control page recorded "No cap is
applied here (owner decision 2026-12-04)". The 2026-12-07 direction reverses that, deliberately and
on the record, and each later decision fixes the number: at most `LANE_CAP` active lanes exist at
claim time, and an over-cap claim proceeds only with an audited `--override-reason` that the claim
comment records.

A lane is the board's evidence, never a label: a live `issue/<n>-*` branch or an open PR from one
(`board.py`'s `active_lanes`). A `status:claimed` issue with neither is a reservation, not a lane.
The cap never closes or releases an existing claim; it makes a new one wait until the count is
below it.

This module is pure and is the single source of the cap: `board.py` imports `LANE_CAP` and
`cap_state` for both `--claim-check` and the queue report, so the gate and the board cannot
disagree about what a lane is or how many are allowed.

Usage:
    python3 scripts/ci/wip.py    # the fixture matrix
"""

from __future__ import annotations

import re
from datetime import datetime, timezone

# Owner decision, 2026-12-30: one hundred lanes, raised from the fifty of 2026-12-15. The live queue
# measured 74 active lanes at cap fifty on 2026-12-30; the owner chose a permanent raise for all
# sessions, knowing the Mac and CI are already overloaded.
# Owner decision, 2026-12-15: fifty lanes, raised from the thirty of 2026-12-13 (the twenty-four
# of 2026-12-10, the eight of 2026-12-08, the four of 2026-12-07, the withdrawn 2026-11-29
# policy's number). The live queue measured 34 active lanes at cap thirty on 2026-12-15 with 14
# ready units; the owner raised the cap to fifty with headroom. The 2026-12-13 decision raised
# the cap to thirty from twenty-four because the live queue measured 26 lanes on 2026-12-13,
# admitted by audited overrides at twenty-four. The number is the owner's, not a session's; do
# not change it without a dated direction.
LANE_CAP = 100

# #2029: a live claim with no open pull request and no commit in this many days is stale. Seven
# days is one weekly PMO cycle and survives a weekend. The number is the gate's, not a session's.
STALE_CLAIM_DAYS = 7

# An open pull request's head ref, e.g. `issue/950-x` or `issue/950`; a non-issue head is ignored.
OPEN_PR_HEAD = re.compile(r"^issue/(?P<n>[0-9]+)(?:-|$)")


def cap_state(count: int) -> dict:
    """The cap and the count, plus the two booleans the gate and the report read.

    - `over`   — strictly above the cap: the queue is already in breach and owes a drain.
    - `at_cap` — at OR above the cap: a NEW claim is refused (`board.py --claim-check`),
      because admitting one more lane would put the queue over. Existing claims are honoured.

    Pure over the count, so the self-test needs no network, git or clock.
    """
    return {
        "cap": LANE_CAP,
        "count": count,
        "over": count > LANE_CAP,
        "at_cap": count >= LANE_CAP,
    }


def _parse_iso(value: str | None) -> datetime | None:
    """An ISO-8601 timestamp as an aware datetime; anything unreadable is None."""
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        moment = datetime.fromisoformat(value.replace("Z", "+00:00"))
    except ValueError:
        return None
    if moment.tzinfo is None:
        moment = moment.replace(tzinfo=timezone.utc)
    return moment


def open_pr_issues(pr_heads: list[str] | None) -> set[int]:
    """Issue numbers with an open pull request whose head is an `issue/<n>*` ref."""
    numbers = set()
    for head in pr_heads or []:
        match = OPEN_PR_HEAD.match(head or "")
        if match:
            numbers.add(int(match.group("n")))
    return numbers


def stale_claims(
    claims: list[dict] | None,
    pr_heads: list[str] | None,
    last_commits: dict[str, str | None] | None,
    now: datetime,
) -> list[dict]:
    """The live claims with no open PR whose tip is at or beyond `STALE_CLAIM_DAYS`.

    One row per named claim: `{issue, ref, last_commit_at, age_days}`. A claim with an
    unreadable or missing tip date is returned with `last_commit_at` and `age_days` `None` —
    unknown, never fresh, and never counted stale — so the caller names it rather than losing
    it. A claim with an open pull request on its issue is never stale. `now` must be aware;
    `last_commits` maps a claim's head sha to its tip commit date.
    """
    open_numbers = open_pr_issues(pr_heads)
    rows = []
    for branch in claims or []:
        issue = branch.get("issue")
        if issue in open_numbers:
            continue
        date_text = (last_commits or {}).get(branch.get("head_sha"))
        moment = _parse_iso(date_text)
        if moment is None:
            rows.append({"issue": issue, "ref": branch.get("ref"),
                         "last_commit_at": None, "age_days": None})
            continue
        age_seconds = (now - moment).total_seconds()
        if age_seconds >= STALE_CLAIM_DAYS * 86400:
            rows.append({"issue": issue, "ref": branch.get("ref"),
                         "last_commit_at": date_text,
                         "age_days": int(age_seconds // 86400)})
    return sorted(rows, key=lambda row: (row["issue"] or 0, row["ref"] or ""))


def self_test() -> int:
    """Fixture matrix: the boundaries the gate and the report both depend on."""
    # The boundaries are derived from `LANE_CAP`, never written as literals, so raising the cap
    # cannot leave the fixture asserting a number the gate no longer uses.
    cap = LANE_CAP
    cases = [
        # name, count, expected state
        ("zero lanes -> below the cap", 0,
         {"cap": cap, "count": 0, "over": False, "at_cap": False}),
        (f"{cap - 1} lanes -> below the cap, the next claim is admitted", cap - 1,
         {"cap": cap, "count": cap - 1, "over": False, "at_cap": False}),
        (f"{cap} lanes -> at the cap, a new claim waits", cap,
         {"cap": cap, "count": cap, "over": False, "at_cap": True}),
        (f"{cap + 1} lanes -> over the cap, the drain is overdue", cap + 1,
         {"cap": cap, "count": cap + 1, "over": True, "at_cap": True}),
    ]
    # #2029: a claim that has gone quiet is named; a fresh claim and a branch with an open PR
    # are not; an unreadable or missing tip date is unknown, never fresh.
    now = datetime(2026, 12, 10, 12, 0, 0, tzinfo=timezone.utc)
    claims = [
        {"issue": 2029, "ref": "issue/2029-stale-claim-surface", "head_sha": "s1"},
        {"issue": 2030, "ref": "issue/2030-fresh", "head_sha": "s2"},
        {"issue": 2031, "ref": "issue/2031-with-pr", "head_sha": "s3"},
        {"issue": 2032, "ref": "issue/2032-unreadable", "head_sha": "s4"},
        {"issue": 2033, "ref": "issue/2033-missing", "head_sha": "s5"},
    ]
    stale = stale_claims(
        claims,
        ["issue/2031-with-pr"],
        {
            "s1": "2026-12-03T12:00:00Z",  # exactly seven days -> stale
            "s2": "2026-12-09T12:00:00Z",  # one day -> fresh
            "s3": "2026-11-01T00:00:00Z",  # old tip, but an open PR -> never stale
            "s4": "not-a-date",            # unreadable -> unknown
            # s5 is absent                         missing -> unknown
        },
        now,
    )
    by_issue = {row["issue"]: row for row in stale}
    stale_cases = [
        ("a stale claim is named with its issue, ref, date and age",
         by_issue.get(2029) is not None
         and by_issue[2029]["ref"] == "issue/2029-stale-claim-surface"
         and by_issue[2029]["last_commit_at"] == "2026-12-03T12:00:00Z"
         and by_issue[2029]["age_days"] == 7,
         f"{stale!r}"),
        ("a fresh claim is not named", 2030 not in by_issue, f"{stale!r}"),
        ("a branch with an open PR is never stale", 2031 not in by_issue, f"{stale!r}"),
        ("an unreadable date is unknown, never fresh",
         2032 in by_issue and by_issue[2032]["last_commit_at"] is None
         and by_issue[2032]["age_days"] is None, f"{stale!r}"),
        ("a missing date is unknown, never fresh",
         2033 in by_issue and by_issue[2033]["age_days"] is None, f"{stale!r}"),
    ]

    failures = 0
    for name, count, want in cases:
        got = cap_state(count)
        if got == want:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}: {got!r} != {want!r}")
    for name, ok, detail in stale_cases:
        if ok:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}: {detail}")
    total = len(cases) + len(stale_cases)
    print(f"\n{total - failures} passing, {failures} failing")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(self_test())
