#!/usr/bin/env python3
"""receipt_status — does a committed receipt exercise a scenario, or block it?

A receipt line naming a scenario id is evidence only when it records an exercised outcome
(MEASURED, PASS/PASSED, executed, NOT OWED, mitigated, ...). A line in the GATED,
NOT RUN, UNPROVEN, FAILED, NOT PASSED, NOT EXECUTED, PENDING, TO FILL, DECISION-REQUIRED or
HANDED-OFF state is a refusal, never a pass. Later records for the same id supersede earlier rows
(the 2026-12-15 strata re-measurement supersedes the P8 GATED rows), so the last non-neutral
status recorded for the id decides — a later failure or pending row supersedes an earlier pass.

A GATED row may pass only through an explicit waiver: the id must be listed in
`docs/evidence/gated-receipt-waivers.json` (with an issue number, non-empty reason and an
`added` date), and that issue must be OPEN in the snapshot's embedded issue registry
(`docs/design/data/programme.json` `issue_registry`). The check fails closed when the waiver
register is unreadable/malformed, the issue registry is unreadable/malformed, the registry carries no
`issue-registry/v1` provenance (tenant, source, generated_at), the registry snapshot is stale
(more than one day older than the newest issue updatedAt), the waiver was added after the
registry snapshot date, or the waiver issue is CLOSED/unknown. A GATED row with no waiver still
fails.

Residual limitation: both the waiver register and the registry snapshot are committed files, so
a branch that edits both the issue state and its provenance together can still fabricate an OPEN
row; this is a static provenance/freshness guard, never a live GitHub read.

    receipt_status.py --receipt FILE --id ID
    receipt_status.py --receipt FILE --marker TEXT
    receipt_status.py --receipt FILE --id ID --waivers PATH --issues PATH

Exit 0 the receipt records the id/marker as exercised or as GATED waived to an OPEN issue,
1 it is blocked/missing/waived to a closed or unknown issue, 2 unreadable input or usage.
"""

from __future__ import annotations

import argparse
import datetime
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_WAIVERS = ROOT / "docs" / "evidence" / "gated-receipt-waivers.json"
DEFAULT_ISSUES = ROOT / "docs" / "design" / "data" / "programme.json"
WAIVER_SCHEMA = "gated-receipt-waivers/v1"
REGISTRY_SCHEMA = "issue-registry/v1"
REGISTRY_SOURCE = "github:nonagenticai/conveyor"
REGISTRY_TENANT = "nonagentic"
MAX_REGISTRY_LAG = datetime.timedelta(days=1)

