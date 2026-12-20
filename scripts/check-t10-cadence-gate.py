#!/usr/bin/env python3
"""The T10 SAFe cadence and MSP tranches gate as an executable instrument.

`acceptance/programme/T10.toml` declares the gate:

    PI planning materialises cards from the backlog by WSJF within WIP; a deliverable
    without evidence cannot demo; retro produces lessons; an end-of-tranche review with no
    baselines, benefit status or risk evidence is refused; a transition that never measured
    its baseline cannot report the benefit realized

This script binds every clause of that gate to the named tests in the repository that prove
it, refuses a clause that maps to nothing, a test that no longer exists, is hollow or is
ignored, and refuses a manifest that does not bind this check.

Mode:
  --self-test  assert every manifest gate clause maps to named existing tests, each mapped
               test is a real annotated asserting test, and the manifest binds this check
               (no cargo)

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
MANIFEST = ROOT / "acceptance" / "programme" / "T10.toml"
CHECK_ID = "T10-cadence-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "PI planning materialises cards from the backlog by WSJF within WIP": (
        (
            "crates/store/tests/programme_cadence.rs",
            "materialisation_respects_wip_slots",
        ),
        (
            "crates/store/tests/programme_cadence.rs",
            "wsjf_is_computed_not_stored",
        ),
        (
            "crates/actions/tests/cadence_execution.rs",
            "a_pi_plan_selects_items_and_records_the_planning_cadence",
        ),
        (
            "crates/actions/tests/pi_plan_approval.rs",
            "an_approved_plan_still_respects_the_wip_limit",
        ),
    ),
    "a deliverable without evidence cannot demo": (
        (
            "crates/actions/tests/cadence_execution.rs",
            "a_demo_records_one_approval_and_refuses_an_evidenceless_deliverable",
        ),
        (
            "crates/store/tests/demo_gate.rs",
            "a_credit_needs_typed_evidence",
        ),
        (
            "crates/actions/tests/cadence_t10.rs",
            "the_t10_cadence_properties_hold",
        ),
    ),
    "retro produces lessons": (
        (
            "crates/actions/tests/cadence_execution.rs",
            "a_retro_turns_each_finding_into_an_evidenced_lesson",
        ),
        (
            "crates/actions/tests/demo_credit.rs",
            "a_retro_close_without_a_lesson_is_refused_and_stays_open",
        ),
        (
            "crates/actions/tests/demo_credit.rs",
            "a_retro_close_writes_the_lesson_and_a_systemic_candidate",
        ),
    ),
    (
        "an end-of-tranche review with no baselines, benefit status or risk evidence is "
        "refused"
    ): (
        (
            "crates/store/tests/tranche_review.rs",
            "a_review_without_evidence_is_refused",
        ),
        (
            "crates/store/tests/tranche_review.rs",
            "a_review_refuses_evidence_ids_that_do_not_resolve",
        ),
        (
            "crates/store/tests/tranche_review.rs",
            "a_review_refuses_an_unapproved_or_wrong_kind_baseline",
        ),
        (
            "crates/actions/tests/tranche_review_evidence.rs",
            "a_review_without_blueprint_alignment_is_refused",
        ),
    ),
    (
        "a transition that never measured its baseline cannot report the benefit realized"
    ): (
        (
            "crates/actions/tests/benefit_evaluation.rs",
            "a_benefit_with_no_baseline_measurement_is_not_realisable",
        ),
        (
            "crates/store/tests/benefit_transition.rs",
            "a_missing_baseline_cannot_claim_realization",
        ),
        (
            "crates/actions/tests/benefit_lifecycle.rs",
            "a_realized_status_needs_a_complete_transition",
        ),
        (
            "crates/actions/tests/benefit_lifecycle.rs",
            "a_placeholder_baseline_is_refused",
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

TEST_ATTRIBUTE = re.compile(r"#\[\s*(?:tokio::)?test\b")
IGNORE_ATTRIBUTE = re.compile(r"#\[\s*ignore\b")
ASSERTION = re.compile(r"(?<![A-Za-z0-9_])(?:debug_)?assert(?:_eq|_ne|_matches)?\s*!")


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t10-cadence-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"t10-cadence-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def test_body(source: str, name: str) -> str | None:
    """The source of one top-level test function, or None when it is not defined."""
    match = re.search(rf"(?m)^(?:pub\s+)?(?:async\s+)?fn\s+{re.escape(name)}\s*\(", source)
    if match is None:
        return None
    end = source.find("\n}", match.start())
    return source[match.start() : end if end >= 0 else len(source)]


def test_problems(path: str, name: str, sources: dict[str, str]) -> list[str]:
    """A mapped test must exist, carry a test attribute, assert, and not be ignored."""
    problems: list[str] = []
    if path not in sources:
        file_path = ROOT / path
        if not file_path.is_file():
            return [f"{path} is missing"]
        sources[path] = read_text(file_path)
    source = sources[path]
    match = re.search(rf"(?m)^(?:pub\s+)?(?:async\s+)?fn\s+{re.escape(name)}\s*\(", source)
    if match is None:
        return [f"{name} is not defined in {path}"]
    before = source[max(0, match.start() - 400) : match.start()]
    if not TEST_ATTRIBUTE.search(before):
        problems.append(f"{name} in {path} is not annotated as a test")
    if IGNORE_ATTRIBUTE.search(before):
        problems.append(f"{name} in {path} is ignored")
    body = test_body(source, name) or ""
    if not ASSERTION.search(body):
        problems.append(f"{name} in {path} carries no assertion")
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped to real, asserting tests."""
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
    seen: dict[str, str] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            problems.extend(test_problems(path, name, sources))
            qualification = f"{path}::{name}"
            if qualification in seen:
                problems.append(
                    f"{qualification} is mapped to both {seen[qualification]!r} and {clause!r}"
                )
            seen[qualification] = clause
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
    elif "check-t10-cadence-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t10-cadence-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t10-cadence-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t10-cadence-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="check the clause-to-test mapping and manifest binding without cargo",
    )
    args = parser.parse_args(argv)
    if not args.self_test:
        parser.error("--self-test is required")
    return self_test()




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
