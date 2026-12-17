#!/usr/bin/env python3
"""The T2 decision-ladder gate as an executable instrument.

docs/SPEC_V2.md §12 declares T2 (Decision ladder) done when "a rule, a laya decision and a
human decision produce the same audit shape; a tenant refinement changes a threshold without
a code change; every decision pins the refinement and laya config versions; a generated draft
cannot transition a card". `acceptance/programme/T2.toml` carries that gate verbatim. This
script binds every clause to the named real-Postgres tests that prove it, checks that each
named test is actually defined as a test in its file, and can validate a SHA-bound recorded
run. It never runs cargo: the compile/test verdict is the repository's CI.

Modes:
  --self-test  assert every gate clause maps to named defined tests (no cargo)
  --check      validate a recorded run's SHA, file digests and named tests

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "T2.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T2-gate.json"

#: SPEC_V2 §12's T2 gate, clause by clause, and the (file, test) pairs that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a rule, a laya decision and a human decision produce the same audit shape": (
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_rule_a_laya_and_a_human_decision_share_one_audit_shape",
        ),
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_laya_decision_derives_its_fields_latency_and_provenance_from_the_response",
        ),
    ),
    "a tenant refinement changes a threshold without a code change": (
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_refinement_changes_a_threshold_without_a_code_change",
        ),
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_refinement_cannot_publish_without_its_gate",
        ),
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_refinement_gate_for_another_policy_cannot_authorise_this_one",
        ),
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_human_approved_refinement_gate_publishes",
        ),
        (
            "crates/actions/tests/refinement_gate.rs",
            "refinements_publish_requires_a_decision",
        ),
    ),
    "every decision pins the refinement and laya config versions": (
        (
            "crates/actions/tests/decision_ladder.rs",
            "every_decision_pins_the_refinement_and_laya_config_versions",
        ),
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_decision_pins_the_option_set_version_it_read",
        ),
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_refinement_whose_base_changed_is_refused",
        ),
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_policy_refinement_whose_base_changed_is_refused",
        ),
    ),
    "a generated draft cannot transition a card": (
        (
            "crates/actions/tests/decision_ladder.rs",
            "a_generated_draft_cannot_transition_a_card",
        ),
        (
            "crates/actions/tests/ladder_human_gate.rs",
            "only_a_human_draft_apply_decision_can_gate_a_draft",
        ),
        (
            "crates/actions/tests/ladder_human_gate.rs",
            "a_human_draft_apply_decision_and_approval_applies_the_draft",
        ),
        (
            "crates/actions/tests/ladder_human_gate.rs",
            "a_pending_approval_cannot_gate_a_draft",
        ),
        (
            "crates/actions/tests/documents_compose_gate.rs",
            "a_model_context_compose_cannot_attach_a_card",
        ),
        (
            "crates/actions/tests/documents_compose_gate.rs",
            "a_model_draft_without_the_flag_is_recognised",
        ),
        (
            "crates/actions/tests/documents_compose_gate.rs",
            "a_declared_generated_draft_cannot_attach_a_card",
        ),
        (
            "crates/actions/tests/documents_compose_gate.rs",
            "a_person_authored_output_may_attach",
        ),
    ),
}

REFS: tuple[str, ...] = tuple(
    f"{path}::{name}" for refs in CLAUSES.values() for path, name in refs
)


def canonical(clause: str) -> str:
    return " ".join(clause.split()).strip()


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest_gate(path: Path = MANIFEST) -> str:
    try:
        manifest = tomllib.loads(read_text(path))
    except FileNotFoundError:
        raise SystemExit(f"t2-decision-ladder-gate: manifest {path} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t2-decision-ladder-gate: manifest {path} is not TOML: {error}")
    gate = (manifest.get("project") or {}).get("gate")
    if not isinstance(gate, str) or not gate.strip():
        raise SystemExit(f"t2-decision-ladder-gate: {path} declares no [project].gate")
    return gate


def defined_tests(source: str) -> set[str]:
    """Every function carrying a `#[test]` / `#[tokio::test]` attribute in a Rust test file."""
    names: set[str] = set()
    armed = False
    for line in source.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("//"):
            continue
        if stripped.startswith("#["):
            if re.search(r"^#\[\s*(?:[A-Za-z_][\w:]*::)?test\b", stripped):
                armed = True
            elif re.search(r"^#\[\s*(?:[A-Za-z_][\w:]*::)?test\s*\(", stripped):
                armed = True
            continue
        match = re.match(r"^(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(", stripped)
        if match:
            if armed:
                names.add(match.group(1))
            armed = False
    return names


def validate_mapping(
    gate_text: str,
    clauses: dict[str, tuple[tuple[str, str], ...]],
    root: Path = ROOT,
) -> list[str]:
    """Problems with the clause -> test map against the manifest gate and the test files."""
    problems: list[str] = []
    manifest_clauses = [
        canonical(part) for part in gate_text.split(";") if part.strip()
    ]
    mapped = {canonical(clause): refs for clause, refs in clauses.items()}
    for clause in manifest_clauses:
        if clause not in mapped:
            problems.append(f"gate clause {clause!r} maps to no test")
    for clause, refs in clauses.items():
        name = canonical(clause)
        if name not in manifest_clauses:
            problems.append(f"clause {name!r} is not a clause of the manifest gate")
        if not refs:
            problems.append(f"clause {name!r} maps to no test")
    sources: dict[str, set[str] | None] = {}
    seen: dict[str, str] = {}
    for clause in manifest_clauses:
        refs = mapped.get(clause, ())
        if not refs:
            continue
        for path, test in refs:
            ref = f"{path}::{test}"
            if ref in seen:
                problems.append(
                    f"{ref} is mapped to both {seen[ref]!r} and {clause!r}"
                )
            seen[ref] = clause
            file_path = root / path
            if not file_path.is_file():
                problems.append(f"{path} does not exist")
                continue
            if path not in sources:
                sources[path] = defined_tests(read_text(file_path))
            if test not in (sources[path] or set()):
                problems.append(f"{test} is not a test defined in {path}")
    return problems


def digest(blob: bytes) -> str:
    return hashlib.sha256(blob).hexdigest()


def current_head(root: Path = ROOT) -> str:
    completed = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=root,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        raise SystemExit(
            f"t2-decision-ladder-gate: git rev-parse HEAD failed: {completed.stderr.strip()}"
        )
    return completed.stdout.strip()


def test_file_digests(root: Path = ROOT) -> dict[str, str]:
    paths = sorted({path for refs in CLAUSES.values() for path, _name in refs})
    return {
        path: f"sha256:{digest((root / path).read_bytes())}" for path in paths
    }


def self_test(root: Path = ROOT) -> int:
    """The gate's shape: every clause mapped, every named test defined, no duplicates."""
    problems = validate_mapping(manifest_gate(), CLAUSES, root)
    if problems:
        for problem in problems:
            print(f"t2-decision-ladder-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t2-decision-ladder-gate: {len(CLAUSES)} clauses and {len(REFS)} tests are mapped"
    )
    return 0


