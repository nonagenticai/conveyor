#!/usr/bin/env python3
"""#2414 — the decision driver's tests.

@verify=P2.2 — the gate is decided by the designated approver (conveyor-approver), never the
requester; the approval id resolves in approvals.list; dry-run and resume are bounded.
"""

from __future__ import annotations

import base64
import hashlib
import http.client
import importlib.util
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import time
import unittest
import urllib.error
from contextlib import contextmanager, redirect_stderr, redirect_stdout
from unittest import mock

ROOT = pathlib.Path(__file__).resolve().parents[3]
EVID = ROOT / "docs" / "evidence" / "kata-closure-2026-12-29"


def load(name: str, path: pathlib.Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


DG = load("decide_gates", ROOT / "scripts" / "decide-gates.py")


def load_kata(name: str):
    """Import one committed kata script; its siblings resolve from the evidence directory."""
    return load(f"kata_evidence_{name}", EVID / f"{name}.py")


class FakeClient:
    def __init__(self):
        self.gates = {
            "g1": {
                "id": "g1",
                "gate": "documents.publish",
                "kind": "gate",
                "status": "pending",
                "requested_by": "service-actor",
                "requested_by_label": "service actor",
                "target": "document/new-1",
            },
            "g-self": {
                "id": "g-self",
                "gate": "documents.publish",
                "kind": "gate",
                "status": "pending",
                "requested_by": DG.APPROVER_USER_ID,
                "requested_by_label": DG.APPROVER_USERNAME,
                "target": "document/new-2",
            },
            "g-done": {
                "id": "g-done",
                "gate": "documents.publish",
                "kind": "gate",
                "status": "approved",
                "requested_by": "service-actor",
                "target": "document/new-3",
            },
            "g-other": {
                "id": "g-other",
                "gate": "documents.publish",
                "kind": "gate",
                "status": "pending",
                "requested_by": "service-actor",
                "target": "document/other",
            },
        }
        self.calls: list[dict] = []
        self.category = "evidence"

    def list_approvals(self):
        return dict(self.gates)

    def document(self, document_id):
        return {"id": document_id, "category": self.category}

    def decide(self, approval_id, decision, note, delegation_ref=None):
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
            # The server's rule: a delegation_ref records `rule`, a bare user token `human`.
            "decided_by_kind": "rule" if delegation_ref else "human",
        }


class Wire:
    """The network under the real client: `urlopen` and the operator path's `ssh` are replaced.

    Everything above them is the product: the argument parsing, the token mint, `LiveClient`,
    `_http` and its headers. Every request is kept as it was sent.
    """

    TOKEN = "fixture-token-value"
    PASSWORD = "fixture-password-value"
    CLIENT_SECRET = "fixture-client-secret-value"

    def __init__(self, gates=None, answer=None, document=None, answers=None):
        self.gates = gates if gates is not None else FakeClient().gates
        self.answers = list(answers) if answers else [answer]
        self.document = document
        self.requests: list[dict] = []
        self.posting = 0
        self.most_at_once = 0

    class Reply:
        def __init__(self, body):
            self.status, self.payload = 200, json.dumps(body).encode()

        def __enter__(self):
            return self

        def __exit__(self, *exc):
            return False

        def read(self, *_size):
            return self.payload

    def reply(self, url, status, body):
        if status == 0:
            raise TimeoutError("timed out")
        if status != 200:
            raise urllib.error.HTTPError(url, status, "x", {}, io.BytesIO(json.dumps(body).encode()))
        return self.Reply(body)

    def urlopen(self, request, timeout=30):
        url = request.full_url
        sent = request.data.decode()
        self.requests.append({
            "url": url,
            "method": request.get_method(),
            "headers": {name.lower(): value for name, value in request.header_items()},
            "body": None if url.endswith("/token") else json.loads(sent),
        })
        if url.endswith("/token"):
            return self.Reply({
                "access_token": self.TOKEN, "refresh_token": "fixture-refresh-value",
                "expires_in": 300})
        if url.endswith("/api/actions/approvals.list/invocations"):
            return self.Reply({"output": {"items": list(self.gates.values())}})
        if url.endswith("/api/actions/documents.get/invocations"):
            asked = json.loads(sent)["input"]["id"]
            status, body = self.document or (200, {"output": {"id": asked, "category": "evidence"}})
            return self.reply(url, status, body)
        if not url.endswith("/api/actions/approvals.decide/invocations"):
            raise AssertionError(f"an unexpected request: {url}")
        self.posting += 1
        self.most_at_once = max(self.most_at_once, self.posting)
        time.sleep(0.01)  # another worker would post meanwhile
        self.posting -= 1
        planned = self.answers[min(len(self.decisions), len(self.answers)) - 1]
        status, body = planned or (200, {"output": {
            "status": "approved", "decided_by_kind": "rule",
            "decided_by_label": DG.APPROVER_USERNAME}})
        return self.reply(url, status, body)

    def ssh(self, argv, **_kwargs):
        value = self.PASSWORD if DG.PW_FIELD in argv[-1] else self.CLIENT_SECRET
        return subprocess.CompletedProcess(argv, 0, base64.b64encode(value.encode()).decode(), "")

    def sent(self, action):
        return [r for r in self.requests if f"/{action}/" in r["url"]]

    @property
    def decisions(self):
        return self.sent("approvals.decide")

    @contextmanager
    def connected(self):
        with mock.patch("urllib.request.urlopen", self.urlopen), \
                mock.patch.object(DG.subprocess, "run", self.ssh):
            yield self


CREDENTIAL_WORDS = ("access_token", "client_secret", "refresh_token", DG.PW_FIELD, DG.SECRET_FIELD,
                    Wire.TOKEN, Wire.PASSWORD, Wire.CLIENT_SECRET, "fixture-refresh-value")

