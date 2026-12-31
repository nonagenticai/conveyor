#!/usr/bin/env python3
"""conveyor#4616 — a check judges a decision by the account behind it, not by its label.

Usage: python3 -I scripts/ci/tests/test_decider_kind.py
"""

from __future__ import annotations

import json
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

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

    @staticmethod
    def write_registration(root: pathlib.Path, accounts: list[dict] | None = None) -> None:
        seed = root / "seed"
        seed.mkdir(exist_ok=True)
        rows = accounts if accounts is not None else [
            {"id": AGENT, "display_name": "An agent account", "why": "used by an automated test"},
        ]
        (seed / "agent_operated_accounts.json").write_text(
            json.dumps({"schema": "agent-operated-accounts/v1", "accounts": rows}),
            encoding="utf-8",
        )

    def test_the_registration_wins_over_an_older_snapshot(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            self.write_registration(root)
            (root / "migrations").mkdir()
            sql = root / "migrations" / "0001_register_agent_account.sql"
            sql.write_text(
                f"-- not {PERSON}\nUPDATE app_user SET kind = 'agent' WHERE id IN (\n"
                f"  '{SERVICE}'\n);\n",
                encoding="utf-8",
            )
            people = [
                {"id": PERSON, "kind": "human"},
                {"id": AGENT, "kind": "human"},
                {"id": SERVICE, "kind": "human"},
            ]
            kinds = dk.account_kinds(root, people)
            self.assertEqual(kinds, {PERSON: "human", AGENT: "agent", SERVICE: "agent"})

    def test_a_missing_or_unreadable_registration_list_raises(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            # No registration file at all: a failed query, never an empty list.
            with self.assertRaises(ValueError):
                dk.registered_agents(root)
            # The file is present but malformed: not JSON, wrong schema, empty, bad row.
            seed = root / "seed"
            seed.mkdir()
            path = seed / "agent_operated_accounts.json"
            path.write_text("{not json", encoding="utf-8")
            with self.assertRaises(ValueError):
                dk.registered_agents(root)
            for document in [
                {"schema": "wrong", "accounts": [{"id": AGENT, "display_name": "A", "why": "w"}]},
                {"schema": "agent-operated-accounts/v1", "accounts": []},
                {"schema": "agent-operated-accounts/v1", "accounts": [{"id": "not-a-uuid", "display_name": "A", "why": "w"}]},
                {"schema": "agent-operated-accounts/v1", "accounts": [{"id": AGENT, "display_name": "", "why": "w"}]},
                {"schema": "agent-operated-accounts/v1", "accounts": [{"id": AGENT, "display_name": "A", "why": ""}]},
                {"schema": "agent-operated-accounts/v1", "accounts": [
                    {"id": AGENT, "display_name": "A", "why": "w"},
                    {"id": AGENT, "display_name": "A again", "why": "w"},
                ]},
            ]:
                path.write_text(json.dumps(document), encoding="utf-8")
                with self.assertRaises(ValueError, msg=document):
                    dk.registered_agents(root)
            # A valid registration file works with no migrations directory (the glob is if present).
            self.write_registration(root)
            self.assertEqual(dk.registered_agents(root), {AGENT})
            # A present migrations directory with an unreadable registration file raises, and
            # one naming no account raises.
            migrations = root / "migrations"
            migrations.mkdir()
            unreadable = migrations / "0001_register_agent_account.sql"
            unreadable.mkdir()
            with self.assertRaises(ValueError):
                dk.registered_agents(root)
            unreadable.rmdir()
            unreadable.write_text("SELECT 1;\n", encoding="utf-8")
            with self.assertRaises(ValueError):
                dk.registered_agents(root)

    def test_with_no_registration_a_record_human_row_is_unknown_not_a_person(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            people = [
                {"id": AGENT, "kind": "human"},
                {"id": SERVICE, "kind": "service"},
                {"id": PERSON, "kind": "human"},
                {"id": "00000000-0000-7000-8000-000000000006", "kind": "agent"},
            ]
            with mock.patch.object(dk, "registered_agents", return_value=set()):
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

    def test_the_repository_registers_the_agent_operated_accounts(self) -> None:
        approver = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
        e2e = "01a1e607-17d9-77d3-98d3-a43a87c4633d"
        fr_test = "01a1cf1e-09dd-7580-99cc-de395f3e86cc"
        self.assertEqual(dk.registered_agents(ROOT), {approver, e2e, fr_test})
        for account in (approver, e2e, fr_test):
            kinds = dk.account_kinds(ROOT, [{"id": account, "kind": "human"}])
            self.assertEqual(kinds[account], "agent", account)
            row = decision(account, "human")
            self.assertFalse(dk.decided_by_person(row, kinds), account)
            self.assertIsNotNone(dk.decider_problem(row, kinds, person_only=True), account)
        person = "00000000-0000-7000-8000-0000000000aa"
        kinds = dk.account_kinds(ROOT, [{"id": person, "kind": "human"}])
        self.assertEqual(kinds[person], "human")
        self.assertTrue(dk.decided_by_person(decision(person, "human"), kinds))


if __name__ == "__main__":
    unittest.main(verbosity=2)
