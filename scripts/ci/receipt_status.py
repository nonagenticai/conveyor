#!/usr/bin/env python3
"""receipt_status — does a committed receipt exercise a scenario, or block it?

A receipt line naming a scenario id is evidence only when it records an exercised outcome
(MEASURED, PASS/PASSED, executed, NOT OWED, mitigated, ...). A line in the GATED,
NOT RUN or UNPROVEN state is a refusal, never a pass. Later records for the same id supersede
earlier rows (the 2026-12-15 strata re-measurement supersedes the P8 GATED rows), so the last
status recorded for the id decides.

A GATED row may pass only through an explicit waiver: the id must be listed in
`docs/evidence/gated-receipt-waivers.json` with an issue number, and that issue must be OPEN in
the offline issue registry (`docs/design/data/issues.json`). The check fails closed when the
waiver register is unreadable/malformed, the issue registry is unreadable, or the waiver issue is
CLOSED or unknown. A GATED row with no waiver still fails.

    receipt_status.py --receipt FILE --id ID
    receipt_status.py --receipt FILE --marker TEXT
    receipt_status.py --receipt FILE --id ID --waivers PATH --issues PATH

Exit 0 the receipt records the id/marker as exercised or as GATED waived to an OPEN issue,
1 it is blocked/missing/waived to a closed or unknown issue, 2 unreadable input or usage.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_WAIVERS = ROOT / "docs" / "evidence" / "gated-receipt-waivers.json"
DEFAULT_ISSUES = ROOT / "docs" / "design" / "data" / "issues.json"
WAIVER_SCHEMA = "gated-receipt-waivers/v1"

BLOCKED_RE = re.compile(
    r"\b(?:GATED|NOT[\s-]RUN|UNPROVEN|NEEDS-LIVE)\b",
    re.IGNORECASE,
)
GATED_RE = re.compile(r"\bGATED\b", re.IGNORECASE)
EXERCISED_RE = re.compile(
    r"\b(?:MEASURED|PASS(?:ED)?|executed|mitigated|NOT[\s-]OWED|approved|read[\s-]back)\b"
    r"|\bexit\s+0\b",
    re.IGNORECASE,
)


def classify_line(line: str) -> str:
    """`blocked`, `exercised` or `neutral` for one receipt line."""
    if BLOCKED_RE.search(line):
        return "blocked"
    if EXERCISED_RE.search(line):
        return "exercised"
    return "neutral"


def id_pattern(scenario_id: str) -> re.Pattern:
    """Exact token boundaries: `REL.5` never matches inside `RESL.7`."""
    return re.compile(
        rf"(?<![A-Za-z0-9._-]){re.escape(scenario_id)}(?![A-Za-z0-9._-])"
    )


def load_waivers(path: Path) -> tuple[dict[str, list[int]], str]:
    """(scenario id -> waived issue numbers, error note). An absent file is no waivers."""
    try:
        raw = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        return {}, ""
    except OSError as error:
        return {}, f"waiver register {path} is unreadable: {error}"
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as error:
        return {}, f"waiver register {path} is not valid JSON: {error}"
    if not isinstance(data, dict) or data.get("schema") != WAIVER_SCHEMA:
        return {}, f"waiver register {path} is not a `{WAIVER_SCHEMA}` record"
    waivers: dict[str, list[int]] = {}
    rows = data.get("waivers")
    if not isinstance(rows, list):
        return {}, f"waiver register {path} has no `waivers` list"
    for index, row in enumerate(rows):
        if not isinstance(row, dict):
            return {}, f"waiver register entry {index} is not an object"
        scenario_id = str(row.get("id") or "").strip()
        issue_raw = row.get("issue")
        if isinstance(issue_raw, str):
            issue_raw = issue_raw.strip().lstrip("#")
        try:
            issue = int(issue_raw)
        except (TypeError, ValueError):
            issue = 0
        if not scenario_id or issue <= 0:
            return {}, f"waiver register entry {index} requires `id` and a positive issue number"
        waivers.setdefault(scenario_id, []).append(issue)
    return waivers, ""


def load_issue_states(path: Path) -> tuple[dict[int, str], str]:
    """(issue number -> state, error note) from the offline issue registry."""
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        return {}, f"offline issue registry {path} is unreadable: {error}"
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as error:
        return {}, f"offline issue registry {path} is not valid JSON: {error}"
    rows = data.get("issues") if isinstance(data, dict) else data
    if not isinstance(rows, list):
        return {}, f"offline issue registry {path} carries no issue list"
    states: dict[int, str] = {}
    for row in rows:
        if not isinstance(row, dict):
            continue
        try:
            number = int(row.get("number"))
        except (TypeError, ValueError):
            continue
        states[number] = str(row.get("state") or "").upper()
    return states, ""


def waived_blocked(
    scenario_id: str,
    line: str,
    waivers: dict[str, list[int]],
    issue_states: dict[int, str],
    waivers_error: str,
    issues_error: str,
    waivers_path: Path,
    issues_path: Path,
) -> tuple[str, str] | None:
    """(status, detail) for a blocked GATED row, or None when no waiver applies."""
    if not GATED_RE.search(line):
        return None
    if waivers_error:
        return (
            "blocked",
            f"waived GATED row for `{scenario_id}` refused: {waivers_error}",
        )
    issues = waivers.get(scenario_id)
    if not issues:
        return (
            "blocked",
            f"GATED row for `{scenario_id}` has no waiver in {waivers_path.name}",
        )
    if issues_error:
        return (
            "blocked",
            f"waived GATED row for `{scenario_id}` refused: {issues_error}",
        )
    closed: list[str] = []
    unknown: list[str] = []
    for issue in issues:
        state = issue_states.get(issue)
        if state == "OPEN":
            return (
                "waived",
                f"GATED row for `{scenario_id}` waived to open issue #{issue} "
                f"({issues_path.name} state OPEN): {line[:160]}",
            )
        if state is None:
            unknown.append(f"#{issue}")
        else:
            closed.append(f"#{issue} {state}")
    parts = []
    if closed:
        parts.append("closed: " + ", ".join(closed))
    if unknown:
        parts.append("unknown to the offline issue registry: " + ", ".join(unknown))
    return (
        "blocked",
        f"waived GATED row for `{scenario_id}` refused — "
        + "; ".join(parts)
        + f": {line[:160]}",
    )


def status_for_id(
    text: str,
    scenario_id: str,
    waivers: dict[str, list[int]] | None = None,
    issue_states: dict[int, str] | None = None,
    waivers_error: str = "",
    issues_error: str = "",
    waivers_path: Path = DEFAULT_WAIVERS,
    issues_path: Path = DEFAULT_ISSUES,
) -> tuple[str, str]:
    """(status, detail) for one scenario id; status is exercised, waived, blocked or missing."""
    waivers = waivers or {}
    issue_states = issue_states or {}
    pattern = id_pattern(scenario_id)
    mentions: list[tuple[int, str, str]] = []
    for number, line in enumerate(text.splitlines(), 1):
        if pattern.search(line):
            marks = classify_line(line)
            if marks != "neutral":
                mentions.append((number, marks, line.strip()))
    if not mentions:
        return "missing", f"the receipt never records `{scenario_id}`"
    # The last non-neutral mention decides; a later measured row supersedes an earlier GATED row.
    number, marks, line = mentions[-1]
    if marks == "blocked":
        outcome = waived_blocked(
            scenario_id,
            line,
            waivers,
            issue_states,
            waivers_error,
            issues_error,
            waivers_path,
            issues_path,
        )
        if outcome is not None:
            status, detail = outcome
            return status, f"line {number} {detail}"
        return (
            "blocked",
            f"line {number} records `{scenario_id}` as GATED/blocked, never exercised: {line[:160]}",
        )
    return "exercised", f"line {number} records `{scenario_id}` exercised: {line[:160]}"


def status_for_marker(text: str, marker: str) -> tuple[str, str]:
    """(status, detail) for a literal marker; a marker only on a blocked line is not proof."""
    lines = [
        (number, line)
        for number, line in enumerate(text.splitlines(), 1)
        if marker in line
    ]
    if not lines:
        return "missing", f"the receipt lacks `{marker}`"
    statuses = [(number, classify_line(line), line.strip()) for number, line in lines]
    exercised = [entry for entry in statuses if entry[1] == "exercised"]
    if exercised:
        number, _, line = exercised[-1]
        return "exercised", f"line {number} records `{marker}`: {line[:160]}"
    blocked = [entry for entry in statuses if entry[1] == "blocked"]
    if blocked:
        number, _, line = blocked[-1]
        return (
            "blocked",
            f"line {number} records `{marker}` only as GATED/blocked: {line[:160]}",
        )
    number, _, line = statuses[-1]
    return "exercised", f"line {number} carries `{marker}`: {line[:160]}"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--receipt", required=True, metavar="PATH")
    parser.add_argument("--id", dest="scenario_id", default="", metavar="ID")
    parser.add_argument("--marker", default="", metavar="TEXT")
    parser.add_argument("--waivers", default=str(DEFAULT_WAIVERS), metavar="PATH")
    parser.add_argument("--issues", default=str(DEFAULT_ISSUES), metavar="PATH")
    args = parser.parse_args()
    if bool(args.scenario_id) == bool(args.marker):
        print("receipt_status: give exactly one of --id or --marker", file=sys.stderr)
        return 2
    try:
        text = Path(args.receipt).read_text(encoding="utf-8", errors="replace")
    except OSError as error:
        print(f"receipt_status: {error}", file=sys.stderr)
        return 2
    if args.scenario_id:
        waivers_path = Path(args.waivers)
        issues_path = Path(args.issues)
        waivers, waivers_error = load_waivers(waivers_path)
        issue_states, issues_error = load_issue_states(issues_path)
        status, detail = status_for_id(
            text,
            args.scenario_id,
            waivers=waivers,
            issue_states=issue_states,
            waivers_error=waivers_error,
            issues_error=issues_error,
            waivers_path=waivers_path,
            issues_path=issues_path,
        )
    else:
        status, detail = status_for_marker(text, args.marker)
    print(f"{status}: {detail}")
    return 0 if status in {"exercised", "waived"} else 1


if __name__ == "__main__":
    sys.exit(main())
