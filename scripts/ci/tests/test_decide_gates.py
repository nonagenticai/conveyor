#!/usr/bin/env python3
"""#2414 — the decision driver's tests.

@verify=P2.2 — the gate is decided by the designated approver (conveyor-approver), never the
requester; the approval id resolves in approvals.list; dry-run and resume are bounded.
"""

from __future__ import annotations

import hashlib
import importlib.util
import io
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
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

    def list_approvals(self):
        return dict(self.gates)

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
            approver_user_id=DG.APPROVER_USER_ID,
            approver_username=DG.APPROVER_USERNAME,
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
            delegation_ref=REF,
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
                    approver_user_id=DG.APPROVER_USER_ID,
                    approver_username=DG.APPROVER_USERNAME,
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
            approver_user_id="another-account",
            approver_username="another-account",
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
                    approver_user_id=DG.APPROVER_USER_ID,
                    approver_username=DG.APPROVER_USERNAME,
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
                    approver_user_id=DG.APPROVER_USER_ID,
                    approver_username=DG.APPROVER_USERNAME,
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
        self.assertIn("approvals.decide", kata.DECISION_ACTIONS)
        for name in ("driver.py", "kata.py"):
            source = (EVID / name).read_text(encoding="utf-8")
            for word in ("--actor-id", "actor=", DG.APPROVER_USER_ID, "decide_human"):
                self.assertNotIn(word, source, name)
        for name in ("README.md", "SUMMARY.md"):
            text = (EVID / name).read_text(encoding="utf-8")
            self.assertIn("There was no independent acceptance", text)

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
            approver_user_id=me,
            approver_username=DG.APPROVER_USERNAME,
            delegation_ref=REF,
        )
        self.assertEqual((batch["items"], batch["failed"][0]["state"]), ([], "pending"))

    CLI = {
        "--approval-id": "g1", "--gate": "documents.publish", "--target": "document/new-1",
        "--note": "publish the kata document", "--delegation-ref": REF, "--tenant": "kata",
    }

    def run_cli(self, client_class, out, drop=None, extra=()):
        args = {**self.CLI, "--out": str(out)}
        args.pop(drop, None)
        with mock.patch.object(DG, "LiveClient", client_class), redirect_stdout(io.StringIO()):
            return DG.main([part for pair in args.items() for part in pair] + list(extra))

    def test_main_single_gate_cli_writes_decision_receipt(self) -> None:
        """@verify=KRDUR.1 — a one-shot decide checks the gate, and its exit code tells the truth."""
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

    def test_live_client_tenant_header_and_helpers(self) -> None:
        """@verify=KRDUR.2 — the configured tenant and delegation_ref ride each request."""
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


if __name__ == "__main__":
    unittest.main(verbosity=2)
