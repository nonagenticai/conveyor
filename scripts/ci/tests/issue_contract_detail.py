#!/usr/bin/env python3
"""The readiness-detail matrix: committed fixtures and their expected JSON (SPEC_V2 §5.8).

`readiness_detail()` is the parser the live registry and `scripts/fetch-issues.sh` both publish;
`crates/api/tests/unit_readiness_parity.rs` runs the Rust port over the same fixture bodies and
compares it to the same expected files, so the two implementations cannot drift. The fixtures are
synthetic on purpose: no real issue body is committed.
"""

from __future__ import annotations

import difflib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import issue_contract  # noqa: E402

FIXTURES = Path(__file__).resolve().parent / "fixtures" / "unit_readiness"
NAMES = ("01-full", "02-partial", "03-non-unit")
DETAIL_KEYS = ["schema", "story", "scenarios", "invest", "dod", "routes"]
SCENARIO_KEYS = ["key", "name", "part", "given", "when", "then"]
INVEST_KEYS = ["criterion", "evidence", "met"]
DOD_KEYS = ["scenario", "evidence", "evidenced", "verify"]
ROUTE_KEYS = ["id", "route"]

failures: list[str] = []


def check(condition: bool, message: str) -> None:
    if not condition:
        failures.append(message)


def read(name: str) -> str:
    return (FIXTURES / f"{name}.md").read_text(encoding="utf-8")


def main() -> int:
    for name in NAMES:
        expected = json.loads((FIXTURES / f"{name}.json").read_text(encoding="utf-8"))
        actual = issue_contract.readiness_detail(read(name))
        if actual != expected:
            failures.append(f"{name}: readiness_detail differs from the committed expectation")
            expected_lines = json.dumps(expected, indent=2, sort_keys=True).splitlines()
            actual_lines = json.dumps(actual, indent=2, sort_keys=True).splitlines()
            diff = difflib.unified_diff(expected_lines, actual_lines, "expected", "actual", lineterm="")
            failures.extend(f"  {line}" for line in list(diff)[:40])
        check(list(actual) == DETAIL_KEYS, f"{name}: detail key set is {list(actual)}")
        for scenario in actual["scenarios"]:
            check(list(scenario) == SCENARIO_KEYS, f"{name}: scenario key set is {list(scenario)}")
        for row in actual["invest"]:
            check(list(row) == INVEST_KEYS, f"{name}: invest key set is {list(row)}")
        for row in actual["dod"]:
            check(list(row) == DOD_KEYS, f"{name}: dod key set is {list(row)}")
        for route in actual["routes"]:
            check(
                list(route)[: len(ROUTE_KEYS)] == ROUTE_KEYS,
                f"{name}: route key prefix is {list(route)}",
            )
            if route.get("route") == "refused":
                check(
                    list(route) == ROUTE_KEYS + ["reason"],
                    f"{name}: refused route key set is {list(route)}",
                )
                check(
                    bool(route.get("reason")),
                    f"{name}: refused route {route.get('id')} has no reason",
                )
            else:
                check(
                    "reason" not in route,
                    f"{name}: non-refused route {route.get('id')} carries a reason",
                )

    # The routed fixture's three scenarios are all refused inline commands with their repair.
    routed = issue_contract.readiness_detail(read("01-full"))["routes"]
    check(
        [row["id"] for row in routed] == ["P1.1", "P2.1", "P2.2"],
        f"01-full: route ids moved: {[row['id'] for row in routed]}",
    )
    check(
        all(row.get("route") == "refused" and row.get("reason") for row in routed),
        "01-full: a route is not a refused command with its reason",
    )

    # The summary stays the counts view of the same parse.
    summary = issue_contract.readiness_summary(read("01-full"))
    check(summary["story"] is True, "01-full: the summary lost the story")
    check(summary["parts"] == 2, "01-full: the summary parts count moved")
    check(summary["scenarios"] == 3, "01-full: the summary scenario count moved")
    check(
        summary["dod"] == {"rows": 3, "evidenced": 2},
        f"01-full: the summary DoD counts moved: {summary['dod']}",
    )

    # A body the parser cannot read yields empty fields, never invented ones.
    empty = issue_contract.readiness_detail(read("03-non-unit"))
    check(empty["story"] == "", "03-non-unit: a story was invented")
    check(empty["scenarios"] == [], "03-non-unit: a scenario was invented")
    check(empty["dod"] == [], "03-non-unit: a DoD row was invented")
    check(
        len(empty["invest"]) == 6 and all(not row["met"] for row in empty["invest"]),
        "03-non-unit: the INVEST rows are not six un-met rows",
    )

    if failures:
        for failure in failures:
            print("FAIL", failure)
        return 1
    print(f"ok — {len(NAMES)} fixtures reproduce their expected detail; the summary is unchanged")
    return 0


if __name__ == "__main__":
    sys.exit(main())
