#!/usr/bin/env python3
"""The T16 SOP / RDF-OWL / process-document ingestion gate as an executable instrument.

`acceptance/programme/T16.toml` declares the gate:

    a real SOP, an OWL file and a BPMN diagram are each ingested end to end; the procedure
    draft is published behind a human gate; a re-ingest creates the next draft version while
    the published row keeps its source and pack; a job bound to the procedure runs the PDDL
    steps; an unreviewed source never binds

This script binds every clause of that gate to the named tests in the repository that prove it,
runs them through cargo in CI (``--run``), and validates the recorded content-bound evidence
(``--check``).

Evidence is content-bound (owner decision D3): it records the named test filters, the exit,
the tests that passed, sha256 digests of the named test files and the tested source files, and
an output digest. ``commit`` is audit metadata only and is never compared to HEAD, so the
evidence survives unrelated commits and squash merges and goes stale the moment a tested test
or source file changes.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, and the manifest binds this check (no cargo)
  --run        run the named tests via cargo and write the content-bound evidence JSON; refused
               with exit 3 off a GitHub-hosted runner (CON-08: no local Rust compilation)
  --check      validate the content-bound evidence against the current tree (no cargo)

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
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
MANIFEST = ROOT / "acceptance" / "programme" / "T16.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T16-sop-gate.json"
CHECK_ID = "T16-sop-gate"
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
        (
            "crates/actions/tests/procedure_bpmn.rs",
            "a_drawio_export_becomes_a_procedure_draft",
        ),
        (
            "crates/actions/tests/procedure_bpmn.rs",
            "a_visio_export_becomes_a_procedure_draft",
        ),
        (
            "crates/actions/tests/procedure_bpmn.rs",
            "a_malformed_diagram_is_refused_and_the_converted_draft_stays_gated",
        ),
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

#: the project's own requirements and the named tests that prove them on the ingestion path.
#: They run and are recorded with the gate; they are not clauses of the manifest gate.
REQUIREMENTS: dict[str, tuple[tuple[str, str], ...]] = {
    "the architecture design": (
        (
            "crates/actions/tests/sop_ingestion.rs",
            "the_ingestion_design_names_the_served_actions_and_every_refusal_it_documents_fires",
        ),
    ),
    "CON-07": (
        (
            "crates/actions/tests/sop_ingestion.rs",
            "an_ontology_reaches_strata_by_its_api_and_never_a_conveyor_table",
        ),
    ),
    "RQ-07": (
        (
            "crates/actions/tests/sop_ingestion.rs",
            "an_unregistered_converter_refuses_the_sop_before_anything_is_recorded",
        ),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "an_unusable_converter_credential_is_never_dropped",
        ),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "an_ontology_import_refuses_on_each_missing_dependency",
        ),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "an_sop_intake_that_refuses_sends_nothing_to_strata",
        ),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "one_source_key_reaches_strata_once_and_a_retry_names_the_same_source",
        ),
        (
            "crates/actions/tests/sop_ingestion.rs",
            "a_refused_diagram_or_ontology_sends_nothing_to_strata",
        ),
    ),
}

#: every (test file, test name) the gate runs: the clauses first, then the requirements.
ENTRIES: tuple[tuple[str, str], ...] = tuple(
    entry for group in (*CLAUSES.values(), *REQUIREMENTS.values()) for entry in group
)

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(f"{path}::{name}" for path, name in ENTRIES)

#: every test file the gate names, in first-seen order, plus the shared Rust test support module.
SUPPORT_FILE = "crates/actions/tests/support/mod.rs"
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(
        [path for path, _ in ENTRIES] + [SUPPORT_FILE]
    )
)

#: the tested source files (the procedure/process implementation the named tests cover).
SOURCE_FILES: tuple[str, ...] = (
    "crates/actions/src/integrations/convert.rs",
    "crates/actions/src/integrations/strata_dependency.rs",
    "crates/actions/src/procedure/ingest.rs",
    "crates/actions/src/procedure/convert/bpmn.rs",
    "crates/actions/src/procedure/convert/drawio.rs",
    "crates/actions/src/procedure/convert/mod.rs",
    "crates/actions/src/procedure/convert/visio.rs",
    "crates/actions/src/procedure/mod.rs",
    "crates/actions/src/procedure/procedures.rs",
    "crates/actions/src/procedure/runbooks.rs",
    "crates/actions/src/procedure/views.rs",
    "crates/actions/src/process/call.rs",
    "crates/actions/src/process/judge.rs",
    "crates/actions/src/process/mod.rs",
    "crates/actions/src/process/processes.rs",
    "crates/actions/src/process/runs.rs",
    "crates/actions/src/process/step.rs",
    "crates/actions/src/process/trace.rs",
    "crates/actions/src/process/views.rs",
    "crates/actions/src/invoke.rs",
    "crates/actions/src/registry.rs",
    "crates/actions/src/capability/capabilities.rs",
    "crates/store/src/procedure.rs",
)


def target_tests() -> dict[str, tuple[str, ...]]:
    """The named tests grouped by cargo integration-test target, in first-seen order."""
    grouped: dict[str, list[str]] = {}
    for path, name in ENTRIES:
        grouped.setdefault(Path(path).stem, []).append(name)
    return {target: tuple(names) for target, names in grouped.items()}


TARGETS = target_tests()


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


def test_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, TEST_FILES)


def source_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, SOURCE_FILES)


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
    for clause, entries in (*CLAUSES.items(), *REQUIREMENTS.items()):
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
    """The manifest must bind this gate's --check into its gate_checks."""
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
    elif "check-t16-sop-gate.py" not in str(rows[0].get("command")) or "--check" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t16-sop-gate.py --check")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t16-sop-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t16-sop-gate: {len(CLAUSES)} clauses, {len(REQUIREMENTS)} requirements and "
        f"{len(TESTS)} tests are mapped and bound"
    )
    return 0


