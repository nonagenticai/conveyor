#!/usr/bin/env python3
"""#2414 — the decision driver's tests.

@verify=P2.2 — the gate is decided by the designated approver (conveyor-approver), never the
requester; the approval id resolves in approvals.list; dry-run and resume are bounded.
"""

from __future__ import annotations

import importlib.util
import json
import pathlib
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]


def load(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


DG = load("decide_gates", ROOT / "scripts" / "decide-gates.py")


class FakeClient:
    def __init__(self):
        self.gates = {
            "g1": {
                "id": "g1",
                "gate": "documents.publish",
                "status": "pending",
                "requested_by": "service-actor",
                "requested_by_label": "service actor",
                "target": "document/new-1",
            },
            "g-self": {
                "id": "g-self",
                "gate": "documents.publish",
                "status": "pending",
                "requested_by": DG.APPROVER_USER_ID,
                "requested_by_label": DG.APPROVER_USERNAME,
                "target": "document/new-2",
            },
            "g-done": {
                "id": "g-done",
                "gate": "documents.publish",
                "status": "approved",
                "requested_by": "service-actor",
                "target": "document/new-3",
            },
            "g-other": {
                "id": "g-other",
                "gate": "documents.publish",
                "status": "pending",
                "requested_by": "service-actor",
                "target": "document/other",
            },
        }
        self.calls: list[dict] = []

    def list_approvals(self):
        return dict(self.gates)

    def decide(self, approval_id, decision, note, delegation_ref):
        self.calls.append(
            {
                "approval_id": approval_id,
                "decision": decision,
                "note": note,
                "delegation_ref": delegation_ref,
            }
        )
        return 200, {
            "id": approval_id,
            "status": "approved",
            "decided_by_label": DG.APPROVER_USERNAME,
        }


ENTRIES = [
    {"approval_id": "g1", "source_id": "d1", "document_id": "new-1", "target": "document/new-1"},
    {"approval_id": "g-self", "source_id": "d2", "document_id": "new-2", "target": "document/new-2"},
    {"approval_id": "g-done", "source_id": "d3", "document_id": "new-3", "target": "document/new-3"},
    {"approval_id": "g-other", "source_id": "d4", "document_id": "new-4", "target": "document/new-4"},
]


class DecideGatesTests(unittest.TestCase):
    def test_decides_as_approver_and_refuses_self_and_mismatch(self) -> None:
        client = FakeClient()
        receipt = DG.decide_batch(
            client,
            ENTRIES,
            approver_user_id=DG.APPROVER_USER_ID,
            approver_username=DG.APPROVER_USERNAME,
            delegation_ref="delegation-1",
        )
        self.assertEqual(receipt["schema"], "decisions/v1")
        self.assertEqual([i["approval_id"] for i in receipt["items"]], ["g1"])
        self.assertEqual(receipt["items"][0]["approver"], DG.APPROVER_USERNAME)
        self.assertEqual(receipt["items"][0]["decision"], "approve")
        self.assertEqual([c["approval_id"] for c in client.calls], ["g1"])
        failed = {i["approval_id"]: i["reason"] for i in receipt["failed"]}
        self.assertIn("requester == approver", failed["g-self"])
        self.assertIn("target", failed["g-other"])
        self.assertEqual([s["approval_id"] for s in receipt["skipped"]], ["g-done"])
        # No credential material appears in the receipt.
        text = json.dumps(receipt)
        for word in ("access_token", "client_secret", "refresh_token"):
            self.assertNotIn(word, text)

    def test_a_decision_names_its_delegation(self) -> None:
        client = FakeClient()
        receipt = DG.decide_batch(
            client,
            ENTRIES,
            approver_user_id=DG.APPROVER_USER_ID,
            approver_username=DG.APPROVER_USERNAME,
            delegation_ref="delegation-1",
        )
        self.assertEqual([c["delegation_ref"] for c in client.calls], ["delegation-1"])
        self.assertEqual(receipt["delegation_ref"], "delegation-1")
        refused = FakeClient()
        for missing in (None, "", "  "):
            with self.assertRaises(DG.Refusal):
                DG.decide_batch(
                    refused,
                    ENTRIES,
                    approver_user_id=DG.APPROVER_USER_ID,
                    approver_username=DG.APPROVER_USERNAME,
                    delegation_ref=missing,
                )
        self.assertEqual(refused.calls, [])

    def test_the_live_request_carries_the_delegation(self) -> None:
        sent: list[dict] = []

        def http(method, url, *, token=None, body=None, form=None, tenant=None, timeout=30):
            if form is not None:
                return 200, {"access_token": "fixture-token"}
            sent.append(body)
            return 200, {"output": {"status": "approved"}}

        live = DG.LiveClient(
            base_url="https://example.invalid",
            tenant=DG.DEFAULT_TENANT,
            auth_url="https://example.invalid/token",
            client_id=DG.APPROVER_CLIENT_ID,
            username=DG.APPROVER_USERNAME,
            secret_reader=lambda field: "fixture",
            http=http,
        )
        live.decide("g1", "approve", "note", "delegation-1")
        self.assertEqual(sent[0]["input"]["delegation_ref"], "delegation-1")

    def test_dry_run_resume_and_limit(self) -> None:
        client = FakeClient()
        planned = DG.decide_batch(
            client,
            ENTRIES,
            approver_user_id=DG.APPROVER_USER_ID,
            approver_username=DG.APPROVER_USERNAME,
            dry_run=True,
        )
        self.assertEqual(client.calls, [])
        self.assertEqual([i["approval_id"] for i in planned["items"]], ["g1"])
        self.assertEqual(planned["items"][0]["state"], "planned")

        resumed = DG.decide_batch(
            FakeClient(),
            ENTRIES,
            approver_user_id=DG.APPROVER_USER_ID,
            approver_username=DG.APPROVER_USERNAME,
            delegation_ref="delegation-1",
            resume={e["approval_id"] for e in ENTRIES},
        )
        self.assertEqual(len(resumed["skipped"]), 4)
        self.assertEqual(resumed["items"], [])

        limited_client = FakeClient()
        limited = DG.decide_batch(
            limited_client,
            ENTRIES,
            approver_user_id=DG.APPROVER_USER_ID,
            approver_username=DG.APPROVER_USERNAME,
            delegation_ref="delegation-1",
            limit=1,
        )
        self.assertEqual(len(limited_client.calls), 1)
        self.assertEqual(len(limited["items"]), 1)

    def test_load_entries_reads_v1_and_v2_receipts_and_only_file(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            v1 = pathlib.Path(tmp) / "v1.json"
            v1.write_text(
                json.dumps(
                    {
                        "schema": "reauthor-receipt/v1",
                        "items": [
                            {"source_id": "s1", "document_id": "n1", "approval_id": "a1"},
                            {"source_id": "s2", "state": "blocked"},
                        ],
                    }
                ),
                encoding="utf-8",
            )
            v2 = pathlib.Path(tmp) / "v2.json"
            v2.write_text(
                json.dumps(
                    {
                        "schema": "reauthor-receipt/v2",
                        "items": [
                            {"source_id": "s3", "document_id": "n3", "approval_id": "a3"}
                        ],
                    }
                ),
                encoding="utf-8",
            )
            entries = DG.load_entries([v1, v2])
            self.assertEqual([e["approval_id"] for e in entries], ["a1", "a3"])
            only = pathlib.Path(tmp) / "only.txt"
            only.write_text("s3\n", encoding="utf-8")
            selected = DG.load_entries([v1, v2], only)
            self.assertEqual([e["approval_id"] for e in selected], ["a3"])
            only.write_text("unknown\n", encoding="utf-8")
            with self.assertRaises(DG.Refusal):
                DG.load_entries([v1], only)

    def test_load_entries_deduplicates_approval_ids_across_receipts(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            first = pathlib.Path(tmp) / "first.json"
            second = pathlib.Path(tmp) / "second.json"
            for target, ids in ((first, ["a1"]), (second, ["a1", "a2"])):
                target.write_text(
                    json.dumps(
                        {
                            "schema": "reauthor-receipt/v2",
                            "items": [
                                {"source_id": f"s-{i}", "document_id": f"n-{i}", "approval_id": i}
                                for i in ids
                            ],
                        }
                    ),
                    encoding="utf-8",
                )
            entries = DG.load_entries([first, second])
            self.assertEqual([e["approval_id"] for e in entries], ["a1", "a2"])

    def test_self_test_passes(self) -> None:
        self.assertEqual(DG.self_test(), 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
