#!/usr/bin/env python3
"""#2997 — the action residual set: every non-PROVEN action claim is owned, never unowned.

The unit's two halves are proven here without a deployment:

  * the read-sweep classifier (`probe_actions`) earns a served read `PROVEN`, a broker-only 403
    the `broker` class and a 404-problem the `fixture` class, and records a declared-but-unserved
    action `MISSING` — the mechanism the live sweep (ACT.P1.1, ACT.P3.1) consumes;
  * `scripts/claims/action-residuals.py` owns every other non-PROVEN action row with a class, a
    reason, an owner and a review date, and refuses an unowned, unclassified or PROVEN residual
    (ACT.P1.2, ACT.P3.2, ACT.P4.1);
  * the write/residual summary carries an owner for each residual and refuses one without
    (ACT.P4.2), and the scratch-tenant guard proves a destructive round trip offline (ACT.P2.1).

The live legs — probing the deployed build serving HEAD, re-probing fixture rows with discovery
and the scratch-tenant round trip on the real tenant — are deployment-gated and are named in the
DoD evidence rows, not silently green here.
"""

from __future__ import annotations

import json
import pathlib
import subprocess
import sys
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ROOT = pathlib.Path(__file__).resolve().parents[3]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
BINDINGS = ROOT / "scripts" / "claims" / "write-bindings.json"
RESIDUALS = ROOT / "scripts" / "claims" / "action-residuals.json"


def run(*command: str) -> subprocess.CompletedProcess:
    return subprocess.run(command, cwd=ROOT, capture_output=True, text=True)


def load_verify_claims():
    import importlib.util

    spec = importlib.util.spec_from_file_location("verify_claims", ROOT / "scripts" / "verify-claims.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def schema_envelope(output_schema: dict) -> dict:
    """The served 200 envelope: `{"output": <schema>}` (the route wraps the action value)."""
    return {"type": "object", "properties": {"output": output_schema}}


class FakeApi(BaseHTTPRequestHandler):
    """A tiny stand-in for the actions manifest and the invocation route.

    `demo.ping` answers a conforming 2xx; `demo.broker` a broker-only 403; `demo.missing` a
    404 problem; `demo.declared` is carried by no manifest (a declared-but-unserved action).
    """

    manifest = {
        "generated_at": "2026-12-13T00:00:00Z",
        "actions": [
            {"name": "demo.ping", "effect": "read"},
            {"name": "demo.broker", "effect": "read"},
            {"name": "demo.missing", "effect": "read"},
            {"name": "demo.write", "effect": "write"},
        ],
    }
    spec = {
        "paths": {
            f"/api/actions/{name}/invocations": {
                "post": {
                    "requestBody": {"content": {"application/json": {"schema": {
                        "type": "object",
                        "properties": {"input": {"type": "object", "properties": {}}},
                    }}}},
                    "responses": {"200": {"content": {"application/json": {"schema": schema_envelope(
                        {"type": "object", "properties": {"ok": {"type": "boolean"}}, "required": ["ok"]}
                    )}}}},
                }
            }
            for name in ("demo.ping", "demo.broker", "demo.missing", "demo.write")
        }
    }

    def log_message(self, *args):  # silence the test server
        pass

    def _send(self, status: int, document: dict) -> None:
        body = json.dumps(document).encode()
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):  # noqa: N802 (stdlib handler name)
        if self.path == "/api/actions":
            self._send(200, self.manifest)
        else:
            self._send(404, {"type": "about:blank", "status": 404})

    def do_POST(self):  # noqa: N802
        length = int(self.headers.get("Content-Length", "0"))
        if length:
            self.rfile.read(length)
        if self.path == "/api/actions/demo.ping/invocations":
            self._send(200, {"output": {"ok": True}, "request_id": "req-1", "duration_ms": 1})
        elif self.path == "/api/actions/demo.broker/invocations":
            self._send(403, {"type": "internal_action", "title": "broker only", "status": 403})
        elif self.path == "/api/actions/demo.missing/invocations":
            self._send(404, {"type": "about:blank", "title": "not found", "detail": "no such row", "status": 404})
        else:
            self._send(404, {"type": "about:blank", "status": 404})


class FakeServer:
    def __enter__(self):
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), FakeApi)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.base = f"http://127.0.0.1:{self.server.server_address[1]}"
        return self

    def __exit__(self, *exc):
        self.server.shutdown()
        self.server.server_close()


