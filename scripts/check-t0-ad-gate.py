#!/usr/bin/env python3
"""The T0 model-and-contracts gate as an executable instrument.

`acceptance/programme/T0.toml` declares the gate:

    The A–D set is approved; the project re-closes through the one gate.

This script binds every clause of that gate to the named tests in the repository that prove it,
checks the fresh snapshot record carries the approved Phase A–D artefact set and a closure gate
decided by a distinct approver, and proves the manifest binds this check.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, the snapshot record carries the approved A–D set and the
               distinct-approver closure gate, and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T0.json` records this
               check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path
import importlib.util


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
MANIFEST = ROOT / "acceptance" / "programme" / "T0.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T0.json"
SNAPSHOT = ROOT / "docs" / "design" / "data"
CHECK_ID = "T0-ad-gate"
PROJECT_KEY = "T0"
PROJECT_ID = "01a1d039-0d32-7734-98da-fb7f1e2386c7"
PHASES = ("a", "b", "c", "d")

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a job is created in the conveyor, a release is published, a binding pins its hash, and a run on a retired binding refuses `409 job_binding_stale`": (
        (
            "crates/store/tests/organisation.rs",
            "release_hash_is_deterministic_and_publish_is_idempotent",
        ),
        (
            "crates/store/tests/organisation.rs",
            "a_run_pins_its_binding_and_a_retired_or_mismatched_pin_is_refused",
        ),
        (
            "crates/actions/tests/executor_runtime.rs",
            "a_retired_binding_refuses_before_any_model_call",
        ),
        (
            "apps/server/tests/organisation_gate.rs",
            "run_on_a_retired_binding_is_refused_409_before_the_insert",
        ),
        (
            "crates/actions/tests/named_verbs.rs",
            "jobs_create_creates_the_catalogue_position",
        ),
        (
            "crates/actions/tests/named_verbs.rs",
            "jobs_release_publishes_an_immutable_release",
        ),
        (
            "crates/actions/tests/job_activation.rs",
            "an_approved_activation_flips_draft_to_active_then_publish_succeeds",
        ),
    ),
    "no concept has two stores": (
        (
            "crates/actions/tests/framework_targets.rs",
            "pinned_standards_and_claims_resolve",
        ),
        (
            "crates/actions/tests/lessons.rs",
            "a_lesson_without_evidence_opens_a_kata_candidate",
        ),
        (
            "crates/actions/tests/step_judge_decisions.rs",
            "ladder_list_returns_the_step_judge_decisions",
        ),
        (
            "crates/store/tests/organisation.rs",
            "organisation_tables_are_forced_rls",
        ),
    ),
    "a test-only third executor kind registers without editing the run path": (
        (
            "crates/actions/tests/executor_runtime.rs",
            "a_third_kind_registers_without_editing_the_run_loop",
        ),
        (
            "crates/store/tests/organisation.rs",
            "third_executor_kind_registers_without_editing_the_run_path",
        ),
        (
            "crates/domain/src/executor.rs",
            "a_third_kind_registers_without_touching_the_builtins",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def read_json(path: Path):
    return json.loads(read_text(path))


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t0-ad-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t0-ad-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every `fn` or `async fn` name in a test file (top-level or inside a test module)."""
    return set(re.findall(r"(?m)^\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(", source))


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


def record_problems(snapshot_dir: Path | None = None) -> list[str]:
    """The snapshot record: the Phase A–D artefact set is approved and the one gate closed it."""
    base = snapshot_dir or SNAPSHOT
    problems: list[str] = []
    for name in ("programme.json", "architecture.json", "work.json"):
        if not (base / name).is_file():
            problems.append(f"the snapshot {name} is missing under {base}")
    if problems:
        return problems
    programme = read_json(base / "programme.json")
    architecture = read_json(base / "architecture.json")
    work = read_json(base / "work.json")
    projects = [row for row in programme.get("projects", []) if row.get("key") == PROJECT_KEY]
    if len(projects) != 1:
        return [f"the snapshot carries {len(projects)} project row(s) for {PROJECT_KEY}"]
    project = projects[0]
    project_id = str(project.get("id"))
    if project_id != PROJECT_ID:
        problems.append(f"the snapshot {PROJECT_KEY} id is {project_id}, not {PROJECT_ID}")

    approved = [
        row
        for row in architecture.get("artifacts", [])
        if str(row.get("project_id")) == project_id
        and str(row.get("status")) == "approved"
        and str(row.get("phase_code") or "").lower() in PHASES
    ]
    for phase in PHASES:
        if not any(str(row.get("phase_code") or "").lower() == phase for row in approved):
            problems.append(f"no approved Phase {phase.upper()} artefact for {PROJECT_KEY}")
    for row in approved:
        if not str(row.get("artifact_kind") or "").strip():
            problems.append(f"approved artefact {row.get('id')} carries no artifact_kind")
    if len(approved) < 7:
        problems.append(
            f"the snapshot carries {len(approved)} approved Phase A–D artefact(s), fewer than 7"
        )

    gates = [
        gate
        for gate in work.get("approvals", [])
        if str(gate.get("project_id")) == project_id
        and str(gate.get("gate")) == "closure"
        and str(gate.get("status")) == "approved"
    ]
    if not gates:
        problems.append(f"no approved closure gate for {PROJECT_KEY}")
        return problems
    gate = max(gates, key=lambda row: str(row.get("created_at") or ""))
    decisions = [
        row
        for row in work.get("approval_decisions", [])
        if str(row.get("approval_id")) == str(gate.get("id"))
        and str(row.get("decision")) == "approve"
        and row.get("approver_id")
        and str(row.get("approver_id")) != str(gate.get("requested_by"))
    ]
    if not decisions:
        problems.append(
            f"closure gate {gate.get('id')} carries no approve decision by an approver "
            "other than its requester"
        )
    target = (gate.get("meta") or {}).get("target")
    if target and str(target) != f"project/{project_id}/close":
        problems.append(
            f"closure gate {gate.get('id')} targets {target}, not project/{project_id}/close"
        )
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
    elif "check-t0-ad-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t0-ad-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems() + record_problems()
    if problems:
        for problem in problems:
            print(f"t0-ad-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t0-ad-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound; "
        "the snapshot carries the approved Phase A–D set and the distinct-approver closure gate"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t0-ad-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T0",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t0-ad-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    problems.extend(record_problems())
    if problems:
        for problem in problems:
            print(f"t0-ad-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t0-ad-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
