#!/usr/bin/env python3
"""The S03 domain-and-schema gate as an executable instrument.

`acceptance/programme/S03.toml` declares the gate:

    proptest on transitions and schema review — no transition leaves `list.kind` and
    `archived_at` contradictory, a claim never succeeds twice without release or expiry,
    one pending approval per (run, gate), and truncate/archive invariants hold

This script binds every clause of that gate to the named tests in the repository that prove it,
and can prove that a recorded run belongs to the current HEAD and the current test files.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, and the manifest binds this check (no cargo)
  --check      validate the sha-bound recorded run under
               docs/evidence/rework/S03-domain-gate.json against HEAD and the current test files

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
MANIFEST = ROOT / "acceptance" / "programme" / "S03.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S03-domain-gate.json"
CHECK_ID = "S03-domain-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "proptest on transitions and schema review": (
        ("crates/domain/src/run.rs", "terminal_runs_never_transition"),
        ("crates/domain/src/run.rs", "non_terminal_transitions_follow_the_table"),
        ("crates/domain/src/approval.rs", "a_quorum_resolves_on_the_decision_that_reaches_it"),
        (
            "crates/domain/src/governance.rs",
            "retention_is_a_function_of_entity_type_and_depth",
        ),
        (
            "crates/store/tests/transitions.rs",
            "a_terminal_run_rejects_every_transition_and_a_revision_is_dense",
        ),
        (
            "crates/store/tests/rls_domain.rs",
            "the_fourteen_domain_tables_isolate_runtime_owner_and_superuser",
        ),
    ),
    "no transition leaves `list.kind` and `archived_at` contradictory": (
        ("crates/domain/src/board.rs", "archived_implies_the_card_sits_in_an_archive_list"),
        ("crates/domain/src/board.rs", "restore_off_a_non_archive_list_is_an_error"),
        (
            "crates/domain/src/board.rs",
            "archive_requires_an_archive_lane_and_restore_requires_a_stamp",
        ),
        (
            "crates/store/tests/transitions.rs",
            "a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version",
        ),
    ),
    "a claim never succeeds twice without release or expiry": (
        (
            "crates/store/tests/claim_race.rs",
            "thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic",
        ),
        (
            "crates/store/tests/claim_race.rs",
            "thirty_two_app_users_race_one_live_lease",
        ),
        (
            "crates/store/tests/claim_race.rs",
            "thirty_two_app_users_race_one_live_lease_holder_wins",
        ),
    ),
    "one pending approval per (run, gate)": (
        (
            "crates/store/tests/approval_race.rs",
            "sixteen_racers_create_exactly_one_pending_approval",
        ),
        (
            "crates/store/tests/approval_race.rs",
            "dual_control_needs_two_distinct_approvers_and_one_decision_each",
        ),
        (
            "crates/store/tests/approval_race.rs",
            "a_refused_decision_writes_no_decision_row_even_when_committed",
        ),
        (
            "crates/domain/src/approval.rs",
            "expire_needs_a_due_pending_gate_and_void_withdraws",
        ),
    ),
    "truncate/archive invariants hold": (
        (
            "crates/store/tests/privileges.rs",
            "the_runtime_role_cannot_rewrite_facts_or_delete_the_anchor",
        ),
        ("crates/store/tests/s03_schema.rs", "every_hot_card_index_excludes_archived_rows"),
        (
            "crates/domain/src/governance.rs",
            "only_model_revisions_are_prunable_and_only_past_fifty",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s03-domain-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s03-domain-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def _clause(text: str) -> str:
    text = " ".join(text.split())
    if text.startswith("and "):
        text = text[4:].strip()
    return text


def gate_clauses(gate: str) -> list[str]:
    """Split the declared gate into clauses: em-dash segments, then depth-0 commas.

    `one pending approval per (run, gate)` carries a comma inside parentheses; splitting without
    the depth counter would cut it in two.
    """
    parts: list[str] = []
    for segment in gate.split("—"):
        depth = 0
        start = 0
        for index, char in enumerate(segment):
            if char == "(":
                depth += 1
            elif char == ")":
                depth = max(0, depth - 1)
            elif char == "," and depth == 0:
                parts.append(segment[start:index])
                start = index + 1
        parts.append(segment[start:])
    return [_clause(part) for part in parts if _clause(part)]


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return gate_clauses(gate)


def defined_tests(source: str) -> set[str]:
    """Every non-ignored `#[test]`/`#[tokio::test]` function name in a test file."""
    lines = source.splitlines()
    names: set[str] = set()
    for index, line in enumerate(lines):
        match = re.match(r"\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(", line)
        if not match:
            continue
        attrs: list[str] = []
        probe = index - 1
        while probe >= 0:
            stripped = lines[probe].strip()
            if stripped.startswith("#["):
                attrs.append(stripped)
                probe -= 1
            elif stripped.startswith("//"):
                probe -= 1
            else:
                break
        is_test = any(re.match(r"#\[(?:tokio::)?test\b", attr) for attr in attrs)
        ignored = any("#[ignore" in attr for attr in attrs)
        if is_test and not ignored:
            names.add(match.group(1))
    return names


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
        raise SystemExit(f"s03-domain-gate: git rev-parse HEAD failed: {completed.stderr.strip()}")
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
    elif "check-s03-domain-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s03-domain-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s03-domain-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s03-domain-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound")
    return 0


def check() -> int:
    """The evidence must belong to HEAD, the current test files and the named tests."""
    if not EVIDENCE.is_file():
        print(
            f"s03-domain-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; record a run at a "
            "declared sha",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s03-domain-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
        expected = {path: f"sha256:{digest((ROOT / path).read_bytes())}" for path in TEST_FILES}
        if recorded_files != expected:
            problems.append("a test file has changed since the recorded run")
    if not re.fullmatch(r"sha256:[0-9a-f]{64}", str(evidence.get("output_digest") or "")):
        problems.append("the evidence carries no sha256 output digest")
    problems.extend(mapping_problems())
    if problems:
        for problem in problems:
            print(f"s03-domain-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s03-domain-gate: evidence at {evidence['commit']} covers all {len(TESTS)} named tests"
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
