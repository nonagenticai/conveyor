#!/usr/bin/env python3
"""Which recorded tranche reviews the conformance audit must not judge as evidence.

The 2026-12-25 remediation decision R4 voids the 16 tranche reviews recorded 2026-12-21 for
tranches 0–13 as closure and authorisation evidence; they are kept as history, never deleted
(`docs/plans/programme-remediation-2026-12-25.md` § R4 and
`docs/plans/procedures/programme-record-reset.md` § Reconstructed reviews (R4)). The reset
plan (`scripts/programme-record-reset.py` `reviews_void`) names the same set, and the
conformance audit's `tranche_review_without_authorisation` and `tranche_exit_unmet` rules
skip those reviews through the one predicate below — the audit, the reset and the record's
procedure can never disagree about which reviews are void.

A second skip covers a `continue` review whose successor tranche (`number + 1`) is `retired`:
a `continue` cannot authorise a retired tranche and a retired tranche has no live exit to
judge. No other review is skipped.
"""

from __future__ import annotations

from typing import Any

# R4's exact set (docs/plans/programme-remediation-2026-12-25.md § R4; programme-record-reset.py
# reviews_void): the reconstructed reviews were recorded in one 2026-12-21 burst for tranches 0–13.
RESET_R4_MAX_TRANCHE = 13
RESET_R4_REVIEWED_PREFIX = "2026-12-21"


def voided_by_reset_r4(tranche_number: Any, reviewed_at: Any) -> bool:
    """Whether a review is one of the R4-voided reconstructed reviews (kept as history).

    True for a review of tranche `0..13` recorded on `2026-12-21` (the predicate
    `programme-record-reset.py` `reviews_void` used before it was shared here).
    """
    if not isinstance(tranche_number, int) or isinstance(tranche_number, bool):
        return False
    return tranche_number <= RESET_R4_MAX_TRANCHE and str(reviewed_at or "").startswith(
        RESET_R4_REVIEWED_PREFIX
    )


def review_exempt(tranche_number: Any, reviewed_at: Any, next_tranche_state: Any) -> bool:
    """Whether the audit skips this review in its authorisation and exit rules.

    Two documented cases: (a) the review is voided by R4 (`voided_by_reset_r4`); (b) the
    review's successor tranche state is `retired`, so a `continue` cannot authorise it.
    """
    if voided_by_reset_r4(tranche_number, reviewed_at):
        return True
    return (
        isinstance(tranche_number, int)
        and not isinstance(tranche_number, bool)
        and next_tranche_state == "retired"
    )
