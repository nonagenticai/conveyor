#!/usr/bin/env python3
"""Acceptance certificate check for the proof bridge (#2665).

A certificate is one scalar, machine-checkable statement about one scenario: its contract
digest, the normative domain-theory digest, the implementation and Aeneas-extracted digests,
the Lean theorem name, the standard kernel axioms it depends on, the checker identity and the
scope-derived grade. It is never authored from memory: `--check` recomputes every digest from
the tree and refuses any mismatch, non-standard axiom, or wrong grade.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

SCHEMA = "conveyor.acceptance-certificate/v1"
STANDARD_AXIOMS = {"propext", "Classical.choice", "Quot.sound"}


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def contract_digest(contracts: dict, verify: str) -> str | None:
    """Hash the scenario's normative contract fields; additive schema fields (e.g. the
    ordered `actions` list) do not invalidate an already-verified certificate."""
    for contract in contracts.get("contracts", []):
        if contract.get("verify") == verify:
            fields = {key: contract.get(key) for key in ("verify", "action", "given", "then")}
            canonical = json.dumps(fields, sort_keys=True, separators=(",", ":")).encode()
            return hashlib.sha256(canonical).hexdigest()
    return None


def verify_certificate(root: Path, cert_path: Path) -> list[str]:
    errors: list[str] = []
    try:
        cert = json.loads(cert_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [f"cannot read certificate {cert_path}: {error}"]

    if cert.get("schema") != SCHEMA:
        errors.append(f"schema is not {SCHEMA}")
    verify_id = cert.get("verify")
    if not isinstance(verify_id, str) or not verify_id:
        errors.append("verify id is missing")
        return errors
    if cert.get("grade") != "refined" or cert.get("method") != "aeneas":
        errors.append("grade must be refined with method aeneas")
    axioms = cert.get("axioms")
    if not isinstance(axioms, list) or not all(isinstance(a, str) for a in axioms):
        errors.append("axioms must be a list of strings")
    else:
        nonstandard = sorted(a for a in axioms if a not in STANDARD_AXIOMS)
        if nonstandard:
            errors.append(f"non-standard axioms: {', '.join(nonstandard)}")

    theorem = cert.get("theorem")
    if not isinstance(theorem, str) or not theorem:
        errors.append("theorem name is missing")
    else:
        proof = root / "proof/Proof.lean"
        if not proof.is_file():
            errors.append("proof/Proof.lean is missing")
        elif f"theorem {theorem}" not in proof.read_text(encoding="utf-8"):
            errors.append(f"theorem {theorem} is not declared in proof/Proof.lean")

    contracts_path = root / "proof/contracts/contracts.json"
    if not contracts_path.is_file():
        errors.append("proof/contracts/contracts.json is missing")
    else:
        contracts = json.loads(contracts_path.read_text(encoding="utf-8"))
        expected = contract_digest(contracts, verify_id)
        if expected is None:
            errors.append(f"scenario {verify_id} is not a compiled contract")
        elif cert.get("contract_digest") != expected:
            errors.append("contract_digest does not match the compiled contract")
        for contract in contracts.get("contracts", []):
            if contract.get("verify") == verify_id:
                action = cert.get("action")
                if contract.get("action") != action:
                    errors.append("action does not match the compiled contract")
                clauses = {c.get("name"): c for c in contract.get("then", [])}
                refused = clauses.get("refused", {})
                if str(refused.get("args", {}).get("status")) != "409":
                    errors.append("refused clause is not 409")
                if "row_unchanged" not in clauses:
                    errors.append("row_unchanged clause is missing")

    digest_fields = {
        "theory_digest": "proof/lean/Conveyor/Domain/Board.lean",
        "implementation_digest": "crates/proof-core/src/board.rs",
        "extracted_digest": "proof/extracted/ProofCore.lean",
    }
    for field, rel in digest_fields.items():
        path = root / rel
        if not path.is_file():
            errors.append(f"{rel} is missing")
            continue
        actual = digest(path)
        if cert.get(field) != actual:
            errors.append(f"{field} does not match {rel}")

    lean_toolchain = root / "proof/lean-toolchain"
    checker = cert.get("checker")
    if not isinstance(checker, dict):
        errors.append("checker identity is missing")
    elif lean_toolchain.is_file():
        expected_toolchain = lean_toolchain.read_text(encoding="utf-8").strip()
        if checker.get("lean_toolchain") != expected_toolchain:
            errors.append("checker lean_toolchain does not match proof/lean-toolchain")
        if checker.get("verifier") != "proof/scripts/verify-lean.py":
            errors.append("checker verifier is not proof/scripts/verify-lean.py")
    return errors


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path("."))
    parser.add_argument(
        "--certificate",
        type=Path,
        default=Path("proof/certificates/svc-10.2.json"),
    )
    parser.add_argument("--check", action="store_true", help="verify (the only mode)")
    args = parser.parse_args(argv)
    root = args.root.resolve()
    cert_path = args.certificate
    if not cert_path.is_absolute():
        cert_path = root / cert_path
    errors = verify_certificate(root, cert_path)
    if errors:
        for error in errors:
            print(f"FAIL: {error}", file=sys.stderr)
        return 1
    print(f"ok: acceptance certificate {args.certificate} verifies")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