def check(evidence_path: Path = EVIDENCE, root: Path = ROOT) -> int:
    """Validate a recorded run against HEAD, the current test files and the named tests."""
    problems = validate_mapping(manifest_gate(), CLAUSES, root)
    if not evidence_path.is_file():
        print(
            f"t2-decision-ladder-gate: no evidence at {evidence_path}; record a CI test run",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(evidence_path))
    except json.JSONDecodeError as error:
        print(f"t2-decision-ladder-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    head = current_head(root)
    if evidence.get("commit") != head:
        problems.append(
            f"the evidence is bound to {evidence.get('commit')!r}, not HEAD {head}"
        )
    if evidence.get("filters") != list(REFS):
        problems.append("the evidence's filters are not the gate's named tests")
    if evidence.get("exit") != 0:
        problems.append(f"the recorded run exited {evidence.get('exit')!r}, not 0")
    if evidence.get("tests_passed") != list(REFS):
        problems.append("the recorded run did not pass every named test")
    recorded_files = evidence.get("test_files")
    expected_files = test_file_digests(root)
    if recorded_files != expected_files:
        problems.append("the test files have changed since the recorded run")
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", str(evidence.get("output_digest") or "")):
        problems.append("the evidence carries no sha256 output digest")
    if problems:
        for problem in problems:
            print(f"t2-decision-ladder-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t2-decision-ladder-gate: evidence at {evidence['commit']} covers all "
        f"{len(REFS)} named tests"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the recorded evidence")
    parser.add_argument(
        "--evidence",
        type=Path,
        default=EVIDENCE,
        help="recorded run JSON for --check (default docs/evidence/rework/T2-gate.json)",
    )
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check(args.evidence)


if __name__ == "__main__":
    raise SystemExit(main())
