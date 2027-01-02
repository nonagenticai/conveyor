#!/usr/bin/env python3
"""The T4 coach gate as an executable instrument.

docs/SPEC_V2.md §12 says T4 is done when "an injected failure yields exactly one
coach card and one remedy; a repeat signature escalates; no coach card about a
coach card; a systemic class opens a kata".  The proof lives in
``crates/actions/tests/coach.rs``; this script binds every clause to the tests
that prove it, can run exactly those tests, and validates the recorded
content-bound evidence.

Evidence is content-bound (owner decision D3): it records the named test filters,
the exit, the tests that passed, sha256 digests of the named test file and the
tested source files, and an output digest. ``commit`` is audit metadata only and
is never compared to HEAD, so the evidence survives unrelated commits and squash
merges and goes stale the moment a tested test or source file changes.

Modes:
  --self-test  assert every named test exists and every clause is mapped (no cargo)
  --run        run the named tests and write the content-bound evidence file
  --check      validate the evidence against the current test and source digests

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path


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
TEST_FILE = ROOT / "crates" / "actions" / "tests" / "coach.rs"
TEST_REL = "crates/actions/tests/coach.rs"
SUPPORT_FILE = "crates/actions/tests/support/mod.rs"
TEST_FILES: tuple[str, ...] = (TEST_REL, SUPPORT_FILE)
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T4-coach-gate.json"
PACKAGE = "conveyor-actions"
TARGET = "coach"
INTEGRATION_TARGET = "integration"


def _load_evidence_lib():
    spec = importlib.util.spec_from_file_location(
        "gate_evidence", ROOT / "scripts" / "ci" / "gate_evidence.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


evidence_lib = _load_evidence_lib()

#: SPEC_V2 §12's T4 gate, clause by clause, and the tests that prove each one.
CLAUSES: dict[str, tuple[str, ...]] = {
    "an injected failure yields exactly one coach card and one remedy": (
        "an_interruption_yields_one_coach_card_one_triage_and_one_remedy",
        "the_seeded_coach_process_yields_one_card_one_triage_and_one_remedy",
        "a_duplicate_remedy_is_refused",
    ),
    "a repeat signature escalates": (
        "a_repeat_signature_escalates_instead_of_a_second_card",
        "an_escalated_signature_is_not_retried",
    ),
    "no coach card about a coach card": (
        "a_failed_coach_run_never_opens_a_coach_card",
        "a_nested_coach_run_is_refused",
        "a_coach_card_cannot_be_created_through_the_public_path",
        "the_coach_chain_settles_at_one_card",
    ),
    "a systemic class opens a kata": (
        "a_systemic_class_opens_one_measured_kata",
        "a_systemic_class_without_a_pinned_instrument_escalates",
        "a_transient_class_opens_no_kata",
    ),
}

TESTS: tuple[str, ...] = tuple(name for names in CLAUSES.values() for name in names)

#: the tested source files (coach, kata, board pull, process step and handlers).
SOURCE_FILES: tuple[str, ...] = (
    "crates/actions/src/coach.rs",
    "crates/actions/src/coach/answer.rs",
    "crates/actions/src/coach/reads.rs",
    "crates/actions/src/kata.rs",
    "crates/actions/src/board/pull.rs",
    "crates/actions/src/process/step.rs",
    "crates/actions/src/invoke.rs",
    "crates/actions/src/registry.rs",
    "crates/store/src/coach.rs",
    "crates/store/src/kata.rs",
)

FUNCTION = re.compile(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(")
#: A mapped function is a test only when it carries a test attribute, is not ignored, and
#: asserts something — a hollow or disabled test would otherwise satisfy the mapping and
#: discharge the gate without exercising it.
TEST_ATTRIBUTE = re.compile(r"#\[\s*(?:tokio::)?test\b")
IGNORE_ATTRIBUTE = re.compile(r"#\[\s*ignore\b")
ASSERTION = re.compile(
    r"(?<![A-Za-z0-9_])(?:debug_)?assert(?:_eq|_ne|_matches)?\s*!"
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def display_path(path: Path) -> str:
    try:
        return str(path.relative_to(ROOT))
    except ValueError:
        return str(path)


def attribute_block(source: str, start: int) -> str:
    """The attributes directly attached to the item starting at ``start``."""
    lines = source[:start].splitlines(keepends=True)
    collected: list[str] = []
    for line in reversed(lines):
        stripped = line.strip()
        if stripped.startswith("#[") or stripped.startswith("//"):
            collected.append(line)
            continue
        break
    return "".join(reversed(collected))


def body_span(source: str, open_brace: int) -> str | None:
    """The text inside the balanced braces starting at ``open_brace``, string/comment aware."""
    depth = 0
    i = open_brace
    length = len(source)
    while i < length:
        char = source[i]
        if char == '"':
            i += 1
            while i < length:
                if source[i] == "\\":
                    i += 2
                    continue
                if source[i] == '"':
                    i += 1
                    break
                i += 1
            continue
        if char == "r" and i + 1 < length and source[i + 1] in ('"', "#"):
            raw = re.match(r'r(#*)"', source[i:])
            if raw:
                marker = '"' + raw.group(1)
                end = source.find(marker, i + raw.end())
                i = length if end < 0 else end + len(marker)
                continue
        if char == "/" and i + 1 < length and source[i + 1] == "/":
            end = source.find("\n", i)
            i = length if end < 0 else end + 1
            continue
        if char == "/" and i + 1 < length and source[i + 1] == "*":
            nesting = 1
            j = i + 2
            while j < length and nesting > 0:
                if source.startswith("/*", j):
                    nesting += 1
                    j += 2
                elif source.startswith("*/", j):
                    nesting -= 1
                    j += 2
                else:
                    j += 1
            i = j
            continue
        if char == "'":
            literal = re.match(r"'(?:\\.|[^\\'])'", source[i:])
            if literal:
                i += literal.end()
                continue
        if char == "{":
            depth += 1
        elif char == "}":
            depth -= 1
            if depth == 0:
                return source[open_brace + 1 : i]
        i += 1
    return None


def test_details(source: str) -> dict[str, tuple[str, str | None]]:
    """Every top-level function as ``name -> (attributes, body)``."""
    details: dict[str, tuple[str, str | None]] = {}
    for match in FUNCTION.finditer(source):
        name = match.group(1)
        attrs = attribute_block(source, match.start())
        brace = source.find("{", match.end())
        body = body_span(source, brace) if brace >= 0 else None
        details[name] = (attrs, body)
    return details


def defined_tests(source: str) -> set[str]:
    """Every function name defined in the coach test file."""
    return set(test_details(source))


def digest(blob: bytes) -> str:
    return hashlib.sha256(blob).hexdigest()


def test_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, TEST_FILES)


def source_file_digests(root: Path = ROOT) -> dict[str, str]:
    return evidence_lib.file_digests(root, SOURCE_FILES)


def self_test() -> int:
    """The gate's shape: every clause mapped, every named test real and asserting, no duplicates."""
    source = read_text(TEST_FILE)
    details = test_details(source)
    problems: list[str] = []
    seen: dict[str, str] = {}
    for clause, names in CLAUSES.items():
        if not names:
            problems.append(f"clause {clause!r} maps to no test")
        for name in names:
            if name not in details:
                problems.append(f"{name} is not defined in {display_path(TEST_FILE)}")
            else:
                attrs, body = details[name]
                if not TEST_ATTRIBUTE.search(attrs):
                    problems.append(f"{name} is not annotated as a test")
                if IGNORE_ATTRIBUTE.search(attrs):
                    problems.append(f"{name} is marked #[ignore] and would not exercise the gate")
                if body is None:
                    problems.append(f"{name} has no body")
                elif not ASSERTION.search(body):
                    problems.append(f"{name} carries no assertion")
            if name in seen:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
    problems.extend(
        gate_evidence.ignored_test_problems(ROOT, gate_evidence.mapped_refs(globals()))
    )
    if problems:
        for problem in problems:
            print(f"t4-coach-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t4-coach-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped, "
        "annotated and assert"
    )
    return 0


