"""One clock for every date-dependent CI check.

Why: `scripts/check-registers.py` read `datetime.now().date()` directly, so the review-at verdict
turned red at midnight on 2026-12-09 with no code change anywhere (measured: 92 register rows
crossed their `review_at` and every merge queue run failed). A date-dependent check must take the
date as an input, so the same tree produces the same verdict and a fixture can pin it.

`--now` accepts `YYYY-MM-DD` (a date) or a full ISO-8601 instant; a bare date is midnight UTC.
"""

from __future__ import annotations

import datetime as dt

__all__ = ["parse_date", "parse_instant", "review_overdue", "utc_now", "utc_today"]


def utc_now() -> dt.datetime:
    """The current instant, aware UTC. The package's only call to the wall clock."""
    return dt.datetime.now(dt.UTC)


def parse_instant(value: str | None) -> dt.datetime:
    """An ISO-8601 instant as aware UTC. An empty value is the current instant."""
    if not value:
        return utc_now()
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    parsed = dt.datetime.fromisoformat(text)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=dt.UTC)
    return parsed.astimezone(dt.UTC)


def parse_date(value: str | None) -> dt.date:
    """`--now` as a UTC date."""
    return parse_instant(value).date()


def utc_today(now: dt.datetime | None = None) -> dt.date:
    """The UTC date of `now`, or of the wall clock when none is injected."""
    return (now or utc_now()).astimezone(dt.UTC).date()


def review_overdue(review_at: dt.date, today: dt.date) -> bool:
    """A review date is overdue strictly after it has passed (the register's rule)."""
    return review_at < today
