#!/usr/bin/env python3
"""conveyor#4616 — a check judges a decision by the account behind it, not by its label.

Usage: python3 -I scripts/ci/tests/test_decider_kind.py
"""

from __future__ import annotations

import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.dont_write_bytecode = True
sys.path.insert(0, str(ROOT / "scripts" / "ci"))

import decider_kind as dk  # noqa: E402

PERSON = "00000000-0000-7000-8000-000000000001"
AGENT = "00000000-0000-7000-8000-000000000002"
SERVICE = "00000000-0000-7000-8000-000000000003"
UNKNOWN = "00000000-0000-7000-8000-000000000004"
DELEGATION = "00000000-0000-7000-8000-000000000005"
KINDS = {PERSON: "human", AGENT: "agent", SERVICE: "service"}


def decision(account: str, label: str, delegation: str | None = None) -> dict:
    via = {"channel": "web"}
    if delegation:
        via["delegation_ref"] = delegation
    return {"decision": "approve", "approver_id": account, "decided_by_kind": label, "via": via}


class DeciderKindTests(unittest.TestCase):
    def test_an_agents_decision_is_never_a_persons(self) -> None:
        # The label as it was stored, and as it reads after a correction.
        for account in (AGENT, SERVICE, UNKNOWN):
            for label in ("human", "agent", "service", "rule", ""):
                for delegation in (None, DELEGATION):
                    row = decision(account, label, delegation)
                    self.assertFalse(dk.decided_by_person(row, KINDS), row)
                    self.assertIsNotNone(dk.decider_problem(row, KINDS, person_only=True), row)

    def test_a_persons_decision_counts(self) -> None:
        row = decision(PERSON, "human")
        self.assertTrue(dk.decided_by_person(row, KINDS))
        self.assertIsNone(dk.decider_problem(row, KINDS, person_only=True))
        self.assertIsNone(dk.decider_problem(row, KINDS, person_only=False))

    def test_a_persons_account_under_another_label_is_not_a_persons_decision(self) -> None:
        for label in ("rule", "service", "agent", ""):
            self.assertFalse(dk.decided_by_person(decision(PERSON, label), KINDS), label)

    def test_where_a_rule_is_enough_an_agent_needs_a_delegation(self) -> None:
        for label in ("human", "agent", "service", "rule"):
            self.assertIsNotNone(
                dk.decider_problem(decision(AGENT, label), KINDS, person_only=False), label
            )
        ruled = decision(AGENT, "rule", DELEGATION)
        self.assertIsNone(dk.decider_problem(ruled, KINDS, person_only=False))
        self.assertIsNone(
            dk.decider_problem(ruled, KINDS, person_only=False, published=[DELEGATION])
        )
        self.assertIsNotNone(dk.decider_problem(ruled, KINDS, person_only=False, published=[]))
        for bad in ("yes", "", "0"):
            self.assertIsNotNone(
                dk.decider_problem(decision(AGENT, "rule", bad), KINDS, person_only=False), bad
            )

    def test_a_malformed_row_does_not_count(self) -> None:
        for row in (None, [], "approve", {}, {"decided_by_kind": "human"}):
            self.assertFalse(dk.decided_by_person(row, KINDS), row)
            self.assertIsNotNone(dk.decider_problem(row, KINDS, person_only=False), row)

    def test_the_registration_wins_over_an_older_snapshot(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "migrations").mkdir()
            sql = root / "migrations" / "0001_register_agent_account.sql"
            sql.write_text(
                f"-- not {PERSON}\nUPDATE app_user SET kind = 'agent' WHERE id IN (\n"
                f"  '{AGENT}'\n);\n",
                encoding="utf-8",
            )
            people = [{"id": PERSON, "kind": "human"}, {"id": AGENT, "kind": "human"}]
            kinds = dk.account_kinds(root, people)
            self.assertEqual(kinds, {PERSON: "human", AGENT: "agent"})

    def test_a_missing_registration_is_empty_and_an_empty_one_is_an_error(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "migrations").mkdir()
            self.assertEqual(dk.registered_agents(root), set())
            (root / "migrations" / "0001_register_agent_account.sql").write_text("SELECT 1;\n")
            with self.assertRaises(ValueError):
                dk.registered_agents(root)

    def test_the_repository_has_no_agent_registration_migration(self) -> None:
        # The conversion unit owns the registration migration; UNIT 1 reads the record's kinds.
        self.assertEqual(dk.registered_agents(ROOT), set())


if __name__ == "__main__":
    unittest.main(verbosity=2)