def demo_ledger() -> dict:
    def row(name: str) -> dict:
        return {
            "id": f"action:{name}", "kind": "action", "subject": name,
            "verdict": "UNPROVEN", "reason": "no probe", "evidence": {"detail": {}},
            "remediation_issue": "#2997",
        }

    rows = [row(n) for n in ("demo.ping", "demo.broker", "demo.missing", "demo.declared")]
    proven_write = row("demo.write")
    proven_write.update({
        "verdict": "PROVEN",
        "reason": "the bound test write_cases passed at deadbeef (run 42)",
        "verified_by": "github-actions ci-public.yml #42",
        "evidence": {"probe_id": "write-run", "detail": {"target": "tests::write_cases"}},
        "remediation_issue": None,
    })
    rows.append(proven_write)
    operator = row("demo.ping")
    operator.update({
        "id": "action:demo.operator", "subject": "demo.operator", "verdict": "PROVEN",
        "reason": "operator invocation exited 0",
        "verified_by": "verify-claims --claims-intake reads on claims-scratch (operator transport)",
        "evidence": {"probe_id": "read-proof",
                     "detail": {"transport": "operator", "conforms": True}},
        "remediation_issue": None,
    })
    rows.append(operator)
    return {"rows": rows}


class ReadSweep(unittest.TestCase):
    """ACT.P1.1 / ACT.P3.1 / ACT.P3.2 — the classifier the live sweep consumes."""

    def probe(self, ledger=None):
        module = load_verify_claims()
        ledger = ledger if ledger is not None else demo_ledger()
        with FakeServer() as server:
            failures = module.probe_actions(
                ledger, "test-token", server.base, None, None,
                workers=2, spec_document=FakeApi.spec,
            )
        return module, failures, ledger

    # @verify=ACT.P1.1
    def test_a_served_read_is_proven_and_a_declared_row_is_missing(self) -> None:
        module, failures, ledger = self.probe()
        by = {r["subject"]: r for r in ledger["rows"]}
        self.assertEqual(by["demo.ping"]["verdict"], "PROVEN")
        self.assertIs(by["demo.ping"]["evidence"]["detail"]["conforms"], True)
        self.assertTrue(by["demo.ping"]["evidence"]["receipt"]["command"])
        # A row that becomes PROVEN clears its old remediation pointer.
        self.assertIsNone(by["demo.ping"]["remediation_issue"])
        self.assertEqual(by["demo.declared"]["verdict"], "MISSING")
        self.assertIn("deployed manifest does not serve", by["demo.declared"]["reason"])
        # The read sweep must not overwrite a write action's bound-test proof.
        self.assertEqual(by["demo.write"]["verdict"], "PROVEN")
        self.assertEqual(by["demo.write"]["verified_by"], "github-actions ci-public.yml #42")
        self.assertEqual(by["demo.write"]["evidence"]["probe_id"], "write-run")
        # An operator-transport receipt is not an HTTP sweep row either: its proof is kept.
        self.assertEqual(by["demo.operator"]["verdict"], "PROVEN")
        self.assertEqual(by["demo.operator"]["evidence"]["detail"]["transport"], "operator")
        self.assertEqual(failures, 0)

    # @verify=ACT.P3.1
    def test_a_404_problem_is_the_fixture_class_not_a_false_claim(self) -> None:
        module, _failures, ledger = self.probe()
        row = next(r for r in ledger["rows"] if r["subject"] == "demo.missing")
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("input fixture absent (resource not found)", row["reason"])

    # @verify=ACT.P3.2
    def test_a_broker_only_403_is_classed_broker(self) -> None:
        _module, _failures, ledger = self.probe()
        row = next(r for r in ledger["rows"] if r["subject"] == "demo.broker")
        self.assertEqual(row["verdict"], "UNPROVEN")
        self.assertIn("broker-only internal action", row["reason"])


