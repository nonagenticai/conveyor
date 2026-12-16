#!/usr/bin/env python3
"""#2414 — the publish driver's tests.

@verify=P2.1 — the body survives re-authoring and the successor publishes under its gate.
@verify=P3.1 — a superseded test-authored output is replaced by its governed successor; the
source is unpublished, so the index serves one version.
@verify=P3.2 — a 409 output_incomplete is parsed into missing headings and routed back to the
worklist; a missing heading is never waived or hand-edited.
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


PR = load("publish_reauth", ROOT / "scripts" / "publish-reauth.py")
RO = PR._reauthor()


class FakeTransport:
    def __init__(self, *, stale_once=False, always_stale=False, incomplete=False, approval=False):
        self.documents = {
            "new-1": {"id": "new-1", "version": 2, "published_at": None, "meta": {}},
            "src-1": {
                "id": "src-1",
                "version": 5,
                "published_at": "2026-11-20T00:00:00Z",
                "publishable": True,
            },
        }
        self.calls: list[dict] = []
        self.stale_once = stale_once
        self.always_stale = always_stale
        self.incomplete = incomplete
        self.approval = approval
        self.attempts = 0

    def invoke(self, action, payload, *, if_match=None, **kwargs):
        self.calls.append({"action": action, "input": payload, "if_match": if_match})
        if action == "documents.get":
            doc = self.documents.get(payload["id"])
            if doc is None:
                raise RO.TransportError(404, "not_found", "such document")
            return dict(doc)
        if action == "documents.publish":
            doc = self.documents[payload["id"]]
            if payload.get("publish") is False:
                doc["published_at"] = None
                doc["publishable"] = False
                doc["version"] += 1
                return dict(doc)
            self.attempts += 1
            if self.incomplete:
                raise RO.TransportError(
                    409,
                    "refused",
                    "the output is missing required sections: Context, Decision, Consequences, Evidence",
                )
            if self.approval:
                raise RO.TransportError(
                    409, "refused", "documents.publish: no completed approving decision"
                )
            if self.always_stale:
                doc["version"] += 1
                raise RO.TransportError(412, "precondition", "If-Match does not match")
            if self.stale_once and self.attempts == 1:
                doc["version"] += 1
                raise RO.TransportError(412, "precondition", "If-Match does not match")
            if if_match != doc["version"]:
                raise RO.TransportError(412, "precondition", "If-Match does not match")
            doc["published_at"] = "2026-12-14T00:00:01Z"
            doc["version"] += 1
            doc["meta"] = {"gate": "gate-1"}
            return dict(doc)
        raise AssertionError(action)


class PublishReauthTests(unittest.TestCase):
    def test_publish_under_gate_unpublishes_source_and_reports_fields(self) -> None:
        transport = FakeTransport()
        receipt = PR.publish_batch(
            transport,
            [{"source_id": "src-1", "document_id": "new-1", "approval_id": "gate-1"}],
        )
        self.assertEqual(receipt["schema"], "reauth-publish-receipt/v2")
        item = receipt["items"][0]
        self.assertEqual(item["state"], "published")
        self.assertEqual(item["gate"], "gate-1")
        self.assertEqual(item["published_version"], 3)
        self.assertEqual(item["source"]["unpublished"], True)
        self.assertIsNone(transport.documents["src-1"]["published_at"])
        publish_calls = [c for c in transport.calls if c["action"] == "documents.publish"]
        self.assertEqual(
            publish_calls[0],
            {"action": "documents.publish", "input": {"id": "new-1", "publish": True}, "if_match": 2},
        )
        self.assertEqual(publish_calls[1]["input"], {"id": "src-1", "publish": False})

    def test_already_published_document_is_skipped_without_unpublishing_source(self) -> None:
        transport = FakeTransport()
        transport.documents["new-1"]["published_at"] = "2026-12-14T00:00:01Z"
        receipt = PR.publish_batch(
            transport,
            [{"source_id": "src-1", "document_id": "new-1", "approval_id": "gate-1"}],
        )
        self.assertEqual(receipt["items"], [])
        self.assertEqual(receipt["skipped"][0]["state"], "skipped")
        self.assertEqual(receipt["skipped"][0]["reason"], "already published")
        self.assertEqual(transport.documents["src-1"]["published_at"], "2026-11-20T00:00:00Z")
        self.assertEqual([c["action"] for c in transport.calls], ["documents.get"])

    def test_412_retried_once_then_refused(self) -> None:
        retry = PR.publish_batch(
            FakeTransport(stale_once=True),
            [{"source_id": "src-1", "document_id": "new-1", "approval_id": "gate-1"}],
        )
        self.assertEqual(retry["items"][0]["state"], "published", retry)
        self.assertEqual(retry["failed"], [])

        refused_transport = FakeTransport(always_stale=True)
        refused = PR.publish_batch(
            refused_transport,
            [{"source_id": "src-1", "document_id": "new-1", "approval_id": "gate-1"}],
        )
        self.assertEqual(refused["items"], [])
        self.assertEqual(len(refused["failed"]), 1)
        self.assertIn("If-Match", refused["failed"][0]["reason"])
        self.assertEqual(refused_transport.attempts, 2, "a 412 must be retried exactly once")

    def test_approval_required_surfaced(self) -> None:
        receipt = PR.publish_batch(
            FakeTransport(approval=True),
            [{"source_id": "src-1", "document_id": "new-1", "approval_id": "gate-1"}],
        )
        self.assertEqual(receipt["items"], [])
        self.assertEqual(receipt["failed"][0]["state"], "approval_required")

    def test_output_incomplete_parsed_and_routed_to_worklist(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            worklist = pathlib.Path(tmp) / "worklist"
            receipt = PR.publish_batch(
                FakeTransport(incomplete=True),
                [{"source_id": "src-1", "document_id": "new-1", "approval_id": "gate-1"}],
                worklist_dir=worklist,
            )
            failure = receipt["failed"][0]
            self.assertEqual(failure["state"], "needs-authoring")
            self.assertEqual(
                failure["missing_headings"],
                ["Context", "Decision", "Consequences", "Evidence"],
            )
            routed = json.loads((worklist / "routed-needs-authoring.json").read_text())
            self.assertEqual(routed["src-1"]["missing_headings"][0], "Context")
            self.assertEqual(
                (worklist / "ids-needs-authoring.txt").read_text().strip(), "src-1"
            )
            # Nothing is waived: no publish happened and no state was hand-edited.
            self.assertEqual(receipt["items"], [])

    def test_classify_error_helpers(self) -> None:
        error = RO.TransportError(
            409,
            "refused",
            "missing required sections: Claim, Evidence, Verification, Links, Gap",
        )
        kind, headings = PR.classify_publish_error(error)
        self.assertEqual(kind, "needs-authoring")
        self.assertEqual(
            headings, ["Claim", "Evidence", "Verification", "Links", "Gap"]
        )
        kind, headings = PR.classify_publish_error(
            RO.TransportError(409, "refused", "documents.publish: no completed approving decision")
        )
        self.assertEqual((kind, headings), ("approval_required", []))
        kind, _ = PR.classify_publish_error(RO.TransportError(500, "refused", "boom"))
        self.assertEqual(kind, "failed")

    def test_self_test_passes(self) -> None:
        self.assertEqual(PR.self_test(), 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
