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

    def test_a_missing_or_unreadable_registration_list_raises(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            # No migrations directory at all: a failed query, never an empty list.
            with self.assertRaises(ValueError):
                dk.registered_agents(root)
            # A present migrations directory with no registration file is the ONLY empty set.
            migrations = root / "migrations"
            migrations.mkdir()
            self.assertEqual(dk.registered_agents(root), set())
            # A registration file that cannot be read (here: a directory of that name) raises.
            unreadable = migrations / "0001_register_agent_account.sql"
            unreadable.mkdir()
            with self.assertRaises(ValueError):
                dk.registered_agents(root)
            unreadable.rmdir()
            # A registration file naming no account raises.
            unreadable.write_text("SELECT 1;\n", encoding="utf-8")
            with self.assertRaises(ValueError):
                dk.registered_agents(root)

    def test_with_no_registration_a_record_human_row_is_unknown_not_a_person(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / "migrations").mkdir()
            people = [
                {"id": AGENT, "kind": "human"},
                {"id": SERVICE, "kind": "service"},
                {"id": PERSON, "kind": "human"},
                {"id": "00000000-0000-7000-8000-000000000006", "kind": "agent"},
            ]
            kinds = dk.account_kinds(root, people)
            self.assertEqual(
                kinds,
                {
                    AGENT: "unknown",
                    SERVICE: "service",
                    PERSON: "unknown",
                    "00000000-0000-7000-8000-000000000006": "agent",
                },
            )
            # An agent account deciding with the stored label human and no delegation is not a
            # person and its kind is unknown.
            row = decision(AGENT, "human")
            self.assertFalse(dk.decided_by_person(row, kinds), row)
            problem = dk.decider_problem(row, kinds, person_only=True)
            self.assertIsNotNone(problem, row)
            self.assertIn("unknown", problem)
            self.assertFalse(dk.decided_by_person(decision(PERSON, "human"), kinds), "human row")
            # Absent rows stay unknown.
            absent = decision(UNKNOWN, "human")
            self.assertFalse(dk.decided_by_person(absent, kinds), absent)
            self.assertIsNotNone(dk.decider_problem(absent, kinds, person_only=True), absent)

    def test_the_repository_has_no_agent_registration_migration(self) -> None:
        # The conversion unit owns the registration migration; UNIT 1's tree has a migrations
        # directory with no registration file, so the empty set is the honest answer.
        self.assertEqual(dk.registered_agents(ROOT), set())


if __name__ == "__main__":
    unittest.main(verbosity=2)
