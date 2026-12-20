#!/usr/bin/env python3
"""The T20 org-chart / chain-of-command / RACI gate as an executable instrument.

`acceptance/programme/T20.toml` declares the gate:

    a programme and a project each render their chart from the one position graph; a seat
    resolves `accept` to the lowest ancestor holding it and refuses `409 no_authority_in_chain`
    where none does; a second `A` on a subject is `409 accountable_exists`; one seat as both
    `R` and `A` is `422 dual_control_same_holder`, while a tenant with exactly one active human
    member may carry the `R` and the `A` on two seats held by that member; a benefit resolves
    to its accountable seat through the RACI `A` or the change chain's `approve` class; the
    implementer of a work package cannot be the seat that accepts it; a lapsed delegation stops
    resolving on its own date; a note to a vacant seat is `409 position_vacant` and no note
    moves a card

This script binds every clause of that gate to the named tests in the repository that prove
it, holds the refusal codes named in the gate against the mapped test sources, and can
validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, every refusal code named in a clause appears in
               its mapped test file, and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T20.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "T20.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T20.json"
CHECK_ID = "T20-chain-gate"
SCRIPT_NAME = "check-t20-chain-gate.py"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "a programme and a project each render their chart from the one position graph"
    ): (
        (
            "crates/actions/tests/positions.rs",
            "the_chain_and_the_chart_read_the_same_graph",
        ),
        (
            "crates/actions/tests/positions.rs",
            "the_chart_carries_the_raci_overlay_of_its_scope",
        ),
    ),
    (
        "a seat resolves `accept` to the lowest ancestor holding it and refuses "
        "`409 no_authority_in_chain` where none does"
    ): (
        (
            "crates/actions/tests/positions.rs",
            "escalation_lands_on_the_lowest_holder",
        ),
        (
            "crates/actions/tests/positions.rs",
            "no_holder_in_the_chain_refuses",
        ),
    ),
    "a second `A` on a subject is `409 accountable_exists`": (
        ("crates/actions/tests/raci.rs", "a_second_accountable_is_refused"),
        ("crates/store/tests/raci_graph.rs", "a_second_accountable_is_refused"),
        ("crates/store/tests/raci_graph.rs", "a_vacant_accountable_never_collides"),
    ),
    (
        "one seat as both `R` and `A` is `422 dual_control_same_holder`, while a tenant with "
        "exactly one active human member may carry the `R` and the `A` on two seats held by "
        "that member"
    ): (
        (
            "crates/actions/tests/raci.rs",
            "one_holder_as_accountable_and_responsible_is_refused",
        ),
        (
            "crates/actions/tests/raci.rs",
            "a_one_human_tenant_completes_a_subject_with_two_seats",
        ),
        (
            "crates/actions/tests/raci.rs",
            "one_seat_is_never_both_letters_in_a_one_human_tenant",
        ),
        ("crates/store/tests/raci_graph.rs", "one_holder_cannot_be_both"),
    ),
    (
        "a benefit resolves to its accountable seat through the RACI `A` or the change "
        "chain's `approve` class"
    ): (
        (
            "crates/actions/tests/benefits_accountability.rs",
            "the_raci_accountable_wins",
        ),
        (
            "crates/actions/tests/benefits_accountability.rs",
            "the_chain_escalates_to_the_lowest_ancestor_holding_approve",
        ),
        (
            "crates/actions/tests/benefits_accountability.rs",
            "the_change_chain_seat_itself_answers_when_it_holds_approve",
        ),
        (
            "apps/server/tests/organisation_loop.rs",
            "architecture_and_benefits_acceptance",
        ),
    ),
    "the implementer of a work package cannot be the seat that accepts it": (
        (
            "crates/actions/tests/raci.rs",
            "the_implementer_cannot_be_the_accountable",
        ),
        (
            "crates/store/tests/raci_graph.rs",
            "the_implementer_cannot_be_the_accountable",
        ),
        (
            "crates/actions/tests/development_project.rs",
            "the_implementer_cannot_decide_its_own_merge_gate",
        ),
    ),
    "a lapsed delegation stops resolving on its own date": (
        (
            "crates/actions/tests/positions.rs",
            "a_lapsed_delegation_stops_resolving",
        ),
        (
            "crates/actions/tests/positions.rs",
            "a_lapsed_delegation_is_ignored_by_the_escalation",
        ),
    ),
    (
        "a note to a vacant seat is `409 position_vacant` and no note moves a card"
    ): (
        (
            "crates/actions/tests/messages.rs",
            "messages_refuse_a_vacant_seat_a_bad_subject_and_a_bad_resolution",
        ),
        (
            "crates/actions/tests/messages.rs",
            "a_thread_log_lists_its_notes_and_resolves_into_its_card",
        ),
        (
            "crates/store/tests/collaboration_graph.rs",
            "a_note_to_a_vacant_seat_is_refused_at_the_store",
        ),
    ),
}

#: the machine refusal code each clause names, which must appear in its mapped tests.
CLAUSE_CODES: dict[str, str] = {
    (
        "a seat resolves `accept` to the lowest ancestor holding it and refuses "
        "`409 no_authority_in_chain` where none does"
    ): "no_authority_in_chain",
    "a second `A` on a subject is `409 accountable_exists`": "accountable_exists",
    (
        "one seat as both `R` and `A` is `422 dual_control_same_holder`, while a tenant with "
        "exactly one active human member may carry the `R` and the `A` on two seats held by "
        "that member"
    ): "dual_control_same_holder",
    (
        "a note to a vacant seat is `409 position_vacant` and no note moves a card"
    ): "position_vacant",
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t20-chain-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t20-chain-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' and em-dash boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in re.split(r"[;—]", gate) if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test and code present."""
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
    texts: dict[str, str] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        clause_files: list[str] = []
        for path, name in entries:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = set()
                    texts[path] = ""
                else:
                    texts[path] = read_text(file_path)
                    sources[path] = defined_tests(texts[path])
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
            clause_files.append(path)
        code = CLAUSE_CODES.get(clause)
        if code and not any(code in texts[path] for path in clause_files):
            problems.append(
                f"clause {clause!r} names {code}, which appears in none of its mapped tests"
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
    elif SCRIPT_NAME not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run {SCRIPT_NAME} --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t20-chain-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t20-chain-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t20-chain-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T20",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t20-chain-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [
        row
        for row in evidence.get("checks", [])
        if str(row.get("id")) == CHECK_ID
    ]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t20-chain-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t20-chain-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