# Zero-count failure phrases are a healthy outcome ("2 passed; 0 failed"), not a failure state.
ZERO_FAIL_RE = re.compile(r"\b(?:0|zero|no)\s+fail(?:ed|ures?)?\b", re.IGNORECASE)
# Outcome words a receipt line can claim. Negation or future/obligation wording before one of
# these is a refusal, even with intervening words (`not yet measured`, `has not been measured`,
# `will be measured`, `needs to be measured`, ...). `NOT OWED` is not an outcome word: it stays
# an exercised outcome below.
_SEP = r"[\s-]+"
_OUTCOME = r"(?:MEASURED|PASS(?:ED|ES|ING)?|EXECUTED|TESTED|APPROVED|MITIGATED|RUN|RUNNING)"
_NEGATION_MODIFIERS = (
    "YET|BEEN|CURRENTLY|NOW|EVER|FULLY|ACTUALLY|REALLY|TRULY|PROPERLY|SUCCESSFULLY|FORMALLY"
    "|INDEPENDENTLY|ALREADY|BEING|STILL|PREVIOUSLY|RECENTLY|BE|TO"
)
_FUTURE_MODIFIERS = "CURRENTLY|YET|ALSO|STILL|FULLY|PROPERLY|SUCCESSFULLY|BE|DO|BEING"
NEGATED_OUTCOME_RE = re.compile(
    rf"\bNOT(?:{_SEP}(?:{_NEGATION_MODIFIERS}))*{_SEP}{_OUTCOME}\b",
    re.IGNORECASE,
)
FUTURE_OUTCOME_RE = re.compile(
    rf"\b(?:TO{_SEP}BE|WILL{_SEP}BE|WILL|SHALL{_SEP}BE|SHALL|NEEDS?{_SEP}TO{_SEP}BE"
    rf"|MUST{_SEP}BE|MUST|HAS{_SEP}TO{_SEP}BE|HAVE{_SEP}TO{_SEP}BE"
    rf"|IS{_SEP}TO{_SEP}BE|ARE{_SEP}TO{_SEP}BE|REMAINS?{_SEP}TO{_SEP}BE"
    rf"|STILL{_SEP}TO{_SEP}BE|YET{_SEP}TO{_SEP}BE|OWES?{_SEP}TO{_SEP}BE)"
    rf"(?:{_SEP}(?:{_FUTURE_MODIFIERS}))*{_SEP}{_OUTCOME}\b",
    re.IGNORECASE,
)
BLOCKED_RE = re.compile(
    r"\b(?:GATED|NOT[\s-]RUN|UNPROVEN|NEEDS[\s-]LIVE|UNMEASURED"
    r"|NOT[\s-]+(?:MEASURED|PASS(?:ED|ING)?|EXECUTED|TESTED|APPROVED|MITIGATED)"
    r"|DID\s+NOT\s+PASS|NEVER\s+(?:RAN|EXECUTED|PASSED|MEASURED)"
    r"|PENDING|TO[\s-]FILL|DECISION[\s-]REQUIRED|HANDED[\s-]OFF"
    r"|FAIL(?:ED|S)?)\b",
    re.IGNORECASE,
)
GATED_RE = re.compile(r"\bGATED\b", re.IGNORECASE)
EXERCISED_RE = re.compile(
    r"\b(?:MEASURED|PASS(?:ED|ES)?|executed|mitigated|NOT[\s-]OWED|approved|read[\s-]back)\b"
    r"|\bexit\s+0\b",
    re.IGNORECASE,
)


def classify_line(line: str) -> str:
    """`blocked`, `exercised` or `neutral` for one receipt line."""
    text = ZERO_FAIL_RE.sub("0-ok", line)
    if (
        BLOCKED_RE.search(text)
        or NEGATED_OUTCOME_RE.search(text)
        or FUTURE_OUTCOME_RE.search(text)
    ):
        return "blocked"
    if EXERCISED_RE.search(text):
        return "exercised"
    return "neutral"


def id_pattern(scenario_id: str) -> re.Pattern:
    """Exact token boundaries: `REL.5` never matches inside `RESL.7`."""
    return re.compile(
        rf"(?<![A-Za-z0-9._-]){re.escape(scenario_id)}(?![A-Za-z0-9._-])"
    )


def _parse_utc(value: object) -> datetime.datetime | None:
    """A timezone-aware ISO-8601 timestamp as UTC, or None."""
    if not isinstance(value, str) or not value.strip():
        return None
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        parsed = datetime.datetime.fromisoformat(text)
    except ValueError:
        return None
    if parsed.tzinfo is None:
        return None
    return parsed.astimezone(datetime.timezone.utc)


def load_waivers(path: Path) -> tuple[dict[str, list[dict]], str]:
    """(scenario id -> waiver rows, error note). An absent file is no waivers."""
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
    waivers: dict[str, list[dict]] = {}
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
        reason = str(row.get("reason") or "").strip()
        added_raw = str(row.get("added") or "").strip()
        try:
            added = datetime.date.fromisoformat(added_raw)
        except ValueError:
            added = None
        if not scenario_id or issue <= 0:
            return {}, f"waiver register entry {index} requires `id` and a positive issue number"
        if not reason:
            return {}, (
                f"waiver register entry {index} ({scenario_id}) requires a non-empty `reason`"
            )
        if added is None:
            return {}, (
                f"waiver register entry {index} ({scenario_id}) requires `added` as YYYY-MM-DD"
            )
        waivers.setdefault(scenario_id, []).append(
            {"issue": issue, "added": added, "reason": reason}
        )
    return waivers, ""


