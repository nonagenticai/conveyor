#!/usr/bin/env python3
"""#2414 — the re-authoring batch's tests: population, classification, worklist, owner
resolution, the governed compose path and the ledger stamping.

@verify=P1.1 — the population enumerates every output row across all categories, never
output-category, and default is the non-PROVEN set.
@verify=P1.2 — a batch with --limit 25 composes at most 25 outputs and its receipt names each.
@verify=P4.1 — the receipt names each source id, new document id, version and approval id.
@verify=P4.2 — resume skips every source already composed.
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


RO = load("reauthor_outputs", ROOT / "scripts" / "reauthor-outputs.py")


def prose(tag: str) -> str:
    return (
        f"{tag} names the live record's own facts and the owning role's remaining action, "
        "so the section stands as authored prose rather than a source-citation stub or "
        "a placeholder that asserts nothing the programme can check."
    )


def conforming_body(category: str) -> str:
    template = RO.rules()["templates"][category]
    required = list(template.get("required") or [])
    return "# Fixture output\n\n" + "\n\n".join(
        f"## {name}\n\n{prose(name)}" for name in required
    )


MEMBERS = [
    {"user_id": "m-owner", "display_name": "georgiedekker", "role": "admin"},
    {"user_id": "m-test", "display_name": "FR Test", "role": "admin"},
    {"user_id": "m-e2e", "display_name": "conveyor-e2e", "role": "admin"},
    {"user_id": "m-approver", "display_name": "conveyor-approver", "role": "admin"},
    {"user_id": "m-session", "display_name": "conveyor session (issue 760)", "role": "kata_executor"},
    {"user_id": "m-viewer", "display_name": "Viewer Person", "role": "viewer"},
]
SEED = {
    "schema": "reauthor-owners/v1",
    "programme_owner_id": "m-owner",
    "default_owner_id": "m-owner",
    "categories": {},
    "never_owners": ["FR Test", "conveyor-e2e", "conveyor-approver"],
}
PROJECT = {"id": "p1", "key": "P1", "meta": {}, "owner_user_id": None}


def row(subject: str, category: str, verdict: str = "UNPROVEN") -> dict:
    return {
        "id": f"output:{subject}",
        "kind": "output",
        "subject": subject,
        "category": category,
        "title": "Fixture output",
        "verdict": verdict,
    }


def document(subject: str, category: str, body: str, **extra) -> dict:
    doc = {
        "id": subject,
        "title": "Fixture output",
        "category": category,
        "body": body,
        "status": "active",
        "published_at": "2026-12-09T10:00:00+00:00",
        "project_id": "p1",
        "unit": "T1",
        "created_by_name": "conveyor-e2e",
    }
    doc.update(extra)
    return doc


class PopulationTests(unittest.TestCase):
    def test_population_covers_all_categories_and_not_output_category(self) -> None:
        ledger = {
            "rows": [
                row("d1", "closure-review", "FALSE"),
                row("d2", "user-stories", "UNPROVEN"),
                row("d3", "evidence", "PROVEN"),
                {
                    "id": "output-category:evidence",
                    "kind": "output-category",
                    "subject": "evidence",
                    "category": "evidence",
                    "verdict": "UNPROVEN",
                },
                {"id": "action:x", "kind": "action", "subject": "x", "verdict": "UNPROVEN"},
            ]
        }
        default = RO.population(ledger)
        self.assertEqual([r["subject"] for r in default], ["d1", "d2"])
        every = RO.population(ledger, None, all_verdicts=True)
        self.assertEqual([r["subject"] for r in every], ["d1", "d2", "d3"])
        self.assertTrue(all(r["kind"] == "output" for r in every))


class ClassificationTests(unittest.TestCase):
    def classify(self, subject: str, category: str, body: str, **extra):
        project = extra.pop("project", PROJECT)
        doc = document(subject, category, body, **extra)
        return RO.classify_row(
            row(subject, category),
            doc,
            RO.rules(),
            project=project,
            members=MEMBERS,
            seed=SEED,
        )

    def test_thin_closure_review_is_needs_authoring_and_authored_open_items_passes(self) -> None:
        required = ["Outcome vs acceptance", "Evidence", "Open items", "Decision"]
        thin = "# Closure review\n\n" + "\n\n".join(
            f"## {name}\n\n" + ("None." if name == "Open items" else prose(name))
            for name in required
        )
        blocked = self.classify("d-thin", "closure-review", thin)
        self.assertEqual(blocked["bucket"], "needs-authoring", blocked)
        self.assertEqual(blocked["reason"], "thin")
        # The residual's authored closure reviews state "None." and name the receipts that closed
        # every former item; the section is authored prose and classifies ready to gate.
        authored = thin.replace(
            "## Open items\n\nNone.", "## Open items\n\nNone. " + prose("open-items")
        )
        ready = self.classify("d-authored", "closure-review", authored)
        self.assertEqual(ready["bucket"], "readyauthor", ready)

    def test_readyauthor_needs_authoring_skip_blocked(self) -> None:
        ready = self.classify("d1", "closure-review", conforming_body("closure-review"))
        self.assertEqual(ready["bucket"], "readyauthor", ready)
        self.assertEqual(ready["owner_member_id"], "m-owner", ready)
        self.assertTrue(ready["required_headings"], ready)

        skeleton = self.classify(
            "d2", "closure-review", conforming_body("closure-review") + "\n" + RO.rules()["SKELETON"]
        )
        self.assertEqual(skeleton["bucket"], "needs-authoring")
        self.assertEqual(skeleton["reason"], "skeleton")

        missing = self.classify("d3", "closure-review", "# x\n\n## Evidence\n\n" + prose("x"))
        self.assertEqual(missing["bucket"], "needs-authoring")
        self.assertEqual(missing["reason"], "missing-heading")
        self.assertEqual(len(missing["missing_headings"]), 3)

        thin = self.classify(
            "d4",
            "closure-review",
            "# x\n\n" + "\n\n".join(
                f"## {h}\n\nshort"
                for h in ["Outcome vs acceptance", "Evidence", "Open items", "Decision"]
            ),
        )
        self.assertEqual(thin["bucket"], "needs-authoring")
        self.assertEqual(thin["reason"], "thin")

        fixture = self.classify(
            "d5", "closure-review", "# e2e outputs\n\nThe output body the preview renders.\n"
        )
        self.assertEqual(fixture["bucket"], "skip")

        unknown = self.classify("d6", "not-a-category", "whatever")
        self.assertEqual(unknown["bucket"], "blocked")
        self.assertIn("unknown category", unknown["reason"])

        no_project = self.classify(
            "d7", "closure-review", conforming_body("closure-review"), project_id=None
        )
        self.assertEqual(no_project["bucket"], "blocked")
        self.assertIn("no project", no_project["reason"])
        # A test project is skipped, never re-badged.
        test_project = self.classify(
            "d8", "closure-review", conforming_body("closure-review"), project={"id": "t", "key": "E2E", "meta": {"test_row": True}}
        )
        self.assertEqual(test_project["bucket"], "skip")

    def test_owner_resolution_refuses_forbidden_identities(self) -> None:
        body = conforming_body("closure-review")
        # Project owner test identity falls back to the programme owner.
        for owner_id in ("m-test", "m-e2e", "m-approver", "m-session", "m-viewer"):
            project = dict(PROJECT, owner_user_id=owner_id)
            result = RO.classify_row(
                row("d1", "closure-review"),
                document("d1", "closure-review", body),
                RO.rules(),
                project=project,
                members=MEMBERS,
                seed=SEED,
            )
            self.assertEqual(result["owner_member_id"], "m-owner", (owner_id, result))
        # No valid owner anywhere -> blocked.
        bad_seed = dict(SEED, programme_owner_id="m-test", default_owner_id="m-approver")
        result = RO.classify_row(
            row("d1", "closure-review"),
            document("d1", "closure-review", body),
            RO.rules(),
            project=PROJECT,
            members=MEMBERS,
            seed=bad_seed,
        )
        self.assertEqual(result["bucket"], "blocked", result)
        self.assertIn("no valid owner", result["reason"])
        # A human project owner is preferred over the programme default.
        project = dict(PROJECT, owner_user_id="m-viewer2")
        members = MEMBERS + [{"user_id": "m-viewer2", "display_name": "A Person", "role": "admin"}]
        result = RO.classify_row(
            row("d1", "closure-review"),
            document("d1", "closure-review", body),
            RO.rules(),
            project=project,
            members=members,
            seed=SEED,
        )
        self.assertEqual(result["owner_member_id"], "m-viewer2", result)
        self.assertEqual(result["owner_source"], "project_owner")


class PlanRowTests(unittest.TestCase):
    def test_body_equal_and_reauthor_of_names_source(self) -> None:
        body = conforming_body("closure-review")
        doc = document("d1", "closure-review", body)
        plan = RO.plan_row(row("d1", "closure-review"), doc, None)
        self.assertEqual(plan["compose"]["body"], body)
        self.assertEqual(plan["compose"]["meta"]["reauthor_of"]["document_id"], "d1")
        self.assertEqual(plan["compose"]["project_id"], "p1")
        self.assertEqual(plan["compose"]["unit"], "T1")

    def test_skeleton_and_missing_heading_are_refused(self) -> None:
        skeleton = conforming_body("closure-review") + "\n" + RO.rules()["SKELETON"]
        with self.assertRaises(RO.Refusal):
            RO.plan_row(
                row("d1", "closure-review"),
                document("d1", "closure-review", skeleton),
                None,
            )
        missing = "# x\n\n## Evidence\n\n" + prose("x")
        with self.assertRaises(RO.Refusal):
            RO.plan_row(
                row("d1", "closure-review"),
                document("d1", "closure-review", missing),
                None,
            )

    def test_stale_classification_is_refused(self) -> None:
        doc = document("d1", "closure-review", conforming_body("closure-review"))
        with self.assertRaises(RO.Refusal) as raised:
            RO.plan_row(
                row("d1", "closure-review"),
                doc,
                None,
                expected_sha="0" * 64,
            )
        self.assertIn("stale classification", str(raised.exception))

    def test_recovered_body_is_validated(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "body.md"
            good = conforming_body("evidence")
            path.write_text(good, encoding="utf-8")
            mapping = {
                "d1": {
                    "body_file": str(path),
                    "sha256": RO.sha256_text(good),
                    "source": "worklist:x",
                    "rationale": "authored",
                }
            }
            doc = document("d1", "evidence", "# old gap\n")
            plan = RO.plan_row(row("d1", "evidence"), doc, None, recover=mapping)
            self.assertEqual(plan["compose"]["body"], good)
            self.assertEqual(plan["recovered"]["sha256"], RO.sha256_text(good))
            # A skeleton recovered body is still refused.
            path.write_text(good + "\n" + RO.rules()["SKELETON"], encoding="utf-8")
            bad = {"d1": dict(mapping["d1"], sha256=None)}
            with self.assertRaises(RO.Refusal):
                RO.plan_row(row("d1", "evidence"), doc, None, recover=bad)


class FakeTransport:
    def __init__(self, documents: dict):
        self.documents = {k: dict(v) for k, v in documents.items()}
        self.calls: list[dict] = []
        self._next = 0
        self.actor_id = None

    def invoke(self, action, payload, *, actor=None, if_match=None, approval_id=None):
        self.calls.append(
            {
                "action": action,
                "input": json.loads(json.dumps(payload)),
                "if_match": if_match,
                "actor_id": self.actor_id,
            }
        )
        if action == "documents.get":
            return dict(self.documents[payload["id"]])
        if action == "documents.compose":
            self._next += 1
            doc = {
                "id": f"new-{self._next}",
                "version": 1,
                "title": payload["title"],
                "body": payload["body"],
                "category": payload.get("category"),
                "published_at": None,
                "publishable": False,
            }
            self.documents[doc["id"]] = doc
            return dict(doc)
        if action == "documents.request_publish":
            doc = self.documents[payload["id"]]
            if if_match != doc["version"]:
                raise RO.TransportError(412, "precondition", "If-Match does not match")
            doc["version"] += 1
            doc["publish_requested_at"] = "2026-12-14T00:00:00+00:00"
            return dict(doc)
        if action == "approvals.request":
            if payload.get("gate") != RO.GATE:
                raise RO.TransportError(422, "invalid_value", "not a publish gate")
            return {
                "id": f"gate-{self._next}",
                "status": "pending",
                "requested_by": "service-actor",
                "target": payload.get("target"),
            }
        raise AssertionError(action)


class BatchTests(unittest.TestCase):
    def setUp(self) -> None:
        self.ready_body = conforming_body("closure-review")
        self.docs = {
            "d1": document("d1", "closure-review", self.ready_body),
            "d2": document("d2", "closure-review", self.ready_body),
            "d3": document("d3", "closure-review", self.ready_body + "\n" + RO.rules()["SKELETON"]),
        }
        self.rows = [
            row("d1", "closure-review"),
            row("d2", "closure-review"),
            row("d3", "closure-review"),
        ]
        self.classification = {
            "d1": {
                "source_id": "d1",
                "claim_id": "output:d1",
                "title": "Fixture output",
                "category": "closure-review",
                "bucket": "readyauthor",
                "reason": "ok",
                "required_headings": ["Outcome vs acceptance", "Evidence", "Open items", "Decision"],
                "missing_headings": [],
                "body_sha256": RO.sha256_text(self.ready_body),
                "owner_member_id": "m-owner",
                "authoring_artefact": None,
            },
            "d2": {
                "source_id": "d2",
                "claim_id": "output:d2",
                "title": "Fixture output",
                "category": "closure-review",
                "bucket": "readyauthor",
                "reason": "ok",
                "required_headings": ["Outcome vs acceptance", "Evidence", "Open items", "Decision"],
                "missing_headings": [],
                "body_sha256": RO.sha256_text(self.ready_body),
                "owner_member_id": "m-owner",
                "authoring_artefact": None,
            },
            "d3": {
                "source_id": "d3",
                "claim_id": "output:d3",
                "title": "Fixture output",
                "category": "closure-review",
                "bucket": "needs-authoring",
                "reason": "skeleton",
                "required_headings": ["Outcome vs acceptance", "Evidence", "Open items", "Decision"],
                "missing_headings": [],
                "body_sha256": RO.sha256_text(self.docs["d3"]["body"]),
                "owner_member_id": "m-owner",
                "authoring_artefact": "worklist/ids-needs-authoring.txt",
            },
        }

    def test_batch_receipt_v2_limit_resume_and_worklist(self) -> None:
        transport = FakeTransport(self.docs)
        checkpoints = []
        receipt = RO.run_batch(
            transport,
            self.rows,
            limit=1,
            classification=self.classification,
            checkpoint=lambda r: checkpoints.append(len(r["items"])),
        )
        self.assertEqual(receipt["schema"], "reauthor-receipt/v2")
        self.assertEqual(len(receipt["items"]), 1, receipt["items"])
        item = receipt["items"][0]
        for key in (
            "bucket",
            "required_headings",
            "authoring_artefact",
            "owner_member_id",
            "decision",
            "published_version",
            "state",
            "document_id",
            "version",
            "approval_id",
        ):
            self.assertIn(key, item)
        self.assertEqual(item["owner_member_id"], "m-owner")
        self.assertEqual(item["state"], "in review: approval pending")
        self.assertTrue(checkpoints, "the receipt was not checkpointed")
        self.assertEqual(
            [c["action"] for c in transport.calls],
            ["documents.get", "documents.compose", "documents.request_publish", "approvals.request"],
        )
        self.assertEqual(transport.calls[1]["actor_id"], "m-owner")

        # Resume skips d1; d3 is routed to the worklist, never gated.
        transport2 = FakeTransport(self.docs)
        run2 = RO.run_batch(
            transport2,
            self.rows,
            limit=0,
            resume={"d1"},
            classification=self.classification,
            worklist_ref="docs/evidence/reauthor/test/worklist",
        )
        self.assertEqual(run2["skipped"][0]["source_id"], "d1")
        states = {i["source_id"]: i["state"] for i in run2["items"]}
        self.assertEqual(states["d2"], "in review: approval pending")
        self.assertEqual(states["d3"], "worklist: needs-authoring")
        self.assertNotIn("d3", [c["input"].get("id") for c in transport2.calls if c["action"] == "documents.compose"])

    def test_skip_and_blocked_are_never_written(self) -> None:
        skipped = dict(self.classification["d1"], bucket="skip", reason="fixture")
        blocked = dict(self.classification["d1"], bucket="blocked", reason="no project")
        transport = FakeTransport(self.docs)
        receipt = RO.run_batch(
            transport,
            self.rows[:2],
            limit=0,
            classification={"d1": skipped, "d2": blocked},
        )
        self.assertEqual([i["state"] for i in receipt["items"]], ["skip", "blocked"])
        self.assertEqual([c["action"] for c in transport.calls], ["documents.get", "documents.get"])

    def test_stale_classification_refuses_without_write(self) -> None:
        stale = dict(self.classification["d1"], body_sha256="0" * 64)
        transport = FakeTransport(self.docs)
        receipt = RO.run_batch(
            transport, self.rows[:1], limit=0, classification={"d1": stale}
        )
        self.assertEqual(receipt["items"], [])
        self.assertIn("stale classification", receipt["failed"][0]["reason"])
        self.assertEqual([c["action"] for c in transport.calls], ["documents.get"])


class WorklistTests(unittest.TestCase):
    def test_worklist_seal_and_validate(self) -> None:
        body = conforming_body("evidence")
        doc = document("d1", "evidence", "# old\n")
        cls = {
            "d1": {
                "source_id": "d1",
                "claim_id": "output:d1",
                "title": "Fixture output",
                "category": "evidence",
                "bucket": "needs-authoring",
                "reason": "missing-heading",
                "required_headings": RO.rules()["templates"]["evidence"]["required"],
                "missing_headings": ["Claim", "Evidence"],
                "body_sha256": RO.sha256_text("# old\n"),
                "owner_member_id": "m-owner",
            }
        }
        with tempfile.TemporaryDirectory() as tmp:
            directory = pathlib.Path(tmp) / "worklist"
            worklist = RO.write_worklist(directory, [row("d1", "evidence")], cls, {"d1": doc}, "docs/evidence/reauthor/x")
            self.assertEqual(worklist["buckets"]["needs-authoring"], 1)
            self.assertTrue((directory / "worklist.json").is_file())
            self.assertTrue((directory / "bodies" / "d1.md").is_file())
            self.assertEqual((directory / "ids-needs-authoring.txt").read_text().strip(), "d1")
            template = directory / "recover.template.json"
            mapping = json.loads(template.read_text())
            pathlib.Path(mapping["d1"]["body_file"]).write_text(body, encoding="utf-8")
            sealed = directory / "recover.json"
            RO.seal_recover(template, sealed)
            self.assertEqual(
                json.loads(sealed.read_text())["d1"]["sha256"],
                RO.sha256_text(body),
            )
            items, problems = RO.validate_recover(
                sealed, categories={"d1": "evidence"}
            )
            self.assertEqual(problems, [])
            self.assertTrue(items[0]["ok"])
            pathlib.Path(mapping["d1"]["body_file"]).write_text(
                "# old\n\n## Claim\n\nshort", encoding="utf-8"
            )
            RO.seal_recover(template, sealed)
            _, problems = RO.validate_recover(sealed, categories={"d1": "evidence"})
            self.assertTrue(problems)


class LedgerTests(unittest.TestCase):
    def test_rekey_and_stamp_remediation(self) -> None:
        ledger = {
            "rows": [
                {"id": "output:d1", "kind": "output", "subject": "d1", "verdict": "UNPROVEN"},
                {"id": "output:d2", "kind": "output", "subject": "d2", "verdict": "PROVEN"},
                {"id": "output-category:evidence", "kind": "output-category", "subject": "evidence", "verdict": "UNPROVEN"},
            ]
        }
        rewritten, uncovered = RO.rekey_rows(
            ledger, {"d1": {"document_id": "new-1", "receipt": "r.json"}}
        )
        self.assertEqual((rewritten, uncovered), (1, ["d2"]))
        self.assertEqual(ledger["rows"][0]["subject"], "new-1")
        self.assertEqual(ledger["rows"][0]["id"], "output:new-1")
        stamped, cleared, non_proven, remaining = RO.stamp_remediation(ledger, "2414")
        self.assertEqual(stamped, 2)
        self.assertEqual(cleared, 0)
        self.assertEqual(non_proven, 2)
        self.assertEqual(remaining, 0)
        self.assertEqual(ledger["rows"][0]["remediation_issue"], "#2414")
        self.assertNotIn("remediation_issue", ledger["rows"][1])
        self.assertEqual(ledger["rows"][2]["remediation_issue"], "#2414")
        # A PROVEN output row that still carries a stale remediation is cleared.
        ledger["rows"][1]["remediation_issue"] = "#2414"
        stamped, cleared, non_proven, remaining = RO.stamp_remediation(ledger, "2414")
        self.assertEqual((stamped, cleared, non_proven, remaining), (0, 1, 2, 0))
        self.assertIsNone(ledger["rows"][1]["remediation_issue"])

    def test_self_test_passes(self) -> None:
        self.assertEqual(RO.self_test(), 0)


if __name__ == "__main__":
    unittest.main(verbosity=2)
