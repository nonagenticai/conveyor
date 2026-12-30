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
from contextlib import redirect_stdout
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
            "decided_by_kind": "human",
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
    def test_single_gate_decision_mode(self) -> None:
        client = FakeClient()
        receipt = DG.decide_one(
            client,
            "g1",
            note="publish the kata document",
            delegation_ref="01a2c278-a2b2-7579-a57b-c6030dd7150f",
        )
        self.assertEqual(receipt["schema"], "decision/v1")
        self.assertEqual(receipt["approval_id"], "g1")
        self.assertEqual(receipt["decision"], "approve")
        self.assertEqual(receipt["state"], "approved")
        self.assertEqual(receipt["status"], "approved")
        self.assertEqual(receipt["approver"], DG.APPROVER_USERNAME)
        self.assertEqual(receipt["decided_by_kind"], "human")
        self.assertEqual(
            receipt["delegation_ref"], "01a2c278-a2b2-7579-a57b-c6030dd7150f"
        )
        self.assertEqual(client.calls[0]["note"], "publish the kata document")
        self.assertEqual(
            client.calls[0]["delegation_ref"], "01a2c278-a2b2-7579-a57b-c6030dd7150f"
        )
        DG._no_credential_in_receipt(receipt)

        class RefusingClient(FakeClient):
            def decide(self, approval_id, decision, note, delegation_ref=None):
                self.calls.append({"approval_id": approval_id})
                return 409, {"detail": "approval conflict"}

        bad = DG.decide_one(RefusingClient(), "g1", note="x")
        self.assertEqual(bad["state"], "refused")
        self.assertEqual(bad["http_status"], 409)
        self.assertIn("409", bad["reason"])
        DG._no_credential_in_receipt(bad)
        with self.assertRaises(DG.Refusal):
            DG.decide_one(FakeClient(), "g1", note=" ")
        with self.assertRaises(DG.Refusal):
            DG.decide_one(FakeClient(), "", note="x")

    def test_main_single_gate_cli_writes_decision_receipt(self) -> None:
        """@verify=KRDUR.1 — a one-shot decide takes approval-id, note, delegation-ref and tenant."""
        created = []

        class FakeLive(FakeClient):
            def __init__(self, **kwargs):
                super().__init__()
                self.tenant = kwargs["tenant"]
                self.init_kwargs = kwargs
                created.append(self)

        with tempfile.TemporaryDirectory() as tmp:
            out = pathlib.Path(tmp) / "decision.json"
            with mock.patch.object(
                DG,
                "cluster_secret_reader",
                lambda *a, **k: (lambda field: "fixture-secret-" + field),
            ), mock.patch.object(DG, "LiveClient", FakeLive):
                buf = io.StringIO()
                with redirect_stdout(buf):
                    rc = DG.main(
                        [
                            "--approval-id",
                            "g1",
                            "--note",
                            "publish the kata document",
                            "--delegation-ref",
                            "doc-1",
                            "--tenant",
                            "kata",
                            "--out",
                            str(out),
                        ]
                    )
            self.assertEqual(rc, 0)
            receipt = json.loads(out.read_text(encoding="utf-8"))
            self.assertEqual(receipt["schema"], "decision/v1")
            self.assertEqual(receipt["tenant"], "kata")
            self.assertEqual(receipt["delegation_ref"], "doc-1")
            self.assertEqual(receipt["state"], "approved")
            self.assertEqual(created[0].tenant, "kata")
            self.assertEqual(created[0].calls[0]["delegation_ref"], "doc-1")
            DG._no_credential_in_receipt(receipt)
            with mock.patch.object(
                DG,
                "cluster_secret_reader",
                lambda *a, **k: (lambda field: "fixture-secret-" + field),
            ), mock.patch.object(DG, "LiveClient", FakeLive):
                with self.assertRaises(DG.Refusal):
                    DG.main(["--approval-id", "g1", "--tenant", "kata"])
                with self.assertRaises(DG.Refusal):
                    DG.main(
                        [
                            "--approval-id",
                            "g1",
                            "--note",
                            "x",
                            "--receipt",
                            str(out),
                        ]
                    )

    def test_single_gate_mode_refuses_batch_only_flags(self) -> None:
        def no_client(**kwargs):
            raise AssertionError("a refused one-shot run must not build a live client")

        with mock.patch.object(DG, "LiveClient", no_client):
            for extra in (["--dry-run"], ["--resume", "prior.json"], ["--limit", "1"]):
                with self.subTest(extra=extra), self.assertRaises(DG.Refusal):
                    DG.main(["--approval-id", "g1", "--note", "x", "--tenant", "kata", *extra])

    def test_single_gate_mode_accepts_only_http_200(self) -> None:
        class CreatedClient(FakeClient):
            def decide(self, approval_id, decision, note, delegation_ref=None):
                return 201, {"id": approval_id, "status": "approved"}

        self.assertEqual(DG.decide_one(CreatedClient(), "g1", note="x")["state"], "refused")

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
                    "decided_by_kind": "human",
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

        token = DG.mint_token(
            "",
            "",
            secret_reader=lambda field: "fixture-secret-" + field,
            http=fake_http,
        )
        self.assertEqual(token, "fixture-token")
        status, body = DG.decide_with_token(
            "fixture-token",
            "kata",
            "g1",
            "note",
            delegation_ref="doc-2",
            http=fake_http,
        )
        self.assertEqual(status, 200)
        self.assertEqual(calls[-1]["tenant"], "kata")
        self.assertEqual(calls[-1]["body"]["input"]["delegation_ref"], "doc-2")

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
            "mod = kata._approver_mod()\n"
            "assert hasattr(mod, 'mint_token') and hasattr(mod, 'decide_with_token')\n"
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
