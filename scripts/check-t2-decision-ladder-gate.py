#!/usr/bin/env python3
"""The T2 decision-ladder gate as an executable instrument.

docs/SPEC_V2.md §12 declares T2 (Decision ladder) done when "a rule, a laya decision and a
human decision produce the same audit shape; a tenant refinement changes a threshold without
a code change; every decision pins the refinement and laya config versions; a generated draft
cannot transition a card". `acceptance/programme/T2.toml` carries that gate verbatim. This
script binds every clause to the named real-Postgres tests that prove it, checks that each
named test is actually defined as a test in its file, runs them through cargo in CI (``--run``)
and validates recorded content-bound evidence (``--check``). The check never runs cargo: the
compile/test verdict is the repository's CI.

Evidence is content-bound (owner decision D3): it records the named test filters, the exit,
the tests that passed, sha256 digests of the named test files and the tested source files, and
an output digest. ``commit`` is audit metadata only and is never compared to HEAD.

Modes:
  --self-test  assert every gate clause maps to named defined tests (no cargo)
  --run        run the named tests via cargo and write content-bound evidence
  --check      validate the evidence against the current test and source file digests (no cargo)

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
from datetime import datetime, timezone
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
MANIFEST = ROOT / "acceptance" / "programme" / "T2.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T2-gate.json"
PACKAGE = "conveyor-actions"
INTEGRATION_TARGET = "integration"


def _load_evidence_lib():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", ROOT / "scripts" / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


evidence_lib = _load_evidence_lib()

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
        (
            "crates/actions/tests/t1_t2_declared_rules.rs",
            "mandatory_decisions_are_made_by_laya_and_recorded_on_the_decision_ladder",
        ),
        (
            "crates/actions/tests/t1_t2_declared_rules.rs",
            "a_low_confidence_decision_is_handed_to_a_person",
        ),
        (
            "crates/actions/tests/t1_t2_declared_rules.rs",
            "an_unavailable_project_type_decision_is_an_error_not_a_question",
        ),
        (
            "crates/actions/tests/internal_agent_runtime.rs",
            "a_configured_gate_precheck_records_a_laya_decision_with_its_pins",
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

#: the mapped test files plus the shared Rust test support module.
SUPPORT_FILE = "crates/actions/tests/support/mod.rs"
TEST_FILES: tuple[str, ...] = tuple(
    sorted({path for refs in CLAUSES.values() for path, _name in refs} | {SUPPORT_FILE})
)

#: the tested source files (ladder, refinement, compose gate and their handlers).
SOURCE_FILES: tuple[str, ...] = (
    "crates/actions/src/ladder/mod.rs",
    "crates/actions/src/ladder/laya.rs",
    "crates/actions/src/decision_case.rs",
    "crates/actions/src/documents/actions.rs",
    "crates/actions/src/documents/mod.rs",
    "crates/actions/src/control/approvals.rs",
    "crates/actions/src/control/run_create.rs",
    "crates/actions/src/board/projects.rs",
    "crates/actions/src/coach.rs",
    "crates/actions/src/ops/incidents.rs",
    "crates/actions/src/governance/requests.rs",
    "crates/actions/src/kata.rs",
    "crates/actions/src/executor/internal_agent.rs",
    "crates/actions/src/invoke.rs",
    "crates/actions/src/registry.rs",
    "crates/store/src/ladder.rs",
    "crates/store/src/seed_ladder.rs",
)


def _targets() -> dict[str, tuple[str, ...]]:
    """The named tests grouped by cargo integration-test target, in first-seen order."""
    grouped: dict[str, list[str]] = {}
    for refs in CLAUSES.values():
        for path, name in refs:
            grouped.setdefault(Path(path).stem, []).append(name)
    return {target: tuple(names) for target, names in grouped.items()}


TARGETS = _targets()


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
    problems.extend(
        evidence_lib.ignored_test_problems(root, evidence_lib.mapped_refs(globals()))
    )
    return problems


def digest(blob: bytes) -> str:
    return hashlib.sha256(blob).hexdigest()


def test_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, TEST_FILES)


def source_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, SOURCE_FILES)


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


def run(evidence_path: Path = EVIDENCE, root: Path = ROOT) -> int:
    """Run the named tests via cargo and write the content-bound evidence JSON."""
    if self_test(root) != 0:
        return 1
    commands: list[list[str]] = []
    outputs: list[str] = []
    passed_by_target: dict[str, set[str]] = {}
    exit_code = 0
    for target, names in TARGETS.items():
        # Issue #1893 merged the per-file integration binaries into one `integration` target
        # per crate; the file stem stays the module prefix of every test name.
        qualified = [f"{target}::{name}" for name in names]
        command = [
            "cargo",
            "test",
            "-p",
            PACKAGE,
            "--test",
            INTEGRATION_TARGET,
            "--",
            *qualified,
            "--exact",
        ]
        commands.append(command)
        try:
            completed = subprocess.run(
                command, cwd=root, capture_output=True, text=True, timeout=3600
            )
        except FileNotFoundError:
            print("t2-decision-ladder-gate: cargo is not on PATH", file=sys.stderr)
            return 127
        except subprocess.TimeoutExpired:
            print(
                f"t2-decision-ladder-gate: the {target} test run timed out after 3600s",
                file=sys.stderr,
            )
            return 124
        outputs.append(
            f"$ {' '.join(command)}\n{completed.stdout}{completed.stderr}"
            f"\n# exit {completed.returncode}\n"
        )
        if completed.returncode != 0 and exit_code == 0:
            exit_code = completed.returncode
        passed_by_target[target] = {
            name
            for name in names
            if re.search(
                rf"(?m)^test {re.escape(target)}::{re.escape(name)} \.\.\. ok$",
                completed.stdout,
            )
        }
        if completed.returncode != 0:
            print(
                "\n".join((completed.stdout + completed.stderr).strip().splitlines()[-20:]),
                file=sys.stderr,
            )
    passed_refs = [
        ref
        for ref in REFS
        for path, name in [ref.split("::", 1)]
        if name in passed_by_target.get(Path(path).stem, set())
    ]
    output = "".join(outputs)
    evidence = {
        "schema": evidence_lib.SCHEMA,
        "slice": "T2",
        "gate": "decision-ladder",
        "commit": evidence_lib.current_head(root),
        "commands": commands,
        "filters": list(REFS),
        "exit": exit_code,
        "tests_passed": passed_refs,
        "test_files": test_file_digests(root),
        "source_files": source_file_digests(root),
        "output_digest": evidence_lib.output_digest(output),
        "ran_at": datetime.now(timezone.utc).isoformat(),
    }
    evidence_lib.write_evidence(evidence_path, evidence)
    print(
        f"t2-decision-ladder-gate: wrote "
        f"{evidence_lib.display_path(evidence_path, root)} (exit {exit_code})"
    )
    if exit_code != 0:
        return exit_code
    missing = [ref for ref in REFS if ref not in passed_refs]
    if missing:
        print(
            "t2-decision-ladder-gate: the run did not exercise: " + ", ".join(missing),
            file=sys.stderr,
        )
        return 1
    return 0


def check(evidence_path: Path = EVIDENCE, root: Path = ROOT) -> int:
    """Validate the content-bound evidence against the current tree and named tests."""
    problems = validate_mapping(manifest_gate(), CLAUSES, root)
    if not evidence_path.is_file():
        print(
            f"t2-decision-ladder-gate: no evidence at "
            f"{evidence_lib.display_path(evidence_path, root)}; record a run with --run",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(evidence_path))
    except json.JSONDecodeError as error:
        print(f"t2-decision-ladder-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    if not isinstance(evidence, dict):
        print(
            "t2-decision-ladder-gate: the evidence is not a JSON object", file=sys.stderr
        )
        return 1
    try:
        problems.extend(
            evidence_lib.validation_problems(
                evidence,
                filters=REFS,
                test_files=test_file_digests(root),
                source_files=source_file_digests(root),
            )
        )
    except FileNotFoundError as error:
        problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"t2-decision-ladder-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t2-decision-ladder-gate: evidence at {evidence.get('commit')} covers all "
        f"{len(REFS)} named tests"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--run", action="store_true", help="run the named tests and record evidence")
    mode.add_argument("--check", action="store_true", help="validate the recorded evidence")
    parser.add_argument(
        "--evidence",
        type=Path,
        default=EVIDENCE,
        help="recorded run JSON for --check/--run (default docs/evidence/rework/T2-gate.json)",
    )
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if args.run:
        return run(args.evidence)
    return check(args.evidence)




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if False and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if True is False and "--evidence" in args:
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