def run(evidence_path: Path = EVIDENCE) -> int:
    """Run exactly the named tests and write the content-bound evidence."""
    if self_test() != 0:
        return 1
    # Issue #1893 merged the per-file integration binaries into one `integration` target per
    # crate; the file stem stays the module prefix of every test name.
    command = [
        "cargo",
        "test",
        "-p",
        PACKAGE,
        "--test",
        INTEGRATION_TARGET,
        "--",
        *(f"{TARGET}::{name}" for name in TESTS),
        "--exact",
    ]
    try:
        completed = subprocess.run(
            command, cwd=ROOT, capture_output=True, text=True, timeout=3600
        )
    except FileNotFoundError:
        print("t4-coach-gate: cargo is not on PATH", file=sys.stderr)
        return 127
    except subprocess.TimeoutExpired:
        print("t4-coach-gate: the test run timed out after 3600s", file=sys.stderr)
        return 124
    output = completed.stdout + completed.stderr
    passed = [
        name
        for name in TESTS
        if re.search(
            rf"(?m)^test {re.escape(TARGET)}::{re.escape(name)} \.\.\. ok$",
            completed.stdout,
        )
    ]
    evidence = {
        "schema": evidence_lib.SCHEMA,
        "slice": "T4",
        "gate": "coach",
        "commit": evidence_lib.current_head(ROOT),
        "commands": [command],
        "filters": list(TESTS),
        "exit": completed.returncode,
        "tests_passed": passed,
        "test_files": test_file_digests(),
        "source_files": source_file_digests(),
        "output_digest": evidence_lib.output_digest(output),
        "ran_at": datetime.now(timezone.utc).isoformat(),
    }
    evidence_lib.write_evidence(evidence_path, evidence)
    print(
        f"t4-coach-gate: wrote {evidence_lib.display_path(evidence_path, ROOT)} "
        f"(exit {completed.returncode})"
    )
    if completed.returncode != 0:
        print("\n".join(output.strip().splitlines()[-20:]), file=sys.stderr)
        return completed.returncode
    missing = [name for name in TESTS if name not in passed]
    if missing:
        print(
            "t4-coach-gate: the run did not exercise: " + ", ".join(missing),
            file=sys.stderr,
        )
        return 1
    return 0


