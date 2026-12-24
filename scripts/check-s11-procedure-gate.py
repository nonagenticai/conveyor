#!/usr/bin/env python3
"""The S11 process / procedure gate as an executable instrument.

`acceptance/programme/S11.toml` declares the gate:

    S11's gate is author → publish → execute a procedure run; §7 adds the gate, refusal,
    retry and publish-time proofs.

This script binds every clause of that gate to the named tests in the repository that prove
it, and fails when the manifest drops the clause, a named test disappears, or the manifest
stops binding this check into its gate_checks.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, and the manifest binds this check (no cargo)
  --check      assert the same mapping and binding plus a fresh received receipt carries the
               S11-procedure-gate check as pass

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
MANIFEST = ROOT / "acceptance" / "programme" / "S11.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S11.json"
CHECK_ID = "S11-procedure-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "S11's gate is author → publish → execute a procedure run": (
        # author
        ("crates/actions/tests/process.rs", "the_family_lifecycle_over_http"),
        (
            "crates/actions/tests/procedures.rs",
            "create_update_publish_and_retire_over_http",
        ),
        # publish
        ("crates/actions/tests/process.rs", "publish_freezes_the_revision_and_emits_one_event"),
        (
            "crates/actions/tests/procedures.rs",
            "one_published_version_per_key_and_only_one_draft",
        ),
        # execute a procedure run
        (
            "crates/actions/tests/process_start.rs",
            "start_materialises_the_run_and_enqueues_the_first_step",
        ),
        (
            "crates/actions/tests/process_start.rs",
            "only_the_published_version_can_start",
        ),
        (
            "crates/actions/tests/process_step.rs",
            "a_step_claims_runs_and_records_its_resolved_input_and_output",
        ),
        (
            "crates/actions/tests/process_step.rs",
            "a_step_chains_the_next_position_and_the_last_step_succeeds_the_run",
        ),
    ),
    "§7 adds the gate, refusal, retry and publish-time proofs.": (
        # gate
        (
            "crates/actions/tests/process_step.rs",
            "a_gated_step_parks_on_an_approval_without_invoking_anything",
        ),
        (
            "crates/actions/tests/process_step.rs",
            "an_approved_gate_records_the_step_once_without_invoking_an_action",
        ),
        (
            "crates/actions/tests/process_step.rs",
            "a_rejected_gate_with_fail_closes_the_run_and_skips_the_rest",
        ),
        (
            "crates/actions/tests/process_step.rs",
            "an_expired_gate_applies_the_steps_on_error",
        ),
        # refusal
        ("crates/actions/tests/process.rs", "publish_refusals_are_named_slugs"),
        (
            "crates/actions/tests/process_step.rs",
            "an_unresolved_template_is_a_recorded_failure_not_a_crash",
        ),
        (
            "crates/actions/tests/process_start.rs",
            "a_card_type_mismatch_is_refused_and_a_typeless_process_is_not",
        ),
        (
            "crates/actions/tests/process_start.rs",
            "a_second_start_for_the_same_card_is_refused",
        ),
        # retry
        (
            "crates/actions/tests/process_step.rs",
            "retry_appends_a_new_attempt_and_stops_at_the_cap",
        ),
        # publish-time proofs
        (
            "crates/actions/tests/process_step.rs",
            "a_member_may_not_publish_an_action_they_cannot_invoke",
        ),
        (
            "crates/actions/tests/process_publish_audit_gate.rs",
            "a_high_finding_refuses_the_first_publish_and_an_acknowledgement_overrides_it",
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
        raise SystemExit(f"s11-procedure-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s11-procedure-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level ``async fn`` name in a test file."""
    return set(re.findall(r"(?m)^async fn (\w+)\(", source))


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
    elif "check-s11-procedure-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s11-procedure-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s11-procedure-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s11-procedure-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The mapping holds and the committed fresh-evidence receipt carries the check as pass."""
    problems = mapping_problems() + binding_problems()
    if not RECEIPT.is_file():
        problems.append(f"no receipt at {RECEIPT.relative_to(ROOT)}")
    else:
        try:
            receipt = json.loads(read_text(RECEIPT))
        except json.JSONDecodeError as error:
            problems.append(f"the receipt is not JSON: {error}")
        else:
            by_id = {
                check.get("id"): check
                for check in receipt.get("checks", [])
                if isinstance(check, dict)
            }
            row = by_id.get(CHECK_ID)
            if not isinstance(row, dict):
                problems.append(f"the receipt carries no {CHECK_ID} check")
            elif row.get("result") != "pass" or row.get("exit") != 0:
                problems.append(f"the receipt recorded {CHECK_ID} as {row.get('result')!r}")
    if problems:
        for problem in problems:
            print(f"s11-procedure-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s11-procedure-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound; "
        "the receipt records the check as pass"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--check", action="store_true", help="validate mapping and receipt")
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
