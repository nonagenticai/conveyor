#!/usr/bin/env python3
"""The S14 independent-deployment cutover gate as an executable instrument.

`acceptance/programme/S14.toml` declares the gate:

    S14 is accepted when the native gate passes — every used id in `parity/native.tsv`
    resolves to an `action:`, `test:`, `replacement:` or `dropped:` disposition and the
    check refuses a missing or unknown row — the plan records `docs/cutover/` as absent at
    HEAD and the R0–R7 cutover receipts stay NOT PROVEN under the owner's 2026-11-22
    residual decision.

This script binds every clause of that gate to the named executable checks in the repository
that prove it, executes the native parity map and its missing/unknown-row refusals, proves the
cutover receipt gap is recorded rather than asserted, and can validate the recorded
fresh-evidence receipt.

The older gate text required the R0–R7 cutover receipts to exist while the rewritten plan
records `docs/cutover/` absent at HEAD; the owner's 2026-11-22 residual decision (register item
`U5-RESIDUAL-S14`) records the receipts as NOT PROVEN and accepts the surviving instruments.
The gate above states that measured outcome instead of asserting an absent receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing executable checks,
               every named check exists, the native gate passes and refuses a missing or
               unknown row, the plan records the cutover absence and residual decision, and
               the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S14.json` records
               this check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path


def _load_gate_evidence():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", Path(__file__).resolve().parent / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


gate_evidence = _load_gate_evidence()


def _gate_prefix() -> str:
    return str(globals().get("CHECK_ID") or Path(__file__).name)


def _gate_binding_payload() -> dict:
    return gate_evidence.binding_payload(
        globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
    )


def _emit_gate_binding() -> int:
    try:
        payload = _gate_binding_payload()
    except Exception as error:
        print(f"{_gate_prefix()}: cannot compute binding: {error}", file=sys.stderr)
        return 1
    print(json.dumps(payload, indent=2, sort_keys=True))
    return 0

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "S14.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S14.json"
CHECK_ID = "S14-cutover-gate"
PLAN = ROOT / "docs" / "plans" / "slices" / "S14-cutover.md"
PARITY = ROOT / "scripts" / "check-parity.py"
NATIVE = ROOT / "parity" / "native.tsv"
CONTRACT = ROOT / "parity" / "parity.yaml"
SCHEMA = ROOT / "parity" / "schema.json"
SUMMARY = ROOT / "parity" / "SUMMARY.md"
SNAPSHOT_DATA = ROOT / "docs" / "design" / "data"
REGISTER_BODY = (
    ROOT
    / "docs"
    / "evidence"
    / "rework"
    / "batch"
    / "tranche-11"
    / "S14-bodies"
    / "S14"
    / "project-registers.md"
)

#: the manifest gate, clause by clause, and the (file, symbol) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "S14 is accepted when the native gate passes": (
        ("scripts/check-parity.py", "main"),
        (
            "scripts/ci/tests/test_audit_s14.py",
            "test_declared_gate_is_discharged_by_an_executable_check",
        ),
    ),
    (
        "every used id in `parity/native.tsv` resolves to an `action:`, `test:`, "
        "`replacement:` or `dropped:` disposition and the check refuses a missing or unknown row"
    ): (
        ("scripts/check-parity.py", "validate"),
        (
            "scripts/ci/tests/test_audit_s14.py",
            "test_native_gate_refuses_missing_and_unknown_row",
        ),
    ),
    (
        "the plan records `docs/cutover/` as absent at HEAD and the R0–R7 cutover receipts "
        "stay NOT PROVEN under the owner's 2026-11-22 residual decision."
    ): (
        (
            "scripts/ci/tests/test_audit_s14.py",
            "test_cutover_absence_and_owner_residual_decision_are_recorded",
        ),
    ),
}

#: the file-qualified checks a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s14-cutover-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"s14-cutover-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' and em-dash boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in re.split(r"[;—]", gate) if part.strip()]


def defined_symbols(source: str) -> set[str]:
    """Every top-level or method `def name(` in a Python source file."""
    return set(re.findall(r"(?m)^\s*(?:async\s+)?def\s+(\w+)\s*\(", source))


def load_module(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def parity_problems() -> list[str]:
    """The native gate passes and refuses a missing or unknown used row."""
    problems: list[str] = []
    if not NATIVE.is_file():
        return ["parity/native.tsv is missing"]
    for args, marker in (
        (["--self-test"], "parity self-test: PASS"),
        (["--require-native"], "native map present"),
    ):
        completed = subprocess.run(
            [sys.executable, "-I", str(PARITY), *args],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=False,
        )
        if completed.returncode != 0:
            problems.append(
                f"scripts/check-parity.py {' '.join(args)} exited {completed.returncode}: "
                f"{completed.stderr.strip() or completed.stdout.strip()}"
            )
        elif marker not in completed.stdout:
            problems.append(
                f"scripts/check-parity.py {' '.join(args)} did not report {marker!r}"
            )
    try:
        parity = load_module("check_parity_s14", PARITY)
        rows = json.loads(read_text(CONTRACT))
        schema = json.loads(read_text(SCHEMA))
        contract_sha = hashlib.sha256(CONTRACT.read_bytes()).hexdigest()
        recorded_sha = parity.signed_sha(read_text(SUMMARY))
        native_rows = parity.load_native(NATIVE)
        used_ids = {row["id"] for row in rows if row.get("status") == "used"}
        native_ids = {row["id"] for row in native_rows}
        if native_ids != used_ids:
            problems.append("native.tsv does not carry exactly the used parity ids")
        missing_row = next(
            (row for row in native_rows if row["id"] == sorted(used_ids)[0]), None
        )
        if missing_row is None:
            problems.append("native.tsv carries no row for the first used id")
        else:
            dropped = [row for row in native_rows if row["id"] != missing_row["id"]]
            errors = parity.validate(
                rows, schema, recorded_sha, contract_sha, dropped, require_native=True
            )
            if not any("is missing" in error for error in errors):
                problems.append("check-parity does not refuse a missing native row")
        unknown = native_rows + [
            {
                "id": "P-9999",
                "surface": "GET /api/unknown",
                "native": "dropped:unknown-row",
                "reference": "fixture for the unknown-row refusal",
            }
        ]
        errors = parity.validate(
            rows, schema, recorded_sha, contract_sha, unknown, require_native=True
        )
        if not any("non-used" in error for error in errors):
            problems.append("check-parity does not refuse an unknown native row")
    except Exception as error:  # pragma: no cover - a broken parity module is a finding
        problems.append(f"could not exercise scripts/check-parity.py: {error}")
    return problems


def owner_residual_problems() -> list[str]:
    """The owner's 2026-11-22 residual decision is recorded, never an invented receipt."""
    problems: list[str] = []
    if REGISTER_BODY.is_file():
        text = read_text(REGISTER_BODY)
        if '"code": "U5-RESIDUAL-S14"' not in text:
            problems.append(f"{REGISTER_BODY.relative_to(ROOT)} carries no U5-RESIDUAL-S14 item")
        if '"status": "accepted"' not in text:
            problems.append(
                f"{REGISTER_BODY.relative_to(ROOT)} does not record U5-RESIDUAL-S14 accepted"
            )
        if "NOT PROVEN" not in text:
            problems.append(
                f"{REGISTER_BODY.relative_to(ROOT)} does not record the receipts NOT PROVEN"
            )
        if "R0" not in text:
            problems.append(
                f"{REGISTER_BODY.relative_to(ROOT)} does not name the R0–R7 receipts"
            )
    else:
        problems.append(f"{REGISTER_BODY.relative_to(ROOT)} is missing")
    artefacts = SNAPSHOT_DATA / "artefacts.json"
    if artefacts.is_file():
        documents = json.loads(read_text(artefacts)).get("documents", [])
        published = [
            row
            for row in documents
            if "S14 cutover residual" in str(row.get("title") or "")
            and row.get("published_at")
        ]
        if not published:
            problems.append(
                "the snapshot carries no published 'Owner decision - S14 cutover residual' document"
            )
    msp = SNAPSHOT_DATA / "msp.json"
    if msp.is_file():
        items = json.loads(read_text(msp)).get("register_items", [])
        accepted = [
            row
            for row in items
            if row.get("code") == "U5-RESIDUAL-S14" and row.get("status") == "accepted"
        ]
        if not accepted:
            problems.append(
                "the snapshot carries no accepted U5-RESIDUAL-S14 register item"
            )
    return problems


