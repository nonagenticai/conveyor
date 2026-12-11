#!/usr/bin/env python3
"""The claim ledger's own tests — the executed half of issue #2071's acceptance.

Every test here runs the command the issue's scenario names, or asserts the recorded evidence the
scenario rests on. The tags are the PR contract's bindings; a tag with no execution would be the
name-only evidence the contract exists to refuse.

    python3 scripts/ci/tests/test_verify_claims.py
"""

from __future__ import annotations

import hashlib
import importlib.util
import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
SCREENS = ROOT / "docs" / "evidence" / "claim-screens" / "screens.json"


def run(*command: str) -> subprocess.CompletedProcess:
    return subprocess.run(list(command), cwd=ROOT, capture_output=True, text=True)


def ledger() -> dict:
    return json.loads(LEDGER.read_text(encoding="utf-8"))


def load_verify_claims():
    spec = importlib.util.spec_from_file_location("verify_claims", ROOT / "scripts" / "verify-claims.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sha256(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


class Claims(unittest.TestCase):
    # @verify=CLAIM.1
    def test_every_source_claim_has_one_row(self) -> None:
        # The observation file is checked; the source set is enumerated at read time, so a merge
        # that adds an action reports it as awaiting intake rather than failing this record.
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("every verdict has its evidence", result.stdout)
        ids = [row["id"] for row in ledger()["rows"]]
        self.assertEqual(len(ids), len(set(ids)), "a duplicate claim id")

    # @verify=CLAIM.2
    def test_a_verdict_without_evidence_is_refused(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("self-test OK", result.stdout)

    # @verify=CLAIM.3
    def test_an_unproven_screen_is_published_as_unproven(self) -> None:
        result = run(sys.executable, "-I", "scripts/build-coverage.py", "--check")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        record = json.loads((ROOT / "docs" / "design" / "data" / "coverage.json").read_text(encoding="utf-8"))
        for screen in record["screens"]:
            if screen.get("status") == "live":
                self.assertEqual(screen.get("proof"), "PROVEN", f"{screen['key']} is live without proof")
        for project in record["projects"]:
            if project.get("status") == "built":
                self.assertEqual(project.get("proof"), "PROVEN", f"{project['key']} is built without proof")

    # @verify=CLAIM.4
    def test_the_gate_refuses_a_hand_typed_live(self) -> None:
        result = run("node", "docs/design/scripts/check-coverage.cjs", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("6/6", result.stdout)

    # @verify=CLAIM.5
    def test_every_served_operation_is_invoked_and_classed(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "action"]
        self.assertGreater(len(rows), 800, "the action claim set is too small")
        probed = 0
        for row in rows:
            self.assertIn(row["verdict"], {"PROVEN", "HONEST-EMPTY", "UNPROVEN", "FALSE", "MISSING"})
            self.assertTrue(row["reason"], f"{row['id']} has no class")
            if row["evidence"] is None:
                # A source a later merge added is enumerated by --build and awaits the next
                # sweep; it is named, never silently classed. Every probed row has evidence.
                self.assertEqual(
                    row["reason"], "no probe recorded", f"{row['id']} lost its evidence"
                )
            else:
                probed += 1
        self.assertGreater(probed, 850, "the last sweep covered too few actions")

    # @verify=OPS.CI.TYPED — the typed unconfigured refusal is recorded as an honest absence
    # @verify=OPS.CLUSTER.INTERNAL — a 403 internal_action is named, never a grant gap
    # @verify=CLAIM.6
    def test_a_server_error_is_a_false_claim(self) -> None:
        # An untyped 5xx is still a FALSE and must name its remediation. A typed
        # `action-service-unconfigured` refusal is an honest deployment absence, not a server
        # fault, so it is recorded HONEST-EMPTY — #2078's row flips without losing the policy.
        module = load_verify_claims()
        for row in ledger()["rows"]:
            if row["verdict"] == "FALSE":
                self.assertTrue(row.get("remediation_issue"), f"{row['id']} has no remediation issue")
        self.assertEqual(module.classify(503, b"")[0], "FALSE", "an untyped 500 must stay FALSE")
        self.assertEqual(
            module.classify(503, b'{"type":"action-service-unconfigured"}')[0], "HONEST-EMPTY"
        )
        # #2200: an upstream provider's credential refusal is an entitlement gap, distinct
        # from a grant gap; only an untyped 403 is the grant gap.
        self.assertEqual(
            module.classify(403, b'{"type":"action-upstream-unauthenticated"}'),
            ("UNPROVEN", "upstream entitlement refusal (403 action-upstream-unauthenticated)"),
        )
        self.assertEqual(module.classify(403, b"")[1], "grant gap (403)")

    # @verify=CLAIM.7
    def test_a_signed_in_screen_is_observed(self) -> None:
        evidence = json.loads(SCREENS.read_text(encoding="utf-8"))
        self.assertTrue(evidence["signed_in"], "the probe was not signed in")
        self.assertEqual(len(evidence["screens"]), 30, "the probe did not visit every screen")
        digest = sha256(SCREENS)
        rows = [row for row in ledger()["rows"] if row["kind"] == "screen"]
        for row in rows:
            self.assertEqual(row["evidence"]["sha256"], digest, f"{row['id']} cites other evidence")

    # @verify=CLAIM.8
    def test_rows_from_neither_the_api_nor_the_record_are_false(self) -> None:
        module = load_verify_claims()
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as handle:
            json.dump({"signed_in": True, "screens": []}, handle)
            evidence_file = pathlib.Path(handle.name)
        fixture = {
            "signed_in": True,
            "screens": [
                {"key": "fixture", "api_ok": 0, "rows": 3, "snapshot_present": False},
                {"key": "snap", "api_ok": 0, "rows": 3, "snapshot_present": True},
                {"key": "live", "api_ok": 1, "rows": 0, "snapshot_present": True},
            ],
        }
        document = {
            "rows": [
                {"id": "screen:fixture", "kind": "screen", "subject": "fixture"},
                {"id": "screen:snap", "kind": "screen", "subject": "snap"},
                {"id": "screen:live", "kind": "screen", "subject": "live"},
            ]
        }
        module.record_screens(document, fixture, evidence_file)
        verdicts = {row["subject"]: row["verdict"] for row in document["rows"]}
        self.assertEqual(verdicts["fixture"], "FALSE")
        self.assertEqual(verdicts["snap"], "UNPROVEN")
        self.assertEqual(verdicts["live"], "PROVEN")
        evidence_file.unlink()

    # @verify=CLAIM.9
    def test_each_governance_output_maps_to_evidence(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "output"]
        self.assertEqual(len(rows), 258, "the governance output set changed without a re-record")
        for row in rows:
            detail = row["evidence"]["detail"]
            self.assertIn("status", detail)
            self.assertIn("gate", detail)
            self.assertIn("author", detail)

    # @verify=CLAIM.10
    def test_the_gate_an_output_was_published_under_is_recorded(self) -> None:
        for row in (row for row in ledger()["rows"] if row["kind"] == "output"):
            if row["verdict"] == "PROVEN":
                self.assertIsNotNone(row["evidence"]["detail"].get("gate"), row["id"])
            else:
                self.assertIsNone(row["evidence"]["detail"].get("gate"), row["id"])
                self.assertIn("recorded gate", row["reason"])

    # @verify=CLAIM.11
    def test_each_check_fails_when_its_subject_is_removed(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "instrument"}
        self.assertEqual(set(rows), {"check-outputs", "check-coverage", "check-data"})
        for name, row in rows.items():
            self.assertEqual(row["verdict"], "PROVEN", f"{name} is not mutation-proven")
            self.assertTrue(row["evidence"]["sha256"], f"{name} has no evidence hash")

    # @verify=CLAIM.12
    def test_the_ledger_gate_runs_on_the_affected_set(self) -> None:
        gate = (ROOT / "scripts" / "ci" / "gate-affected.sh").read_text(encoding="utf-8")
        pack = (ROOT / "scripts" / "ci" / "design-pack.sh").read_text(encoding="utf-8")
        self.assertIn("scripts/verify-claims.py --check", gate)
        self.assertIn("scripts/verify-claims.py --check", pack)


class ReadProof(unittest.TestCase):
    """#2143 — a read action is proven by an executed, schema-checked, receipt-bound call."""

    def proven_actions(self):
        return [
            row
            for row in ledger()["rows"]
            if row["kind"] == "action" and row["verdict"] == "PROVEN"
        ]

    # @verify=READ.1
    def test_a_probe_records_a_recomputable_receipt(self) -> None:
        rows = self.proven_actions()
        self.assertTrue(rows, "no action is proven; the read sweep has not run")
        for row in rows:
            receipt = row["evidence"].get("receipt") or {}
            self.assertEqual(receipt.get("output_sha256"), row["evidence"].get("sha256"), row["id"])
            self.assertTrue(receipt.get("command"), row["id"])
            self.assertTrue(receipt.get("revision"), row["id"])
            self.assertTrue(receipt.get("verified_by"), row["id"])
            self.assertIn(int(receipt.get("exit", 0)), range(200, 300), row["id"])

    # @verify=READ.2
    def test_a_hand_written_verdict_is_refused(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("receipts", result.stdout)

    # @verify=READ.3
    def test_a_read_with_required_fields_is_invoked_with_them(self) -> None:
        module = load_verify_claims()
        schema = {
            "type": "object",
            "required": ["name", "project_id"],
            "properties": {
                "name": {"type": "string"},
                "project_id": {"type": "string", "format": "uuid"},
            },
        }
        value, missing = module.synth_input(
            schema,
            schema,
            "x.y",
            {},
            lambda action, field, values: ("00000000-0000-0000-0000-000000000001", ""),
        )
        self.assertEqual(missing, "")
        self.assertEqual(value["name"], "verify-claims")
        self.assertEqual(value["project_id"], "00000000-0000-0000-0000-000000000001")

    # @verify=READ.4
    def test_an_unresolvable_field_is_not_a_proof(self) -> None:
        module = load_verify_claims()
        schema = {
            "type": "object",
            "required": ["project_id"],
            "properties": {"project_id": {"type": "string", "format": "uuid"}},
        }
        value, missing = module.synth_input(
            schema,
            schema,
            "x.y",
            {},
            lambda action, field, values: (None, f"input fixture absent ({field})"),
        )
        self.assertEqual(value, {})
        self.assertTrue(missing.startswith("input fixture absent (project_id)"), missing)

    # @verify=READ.5
    def test_a_conforming_response_is_proven(self) -> None:
        rows = self.proven_actions()
        self.assertTrue(rows, "no action is proven; the read sweep has not run")
        for row in rows:
            detail = row["evidence"].get("detail") or {}
            self.assertIs(detail.get("conforms"), True, row["id"])
            self.assertIn("request_id", detail, row["id"])

    # @verify=READ.6
    def test_a_non_conforming_200_is_not_proven(self) -> None:
        for row in ledger()["rows"]:
            if row["kind"] != "action" or row["verdict"] != "PROVEN":
                continue
            self.assertIsNot(
                (row["evidence"].get("detail") or {}).get("conforms"), False, row["id"]
            )
        for row in ledger()["rows"]:
            if row["verdict"] == "FALSE":
                self.assertTrue(row.get("remediation_issue"), f"{row['id']} has no remediation")

    # @verify=READ.7
    def test_every_architecture_read_row_is_classed(self) -> None:
        rows = [
            row
            for row in ledger()["rows"]
            if row["kind"] == "action" and str(row["subject"]).startswith("architecture.")
        ]
        self.assertEqual(len(rows), 40, "the architecture action set changed without a re-record")
        for row in rows:
            self.assertNotIn("schema gate only", row.get("reason") or "", row["id"])
            self.assertIn(
                row["verdict"], {"PROVEN", "HONEST-EMPTY", "UNPROVEN", "FALSE", "MISSING"}, row["id"]
            )

    # @verify=READ.8
    def test_a_false_row_names_its_unit(self) -> None:
        for row in ledger()["rows"]:
            if row["verdict"] != "FALSE":
                continue
            self.assertTrue(row.get("remediation_issue"), f"{row['id']} has no remediation issue")

    # @verify=READ.9
    def test_each_receipt_mutation_fails(self) -> None:
        result = run(sys.executable, "-I", "scripts/verify-claims.py", "--self-test")
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("schema conformance", result.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)
