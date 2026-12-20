#!/usr/bin/env python3
"""The T19 decision-forums gate as an executable instrument.

`acceptance/programme/T19.toml` declares the gate:

    the meeting is a card plus a typed record: an agenda item that decides names one
    approval, each qualifying seat records one position, close_item derives the item's outcome
    by arithmetic over the positions and the linked approval's stricter policy (quorum,
    required departments, dual control, evidence, conflict exclusion), an observer never
    counts, a human who requested the gate is always excluded (P4), a quorum miss defers with
    reason inquorate, an item with no outcome cannot close, and no transcript or chat is a
    decision; the eight meetings suites and the web room spec pass

This script binds every clause of that gate to the named tests in the repository that prove
it, proves the structural invariants the tests rest on (the P4 requester exclusion in
`close_item_tx`, the evidence minimum, the outcome requirement and the absence of any chat or
transcript decision table), inventories the eight meetings suites and the web room spec, and
can validate the fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the structural invariants hold, the eight suites
               and the web room spec exist, and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T19.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "T19.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T19.json"
CHECK_ID = "T19-meeting-gate"
STORE = "crates/store/src/meetings.rs"
ACTIONS = "crates/actions/src/meetings.rs"
MIGRATIONS = ("migrations/0065_meetings.sql", "migrations/0073_meeting_bindings.sql")
WEB_SPEC = "apps/web/e2e/meetings.spec.ts"
SUITES_SCRIPT = "scripts/ci/tests/meetings_suites.sh"

#: the eight T19 D-part suites (the T19F authoring/binding files are follow-on suites).
SUITES = (
    "crates/api/tests/meetings_policy.rs",
    "crates/api/tests/meetings_agenda.rs",
    "crates/api/tests/meetings_attendance.rs",
    "crates/api/tests/meetings_decision.rs",
    "crates/api/tests/meetings_outcomes.rs",
    "crates/api/tests/meetings_human_seat.rs",
    "crates/api/tests/meetings_metering.rs",
    "crates/api/tests/meetings_console.rs",
)

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "the meeting is a card plus a typed record": (
        ("crates/api/tests/meetings_policy.rs", "a_meeting_is_a_card_with_its_dod"),
        ("crates/api/tests/meetings_policy.rs", "a_meeting_pins_its_type_version"),
    ),
    "an agenda item that decides names one approval": (
        ("crates/api/tests/meetings_agenda.rs", "an_item_names_exactly_one_approval"),
        ("crates/api/tests/meetings_agenda.rs", "an_item_without_evidence_is_refused"),
    ),
    "each qualifying seat records one position": (
        ("crates/api/tests/meetings_attendance.rs", "one_live_position_per_participant"),
        (
            "crates/api/tests/meetings_decision.rs",
            "majority_records_each_seat_and_keeps_dissent",
        ),
    ),
    (
        "close_item derives the item's outcome by arithmetic over the positions and the linked "
        "approval's stricter policy (quorum, required departments, dual control, evidence, "
        "conflict exclusion)"
    ): (
        (
            "crates/api/tests/meetings_decision.rs",
            "majority_records_each_seat_and_keeps_dissent",
        ),
        ("crates/api/tests/meetings_decision.rs", "a_meeting_never_lowers_dual_control"),
        ("crates/api/tests/meetings_decision.rs", "a_unanimous_reject_resolves_rejected"),
        ("crates/api/tests/meetings_attendance.rs", "a_missing_department_defers_inquorate"),
        (
            "crates/api/tests/meetings_decision.rs",
            "the_conflict_rule_excludes_the_judged_seat",
        ),
    ),
    "an observer never counts": (
        (
            "crates/api/tests/meetings_decision.rs",
            "a_tie_defers_and_observers_do_not_count",
        ),
    ),
    "a human who requested the gate is always excluded (P4)": (
        (
            "crates/api/tests/approval_dual.rs",
            "the_requester_cannot_decide_their_own_gate",
        ),
        ("crates/api/tests/meetings_binding.rs", "board_sitting_uses_close_item"),
    ),
    "a quorum miss defers with reason inquorate": (
        ("crates/api/tests/meetings_attendance.rs", "a_missing_department_defers_inquorate"),
        ("crates/api/tests/meetings_binding.rs", "a_quorum_miss_defers_inquorate"),
    ),
    "an item with no outcome cannot close": (
        ("crates/api/tests/meetings_outcomes.rs", "close_refuses_an_open_item"),
        ("crates/api/tests/meetings_outcomes.rs", "minutes_need_the_chair_and_match_the_rows"),
    ),
    "and no transcript or chat is a decision": (
        (
            "crates/api/tests/meetings_decision.rs",
            "majority_records_each_seat_and_keeps_dissent",
        ),
        ("crates/api/tests/meetings_policy.rs", "a_job_seat_writes_a_participant_decision"),
    ),
    "the eight meetings suites and the web room spec pass": (
        ("crates/api/tests/meetings_policy.rs", "a_meeting_is_a_card_with_its_dod"),
        ("crates/api/tests/meetings_agenda.rs", "the_item_set_is_l0_over_the_sources"),
        ("crates/api/tests/meetings_attendance.rs", "one_live_position_per_participant"),
        (
            "crates/api/tests/meetings_decision.rs",
            "majority_records_each_seat_and_keeps_dissent",
        ),
        ("crates/api/tests/meetings_outcomes.rs", "an_action_becomes_a_card"),
        (
            "crates/api/tests/meetings_human_seat.rs",
            "the_owner_decides_on_web_and_mcp_via_meeting",
        ),
        ("crates/api/tests/meetings_metering.rs", "participant_hours_enter_the_rollup"),
        (
            "crates/api/tests/meetings_console.rs",
            "a_governance_body_convenes_its_standing_meeting",
        ),
    ),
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
        raise SystemExit(f"t19-meeting-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t19-meeting-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' and top-level commas (colon for the lead clause)."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    pieces: list[str] = []
    for top in gate.split(";"):
        top = top.strip().rstrip(".").strip()
        depth = 0
        current = ""
        parts: list[str] = []
        for char in top:
            if char == "(":
                depth += 1
            elif char == ")":
                depth -= 1
            if char == "," and depth == 0:
                parts.append(current.strip())
                current = ""
            else:
                current += char
        if current.strip():
            parts.append(current.strip())
        for part in parts:
            lead = "the meeting is a card plus a typed record:"
            if part.startswith(lead):
                head, tail = part.split(":", 1)
                pieces.append(head.strip())
                if tail.strip():
                    pieces.append(tail.strip())
            else:
                pieces.append(part)
    return [part for part in pieces if part]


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


def store_problems() -> list[str]:
    """The structural invariants the gate's code clauses rest on."""
    problems: list[str] = []
    store_path = ROOT / STORE
    if not store_path.is_file():
        return [f"{STORE} is missing"]
    source = read_text(store_path)
    if "let self_approval_allowed = false;" not in source:
        problems.append("close_item_tx no longer pins self_approval_allowed = false (P4)")
    if "!self_approval_allowed && gate.requested_by == Some(position.participant_id)" not in source:
        problems.append("participant_excluded no longer excludes the gate requester (P4)")
    if "record_meeting_decisions_tx" not in source:
        problems.append("close_item_tx no longer writes decisions through record_meeting_decisions_tx")
    if "ty.evidence_minimum" not in source or "evidence_count(&gate.meta)" not in source:
        problems.append("close_item_tx no longer enforces the meeting type's evidence minimum")
    if '"outcome_required"' not in source:
        problems.append("close_item_tx no longer refuses a non-decision item with no outcome")
    if "agenda item(s) have no outcome" not in source:
        problems.append("meetings.close no longer refuses a meeting with an open item")
    return problems


