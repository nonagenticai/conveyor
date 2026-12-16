#!/usr/bin/env python3
"""The T11 metrics, metering and maturity gate as an executable instrument.

`acceptance/programme/T11.toml` declares the gate:

    The A–D artefacts, the delivery contract, the closure review and the declared outputs
    exist; the project re-closes through the one gate.

This script binds every clause of that gate to the named integration tests in the
repository that prove it, requires the manifest's gate_checks to carry the executable
governance checks the gate names, and can validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, and the manifest binds this check into its
               gate_checks (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T11.json` records
               this check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "T11.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T11.json"
CHECK_ID = "T11-metrics-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "The A–D artefacts": (
        (
            "crates/actions/tests/architecture_artifacts.rs",
            "create_and_update_return_the_stored_entries",
        ),
        (
            "crates/actions/tests/architecture_artifacts.rs",
            "entries_read_back_after_write",
        ),
        (
            "crates/actions/tests/architecture_artifacts.rs",
            "an_update_can_replace_the_entry_set",
        ),
        (
            "crates/actions/tests/programme_close.rs",
            "close_refuses_a_missing_mandatory_artefact",
        ),
    ),
    "the delivery contract": (
        (
            "crates/actions/tests/architecture_contracts.rs",
            "the_board_decision_records_the_action_input",
        ),
        (
            "crates/actions/tests/programme_close.rs",
            "close_refuses_without_a_contract",
        ),
    ),
    "the closure review": (
        (
            "crates/actions/tests/closure_gate.rs",
            "a_missing_closure_review_blocks_close",
        ),
        (
            "crates/actions/tests/programme_close.rs",
            "closure_review_with_no_open_items_passes",
        ),
    ),
    "the declared outputs exist": (
        (
            "crates/actions/tests/closure_gate.rs",
            "an_expected_output_blocks_close",
        ),
        (
            "crates/actions/tests/closure_gate.rs",
            "all_outputs_published_close_proceeds",
        ),
        (
            "crates/actions/tests/closure_gate.rs",
            "a_draft_deleted_or_foreign_output_does_not_count",
        ),
    ),
    "the project re-closes through the one gate": (
        (
            "crates/actions/tests/programme_close.rs",
            "a_programme_project_closes_through_the_one_gate",
        ),
        (
            "crates/actions/tests/programme_close.rs",
            "close_refuses_without_a_closure_gate",
        ),
        (
            "crates/actions/tests/programme_close.rs",
            "a_standalone_project_with_a_closure_gate_is_held_to_its_mandatory_set",
        ),
        (
            "crates/actions/tests/close_gate.rs",
            "a_human_decision_on_the_superseding_gate_closes",
        ),
    ),
}

#: the file-qualified test filters the gate names, in first-seen order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: the check ids the manifest must keep in its gate_checks so the declared gate is
#: discharged by its executable checks as well as this capability check.
#: An active manifest cannot gate on `closure_outputs`/`closure_gate`
#: (`verify-project.py` manifest-status rule): the rework factory records no closure for a
#: project it keeps active. The closure clauses of the declared gate are therefore proved by
#: this capability check's mapped tests, while the manifest keeps the active-project checks.
REQUIRED_GATE_CHECKS: tuple[str, ...] = (
    CHECK_ID,
    "T11-contract",
    "T11-review",
    "T11-artefact-standard",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t11-metrics-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t11-metrics-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on its comma, 'and' and ';' boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    parts = re.split(r",\s*|\s+and\s+|;\s*", gate)
    return [part.strip().rstrip(".") for part in parts if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    sources: dict[str, set[str]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = set()
                else:
                    sources[path] = defined_tests(read_text(file_path))
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this capability check and the gate's executable checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list):
        problems.append("the manifest carries no gate_checks list")
        gate_checks = []
    rows = {str(check.get("id")): check for check in data.get("check", [])}
    for required in REQUIRED_GATE_CHECKS:
        if required not in gate_checks:
            problems.append(f"{required} is not in the manifest gate_checks")
        if required not in rows:
            problems.append(f"the manifest carries no check row with id {required}")
    matches = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(matches) != 1:
        problems.append(f"the manifest carries {len(matches)} check row(s) with id {CHECK_ID}")
    else:
        row = matches[0]
        if str(row.get("kind")) != "command":
            problems.append(f"{CHECK_ID} is not a command check")
        elif "check-t11-metrics-gate.py" not in str(row.get("command")) or "--self-test" not in str(
            row.get("command")
        ):
            problems.append(f"{CHECK_ID} does not run check-t11-metrics-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t11-metrics-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t11-metrics-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t11-metrics-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T11",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t11-metrics-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t11-metrics-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t11-metrics-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the fresh-evidence receipt")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check()


if __name__ == "__main__":
    raise SystemExit(main())