def cutover_problems() -> list[str]:
    """The plan records docs/cutover absent at HEAD and the receipts NOT PROVEN."""
    problems: list[str] = []
    if (ROOT / "docs" / "cutover").exists():
        problems.append("docs/cutover exists; the plan records it as absent at HEAD")
    completed = subprocess.run(
        ["git", "cat-file", "-e", "HEAD:docs/cutover"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode == 0:
        problems.append("docs/cutover exists at HEAD; the plan records it as absent")
    if not PLAN.is_file():
        problems.append("docs/plans/slices/S14-cutover.md is missing")
    else:
        text = read_text(PLAN)
        for needle in (
            "There is no `docs/cutover/` tree",
            "recorded as unmet, never asserted",
            "never committed",
        ):
            if needle not in text:
                problems.append(f"docs/plans/slices/S14-cutover.md does not record {needle!r}")
    problems.extend(owner_residual_problems())
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named check defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no executable check")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    cache: dict[str, set[str]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no executable check")
        for path, name in entries:
            if path not in cache:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    cache[path] = set()
                else:
                    cache[path] = defined_symbols(read_text(file_path))
            if name not in cache[path]:
                problems.append(f"{name} is not defined in {path}")
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this check into its gate_checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-s14-cutover-gate.py" not in str(
        rows[0].get("command")
    ) or "--self-test" not in str(rows[0].get("command")):
        problems.append(f"{CHECK_ID} does not run check-s14-cutover-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = (
        mapping_problems()
        + binding_problems()
        + parity_problems()
        + cutover_problems()
    )
    if problems:
        for problem in problems:
            print(f"s14-cutover-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s14-cutover-gate: {len(CLAUSES)} clauses and {len(TESTS)} checks are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s14-cutover-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S14",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s14-cutover-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [
        row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID
    ]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"s14-cutover-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s14-cutover-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} checks"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument(
        "--self-test", action="store_true", help="check the gate mapping and proofs without cargo"
    )
    mode.add_argument("--check", action="store_true", help="validate the fresh-evidence receipt")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check()




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_mapping_problems = mapping_problems


def mapping_problems(*args, **kwargs):
    problems = list(_gate_original_mapping_problems(*args, **kwargs))
    root = kwargs.get("root") or globals().get("ROOT") or Path(__file__).resolve().parent.parent
    try:
        problems.extend(
            gate_evidence.ignored_test_problems(
                root, gate_evidence.mapped_refs(globals())
            )
        )
    except OSError:
        pass
    return problems

_gate_original_check = check


def check(*args, **kwargs):
    problems = list(
        gate_evidence.project_receipt_problems(
            globals().get("ROOT", Path(__file__).resolve().parent.parent), globals()
        )
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    return _gate_original_check(*args, **kwargs)

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if False and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if False is False and "--evidence" in args:
        index = args.index("--evidence")
        if index + 1 < len(args):
            evidence_path = args[index + 1]
            args = args[:index] + args[index + 2:]
        else:
            args = args[:index]
    if evidence_path is not None:
        globals()["EVIDENCE"] = Path(evidence_path)
    if _GATE_MAIN_TAKES_ARGV:
        return _gate_original_main(args if argv is not None else args)
    saved_argv = sys.argv
    sys.argv = [saved_argv[0], *args]
    try:
        return _gate_original_main()
    finally:
        sys.argv = saved_argv


if __name__ == "__main__":
    raise SystemExit(main())
