#!/usr/bin/env python3
"""A `T<n>` label can be a project key (scripts/ci/board.py, scripts/ci/board_repair.py).

# @verify=TLABEL.1 a project-key label whose project is in the unit's tranche is not reported by G7
# @verify=TLABEL.2 the repair plan corrects a wrong milestone and leaves the project-key label alone
# @verify=TLABEL.3 a T label that names another tranche is still reported
# @verify=TLABEL.4 without a Tranche row, a project-key label gives the tranche of its project

Offline. Usage: python3 scripts/ci/tests/test_project_key_label.py
"""
import datetime as dt
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import board  # noqa: E402
import board_repair  # noqa: E402

NOW = dt.datetime(2026, 12, 31, tzinfo=dt.timezone.utc)
# As in the programme record: T15 is a project of tranche 12, T13 of tranche 3, T9 of tranche 4.
RECORD = board.normalize_programme_snapshot({"programme_projects": [
    {"key": "T15", "tranche": 12}, {"key": "T13", "tranche": 3}, {"key": "T9", "tranche": 4},
    {"key": "S15", "tranche": 7}, {"key": "PLATFORM", "tranche": None}]})


def unit(labels, tranche=12, milestone="T12"):
    row = f"| Tranche | `{tranche}` |\n" if tranche is not None else ""
    return {
        "number": 7, "title": "t", "state": "OPEN", "parent": 1, "created": NOW, "updated": NOW,
        "labels": ["unit", *labels], "milestone": milestone,
        "body": f"## Programme\n\n| Field | Value |\n|---|---|\n{row}",
    }


def g7(issue, snapshot=RECORD):
    return [r for r in board.governance_reports([issue], [], snapshot=snapshot)
            if r["rule"] == "G7"]


def plan(issue, snapshot=RECORD, decisions=None):
    return board_repair.plan_repairs({
        "repo": "o/r", "now": NOW, "issues": [issue], "prs": [], "branches": [],
        "blocker_state": lambda n: "missing", "branch_unique_commits": {}, "tranche": None,
        "decisions": decisions or {}, "snapshot": snapshot, "governance": True})


def label_commands(planned):
    return [c for r in planned["repairs"] if r["kind"] == "governance-tranche-label"
            for c in r["commands"]]


class ProjectKeyLabel(unittest.TestCase):
    def test_the_project_key_is_not_reported(self):  # TLABEL.1
        self.assertEqual(g7(unit(["T15"])), [])

    def test_the_repair_leaves_the_project_key(self):  # TLABEL.2
        self.assertEqual(label_commands(plan(unit(["T15"]))), [])
        self.assertEqual(label_commands(plan(unit(["T15"], milestone="T9"))),
                         ["gh issue edit 7 --repo o/r --milestone T12"])

    def test_without_the_record_no_label_is_removed_by_command(self):  # TLABEL.2
        planned = plan(unit(["T15"]), snapshot=None)
        self.assertEqual(label_commands(planned), [])
        self.assertIn("governance-tranche-label", [d["kind"] for d in planned["decisions"]])

    def test_a_real_contradiction_is_still_reported(self):  # TLABEL.3
        self.assertEqual(g7(unit(["T9"]))[0]["data"]["wrong_labels"], [9])
        self.assertEqual(label_commands(plan(unit(["T9"]))),
                         ["gh issue edit 7 --repo o/r --remove-label T9 --add-label T12"])

    def test_the_fallback_uses_the_projects_tranche(self):  # TLABEL.4
        projects = board.project_tranches(RECORD)
        self.assertEqual(board.unit_tranche_number("", ["T13"], None, projects), 3)
        # A tranche milestone settles what the label means.
        self.assertEqual(board.unit_tranche_number("", ["T13"], "T13", projects), 13)
        self.assertEqual(board.unit_tranche_number("", ["T4"], None, projects), 4)
        self.assertEqual(board.unit_tranche_number("", ["T13"], None, None), 13)
        # Another label names the project, so T13 is the tranche label.
        for project in ("S15", "PLATFORM"):
            self.assertEqual(board.unit_tranche_number("", ["T13", project], None, projects), 13)
        report = next(r for r in board.governance_reports(
            [unit(["T13"], tranche=None, milestone=None)], [], snapshot=RECORD)
            if r["rule"] == "G4")
        self.assertEqual(report["data"]["tranche"], 3)
        direct = {**unit(["T13"], tranche=None, milestone=None), "parent": board.PROGRAMME_ISSUE}
        report = next(r for r in board.governance_reports([direct], [], snapshot=RECORD)
                      if r["rule"] == "G9")
        self.assertEqual(report["data"]["tranche"], 3)
        planned = plan(unit(["T13"], tranche=None, milestone=None), decisions={"programme": {"7": {
            "brief": "docs/plans/03-DELIVERY.md", "adm": "none (no architecture change)",
            "benefits": "enabling"}}})
        values = [r["values"]["Tranche"] for r in planned["repairs"] if r["kind"] == "programme"]
        self.assertEqual(values, ["3"])


if __name__ == "__main__":
    unittest.main()
