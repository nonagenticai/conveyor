"""The issue register's review-at rule, as a pure function over a snapshot.

This is the first slice of `scripts/check-registers.py` to move: the rule is the one that turned
the whole merge queue red at midnight on 2026-12-09, and it is the clock injection's proof. The
remaining registers move in a later unit.
"""

from __future__ import annotations

import datetime as dt
from typing import Any

from ..clock import review_overdue
from ..report import Finding

__all__ = ["ISSUE_STATES", "OPEN_ISSUE_STATES", "as_date", "overdue_findings"]

ISSUE_STATES = {"open", "accepted", "cancelled", "closed"}
OPEN_ISSUE_STATES = {"open"}


def as_date(value: Any) -> dt.date | None:
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        return dt.date.fromisoformat(value.strip()[:10])
    except ValueError:
        return None


def overdue_findings(items: list[dict[str, Any]], today: dt.date) -> list[Finding]:
    """One finding per open issue row whose `review_at` is before `today`."""
    findings: list[Finding] = []
    for row in items:
        if str(row.get("kind")) != "issue":
            continue
        if str(row.get("status")) not in OPEN_ISSUE_STATES:
            continue
        reviewed = as_date(row.get("review_at"))
        if reviewed is None:
            findings.append(
                Finding(
                    "issue_review_missing",
                    f"open issue {row.get('code') or row.get('title') or row.get('id')} has no "
                    "parseable review_at",
                    "",
                    0,
                )
            )
            continue
        if review_overdue(reviewed, today):
            findings.append(
                Finding(
                    "issue_review_overdue",
                    f"review_at {reviewed.isoformat()} is before {today.isoformat()}",
                )
            )
    return findings
