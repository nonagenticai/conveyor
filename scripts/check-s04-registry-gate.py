#!/usr/bin/env python3
"""The S04 action-registry gate as an executable instrument.

`acceptance/programme/S04.toml` declares the gate:

    20 actions identical over HTTP and MCP — one value in three projections, duplicates fail
    closed, schema-invalid input returns RFC 9457 with populated `errors[]` and never a 500,
    an idempotent replay yields one `action_invocation`, and the lock catches drift while
    breaking ingest is refused

This script binds every clause of that gate to the named tests in the repository that prove it
(no local cargo compile — the tests are the preflight/CI verdict), proves that the 20 S04 action
names are present in the registry's declared set and in the HTTP/MCP parity harness, and proves
the manifest binds this check into its `gate_checks`.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, the 20 declared actions are covered, and the manifest
               binds this check (no cargo)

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
MANIFEST = ROOT / "acceptance" / "programme" / "S04.toml"
CHECK_ID = "S04-registry-gate"

#: the 20 actions S04 declares (16 internal + 4 external fixtures), slice plan §5.1.
S04_ACTIONS: tuple[str, ...] = (
    "actions.list",
    "actions.describe",
    "me.get",
    "tenants.get",
    "tenants.update_settings",
    "members.list",
    "members.set_role",
    "departments.list",
    "departments.create",
    "audit.list",
    "jobs.list",
    "jobs.retry",
    "schedules.list",
    "schedules.upsert",
    "events.list",
    "licences.get",
    "fixtures.echo",
    "fixtures.slow",
    "fixtures.fail",
    "fixtures.timeout",
)

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "20 actions identical over HTTP and MCP": (
        (
            "crates/actions/tests/parity_http_mcp.rs",
            "every_registered_action_returns_the_same_body_over_http_and_mcp",
        ),
        (
            "crates/actions/tests/external_actions.rs",
            "the_external_fixtures_behave_exactly_as_the_plan_states",
        ),
        (
            "crates/actions/tests/registry.rs",
            "the_registry_is_exactly_the_declared_set",
        ),
    ),
    "one value in three projections": (
        (
            "crates/actions/tests/registry.rs",
            "one_value_projects_three_identical_hashes",
        ),
    ),
    "duplicates fail closed": (
        (
            "crates/actions/tests/duplicate.rs",
            "an_injected_duplicate_makes_the_boot_gate_fail",
        ),
        ("crates/actions/tests/duplicate.rs", "a_mcp_name_collision_is_refused"),
        (
            "crates/actions/tests/duplicate.rs",
            "a_name_outside_the_action_grammar_is_refused",
        ),
        (
            "crates/actions/tests/duplicate.rs",
            "an_internal_action_without_a_handler_is_refused",
        ),
    ),
    "schema-invalid input returns RFC 9457 with populated `errors[]` and never a 500": (
        (
            "crates/actions/tests/registry.rs",
            "schema_invalid_input_is_rfc_9457_with_populated_errors_and_never_a_500",
        ),
    ),
    "an idempotent replay yields one `action_invocation`": (
        (
            "crates/actions/tests/idempotency.rs",
            "one_key_two_posts_replay_and_write_one_invocation_and_one_row",
        ),
    ),
    "the lock catches drift while breaking ingest is refused": (
        (
            "crates/actions/tests/schema_contract.rs",
            "the_lock_matches_the_served_document",
        ),
        (
            "crates/actions/src/lock.rs",
            "a_field_rename_changes_the_operation_hash_and_names_it",
        ),
        (
            "crates/actions/tests/ingest_diff.rs",
            "a_removed_field_is_breaking_while_the_approved_version_keeps_serving",
        ),
        (
            "crates/actions/tests/ingest_diff.rs",
            "the_production_path_refuses_an_external_name_that_is_compiled",
        ),
    ),
}

#: the file-qualified test filters the gate names, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)

REGISTRY_TEST = ROOT / "crates" / "actions" / "tests" / "registry.rs"
PARITY_TEST = ROOT / "crates" / "actions" / "tests" / "parity_http_mcp.rs"


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s04-registry-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s04-registry-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """The manifest gate split into its clauses: em dashes first, then commas, stripping `and`."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    clauses: list[str] = []
    for dash_part in gate.split(" — "):
        for part in dash_part.split(", "):
            cleaned = re.sub(r"^and\s+", "", part.strip())
            if cleaned:
                clauses.append(cleaned)
    return clauses


def defined_tests(source: str) -> set[str]:
    """Every function name defined at any indentation (integration and unit `#[test]` fns)."""
    return set(re.findall(r"(?m)^\s*(?:async\s+)?fn (\w+)\(", source))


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
            if name in seen:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
    return problems


def action_coverage_problems() -> list[str]:
    """The 20 S04 actions are in the registry's declared set and the parity harness."""
    problems: list[str] = []
    if len(S04_ACTIONS) != 20:
        problems.append(f"S04_ACTIONS declares {len(S04_ACTIONS)} names, not 20")
    if len(set(S04_ACTIONS)) != len(S04_ACTIONS):
        problems.append("S04_ACTIONS names a duplicate")
    if not REGISTRY_TEST.is_file():
        problems.append(f"{REGISTRY_TEST.relative_to(ROOT)} is missing")
    else:
        registry_source = read_text(REGISTRY_TEST)
        match = re.search(
            r"const EXPECTED:\s*\[&str;\s*\d+\]\s*=\s*\[(.*?)\n\];",
            registry_source,
            re.DOTALL,
        )
        declared = set(re.findall(r'"([^"]+)"', match.group(1))) if match else set()
        if not match:
            problems.append("registry.rs has no EXPECTED declared set")
        for name in S04_ACTIONS:
            if name not in declared:
                problems.append(f"{name} is not in the registry's EXPECTED declared set")
    if not PARITY_TEST.is_file():
        problems.append(f"{PARITY_TEST.relative_to(ROOT)} is missing")
    else:
        parity_source = read_text(PARITY_TEST)
        for name in S04_ACTIONS:
            if f'"{name}"' not in parity_source:
                problems.append(f"{name} has no sample in parity_http_mcp.rs")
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
    elif "check-s04-registry-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s04-registry-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + action_coverage_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s04-registry-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s04-registry-gate: {len(CLAUSES)} clauses, {len(TESTS)} tests and "
        f"{len(S04_ACTIONS)} actions are mapped and bound"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--self-test", action="store_true", help="check the mapping without cargo"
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
