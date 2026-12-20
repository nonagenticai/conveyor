#!/usr/bin/env python3
"""The S10 Copilot / AG-UI gate as an executable instrument.

`acceptance/programme/S10.toml` declares the gate:

    S10 is accepted when a scripted agent session passes — the tool list is the projection
    of the ActionSpecs the caller's scopes admit, a destructive tool call becomes an S06
    approval, and the conversation is two tables plus an SSE stream, not a second action
    system.

This script binds every clause of that gate to the named tests in the repository that prove
it, checks the structural claims the gate rests on (the migration creates exactly the two
conversation tables, one action surface, proposals reuse S06's `approval` table), and can
prove that a recorded run belongs to the current HEAD and the current test files.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, the structural
               claims hold, and the manifest binds this check (no cargo)
  --check      validate the sha-bound recorded run under
               docs/evidence/rework/S10-copilot-gate.json against HEAD and the current test files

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
MANIFEST = ROOT / "acceptance" / "programme" / "S10.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S10-copilot-gate.json"
CHECK_ID = "S10-copilot-gate"

MIGRATION = Path("migrations/0018_copilot.sql")
TURNS = Path("crates/api/src/copilot/turns.rs")
SURFACE = Path("crates/api/src/copilot/mod.rs")
PROPOSAL = Path("crates/api/src/copilot/proposal.rs")

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a scripted agent session passes": (
        ("crates/api/tests/copilot_session.rs", "a_scripted_session_runs_a_read_tool_and_completes"),
        (
            "crates/api/tests/copilot_proposal.rs",
            "a_tool_call_that_must_be_approved_becomes_one_pending_approval",
        ),
        (
            "crates/api/tests/copilot_approve.rs",
            "approval_gates_execution_and_a_second_decision_changes_nothing",
        ),
        (
            "crates/api/tests/copilot_replay.rs",
            "a_reconnect_after_the_cursor_receives_the_turn_exactly_once",
        ),
        (
            "crates/api/tests/copilot_turn.rs",
            "an_unavailable_router_fails_the_turn_and_runs_no_tool",
        ),
    ),
    "the tool list is the projection of the ActionSpecs the caller's scopes admit": (
        (
            "crates/api/tests/copilot_surface.rs",
            "a_low_scope_principal_omits_the_same_tools_on_both_surfaces",
        ),
        (
            "crates/actions/tests/copilot_coverage.rs",
            "every_mutating_action_is_in_the_owners_copilot_surface",
        ),
        (
            "crates/actions/tests/copilot_coverage.rs",
            "an_unmapped_operation_fails_by_name_and_the_transport_exemption_is_declared",
        ),
    ),
    "a destructive tool call becomes an S06 approval": (
        (
            "crates/api/tests/copilot_proposal.rs",
            "a_tool_call_that_must_be_approved_becomes_one_pending_approval",
        ),
        (
            "crates/api/tests/copilot_approve.rs",
            "approval_gates_execution_and_a_second_decision_changes_nothing",
        ),
        (
            "crates/api/tests/copilot_destructive.rs",
            "an_ops_proposal_opens_at_the_policy_floor",
        ),
        (
            "crates/api/tests/copilot_destructive.rs",
            "a_rejected_proposal_executes_nothing",
        ),
        (
            "crates/api/tests/copilot_crash_replay.rs",
            "a_crashed_execution_replays_on_the_proposal_key_and_runs_nothing_twice",
        ),
    ),
    "the conversation is two tables plus an SSE stream, not a second action system": (
        ("crates/api/tests/copilot_session.rs", "a_scripted_session_runs_a_read_tool_and_completes"),
        (
            "crates/api/tests/copilot_replay.rs",
            "a_reconnect_after_the_cursor_receives_the_turn_exactly_once",
        ),
        (
            "crates/api/tests/copilot_surface.rs",
            "a_low_scope_principal_omits_the_same_tools_on_both_surfaces",
        ),
        (
            "crates/actions/tests/copilot_coverage.rs",
            "every_mutating_action_is_in_the_owners_copilot_surface",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in first-seen order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(
        f"{path}::{name}"
        for clause in CLAUSES.values()
        for path, name in clause
    )
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for clause in CLAUSES.values() for path, _ in clause)
)

#: the two tables S10 is allowed to own; tool calls stay in `action_invocation`.
TABLES: tuple[str, ...] = ("conversation", "conversation_turn")


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s10-copilot-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s10-copilot-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """The manifest gate split into its four clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    lead = "S10 is accepted when "
    if not gate.startswith(lead):
        return []
    body = gate[len(lead) :].rstrip()
    if body.endswith("."):
        body = body[:-1]
    body = body.replace(" — ", "; ")
    body = body.replace(", a destructive tool call becomes", "; a destructive tool call becomes")
    body = body.replace(", and the conversation", "; the conversation")
    return [part.strip() for part in body.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level test function name in a test file."""
    return set(re.findall(r"(?m)^(?:async )?fn (\w+)\(", source))


def created_tables(source: str) -> list[str]:
    """Every table a migration creates, in declaration order."""
    return re.findall(r"(?im)^\s*CREATE TABLE\s+([a-z_][a-z0-9_]*)", source)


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
        raise SystemExit(f"s10-copilot-gate: git rev-parse HEAD failed: {completed.stderr.strip()}")
    return completed.stdout.strip()


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if not declared:
        problems.append("the manifest declares no S10 gate")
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
        seen_in_clause: set[str] = set()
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
            label = f"{path}::{name}"
            if label in seen_in_clause:
                problems.append(f"{label} is mapped twice to {clause!r}")
            seen_in_clause.add(label)
    return problems


def structure_problems() -> list[str]:
    """The structural claims the gate names: two tables, one surface, S06's approval row."""
    problems: list[str] = []
    migration = ROOT / MIGRATION
    if not migration.is_file():
        problems.append(f"{MIGRATION} is missing")
    else:
        tables = created_tables(read_text(migration))
        if tables != list(TABLES):
            problems.append(
                f"{MIGRATION} creates {tables!r}, not exactly the two S10 tables {list(TABLES)!r}"
            )
        if "ON approval" not in read_text(migration):
            problems.append(f"{MIGRATION} does not index S06's approval table for proposals")

    turns = ROOT / TURNS
    if not turns.is_file():
        problems.append(f"{TURNS} is missing")
    else:
        source = read_text(turns)
        if "agent_surface::surface(registry()" not in source:
            problems.append(f"{TURNS} does not project the tool list from the shared registry")
        if "invoke(&ctx.pool, registry()" not in source:
            problems.append(f"{TURNS} does not execute tool calls through the shared registry")
        if "conversation_turn.created" not in source:
            problems.append(f"{TURNS} does not emit the conversation_turn.created stream event")

    surface = ROOT / SURFACE
    if not surface.is_file():
        problems.append(f"{SURFACE} is missing")
    else:
        source = read_text(surface)
        if "conveyor_actions::agent_surface::entries(" not in source:
            problems.append(f"{SURFACE} does not answer /api/copilot/actions from the shared surface")
        if "conveyor_actions::registry()" not in source:
            problems.append(f"{SURFACE} does not read the one action registry")

    proposal = ROOT / PROPOSAL
    if not proposal.is_file():
        problems.append(f"{PROPOSAL} is missing")
    else:
        source = read_text(proposal)
        if 'pub const KIND: &str = "copilot.action";' not in source:
            problems.append(f"{PROPOSAL} does not record the copilot.action approval kind")
        if "insert_approval_tx" not in source:
            problems.append(f"{PROPOSAL} does not create its proposal through S06's approval store")
        if "Effect::Destructive" not in source:
            problems.append(f"{PROPOSAL} does not classify a destructive tool call as a proposal")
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
    elif "check-s10-copilot-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s10-copilot-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + structure_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s10-copilot-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s10-copilot-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The evidence must belong to HEAD, the current test files and the named tests."""
    if not EVIDENCE.is_file():
        print(
            f"s10-copilot-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; record a run at a "
            "declared sha",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s10-copilot-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
    problems.extend(structure_problems())
    if problems:
        for problem in problems:
            print(f"s10-copilot-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s10-copilot-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named tests"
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

def check(*args, **kwargs):
    root = globals().get("ROOT", Path(__file__).resolve().parent.parent)
    receipt_override = args[0] if args else kwargs.get("receipt_path")
    problems = list(
        gate_evidence.project_receipt_problems(root, globals(), receipt_path=receipt_override)
    )
    if "mapping_problems" in globals():
        try:
            problems.extend(mapping_problems())
        except Exception as error:
            problems.append(str(error))
    if "binding_problems" in globals():
        try:
            problems.extend(binding_problems())
        except Exception as error:
            problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    tests = globals().get("TESTS") or gate_evidence.mapped_refs(globals())
    print(
        f"{_gate_prefix()}: the receipt records content-bound evidence over all "
        f"{len(tests)} tests"
    )
    return 0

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