class ResidualSet(unittest.TestCase):
    """ACT.P1.2 / ACT.P3.2 / ACT.P4.1 — the owned residual set on the committed record."""

    def test_the_record_is_loadable(self) -> None:
        self.assertTrue(LEDGER.exists())
        self.assertTrue(RESIDUALS.exists())

    # @verify=ACT.P1.2
    def test_the_intake_class_is_owned(self) -> None:
        result = run(sys.executable, "-I", "scripts/claims/action-residuals.py", "--class", "intake", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        document = json.loads(RESIDUALS.read_text(encoding="utf-8"))
        intake = {n: e for n, e in document["residuals"].items() if e["class"] in ("intake", "missing")}
        self.assertTrue(document["residuals"], "no residual is named")
        # After the live sweep the intake/missing class is empty: every deployed action was
        # probed. If a future deploy lag re-introduces one, it must name the deploy lag.
        for name, entry in intake.items():
            # The reason names the serving build or the landed-branch: the deploy lag is recorded.
            self.assertTrue(
                any(token in entry["reason"] for token in
                    ("manifest", "landed", "declares it", "intake sweep", "deployed")),
                f"{name}: the deploy lag is not recorded: {entry['reason']!r}",
            )

    # @verify=ACT.P3.2
    def test_the_broker_class_is_owned(self) -> None:
        result = run(sys.executable, "-I", "scripts/claims/action-residuals.py", "--class", "broker", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        document = json.loads(RESIDUALS.read_text(encoding="utf-8"))
        broker = {n: e for n, e in document["residuals"].items() if e["class"] == "broker"}
        self.assertTrue(broker, "no broker residual is named")
        for entry in broker.values():
            self.assertTrue(entry["owner"])
            self.assertTrue(entry["review_at"])

    # @verify=ACT.P4.1
    def test_the_residual_check_is_exact_and_remediation_is_stamped(self) -> None:
        result = run(sys.executable, "-I", "scripts/claims/action-residuals.py", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        ledger = json.loads(LEDGER.read_text(encoding="utf-8"))
        actions = [r for r in ledger["rows"] if r["kind"] == "action"]
        honest = [r for r in actions if r["verdict"] == "HONEST-EMPTY"]
        self.assertEqual(len(honest), 2, "the typed-503 set changed")
        for row in honest:
            self.assertIn("not configured (503", row["reason"])
        for row in actions:
            if row["verdict"] in ("UNPROVEN", "MISSING"):
                self.assertEqual(row["remediation_issue"], "#2997", row["id"])
            elif row["verdict"] == "HONEST-EMPTY":
                # #3043: an honestly-empty row is not a residual target, but every non-PROVEN row
                # names an open owning unit; the remediation link carries that owner.
                self.assertTrue(
                    str(row.get("remediation_issue") or "").startswith("#"),
                    row["id"],
                )
            else:
                # A proven row is not a residual target; the stamp never names this unit on it
                # (a historical remediation for an old FALSE is left untouched).
                self.assertNotEqual(row["remediation_issue"], "#2997", row["id"])


class WriteResidual(unittest.TestCase):
    """ACT.P2.1 / ACT.P2.2 / ACT.P4.2 — the write residual is owned; the scratch guard holds."""

    # @verify=ACT.P2.1
    def test_the_scratch_tenant_guard_and_round_trip(self) -> None:
        result = run(sys.executable, "-I", "scripts/claims/scratch-probes.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)

    # @verify=ACT.P2.2
    def test_a_write_residual_is_bound_or_owned(self) -> None:
        result = run(
            sys.executable, "-I", "scripts/verify-claims.py", "--writes",
            "--bindings", "scripts/claims/write-bindings.json",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("unbound 0", result.stdout)

    # @verify=ACT.P4.2
    def test_the_residual_summary_is_owned_and_never_proven(self) -> None:
        result = run(
            sys.executable, "-I", "scripts/verify-claims.py", "--summary",
            "--bindings", "scripts/claims/write-bindings.json",
        )
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("residual by owner:", result.stdout)
        self.assertIn("residuals reported PROVEN: 0", result.stdout)
        document = json.loads(BINDINGS.read_text(encoding="utf-8"))
        self.assertTrue(document["residuals"])
        for name, entry in document["residuals"].items():
            self.assertTrue(entry.get("owner"), f"{name}: no owner")
            self.assertTrue(entry.get("review_at"), f"{name}: no review date")
        # A residual without an owner is refused, not summarised green.
        broken = json.loads(json.dumps(document))
        first = next(iter(broken["residuals"]))
        del broken["residuals"][first]["owner"]
        with tempfile.TemporaryDirectory() as tmp:
            path = pathlib.Path(tmp) / "bindings.json"
            path.write_text(json.dumps(broken), encoding="utf-8")
            result = run(
                sys.executable, "-I", "scripts/verify-claims.py", "--summary",
                "--bindings", str(path),
            )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(first, result.stderr)
        self.assertIn("owner", result.stderr)


if __name__ == "__main__":
    unittest.main()
