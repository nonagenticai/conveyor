#!/usr/bin/env python3
"""The S06 control-plane gate as an executable instrument.

`acceptance/programme/S06.toml` declares the gate:

    the golden card-type×list path, dual-control approval and retry

This script binds every clause of that gate to the named tests in the repository that prove it,
and asserts that the manifest binds this check into its `gate_checks`. It is the no-cargo
self-test the verifier runs; the named tests themselves are the Rust integration suites that
execute in CI.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, and the manifest binds this check (no cargo)

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path
import importlib.util
import json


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
MANIFEST = ROOT / "acceptance" / "programme" / "S06.toml"
CHECK_ID = "S06-control-gate"
SCRIPT = "scripts/check-s06-control-gate.py"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "golden card-type×list path": (
        (
            "crates/api/tests/golden_path.rs",
            "the_golden_path_claim_run_gate_approve_finish_and_move_to_done",
        ),
        (
            "crates/api/tests/claim_race.rs",
            "twenty_concurrent_claims_with_one_if_match_produce_one_winner_and_one_fence",
        ),
        (
            "crates/actions/tests/board_satellites.rs",
            "cards_move_obeys_the_matrix_emits_one_event_and_races_on_one_if_match",
        ),
    ),
    "dual-control approval": (
        (
            "crates/api/tests/approval_dual.rs",
            "dual_control_needs_two_distinct_approvers_and_announces_only_the_terminal_decision",
        ),
        (
            "crates/api/tests/approval_dual.rs",
            "the_requester_cannot_decide_their_own_gate",
        ),
        (
            "crates/api/tests/approval_dual.rs",
            "decided_by_kind_is_derived_from_the_actor_never_from_the_input",
        ),
        (
            "crates/api/tests/channel_inbound.rs",
            "a_mapped_senders_reply_is_that_principals_decision_with_its_transport",
        ),
    ),
    "retry": (
        (
            "apps/server/tests/run_retry.rs",
            "a_dead_driving_job_is_reaped_as_crashed_and_the_next_attempt_is_two",
        ),
        ("apps/server/tests/run_retry.rs", "duplicate_retry_dispatches_once"),
        (
            "apps/server/tests/delivery_retry.rs",
            "a_failing_telegram_transport_exhausts_the_budget_and_the_backoff_grows",
        ),
        (
            "apps/server/tests/delivery_retry.rs",
            "messages_send_writes_one_delivery_and_one_deduped_job_per_recipient",
        ),
    ),
}

#: the file-qualified test filters the gate names, in order.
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
        raise SystemExit(f"s06-control-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s06-control-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_gate() -> str:
    return str(manifest().get("project", {}).get("gate") or "").strip()


def defined_tests(source: str) -> set[str]:
    """Every top-level ``async fn`` or ``fn`` name in a test file."""
    return set(re.findall(r"(?m)^(?:pub\s+)?(?:async\s+)?fn (\w+)\(", source))


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined in its file."""
    problems: list[str] = []
    gate = manifest_gate().lower()
    if not gate:
        problems.append("the manifest declares no gate")
    for clause in CLAUSES:
        lowered = clause.lower()
        if lowered not in gate:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    if gate:
        # What remains of the gate prose after its clauses must be only framing: no unmapped
        # obligation may sit outside the clause map.
        stripped = re.sub(r"^s06'?s gate is the ", "", gate).rstrip(".")
        for clause in CLAUSES:
            stripped = stripped.replace(clause.lower(), " ")
        stripped = re.sub(r"\band\b|[,.\s]+", "", stripped)
        if stripped:
            problems.append(f"manifest gate carries unmapped text: {stripped!r}")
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
    elif "check-s06-control-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s06-control-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s06-control-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s06-control-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    return 2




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

def _gate_generic_check():
    root = globals().get("ROOT", Path(__file__).resolve().parent.parent)
    problems = []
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
    try:
        problems.extend(gate_evidence.project_receipt_problems(root, globals()))
    except Exception as error:
        problems.append(str(error))
    if problems:
        for problem in problems:
            print(f"{_gate_prefix()}: {problem}", file=sys.stderr)
        return 1
    print(f"{_gate_prefix()}: the receipt records content-bound evidence for the mapped gate")
    return 0

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if True and "--check" in args:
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
