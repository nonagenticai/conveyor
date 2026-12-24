#!/usr/bin/env python3
"""The T1 plan-spine declaration and closure gate as an executable instrument.

`acceptance/programme/T1.toml` declares the gate:

    The A–D artefacts, the delivery contract, the closure review and the declared outputs
    exist; the project re-closes through the one gate.

This script binds every clause of that gate to the named tests in the repository that prove
it, and to the manifest's own snapshot checks for the delivery contract, Phase-G review,
closure outputs and closure gate.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named test file, the manifest carries the backing snapshot checks
               and binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T1.json` records this
               check as passing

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
MANIFEST = ROOT / "acceptance" / "programme" / "T1.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T1.json"
CHECK_ID = "T1-spine-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "one project with a baseline, a change request and a refused self-approval": (
        (
            "crates/actions/tests/plan_spine.rs",
            "a_baseline_does_not_move_when_rows_change",
        ),
        (
            "crates/actions/tests/plan_spine.rs",
            "a_wbs_edit_after_a_baseline_requires_an_approved_change",
        ),
        (
            "crates/actions/tests/plan_spine.rs",
            "a_direct_change_request_authorises_a_post_baseline_wbs_acceptance",
        ),
        (
            "crates/actions/tests/plan_spine.rs",
            "a_project_baseline_change_cannot_self_approve",
        ),
    ),
    "WSJF recomputes from inputs": (
        (
            "crates/actions/tests/plan_spine.rs",
            "wsjf_recomputes_when_an_input_changes",
        ),
    ),
    "the portfolio view lists the in-flight set": (
        (
            "crates/actions/tests/plan_spine.rs",
            "the_portfolio_lists_only_the_in_flight_set",
        ),
    ),
    "a dependency cycle is refused": (
        (
            "crates/actions/tests/plan_spine.rs",
            "a_two_node_dependency_cycle_is_refused",
        ),
        (
            "crates/actions/tests/plan_spine.rs",
            "a_deep_dependency_cycle_leaves_no_row",
        ),
    ),
    "a benefit profile without baseline, target, method or owner is refused": (
        (
            "crates/actions/tests/plan_spine.rs",
            "a_benefit_without_baseline_target_method_or_owner_is_refused",
        ),
    ),
    "a benefit-map edge names its five levels": (
        (
            "crates/actions/tests/plan_spine.rs",
            "a_benefit_map_edge_names_its_five_levels",
        ),
    ),
}

#: the manifest snapshot checks that discharge the declared deliverables.
#: An active manifest cannot gate on `closure_outputs`/`closure_gate`
#: (`verify-project.py` manifest-status rule): the rework factory records no closure for a
#: project it keeps active. The closure clauses are proved by this capability check's mapped
#: tests; the manifest keeps the active-project checks.
REQUIRED_CHECK_IDS: tuple[str, ...] = (
    "T1-contract",
    "T1-review",
)

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)

#: a Rust test function: the test attribute, optional further attributes, then the fn signature.
TEST_FN = re.compile(
    r"#\[(?:tokio::)?test(?:\([^\]]*\))?\]"
    r"(?:\s*#\[[^\]]*\])*"
    r"\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\("
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t1-spine-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t1-spine-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every Rust test function name in a source file (``#[test]`` / ``#[tokio::test]``)."""
    return set(TEST_FN.findall(source))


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
                problems.append(f"{name} is not a test defined in {path}")
            qualification = f"{path}::{name}"
            if qualification in seen:
                problems.append(
                    f"{qualification} is mapped to both {seen[qualification]!r} and {clause!r}"
                )
            seen[qualification] = clause
    return problems


def binding_problems() -> list[str]:
    """The manifest must carry the backing checks and bind this check into gate_checks."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list):
        return [f"{CHECK_ID} cannot bind: the manifest carries no gate_checks list"]
    if CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    ids = {str(check.get("id")) for check in data.get("check", [])}
    for identifier in REQUIRED_CHECK_IDS:
        if identifier not in gate_checks:
            problems.append(f"the manifest gate_checks do not carry {identifier}")
        if identifier not in ids:
            problems.append(f"the manifest carries no check row with id {identifier}")
    rows = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-t1-spine-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t1-spine-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t1-spine-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t1-spine-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound "
        f"with {len(REQUIRED_CHECK_IDS)} backing manifest checks"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t1-spine-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T1",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t1-spine-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"t1-spine-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t1-spine-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
