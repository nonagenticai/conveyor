#!/usr/bin/env python3
"""Fixture and snapshot tests for the generic programme hierarchy resolver (scripts/ci/programme_hierarchy.py).

Run: python3 -I scripts/ci/tests/test_programme_hierarchy.py
@verify=PH.1 the generic resolver builds tranche -> project -> work package for two independently
named programmes and reports every gap class honestly.
"""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SCRIPT = ROOT / "scripts" / "ci" / "programme_hierarchy.py"
sys.path.insert(0, str(ROOT / "scripts" / "ci"))

import programme_hierarchy as ph  # noqa: E402


def load_cli(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT), *args],
        text=True,
        capture_output=True,
        cwd=ROOT,
    )


class ProgrammeHierarchyTests(unittest.TestCase):
    def test_self_test_and_two_programmes(self):
        # @verify=PH.1 two independently named programmes resolve with no hardcoded keys.
        result = load_cli("--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        for prefix, keys, numbers in (
            ("one", ("ALPHA", "BRAVO"), (7, 8)),
            ("two", ("GAMMA", "DELTA"), (0, 3)),
        ):
            record, issues = ph._fixture(prefix, keys, numbers)
            tree = ph.build_hierarchy(record, issues)
            good = next(row for row in tree["issues"] if row["number"] == 10)
            self.assertEqual(good["gap_codes"], [])
            self.assertEqual(good["project"]["key"], keys[0])
            self.assertEqual(good["tranche_number"], numbers[0])
            self.assertEqual(len(good["work_package_ids"]), 1)
            self.assertEqual(tree["tranches"][0]["number"], numbers[0])
            self.assertEqual(tree["tranches"][0]["projects"][0]["key"], keys[0])
            self.assertEqual(tree["totals"]["work_packages"], 2)

    def test_gap_classes_are_named(self):
        # @verify=PH.1 every gap class is named with its code, not hidden.
        record, issues = ph._fixture("gaps", ("ONE", "TWO"), (1, 2))
        tree = ph.build_hierarchy(record, issues)
        by_number = {row["number"]: row["gap_codes"] for row in tree["issues"]}
        self.assertIn("no_project", by_number[11])
        self.assertIn("tranche_mismatch", by_number[12])
        self.assertIn("malformed_wp_label", by_number[13])
        self.assertIn("foreign_work_package", by_number[14])
        # The old issue (created before SINCE) still carries gaps in the audit but is not a
        # --check violation.
        self.assertIn("no_project", by_number[15])
        violations = ph.check_violations(tree, since=ph.DEFAULT_SINCE)
        self.assertEqual(len(violations), 4)
        self.assertFalse(any("#15" in line for line in violations))

    def test_tranche_label_beside_one_project_key_resolves_the_project(self):
        # @verify=PH.1 a tranche label T<n> beside one specific project key names the tranche,
        # not a second project (the owner's tranche-15 labelling of the C2 issues, 2026-12-22).
        record, issues = ph._fixture("tranchelabel", ("ONE", "TWO"), (7, 8))
        issues[0]["labels"].append("T7")
        tree = ph.build_hierarchy(record, issues)
        row = next(item for item in tree["issues"] if item["number"] == 10)
        self.assertEqual(row["project"]["key"], "ONE")
        self.assertEqual(row["gap_codes"], [])

    def test_two_specific_project_keys_stay_a_gap(self):
        # @verify=PH.1 two specific project keys are still refused; only the tranche label is
        # dropped.
        record, issues = ph._fixture("twospecific", ("ONE", "TWO"), (7, 8))
        issues[0]["labels"].extend(["TWO", "T7"])
        tree = ph.build_hierarchy(record, issues)
        row = next(item for item in tree["issues"] if item["number"] == 10)
        self.assertIn("multiple_projects", row["gap_codes"])

    def test_unknown_explicit_label_is_named_beside_a_known_label(self):
        record, issues = ph._fixture("mixed", ("ONE", "TWO"), (1, 2))
        issues[0]["labels"].append("project:NOPE")
        tree = ph.build_hierarchy(record, issues)
        row = next(item for item in tree["issues"] if item["number"] == 10)
        self.assertEqual(row["project"]["key"], "ONE")
        self.assertIn("unknown_project", row["gap_codes"])

    def test_unassigned_and_no_work_packages_are_honest(self):
        # @verify=PH.1 empty/unassigned states render no invented percentage or progress.
        record, _ = ph._fixture("empty", ("ONE", "TWO"), (1, 2), with_tranche=False)
        tree = ph.build_hierarchy(record, [])
        self.assertEqual(tree["unassigned"]["project_count"], 2)
        self.assertTrue(all(p["progress"] is None for p in tree["projects"]))
        for project in tree["projects"]:
            self.assertIn("no_tranche", project["gap_codes"])
        self.assertEqual(tree["gaps"]["counts"]["no_tranche"], 2)
        self.assertEqual(tree["gaps"]["counts"]["no_work_packages"], 1)
        # A project with no work_package node gets the gap; its work packages are not invented.
        self.assertEqual(tree["tranches"][0]["work_package_counts"]["total"], 0)

    def test_derived_hierarchy_and_seed_shapes(self):
        # @verify=PH.1 snapshot-derived hierarchy and seed/definition shapes both load.
        snapshot = ROOT / "docs" / "design" / "data"
        if (snapshot / "programme.json").exists():
            record = ph.load_record(snapshot, ph.LinkConfig(issue_label="unit"))
            tree = ph.build_hierarchy(record)
            self.assertGreaterEqual(tree["totals"]["tranches"], 1)
            self.assertGreaterEqual(tree["totals"]["projects"], 1)
            self.assertGreaterEqual(tree["totals"]["work_packages"], 1)
            self.assertEqual(
                tree["totals"]["work_packages_accepted"],
                sum(1 for project in tree["projects"] for wp in project["work_packages"] if wp["accepted"]),
            )
            self.assertGreaterEqual(tree["gaps"]["counts"].get("no_project", 0), 1)
        seed = ROOT / "seed" / "programme.json"
        if seed.exists():
            record = ph.load_record(seed)
            self.assertTrue(record["tranches"], "seed definition tranches load alongside seed projects")
            self.assertTrue(any(p["tranche_number"] is not None for p in record["projects"]))
            self.assertTrue(all("id" in p and "key" in p for p in record["projects"]))

    def test_derived_section_is_preferred(self):
        # @verify=PH.1 a snapshot carrying msp.hierarchy uses its placement facts.
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            (directory / "programme.json").write_text(
                json.dumps(
                    {
                        "programme": [{"id": "p", "name": "P"}],
                        "projects": [
                            {"id": "pr1", "key": "K1", "name": "one", "status": "active", "meta": {}},
                        ],
                    }
                )
            )
            (directory / "msp.json").write_text(
                json.dumps(
                    {
                        "tranches": [{"id": "t4", "number": 4, "name": "T4", "state": "active"}],
                        "wbs_nodes": [
                            {
                                "id": "11111111-1111-4111-8111-111111111111",
                                "project_id": "pr1",
                                "kind": "work_package",
                                "title": "WP",
                                "status": "open",
                            }
                        ],
                        "hierarchy": {
                            "projects": {
                                "pr1": {
                                    "tranche_number": 4,
                                    "tranche_source": "membership",
                                    "membership_disagreement": False,
                                    "work_packages": [],
                                }
                            }
                        },
                    }
                )
            )
            record = ph.load_record(directory)
            self.assertEqual(record["projects"][0]["tranche_number"], 4)
            self.assertEqual(record["projects"][0]["tranche_source"], "membership")
            tree = ph.build_hierarchy(record, [])
            self.assertEqual(tree["tranches"][0]["number"], 4)
            self.assertEqual(tree["tranches"][0]["project_count"], 1)

    def test_cli_check_forward_only(self):
        # @verify=PH.1 --check exits 1 only for created-on/after issues with gaps.
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            (directory / "programme.json").write_text(
                json.dumps(
                    {
                        "programme": [{"id": "p", "name": "P"}],
                        "projects": [{"id": "pr1", "key": "K1", "name": "one", "meta": {"tranche": 1}}],
                        "tranches": [{"id": "t1", "number": 1, "name": "T1", "state": "active"}],
                        "wbs_nodes": [],
                    }
                )
            )
            (directory / "issues.json").write_text(
                json.dumps(
                    {
                        "issues": [
                            {"number": 1, "title": "old no project", "state": "OPEN", "labels": ["unit"], "createdAt": "2026-12-21T00:00:00Z"},
                            {"number": 2, "title": "new no project", "state": "OPEN", "labels": ["unit"], "createdAt": "2026-12-22T00:00:00Z"},
                            {"number": 3, "title": "new okay", "state": "OPEN", "labels": ["unit", "K1"], "createdAt": "2026-12-22T00:00:00Z", "body": "## Programme\n| Field | Value |\n|---|---|\n| Tranche | 1 |\n", "milestone": {"title": "T1"}},
                        ]
                    }
                )
            )
            clean = load_cli("--record", str(directory), "--issue-label", "unit", "--check", "--since", "2026-12-22")
            self.assertEqual(clean.returncode, 1, clean.stdout)
            self.assertIn("#2: no_project", clean.stdout)
            self.assertNotIn("#1", clean.stdout)
            self.assertNotIn("#3", clean.stdout)
            later = load_cli("--record", str(directory), "--issue-label", "unit", "--check", "--since", "2026-12-23")
            self.assertEqual(later.returncode, 0, later.stdout)
            audit = load_cli("--record", str(directory), "--issue-label", "unit", "--audit", "--json")
            self.assertEqual(audit.returncode, 0, audit.stderr)
            payload = json.loads(audit.stdout)
            self.assertEqual(payload["schema"], ph.HIERARCHY_SCHEMA)
            self.assertIn("no_work_packages", payload["gaps"]["counts"])


if __name__ == "__main__":
    unittest.main(verbosity=2)
