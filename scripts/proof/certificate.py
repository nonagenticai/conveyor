#!/usr/bin/env python3
"""Acceptance certificate check for the proof bridge (#2665, #2721, #2912).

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

Two schemas are accepted, dispatched by `schema`:

* `conveyor.acceptance-certificate/v1` — an Aeneas-refined domain scenario. The certificate
  names its normative `theory` and `implementation` paths; the paths must live under
  `proof/lean/Conveyor/Domain/` and `crates/proof-core/src/`, and their digests must match.
  The compiled contract clauses are checked per (verify, theory).
* `conveyor.generated-rules-certificate/v1` — a checked decision table emitted as code. The
  certificate names the rule `name`; its table, Lean module and data file are digested at the
  conventional paths and the theorem is bound to `proof/Proof.lean` and its verifier record.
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
GENERATED_RULES_SCHEMA = "conveyor.generated-rules-certificate/v1"
STANDARD_AXIOMS = {"propext", "Classical.choice", "Quot.sound"}
THEORY_PREFIX = "proof/lean/Conveyor/Domain/"
IMPLEMENTATION_PREFIX = "crates/proof-core/src/"
PROOF_FILES = (
    "proof/Proof.lean",
    "proof/extracted/ProofCore.lean",
    "proof/lean/Conveyor/Domain/Board.lean",
    "proof/lean/Conveyor/Domain/Approval.lean",
    "proof/lean/Conveyor/Rules/VerifyRoute.lean",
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


# ── per-(verify, theory) compiled-contract checks ───────────────────────────────────────────

def _check_svc_10_2_contract(clauses: dict) -> list[str]:
    errors: list[str] = []
    refused = clauses.get("refused", {})
    if str(refused.get("args", {}).get("status")) != "409":
        errors.append("refused clause is not 409")
    if "row_unchanged" not in clauses:
        errors.append("row_unchanged clause is missing")
    return errors


def _check_svc_08_2_contract(clauses: dict) -> list[str]:
    errors: list[str] = []
    refused = clauses.get("refused")
    refused_args = refused.get("args", {}) if isinstance(refused, dict) else {}
    if str(refused_args.get("status")) != "409":
        errors.append("refused clause is not 409")
    if refused_args.get("code") != "conflict":
        errors.append("refused clause code is not conflict")
    row_count = clauses.get("row_count")
    row_count_args = row_count.get("args", {}) if isinstance(row_count, dict) else {}
    if (
        row_count_args.get("count") != 0
        or row_count_args.get("entity") != "approval_decision"
    ):
        errors.append("row_count clause is not count 0 approval_decision")
    return errors


CONTRACT_THEORY_CHECKS = {
    ("svc-10.2", "proof/lean/Conveyor/Domain/Board.lean"): _check_svc_10_2_contract,
    ("svc-08.2", "proof/lean/Conveyor/Domain/Approval.lean"): _check_svc_08_2_contract,
}


# ── shared validation helpers ───────────────────────────────────────────────────────────────

def _validated_path(
    root: Path, rel: object, prefix: str, field: str
) -> tuple[Path | None, str | None]:
    if not isinstance(rel, str) or not rel:
        return None, f"{field} path is missing"
    candidate = Path(rel)
    if candidate.is_absolute() or ".." in candidate.parts or not rel.startswith(prefix):
        return None, f"{field} must live under {prefix}"
    path = root / rel
    if not path.is_file():
        return None, f"{rel} is missing"
    return path, None


def _check_axioms(cert: dict, errors: list[str]) -> list[str] | None:
    axioms = cert.get("axioms")
    if not isinstance(axioms, list) or not all(isinstance(a, str) for a in axioms):
        errors.append("axioms must be a list of strings")
        return None
    nonstandard = sorted(a for a in axioms if a not in STANDARD_AXIOMS)
    if nonstandard:
        errors.append(f"non-standard axioms: {', '.join(nonstandard)}")
    return axioms


def _check_proof_files(root: Path, verifier, errors: list[str]) -> None:
    for rel in PROOF_FILES:
        path = root / rel
        if not path.is_file():
            errors.append(f"{rel} is missing")
            continue
        if verifier is not None:
            reasons = verifier.source_reasons(path.read_text(encoding="utf-8"))
            if reasons:
                errors.append(f"{rel} is not a valid proof source: {', '.join(reasons)}")


def _check_checker(root: Path, cert: dict, errors: list[str]) -> None:
    lean_toolchain = root / "proof/lean-toolchain"
    checker = cert.get("checker")
    if not isinstance(checker, dict):
        errors.append("checker identity is missing")
        return
    if lean_toolchain.is_file():
        expected_toolchain = lean_toolchain.read_text(encoding="utf-8").strip()
        if checker.get("lean_toolchain") != expected_toolchain:
            errors.append("checker lean_toolchain does not match proof/lean-toolchain")
    if checker.get("verifier") != "proof/scripts/verify-lean.py":
        errors.append("checker verifier is not proof/scripts/verify-lean.py")


def _check_theorem_and_record(
    root: Path,
    cert: dict,
    verifier,
    verifier_record: Path | None,
    axioms: list[str] | None,
    errors: list[str],
) -> None:
    theorem = cert.get("theorem")
    if not isinstance(theorem, str) or not theorem:
        errors.append("theorem name is missing")
        return
    if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_'.]*", theorem):
        errors.append("theorem name is not a Lean identifier")
        return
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
            relative = (
                record_path.relative_to(root)
                if record_path.is_relative_to(root)
                else record_path
            )
            errors.append(f"verifier record for {theorem} is missing: {relative}")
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


def _digest_matches(root: Path, field: str, rel: str, cert: dict, errors: list[str]) -> None:
    path = root / rel
    if not path.is_file():
        errors.append(f"{rel} is missing")
        return
    if cert.get(field) != digest(path):
        errors.append(f"{field} does not match {rel}")


def _pascal_rule_name(name: str) -> str:
    parts = [part for part in re.split(r"[_\-]+", name) if part]
    return "".join(part[:1].upper() + part[1:] for part in parts)


# ── schema branches ─────────────────────────────────────────────────────────────────────────

def _verify_acceptance_certificate(
    root: Path, cert: dict, verifier_record: Path | None
) -> list[str]:
    errors: list[str] = []
    verify_id = cert.get("verify")
    if not isinstance(verify_id, str) or not verify_id:
        errors.append("verify id is missing")
        return errors
    if cert.get("grade") != "refined" or cert.get("method") != "aeneas":
        errors.append("grade must be refined with method aeneas")
    axioms = _check_axioms(cert, errors)

    verifier, verifier_error = load_verifier(root)
    if verifier is None:
        errors.append(verifier_error or "verifier module is unavailable")

    _check_proof_files(root, verifier, errors)
    _check_theorem_and_record(root, cert, verifier, verifier_record, axioms, errors)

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
        theory = cert.get("theory")
        check = CONTRACT_THEORY_CHECKS.get((verify_id, theory))
        for contract in contracts.get("contracts", []):
            if contract.get("verify") == verify_id:
                action = cert.get("action")
                if contract.get("action") != action:
                    errors.append("action does not match the compiled contract")
                clauses = {c.get("name"): c for c in contract.get("then", [])}
                if check is None:
                    errors.append(
                        f"no contract theory check for scenario {verify_id} "
                        f"with theory {theory!r}"
                    )
                else:
                    errors.extend(check(clauses))

    _digest_matches(root, "proof_digest", "proof/Proof.lean", cert, errors)
    _digest_matches(
        root, "extracted_digest", "proof/extracted/ProofCore.lean", cert, errors
    )
    theory_path, theory_error = _validated_path(
        root, cert.get("theory"), THEORY_PREFIX, "theory"
    )
    if theory_error is not None:
        errors.append(theory_error)
    elif cert.get("theory_digest") != digest(theory_path):
        errors.append(f"theory_digest does not match {cert.get('theory')}")
    implementation_path, implementation_error = _validated_path(
        root, cert.get("implementation"), IMPLEMENTATION_PREFIX, "implementation"
    )
    if implementation_error is not None:
        errors.append(implementation_error)
    elif cert.get("implementation_digest") != digest(implementation_path):
        errors.append(
            f"implementation_digest does not match {cert.get('implementation')}"
        )

    _check_checker(root, cert, errors)
    return errors


def _verify_generated_rules_certificate(
    root: Path, cert: dict, verifier_record: Path | None
) -> list[str]:
    errors: list[str] = []
    name = cert.get("name")
    if not isinstance(name, str) or not name:
        errors.append("name is missing")
        name = None
    elif not re.fullmatch(r"[A-Za-z][A-Za-z0-9_-]*", name):
        errors.append("name is not a valid rule name")
        name = None
    if cert.get("grade") != "refined" or cert.get("method") != "generated-rules":
        errors.append("grade must be refined with method generated-rules")
    axioms = _check_axioms(cert, errors)

    verifier, verifier_error = load_verifier(root)
    if verifier is None:
        errors.append(verifier_error or "verifier module is unavailable")

    _check_proof_files(root, verifier, errors)
    _check_theorem_and_record(root, cert, verifier, verifier_record, axioms, errors)
    _check_checker(root, cert, errors)

    if name is not None:
        lean_name = _pascal_rule_name(name)
        digest_fields = {
            "table_digest": f"proof/rules/{name}.toml",
            "lean_digest": f"proof/lean/Conveyor/Rules/{lean_name}.lean",
            "data_digest": f"proof/rules/{name}.json",
            "proof_digest": "proof/Proof.lean",
        }
        for field, rel in digest_fields.items():
            _digest_matches(root, field, rel, cert, errors)
    return errors


def verify_certificate(
    root: Path,
    cert_path: Path,
    verifier_record: Path | None = None,
) -> list[str]:
    try:
        cert = json.loads(cert_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        return [f"cannot read certificate {cert_path}: {error}"]

    schema = cert.get("schema")
    if schema == GENERATED_RULES_SCHEMA:
        return _verify_generated_rules_certificate(root, cert, verifier_record)
    if schema != SCHEMA:
        return [f"schema is not {SCHEMA}"]
    return _verify_acceptance_certificate(root, cert, verifier_record)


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
