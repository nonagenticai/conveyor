#!/usr/bin/env python3
"""The T16 SOP / RDF-OWL / process-document ingestion gate as an executable instrument.

`acceptance/programme/T16.toml` declares the gate:

    a real SOP, an OWL file and a BPMN diagram are each ingested end to end; the procedure
    draft is published behind a human gate; a re-ingest creates the next draft version while
    the published row keeps its source and pack; a job bound to the procedure runs the PDDL
    steps; an unreviewed source never binds

This script binds every clause of that gate to the named tests in the repository that prove it,
and can prove that a recorded run belongs to the current HEAD and the current test files.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, and the manifest binds this check (no cargo)
  --check      validate the sha-bound recorded run under
               docs/evidence/rework/T16-sop-gate.json against HEAD and the current test files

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
MANIFEST = ROOT / "acceptance" / "programme" / "T16.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T16-sop-gate.json"
CHECK_ID = "T16-sop-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a real SOP, an OWL file and a BPMN diagram are each ingested end to end": (
        ("crates/actions/tests/sop_ingestion.rs", "a_pdf_sop_becomes_a_pddl_procedure_draft"),
        ("crates/actions/tests/sop_ingestion.rs", "an_owl_file_becomes_a_knowledge_pack"),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "a_human_bpmn_diagram_derives_the_sop_and_no_process",
        ),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "the_pm_lifecycle_is_a_human_sop_with_no_process_executor",
        ),
        ("crates/actions/tests/procedure_bpmn.rs", "a_call_activity_is_a_step_or_refused"),
    ),
    "the procedure draft is published behind a human gate": (
        ("crates/actions/tests/sop_ingestion.rs", "a_human_approval_publishes_the_procedure"),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "the_drafting_job_cannot_publish_its_own_procedure",
        ),
    ),
    (
        "a re-ingest creates the next draft version while the published row keeps its "
        "source and pack"
    ): (
        ("crates/actions/tests/procedure_versioning.rs", "a_reingest_creates_a_new_draft_version"),
        (
            "crates/actions/tests/procedure_versioning.rs",
            "the_published_procedure_keeps_its_source_and_pack",
        ),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "a_corrected_source_supersedes_the_derived_process_draft_in_place",
        ),
    ),
    "a job bound to the procedure runs the PDDL steps": (
        ("crates/actions/tests/sop_ingestion.rs", "a_bound_job_runs_the_pddl_steps"),
        ("crates/actions/tests/sop_ingestion.rs", "a_false_precondition_stops_the_run"),
    ),
    "an unreviewed source never binds": (
        ("crates/actions/tests/sop_ingestion.rs", "an_unreviewed_source_cannot_bind"),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}"
    for clause in CLAUSES.values()
    for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t16-sop-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t16-sop-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level ``async fn`` name in a test file."""
    return set(re.findall(r"(?m)^async fn (\w+)\(", source))


def digest(blob: bytes) -> str:
    return hashlib.sha256(blob).hexdigest()


def current_head() -> str:
    completed = subprocess.run(
        ["git", "rev-parse", "HEAD"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        raise SystemExit(f"t16-sop-gate: git rev-parse HEAD failed: {completed.stderr.strip()}")
    return completed.stdout.strip()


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
    seen: dict[str, str] = {}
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
            if name in seen:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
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
    elif "check-t16-sop-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t16-sop-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t16-sop-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t16-sop-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The evidence must belong to HEAD, the current test files and the named tests."""
    if not EVIDENCE.is_file():
        print(
            f"t16-sop-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; record a run at a "
            "declared sha",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t16-sop-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    if evidence.get("commit") != current_head():
        problems.append(
            f"the evidence is bound to {evidence.get('commit')!r}, not HEAD {current_head()}"
        )
    if evidence.get("filters") != list(TESTS):
        problems.append("the evidence's filters are not the gate's named tests")
    if evidence.get("exit") != 0:
        problems.append(f"the recorded run exited {evidence.get('exit')!r}, not 0")
    if evidence.get("tests_passed") != list(TESTS):
        problems.append("the recorded run did not pass every named test")
    recorded_files = evidence.get("test_files")
    if not isinstance(recorded_files, dict):
        problems.append("the evidence carries no test file digests")
    else:
        expected = {
            path: f"sha256:{digest((ROOT / path).read_bytes())}" for path in TEST_FILES
        }
        if recorded_files != expected:
            problems.append("a test file has changed since the recorded run")
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", str(evidence.get("output_digest") or "")):
        problems.append("the evidence carries no sha256 output digest")
    problems.extend(mapping_problems())
    if problems:
        for problem in problems:
            print(f"t16-sop-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t16-sop-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named tests"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate the recorded evidence")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return check()


if __name__ == "__main__":
    raise SystemExit(main())
