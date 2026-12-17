#!/usr/bin/env python3
"""Verify one Lean theorem with an axiom check (#2649 P3).

The HTTP prover currently treats `sorry`, custom `axiom` declarations and `native_decide` as
valid (exit 0, warnings only) and returns no axiom evidence. This wrapper is the honest check
the bridge uses until that service is fixed:

1. reject forbidden constructs in the source (`sorry`, `admit`, an `axiom` declaration,
   `native_decide`, `bv_decide`) outside comments;
2. append `#print axioms <theorem>`, run the Lean command and require exit 0;
3. parse the `#print axioms` line and accept only the standard kernel axioms
   (`propext`, `Classical.choice`, `Quot.sound`). Any other axiom (`sorryAx`, a custom axiom,
   `Lean.ofReduceBool`, a per-proof native axiom) is refused and named.

The verifier also emits the verifier record the acceptance certificate checker consumes
(`--record PATH`): the verdict plus sha256 digests of the proof, theory, extracted module,
toolchain, verifier and checked slice source, and the checker identity. A record whose digests
do not match the tree is stale and is refused by `scripts/proof/certificate.py --check`.

Usage:
  python3 proof/scripts/verify-lean.py --theorem NAME [--lean-cmd "lake env lean"] FILE
  python3 proof/scripts/verify-lean.py --theorem NAME --lean-cmd "fake-lean" FILE
  python3 proof/scripts/verify-lean.py --theorem NAME --record proof/verifier/NAME.json FILE

Exit 0 valid, 1 invalid, 2 usage/invocation error. Prints one JSON object to stdout.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shlex
import subprocess
import sys
import tempfile
from pathlib import Path

STANDARD_AXIOMS = {"propext", "Classical.choice", "Quot.sound"}
RECORD_SCHEMA = "conveyor.lean-verifier-record/v1"
# Every Lean input the `svc_10_2_holds` check and its certificate depend on. The record's
# digests bind the check to this exact tree; any edit makes the record stale.
RECORD_FILES = (
    "proof/Proof.lean",
    "proof/extracted/ProofCore.lean",
    "proof/lean/Conveyor/Domain/Board.lean",
    "proof/lean/Conveyor/Domain/Approval.lean",
    "proof/lean/Conveyor/Rules/VerifyRoute.lean",
    "proof/lean/Conveyor/Scenarios.lean",
    "proof/generated/Spec.lean",
    "proof/lakefile.lean",
    "proof/lean-toolchain",
    "proof/scripts/verify-lean.py",
    "proof/verify/slice_import.lean",
)
FORBIDDEN_TOKENS = ("sorry", "admit", "native_decide", "bv_decide")
AXIOM_DECL_RE = re.compile(r"^\s*(?:private\s+|protected\s+)?axiom\s+", re.MULTILINE)
DEPENDS_RE = re.compile(r"depends on axioms:\s*\[([^\]]*)\]")
NO_AXIOMS_RE = re.compile(r"does not depend on any axioms")


def strip_comments(source: str) -> str:
    """Remove `--` line comments and nested `/- ... -/` block comments for token scanning."""
    out: list[str] = []
    i = 0
    depth = 0
    n = len(source)
    while i < n:
        two = source[i : i + 2]
        if depth == 0 and two == "--":
            j = source.find("\n", i)
            i = n if j == -1 else j
            continue
        if two == "/-":
            depth += 1
            i += 2
            continue
        if depth > 0 and two == "-/":
            depth -= 1
            i += 2
            continue
        if depth == 0:
            out.append(source[i])
        i += 1
    return "".join(out)


def source_reasons(source: str) -> list[str]:
    code = strip_comments(source)
    reasons: list[str] = []
    if AXIOM_DECL_RE.search(code):
        reasons.append("source declares an axiom")
    for token in FORBIDDEN_TOKENS:
        if re.search(rf"(?<![A-Za-z0-9_.]){re.escape(token)}(?![A-Za-z0-9_.])", code):
            reasons.append(f"source uses {token}")
    return reasons


def parse_axioms(output: str) -> list[str] | None:
    """The axiom list `#print axioms` reported, or None when the report is absent."""
    match = DEPENDS_RE.search(output)
    if match:
        body = match.group(1).strip()
        if not body:
            return []
        return [part.strip() for part in body.split(",") if part.strip()]
    if NO_AXIOMS_RE.search(output):
        return []
    return None


def theorem_declared(source: str, theorem: str) -> bool:
    """True only for an exact top-level `theorem <name>` declaration outside comments."""
    code = strip_comments(source)
    pattern = re.compile(
        rf"^\s*(?:private\s+|protected\s+)?theorem\s+{re.escape(theorem)}(?![A-Za-z0-9_'])",
        re.MULTILINE,
    )
    return bool(pattern.search(code))


def file_digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def tree_digests(root: Path) -> dict[str, str]:
    digests: dict[str, str] = {}
    for rel in RECORD_FILES:
        path = root / rel
        if not path.is_file():
            raise FileNotFoundError(f"proof dependency is missing: {rel}")
        digests[rel] = file_digest(path)
    return digests


def build_record(root: Path, theorem: str, verdict: dict, source: str) -> dict:
    toolchain_path = root / "proof/lean-toolchain"
    toolchain = (
        toolchain_path.read_text(encoding="utf-8").strip()
        if toolchain_path.is_file()
        else ""
    )
    return {
        "schema": RECORD_SCHEMA,
        "theorem": theorem,
        "valid": bool(verdict.get("valid")),
        "axioms": list(verdict.get("axioms") or []),
        "reasons": list(verdict.get("reasons") or []),
        "source_sha256": hashlib.sha256(source.encode("utf-8")).hexdigest(),
        "checker": {
            "lean_toolchain": toolchain,
            "verifier": "proof/scripts/verify-lean.py",
        },
        "digests": tree_digests(root),
    }


def write_record(root: Path, record_path: Path, record: dict) -> Path:
    path = record_path if record_path.is_absolute() else root / record_path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(record, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    return path


def record_errors(record: object, root: Path, theorem: str) -> list[str]:
    """Why a verifier record is not a fresh, valid `#print axioms` check for `root`."""
    if not isinstance(record, dict):
        return ["verifier record is not a JSON object"]
    errors: list[str] = []
    if record.get("schema") != RECORD_SCHEMA:
        errors.append(f"verifier record schema is not {RECORD_SCHEMA}")
    if record.get("theorem") != theorem:
        errors.append(
            f"verifier record is for theorem {record.get('theorem')!r}, not {theorem!r}"
        )
    if record.get("valid") is not True:
        errors.append("verifier record is not valid")
    reasons = record.get("reasons")
    if not isinstance(reasons, list) or reasons:
        errors.append("verifier record carries failure reasons")
    axioms = record.get("axioms")
    if not isinstance(axioms, list) or not all(isinstance(a, str) for a in axioms):
        errors.append("verifier record axioms must be a list of strings")
    else:
        nonstandard = sorted(a for a in axioms if a not in STANDARD_AXIOMS)
        if nonstandard:
            errors.append(
                "verifier record has non-standard axioms: " + ", ".join(nonstandard)
            )
    source_path = root / "proof/verify/slice_import.lean"
    if not source_path.is_file():
        errors.append("proof/verify/slice_import.lean is missing")
    elif record.get("source_sha256") != file_digest(source_path):
        errors.append(
            "verifier record is stale: proof/verify/slice_import.lean digest does not match the tree"
        )
    checker = record.get("checker")
    if not isinstance(checker, dict):
        errors.append("verifier record checker identity is missing")
    else:
        if checker.get("verifier") != "proof/scripts/verify-lean.py":
            errors.append("verifier record verifier is not proof/scripts/verify-lean.py")
        toolchain_path = root / "proof/lean-toolchain"
        if toolchain_path.is_file():
            expected_toolchain = toolchain_path.read_text(encoding="utf-8").strip()
            if checker.get("lean_toolchain") != expected_toolchain:
                errors.append("verifier record lean_toolchain does not match proof/lean-toolchain")
    digests = record.get("digests")
    if not isinstance(digests, dict):
        errors.append("verifier record digests are missing")
    else:
        for rel in RECORD_FILES:
            path = root / rel
            if not path.is_file():
                errors.append(f"{rel} is missing")
                continue
            if digests.get(rel) != file_digest(path):
                errors.append(f"verifier record is stale: {rel} digest does not match the tree")
    return errors


def verify(source: str, theorem: str, lean_cmd: str) -> dict:
    reasons = source_reasons(source)
    if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_'.]*", theorem):
        return {
            "valid": False,
            "theorem": theorem,
            "axioms": [],
            "reasons": ["theorem name is not a Lean identifier"],
        }

    with tempfile.TemporaryDirectory(prefix="verify-lean-") as tmp:
        path = Path(tmp) / "Check.lean"
        path.write_text(f"{source}\n\n#print axioms {theorem}\n", encoding="utf-8")
        command = [*shlex.split(lean_cmd), str(path)]
        try:
            proc = subprocess.run(
                command,
                capture_output=True,
                text=True,
                timeout=120,
                check=False,
            )
        except FileNotFoundError:
            return {
                "valid": False,
                "theorem": theorem,
                "axioms": [],
                "reasons": [f"Lean command not found: {lean_cmd}"],
            }
        except subprocess.TimeoutExpired:
            return {
                "valid": False,
                "theorem": theorem,
                "axioms": [],
                "reasons": ["Lean check timed out after 120s"],
            }

    combined = f"{proc.stdout}\n{proc.stderr}"
    axioms = parse_axioms(combined)
    if proc.returncode != 0:
        detail = (proc.stderr or proc.stdout).strip().splitlines()
        reasons.append(
            "Lean exited " + str(proc.returncode) + (f": {detail[0]}" if detail else "")
        )
    if axioms is None:
        reasons.append("no `#print axioms` report in Lean output")
    else:
        nonstandard = [axiom for axiom in axioms if axiom not in STANDARD_AXIOMS]
        for axiom in nonstandard:
            reasons.append(f"non-standard axiom: {axiom}")

    return {
        "valid": not reasons,
        "theorem": theorem,
        "axioms": axioms if axioms is not None else [],
        "reasons": reasons,
    }


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--theorem", required=True)
    parser.add_argument("--lean-cmd", default="lake env lean")
    parser.add_argument("--record", type=Path, default=None)
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[2],
        help="repository root holding proof/ (default: two levels above this script)",
    )
    parser.add_argument("source", type=Path)
    args = parser.parse_args(argv)
    try:
        source = args.source.read_text(encoding="utf-8")
    except OSError as error:
        print(json.dumps({"valid": False, "reasons": [f"cannot read source: {error}"]}))
        return 2
    verdict = verify(source, args.theorem, args.lean_cmd)
    if args.record is not None:
        try:
            record = build_record(args.root.resolve(), args.theorem, verdict, source)
            write_record(args.root.resolve(), args.record, record)
        except OSError as error:
            print(
                json.dumps(
                    {
                        "valid": False,
                        "reasons": [f"cannot write verifier record: {error}"],
                    },
                    sort_keys=True,
                )
            )
            return 2
    print(json.dumps(verdict, sort_keys=True))
    return 0 if verdict["valid"] else 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
