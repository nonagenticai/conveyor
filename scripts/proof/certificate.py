#!/usr/bin/env python3
"""Acceptance certificate check for the proof bridge (#2665, #2721).

A certificate is one scalar, machine-checkable statement about one scenario: its contract
digest, the normative domain-theory digest, the implementation and Aeneas-extracted digests,
the proof-module digest, the Lean theorem name, the standard kernel axioms it depends on, the
checker identity and the scope-derived grade. It is never authored from memory: `--check`
recomputes every digest from the tree and checks the certificate against the fresh verifier
record produced by `proof/scripts/verify-lean.py` through proof CI's `verify-slice.sh`.

The axiom list is not trusted from the certificate: it must equal the `#print axioms`
verdict recorded for the theorem, the record must be valid, carry only the standard kernel
axioms, and its digests must match this exact tree (a stale record is refused). The theorem
must be an exact declaration in `proof/Proof.lean`, not a substring match.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import sys
from pathlib import Path

SCHEMA = "conveyor.acceptance-certificate/v1"
STANDARD_AXIOMS = {"propext", "Classical.choice", "Quot.sound"}
PROOF_FILES = (
    "proof/Proof.lean",
    "proof/extracted/ProofCore.lean",
    "proof/lean/Conveyor/Domain/Board.lean",
    "proof/lean/Conveyor/Scenarios.lean",
    "proof/generated/Spec.lean",
)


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


def load_verifier(root: Path):
    """Load the one verifier module (`proof/scripts/verify-lean.py`) from this tree."""
    path = root / "proof/scripts/verify-lean.py"
    if not path.is_file():
        return None, "proof/scripts/verify-lean.py is missing"
    spec = importlib.util.spec_from_file_location("conveyor_proof_verify_lean", path)
    if spec is None or spec.loader is None:
        return None, "cannot load proof/scripts/verify-lean.py"
    module = importlib.util.module_from_spec(spec)
    try:
        spec.loader.exec_module(module)
    except Exception as error:  # noqa: BLE001 - surface any load failure as a check error
        return None, f"cannot load proof/scripts/verify-lean.py: {error}"
    return module, None


def verifier_record_path(root: Path, theorem: str) -> Path:
    return root / "proof" / "verifier" / f"{theorem}.json"


def _axiom_diff(cert_axioms: list[str], record_axioms: list[str]) -> str:
    missing = sorted(set(record_axioms) - set(cert_axioms))
    extra = sorted(set(cert_axioms) - set(record_axioms))
    detail = []
    if missing:
        detail.append(f"missing: {', '.join(missing)}")
    if extra:
        detail.append(f"extra: {', '.join(extra)}")
    if not detail:
        detail.append("the lists differ")
    return f"certificate axioms do not match the verifier record ({'; '.join(detail)})"


def verify_certificate(
    root: Path,
    cert_path: Path,
    verifier_record: Path | None = None,
) -> list[str]:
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

    verifier, verifier_error = load_verifier(root)
    if verifier is None:
        errors.append(verifier_error or "verifier module is unavailable")

    for rel in PROOF_FILES:
        path = root / rel
        if not path.is_file():
            errors.append(f"{rel} is missing")
            continue
        if verifier is not None:
            reasons = verifier.source_reasons(path.read_text(encoding="utf-8"))
            if reasons:
                errors.append(f"{rel} is not a valid proof source: {', '.join(reasons)}")

    theorem = cert.get("theorem")
    if not isinstance(theorem, str) or not theorem:
        errors.append("theorem name is missing")
    elif not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_'.]*", theorem):
        errors.append("theorem name is not a Lean identifier")
    else:
        proof = root / "proof/Proof.lean"
        if not proof.is_file():
            errors.append("proof/Proof.lean is missing")
        elif verifier is not None:
            if not verifier.theorem_declared(proof.read_text(encoding="utf-8"), theorem):
                errors.append(f"theorem {theorem} is not declared in proof/Proof.lean")

        record_path = verifier_record
        if record_path is None:
            record_path = verifier_record_path(root, theorem)
        elif not record_path.is_absolute():
            record_path = root / record_path
        if verifier is not None:
            if not record_path.is_file():
                errors.append(
                    f"verifier record for {theorem} is missing: "
                    f"{record_path.relative_to(root) if record_path.is_relative_to(root) else record_path}"
                )
            else:
                try:
                    record = json.loads(record_path.read_text(encoding="utf-8"))
                except (OSError, json.JSONDecodeError) as error:
                    errors.append(f"cannot read verifier record {record_path}: {error}")
                    record = None
                if record is not None:
                    errors.extend(verifier.record_errors(record, root, theorem))
                    record_axioms = record.get("axioms")
                    if isinstance(axioms, list) and isinstance(record_axioms, list):
                        if sorted(axioms) != sorted(record_axioms):
                            errors.append(_axiom_diff(axioms, record_axioms))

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
        "proof_digest": "proof/Proof.lean",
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


def _verification_summary(errors: list[str], target: str) -> str:
    for error in errors:
        print(f"FAIL: {error}", file=sys.stderr)
    return f"acceptance certificate {target} does not verify"


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path("."))
    parser.add_argument(
        "--certificate",
        type=Path,
        default=Path("proof/certificates/svc-10.2.json"),
    )
    parser.add_argument(
        "--verifier-record",
        type=Path,
        default=None,
        help="verifier record path (default: proof/verifier/<theorem>.json)",
    )
    parser.add_argument(
        "--all",
        action="store_true",
        help="verify every proof/certificates/*.json against the tree",
    )
    parser.add_argument("--check", action="store_true", help="verify (the only mode)")
    args = parser.parse_args(argv)
    root = args.root.resolve()
    targets: list[Path] = []
    if args.all:
        cert_dir = root / "proof/certificates"
        targets = sorted(cert_dir.glob("*.json")) if cert_dir.is_dir() else []
        if not targets:
            print("FAIL: no certificates found in proof/certificates", file=sys.stderr)
            return 1
    else:
        cert_path = args.certificate
        if not cert_path.is_absolute():
            cert_path = root / cert_path
        targets = [cert_path]
    fail = 0
    for cert_path in targets:
        errors = verify_certificate(root, cert_path, args.verifier_record)
        if errors:
            _verification_summary(errors, str(cert_path))
            fail = 1
        else:
            rel = cert_path.relative_to(root) if cert_path.is_relative_to(root) else cert_path
            print(f"ok: acceptance certificate {rel} verifies")
    return fail


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
