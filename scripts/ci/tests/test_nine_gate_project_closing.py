#!/usr/bin/env python3
"""Gate G6 of scripts/ci/nine_gate_evaluator.py follows the engine rule for closing a project.

The rule: `assert_project_tranche_can_close_tx` in crates/store/src/spine.rs (#4597).

  python3 -I scripts/ci/tests/test_nine_gate_project_closing.py
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import nine_gate_fixture as fixture  # noqa: E402

sys.path.insert(0, str(fixture.ROOT / "scripts" / "ci"))
import nine_gate_evaluator as evaluator  # noqa: E402


class ProjectClosing(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix="project-closing-")
        self.addCleanup(folder.cleanup)
        self.record = fixture.build(Path(folder.name), "green")

    def place(self, state, lower="authorised", **project):
        """Put the finished project in tranche 1, above tranche 0 in state `lower`."""
        data = self.record["data"]
        programme = json.loads((data / "programme.json").read_text(encoding="utf-8"))
        row = programme["projects"][0]
        row["meta"]["tranche"] = 1
        row.pop("tranche_id", None)
        row.update(project)
        fixture.write_json(data / "programme.json", programme)
        msp = json.loads((data / "msp.json").read_text(encoding="utf-8"))
        msp["tranches"] = [
            {"id": f"tranche-{number}", "number": number, "programme_id": "prog-1", "state": value}
            for number, value in ((0, lower), (1, state))
            if value
        ]
        fixture.write_json(data / "msp.json", msp)
        return evaluator._closure_engine_composition(data, fixture.KEY)[:2]

    def test_g6_follows_the_engine_rule(self):
        """@verify=EXITCALL.5"""
        for state in ("planned", "authorised", "in_review", "closed"):
            verdict, detail = self.place(state)
            self.assertEqual(verdict, "PASS", f"{state}: {detail}")
        for state in ("paused", "stopped", "retired", None):
            verdict, detail = self.place(state)
            self.assertEqual(verdict, "FAIL", state)
            self.assertIn(f"the project's tranche 1 is {state or 'absent'}", detail)
        # The project's own tranche_id decides, not the number in its meta.
        verdict, detail = self.place("authorised", lower="paused", tranche_id="tranche-0")
        self.assertEqual(verdict, "FAIL")
        self.assertIn("the project's tranche 0 is paused", detail)

        # The whole program gives the same answer for the case of the scenario.
        self.place("authorised")
        gates = json.loads(fixture.run_eval(self.record).stdout)["projects"][fixture.KEY]["gates"]
        self.assertEqual(gates["G6"]["verdict"], "PASS", gates["G6"]["detail"])


if __name__ == "__main__":
    unittest.main()
