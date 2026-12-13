"""The run's queue wait and wall time (the #17 P4 instrument), ported from `ci_timing.py`.

The published entrypoint stays `scripts/ci/ci_timing.py`; that file is a shim that delegates
here. The output contract is unchanged:

    stdout: queue_wait_s=<int> when measured, else exactly queue_wait_s=unmeasured
    with --summary PATH, the CI timing table is appended to that file
    exit 0 for every data problem; 2 only for bad arguments

A value that does not parse as ISO-8601 (including the quote-wrapped form the old `jq` produced)
is not a measurement, so the metric is never a number it did not measure.
"""

from __future__ import annotations

import argparse
import json
import sys
from datetime import UTC, datetime
from pathlib import Path

from . import clock

__all__ = [
    "documents",
    "main",
    "parse_time",
    "queue_wait_seconds",
    "scan",
    "summary_rows",
]


def documents(raw: str):
    """Yield each JSON document in `raw` (the pages `gh api --paginate` concatenates)."""
    decoder = json.JSONDecoder()
    index, length = 0, len(raw)
    while index < length:
        while index < length and raw[index] in " \t\r\n":
            index += 1
        if index >= length:
            break
        try:
            document, index = decoder.raw_decode(raw, index)
        except json.JSONDecodeError:
            return
        yield document


def parse_time(value) -> datetime | None:
    """An ISO-8601 timestamp as an aware UTC datetime, or None when it does not parse."""
    if not isinstance(value, str):
        return None
    text = value.strip()
    if not text:
        return None
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        parsed = datetime.fromisoformat(text)
    except ValueError:
        return None
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=UTC)
    return parsed


def scan(raw: str):
    """The earliest parseable `started_at`, its raw text, and the first raw text seen."""
    earliest: datetime | None = None
    earliest_raw: str | None = None
    first_raw: str | None = None
    for document in documents(raw):
        pages = document if isinstance(document, list) else [document]
        for page in pages:
            if not isinstance(page, dict):
                continue
            jobs = page.get("jobs")
            if not isinstance(jobs, list):
                continue
            for job in jobs:
                if not isinstance(job, dict):
                    continue
                value = job.get("started_at")
                if not isinstance(value, str) or not value.strip():
                    continue
                if first_raw is None:
                    first_raw = value
                parsed = parse_time(value)
                if parsed is not None and (earliest is None or parsed < earliest):
                    earliest, earliest_raw = parsed, value
    return earliest, earliest_raw, first_raw


def queue_wait_seconds(created_at: str, raw: str) -> int | None:
    """The run-created → first-job-start delta in whole seconds, or None when unmeasurable."""
    created = parse_time(created_at)
    earliest, _, _ = scan(raw)
    if created is None or earliest is None:
        return None
    return max(int((earliest - created).total_seconds()), 0)


def summary_rows(
    created_at: str,
    wait: int | None,
    first_raw: str | None,
    event: str,
    run_url: str,
    now_raw: str | None,
) -> list[str]:
    """The `### CI timing` table rows, with an unreadable answer named as such."""
    if wait is not None:
        wait_cell = f"{wait} s"
    else:
        wait_cell = (
            "unmeasured (created_at="
            f"{created_at.strip() or 'empty'} first_started={first_raw or 'empty'})"
        )
    created = parse_time(created_at)
    now = parse_time(now_raw) if now_raw else clock.utc_now()
    if created is not None and now is not None:
        stamp = now.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")
        wall_cell = f"{max(int((now - created).total_seconds()), 0)} s (at {stamp})"
    else:
        wall_cell = "unreadable (created_at empty)"
    return [
        "### CI timing",
        "",
        "| field | value |",
        "|---|---|",
        f"| event | {event} |",
        f"| run | {run_url} |",
        f"| queue wait (run created → first job start) | {wait_cell} |",
        f"| wall time so far | {wall_cell} |",
    ]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="the run's queue wait (#1754)")
    parser.add_argument("--created-at", required=True)
    parser.add_argument("--event", default="")
    parser.add_argument("--run-url", default="")
    parser.add_argument("--jobs-json", default="-", help="a file of pages, or - for stdin")
    parser.add_argument("--summary", default=None, help="append the CI timing table here")
    parser.add_argument("--now", default=None, help="the wall-clock reference (tests)")
    args = parser.parse_args(argv)

    if args.jobs_json == "-":
        raw = sys.stdin.read()
    else:
        try:
            raw = Path(args.jobs_json).read_text(encoding="utf-8", errors="replace")
        except OSError:
            raw = ""

    wait = queue_wait_seconds(args.created_at, raw)
    print(f"queue_wait_s={wait}" if wait is not None else "queue_wait_s=unmeasured")

    if args.summary:
        _, _, first_raw = scan(raw)
        rows = summary_rows(args.created_at, wait, first_raw, args.event, args.run_url, args.now)
        try:
            with open(args.summary, "a", encoding="utf-8") as handle:
                handle.write("\n".join(rows) + "\n")
        except OSError:
            pass
    return 0
