#!/usr/bin/env python3
"""The S18 kata continuous-improvement gate as an executable instrument.

`acceptance/programme/S18.toml` declares the gate:

    The end-to-end proof is one real katas-tenant iteration: a candidate `capability_agent`
    version, one run, a comparison against the promoted baseline under a metric declared on
    the run before it starts (`graded` or `all_cases`), and a recorded keep/revert — with the
    screen showing the same numbers.

This script binds every clause of that gate to the named executable tests in the repository
that prove it, and fails when the manifest drops a clause, a named test disappears or stops
being a test, or the manifest stops binding this check into its gate_checks.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists as an annotated test in its named file, and the manifest binds
               this check (no cargo)
  --check      assert the same mapping and binding plus a fresh received receipt carries the
               S18-kata-gate check as pass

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
MANIFEST = ROOT / "acceptance" / "programme" / "S18.toml"
RECEIPT = ROOT / "docs" / "evidence" / "rework" / "S18.json"
CHECK_ID = "S18-kata-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
#: Rust tests are named by their annotated `fn`; the TypeScript e2e specs by their `test("…")`
#: title.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "The end-to-end proof is one real katas-tenant iteration: a candidate "
        "`capability_agent` version, one run, a comparison against the promoted baseline "
        "under a metric declared on the run before it starts (`graded` or `all_cases`), "
        "and a recorded keep/revert"
    ): (
        # one real katas-tenant iteration
        (
            "crates/actions/tests/kata_tenant.rs",
            "a_systemic_kata_opens_in_the_kata_tenant",
        ),
        (
            "crates/actions/tests/kata_tenant.rs",
            "the_kata_pins_its_target_tenant_and_writes_no_target_row",
        ),
        # a candidate capability_agent version, one run
        (
            "crates/actions/tests/kata_benchmark.rs",
            "a_benchmark_instrument_measures_the_recorded_verdict_and_closes",
        ),
        (
            "crates/api/tests/benchmark_arm.rs",
            "a_ready_subject_is_measurable_and_the_run_pins_its_version",
        ),
        # a comparison against the promoted baseline
        (
            "crates/actions/tests/kata_benchmark.rs",
            "a_promoted_conveyor_baseline_is_accepted",
        ),
        (
            "crates/actions/tests/kata_benchmark.rs",
            "a_conveyor_baseline_that_is_not_promoted_is_refused",
        ),
        (
            "crates/actions/tests/kata_benchmark.rs",
            "a_control_baseline_is_refused",
        ),
        (
            "crates/api/tests/benchmark_trend.rs",
            "the_trend_reads_each_point_against_the_promoted_baseline",
        ),
        # under a metric declared on the run before it starts (graded or all_cases)
        (
            "crates/actions/tests/benchmark_start.rs",
            "a_declared_verdict_metric_needs_a_baseline_and_a_complete_suite",
        ),
        (
            "crates/actions/tests/kata_benchmark.rs",
            "an_all_cases_candidate_measures_the_all_cases_pairing",
        ),
        (
            "crates/actions/tests/benchmark_trend_metric.rs",
            "the_trend_reads_the_declared_metric_and_still_exposes_the_graded_view",
        ),
        (
            "apps/server/tests/benchmark_improvement.rs",
            "an_all_cases_candidate_keeps_on_the_full_suite_pairing",
        ),
        # a recorded keep/revert
        (
            "crates/actions/tests/kata_benchmark.rs",
            "an_inconclusive_verdict_is_flat_and_never_reverts",
        ),
        (
            "crates/actions/tests/kata_benchmark.rs",
            "an_unjudged_candidate_is_refused",
        ),
        (
            "crates/actions/tests/kata_revert.rs",
            "a_measured_regression_reverts_the_candidate",
        ),
        (
            "crates/actions/tests/kata_revert.rs",
            "a_flat_or_incomparable_result_adopts_nothing",
        ),
        (
            "apps/server/tests/benchmark_improvement.rs",
            "the_loop_reads_and_compares_through_the_public_actions",
        ),
    ),
    "with the screen showing the same numbers.": (
        (
            "apps/web/e2e/improvement.spec.ts",
            "the seeded suite shows its controls, baseline, verdicts and "
            "significance-gated regressions",
        ),
        (
            "apps/web/e2e/improvement.spec.ts",
            "the coverage suite shows an all-cases keep the graded view cannot see",
        ),
        (
            "apps/web/src/screens/improvement.rs",
            "the_all_cases_cell_names_the_metric_and_a_small_p_is_never_zero",
        ),
        (
            "crates/api/tests/benchmark_trend.rs",
            "a_regression_flag_requires_significance_and_the_point_carries_the_verdict",
        ),
    ),
}

#: the file-qualified test references the gate names, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))

RUST_TEST = re.compile(
    r"#\[\s*(?:tokio::)?test\b[^\]]*\]\s*(?:async\s+)?fn\s+(\w+)\s*\(", re.S
)
TS_TEST = re.compile(r"""\btest\(\s*["'`]([^"'`]+)["'`]""")


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s18-kata-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s18-kata-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' and em-dash boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in re.split(r"[;—]", gate) if part.strip()]


def named_tests(path: str, source: str) -> set[str]:
    """The annotated test names defined in a named test file (Rust or TypeScript)."""
    if path.endswith(".rs"):
        return set(RUST_TEST.findall(source))
    if path.endswith(".ts"):
        return set(TS_TEST.findall(source))
    return set()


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
                    sources[path] = named_tests(path, read_text(file_path))
            if name not in sources[path]:
                problems.append(f"{name} is not a defined test in {path}")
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
    elif "check-s18-kata-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s18-kata-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s18-kata-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s18-kata-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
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
                row.get("id"): row
                for row in receipt.get("checks", [])
                if isinstance(row, dict)
            }
            row = by_id.get(CHECK_ID)
            if not isinstance(row, dict):
                problems.append(f"the receipt carries no {CHECK_ID} check")
            elif row.get("result") != "pass" or row.get("exit") != 0:
                problems.append(f"the receipt recorded {CHECK_ID} as {row.get('result')!r}")
    if problems:
        for problem in problems:
            print(f"s18-kata-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s18-kata-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound; "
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