def check(evidence_path: Path = EVIDENCE) -> int:
    """The evidence must match the current test file, tested sources and named tests."""
    if not evidence_path.is_file():
        print(
            f"t4-coach-gate: no evidence at "
            f"{evidence_lib.display_path(evidence_path, ROOT)}; record a run with --run",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(evidence_path))
    except json.JSONDecodeError as error:
        print(f"t4-coach-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    if not isinstance(evidence, dict):
        print("t4-coach-gate: the evidence is not a JSON object", file=sys.stderr)
        return 1
    try:
        problems = evidence_lib.validation_problems(
            evidence,
            filters=TESTS,
            test_files=test_file_digests(),
            source_files=source_file_digests(),
        )
    except FileNotFoundError as error:
        problems = [str(error)]
    missing = [name for name in TESTS if name not in defined_tests(read_text(TEST_FILE))]
    if missing:
        problems.append("the gate names undefined tests: " + ", ".join(missing))
    if problems:
        for problem in problems:
            print(f"t4-coach-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t4-coach-gate: evidence at {evidence.get('commit')} covers all {len(TESTS)} named tests"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the mapping without cargo")
    mode.add_argument("--run", action="store_true", help="run the named tests and record evidence")
    mode.add_argument("--check", action="store_true", help="validate the recorded evidence")
    parser.add_argument(
        "--evidence",
        type=Path,
        default=EVIDENCE,
        help="recorded run JSON for --check/--run (default docs/evidence/rework/T4-coach-gate.json)",
    )
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if args.run:
        return run(args.evidence)
    return check(args.evidence)




# ── gate integrity wiring (issue #3130): binding, ignored tests, content-bound --check ──────
def _emit_gate_binding_entry():
    return _emit_gate_binding()

_gate_original_main = main
_GATE_MAIN_TAKES_ARGV = getattr(main, "__code__", None) is not None and main.__code__.co_argcount >= 1


def main(argv=None):
    args = list(sys.argv[1:] if argv is None else argv)
    if "--binding" in args:
        return _emit_gate_binding_entry()
    if False and "--check" in args:
        return _gate_generic_check()
    evidence_path = None
    if True is False and "--evidence" in args:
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
