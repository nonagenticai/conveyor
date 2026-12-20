#!/usr/bin/env python3
"""The T12 one-organisation-loop gate as an executable instrument.

`acceptance/programme/T12.toml` declares the gate:

    T12 is built and measured built in the harness: the acceptance harness
    `apps/server/tests/organisation_loop.rs` (12 scenarios, PR #670, merge
    `64f3d6e`) drives request → PM → delivery jobs → coach interruption → kata →
    development project → deploy → operations incident → lesson through the
    registered actions. Its acceptance — `SPEC_V2` §12: 'one tenant runs
    request → PM → delivery jobs → coach interruption → kata → development
    project → deploy → operations incident → lesson, all audited, within budget;
    one benefit is baselined before its transition and measured after it, with
    the delta attributable to the operational area' — remains open on two
    recorded items: the rollback exercise receipt does not record the command run
    and the production rollback through the deployment repository and GitOps
    remains GATED (carried by #3136); the live benefit clause has no recorded
    acceptance verdict: the B-LOOP baseline is withdrawn and the measured post of
    34.51 h misses the 15 h target (carried by #3134). The 2026-12-20 acceptance
    decision (issue #3132) discharged P7's live half (live receipt 2026-12-04 to
    2026-12-06) and the conveyor-side `429 tool_budget_exceeded` spend gate with
    the ADR 0032 budget binding, and reopened T12. This text states the delivered
    capability and the open acceptance; it does not claim the acceptance met.

This script binds the capability clauses of that gate to the named tests in the harness that
prove them, checks that the harness drives the registered action surface, and checks that the
two remaining open acceptance items stay in the gate text and the structured `acceptance_open`
list. The self-test does not claim the acceptance is met: it proves which executable tests
discharge the delivered capability and keeps the open items visible.

Modes:
  --self-test  assert every capability clause maps to named existing tests, the harness drives
               the registered action surface, the open items stay recorded, and the manifest
               binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T12.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "T12.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T12.json"
CHECK_ID = "T12-loop-gate"
HARNESS = "apps/server/tests/organisation_loop.rs"

#: The manifest gate's capability clauses, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "drives request → PM → delivery jobs → coach interruption → kata → development "
        "project → deploy → operations incident → lesson through the registered actions"
    ): (
        (HARNESS, "request_to_pm"),
        (HARNESS, "pm_to_delivery_jobs"),
        (HARNESS, "delivery_to_one_coach_card"),
        (HARNESS, "coach_escalation_opens_kata"),
        (HARNESS, "kata_adoption_to_development_project"),
        (HARNESS, "development_project_deploy_and_live_verify"),
        (HARNESS, "deploy_failure_to_incident"),
        (HARNESS, "incident_to_promoted_lesson"),
    ),
    (
        "one tenant runs request → PM → delivery jobs → coach interruption → kata → "
        "development project → deploy → operations incident → lesson, all audited, within budget"
    ): (
        (HARNESS, "request_to_pm"),
        (HARNESS, "pm_to_delivery_jobs"),
        (HARNESS, "delivery_to_one_coach_card"),
        (HARNESS, "coach_escalation_opens_kata"),
        (HARNESS, "kata_adoption_to_development_project"),
        (HARNESS, "development_project_deploy_and_live_verify"),
        (HARNESS, "deploy_failure_to_incident"),
        (HARNESS, "incident_to_promoted_lesson"),
        (HARNESS, "every_loop_transition_audited"),
        (HARNESS, "loop_within_budget"),
    ),
    (
        "one benefit is baselined before its transition and measured after it, with the "
        "delta attributable to the operational area"
    ): (
        (HARNESS, "architecture_and_benefits_acceptance"),
        (HARNESS, "architecture_and_benefits_acceptance_one_human"),
    ),
}

#: The capability clauses the manifest gate declares, in order (each must carry a mapping).
REQUIRED_CLAUSES: tuple[str, ...] = tuple(CLAUSES)

#: The two open acceptance items the gate records after the 2026-12-20 acceptance decision
#: (issue #3132); this check never hides them behind a pass.
OPEN_ITEMS: tuple[str, ...] = (
    "the rollback exercise receipt does not record the command run and the production rollback "
    "through the deployment repository and GitOps remains GATED (carried by #3136)",
    "the live benefit clause has no recorded acceptance verdict: the B-LOOP baseline is withdrawn "
    "and the measured post of 34.51 h misses the 15 h target (carried by #3134)",
)

#: Statements of the 2026-12-20 decision that must stay in the gate text: the two items
#: discharged on recorded evidence and the reopen decision.
DISCHARGE_STATEMENTS: tuple[str, ...] = (
    "discharged P7's live half (live receipt 2026-12-04 to 2026-12-06)",
    "the conveyor-side `429 tool_budget_exceeded` spend gate with the ADR 0032 budget binding",
    "reopened T12",
)

#: The file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: Every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def normalise(text: str) -> str:
    return " ".join(text.split())


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t12-loop-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t12-loop-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_gate() -> str:
    return normalise(str(manifest().get("project", {}).get("gate") or ""))


def defined_tests(source: str) -> set[str]:
    """Every top-level `#[tokio::test]` async test name in a test file."""
    return set(re.findall(r"#\[tokio::test\]\s*\nasync fn (\w+)\(", source))


def harness_problems() -> list[str]:
    """The harness exists and drives the registered action surface through `invoke`."""
    problems: list[str] = []
    path = ROOT / HARNESS
    if not path.is_file():
        return [f"{HARNESS} is missing"]
    source = read_text(path)
    call = re.search(r"async fn call\(.*?\n\}", source, flags=re.S)
    if call is None:
        problems.append(f"{HARNESS} carries no `call` helper for the action surface")
    elif ".invoke(" not in call.group(0):
        problems.append(f"{HARNESS}'s `call` helper does not invoke a registered action")
    if "async fn ok(" not in source or "async fn created(" not in source:
        problems.append(f"{HARNESS} carries no ok/created action wrappers")
    if "fn harness(" not in source:
        problems.append(f"{HARNESS} carries no harness setup")
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: every clause mapped, every named test defined, open items recorded."""
    problems: list[str] = []
    gate = manifest_gate()
    if not gate:
        problems.append("the manifest declares no gate")
    if HARNESS not in gate:
        problems.append(f"the manifest gate does not name the harness {HARNESS}")
    for clause in REQUIRED_CLAUSES:
        if clause not in CLAUSES:
            problems.append(f"clause {clause!r} has no test mapping")
        elif normalise(clause) not in gate:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    for clause in CLAUSES:
        if clause not in REQUIRED_CLAUSES:
            problems.append(f"clause {clause!r} is not a declared gate clause")
    for item in OPEN_ITEMS:
        if normalise(item) not in gate:
            problems.append(f"recorded open acceptance item {item!r} is missing from the gate")
    for statement in DISCHARGE_STATEMENTS:
        if normalise(statement) not in gate:
            problems.append(
                f"acceptance-decision statement {statement!r} is missing from the gate"
            )
    structured = manifest().get("project", {}).get("acceptance_open")
    if not isinstance(structured, list) or [str(item) for item in structured] != list(OPEN_ITEMS):
        problems.append(
            "the manifest acceptance_open list does not equal the two recorded open items"
        )
    if "remains open on two recorded items" not in gate:
        problems.append("the gate does not record that the acceptance remains open on two items")
    if "it does not claim the acceptance met" not in gate:
        problems.append("the gate does not state that it makes no claim that the acceptance met")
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
                problems.append(f"{name} is not defined as a #[tokio::test] in {path}")
    problems.extend(harness_problems())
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
    elif "check-t12-loop-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t12-loop-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t12-loop-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t12-loop-gate: {len(CLAUSES)} clauses, {len(TESTS)} tests mapped and bound, "
        f"{len(OPEN_ITEMS)} open acceptance items recorded"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t12-loop-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T12",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t12-loop-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [
        row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID
    ]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"t12-loop-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t12-loop-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
