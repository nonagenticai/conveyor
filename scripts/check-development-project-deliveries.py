#!/usr/bin/env python3
"""Reconcile the programme's deliveries against `development_projects` rows or a recorded exemption.

#3136 P4 (OPSP4.1, OPSP4.2). The programme's issue/PR deliveries are the committed unit corpus
(`docs/evidence/units/<run>/delivery.json`, `corpus.units`). A delivery is covered when it is:

* recorded as a `development_project` row carrying its lane, pull request, CI, merge, deploy,
  live-verify and rollback evidence, or
* covered by a dated, explicit exemption that names the exempt class or list, the reason and the
  deciding approver.

Every delivery that is neither recorded nor exempted is reported by name (issue, lane, PR) and
the check exits 1.

Usage:
  python3 -I scripts/check-development-project-deliveries.py [--check]
  python3 -I scripts/check-development-project-deliveries.py --self-test
  python3 -I scripts/check-development-project-deliveries.py --corpus FILE --snapshot FILE \\
      --exemption FILE [--json]

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import sys
from datetime import date, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_CORPUS = ROOT / "docs" / "evidence" / "units" / "2026-12-08-certified" / "delivery.json"
DEFAULT_EXEMPTION = ROOT / "docs" / "evidence" / "development-project-exemption.json"
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data" / "delivery.json"
RECORDED_FALLBACK = ROOT / "docs" / "evidence" / "development-projects" / "recorded.json"
REQUIRED_STEPS = (
    "branch",
    "pull_request",
    "ci",
    "merge",
    "deploy",
    "live_verify",
)
SCRUB_ROLLBACK_STEPS = ("rollback_plan", "rollback_exercise")


def read_json(path: Path) -> object:
    return json.loads(path.read_text(encoding="utf-8"))


def iso_date(value: object) -> date | None:
    if not isinstance(value, str) or not value.strip():
        return None
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        return datetime.fromisoformat(text).date()
    except ValueError:
        try:
            return date.fromisoformat(text[:10])
        except ValueError:
            return None


def non_empty(value: object) -> bool:
    return isinstance(value, str) and bool(value.strip())


def load_units(corpus_path: Path) -> tuple[list[dict], dict[int, str], date | None]:
    document = read_json(corpus_path)
    if isinstance(document, dict):
        units = document.get("corpus", {}).get("units")
        if units is None:
            units = document.get("units")
    else:
        units = document
    if not isinstance(units, list):
        raise SystemExit(f"conveyor-deliveries: {corpus_path} carries no corpus.units array")
    merged_at: dict[int, str] = {}
    for unit in units:
        if isinstance(unit, dict) and non_empty(unit.get("merged_at")):
            pr = unit.get("pr_url")
            if isinstance(pr, str) and pr.rstrip("/").split("/")[-1].isdigit():
                merged_at[int(pr.rstrip("/").split("/")[-1])] = str(unit["merged_at"])
    collected: date | None = None
    if isinstance(document, dict):
        collected = iso_date(
            document.get("generated_at")
            or (document.get("corpus") or {}).get("collected_at")
            or document.get("collected_at")
        )
    # A sibling snapshot carries the merged_at of each PR (the corpus rows carry the merge SHA,
    # not the date).
    snapshot = corpus_path.parent / "snapshot.json"
    if snapshot.is_file():
        try:
            side = read_json(snapshot)
        except (OSError, json.JSONDecodeError):
            side = None
        if isinstance(side, dict):
            if collected is None:
                collected = iso_date(side.get("collected_at"))
            for pull in side.get("pulls") or []:
                if isinstance(pull, dict):
                    number = pull.get("number")
                    if isinstance(number, int) and non_empty(pull.get("merged_at")):
                        merged_at[number] = str(pull["merged_at"])
    return [unit for unit in units if isinstance(unit, dict)], merged_at, collected


def pr_number(value: object) -> int | None:
    if not isinstance(value, str) or not value.strip():
        return None
    last = value.rstrip("/").split("/")[-1]
    return int(last) if last.isdigit() else None


def load_recorded(path: Path | None) -> list[dict]:
    candidates: list[Path] = []
    if path is not None:
        candidates.append(path)
    else:
        if DEFAULT_SNAPSHOT.is_file():
            candidates.append(DEFAULT_SNAPSHOT)
        if RECORDED_FALLBACK.is_file():
            candidates.append(RECORDED_FALLBACK)
    rows: list[dict] = []
    for candidate in candidates:
        if not candidate.is_file():
            continue
        document = read_json(candidate)
        if isinstance(document, dict):
            found = document.get("units")
            if found is None:
                found = document.get("items")
            if found is None:
                found = document.get("development_projects")
        else:
            found = document
        if isinstance(found, list):
            rows.extend(row for row in found if isinstance(row, dict))
    return rows


def row_evidence_problems(row: dict) -> list[str]:
    """What makes a development_project row insufficient as delivery evidence (OPSP4.1)."""
    problems: list[str] = []
    if not non_empty(row.get("lane")):
        problems.append("lane")
    steps = row.get("steps")
    names: set[str] = set()
    if isinstance(steps, list):
        for step in steps:
            if isinstance(step, dict) and non_empty(step.get("step")):
                names.add(str(step["step"]))
            elif isinstance(step, str):
                names.add(step)
    for required in REQUIRED_STEPS:
        if required not in names:
            problems.append(required)
    if not any(step in names for step in SCRUB_ROLLBACK_STEPS):
        problems.append("rollback")
    gates = row.get("gates")
    approved: set[str] = set()
    if isinstance(gates, list):
        for gate in gates:
            if isinstance(gate, dict) and non_empty(gate.get("gate")):
                status = str(gate.get("status") or "")
                if status == "approved":
                    approved.add(str(gate["gate"]))
    closure = row.get("closure")
    if not approved and not (isinstance(closure, dict) and closure):
        problems.append("gates/closure")
    return problems


def identity_keys(item: dict) -> set[str]:
    keys: set[str] = set()
    for field in ("key", "issue_ref", "lane", "pr_url", "id"):
        value = item.get(field)
        if non_empty(value):
            keys.add(str(value).strip())
    return keys


def parse_exemptions(document: object) -> tuple[list[dict], list[str]]:
    """Validate the dated exemption record(s): class/list, reason and deciding approver."""
    if document is None:
        return [], []
    records = document.get("exemptions") if isinstance(document, dict) else None
    if records is None:
        records = [document]
    if not isinstance(records, list):
        return [], ["the exemption record is not a JSON object or list"]
    valid: list[dict] = []
    problems: list[str] = []
    for index, record in enumerate(records):
        label = f"exemption[{index}]"
        if not isinstance(record, dict):
            problems.append(f"{label} is not an object")
            continue
        when = iso_date(record.get("recorded_at") or record.get("date"))
        if when is None:
            problems.append(f"{label} has no ISO date (recorded_at/date)")
        if not non_empty(record.get("reason")):
            problems.append(f"{label} names no reason")
        approver = (
            record.get("deciding_approver")
            or record.get("decided_by")
            or record.get("approver")
        )
        if not non_empty(approver):
            problems.append(f"{label} names no deciding approver")
        exempt_class = record.get("exempt_class") or record.get("class")
        exempt_list = record.get("list") or record.get("deliveries")
        has_class = isinstance(exempt_class, dict) and (
            non_empty(exempt_class.get("key"))
            or non_empty(exempt_class.get("name"))
            or non_empty(exempt_class.get("description"))
        )
        has_list = isinstance(exempt_list, list) and bool(exempt_list)
        if not has_class and not has_list:
            problems.append(f"{label} names neither an exempt class nor an exempt list")
        if exempt_class is not None and not isinstance(exempt_class, dict):
            problems.append(f"{label}.exempt_class is not an object")
        if exempt_list is not None and not isinstance(exempt_list, list):
            problems.append(f"{label}.list is not an array")
        if not problems:
            valid.append(record)
    return valid, problems


def class_matches(record: dict, unit: dict, merged: date | None) -> bool:
    exempt_class = record.get("exempt_class") or record.get("class")
    if not isinstance(exempt_class, dict):
        return False
    criteria = exempt_class.get("criteria")
    if criteria is None:
        # A class with only a key/description matches every delivery it is declared to cover.
        checks = {k: exempt_class[k] for k in exempt_class if k not in ("key", "name", "description")}
    elif isinstance(criteria, dict):
        checks = criteria
    else:
        return False
    if not checks:
        return True
    repo = unit.get("repo")
    for key, expected in checks.items():
        if key == "repo":
            if repo != expected:
                return False
        elif key in ("delivered_before", "before", "merged_before"):
            cutoff = iso_date(expected)
            if cutoff is None or merged is None or not (merged < cutoff):
                return False
        elif key in ("on_or_after", "delivered_after"):
            cutoff = iso_date(expected)
            if cutoff is None or merged is None or not (merged >= cutoff):
                return False
        elif key in ("issue_ref", "issue_refs"):
            allowed = {expected} if isinstance(expected, str) else set(expected or [])
            if unit.get("issue_ref") not in allowed:
                return False
        elif key in ("lane", "lanes"):
            allowed = {expected} if isinstance(expected, str) else set(expected or [])
            if unit.get("lane") not in allowed:
                return False
        elif key in ("pr_url", "pr_urls"):
            allowed = {expected} if isinstance(expected, str) else set(expected or [])
            if unit.get("pr_url") not in allowed:
                return False
        elif key in ("keys",):
            allowed = set(expected or [])
            if unit.get("key") not in allowed:
                return False
        else:
            # An unknown criterion fails closed: it cannot be silently ignored.
            return False
    return True


def exempted(record: dict, unit: dict, merged: date | None) -> bool:
    exempt_list = record.get("list") or record.get("deliveries")
    if isinstance(exempt_list, list):
        wanted = set()
        for entry in exempt_list:
            if isinstance(entry, str):
                wanted.add(entry.strip())
            elif isinstance(entry, dict):
                wanted |= identity_keys(entry)
        if wanted & identity_keys(unit):
            return True
    return class_matches(record, unit, merged)


def reconcile(
    units: list[dict],
    merged_at: dict[int, str],
    collected: date | None,
    recorded: list[dict],
    exemption_document: object,
) -> tuple[list[str], list[dict]]:
    problems: list[str] = []
    exemptions, exemption_problems = parse_exemptions(exemption_document)
    problems.extend(exemption_problems)
    recorded_keys: set[str] = set()
    incomplete: dict[str, list[str]] = {}
    for row in recorded:
        keys = identity_keys(row)
        missing = row_evidence_problems(row)
        if missing:
            for key in keys:
                incomplete[key] = missing
            continue
        recorded_keys |= keys
    uncovered: list[dict] = []
    for unit in units:
        keys = identity_keys(unit)
        if keys & recorded_keys:
            continue
        number = pr_number(unit.get("pr_url"))
        merged_date = iso_date(
            unit.get("merged_at")
            or (merged_at.get(number) if number is not None else None)
            or (collected.isoformat() if number is None and collected is not None else None)
        )
        if any(exempted(record, unit, merged_date) for record in exemptions):
            continue
        uncovered.append(unit)
        detail = f"{unit.get('key') or unit.get('issue_ref')}: issue={unit.get('issue_ref')!r} lane={unit.get('lane')!r} pr={unit.get('pr_url')!r}"
        incomplete_for_unit = sorted(
            {reason for key in keys for reason in incomplete.get(key, [])}
        )
        if incomplete_for_unit:
            detail += f" (recorded development_project row is incomplete: missing {', '.join(incomplete_for_unit)})"
        problems.append(f"delivery neither recorded nor exempted: {detail}")
    return problems, uncovered


def self_test() -> int:
    failures = 0

    def check(name: str, condition: bool, detail: str = "") -> None:
        nonlocal failures
        if condition:
            print(f"ok   {name}")
        else:
            failures += 1
            print(f"FAIL {name}" + (f": {detail}" if detail else ""))

    units = [
        {
            "key": "nonagenticai/conveyor#10",
            "issue_ref": "nonagenticai/conveyor#10",
            "repo": "nonagenticai/conveyor",
            "lane": "issue/10-example",
            "pr_url": "https://github.com/nonagenticai/conveyor/pull/344",
            "merge_sha": "a" * 40,
        },
        {
            "key": "nonagenticai/conveyor#20",
            "issue_ref": "nonagenticai/conveyor#20",
            "repo": "nonagenticai/conveyor",
            "lane": "issue/20-second",
            "pr_url": "https://github.com/nonagenticai/conveyor/pull/400",
            "merge_sha": "b" * 40,
        },
    ]
    merged = {344: "2026-12-01T00:00:00Z", 400: "2026-12-20T00:00:00Z"}
    complete = {
        "issue_ref": "nonagenticai/conveyor#20",
        "lane": "issue/20-second",
        "pr_url": "https://github.com/nonagenticai/conveyor/pull/400",
        "steps": [
            {"step": name}
            for name in (
                "branch",
                "pull_request",
                "ci",
                "merge",
                "rollback_plan",
                "deploy",
                "live_verify",
            )
        ],
        "gates": [
            {"gate": "review", "status": "approved"},
            {"gate": "merge", "status": "approved"},
            {"gate": "deploy", "status": "approved"},
        ],
    }
    chartered = {
        "issue_ref": "nonagenticai/conveyor#20",
        "lane": "issue/20-second",
        "pr_url": "https://github.com/nonagenticai/conveyor/pull/400",
        "steps": [],
        "gates": [],
        "closure": "not recorded",
    }
    exemption = {
        "schema": "conveyor-development-project-exemption/v1",
        "recorded_at": "2026-12-21",
        "reason": "historic deliveries before the development-project delivery policy",
        "deciding_approver": "conveyor-approver",
        "exempt_class": {
            "key": "historic-programme-deliveries",
            "criteria": {"delivered_before": "2026-12-21"},
        },
    }

    problems, uncovered = reconcile(units, merged, None, [complete], exemption)
    check(
        "a complete development_project row covers its delivery and the exempt class covers the rest",
        problems == [] and uncovered == [],
        str(problems),
    )

    problems, uncovered = reconcile(units, merged, None, [], exemption)
    check("the exemption class covers the whole historic population", problems == [] and uncovered == [], str(problems))

    problems, uncovered = reconcile(units, merged, None, [complete], None)
    check(
        "a delivery neither recorded nor exempted is reported by name",
        len(uncovered) == 1 and any("nonagenticai/conveyor#10" in item for item in problems),
        str(problems),
    )

    problems, uncovered = reconcile(units, merged, None, [chartered], exemption)
    check("a chartered row with no steps is not accepted as recorded evidence", problems == [], str(problems))

    problems, uncovered = reconcile(units, merged, None, [chartered], None)
    check(
        "a chartered incomplete row is reported as incomplete",
        len(uncovered) == 2 and any("incomplete" in item for item in problems),
        str(problems),
    )

    for missing_field, label in (
        (("deciding_approver",), "deciding approver"),
        (("reason",), "reason"),
        (("recorded_at",), "ISO date"),
        (("exempt_class",), "exempt class"),
    ):
        broken = dict(exemption)
        for field in missing_field:
            broken.pop(field, None)
        if "exempt_class" in missing_field:
            broken["list"] = []
        problems, _ = reconcile(units, merged, None, [complete], broken)
        check(
            f"an exemption without its {label} is refused",
            any(label in item for item in problems),
            str(problems),
        )

    listed = dict(exemption)
    listed.pop("exempt_class")
    listed["list"] = ["nonagenticai/conveyor#10"]
    problems, uncovered = reconcile(units, merged, None, [complete], listed)
    check(
        "an explicit exempt list covers exactly the named deliveries",
        problems == [] and uncovered == [],
        str(problems),
    )

    print(f"check-development-project-deliveries self-test: {'PASS' if failures == 0 else 'FAILED'}")
    return 0 if failures == 0 else 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--corpus", type=Path, default=DEFAULT_CORPUS)
    parser.add_argument("--snapshot", type=Path, default=None, help="recorded development_project rows (delivery snapshot)")
    parser.add_argument("--exemption", type=Path, default=DEFAULT_EXEMPTION)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--check", action="store_true", help="the default mode; reconcile")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if not args.corpus.is_file():
        print(f"conveyor-deliveries: the delivery corpus {args.corpus} is missing", file=sys.stderr)
        return 2
    units, merged_at, collected = load_units(args.corpus)
    recorded = load_recorded(args.snapshot)
    exemption_document = None
    if args.exemption.is_file():
        try:
            exemption_document = read_json(args.exemption)
        except (OSError, json.JSONDecodeError) as error:
            print(f"conveyor-deliveries: the exemption record is unreadable: {error}", file=sys.stderr)
            return 2
    problems, uncovered = reconcile(units, merged_at, collected, recorded, exemption_document)
    if args.json:
        print(json.dumps({"deliveries": len(units), "uncovered": len(uncovered), "problems": problems}, indent=2))
    else:
        for problem in problems:
            print(f"FAIL conveyor-deliveries: {problem}", file=sys.stderr)
        if not problems:
            print(
                f"conveyor-deliveries: {len(units)} programme deliveries reconciled; "
                f"{len(recorded)} development_project row(s) read; "
                "every delivery is recorded or exempted"
            )
    return 0 if not problems else 1


if __name__ == "__main__":
    raise SystemExit(main())