REF = "01a2c278-a2b2-7579-a57b-c6030dd7150f"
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
            delegation_ref=REF,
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

    def test_dry_run_resume_and_limit(self) -> None:
        client = FakeClient()
        planned = DG.decide_batch(
            client,
            ENTRIES,
            dry_run=True,
        )
        self.assertEqual(client.calls, [])
        self.assertEqual([i["approval_id"] for i in planned["items"]], ["g1"])
        self.assertEqual(planned["items"][0]["state"], "planned")

        resumed = DG.decide_batch(
            FakeClient(),
            ENTRIES,
            delegation_ref=REF,
            resume={e["approval_id"] for e in ENTRIES},
        )
        self.assertEqual(len(resumed["skipped"]), 4)
        self.assertEqual(resumed["items"], [])

        limited_client = FakeClient()
        limited = DG.decide_batch(
            limited_client,
            ENTRIES,
            delegation_ref=REF,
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

    # ── #4581: tenant-scoped one-shot decide + kata D13 durable evidence ─────────────────
    def one(self, client, approval_id="g1", target="document/new-1", **over):
        kwargs = dict(gate="documents.publish", target=target, note="publish", delegation_ref=REF)
        kwargs.update(over)
        return DG.decide_one(client, approval_id, **kwargs)

    def test_h1_one_shot_reads_and_checks_the_gate_first(self) -> None:
        receipt = self.one(FakeClient())
        self.assertEqual(receipt["state"], "approved")
        refusals = {
            "own request": ("g-self", "document/new-2", {}),
            "already decided": ("g-done", "document/new-3", {}),
            "wrong target": ("g-other", "document/new-4", {}),
            "unknown gate": ("g-none", "document/new-1", {}),
            "no requester": ("g1", "document/new-1", {"requested_by": None}),
            "not pending": ("g1", "document/new-1", {"status": "escalated"}),
            "unnamed gate": ("g1", "document/new-1", {"gate": ""}),
            "no target": ("g1", "document/new-1", {"target": None}),
            "action kind": ("g1", "document/new-1", {"kind": "action"}),
        }
        for name, (approval_id, target, change) in refusals.items():
            with self.subTest(name):
                client = FakeClient()
                client.gates["g1"].update(change)
                receipt = self.one(client, approval_id, target)
                self.assertEqual(receipt["state"], "refused")
                self.assertIn("not posted", receipt["reason"])
                self.assertEqual(client.calls, [])

    def test_h1_money_deletion_and_outside_gates_are_impossible(self) -> None:
        self.assertEqual(list(DG.DECIDABLE_GATES), ["documents.publish"])
        for gate in (
            "baseline", "change", "charter", "closure", "projects.close", "tranches.review",
            "tranche.reopen", "cards.archive", "benefit_profile", "blog.review",
            "documents.delete", "budget.approve", "email.send",
        ):
            with self.subTest(gate):
                client = FakeClient()
                client.gates["g1"]["gate"] = gate
                # Named openly, and disguised as the allowed gate.
                with self.assertRaises(DG.Refusal):
                    self.one(client, gate=gate)
                self.assertEqual(self.one(client)["state"], "refused")
                batch = DG.decide_batch(
                    client,
                    ENTRIES[:1],
                    delegation_ref=REF,
                )
                self.assertEqual((batch["items"], len(batch["failed"])), ([], 1))
                self.assertEqual(client.calls, [])

    def refuse_closure(self, gate: str, target: str | None, kind: str) -> None:
        """One closing gate: refused in every mode, delegated or not, and nothing is posted."""
        client = FakeClient()
        client.gates["g1"].update({"gate": gate, "target": target, "kind": kind})
        for ref in (REF, None):
            with self.assertRaisesRegex(DG.Refusal, "the owner decides every closure personally"):
                self.one(client, gate=gate, target=target or "none", delegation_ref=ref)
        # Asked for under the allowed gate name, the live gate still decides.
        receipt = self.one(client, target=target or "none")
        self.assertEqual(receipt["state"], "refused")
        self.assertIn("the owner decides every closure personally", receipt["reason"])
        entry = {"approval_id": "g1", "source_id": None, "document_id": None, "target": None}
        batch = DG.decide_batch(
            client,
            [entry],
            delegation_ref=REF,
        )
        self.assertEqual(batch["items"], [])
        self.assertIn("the owner decides every closure personally", batch["failed"][0]["reason"])
        if target:
            client.gates["g1"]["gate"] = "documents.publish"
            self.assertIn("the owner decides", self.one(client, target=target)["reason"])
        self.assertEqual(client.calls, [])

        def live(**kwargs):
            client.tenant = kwargs["tenant"]
            return client

        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "decision.json"
            cli = {**self.CLI, "--gate": gate}
            with mock.patch.object(self, "CLI", cli), self.assertRaises(DG.Refusal):
                self.run_cli(live, out)
            for option in ("--force", "--override", "--allow-closure"):
                with redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                    self.run_cli(live, out, extra=[option])
        self.assertEqual(client.calls, [])

    def test_owner_decides_project_closure_gate(self) -> None:
        self.refuse_closure("closure", None, "pm")

    def test_owner_decides_projects_close_gate(self) -> None:
        self.refuse_closure("projects.close", "project/p-1/close", "action")

    def test_owner_decides_tranche_closure_gate(self) -> None:
        self.refuse_closure("tranches.review", "tranche/t-1/review", "gate")

    def test_owner_decides_other_closing_gates(self) -> None:
        self.refuse_closure("tranches.retire", "tranche/t-1/retire", "gate")
        self.refuse_closure("development_projects.close", None, "action")

    def test_h2_agent_decisions_are_never_recorded_as_human(self) -> None:
        client = FakeClient()
        receipt = self.one(client)
        self.assertEqual(receipt["recorded_as"], "rule")
        self.assertIn("AI agent", receipt["decided_by"])
        self.assertIn("conveyor-approver account", receipt["decided_by"])
        self.assertEqual(client.calls[0]["note"], f"{DG.AGENT_NOTE} publish")
        self.assertEqual(receipt["note"], client.calls[0]["note"])
        self.assertEqual(client.calls[0]["delegation_ref"], REF)
        DG._no_credential_in_receipt(receipt)

        bare = FakeClient()
        for ref in (None, "", " "):
            with self.assertRaises(DG.Refusal):
                self.one(bare, delegation_ref=ref)
            with self.assertRaises(DG.Refusal):
                DG.decide_batch(
                    bare,
                    ENTRIES,
                    delegation_ref=ref,
                )
        self.assertEqual(bare.calls, [])

        class HumanServer(FakeClient):
            def decide(self, *args, **kwargs):
                status, body = super().decide(*args, **kwargs)
                return status, {**body, "decided_by_kind": "human"}

        self.assertEqual(self.one(HumanServer())["state"], "misrecorded")

    def test_h2_human_only_gate_stops_without_a_fallback(self) -> None:
        class HumanOnly(FakeClient):
            code = "human_only_gate"

            def decide(self, approval_id, decision, note, delegation_ref=None):
                super().decide(approval_id, decision, note, delegation_ref)
                return 403, {"code": self.code, "detail": "must be decided by a human"}

        for code in DG.HUMAN_ONLY_CODES:
            with self.subTest(code):
                client = HumanOnly()
                client.code = code
                self.assertEqual(self.one(client)["state"], "needs_human")
                batch_client = HumanOnly()
                batch = DG.decide_batch(
                    batch_client,
                    ENTRIES[:1],
                    delegation_ref=REF,
                )
                self.assertEqual((batch["items"], batch["failed"][0]["state"]), ([], "needs_human"))
                for calls in (client.calls, batch_client.calls):
                    self.assertEqual([c["delegation_ref"] for c in calls], [REF], "one post, delegated")

    def test_h2_no_answer_makes_the_tool_post_without_the_delegation(self) -> None:
        for status in (0, 400, 403, 409, 422, 429, 500, 503):
            with self.subTest(status):
                bodies = []

                def http(method, url, *, token=None, body=None, form=None, tenant=None, timeout=30):
                    if form is not None:
                        return 200, {"access_token": "fixture-token", "expires_in": 300}
                    if "approvals.list" in url:
                        return 200, {"output": {"items": list(FakeClient().gates.values())}}
                    if "documents.get" in url:
                        return 200, {"output": {"id": "new-1", "category": "evidence"}}
                    bodies.append(body["input"])
                    return status, {"detail": "invalid delegation_ref"}

                live = DG.LiveClient(
                    base_url="https://example.invalid", tenant="kata",
                    auth_url="https://example.invalid/token", client_id=DG.APPROVER_CLIENT_ID,
                    username=DG.APPROVER_USERNAME, secret_reader=lambda field: "x", http=http,
                )
                self.assertNotIn(self.one(live)["state"], ("approved", "decided"))
                self.assertEqual([b.get("delegation_ref") for b in bodies], [REF])

    def test_h2_evidence_says_an_ai_agent_decided(self) -> None:
        for name in ("README.md", "SUMMARY.md"):
            text = " ".join((EVID / name).read_text(encoding="utf-8").split())
            self.assertIn("An AI agent made", text)
            self.assertIn("through the `conveyor-approver` account" if name == "README.md"
                          else "through the approver account", text)
            for wrong in ("human decisions", "**human** decision", "approved human",
                          "Engine-sanctioned", "Independent acceptance:"):
                self.assertNotIn(wrong, text, name)

    def test_h3_tranche_stages_stop_where_the_delegation_stops(self) -> None:
        driver = load_kata("driver")
        self.assertEqual(driver.LAST_DELEGATED_REVIEW, 10)
        states = {n: "planned" for n in range(14)}
        states[0] = "authorised"
        reviewed = []

        def review(number):
            reviewed.append(number)
            states[number], states[number + 1] = "closed", "authorised"

        with mock.patch.object(driver, "load_state", lambda: {"tranche_reopen_gate": "g"}), \
                mock.patch.object(driver, "_tranches",
                                  lambda: {n: {"state": s} for n, s in states.items()}), \
                mock.patch.object(driver, "stage_tranche_review", review), \
                redirect_stdout(io.StringIO()):
            driver.stage_cascade()
        self.assertEqual(reviewed, list(range(11)))
        self.assertEqual((states[11], states[12]), ("authorised", "planned"))
        for number in (11, 12, 13):
            with self.assertRaises(driver.kata.NeedsDecision):
                driver.stage_tranche_review(number)
        summary = (EVID / "SUMMARY.md").read_text(encoding="utf-8")
        for needle in ("Outside the delegation", "script itself wrote this document"):
            self.assertIn(needle, " ".join(summary.split()))

    def test_h4_driver_never_decides_or_acts_as_the_approver(self) -> None:
        driver = load_kata("driver")
        kata = driver.kata
        ran = []
        with mock.patch.object(kata, "HOST", "host.invalid"), \
                mock.patch.object(kata, "SSH_KEY", "unused"), \
                mock.patch.object(kata.subprocess, "run", lambda *a, **k: ran.append(a)):
            for action in sorted(kata.DECISION_ACTIONS):
                with self.subTest(action), self.assertRaises(kata.NeedsDecision):
                    kata._ssh(action, {})
        self.assertEqual(ran, [])
        self.assertEqual(kata.DECISION_ACTIONS, {
            "approvals.decide", "architecture.board_decide", "architecture.board_sit_decide",
            "architecture.contracts_approve", "architecture.reviews_record",
            "architecture.reviews_waive", "programmes.baseline_approve",
        })
        for name in ("driver.py", "kata.py"):
            source = (EVID / name).read_text(encoding="utf-8")
            for word in ("--actor-id", "actor=", "decide_human"):
                self.assertNotIn(word, source, name)
        # The approver's id is there only to recognise its decisions, never to act as it.
        self.assertEqual(kata.AGENT_APPROVER_ID, DG.APPROVER_USER_ID)
        self.assertEqual(kata.AGENT_APPROVER, DG.APPROVER_USERNAME)
        self.assertNotIn("AGENT_APPROVER_ID", (EVID / "driver.py").read_text(encoding="utf-8"))
        uses = (EVID / "kata.py").read_text(encoding="utf-8").count("AGENT_APPROVER_ID")
        self.assertEqual(uses, 2, "the definition and one comparison")
        for name in ("README.md", "SUMMARY.md"):
            text = (EVID / name).read_text(encoding="utf-8")
            self.assertIn("There was no independent acceptance", text)
            self.assertIn("a cleaned copy", text)
            self.assertIn("may disappear when the pull request is squashed", " ".join(text.split()))
            self.assertNotIn("approved by conveyor-approver", " ".join(text.split()))

    def test_kata_gate_check_reads_all_pages_and_claims_nothing(self) -> None:
        kata = load_kata("driver").kata
        decided = {"approver": "someone", "decided_by_kind": "human"}
        pages = {
            None: {"items": [{"id": "a", "status": "pending", "gate": "charter"}], "next_cursor": "2"},
            "2": {"items": [{"id": "b", "status": "approved", "decisions": [decided]}]},
        }
        with mock.patch.object(kata, "read", lambda name, p: {"output": pages[p.get("cursor")]}):
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(kata.require_approved("b")["id"], "b")
            self.assertIn("approved by someone as human, not by this run", out.getvalue())
            with self.assertRaises(kata.NeedsDecision):
                kata.require_approved("a")
            with self.assertRaises(RuntimeError):
                kata.require_approved("missing")

    def test_lost_pending_and_refused_answers_are_not_approved(self) -> None:
        class Server(FakeClient):
            """Answers `answer`; `lands` says whether the decision reached the record."""

            def __init__(self, answer, lands=False, gate_status="approved"):
                super().__init__()
                self.answer, self.lands, self.gate_status = answer, lands, gate_status

            def decide(self, approval_id, decision, note, delegation_ref=None):
                super().decide(approval_id, decision, note, delegation_ref)
                if self.lands:
                    self.gates[approval_id] = {
                        **self.gates[approval_id],
                        "status": self.gate_status,
                        "decisions": [{"approver_id": self.lands, "decision": decision,
                                       "note": note, "decided_by_kind": "rule"}],
                    }
                return self.answer

        timeout = (0, {"detail": "transport: timed out"})
        me = DG.APPROVER_USER_ID
        cases = [
            ("timeout, not recorded", Server(timeout), "unknown"),
            ("timeout, recorded", Server(timeout, me), "approved"),
            ("timeout, gate waits", Server(timeout, me, "pending"), "pending"),
            ("timeout, somebody else", Server(timeout, "someone-else"), "unknown"),
            ("bad gateway", Server((502, {})), "unknown"),
            ("200 but pending", Server((200, {"status": "pending", "decided_by_kind": "rule"})), "pending"),
            ("created", Server((201, {"status": "approved"})), "refused"),
            ("conflict", Server((409, {"detail": "conflict"})), "refused"),
        ]
        for name, client, state in cases:
            with self.subTest(name):
                receipt = self.one(client)
                self.assertEqual(receipt["state"], state, receipt)
                self.assertEqual(len(client.calls), 1, "never post twice")
        batch = DG.decide_batch(
            Server((200, {"status": "pending", "decided_by_kind": "rule"})),
            ENTRIES[:1],
            delegation_ref=REF,
        )
        self.assertEqual((batch["items"], batch["failed"][0]["state"]), ([], "pending"))

    # ── second review of #4581 ────────────────────────────────────────────────────────────
    MANY = [
        {"approval_id": f"m{n}", "source_id": None, "document_id": f"new-{n}",
         "target": f"document/new-{n}"}
        for n in range(1, 6)
    ]

    def many(self, client):
        base = client.gates["g1"]
        client.gates = {
            e["approval_id"]: {**base, "id": e["approval_id"], "target": e["target"]}
            for e in self.MANY
        }
        return client

    def test_batch_stops_after_a_misrecorded_or_unknown_decision(self) -> None:
        class Server(FakeClient):
            answers: list = []

            def decide(self, *args, **kwargs):
                super().decide(*args, **kwargs)
                time.sleep(0.02)  # the other workers reach the post meanwhile
                return self.answers[min(len(self.calls), len(self.answers)) - 1]

        rule = (200, {"status": "approved", "decided_by_kind": "rule"})
        human = (200, {"status": "approved", "decided_by_kind": "human"})
        for workers in (1, 3, 5):
            for answers, state, posts in (
                ([human], "misrecorded", 1),
                ([(0, {"detail": "transport: timed out"})], "unknown", 1),
                ([rule, human], "misrecorded", 2),
            ):
                with self.subTest(workers=workers, state=state, posts=posts):
                    client = self.many(Server())
                    client.answers = answers
                    receipt = DG.decide_batch(
                        client, self.MANY, delegation_ref=REF, workers=workers
                    )
                    self.assertEqual(len(client.calls), posts)
                    self.assertEqual([f["state"] for f in receipt["failed"]], [state])
                    self.assertIn(state, receipt["aborted"])
                    self.assertEqual(len(receipt["items"]), posts - 1)
                    self.assertEqual(len(receipt["skipped"]), 5 - posts)
                    for left in receipt["skipped"]:
                        self.assertIn("not posted", left["reason"])
        client = self.many(FakeClient())
        receipt = DG.decide_batch(client, self.MANY, delegation_ref=REF, workers=3)
        self.assertEqual((len(client.calls), receipt["aborted"]), (5, None))

    def test_batch_stops_when_a_post_crashes(self) -> None:
        class Crashing(FakeClient):
            def decide(self, *args, **kwargs):
                super().decide(*args, **kwargs)
                raise KeyError("unexpected")

        for workers in (1, 3):
            with self.subTest(workers=workers):
                client = self.many(Crashing())
                with self.assertRaises(KeyError):
                    DG.decide_batch(client, self.MANY, delegation_ref=REF, workers=workers)
                self.assertEqual(len(client.calls), 1)

    def run_batch(self, client, out, *extra):
        with tempfile.TemporaryDirectory() as tmp:
            ids = pathlib.Path(tmp) / "ids.txt"
            ids.write_text("\n".join(e["approval_id"] for e in self.MANY), encoding="utf-8")
            args = ["--only-file", str(ids), "--delegation-ref", REF, "--out", str(out)]
            with mock.patch.object(DG, "LiveClient", lambda **kwargs: client), \
                    redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                return DG.main([*args, *extra])

    def test_a_stopped_batch_resumes_only_after_its_gate_was_checked(self) -> None:
        class Human(FakeClient):
            def decide(self, *args, **kwargs):
                super().decide(*args, **kwargs)
                return 200, {"status": "approved", "decided_by_kind": "human"}

        class Lost(FakeClient):
            def decide(self, *args, **kwargs):
                super().decide(*args, **kwargs)
                return 0, {"detail": "transport: timed out"}

        for server in (Human, Lost):
            with self.subTest(server.__name__), tempfile.TemporaryDirectory() as tmp:
                first, second = pathlib.Path(tmp) / "1.json", pathlib.Path(tmp) / "2.json"
                self.assertEqual(self.run_batch(self.many(server()), first), 1)
                client = self.many(FakeClient())
                for extra in ([], ["--checked-gate", "m2"]):
                    with self.assertRaisesRegex(DG.Refusal, "stopped at gate m1"):
                        self.run_batch(client, second, "--resume", str(first), *extra)
                self.assertEqual(client.calls, [])
                self.assertEqual(json.loads(first.read_text())["posting"], "m1")
                self.assertFalse(second.exists())
                done = ["--resume", str(first), "--checked-gate", "m1"]
                self.assertEqual(self.run_batch(client, second, *done), 0)
                self.assertIsNone(json.loads(second.read_text())["posting"])
                # A clean receipt still resumes without the flag.
                again = self.many(FakeClient())
                self.assertEqual(self.run_batch(again, first, "--resume", str(second)), 0)
                self.assertEqual(again.calls, [])

        with tempfile.TemporaryDirectory() as tmp:
            old = pathlib.Path(tmp) / "old.json"
            old.write_text(json.dumps({"schema": DG.SCHEMA, "items": [], "aborted": "stopped"}))
            for checked in (None, "m1", ""):
                with self.assertRaisesRegex(DG.Refusal, "not recorded"):
                    DG.load_resume(old, checked)

    def test_a_missing_resume_receipt_is_refused(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            client = self.many(FakeClient())
            with self.assertRaises(DG.Refusal):
                self.run_batch(client, pathlib.Path(tmp) / "2.json",
                               "--resume", str(pathlib.Path(tmp) / "missing.json"))
            self.assertEqual(client.calls, [])

    def test_a_batch_receipt_names_the_gate_before_each_post(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "decisions.json"
            seen = []

            class Interrupted(FakeClient):
                def decide(self, approval_id, *args, **kwargs):
                    seen.append((approval_id, json.loads(out.read_text()).get("posting")
                                 if out.exists() else "no receipt"))
                    if len(seen) == 3:
                        raise KeyboardInterrupt
                    return super().decide(approval_id, *args, **kwargs)

            with self.assertRaises(KeyboardInterrupt):
                self.run_batch(self.many(Interrupted()), out)
            self.assertEqual(seen, [("m1", "m1"), ("m2", "m2"), ("m3", "m3")])
            receipt = json.loads(out.read_text(encoding="utf-8"))
            self.assertEqual([i["approval_id"] for i in receipt["items"]], ["m1", "m2"])
            self.assertEqual(receipt["posting"], "m3")
            client = self.many(FakeClient())
            with self.assertRaisesRegex(DG.Refusal, "stopped at gate m3"):
                self.run_batch(client, out, "--resume", str(out))
            self.assertEqual(client.calls, [])
            self.assertEqual(
                self.run_batch(client, out, "--resume", str(out), "--checked-gate", "m3"), 0
            )
            self.assertEqual([c["approval_id"] for c in client.calls], ["m3", "m4", "m5"])

    def test_the_own_request_check_has_no_switch(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "decision.json"
            for flag in ("--approver-user-id", "--approver-username"):
                with self.subTest(flag), redirect_stderr(io.StringIO()), \
                        self.assertRaises(SystemExit):
                    self.run_cli(FakeClient, out, extra=[flag, "other"])

    def refused_unposted(self, client, wording: str) -> None:
        """Refused in both modes, for the reason named, and nothing is posted."""
        single = self.one(client)
        self.assertEqual(single["state"], "refused")
        self.assertIn(wording, single["reason"])
        batch = DG.decide_batch(client, ENTRIES[:1], delegation_ref=REF)
        self.assertEqual(batch["items"], [])
        self.assertIn(wording, batch["failed"][0]["reason"])
        self.assertEqual(client.calls, [])

    def test_own_request_is_recognised_by_account_id_alone(self) -> None:
        client = FakeClient()
        client.gates["g1"].update(
            {"requested_by": DG.APPROVER_USER_ID, "requested_by_label": "A display name"}
        )
        self.refused_unposted(client, "requester == approver")

    def test_own_request_is_recognised_by_label_alone(self) -> None:
        client = FakeClient()
        client.gates["g1"].update(
            {"requested_by": "another-id", "requested_by_label": DG.APPROVER_USERNAME}
        )
        self.refused_unposted(client, "requester == approver")

    def test_a_decision_document_is_never_approved(self) -> None:
        for category in ("decision", " Decision ", "", None):
            with self.subTest(category=category):
                client = FakeClient()
                client.category = category
                self.refused_unposted(client, "decision")

    def test_a_document_that_cannot_be_read_is_refused(self) -> None:
        def answering(answer):
            def http(method, url, *, token=None, body=None, form=None, tenant=None, timeout=30):
                if form is not None:
                    return 200, {"access_token": "fixture-token", "expires_in": 300}
                if "approvals.list" in url:
                    return 200, {"output": {"items": [FakeClient().gates["g1"]]}}
                if "documents.get" in url:
                    self.assertEqual(body, {"input": {"id": "new-1"}})
                    return answer
                raise AssertionError(f"posted: {url}")

            return http

        for answer in (
            (403, {"detail": "missing scope"}), (404, {}), (0, {"detail": "transport"}),
            (200, {}), (200, {"output": {"id": "other", "category": "evidence"}}),
        ):
            with self.subTest(answer):
                client = self.live(answering(answer))
                receipt = self.one(client)
                self.assertEqual(receipt["state"], "refused")
                self.assertIn("cannot be read", receipt["reason"])

    def live(self, http):
        return DG.LiveClient(
            base_url="https://example.invalid", tenant="kata",
            auth_url="https://example.invalid/token", client_id=DG.APPROVER_CLIENT_ID,
            username=DG.APPROVER_USERNAME, secret_reader=lambda field: "x", http=http,
        )

    def test_a_cut_off_answer_or_edge_timeout_is_read_back(self) -> None:
        """Through the real transport: only the socket layer is replaced."""

        class Reply:
            def __init__(self, status, payload=b"{}", error=None):
                self.status, self.payload, self.error = status, payload, error

            def __enter__(self):
                return self

            def __exit__(self, *exc):
                return False

            def read(self, *_size):
                if self.error:
                    raise self.error
                return self.payload

            def close(self):
                pass

        def http_error(code):
            return urllib.error.HTTPError("https://example.invalid", code, "x", {}, io.BytesIO(b"<html>"))

        cut = http.client.IncompleteRead(b'{"out')
        answers = {
            "cut-off body": lambda: Reply(200, error=cut),
            "dropped": lambda: http.client.RemoteDisconnected("closed"),
            "bad status line": lambda: http.client.BadStatusLine("x"),
            "not JSON": lambda: Reply(200, b"\xff<html>"),
            "JSON null": lambda: Reply(200, b"null"),
            **{f"HTTP {code}": (lambda code=code: http_error(code))
               for code in (408, 500, 502, 503, 504, 520, 521, 522, 523, 524)},
        }
        for name, answer in answers.items():
            for lands in (True, False):
                with self.subTest(name, lands=lands):
                    gate = dict(FakeClient().gates["g1"])
                    posts = []

                    def urlopen(request, timeout=30):
                        if request.full_url.endswith("/token"):
                            return Reply(200, b'{"access_token": "T", "expires_in": 300}')
                        sent = json.loads(request.data)["input"]
                        if "approvals.list" in request.full_url:
                            return Reply(200, json.dumps({"output": {"items": [gate]}}).encode())
                        if "documents.get" in request.full_url:
                            return Reply(200, b'{"output": {"id": "new-1", "category": "evidence"}}')
                        posts.append(sent)
                        if lands:
                            gate.update(status="approved", decisions=[{
                                "approver_id": DG.APPROVER_USER_ID, "decision": "approve",
                                "note": sent["note"], "decided_by_kind": "rule"}])
                        reply = answer()
                        if isinstance(reply, Exception):
                            raise reply
                        return reply

                    with mock.patch("urllib.request.urlopen", urlopen):
                        receipt = self.one(self.live(DG._http))
                    self.assertEqual(receipt["state"], "approved" if lands else "unknown", receipt)
                    self.assertEqual(len(posts), 1)

    def test_only_kind_rule_counts_as_recorded_correctly(self) -> None:
        for kind in ("human", "agent", "triage_agent"):
            with self.subTest(kind):
                class Server(FakeClient):
                    def decide(self, *args, **kwargs):
                        super().decide(*args, **kwargs)
                        return 200, {"status": "approved", "decided_by_kind": kind}

                receipt = self.one(Server())
                self.assertEqual((receipt["state"], receipt["recorded_as"]), ("misrecorded", kind))

    def test_the_read_back_matches_this_decision_not_an_older_one(self) -> None:
        def server(**difference):
            class Server(FakeClient):
                def decide(self, approval_id, decision, note, delegation_ref=None):
                    super().decide(approval_id, decision, note, delegation_ref)
                    self.gates[approval_id].update(status="approved", decisions=[{
                        "approver_id": DG.APPROVER_USER_ID, "decision": decision, "note": note,
                        "decided_by_kind": "rule", **difference}])
                    return 0, {"detail": "transport: timed out"}

            return Server()

        self.assertEqual(self.one(server())["state"], "approved")
        for difference in ({"note": "an earlier note"}, {"decision": "reject"},
                           {"approver_id": "someone-else"}):
            with self.subTest(difference):
                self.assertEqual(self.one(server(**difference))["state"], "unknown")

    def test_a_failed_read_back_is_unknown(self) -> None:
        class Server(FakeClient):
            def list_approvals(self):
                if self.calls:
                    raise DG.Refusal("approvals.list answered 502")
                return super().list_approvals()

            def decide(self, *args, **kwargs):
                super().decide(*args, **kwargs)
                return 0, {"detail": "transport: timed out"}

        receipt = self.one(Server())
        self.assertEqual(receipt["state"], "unknown")
        self.assertIn("read-back failed", receipt["reason"])

    def pages(self, second):
        def http(method, url, *, token=None, body=None, form=None, tenant=None, timeout=30):
            if form is not None:
                return 200, {"access_token": "fixture-token", "expires_in": 300}
            if body["input"].get("cursor") == "2":
                return second
            return 200, {"output": {"items": [{"id": "a"}], "next_cursor": "2"}}

        return self.live(http)

    def test_the_gate_list_includes_later_pages(self) -> None:
        client = self.pages((200, {"output": {"items": [{"id": "b"}]}}))
        self.assertEqual(sorted(client.list_approvals()), ["a", "b"])

    def test_an_unreadable_page_fails_the_whole_list(self) -> None:
        for second in ((502, {}), (0, {}), (200, {"output": {}})):
            with self.subTest(second), self.assertRaises(DG.Refusal):
                self.pages(second).list_approvals()

    def test_a_batch_with_a_failure_exits_non_zero(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            ids, out = pathlib.Path(tmp) / "ids.txt", pathlib.Path(tmp) / "out.json"
            args = ["--only-file", str(ids), "--delegation-ref", REF, "--out", str(out)]
            for listed, code in (("g1\n", 0), ("g1\ng-self\n", 1)):
                with self.subTest(listed), redirect_stdout(io.StringIO()), \
                        redirect_stderr(io.StringIO()), \
                        mock.patch.object(DG, "LiveClient", lambda **kwargs: FakeClient()):
                    ids.write_text(listed, encoding="utf-8")
                    self.assertEqual(DG.main(args), code)
                    self.assertEqual(len(json.loads(out.read_text())["items"]), 1)

    def test_the_receipt_exists_before_the_post(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "decision.json"
            seen = []

            class Crashing(FakeClient):
                tenant = "kata"

                def decide(self, *args, **kwargs):
                    seen.append(json.loads(out.read_text(encoding="utf-8")))
                    raise KeyboardInterrupt

            with self.assertRaises(KeyboardInterrupt):
                self.run_cli(lambda **kwargs: Crashing(), out)
            self.assertEqual([(r["approval_id"], r["state"]) for r in seen], [("g1", "unknown")])
            self.assertEqual(json.loads(out.read_text(encoding="utf-8"))["state"], "unknown")

    def test_a_batch_note_says_an_ai_agent_decided(self) -> None:
        client = FakeClient()
        DG.decide_batch(client, ENTRIES[:1], note="batch note", delegation_ref=REF)
        self.assertEqual([c["note"] for c in client.calls], [f"{DG.AGENT_NOTE} batch note"])

    def test_kata_closures_need_a_person_other_than_the_approver(self) -> None:
        driver = load_kata("driver")
        kata = driver.kata

        def gate(name, **over):
            decision = {"approver_id": "owner-id", "approver": "Owner", "decision": "approve",
                        "decided_by_kind": "human", **over}
            return {"id": "g", "gate": name, "status": "approved", "decisions": [decision]}

        wrong = (
            {"approver_id": DG.APPROVER_USER_ID, "approver": "A display name"},
            {"approver": DG.APPROVER_USERNAME},
            {"approver_id": None},
            {"decided_by_kind": "rule"},
            {"decided_by_kind": "agent"},
            {"decision": "reject"},
        )

        def check(row):
            with mock.patch.object(kata, "approvals", lambda *a, **k: [row]), \
                    redirect_stdout(io.StringIO()):
                return kata.require_approved("g")

        for name in kata.OWNER_ONLY_GATES:
            self.assertEqual(check(gate(name))["id"], "g")
            for over in wrong:
                with self.subTest(name, **over), self.assertRaises(kata.NeedsDecision):
                    check(gate(name, **over))
            with self.assertRaises(kata.NeedsDecision):
                check({**gate(name), "decisions": []})
        # Other gates keep the rule that someone else approved them.
        self.assertEqual(check(gate("charter", decided_by_kind="rule"))["id"], "g")

    def test_kata_driver_checks_who_approved_every_closing_act(self) -> None:
        """An already approved gate gets the same check as a pending one, before the act."""
        driver = load_kata("driver")
        kata = driver.kata
        approver = {"approver_id": DG.APPROVER_USER_ID, "approver": DG.APPROVER_USERNAME,
                    "decision": "approve", "decided_by_kind": "human"}
        target = f"tranche/{driver.TRANCHES[3]}/review"
        rows = [{"id": "g", "gate": "tranches.review", "status": "approved", "target": target,
                 "decisions": [approver]}]
        state = {"delegation_doc": "d", "boundary_baseline": "b",
                 "projects": {"PLATFORM": {"registers": {"risk": "r"}, "contract": "c"}}}
        with mock.patch.object(kata, "approvals", lambda status=None, project_id=None: [
                r for r in rows if status in (None, r["status"])]), \
                mock.patch.object(kata, "act", side_effect=AssertionError("the driver acted")), \
                mock.patch.object(driver, "load_state", lambda: state), \
                mock.patch.object(driver, "_tranches", lambda: {3: {"state": "authorised"}}), \
                mock.patch.object(driver.bodies, "tranche_review", lambda ctx: ""), \
                mock.patch.object(driver, "ensure_tranche_doc", lambda *a: {"id": "doc"}):
            with self.assertRaisesRegex(kata.NeedsDecision, "not by a person other than"):
                driver.stage_tranche_review(3)
        # The project stage needs a full live project to run, so its two closing acts are checked
        # in the source: an approved gate's id is never used without `require_approved`.
        source = (EVID / "driver.py").read_text(encoding="utf-8")
        for picked in ("approved_closure[0])\n            kata.require_approved(",
                       'approved_cg[0])["id"]\n            kata.require_approved('):
            self.assertEqual(source.count(picked), 1, picked)

    CLI = {
        "--approval-id": "g1", "--gate": "documents.publish", "--target": "document/new-1",
        "--note": "publish the kata document", "--delegation-ref": REF, "--tenant": "kata",
    }

    def run_cli(self, client_class, out, drop=None, extra=()):
        args = {**self.CLI, "--out": str(out)}
        args.pop(drop, None)
        with mock.patch.object(DG, "LiveClient", client_class), redirect_stdout(io.StringIO()):
            return DG.main([part for pair in args.items() for part in pair] + list(extra))

    def run_wire(self, wire, out, change=None, drop=None):
        """`main` in the one-shot mode over `wire`: the exit code, the receipt and the output."""
        args = {**self.CLI, "--out": str(out), "--ssh-key": "unused", "--ssh-host": "host.invalid",
                **(change or {})}
        args.pop(drop, None)
        printed = io.StringIO()
        out.unlink(missing_ok=True)
        with wire.connected(), redirect_stdout(printed), redirect_stderr(printed):
            code = DG.main([part for pair in args.items() for part in pair])
        text = out.read_text(encoding="utf-8")
        for word in CREDENTIAL_WORDS:
            self.assertNotIn(word, text)
            self.assertNotIn(word, printed.getvalue())
        return code, json.loads(text)

    def check_one_shot_post(self, out) -> None:
        """One decidable gate: read first, then posted once with the delegation and the tenant."""
        wire = Wire()
        code, receipt = self.run_wire(wire, out)
        self.assertEqual(code, 0)
        self.assertEqual(
            [r["url"].rsplit("/", 2)[-2] for r in wire.requests[1:]],
            ["approvals.list", "documents.get", "approvals.decide"],
        )
        self.assertEqual([r["method"] for r in wire.requests], ["POST"] * 4)
        for request in wire.requests[1:]:
            self.assertEqual(request["headers"]["x-active-tenant"], "kata")
            self.assertEqual(request["headers"]["authorization"], f"Bearer {Wire.TOKEN}")
        note = f"{DG.AGENT_NOTE} publish the kata document"
        self.assertEqual(wire.decisions[0]["body"], {"input": {
            "approval_id": "g1", "decision": "approve", "note": note, "delegation_ref": REF}})
        self.assertIn("an AI agent", receipt["decided_by"])
        self.assertEqual(
            {k: receipt[k] for k in ("tenant", "approval_id", "decision", "http_status",
                                     "recorded_as", "state")},
            {"tenant": "kata", "approval_id": "g1", "decision": "approve", "http_status": 200,
             "recorded_as": "rule", "state": "approved"},
        )

    def check_one_shot_refusals(self, out) -> None:
        """What the gate or its document says refuses the decision, and nothing is posted."""
        changes = {
            "own request": ({"requested_by": DG.APPROVER_USER_ID}, "requester == approver"),
            "no requester": ({"requested_by": None}, "no recorded requester"),
            "other gate name": ({"gate": "charter"}, "'charter' is not one of"),
            "other kind": ({"kind": "action"}, "is not a publish kind"),
            "other target": ({"target": "document/other"}, "is not 'document/new-1'"),
            "not pending": ({"status": "escalated"}, "is not pending"),
            "already decided": ({"status": "approved"}, "already approved"),
            **{name: ({"gate": name}, "the owner decides every closure personally")
               for name in ("closure", "projects.close", "tranches.review")},
        }
        for name, (change, reason) in changes.items():
            with self.subTest(name):
                wire = Wire()
                wire.gates["g1"].update(change)
                code, receipt = self.run_wire(wire, out)
                self.assertEqual((code, receipt["state"]), (1, "refused"))
                self.assertIn(reason, receipt["reason"])
                self.assertEqual(len(wire.sent("approvals.list")), 1)
                self.assertEqual(wire.decisions, [])
        for name, document, reason in (
            ("decision document", (200, {"output": {"id": "new-1", "category": "decision"}}),
             "the document is a decision"),
            ("unreadable document", (403, {"detail": "missing scope"}), "cannot be read"),
        ):
            with self.subTest(name):
                wire = Wire(document=document)
                code, receipt = self.run_wire(wire, out)
                self.assertEqual((code, receipt["state"]), (1, "refused"))
                self.assertIn(reason, receipt["reason"])
                self.assertEqual(len(wire.sent("documents.get")), 1)
                self.assertEqual(wire.decisions, [])
        # Asked for by name, a closure is refused before anything is sent.
        for gate in ("closure", "projects.close", "tranches.review"):
            with self.subTest(asked=gate):
                wire = Wire()
                with self.assertRaisesRegex(DG.Refusal, "the owner decides every closure"):
                    self.run_wire(wire, out, change={"--gate": gate})
                self.assertEqual(wire.requests, [])
        wire = Wire()
        with self.assertRaisesRegex(DG.Refusal, "--delegation-ref is required"):
            self.run_wire(wire, out, drop="--delegation-ref")
        self.assertEqual(wire.requests, [])

    def check_one_shot_answers(self, out) -> None:
        """Any answer but a recorded approval exits non-zero, after one post and no second."""
        for answer, state, recorded in (
            ((409, {"detail": "conflict"}), "refused", None),
            ((403, {"code": "human_only_gate"}), "needs_human", None),
            ((200, {"output": {"status": "pending", "decided_by_kind": "rule"}}), "pending", "rule"),
            ((200, {"output": {"status": "approved", "decided_by_kind": "human"}}),
             "misrecorded", "human"),
            ((0, {}), "unknown", None),
        ):
            with self.subTest(answer=state):
                wire = Wire(answer=answer)
                code, receipt = self.run_wire(wire, out)
                self.assertEqual((code, receipt["state"]), (1, state))
                self.assertEqual(receipt["http_status"], answer[0])
                self.assertEqual(receipt.get("recorded_as"), recorded)
                self.assertEqual(len(wire.decisions), 1)

    def test_main_single_gate_cli_writes_decision_receipt(self) -> None:
        """@verify=KRDUR.1 — a one-shot decide checks the gate, and its exit code tells the truth."""
        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "decision.json"
            self.check_one_shot_post(out)
            self.check_one_shot_refusals(out)
            self.check_one_shot_answers(out)

        created = []

        class FakeLive(FakeClient):
            answer = None

            def __init__(self, **kwargs):
                super().__init__()
                self.tenant = kwargs["tenant"]
                created.append(self)

            def decide(self, *args, **kwargs):
                normal = super().decide(*args, **kwargs)
                return self.answer or normal

        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "decision.json"
            self.assertEqual(self.run_cli(FakeLive, out), 0)
            receipt = json.loads(out.read_text(encoding="utf-8"))
            self.assertEqual(receipt["schema"], "decision/v1")
            self.assertEqual(receipt["tenant"], "kata")
            self.assertEqual(receipt["delegation_ref"], REF)
            self.assertEqual((receipt["state"], receipt["recorded_as"]), ("approved", "rule"))
            self.assertEqual(receipt["note"], f"{DG.AGENT_NOTE} publish the kata document")
            self.assertEqual(created[0].calls[0]["note"], receipt["note"])
            DG._no_credential_in_receipt(receipt)

            for answer, state in (
                ((409, {"detail": "conflict"}), "refused"),
                ((403, {"code": "human_only_gate"}), "needs_human"),
                ((0, {"detail": "transport: timed out"}), "unknown"),
                ((200, {"status": "pending", "decided_by_kind": "rule"}), "pending"),
                ((200, {"status": "approved", "decided_by_kind": "human"}), "misrecorded"),
            ):
                with self.subTest(state):
                    client = type("Answering", (FakeLive,), {"answer": answer})
                    self.assertEqual(self.run_cli(client, out), 1)
                    self.assertEqual(json.loads(out.read_text(encoding="utf-8"))["state"], state)

            created.clear()
            for flag in ("--gate", "--target", "--note", "--delegation-ref", "--tenant", "--out"):
                with self.subTest(missing=flag), self.assertRaises(DG.Refusal):
                    self.run_cli(FakeLive, out, drop=flag)
            for extra in (["--dry-run"], ["--resume", "x"], ["--limit", "1"], ["--receipt", "x"]):
                with self.subTest(extra=extra), self.assertRaises(DG.Refusal):
                    self.run_cli(FakeLive, out, extra=extra)
            self.assertEqual(created, [], "a refused run must not build a live client")

    def test_kata_driver_without_a_stage_runs_nothing(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            marker = pathlib.Path(tmp) / "ssh-called"
            ssh = pathlib.Path(tmp) / "ssh"
            ssh.write_text(f"#!/bin/sh\n: > '{marker}'\nexit 1\n", encoding="utf-8")
            ssh.chmod(0o755)
            env = dict(
                os.environ,
                PATH=f"{tmp}{os.pathsep}{os.environ.get('PATH', '')}",
                CONVEYOR_HOST="host.invalid",
                CONVEYOR_SSH_KEY="unused",
                KATA_WORK_DIR=tmp,
                KATA_STATE=str(EVID / "state.json"),
            )
            proc = subprocess.run(
                [sys.executable, "-I", "-B", str(EVID / "driver.py")],
                capture_output=True,
                text=True,
                env=env,
            )
            self.assertEqual(proc.returncode, 2, proc.stdout + proc.stderr)
            self.assertIn("Stages (argv[1], required", proc.stderr)
            self.assertFalse(marker.exists(), "the driver contacted the operator path")

    def check_batch_modes(self) -> None:
        """Dry-run, resume, limit and a live approve, and the fields of their receipt."""
        fields = {"schema", "generated_at", "dry_run", "decision", "decided_by", "delegation_ref",
                  "population", "items", "skipped", "failed", "aborted", "posting"}
        done = {e["approval_id"] for e in ENTRIES}
        for name, options, items, posts in (
            ("dry-run", {"dry_run": True}, [("g1", "planned")], []),
            ("resume", {"delegation_ref": REF, "resume": done}, [], []),
            ("limit", {"delegation_ref": REF, "limit": 1}, [("g1", "approved")], ["g1"]),
            ("live", {"delegation_ref": REF}, [("g1", "approved")], ["g1"]),
        ):
            with self.subTest(name):
                client = FakeClient()
                receipt = DG.decide_batch(client, ENTRIES, **options)
                self.assertEqual(set(receipt), fields)
                self.assertEqual(receipt["schema"], "decisions/v1")
                self.assertEqual(receipt["population"], 4)
                self.assertIsNone(receipt["aborted"])
                self.assertEqual([(i["approval_id"], i["state"]) for i in receipt["items"]], items)
                self.assertEqual([c["approval_id"] for c in client.calls], posts)
                self.assertEqual(len(receipt["skipped"]), {"resume": 4, "limit": 0}.get(name, 1))
                self.assertEqual(len(receipt["failed"]), {"resume": 0, "limit": 0}.get(name, 2))
                for word in CREDENTIAL_WORDS:
                    self.assertNotIn(word, json.dumps(receipt))
        live = receipt["items"][0]
        self.assertEqual(
            {k: live[k] for k in ("source_id", "document_id", "target", "decision", "approver",
                                  "requested_by", "http_status", "recorded_as")},
            {"source_id": "d1", "document_id": "new-1", "target": "document/new-1",
             "decision": "approve", "approver": DG.APPROVER_USERNAME,
             "requested_by": "service-actor", "http_status": 200, "recorded_as": "rule"},
        )

    def check_batch_over_the_wire(self) -> None:
        """The real client posts one decision at a time and stops at a wrong or unknown one."""
        rule = (200, {"output": {"status": "approved", "decided_by_kind": "rule"}})
        human = (200, {"output": {"status": "approved", "decided_by_kind": "human"}})
        for answers, state, posts in (
            ([rule], None, 5),
            ([rule, human], "misrecorded", 2),
            ([rule, (0, {})], "unknown", 2),
        ):
            with self.subTest(state=state):
                wire = self.many(Wire(answers=answers))
                with wire.connected():
                    client = self.live(DG._http)
                    receipt = DG.decide_batch(client, self.MANY, delegation_ref=REF, workers=3)
                self.assertEqual((len(wire.decisions), wire.most_at_once), (posts, 1))
                self.assertEqual([f["state"] for f in receipt["failed"]], [state] if state else [])
                self.assertEqual(len(receipt["skipped"]), 5 - posts)
                if state:
                    self.assertIn(state, receipt["aborted"])
                else:
                    self.assertIsNone(receipt["aborted"])
                for request in [*wire.sent("approvals.list"), *wire.decisions]:
                    self.assertEqual(request["headers"]["x-active-tenant"], "kata")
                self.assertTrue(wire.sent("approvals.list"))
                for word in CREDENTIAL_WORDS:
                    self.assertNotIn(word, json.dumps(receipt))

    def check_mint_keeps_the_credentials(self) -> None:
        """The mint returns a token and a lifetime; a refused mint names neither secret."""
        secrets = {DG.PW_FIELD: Wire.PASSWORD, DG.SECRET_FIELD: Wire.CLIENT_SECRET}
        printed = io.StringIO()
        with redirect_stdout(printed), redirect_stderr(printed):
            minted = DG.mint_user_token(secrets.get, http=lambda *a, **k: (
                200, {"access_token": Wire.TOKEN, "refresh_token": "fixture-refresh-value",
                      "expires_in": 60}))
            self.assertEqual(minted, (Wire.TOKEN, 60.0))
            with self.assertRaises(DG.Refusal) as refused:
                DG.mint_user_token(secrets.get, http=lambda *a, **k: (401, {"detail": k["form"]}))
        for word in CREDENTIAL_WORDS:
            self.assertNotIn(word, str(refused.exception))
            self.assertNotIn(word, printed.getvalue())

    def test_live_client_tenant_header_and_helpers(self) -> None:
        """@verify=KRDUR.2 — the configured tenant and delegation_ref ride each request."""
        self.check_batch_modes()
        self.check_batch_over_the_wire()
        self.check_mint_keeps_the_credentials()
        calls = []

        def fake_http(
            method, url, *, token=None, body=None, form=None, tenant=None, timeout=30
        ):
            calls.append(
                {
                    "method": method,
                    "url": url,
                    "token": token,
                    "body": body,
                    "form": dict(form or {}),
                    "tenant": tenant,
                }
            )
            if form is not None:
                return 200, {"access_token": "fixture-token", "expires_in": 300}
            return 200, {
                "output": {
                    "items": [],
                    "id": "g1",
                    "status": "approved",
                    "decided_by_label": DG.APPROVER_USERNAME,
                    "decided_by_kind": "rule",
                }
            }

        live = DG.LiveClient(
            base_url="https://example.invalid",
            tenant="kata",
            auth_url="https://example.invalid/token",
            client_id=DG.APPROVER_CLIENT_ID,
            username=DG.APPROVER_USERNAME,
            secret_reader=lambda field: "fixture-secret-" + field,
            http=fake_http,
        )
        status, body = live.decide("g1", "approve", "note", delegation_ref="doc-1")
        self.assertEqual(status, 200)
        self.assertEqual(body["status"], "approved")
        call = calls[-1]
        self.assertEqual(call["tenant"], "kata")
        self.assertEqual(call["token"], "fixture-token")
        self.assertEqual(
            call["body"]["input"],
            {
                "approval_id": "g1",
                "decision": "approve",
                "note": "note",
                "delegation_ref": "doc-1",
            },
        )
        self.assertEqual(calls[0]["form"]["username"], DG.APPROVER_USERNAME)
        self.assertEqual(calls[0]["form"]["client_id"], DG.APPROVER_CLIENT_ID)
        live.list_approvals()
        self.assertIn("approvals.list", calls[-1]["url"])
        self.assertEqual(calls[-1]["tenant"], "kata")
        live.document("new-1")
        self.assertIn("documents.get", calls[-1]["url"])
        self.assertEqual(calls[-1]["tenant"], "kata")

        posted = len(calls)
        with self.assertRaises(DG.Refusal):
            live.decide("g1", "approve", "note")
        self.assertEqual(len(calls), posted, "a decision the server would call human was posted")

    def test_http_sends_active_tenant_header(self) -> None:
        captured = {}

        class FakeResponse:
            status = 200

            def __enter__(self):
                return self

            def __exit__(self, *exc):
                return False

            def read(self):
                return b'{"ok": true}'

        def fake_urlopen(request, timeout=30):
            captured["request"] = request
            return FakeResponse()

        with mock.patch("urllib.request.urlopen", fake_urlopen):
            status, body = DG._http(
                "POST",
                "https://example.invalid/api/actions/approvals.decide/invocations",
                token="fixture-token",
                body={"input": {"approval_id": "g1"}},
                tenant="kata",
            )
        self.assertEqual(status, 200)
        self.assertEqual(body, {"ok": True})
        request = captured["request"]
        headers = {k.lower(): v for k, v in request.header_items()}
        self.assertEqual(headers.get("x-active-tenant"), "kata")
        self.assertEqual(headers.get("authorization"), "Bearer fixture-token")

    def test_kata_evidence_scripts_are_sanitised_and_import(self) -> None:
        """@verify=KRDUR.3 — no host, IP, key path or secret literal; offline import."""
        self.assertTrue(EVID.is_dir(), EVID)
        for name in (
            "README.md",
            "SUMMARY.md",
            "driver.py",
            "bodies.py",
            "kata.py",
            "verify.py",
            "verify_tenant.py",
            "state.json",
            "manifest.json",
        ):
            self.assertTrue((EVID / name).is_file(), name)
        forbidden = [
            re.compile(r"\b100\.\d{1,3}\.\d{1,3}\.\d{1,3}\b"),
            re.compile(r"/Users/[A-Za-z0-9_.-]+"),
            re.compile(r"strato-(server|vps)"),
            re.compile(r"admin@"),
            re.compile(r"\.ssh/"),
            re.compile(r"georgie", re.I),
            re.compile(r"CONVEYOR_APPROVER_PASSWORD\s*="),
            re.compile(r"client_secret\s*="),
        ]
        for path in sorted(EVID.rglob("*")):
            if not path.is_file() or "__pycache__" in path.parts:
                continue
            text = path.read_text(encoding="utf-8")
            for pattern in forbidden:
                self.assertIsNone(
                    pattern.search(text),
                    f"{path.relative_to(ROOT)} matches {pattern.pattern}",
                )
        env = {
            k: v
            for k, v in os.environ.items()
            if k
            not in (
                "CONVEYOR_HOST",
                "CONVEYOR_SSH_KEY",
                "KATA_WORK_DIR",
                "KATA_EVID",
                "KATA_STATE",
                "CONVEYOR_APPROVER_TOOL",
            )
        }
        script = (
            "import importlib.util, pathlib, sys\n"
            "sys.dont_write_bytecode = True\n"
            "base = pathlib.Path(sys.argv[1]).resolve()\n"
            "sys.path.insert(0, str(base))\n"
            "for name in ('bodies', 'kata', 'driver', 'verify', 'verify_tenant'):\n"
            "    spec = importlib.util.spec_from_file_location(name, base / (name + '.py'))\n"
            "    mod = importlib.util.module_from_spec(spec)\n"
            "    spec.loader.exec_module(mod)\n"
            "import kata\n"
            "tool = pathlib.Path(kata.APPROVER_TOOL).resolve()\n"
            "assert tool.name == 'decide-gates.py', tool\n"
            "assert tool.parent.name == 'scripts', tool\n"
            "assert not kata.HOST and not kata.SSH_KEY\n"
            "print('ok')\n"
        )
        proc = subprocess.run(
            [sys.executable, "-I", "-c", script, str(EVID)],
            capture_output=True,
            text=True,
            env=env,
            cwd=str(ROOT),
        )
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertEqual(proc.stdout.strip(), "ok")

    def test_kata_manifest_and_readback_record_measured_counts(self) -> None:
        """@verify=KRDUR.4 — the manifest and read-back carry the measured counts."""
        manifest = json.loads((EVID / "manifest.json").read_text(encoding="utf-8"))
        self.assertEqual(manifest["schema"], "kata-closure-evidence/v1")
        rb = manifest["readback"]
        self.assertEqual(rb["projects"], {"archived": 53, "active": 0, "closed": 0})
        self.assertEqual(rb["tranches"]["closed"], 13)
        self.assertEqual(rb["tranches"]["authorised"], 1)
        self.assertEqual(rb["tranches"]["numbers"]["12"], "closed")
        self.assertEqual(rb["tranches"]["numbers"]["13"], "authorised")
        self.assertEqual(rb["programme_tranche_reviews"], 13)
        self.assertEqual(rb["published_documents_total"], 238)
        self.assertEqual(rb["tranche_review_documents"], 13)
        self.assertEqual(rb["pending_approvals"], 2)
        self.assertEqual(rb["decision_kinds"], {"human": 343, "rule": 13})
        self.assertEqual(rb["approval_status"], {"pending": 2, "approved": 356})
        self.assertEqual(rb["projects_checked"], 12)
        self.assertIs(rb["all_ok"], True)
        tenant_out = (EVID / "readback" / "verify_tenant.out.txt").read_text(
            encoding="utf-8"
        )
        for needle in (
            "projects: archived=53",
            "tranches: authorised=1, closed=13",
            "reviews: 13",
            "decision kinds: human=343, rule=13",
            "approval status: pending=2, approved=356",
            "published docs total: 238",
            "tranche-review docs: 13",
        ):
            self.assertIn(needle, tenant_out)
        verify_out = (EVID / "readback" / "verify.out.txt").read_text(encoding="utf-8")
        self.assertEqual(sum(1 for line in verify_out.splitlines() if line.startswith("OK ")), 12)
        self.assertTrue(verify_out.rstrip().endswith("ALL_OK True"))
        listed = {entry["path"]: entry for entry in manifest["files"]}
        actual = {
            p.relative_to(EVID).as_posix()
            for p in EVID.rglob("*")
            if p.is_file() and p.name != "manifest.json" and "__pycache__" not in p.parts
        }
        self.assertEqual(set(listed), actual)
        for rel, entry in listed.items():
            data = (EVID / rel).read_bytes()
            self.assertEqual(entry["bytes"], len(data), rel)
            self.assertEqual(entry["sha256"], hashlib.sha256(data).hexdigest(), rel)
        self.assertIs(manifest["acts_tree"]["committed"], False)
        self.assertEqual(manifest["acts_tree"]["files"], 2366)

    def test_kata_texts_say_who_decided_and_what_was_outside_the_delegation(self) -> None:
        """@verify=KRDUR.4 — README and SUMMARY each carry both statements."""
        for name, needles in {
            "README.md": (
                "An AI agent made the 338 gate decisions of 2026-12-29",
                "The run went past its written delegation.** It also closed T11 and T12",
            ),
            "SUMMARY.md": (
                "Of the 343 recorded as `human`, the AI agent made 338 in this closure",
                "it also reviewed T11 and T12. The delegation covers neither review.",
            ),
        }.items():
            text = " ".join((EVID / name).read_text(encoding="utf-8").split())
            for needle in needles:
                with self.subTest(file=name, statement=needle):
                    self.assertIn(needle, text)


if __name__ == "__main__":
    unittest.main(verbosity=2)
