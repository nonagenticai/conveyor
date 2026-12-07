#!/usr/bin/env python3
"""wip.py — the work-in-progress cap on active delivery lanes.

WHY THIS EXISTS
---------------
The owner asked for a WIP cap on 2026-12-07. The four-lane limit had been withdrawn on
2026-11-29 because the owner had not asked for it (#993), and the Build Control page recorded
"No cap is applied here (owner decision 2026-12-04)". The 2026-12-07 direction reverses that,
deliberately and on the record: at most `LANE_CAP` active lanes exist at claim time, and an
over-cap claim proceeds only with an audited `--override-reason` that the claim comment records.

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

# Owner direction, 2026-12-07. The number is the withdrawn 2026-11-29 policy's number,
# re-introduced by the owner, not by a session; do not change it without a dated direction.
LANE_CAP = 4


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
        ("three lanes -> below the cap, a fourth claim is admitted", 3,
         {"cap": LANE_CAP, "count": 3, "over": False, "at_cap": False}),
        ("four lanes -> at the cap, a new claim waits", 4,
         {"cap": LANE_CAP, "count": 4, "over": False, "at_cap": True}),
        ("five lanes -> over the cap, the drain is overdue", 5,
         {"cap": LANE_CAP, "count": 5, "over": True, "at_cap": True}),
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