def transcript_chat_problems() -> list[str]:
    """No chat or transcript is a decision: no such table or action exists, only approval_decision."""
    problems: list[str] = []
    for rel in MIGRATIONS:
        path = ROOT / rel
        if not path.is_file():
            problems.append(f"{rel} is missing")
            continue
        for table in re.findall(
            r"(?i)CREATE\s+TABLE(?:\s+IF\s+NOT\s+EXISTS)?\s+([A-Za-z0-9_]+)",
            read_text(path),
        ):
            if "chat" in table.lower() or "transcript" in table.lower():
                problems.append(f"{rel} defines a chat/transcript table {table}")
    actions_path = ROOT / ACTIONS
    if not actions_path.is_file():
        problems.append(f"{ACTIONS} is missing")
    else:
        names = set(re.findall(r'name\s*=\s*"(meetings\.[a-z_]+)"', read_text(actions_path)))
        banned = sorted(name for name in names if "chat" in name or "transcript" in name)
        if banned:
            problems.append(f"meeting actions include chat/transcript actions: {banned}")
        expected = {
            "meetings.schedule",
            "meetings.open",
            "meetings.invite",
            "meetings.respond",
            "meetings.agenda_add",
            "meetings.position",
            "meetings.defer",
            "meetings.close_item",
            "meetings.close",
            "meetings.minutes_publish",
        }
        missing = sorted(expected - names)
        if missing:
            problems.append(f"meeting actions are missing {missing}")
    return problems


def suite_problems() -> list[str]:
    """The eight meetings suites and the web room spec exist and carry tests."""
    problems: list[str] = []
    for rel in SUITES:
        path = ROOT / rel
        if not path.is_file():
            problems.append(f"{rel} is missing")
            continue
        source = read_text(path)
        if "#[tokio::test" not in source:
            problems.append(f"{rel} carries no tokio test")
    spec = ROOT / WEB_SPEC
    if not spec.is_file():
        problems.append(f"{WEB_SPEC} is missing")
    else:
        text = read_text(spec)
        tests = re.findall(r"(?m)^test\(", text)
        if len(tests) < 5:
            problems.append(f"{WEB_SPEC} carries {len(tests)} test(s), expected the room spec")
        if "the owner seat is offered" not in text:
            problems.append(f"{WEB_SPEC} no longer carries the owner-seat room test")
    if not (ROOT / SUITES_SCRIPT).is_file():
        problems.append(f"{SUITES_SCRIPT} is missing")
    return problems


def structural_problems() -> list[str]:
    return store_problems() + transcript_chat_problems() + suite_problems()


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
    elif "check-t19-meeting-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t19-meeting-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + structural_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t19-meeting-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t19-meeting-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t19-meeting-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T19",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t19-meeting-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
    problems.extend(structural_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t19-meeting-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t19-meeting-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
