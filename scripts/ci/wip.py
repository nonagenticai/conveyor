#!/usr/bin/env python3
"""wip.py — the work-in-progress cap on active delivery lanes.

WHY THIS EXISTS
---------------
The owner asked for a WIP cap on 2026-12-07 and set it at eight lanes on 2026-12-08. The
four-lane limit had been withdrawn on 2026-11-29 because the owner had not asked for it (#993),
and the Build Control page recorded "No cap is applied here (owner decision 2026-12-04)". The
2026-12-07 direction reverses that, deliberately and on the record, and the 2026-12-08 decision
fixes the number: at most eight active lanes exist at claim time, and an over-cap claim proceeds
only with an audited `--override-reason` that the claim comment records.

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

# Owner decision, 2026-12-08: eight lanes, raised from the four the owner re-introduced on
# 2026-12-07 (itself the withdrawn 2026-11-29 policy's number). The number is the owner's, not
# a session's; do not change it without a dated direction.
LANE_CAP = 8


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


def self_test() -> int:
    """Fixture matrix: the boundaries the gate and the report both depend on."""
    cases = [
        # name, count, expected state
        ("zero lanes -> below the cap", 0,
         {"cap": LANE_CAP, "count": 0, "over": False, "at_cap": False}),
        ("seven lanes -> below the cap, an eighth claim is admitted", 7,
         {"cap": LANE_CAP, "count": 7, "over": False, "at_cap": False}),
        ("eight lanes -> at the cap, a new claim waits", 8,
         {"cap": LANE_CAP, "count": 8, "over": False, "at_cap": True}),
        ("nine lanes -> over the cap, the drain is overdue", 9,
         {"cap": LANE_CAP, "count": 9, "over": True, "at_cap": True}),
    ]
    failures = 0
    for name, count, want in cases:
        got = cap_state(count)
        if got == want:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}: {got!r} != {want!r}")
    print(f"\n{len(cases) - failures} passing, {failures} failing")
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(self_test())
