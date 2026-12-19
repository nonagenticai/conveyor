#!/usr/bin/env python3
"""The S06b agent direct interface gate as an executable instrument.

`acceptance/programme/S06b.toml` declares the gate:

    At the end, one real agent task creates a project, reads its progress, answers an
    approval and closes the project — with the decision recorded as
    `decided_by_kind='agent'` — and no component called `nonagenticai_mcp_server` is in
    the path.

This script binds every clause of that gate to the named tests in the repository that prove
it, proves the conveyor's own `/mcp` path carries no `nonagenticai_mcp_server` component, and
can validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the middleman is absent from the runtime crates
               and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S06b.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "S06b.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S06b.json"
CHECK_ID = "S06b-mcp-gate"
MIDDLEMAN = "nonagenticai_mcp_server"
MIDDLEMAN_ROOTS = ("crates", "apps")
LIFECYCLE_TEST = "crates/api/tests/mcp_agent.rs"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "At the end, one real agent task creates a project, reads its progress, answers an "
        "approval and closes the project"
    ): (
        (
            "crates/api/tests/mcp_agent.rs",
            "one_licence_principal_task_creates_reads_decides_and_closes",
        ),
        (
            "crates/api/tests/mcp_agent.rs",
            "scopes_are_the_agent_allowlist_and_admin_and_viewer_bracket_it",
        ),
        (
            "crates/api/tests/machine_login.rs",
            "an_agent_opens_a_standalone_question_and_its_answer_is_recorded_as_the_agent",
        ),
    ),
    "with the decision recorded as `decided_by_kind='agent'`": (
        (
            "crates/api/tests/mcp_agent.rs",
            "one_licence_principal_task_creates_reads_decides_and_closes",
        ),
        (
            "crates/api/tests/approval_dual.rs",
            "decided_by_kind_is_derived_from_the_actor_never_from_the_input",
        ),
        (
            "crates/api/tests/machine_login.rs",
            "an_agent_opens_a_standalone_question_and_its_answer_is_recorded_as_the_agent",
        ),
    ),
    "and no component called `nonagenticai_mcp_server` is in the path.": (
        (
            "crates/api/tests/mcp_agent.rs",
            "one_licence_principal_task_creates_reads_decides_and_closes",
        ),
        ("crates/actions/tests/mcp_meta.rs", "every_tool_carries_its_operation"),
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


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s06b-mcp-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s06b-mcp-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' and em-dash boundaries into clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in re.split(r"[;—]", gate) if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def middleman_problems() -> list[str]:
    """No runtime crate or app carries a component called nonagenticai_mcp_server."""
    problems: list[str] = []
    for top in MIDDLEMAN_ROOTS:
        base = ROOT / top
        if not base.is_dir():
            continue
        for path in sorted(base.rglob("*")):
            if not path.is_file():
                continue
            if path.suffix not in (".rs", ".toml", ".sql", ".py", ".sh"):
                continue
            if MIDDLEMAN in read_text(path):
                problems.append(
                    f"{path.relative_to(ROOT)} names {MIDDLEMAN}, which must not be in the path"
                )
    lifecycle = ROOT / LIFECYCLE_TEST
    if not lifecycle.is_file():
        problems.append(f"{LIFECYCLE_TEST} is missing")
    elif "http://127.0.0.1:" not in read_text(lifecycle):
        problems.append(
            f"{LIFECYCLE_TEST} carries no loopback assertion proving the task skips a middleman"
        )
    return problems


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
            qualification = f"{path}::{name}"
            if qualification in seen:
                # A test may evidence more than one clause of the same gate; only an
                # unmapped or invented test is a problem.
                continue
            seen[qualification] = clause
    problems.extend(middleman_problems())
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
    elif "check-s06b-mcp-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s06b-mcp-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s06b-mcp-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s06b-mcp-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s06b-mcp-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S06b",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s06b-mcp-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [
        row
        for row in evidence.get("checks", [])
        if str(row.get("id")) == CHECK_ID
    ]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"s06b-mcp-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s06b-mcp-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