def load_issue_states(path: Path) -> tuple[dict[int, str], datetime.datetime | None, str]:
    """(issue number -> state, snapshot generated_at, error note) from the offline registry."""
    try:
        raw = path.read_text(encoding="utf-8")
    except OSError as error:
        return {}, None, f"offline issue registry {path} is unreadable: {error}"
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as error:
        return {}, None, f"offline issue registry {path} is not valid JSON: {error}"
    if isinstance(data, dict) and isinstance(data.get("issue_registry"), dict):
        data = data["issue_registry"]
    if not isinstance(data, dict) or data.get("schema") != REGISTRY_SCHEMA:
        return {}, None, f"offline issue registry {path} is not a `{REGISTRY_SCHEMA}` record"
    provenance = data.get("provenance")
    if not isinstance(provenance, dict):
        return {}, None, f"offline issue registry {path} has no provenance block"
    tenant = str(provenance.get("tenant") or "")
    source = str(provenance.get("source") or "")
    if tenant != REGISTRY_TENANT:
        return {}, None, (
            f"offline issue registry {path} provenance tenant {tenant!r} is not {REGISTRY_TENANT!r}"
        )
    if source != REGISTRY_SOURCE:
        return {}, None, (
            f"offline issue registry {path} provenance source {source!r} is not {REGISTRY_SOURCE!r}"
        )
    generated = _parse_utc(provenance.get("generated_at"))
    if generated is None:
        return {}, None, (
            f"offline issue registry {path} provenance.generated_at is missing or not ISO-8601 UTC"
        )
    rows = data.get("issues")
    if not isinstance(rows, list):
        return {}, None, f"offline issue registry {path} carries no issue list"
    states: dict[int, str] = {}
    newest_update: datetime.datetime | None = None
    for row in rows:
        if not isinstance(row, dict):
            continue
        try:
            number = int(row.get("number"))
        except (TypeError, ValueError):
            continue
        states[number] = str(row.get("state") or "").upper()
        updated = _parse_utc(row.get("updatedAt"))
        if updated is not None and (newest_update is None or updated > newest_update):
            newest_update = updated
    if newest_update is not None and generated < newest_update - MAX_REGISTRY_LAG:
        return {}, None, (
            f"offline issue registry {path} snapshot is stale: generated_at "
            f"{generated.strftime('%Y-%m-%dT%H:%M:%SZ')} lags newest issue updatedAt "
            f"{newest_update.strftime('%Y-%m-%dT%H:%M:%SZ')} by more than one day"
        )
    return states, generated, ""


