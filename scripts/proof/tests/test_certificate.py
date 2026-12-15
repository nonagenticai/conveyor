#!/usr/bin/env python3
"""Offline controls for the acceptance certificate checker (#2665)."""

from __future__ import annotations

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import certificate  # noqa: E402


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def make_tree(root: Path) -> Path:
    files = {
        "proof/lean/Conveyor/Domain/Board.lean": b"the board theory\n",
        "crates/proof-core/src/board.rs": b"pub fn decide_move() {}\n",
        "proof/extracted/ProofCore.lean": b"def decide_move := ...\n",
        "proof/Proof.lean": b"theorem svc_10_2_holds : True := trivial\n",
        "proof/lean-toolchain": b"leanprover/lean4:v4.36.0\n",
    }
    for rel, data in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    contract = {
        "verify": "svc-10.2",
        "action": "cards.move",
        "then": [
            {"kind": "clause", "name": "refused", "args": {"status": "409"}},
            {"kind": "clause", "name": "row_unchanged", "args": {"entity": "card"}},
        ],
    }
    contracts = {"schema": "conveyor.acceptance-contracts/v1", "contracts": [contract]}
    path = root / "proof/contracts/contracts.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(contracts), encoding="utf-8")
    cert = {
        "schema": certificate.SCHEMA,
        "verify": "svc-10.2",
        "action": "cards.move",
        "grade": "refined",
        "method": "aeneas",
        "theorem": "svc_10_2_holds",
        "axioms": ["propext"],
        "contract_digest": certificate.contract_digest(contracts, "svc-10.2"),
        "theory_digest": sha(files["proof/lean/Conveyor/Domain/Board.lean"]),
        "implementation_digest": sha(files["crates/proof-core/src/board.rs"]),
        "extracted_digest": sha(files["proof/extracted/ProofCore.lean"]),
        "checker": {
            "lean_toolchain": "leanprover/lean4:v4.36.0",
            "verifier": "proof/scripts/verify-lean.py",
        },
    }
    cert_path = root / "proof/certificates/svc-10.2.json"
    cert_path.parent.mkdir(parents=True, exist_ok=True)
    cert_path.write_text(json.dumps(cert), encoding="utf-8")
    return cert_path


class CertificateTests(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.cert_path = make_tree(self.root)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def check(self) -> list[str]:
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        return certificate.verify_certificate(self.root, self.cert_path) if cert else []

    def expect_error(self, needle: str) -> None:
        errors = certificate.verify_certificate(self.root, self.cert_path)
        self.assertTrue(any(needle in e for e in errors), errors)

    def test_valid_certificate_passes(self) -> None:
        self.assertEqual(certificate.verify_certificate(self.root, self.cert_path), [])

    def test_non_standard_axiom_is_refused(self) -> None:
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        cert["axioms"].append("sorryAx")
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
        self.expect_error("non-standard axioms")

    def test_wrong_grade_is_refused(self) -> None:
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        cert["grade"] = "assumed"
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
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
        cert = json.loads(self.cert_path.read_text(encoding="utf-8"))
        cert["theorem"] = "missing_holds"
        self.cert_path.write_text(json.dumps(cert), encoding="utf-8")
        self.expect_error("is not declared")

    def test_contract_status_change_is_refused(self) -> None:
        contracts_path = self.root / "proof/contracts/contracts.json"
        contracts = json.loads(contracts_path.read_text(encoding="utf-8"))
        contracts["contracts"][0]["then"][0]["args"]["status"] = "422"
        contracts_path.write_text(json.dumps(contracts), encoding="utf-8")
        self.expect_error("refused clause is not 409")


if __name__ == "__main__":
    unittest.main()
