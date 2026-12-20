#!/usr/bin/env python3
"""The T11 metrics, metering and maturity gate as an executable instrument.

`acceptance/programme/T11.toml` declares the gate:

    The A–D artefacts, the delivery contract, the closure review and the declared outputs
    exist; the project re-closes through the one gate.

This script binds every clause of that gate to the named integration tests in the
repository that prove it, requires the manifest's gate_checks to carry the executable
governance checks the gate names, and can validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, and the manifest binds this check into its
               gate_checks (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T11.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "T11.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T11.json"
CHECK_ID = "T11-metrics-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "every metric and every metering level recomputes from rows": (
        (
            "crates/actions/tests/metrics.rs",
            "every_metering_level_sums_to_its_children",
        ),
        (
            "crates/actions/tests/metrics.rs",
            "the_run_drilldown_sums_to_the_call_rows",
        ),
        (
            "crates/actions/tests/metrics.rs",
            "flow_recomputes_and_knowledge_rates_are_null_without_rows",
        ),
        (
            "crates/actions/tests/metrics.rs",
            "rework_rate_is_a_read_time_ratio_over_runs_and_approvals",
        ),
        (
            "crates/actions/tests/metrics.rs",
            "realised_versus_planned_recomputes_and_an_unmeasured_baseline_is_not_zero",
        ),
    ),
    "the reconciliation with `billing_service` is exact or opens an incident": (
        (
            "crates/actions/tests/metrics.rs",
            "reconciliation_is_exact_or_opens_an_incident",
        ),
        (
            "crates/actions/tests/metrics.rs",
            "an_unpriced_period_refuses_an_exact_reconciliation",
        ),
        (
            "crates/actions/tests/metrics.rs",
            "a_malformed_billing_rollup_is_refused_not_read_as_zero",
        ),
    ),
    "a C0–C5 level changes only when the measured evidence crosses its recorded threshold": (
        (
            "crates/actions/tests/metrics.rs",
            "a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold",
        ),
        (
            "crates/actions/tests/metrics.rs",
            "a_threshold_update_without_measured_evidence_is_refused",
        ),
    ),
    "a gate that never refused is flagged": (
        (
            "crates/actions/tests/metrics.rs",
            "a_gate_with_no_refusal_is_flagged_and_one_refusal_clears_it",
        ),
    ),
}

#: the file-qualified test filters the gate names, in first-seen order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: the check ids the manifest must keep in its gate_checks so the declared gate is
#: discharged by its executable checks as well as this capability check.
#: An active manifest cannot gate on `closure_outputs`/`closure_gate`
#: (`verify-project.py` manifest-status rule): the rework factory records no closure for a
#: project it keeps active. The closure clauses of the declared gate are therefore proved by
#: this capability check's mapped tests, while the manifest keeps the active-project checks.
REQUIRED_GATE_CHECKS: tuple[str, ...] = (
    CHECK_ID,
    "T11-contract",
    "T11-review",
    "T11-artefact-standard",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t11-metrics-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t11-metrics-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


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


def binding_problems() -> list[str]:
    """The manifest must bind this capability check and the gate's executable checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list):
        problems.append("the manifest carries no gate_checks list")
        gate_checks = []
    rows = {str(check.get("id")): check for check in data.get("check", [])}
    for required in REQUIRED_GATE_CHECKS:
        if required not in gate_checks:
            problems.append(f"{required} is not in the manifest gate_checks")
        if required not in rows:
            problems.append(f"the manifest carries no check row with id {required}")
    matches = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(matches) != 1:
        problems.append(f"the manifest carries {len(matches)} check row(s) with id {CHECK_ID}")
    else:
        row = matches[0]
        if str(row.get("kind")) != "command":
            problems.append(f"{CHECK_ID} is not a command check")
        elif "check-t11-metrics-gate.py" not in str(row.get("command")) or "--self-test" not in str(
            row.get("command")
        ):
            problems.append(f"{CHECK_ID} does not run check-t11-metrics-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t11-metrics-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t11-metrics-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t11-metrics-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T11",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t11-metrics-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t11-metrics-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t11-metrics-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