def waived_blocked(
    scenario_id: str,
    line: str,
    waivers: dict[str, list[dict]],
    issue_states: dict[int, str],
    registry_generated: datetime.datetime | None,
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
    entries = waivers.get(scenario_id)
    if not entries:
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
    stale: list[str] = []
    for entry in entries:
        issue = entry["issue"]
        added = entry["added"]
        if registry_generated is not None and added > registry_generated.date():
            stale.append(
                f"#{issue} added {added.isoformat()} after snapshot {registry_generated.date().isoformat()}"
            )
            continue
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
    if stale:
        parts.append("waiver newer than the registry snapshot: " + ", ".join(stale))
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
    waivers: dict[str, list[dict]] | None = None,
    issue_states: dict[int, str] | None = None,
    registry_generated: datetime.datetime | None = None,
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
    # The last non-neutral mention decides; a later failure/pending row supersedes an earlier pass.
    number, marks, line = mentions[-1]
    if marks == "blocked":
        outcome = waived_blocked(
            scenario_id,
            line,
            waivers,
            issue_states,
            registry_generated,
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
    """(status, detail) for a literal marker; only a positive status word is proof.

    A neutral mention (the marker appears with no exercised status word on its line or in its
    contiguous receipt paragraph, +/-3 lines) is not proof; a blocked status in that window wins.
    The last non-neutral occurrence decides, so a later blocked line supersedes an earlier pass.
    """
    all_lines = text.splitlines()
    line_classes = [classify_line(line) for line in all_lines]
    hits = [index for index, line in enumerate(all_lines) if marker in line]
    if not hits:
        return "missing", f"the receipt lacks `{marker}`"
    statuses: list[tuple[int, str, str]] = []
    for index in hits:
        marks = line_classes[index]
        if marks == "neutral":
            window = line_classes[max(0, index - 3) : index + 4]
            if "blocked" in window:
                marks = "blocked"
            elif "exercised" in window:
                marks = "exercised"
        statuses.append((index + 1, marks, all_lines[index].strip()))
    notable = [entry for entry in statuses if entry[1] != "neutral"]
    if not notable:
        number, _, line = statuses[-1]
        return (
            "neutral",
            f"line {number} mentions `{marker}` without an exercised status: {line[:160]}",
        )
    number, marks, line = notable[-1]
    if marks == "blocked":
        return (
            "blocked",
            f"line {number} records `{marker}` only as GATED/blocked: {line[:160]}",
        )
    return "exercised", f"line {number} records `{marker}`: {line[:160]}"


def self_test() -> int:
    failures = total = 0

    def check(name: str, condition: bool, detail: str = "") -> None:
        nonlocal failures, total
        total += 1
        if condition:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}{': ' + detail if detail else ''}")

    blocked_phrases = [
        "not yet measured",
        "NOT YET PASSED",
        "has not been measured",
        "not yet executed",
        "NOT YET APPROVED",
        "to be measured",
        "will be measured",
        "needs to be measured",
        "to be executed",
        "NOT YET MITIGATED",
        "has not yet been measured",
        "was not currently tested",
        "must be executed",
        "is to be measured",
        "has not been approved",
    ]
    for phrase in blocked_phrases:
        line = f"- REL.5 — {phrase}"
        result = classify_line(line)
        check(f"blocked: {phrase}", result == "blocked", result)
    exercised_lines = [
        "- REL.5 — MEASURED: programme acceptance recorded",
        "Measured 2026-12-15 — 2 passed; 0 failed",
        "- homepage — NOT OWED",
        "- S07 — PASS on every snapshot check",
        "- lifecycle mitigated — MEASURED",
        "- STATUS — exit 0",
    ]
    for line in exercised_lines:
        result = classify_line(line)
        check(f"exercised: {line}", result == "exercised", result)
    neutral = classify_line("- REL.5 — a plain note with no outcome")
    check("neutral: a plain mention", neutral == "neutral", neutral)
    for phrase in ("not yet measured", "will be measured"):
        status, detail = status_for_id(f"- REL.5 — {phrase}\n", "REL.5")
        check(f"status blocked: {phrase}", status == "blocked", f"{status}: {detail}")
    print(f"{total - failures} passing, {failures} failing")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--receipt", default="", metavar="PATH")
    parser.add_argument("--id", dest="scenario_id", default="", metavar="ID")
    parser.add_argument("--marker", default="", metavar="TEXT")
    parser.add_argument("--waivers", default=str(DEFAULT_WAIVERS), metavar="PATH")
    parser.add_argument("--issues", default=str(DEFAULT_ISSUES), metavar="PATH")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.receipt:
        parser.error("the following argument is required: --receipt")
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
        issue_states, registry_generated, issues_error = load_issue_states(issues_path)
        status, detail = status_for_id(
            text,
            args.scenario_id,
            waivers=waivers,
            issue_states=issue_states,
            registry_generated=registry_generated,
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
