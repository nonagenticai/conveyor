#!/usr/bin/env python3
"""Gate G3 of scripts/ci/nine_gate_evaluator.py passes only a project whose packages were measured.

  python3 -I scripts/ci/tests/test_pkg_measured.py [PkgMeasured.<test>]
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import nine_gate_fixture as fixture  # noqa: E402


class PkgMeasured(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="pkg-measured-")
        self.addCleanup(folder.cleanup)
        self.record = fixture.build(Path(folder.name), "green")
        self.msp = self.record["data"] / "msp.json"

    def gates(self, change=None):
        """The gates of the evaluator, run as a program on the record after `change(msp)`."""
        before = self.msp.read_text(encoding="utf-8")
        if change:
            msp = json.loads(before)
            change(msp)
            self.msp.write_text(json.dumps(msp), encoding="utf-8")
        result = fixture.run_eval(self.record)
        self.msp.write_text(before, encoding="utf-8")
        gates = json.loads(result.stdout)["projects"][fixture.KEY]["gates"]
        green = all(gate["verdict"] == "PASS" for gate in gates.values())
        self.assertEqual(result.returncode, 0 if green else 1, result.stderr)
        return gates

    def test_project_without_packages_does_not_pass(self):
        """@verify=PKGMEAS.1"""
        self.assertEqual(self.gates()["G3"]["verdict"], "PASS")

        def no_package(msp):
            msp["wbs_nodes"] = [n for n in msp["wbs_nodes"] if n["kind"] != "work_package"]

        def foreign_package(msp):
            for node in msp["wbs_nodes"]:
                if node["kind"] == "work_package":
                    node["project_id"] = "project-2"

        for change in (no_package, foreign_package):
            gate = self.gates(change)["G3"]
            self.assertEqual(gate["verdict"], "FAIL")
            self.assertIn(f"project {fixture.KEY} has no work package", gate["detail"])

    def test_unapproved_baseline_does_not_pass(self):
        """@verify=PKGMEAS.4"""
        self.assertEqual(self.gates()["G3"]["verdict"], "PASS")

        def scope(msp):
            (row,) = [b for b in msp["project_baselines"] if b["kind"] == "scope"]
            return row

        def nobody(msp):
            scope(msp)["approved_by"] = None

        def its_taker(msp):
            scope(msp)["approved_by"] = scope(msp)["taken_by"]

        for change in (nobody, its_taker):
            gate = self.gates(change)["G3"]
            self.assertEqual(gate["verdict"], "FAIL")
            self.assertIn(
                "no scope baseline approved by somebody other than its taker", gate["detail"]
            )

        def none_approved(msp):
            for row in msp["project_baselines"]:
                row["approved_by"] = None

        gate = self.gates(none_approved)["G1"]
        self.assertEqual(gate["verdict"], "FAIL")
        self.assertIn("nobody approved any of the 3 project baseline(s)", gate["detail"])


if __name__ == "__main__":
    unittest.main()
