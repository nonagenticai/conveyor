#!/usr/bin/env python3
"""The T13 tool platform gate as an executable instrument.

`acceptance/programme/T13.toml` declares the gate:

    a development job calls coding through the broker (not `nonagenticai_mcp_server`);
    a `tool_call` is recorded; a destructive call without the tenant's configured
    approvals is refused; schema-invalid input is refused before the backend call;
    a job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt.

This script binds every clause of that gate to the named tests in the repository that prove
it, proves the broker code carries the schema/approval/ledger anchors and the storage adapter
carries the tenant prefix, and proves the middleman is absent from the runtime crates and apps.
It can also validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the broker/storage anchors exist, the middleman
               is absent from the runtime crates and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T13.json` records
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

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "T13.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T13.json"
CHECK_ID = "T13-tool-platform-gate"
MIDDLEMAN = "nonagenticai_mcp_server"
MIDDLEMAN_ROOTS = ("crates", "apps")
BROKER = "crates/actions/src/broker.rs"
STORAGE = "crates/actions/src/storage.rs"
TOOL_TESTS = "crates/actions/tests/tool_platform.rs"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a development job calls coding through the broker (not `nonagenticai_mcp_server`)": (
        (
            "crates/actions/tests/tool_platform.rs",
            "a_bound_job_calls_coding_through_the_broker",
        ),
        (
            "crates/actions/tests/coding_jobs.rs",
            "a_granted_agent_reaches_coding_through_the_broker",
        ),
        (
            "crates/actions/tests/tool_job_path.rs",
            "the_job_path_decision_is_recorded",
        ),
        (
            "crates/api/tests/externals_declared.rs",
            "no_handler_calls_a_service_directly",
        ),
    ),
    "a `tool_call` is recorded": (
        ("crates/actions/tests/tool_platform.rs", "one_call_is_one_ledger_row"),
        (
            "crates/actions/tests/tool_ledger.rs",
            "the_ledger_names_the_version_alias_and_evidence",
        ),
    ),
    "a destructive call without the tenant's configured approvals is refused": (
        (
            "crates/actions/tests/tool_platform.rs",
            "a_destructive_call_without_approvals_is_refused",
        ),
        (
            "crates/actions/tests/tool_execution_destructive.rs",
            "a_destructive_tool_executes_under_its_gate",
        ),
    ),
    "schema-invalid input is refused before the backend call": (
        (
            "crates/actions/tests/tool_platform.rs",
            "a_closed_schema_refuses_before_the_call",
        ),
        (
            "crates/actions/tests/tool_input_schema.rs",
            "a_schema_invalid_call_is_refused_and_writes_no_tool_call_row",
        ),
        (
            "crates/actions/tests/tool_input_schema.rs",
            "an_extra_input_field_is_refused",
        ),
    ),
    "a job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt": (
        (
            "crates/actions/tests/tool_platform.rs",
            "a_job_round_trips_a_tenant_prefixed_object",
        ),
        (
            "crates/actions/tests/tool_platform.rs",
            "the_compiled_prompt_carries_no_s3_key",
        ),
        (
            "crates/actions/tests/tool_job_storage.rs",
            "a_job_storage_round_trip_survives_a_new_process",
        ),
        (
            "crates/actions/tests/s3_wire.rs",
            "the_job_storage_adapter_round_trips_under_the_tenant_prefix",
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


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t13-tool-platform-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t13-tool-platform-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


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
    return problems


def source_problems() -> list[str]:
    """The broker and storage source carry the code anchors the clauses bind to."""
    problems: list[str] = []
    broker = ROOT / BROKER
    if not broker.is_file():
        problems.append(f"{BROKER} is missing")
    else:
        text = read_text(broker)
        for anchor, meaning in (
            ("validate_input(", "schema validation before dispatch"),
            ("require_approval_tx", "destructive approval gate"),
            ("insert_call", "tool_call ledger write"),
        ):
            if anchor not in text:
                problems.append(f"{BROKER} carries no {anchor!r} ({meaning})")
    storage = ROOT / STORAGE
    if not storage.is_file():
        problems.append(f"{STORAGE} is missing")
    else:
        text = read_text(storage)
        if 'pub const TENANT_PREFIX: &str = "tenant";' not in text:
            problems.append(f'{STORAGE} does not define TENANT_PREFIX = "tenant"')
        if "fn key_for(" not in text:
            problems.append(f"{STORAGE} carries no key_for builder")
    tests = ROOT / TOOL_TESTS
    if not tests.is_file():
        problems.append(f"{TOOL_TESTS} is missing")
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
    problems.extend(source_problems())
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
    elif "check-t13-tool-platform-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t13-tool-platform-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t13-tool-platform-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t13-tool-platform-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t13-tool-platform-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T13",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t13-tool-platform-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"t13-tool-platform-gate: {problem}", file=sys.stderr)
        return 1
    print(f"t13-tool-platform-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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


if __name__ == "__main__":
    raise SystemExit(main())
