#!/usr/bin/env python3
"""The S19 eval builder gate as an executable instrument.

`acceptance/programme/S19.toml` declares the gate:

    S19 is accepted when its twelve-step gate is green: ten tables RLS-forced and `0026` in
    the ledger, the second pending sign-off refused, no run without both sign-offs, the answer
    key unreachable from the subject input, the held-out wall enforced by access, a failed
    attempt unable to occupy its `(case,rep)` slot, cost derived with no cost column, the
    oracle ≈100% and null ≈0% controls, the variant grammar and grade shape enforced as
    database invariants, no answer-key or sign-off action machine-reachable, the served surface
    matching the lock, and `rbuild --gate`.

This script binds every clause of that gate to the named tests and executable checks in the
repository that prove it, and proves the source invariants the clauses name: migration 0026
creates the ten S19 tables with enabled and forced RLS, the served spec lock carries the eval
operations and is checked in CI, and the plan's §7 gate route is the GitHub-hosted
`.github/workflows/preflight.yml` (plus the ci-public suite) that replaced the retired
`rbuild --gate` (owner direction 2026-11-20).

Modes:
  --self-test  assert every manifest gate clause maps to a named existing test or executable
               check, the manifest binds this check, and the source invariants hold (no cargo)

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
MANIFEST = ROOT / "acceptance" / "programme" / "S19.toml"
CHECK_ID = "S19-eval-gate"

#: the manifest gate, clause by clause, and the (file, name) that prove each one.
#: `.rs` names are Rust `fn`/`async fn` test names; any other file is an executable check whose
#: named marker must appear in it.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "ten tables RLS-forced and `0026` in the ledger": (
        ("crates/store/tests/eval_schema.rs", "ten_tables_rls_forced_and_0026_applied"),
    ),
    "the second pending sign-off refused": (
        ("crates/store/tests/eval_signoff_idx.rs", "a_second_pending_signoff_is_refused"),
    ),
    "no run without both sign-offs": (
        (
            "crates/actions/tests/eval_signoff_gate.rs",
            "both_signoffs_a_metric_and_a_locked_split_are_what_makes_an_eval_ready",
        ),
        ("crates/actions/tests/eval_runs.rs", "start_names_every_missing_gate_in_one_answer"),
    ),
    "the answer key unreachable from the subject input": (
        ("crates/domain/tests/eval_isolation.rs", "subject_input_carries_no_expected_bytes"),
        (
            "crates/domain/tests/eval_grade.rs",
            "the_answer_key_never_reaches_the_subject_request",
        ),
    ),
    "the held-out wall enforced by access": (
        (
            "crates/api/tests/eval_heldout.rs",
            "an_agent_reads_the_instrument_but_never_the_held_out_half",
        ),
    ),
    "a failed attempt unable to occupy its `(case,rep)` slot": (
        (
            "crates/store/tests/eval_slot.rs",
            "a_result_slot_is_unique_and_a_failed_attempt_never_fills_it",
        ),
        (
            "apps/server/tests/eval_controls.rs",
            "an_induced_error_is_a_classified_attempt_and_never_a_slot",
        ),
    ),
    "cost derived with no cost column": (
        ("crates/store/tests/eval_constraints.rs", "no_eval_table_has_a_cost_column"),
        (
            "crates/actions/tests/eval_report.rs",
            "every_amount_is_derived_from_the_ledger_and_the_remainder_is_explicit",
        ),
        (
            "crates/actions/tests/eval_accounting.rs",
            "the_report_and_the_climb_agree_to_the_cent_on_the_same_model",
        ),
    ),
    "the oracle ≈100% and null ≈0% controls": (
        (
            "apps/server/tests/eval_controls.rs",
            "the_oracle_scores_one_through_the_runner_and_grader",
        ),
        (
            "apps/server/tests/eval_controls.rs",
            "the_null_scores_zero_through_the_runner_and_grader",
        ),
        (
            "crates/domain/tests/eval_grade.rs",
            "the_oracle_scores_every_case_and_the_null_scores_none",
        ),
    ),
    "the variant grammar and grade shape enforced as database invariants": (
        (
            "crates/store/tests/eval_constraints.rs",
            "a_bad_variant_a_scalar_grade_and_a_long_label_are_refused_by_name",
        ),
    ),
    "no answer-key or sign-off action machine-reachable": (
        (
            "crates/actions/tests/registry.rs",
            "no_eval_signoff_or_answer_key_action_is_machine_reachable",
        ),
    ),
    "the served surface matching the lock": (
        (
            "crates/actions/tests/schema_contract.rs",
            "the_lock_matches_the_served_document",
        ),
        ("scripts/ci/served-spec-lock.sh", "--check"),
    ),
    "`rbuild --gate`": (
        (
            "scripts/ci/tests/gate_text.sh",
            "check_route docs/plans/slices/S19-eval-builder.md S19",
        ),
    ),
}

#: every (file, name) entry the gate names, first-seen order, deduplicated.
ENTRIES: tuple[tuple[str, str], ...] = tuple(
    dict.fromkeys(entry for clause in CLAUSES.values() for entry in clause)
)

#: the ten S19 tables (eval_climb is S20's; a LIKE 'eval%' would count it wrongly).
S19_TABLES: tuple[str, ...] = (
    "eval",
    "eval_version",
    "eval_case",
    "eval_metric",
    "eval_run",
    "eval_case_result",
    "eval_attempt_error",
    "eval_trace",
    "eval_audit",
    "eval_audit_finding",
)

#: the eval operations the served-spec lock must carry for the served surface to be S19's.
LOCK_PROBES: tuple[str, ...] = (
    "POST /api/actions/eval_runs.start/invocations",
    "POST /api/actions/eval_cases.import/invocations",
    "POST /api/actions/eval_audits.start/invocations",
    "POST /api/actions/eval_results.list/invocations",
    "POST /api/actions/eval_signoffs.request/invocations",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s19-eval-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s19-eval-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    if ": " in gate:
        gate = gate.split(": ", 1)[1]
    clauses: list[str] = []
    for part in gate.split(", "):
        clause = part.strip()
        if clause.startswith("and "):
            clause = clause[4:].strip()
        if clause.endswith("."):
            clause = clause[:-1].rstrip()
        if clause:
            clauses.append(clause)
    return clauses


def entry_defined(path: str, name: str) -> bool:
    """A Rust test fn name exists, or another executable check carries its marker."""
    file_path = ROOT / path
    if not file_path.is_file():
        return False
    source = read_text(file_path)
    if path.endswith(".rs"):
        defined = set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))
        return name in defined
    if path.endswith(".ts"):
        return bool(re.search(rf"""test\(\s*["']{re.escape(name)}["']""", source))
    return name in source


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named entry defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if len(declared) != 12:
        problems.append(f"the manifest gate has {len(declared)} clauses, expected 12")
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            if not (ROOT / path).is_file():
                problems.append(f"{path} is missing")
            elif not entry_defined(path, name):
                problems.append(f"{name!r} is not defined in {path}")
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
    elif "check-s19-eval-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s19-eval-gate.py --self-test")
    return problems


def source_invariant_problems() -> list[str]:
    """The clauses' source invariants: migration 0026, the lock, and the current gate route."""
    problems: list[str] = []

    # 1. Migration 0026 creates the ten S19 tables and gives each enabled and forced RLS.
    migration = ROOT / "migrations" / "0026_s19_eval.sql"
    if not migration.is_file():
        problems.append("migrations/0026_s19_eval.sql is missing")
    else:
        sql = read_text(migration)
        for table in S19_TABLES:
            if not re.search(rf"CREATE TABLE\s+{table}\s*\(", sql):
                problems.append(f"migration 0026 does not create table {table}")
            if not re.search(rf"ALTER TABLE\s+{table}\s+ENABLE ROW LEVEL SECURITY", sql):
                problems.append(f"migration 0026 does not ENABLE RLS on {table}")
            if not re.search(rf"ALTER TABLE\s+{table}\s+FORCE\s+ROW LEVEL SECURITY", sql):
                problems.append(f"migration 0026 does not FORCE RLS on {table}")

    # 2. The served spec lock exists and carries the eval operations it binds; CI checks it.
    lock_path = ROOT / "served-spec.lock.json"
    if not lock_path.is_file():
        problems.append("served-spec.lock.json is missing")
    else:
        try:
            lock = json.loads(read_text(lock_path))
        except json.JSONDecodeError as error:
            problems.append(f"served-spec.lock.json is not JSON: {error}")
        else:
            operations = lock.get("operations") if isinstance(lock, dict) else None
            if not isinstance(operations, dict):
                problems.append("served-spec.lock.json carries no operations object")
            else:
                for operation in LOCK_PROBES:
                    if operation not in operations:
                        problems.append(f"served-spec.lock.json lacks {operation}")
                eval_operations = [key for key in operations if "/eval" in key]
                if len(eval_operations) < 40:
                    problems.append(
                        f"served-spec.lock.json carries only {len(eval_operations)} eval operations"
                    )
    ci_public = ROOT / ".github" / "workflows" / "ci-public.yml"
    if not ci_public.is_file():
        problems.append(".github/workflows/ci-public.yml is missing")
    else:
        workflow = read_text(ci_public)
        for marker in (
            "served-spec-lock.sh --binary target/debug/conveyor --check",
            "--print-openapi --check-lock",
            "cargo fmt --all -- --check",
            "cargo clippy --all-targets --locked -- -D warnings",
            "nextest run --profile ci --no-tests=fail",
        ):
            if marker not in workflow:
                problems.append(f"ci-public.yml does not run {marker!r}")

    # 3. The retired `rbuild --gate` clause is bound to the current CI route: preflight.yml plus
    #    the ci-public suite, as gate_text.sh enforces for the plan's §7 Gate section.
    preflight = ROOT / ".github" / "workflows" / "preflight.yml"
    if not preflight.is_file():
        problems.append(".github/workflows/preflight.yml is missing")
    elif "rust-preflight.yml" not in read_text(preflight):
        problems.append("preflight.yml does not run the rust-preflight workflow")
    gate_text = ROOT / "scripts" / "ci" / "tests" / "gate_text.sh"
    if not gate_text.is_file():
        problems.append("scripts/ci/tests/gate_text.sh is missing")
    else:
        script = read_text(gate_text)
        for marker in (
            "check_route docs/plans/slices/S19-eval-builder.md S19",
            ".github/workflows/preflight.yml",
        ):
            if marker not in script:
                problems.append(f"gate_text.sh does not enforce {marker!r}")
    plan = ROOT / "docs" / "plans" / "slices" / "S19-eval-builder.md"
    if not plan.is_file():
        problems.append("docs/plans/slices/S19-eval-builder.md is missing")
    else:
        text = read_text(plan)
        match = re.search(r"(?ms)^## 7\. Gate\n(.*?)(?=^## |\Z)", text)
        if not match:
            problems.append("the S19 plan has no '## 7. Gate' section")
        else:
            section = match.group(1)
            if "rbuild" in section:
                problems.append("the S19 plan §7 still names the retired rbuild")
            if ".github/workflows/preflight.yml" not in section:
                problems.append("the S19 plan §7 does not name .github/workflows/preflight.yml")
        if "rbuild" in text and "<!-- historical-rbuild -->" not in text:
            problems.append("the S19 plan's historical rbuild text is not banner-labelled")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems() + source_invariant_problems()
    if problems:
        for problem in problems:
            print(f"s19-eval-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s19-eval-gate: {len(CLAUSES)} clauses and {len(ENTRIES)} tests are mapped and bound")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="check the mapping, binding and source invariants without cargo",
    )
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    parser.print_help()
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
