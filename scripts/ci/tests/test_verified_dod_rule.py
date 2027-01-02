#!/usr/bin/env python3
"""The audit accepts a work package only on a scenario that a run executed.

@verify=ARCHEV.1 a DoD row that was approved on a statement stays open; an executed one is accepted

On 2027-01-02 all 124 rows of the 28 accepted architecture packages read `verified`, and 29 of the 33
cited runs had no step. The rule reported them only because it could not read a run id as evidence.

Offline. Run: python3 -I scripts/ci/tests/test_verified_dod_rule.py
"""

from __future__ import annotations

import importlib.util
import sys
import types
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path[:0] = [str(ROOT / "scripts"), str(ROOT / "scripts/ci")]
SPEC = importlib.util.spec_from_file_location("conformance_rules", ROOT / "scripts/conformance_rules.py")
assert SPEC is not None and SPEC.loader is not None
RULES = importlib.util.module_from_spec(SPEC)
sys.modules["conformance_rules"] = RULES
SPEC.loader.exec_module(RULES)
Audit = next(
    value for value in vars(RULES).values()
    if isinstance(value, type) and hasattr(value, "verification_problems")
)

NODE = {"kind": "work_package", "status": "accepted", "card_id": "card"}


def problems(**row: object) -> list[str]:
    dod = {"scenario": "s-1", "verified": True, "source": "executed",
           "evidence": [{"scenario": "s-1", "run_step_id": "step"}], **row}
    card = {"id": "card", "spec": {"scenarios": [{"key": "s-1", "verify": "S.1"}], "dod": [dod]}}
    audit = object.__new__(Audit)
    audit.data = types.SimpleNamespace(
        cards=[card], work_projection=True, run_steps=[],
        runs=[{"id": "run", "card_id": "card", "status": "succeeded", "scenario_keys": ["s-1"]}],
    )
    return audit.verification_problems(NODE)


class VerifiedDod(unittest.TestCase):
    def test_an_executed_scenario_is_accepted(self) -> None:
        self.assertEqual(problems(), [])
        self.assertEqual(problems(evidence=[{"scenario": "s-1", "run_id": "run"}]), [])

    def test_a_statement_is_refused(self) -> None:
        for source in ("asserted", None, ""):
            with self.subTest(source):
                found = problems(source=source, evidence=[{"scenario": "s-1", "run_id": "run"}])
                self.assertEqual(len(found), 1)
                self.assertIn("rests on a statement", found[0])

    def test_executed_evidence_names_its_run(self) -> None:
        for evidence in ([], None, "a text", [{"scenario": "s-1"}],
                         [{"scenario": "s-1", "run_id": " "}],
                         [{"scenario": "s-1", "run_id": "run"}, {"scenario": "s-1"}]):
            with self.subTest(evidence):
                self.assertIn("carries no evidence", problems(evidence=evidence)[0])

    def test_an_unverified_row_is_refused(self) -> None:
        self.assertIn("is not verified", problems(verified=False)[0])


if __name__ == "__main__":
    unittest.main()
