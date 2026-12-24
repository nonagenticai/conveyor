#!/usr/bin/env python3
"""Offline controls for the acceptance certificate checker (#2665, #2721, #2912)."""

from __future__ import annotations

import hashlib
import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import certificate  # noqa: E402

REPO_ROOT = Path(__file__).resolve().parents[3]
PROOF_SOURCE = (REPO_ROOT / "proof/Proof.lean").read_text(encoding="utf-8")
SLICE_SOURCE = "import Proof\n"
GENERATED_THEOREM = "verify_route_holds"


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def proof_source() -> str:
    """The committed proof plus the generated-rules theorem under test."""
    if re.search(rf"^\s*theorem {GENERATED_THEOREM}\b", PROOF_SOURCE, re.MULTILINE):
        return PROOF_SOURCE
    return PROOF_SOURCE + f"\ntheorem {GENERATED_THEOREM} : True := by trivial\n"


def contracts_fixture() -> dict:
    return {
        "schema": "conveyor.acceptance-contracts/v1",
        "contracts": [
            {
                "verify": "svc-10.2",
                "action": "cards.move",
                "given": [
                    {
                        "kind": "precondition",
                        "name": "card_unmovable",
                        "args": {"target": "requested"},
                    }
                ],
                "then": [
                    {"kind": "clause", "name": "refused", "args": {"status": "409"}},
                    {
                        "kind": "clause",
                        "name": "row_unchanged",
                        "args": {"entity": "card"},
                    },
                ],
            },
            {
                "verify": "svc-08.2",
                "action": "approvals.decide",
                "given": [
                    {
                        "kind": "precondition",
                        "name": "gate_plan_by_job",
                        "args": {},
                    }
                ],
                "then": [
                    {
                        "kind": "clause",
                        "name": "refused",
                        "args": {"status": "409", "code": "conflict"},
                    },
                    {
                        "kind": "clause",
                        "name": "row_count",
                        "args": {"count": 0, "entity": "approval_decision"},
                    },
                ],
            },
        ],
    }


def make_tree(root: Path) -> Path:
    proof_bytes = proof_source().encode()
    files = {
        "proof/Proof.lean": proof_bytes,
        "proof/extracted/ProofCore.lean": b"def decide_move := ...\n",
        "proof/lean/Conveyor/Domain/Board.lean": b"the board theory\n",
        "proof/lean/Conveyor/Domain/Approval.lean": b"the approval theory\n",
        "proof/lean/Conveyor/Rules/VerifyRoute.lean": b"def verifyRoute := true\n",
        "proof/lean/Conveyor/Scenarios.lean": b"def svc_10_2 : Scenario := ...\n",
        "proof/generated/Spec.lean": b"def ProofOrder : Prop := True\n",
        "proof/lakefile.lean": b"import Lake\n",
        "proof/lean-toolchain": b"leanprover/lean4:v4.36.0\n",
        "proof/scripts/verify-lean.py": (REPO_ROOT / "proof/scripts/verify-lean.py").read_bytes(),
        "proof/verify/slice_import.lean": SLICE_SOURCE.encode(),
        "crates/proof-core/src/board.rs": b"pub fn decide_move() {}\n",
        "crates/proof-core/src/approval.rs": b"pub fn decide_separation() {}\n",
        "proof/rules/verify_route.toml": b'rule = "verify_route"\n',
        "proof/rules/verify_route.json": b'{"rule":"verify_route"}\n',
    }
    for rel, data in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    contracts = contracts_fixture()
    path = root / "proof/contracts/contracts.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(contracts), encoding="utf-8")

    verifier, error = certificate.load_verifier(root)
    assert verifier is not None, error
    for theorem in ("svc_10_2_holds", "svc_08_2_holds"):
        record = verifier.build_record(
            root,
            theorem,
            {"valid": True, "axioms": ["propext"], "reasons": []},
            SLICE_SOURCE,
        )
        verifier.write_record(root, Path(f"proof/verifier/{theorem}.json"), record)
    rules_record = verifier.build_record(
        root,
        GENERATED_THEOREM,
        {"valid": True, "axioms": ["propext"], "reasons": []},
        SLICE_SOURCE,
    )
    verifier.write_record(
        root, Path(f"proof/verifier/{GENERATED_THEOREM}.json"), rules_record
    )

    checker = {
        "lean_toolchain": "leanprover/lean4:v4.36.0",
        "verifier": "proof/scripts/verify-lean.py",
    }
    cert = {
        "schema": certificate.SCHEMA,
        "verify": "svc-10.2",
        "action": "cards.move",
        "grade": "refined",
        "method": "aeneas",
        "theorem": "svc_10_2_holds",
        "axioms": ["propext"],
        "contract_digest": certificate.contract_digest(contracts, "svc-10.2"),
        "proof_digest": sha(files["proof/Proof.lean"]),
        "theory": "proof/lean/Conveyor/Domain/Board.lean",
        "theory_digest": sha(files["proof/lean/Conveyor/Domain/Board.lean"]),
        "implementation": "crates/proof-core/src/board.rs",
        "implementation_digest": sha(files["crates/proof-core/src/board.rs"]),
        "extracted_digest": sha(files["proof/extracted/ProofCore.lean"]),
        "checker": checker,
    }
    cert_path = root / "proof/certificates/svc-10.2.json"
    cert_path.parent.mkdir(parents=True, exist_ok=True)
    cert_path.write_text(json.dumps(cert), encoding="utf-8")

    approval_cert = {
        "schema": certificate.SCHEMA,
        "verify": "svc-08.2",
        "action": "approvals.decide",
        "grade": "refined",
        "method": "aeneas",
        "theorem": "svc_08_2_holds",
        "axioms": ["propext"],
        "contract_digest": certificate.contract_digest(contracts, "svc-08.2"),
        "proof_digest": sha(files["proof/Proof.lean"]),
        "theory": "proof/lean/Conveyor/Domain/Approval.lean",
        "theory_digest": sha(files["proof/lean/Conveyor/Domain/Approval.lean"]),
        "implementation": "crates/proof-core/src/approval.rs",
        "implementation_digest": sha(files["crates/proof-core/src/approval.rs"]),
        "extracted_digest": sha(files["proof/extracted/ProofCore.lean"]),
        "checker": checker,
    }
    (root / "proof/certificates/svc-08.2.json").write_text(
        json.dumps(approval_cert), encoding="utf-8"
    )

    rules_cert = {
        "schema": certificate.GENERATED_RULES_SCHEMA,
        "name": "verify_route",
        "grade": "refined",
        "method": "generated-rules",
        "theorem": GENERATED_THEOREM,
        "axioms": ["propext"],
        "table_digest": sha(files["proof/rules/verify_route.toml"]),
        "lean_digest": sha(files["proof/lean/Conveyor/Rules/VerifyRoute.lean"]),
        "data_digest": sha(files["proof/rules/verify_route.json"]),
        "proof_digest": sha(files["proof/Proof.lean"]),
        "checker": checker,
    }
    (root / "proof/certificates/verify_route.json").write_text(
        json.dumps(rules_cert), encoding="utf-8"
    )
    return cert_path


