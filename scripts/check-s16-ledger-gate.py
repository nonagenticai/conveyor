#!/usr/bin/env python3
"""The S16 inference ledger gate as an executable instrument.

`acceptance/programme/S16.toml` declares the gate:

    Every model call the conveyor makes becomes a durable, tenant-scoped row carrying the
    prompt's identity, the token counts and the provider's prompt-cache classes, so "what did
    this cost and was it cached" is a query rather than a guess.

This script binds every clause of that gate to the named tests in the repository that prove
it, and proves the ledger's structural halves directly from the source: the migration forces
row-level security and the cache-class CHECK on `inference_call`, and the engine's capture
seam is the single writer in `invoke.rs`.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the ledger schema and capture seam are present
               and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S16.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "S16.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S16.json"
CHECK_ID = "S16-ledger-gate"
MIGRATION = "migrations/0024_s16_inference_audit.sql"
INVOKE = "crates/actions/src/invoke.rs"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
#: A test may evidence more than one clause; only an unmapped or invented test is a problem.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "Every model call the conveyor makes becomes a durable, tenant-scoped row": (
        (
            "crates/actions/tests/inference_capture.rs",
            "a_real_external_call_records_the_router_usage_field_for_field",
        ),
        (
            "crates/actions/tests/inference_capture.rs",
            "a_call_without_a_usage_context_writes_no_row",
        ),
        (
            "crates/api/tests/inference_capture_http.rs",
            "http_and_mcp_calls_each_write_one_ledger_row",
        ),
        (
            "crates/actions/tests/inference_live.rs",
            "one_real_call_through_the_router_writes_one_ledger_row_with_a_served_model",
        ),
        (
            "crates/store/tests/s16_schema.rs",
            "three_tables_rls_forced_0024_applied_and_cache_check_refuses_a_bad_hit",
        ),
    ),
    (
        "carrying the prompt's identity, the token counts and the provider's prompt-cache "
        "classes"
    ): (
        (
            "crates/actions/tests/inference_capture.rs",
            "a_real_external_call_records_the_router_usage_field_for_field",
        ),
        (
            "crates/actions/tests/inference_capture.rs",
            "the_committed_live_capture_receipt_names_a_derived_cache_class",
        ),
        (
            "crates/actions/tests/prompt_identity.rs",
            "the_compiled_hash_is_the_prompt_identity_not_the_full_request",
        ),
        (
            "crates/domain/src/inference.rs",
            "usage_parses_the_router_fields_and_derives_a_missing_total",
        ),
        ("crates/domain/src/inference.rs", "cache_class_is_exhaustive"),
        (
            "crates/domain/src/inference.rs",
            "the_prompt_hash_is_stable_across_key_order",
        ),
        (
            "crates/store/tests/inference_.rs",
            "the_cache_check_refuses_a_hit_with_no_read_tokens",
        ),
        ("crates/store/tests/inference_.rs", "insert_list_and_aggregate"),
    ),
    (
        'so "what did this cost and was it cached" is a query rather than a guess'
    ): (
        (
            "crates/actions/tests/inference.rs",
            "the_list_filters_and_the_report_groups_on_the_served_model",
        ),
        ("crates/actions/tests/inference.rs", "a_refused_rows_status_and_cause_are_listed"),
        ("crates/store/tests/inference_.rs", "insert_list_and_aggregate"),
        (
            "crates/store/tests/inference_.rs",
            "usage_cost_is_derived_at_read_time_and_projects_are_visible",
        ),
        (
            "crates/store/tests/inference_.rs",
            "the_extended_dimensions_group_by_programme_job_and_run",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s16-ledger-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s16-ledger-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """Split the declared gate on its clause boundaries.

    The gate is one sentence: the durability/tenant clause, the `carrying ...` clause and the
    `so "what did this cost ..."` clause. Splitting on `carrying ` and `, so "` keeps each
    clause verbatim; a reworded gate yields an unmapped clause by name.
    """
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [
        part.strip().rstrip(".")
        for part in re.split(r"(?=carrying )|,\s*(?=so \")", gate)
        if part.strip()
    ]


def defined_tests(source: str) -> set[str]:
    """Every `fn` or `async fn` name in a test file (top-level or inside a test module)."""
    return set(re.findall(r"(?m)^\s*(?:async\s+)?fn\s+(\w+)\s*\(", source))


def ledger_shape_problems() -> list[str]:
    """The ledger schema and the engine-owned capture seam exist where the gate claims them."""
    problems: list[str] = []
    migration = ROOT / MIGRATION
    if not migration.is_file():
        problems.append(f"{MIGRATION} is missing")
    else:
        sql = read_text(migration)
        required = [
            "CREATE TABLE inference_call",
            "tenant_id",
            "prompt_ref",
            "prompt_sha256",
            "prompt_tokens",
            "completion_tokens",
            "cache_creation_input_tokens",
            "cache_read_input_tokens",
            "cache_status",
            "'hit'",
            "'write'",
            "'miss'",
            "'unknown'",
            "CREATE POLICY tenant_isolation ON inference_call",
        ]
        for needle in required:
            if needle not in sql:
                problems.append(f"{MIGRATION} does not define {needle!r}")
        for table in ("inference_call", "prompt_audit", "prompt_audit_finding"):
            pattern = (
                r"ALTER TABLE\s+" + table + r"\s+ENABLE ROW LEVEL SECURITY;"
                r"\s*ALTER TABLE\s+" + table + r"\s+FORCE\s+ROW LEVEL SECURITY;"
            )
            if not re.search(pattern, sql):
                problems.append(f"{MIGRATION} does not force row-level security on {table}")
        if len(re.findall(r"CREATE POLICY tenant_isolation ON ", sql)) != 3:
            problems.append(f"{MIGRATION} does not carry one tenant_isolation policy per S16 table")
    invoke = ROOT / INVOKE
    if not invoke.is_file():
        problems.append(f"{INVOKE} is missing")
    else:
        source = read_text(invoke)
        for needle in (
            "S16: one ledger row for a successful model call",
            "conveyor_domain::inference::capture(",
            "store::inference::capture_and_maybe_audit_tx(",
        ):
            if needle not in source:
                problems.append(f"{INVOKE} does not carry the capture seam marker {needle!r}")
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
    problems.extend(ledger_shape_problems())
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
    elif "check-s16-ledger-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s16-ledger-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s16-ledger-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s16-ledger-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s16-ledger-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S16",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s16-ledger-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"s16-ledger-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s16-ledger-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests"
    )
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