#: `--run` was asked to compile Rust on hardware the owner excluded (CON-08).
LOCAL_COMPILE_REFUSED = 3


def local_compile_refusal(environ=None) -> str | None:
    """Why this host may not compile, or None on a GitHub-hosted Actions runner.

    `RUNNER_ENVIRONMENT` is GitHub's own `github-hosted` / `self-hosted` marker: a self-hosted
    runner is local hardware too, so `GITHUB_ACTIONS` alone is not enough.
    """
    environ = os.environ if environ is None else environ
    if environ.get("GITHUB_ACTIONS") != "true":
        return "this is not a GitHub Actions job"
    if environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
        return f"the runner is {environ.get('RUNNER_ENVIRONMENT') or 'unidentified'}, not github-hosted"
    return None


def runner_provenance(environ=None) -> dict[str, str]:
    """Which hosted run compiled and executed the tests; audit metadata, like `commit`."""
    environ = os.environ if environ is None else environ
    return {
        "environment": environ.get("RUNNER_ENVIRONMENT", ""),
        "repository": environ.get("GITHUB_REPOSITORY", ""),
        "workflow": environ.get("GITHUB_WORKFLOW", ""),
        "run_id": environ.get("GITHUB_RUN_ID", ""),
        "run_attempt": environ.get("GITHUB_RUN_ATTEMPT", ""),
    }


def failure_report(stdout: str, stderr: str) -> str:
    """What failed and why: cargo's `failures:` section, or the tail when it did not get there.

    The test output is on stdout and the compiler's on stderr, so a shared tail showed only the
    compiler lines and hid every panic message.
    """
    _, marker, failures = stdout.partition("\nfailures:\n")
    if marker:
        return (marker + failures).strip()[:20000]
    return "\n".join((stdout + stderr).strip().splitlines()[-40:])


def run(evidence_path: Path = EVIDENCE) -> int:
    """Run the named tests via cargo and write the content-bound evidence JSON."""
    refusal = local_compile_refusal()
    if refusal is not None:
        print(
            f"t16-sop-gate: --run refused: {refusal}; Rust is never compiled locally (CON-08). "
            "Record the evidence with: gh workflow run gate-evidence.yml --ref <branch> "
            "-f run_rust_gates=true -f run_walk_gate=false",
            file=sys.stderr,
        )
        return LOCAL_COMPILE_REFUSED
    if self_test() != 0:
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
                command, cwd=ROOT, capture_output=True, text=True, timeout=3600
            )
        except FileNotFoundError:
            print("t16-sop-gate: cargo is not on PATH", file=sys.stderr)
            return 127
        except subprocess.TimeoutExpired:
            print(
                f"t16-sop-gate: the {target} test run timed out after 3600s",
                file=sys.stderr,
            )
            return 124
        outputs.append(
            f"$ {' '.join(command)}\n{completed.stdout}{completed.stderr}"
            f"\n# exit {completed.returncode}\n"
        )
        if completed.returncode != 0 and exit_code == 0:
            exit_code = completed.returncode
        passed = {
            name
            for name in names
            if re.search(
                rf"(?m)^test {re.escape(target)}::{re.escape(name)} \.\.\. ok$",
                completed.stdout,
            )
        }
        passed_by_target[target] = passed
        if completed.returncode != 0:
            print(failure_report(completed.stdout, completed.stderr), file=sys.stderr)
    passed_refs = [
        f"{path}::{name}"
        for path, name in ENTRIES
        if name in passed_by_target.get(Path(path).stem, set())
    ]
    output = "".join(outputs)
    evidence = {
        "schema": evidence_lib.SCHEMA,
        "slice": "T16",
        "gate": "sop",
        "commit": evidence_lib.current_head(ROOT),
        "commands": commands,
        "filters": list(TESTS),
        "exit": exit_code,
        "tests_passed": passed_refs,
        "test_files": test_file_digests(),
        "source_files": source_file_digests(),
        "output_digest": evidence_lib.output_digest(output),
        "runner": runner_provenance(),
        "ran_at": datetime.now(timezone.utc).isoformat(),
    }
    evidence_lib.write_evidence(evidence_path, evidence)
    print(
        f"t16-sop-gate: wrote {evidence_lib.display_path(evidence_path, ROOT)} "
        f"(exit {exit_code})"
    )
    if exit_code != 0:
        return exit_code
    missing = [ref for ref in TESTS if ref not in passed_refs]
    if missing:
        print(
            "t16-sop-gate: the run did not exercise: " + ", ".join(missing),
            file=sys.stderr,
        )
        return 1
    return 0


def check(evidence_path: Path = EVIDENCE) -> int:
    """The evidence must match the current named tests, test files and tested sources."""
    if not evidence_path.is_file():
        print(
            f"t16-sop-gate: no evidence at "
            f"{evidence_lib.display_path(evidence_path, ROOT)}; record a run with --run",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(evidence_path))
    except json.JSONDecodeError as error:
        print(f"t16-sop-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    if not isinstance(evidence, dict):
        print("t16-sop-gate: the evidence is not a JSON object", file=sys.stderr)
        return 1
    try:
        problems = evidence_lib.validation_problems(
            evidence,
            filters=TESTS,
            test_files=test_file_digests(),
            source_files=source_file_digests(),
        )
    except FileNotFoundError as error:
        problems = [str(error)]
    problems.extend(mapping_problems())
    if problems:
        for problem in problems:
            print(f"t16-sop-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t16-sop-gate: evidence at {evidence.get('commit')} covers all {len(TESTS)} named tests"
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
        help="recorded run JSON for --check/--run (default docs/evidence/rework/T16-sop-gate.json)",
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
