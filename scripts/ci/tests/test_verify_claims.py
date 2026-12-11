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
        for row in rows:
            self.assertIn(row["verdict"], {"PROVEN", "HONEST-EMPTY", "UNPROVEN", "FALSE", "MISSING"})
            self.assertTrue(row["reason"], f"{row['id']} has no class")
            self.assertTrue(row["evidence"], f"{row['id']} has no evidence")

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


class ProjectAcceptance(unittest.TestCase):
    """#2167 — a project's claim names its own plan's acceptance, executes it and is receipted.

    @verify=PROJ.1, @verify=PROJ.2, @verify=PROJ.3 and @verify=PROJ.4
    """

    # @verify=PROJ.1
    def test_a_behavioural_project_carries_its_plans_command(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        row = rows["T19F"]
        self.assertTrue(row["plan"].endswith("docs/plans/T19F-meeting-bindings.md"), row["plan"])
        self.assertIn("cargo test -p conveyor-api --test meetings_authoring", row["probe"])
        self.assertIn("docs/plans/T19F-meeting-bindings.md", row["probe"])
        # A slice plan declares its acceptance as a `## 7. Gate` bash block, not a `Verify:`
        # line; the probe must name that command and the plan path.
        slice_row = rows["S02"]
        self.assertIn("cargo test --workspace", slice_row["probe"])
        self.assertIn("docs/plans/slices/S02-skeleton.md", slice_row["probe"])

    # @verify=PROJ.2
    def test_a_document_only_project_is_honest(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        for key in ("S00", "SPEC-V2"):
            row = rows[key]
            self.assertEqual(row["verdict"], "HONEST-EMPTY", key)
            self.assertIn("output:", row["reason"], key)
            self.assertIn("gate:", row["reason"], key)
        for row in rows.values():
            self.assertNotIn(
                "SPEC_V2 section-12", row["probe"], f"{row['id']} keeps a manufactured probe"
            )

    # @verify=PROJ.3
    def test_a_behavioural_project_carries_a_receipt(self) -> None:
        rows = {row["subject"]: row for row in ledger()["rows"] if row["kind"] == "project"}
        receipt = rows["S08"]["receipt"]
        self.assertEqual(receipt["state"], "RUN", receipt)
        self.assertIs(receipt["executed"], True, receipt)
        self.assertEqual(receipt["basis"], "the ci run's workspace test/clippy steps", receipt)
        self.assertEqual(receipt["exit"], 0, receipt)
        self.assertEqual(receipt["run_id"], "48587426050", receipt)
        self.assertEqual(receipt["revision"], "4dfed152b053d44f000551686e435ca8434d7806", receipt)
        self.assertEqual(receipt["conclusion"], "success", receipt)
        self.assertTrue(receipt["recorded_at"], receipt)
        self.assertIn("cargo test -p conveyor-api --test portfolio_roundtrip", receipt["command"])
        # Every exit claim is an executed command with the run's basis; no blanket receipts.
        # A recorded failure carries its non-zero exit and names why; it is never a green receipt.
        receipted = [row for row in rows.values() if "receipt" in row]
        self.assertTrue(receipted, "the executed receipt set is empty")
        for row in receipted:
            detail = row["receipt"]
            self.assertTrue(detail["basis"], row["id"])
            self.assertRegex(detail["run_id"], r"^\d+$", row["id"])
            self.assertRegex(detail["revision"], r"^[0-9a-f]{40}$", row["id"])
            if detail["state"] == "RUN":
                self.assertIs(detail["executed"], True, row["id"])
                self.assertEqual(detail["exit"], 0, row["id"])
                self.assertEqual(detail["conclusion"], "success", row["id"])
            elif detail["state"] == "FAILED":
                self.assertIs(detail["executed"], True, row["id"])
                self.assertIsInstance(detail["exit"], int, row["id"])
                self.assertNotEqual(detail["exit"], 0, row["id"])
                self.assertEqual(detail["conclusion"], "failure", row["id"])
                self.assertTrue(detail["reason"], row["id"])
            else:
                self.assertIsNone(detail["exit"], row["id"])
                self.assertTrue(detail["reason"], row["id"])
        for key in ("S00", "SPEC-V2"):
            self.assertNotIn("receipt", rows[key], f"{key} manufactures a receipt")
            self.assertNotIn("execution", rows[key], f"{key} manufactures an execution record")

    # @verify=PROJ.4
    def test_a_not_executed_command_never_claims_an_exit(self) -> None:
        rows = [row for row in ledger()["rows"] if row["kind"] == "project"]
        by_key = {row["subject"]: row for row in rows}
        not_executed = [row for row in rows if "execution" in row]
        self.assertTrue(not_executed, "no not-executed row was recorded")
        # The measured failures: a psql RLS check, a dev stack, and release evidence/playwright
        # steps were never executed by the named CI run.
        for key in ("S14", "S17", "S19"):
            self.assertIn("execution", by_key[key], key)
            self.assertNotIn("receipt", by_key[key], key)
        for row in rows:
            if "receipt" in row:
                detail = row["receipt"]
                if detail["state"] == "RUN":
                    self.assertIs(detail["executed"], True, f"{row['id']} claims an exit")
                    self.assertEqual(detail["exit"], 0, f"{row['id']} records a failing exit")
                    self.assertEqual(detail["conclusion"], "success", row["id"])
                elif detail["state"] == "FAILED":
                    self.assertIs(detail["executed"], True, f"{row['id']} hid a failure")
                    self.assertNotEqual(detail["exit"], 0, f"{row['id']} calls a failure a pass")
                    self.assertEqual(detail["conclusion"], "failure", row["id"])
                    self.assertTrue(detail["reason"], row["id"])
                else:
                    self.assertIsNone(detail["exit"], f"{row['id']} claims an exit it did not observe")
                    self.assertTrue(detail["reason"], row["id"])
                self.assertNotIn("execution", row, f"{row['id']} carries both record kinds")
            if "execution" in row:
                execution = row["execution"]
                self.assertIs(execution["executed"], False, row["id"])
                self.assertTrue(execution["reason"], row["id"])
                self.assertTrue(execution["run_id"], row["id"])
                self.assertTrue(execution["revision"], row["id"])
                self.assertNotIn("exit", execution, f"{row['id']} claims an exit it did not observe")
                self.assertNotIn("receipt", row, f"{row['id']} carries both record kinds")
                self.assertEqual(row["verdict"], "UNPROVEN", f"{row['id']} is not left UNPROVEN")
            if "receipt" in row or "execution" in row:
                self.assertNotEqual(
                    row["verdict"], "HONEST-EMPTY", f"{row['id']} is honest-empty with provenance"
                )


if __name__ == "__main__":
    unittest.main(verbosity=2)