def rewrite_record(root: Path, theorem: str, axioms: list[str] | None = None) -> None:
    verifier, error = certificate.load_verifier(root)
    assert verifier is not None, error
    record = verifier.build_record(
        root,
        theorem,
        {
            "valid": True,
            "axioms": ["propext"] if axioms is None else axioms,
            "reasons": [],
        },
        SLICE_SOURCE,
    )
    verifier.write_record(root, Path(f"proof/verifier/{theorem}.json"), record)


class CertificateTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.cert_path = make_tree(self.root)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def read_cert(self) -> dict:
        return json.loads(self.cert_path.read_text(encoding="utf-8"))

    def write_cert(self, cert: dict) -> None:
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")

    def expect_error(self, needle: str) -> None:
        errors = certificate.verify_certificate(self.root, self.cert_path)
        self.assertTrue(any(needle in e for e in errors), errors)

    def test_valid_certificate_passes(self) -> None:
        self.assertEqual(certificate.verify_certificate(self.root, self.cert_path), [])

    def test_non_standard_axiom_is_refused(self) -> None:
        cert = self.read_cert()
        cert["axioms"].append("sorryAx")
        self.write_cert(cert)
        self.expect_error("non-standard axioms")

    def test_axiom_list_mismatch_is_refused(self) -> None:
        cert = self.read_cert()
        cert["axioms"] = ["propext", "Classical.choice"]
        self.write_cert(cert)
        self.expect_error("certificate axioms do not match the verifier record")

    def test_missing_verifier_record_is_refused(self) -> None:
        (self.root / "proof/verifier/svc_10_2_holds.json").unlink()
        self.expect_error("verifier record for svc_10_2_holds is missing")

    def test_stale_verifier_record_is_refused(self) -> None:
        record_path = self.root / "proof/verifier/svc_10_2_holds.json"
        record = json.loads(record_path.read_text(encoding="utf-8"))
        record["digests"]["proof/Proof.lean"] = "0" * 64
        record_path.write_text(json.dumps(record), encoding="utf-8")
        self.expect_error("verifier record is stale")

    def test_tampered_proof_is_refused(self) -> None:
        proof = self.root / "proof/Proof.lean"
        proof.write_text(proof.read_text(encoding="utf-8") + "\n-- edited\n", encoding="utf-8")
        self.expect_error("proof_digest does not match proof/Proof.lean")

    def test_renamed_theorem_is_refused(self) -> None:
        proof = self.root / "proof/Proof.lean"
        proof.write_text(
            proof.read_text(encoding="utf-8").replace(
                "theorem svc_10_2_holds", "theorem svc_10_2_holds_renamed"
            ),
            encoding="utf-8",
        )
        self.expect_error("is not declared")

    def test_theorem_prefix_is_not_a_declaration(self) -> None:
        proof = self.root / "proof/Proof.lean"
        proof.write_text(
            "-- theorem svc_10_2_holds\ntheorem svc_10_2_holds_extra : True := trivial\n",
            encoding="utf-8",
        )
        rewrite_record(self.root, "svc_10_2_holds")
        cert = self.read_cert()
        cert["proof_digest"] = sha(proof.read_bytes())
        self.write_cert(cert)
        self.expect_error("is not declared")

    def test_wrong_grade_is_refused(self) -> None:
        cert = self.read_cert()
        cert["grade"] = "assumed"
        self.write_cert(cert)
        self.expect_error("grade must be refined")

    def test_tampered_theory_is_refused(self) -> None:
        (self.root / "proof/lean/Conveyor/Domain/Board.lean").write_text(
            "changed\n", encoding="utf-8"
        )
        self.expect_error("theory_digest")

    def test_tampered_implementation_is_refused(self) -> None:
        (self.root / "crates/proof-core/src/board.rs").write_text(
            "changed\n", encoding="utf-8"
        )
        self.expect_error("implementation_digest")

    def test_missing_theorem_is_refused(self) -> None:
        cert = self.read_cert()
        cert["theorem"] = "missing_holds"
        self.write_cert(cert)
        self.expect_error("is not declared")

    def test_contract_status_change_is_refused(self) -> None:
        contracts_path = self.root / "proof/contracts/contracts.json"
        contracts = json.loads(contracts_path.read_text(encoding="utf-8"))
        contracts["contracts"][0]["then"][0]["args"]["status"] = "422"
        contracts_path.write_text(json.dumps(contracts), encoding="utf-8")
        self.expect_error("refused clause is not 409")

    def test_theory_path_must_live_under_domain(self) -> None:
        cert = self.read_cert()
        cert["theory"] = "proof/lean/Other/Board.lean"
        self.write_cert(cert)
        self.expect_error("theory must live under proof/lean/Conveyor/Domain/")

    def test_implementation_path_must_live_under_proof_core(self) -> None:
        cert = self.read_cert()
        cert["implementation"] = "crates/domain/src/board.rs"
        self.write_cert(cert)
        self.expect_error("implementation must live under crates/proof-core/src/")

    # ── svc-08.2 approval theory binding ────────────────────────────────────────────────

    def approval_cert_path(self) -> Path:
        return self.root / "proof/certificates/svc-08.2.json"

    def expect_approval_error(self, needle: str) -> None:
        errors = certificate.verify_certificate(self.root, self.approval_cert_path())
        self.assertTrue(any(needle in e for e in errors), errors)

    def test_valid_approval_certificate_passes(self) -> None:
        self.assertEqual(
            certificate.verify_certificate(self.root, self.approval_cert_path()), []
        )

    def test_approval_tampered_theory_and_implementation_are_refused(self) -> None:
        theory = self.root / "proof/lean/Conveyor/Domain/Approval.lean"
        original = theory.read_bytes()
        theory.write_text("changed\n", encoding="utf-8")
        self.expect_approval_error("theory_digest")
        theory.write_bytes(original)
        implementation = self.root / "crates/proof-core/src/approval.rs"
        implementation.write_text("changed\n", encoding="utf-8")
        self.expect_approval_error("implementation_digest")

    def test_approval_contract_statuses_are_bound(self) -> None:
        contracts_path = self.root / "proof/contracts/contracts.json"
        contracts = json.loads(contracts_path.read_text(encoding="utf-8"))
        approval = next(c for c in contracts["contracts"] if c["verify"] == "svc-08.2")
        approval["then"][0]["args"]["status"] = "422"
        contracts_path.write_text(json.dumps(contracts), encoding="utf-8")
        self.expect_approval_error("refused clause is not 409")

    def test_approval_contract_code_is_bound(self) -> None:
        contracts_path = self.root / "proof/contracts/contracts.json"
        contracts = json.loads(contracts_path.read_text(encoding="utf-8"))
        approval = next(c for c in contracts["contracts"] if c["verify"] == "svc-08.2")
        approval["then"][0]["args"]["code"] = "implementer_cannot_decide"
        contracts_path.write_text(json.dumps(contracts), encoding="utf-8")
        self.expect_approval_error("refused clause code is not conflict")

    def test_approval_contract_row_count_is_bound(self) -> None:
        contracts_path = self.root / "proof/contracts/contracts.json"
        contracts = json.loads(contracts_path.read_text(encoding="utf-8"))
        approval = next(c for c in contracts["contracts"] if c["verify"] == "svc-08.2")
        approval["then"][1]["args"]["count"] = 1
        contracts_path.write_text(json.dumps(contracts), encoding="utf-8")
        self.expect_approval_error("row_count clause is not count 0 approval_decision")

    def test_approval_theory_is_bound_to_the_verify_id(self) -> None:
        cert_path = self.approval_cert_path()
        cert = json.loads(cert_path.read_text(encoding="utf-8"))
        cert["theory"] = "proof/lean/Conveyor/Domain/Board.lean"
        cert["theory_digest"] = sha(
            (self.root / "proof/lean/Conveyor/Domain/Board.lean").read_bytes()
        )
        cert_path.write_text(json.dumps(cert), encoding="utf-8")
        self.expect_approval_error(
            "no contract theory check for scenario svc-08.2"
        )

    # ── generated-rules certificate ─────────────────────────────────────────────────────

    def rules_cert_path(self) -> Path:
        return self.root / "proof/certificates/verify_route.json"

    def read_rules_cert(self) -> dict:
        return json.loads(self.rules_cert_path().read_text(encoding="utf-8"))

    def write_rules_cert(self, cert: dict) -> None:
        self.rules_cert_path().write_text(json.dumps(cert), encoding="utf-8")

    def expect_rules_error(self, needle: str) -> None:
        errors = certificate.verify_certificate(self.root, self.rules_cert_path())
        self.assertTrue(any(needle in e for e in errors), errors)

    def test_valid_generated_rules_certificate_passes(self) -> None:
        self.assertEqual(
            certificate.verify_certificate(self.root, self.rules_cert_path()), []
        )

    def test_generated_rules_grade_and_method_are_refined(self) -> None:
        cert = self.read_rules_cert()
        cert["method"] = "aeneas"
        self.write_rules_cert(cert)
        self.expect_rules_error("grade must be refined with method generated-rules")

    def test_generated_rules_table_data_and_lean_digests_are_bound(self) -> None:
        for rel, field, needle in (
            (
                "proof/rules/verify_route.toml",
                "table_digest",
                "table_digest does not match proof/rules/verify_route.toml",
            ),
            (
                "proof/rules/verify_route.json",
                "data_digest",
                "data_digest does not match proof/rules/verify_route.json",
            ),
            (
                "proof/lean/Conveyor/Rules/VerifyRoute.lean",
                "lean_digest",
                "lean_digest does not match proof/lean/Conveyor/Rules/VerifyRoute.lean",
            ),
        ):
            path = self.root / rel
            original = path.read_bytes()
            path.write_text("changed\n", encoding="utf-8")
            self.expect_rules_error(needle)
            path.write_bytes(original)

    def test_generated_rules_proof_digest_and_theorem_are_bound(self) -> None:
        cert = self.read_rules_cert()
        cert["theorem"] = "missing_rule_holds"
        self.write_rules_cert(cert)
        self.expect_rules_error("is not declared")

    def test_generated_rules_tampered_proof_is_refused(self) -> None:
        proof = self.root / "proof/Proof.lean"
        proof.write_text(proof.read_text(encoding="utf-8") + "\n-- edited\n", encoding="utf-8")
        self.expect_rules_error("proof_digest does not match proof/Proof.lean")

    def test_generated_rules_axioms_must_match_verifier_record(self) -> None:
        cert = self.read_rules_cert()
        cert["axioms"] = ["propext", "Classical.choice"]
        self.write_rules_cert(cert)
        self.expect_rules_error("certificate axioms do not match the verifier record")

    def test_generated_rules_missing_verifier_record_is_refused(self) -> None:
        (self.root / f"proof/verifier/{GENERATED_THEOREM}.json").unlink()
        self.expect_rules_error(
            f"verifier record for {GENERATED_THEOREM} is missing"
        )

    def test_generated_rules_checker_identity_is_checked(self) -> None:
        cert = self.read_rules_cert()
        cert["checker"]["verifier"] = "other.py"
        self.write_rules_cert(cert)
        self.expect_rules_error("checker verifier is not proof/scripts/verify-lean.py")

    def test_generated_rules_name_is_validated(self) -> None:
        cert = self.read_rules_cert()
        cert["name"] = "../verify_route"
        self.write_rules_cert(cert)
        self.expect_rules_error("name is not a valid rule name")


if __name__ == "__main__":
    unittest.main()
