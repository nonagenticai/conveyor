#!/usr/bin/env python3
"""The S20 eval-hillclimb gate as an executable instrument.

`acceptance/programme/S20.toml` declares the gate:

    S20 is accepted when its gate is green: one RLS-forced table with `0029` in the ledger and
    no spend column, no round before the plan is signed, the train/test split immovable by a
    climb, a grader fix re-grading stored transcripts into a new run, the comparison refusing
    across versions, graders or splits, the revert rules in the domain machine, a fourth content
    round refused after a stall, the cost walk's gates registered before round 1, the final
    report naming the winner, the served surface matching the lock, and `rbuild --gate`.

This script binds every clause of that gate to the named tests and executable gate files in the
repository that prove it, checks the migration ledger carries `0029`, runs the served-spec-lock
refusal fixture (no compile), and can validate the recorded fresh-evidence receipt.

The final clause names `rbuild --gate`, the build tool retired on 2026-11-20 (CONTRACT §16); the
current route named by the slice plan's §7 Gate is the GitHub-hosted `preflight.yml` and the
diff-scoped `scripts/ci/gate-affected.sh`, which this script binds in its place.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests/artefacts, the
               migration ledger and served-spec lock agree, and the manifest binds this check
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S20.json` records
               this check as passing

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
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
MANIFEST = ROOT / "acceptance" / "programme" / "S20.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S20.json"
CHECK_ID = "S20-eval-gate"

#: the manifest gate, clause by clause, and the named proof each one maps to.
#: entry kinds: "test" -> a top-level fn in a Rust test file; "text" -> a literal marker in an
#: executable file, migration or plan.
CLAUSES: dict[str, tuple[tuple[str, str, str], ...]] = {
    "one RLS-forced table with `0029` in the ledger and no spend column": (
        (
            "test",
            "crates/store/tests/eval_climb_schema.rs",
            "one_table_rls_forced_and_the_climb_exists",
        ),
        (
            "test",
            "crates/store/tests/eval_climb_schema.rs",
            "no_climb_spend_column",
        ),
        (
            "text",
            "crates/store/src/migrate.rs",
            '(29, "s20 eval climb report".to_owned())',
        ),
        (
            "text",
            "migrations/0029_s20_eval_climb_report.sql",
            "ALTER TABLE eval_climb",
        ),
    ),
    "no round before the plan is signed": (
        (
            "test",
            "crates/actions/tests/eval_climb_gate.rs",
            "no_round_before_the_plan_is_signed_and_none_without_a_baseline",
        ),
    ),
    "the train/test split immovable by a climb": (
        (
            "test",
            "crates/actions/tests/eval_climb_gate.rs",
            "a_climb_cannot_redraw_the_split",
        ),
    ),
    "a grader fix re-grading stored transcripts into a new run": (
        (
            "test",
            "crates/actions/tests/eval_regrade.rs",
            "a_regrade_creates_a_new_variant_and_one_job_per_stored_slot",
        ),
        (
            "test",
            "crates/actions/tests/eval_regrade.rs",
            "an_ordinal_whose_input_changed_is_skipped_and_counted",
        ),
    ),
    "the comparison refusing across versions, graders or splits": (
        (
            "test",
            "crates/actions/tests/eval_compare.rs",
            "compare_refuses_two_versions_or_graders_or_splits",
        ),
        (
            "test",
            "crates/domain/tests/eval_climb_rules.rs",
            "a_comparison_across_versions_graders_or_splits_is_refused",
        ),
    ),
    "the revert rules in the domain machine": (
        (
            "test",
            "crates/domain/tests/eval_climb_rules.rs",
            "both_signals_up_is_the_only_unambiguous_keep",
        ),
        (
            "test",
            "crates/domain/tests/eval_climb_rules.rs",
            "train_up_and_held_out_flat_is_a_revert",
        ),
        (
            "test",
            "crates/domain/tests/eval_climb_rules.rs",
            "a_train_down_held_out_up_pattern_needs_a_second_witness",
        ),
        (
            "test",
            "crates/domain/tests/eval_climb_rules.rs",
            "a_dropping_held_out_number_is_never_kept",
        ),
    ),
    "a fourth content round refused after a stall": (
        (
            "test",
            "crates/actions/tests/eval_stall.rs",
            "a_fourth_content_round_is_refused",
        ),
        (
            "test",
            "crates/domain/tests/eval_climb_rules.rs",
            "a_fourth_content_round_is_refused",
        ),
    ),
    "the cost walk's gates registered before round 1": (
        (
            "test",
            "crates/actions/tests/eval_cost_walk.rs",
            "no_round_without_registered_gates",
        ),
        (
            "test",
            "crates/domain/tests/eval_climb_rules.rs",
            "a_cost_walk_cannot_skip_a_lever",
        ),
    ),
    "the final report naming the winner": (
        (
            "test",
            "crates/actions/tests/eval_final.rs",
            "a_two_round_climb_keeps_one_round_and_reverts_the_other_with_the_reason_recorded",
        ),
    ),
    "the served surface matching the lock": (
        (
            "test",
            "crates/actions/tests/schema_contract.rs",
            "the_lock_matches_the_served_document",
        ),
        (
            "text",
            ".github/workflows/ci-public.yml",
            "--print-openapi --check-lock",
        ),
        (
            "text",
            "scripts/ci/served-spec-lock.sh",
            "--self-test",
        ),
    ),
    "`rbuild --gate`": (
        (
            "text",
            ".github/workflows/preflight.yml",
            "rbuild retired 2026-11-20",
        ),
        (
            "text",
            ".github/workflows/preflight.yml",
            "rust-preflight.yml",
        ),
        (
            "text",
            "scripts/ci/gate-affected.sh",
            "the local mirror of a CI shard",
        ),
        (
            "text",
            "docs/plans/slices/S20-eval-hillclimb.md",
            "compile/lint verdict is `preflight.yml`",
        ),
    ),
}

#: the file-qualified named tests the gate binds, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(
        f"{path}::{name}"
        for entries in CLAUSES.values()
        for kind, path, name in entries
        if kind == "test"
    )
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s20-eval-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s20-eval-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on the list separators after `green:` into its eleven clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    tail = gate.split(":", 1)[1].strip() if ":" in gate else gate
    # The comparison clause carries commas inside it; protect them from the list split.
    protected = tail.replace(
        "across versions, graders or splits", "across versions<COMMA> graders or splits"
    )
    clauses: list[str] = []
    for part in protected.split(","):
        clause = part.strip().replace("<COMMA>", ",")
        if clause.startswith("and "):
            clause = clause[4:]
        clause = clause.rstrip(".")
        if clause:
            clauses.append(clause)
    return clauses


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a Rust file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def mapping_problems() -> list[str]:
    """Every manifest clause mapped, and every named test or marker present."""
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
    sources: dict[str, str] = {}
    tests: dict[str, set[str]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for kind, path, name in entries:
            file_path = ROOT / path
            if path not in sources:
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    sources[path] = ""
                else:
                    sources[path] = read_text(file_path)
                    tests[path] = defined_tests(sources[path])
            if not file_path.is_file():
                continue
            if kind == "test":
                if name not in tests[path]:
                    problems.append(f"{name} is not defined in {path}")
            elif kind == "text":
                if name not in sources[path]:
                    problems.append(f"{path} does not carry the marker {name!r}")
            else:
                problems.append(f"unknown mapping kind {kind!r} for {clause!r}")
    return problems


def ledger_problems() -> list[str]:
    """`0029` is in the migration ledger and the ledger checker agrees with the files."""
    problems: list[str] = []
    migrate = ROOT / "crates" / "store" / "src" / "migrate.rs"
    migration = ROOT / "migrations" / "0029_s20_eval_climb_report.sql"
    if not migration.is_file():
        problems.append("migrations/0029_s20_eval_climb_report.sql is missing")
    if not migrate.is_file() or '(29, "s20 eval climb report".to_owned())' not in read_text(migrate):
        problems.append("crates/store/src/migrate.rs does not carry migration 29 in its ledger")
    checker = ROOT / "scripts" / "check-migration-ledger.py"
    if not checker.is_file():
        problems.append("scripts/check-migration-ledger.py is missing")
    else:
        completed = subprocess.run(
            [sys.executable, "-I", str(checker), "--check"],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if completed.returncode != 0:
            problems.append(
                "check-migration-ledger.py --check failed: "
                + (completed.stderr.strip() or completed.stdout.strip())
            )
    return problems


def served_lock_problems() -> list[str]:
    """The served-spec-lock refusal fixture passes without compiling."""
    problems: list[str] = []
    script = ROOT / "scripts" / "ci" / "served-spec-lock.sh"
    if not script.is_file():
        return ["scripts/ci/served-spec-lock.sh is missing"]
    completed = subprocess.run(
        ["bash", str(script), "--self-test"],
        cwd=ROOT,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0 or "failed=0" not in completed.stdout:
        problems.append(
            "served-spec-lock.sh --self-test failed: "
            + (completed.stderr.strip() or completed.stdout.strip() or f"exit {completed.returncode}")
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
    elif (
        "check-s20-eval-gate.py" not in str(rows[0].get("command"))
        or "--self-test" not in str(rows[0].get("command"))
    ):
        problems.append(f"{CHECK_ID} does not run check-s20-eval-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = (
        mapping_problems()
        + ledger_problems()
        + served_lock_problems()
        + binding_problems()
    )
    if problems:
        for problem in problems:
            print(f"s20-eval-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s20-eval-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound; "
        "migration ledger 0029 and served-spec lock agree"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s20-eval-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S20",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s20-eval-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(ledger_problems())
    problems.extend(served_lock_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"s20-eval-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s20-eval-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
