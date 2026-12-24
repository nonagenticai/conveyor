#!/usr/bin/env python3
"""The T15 tool authoring and BYO gate as an executable instrument.

`acceptance/programme/T15.toml` declares the gate:

    T15 is accepted on delivered evidence — `SPEC_V2` §12: 'a tool generated from a
    spec is published and called by a job; publication approval defaults to a human and
    is tenant-configurable; a BYO MCP server is bound, narrowed and audited; a tenant
    cannot exceed its effect ceiling' — delivered by PR #666 (merge `a2ef9194eb2c`),
    with the published closure review `01a2a33f-123f-7147-a70c-e6eea8b1eba4` (superseding
    `01a27599-5d15-761d-bb82-c6b3c3a43e26`) reconciled
    2026-12-23 under `docs/evidence/rework/T15/2026-12-23-reconcile/` (Open items: None.).

This script binds every capability clause of that gate (the four SPEC_V2 §12 claims), the
#3139 contract clauses and the reconciled 2026-12-23 open-item clauses to the named tests in
the repository that prove each one, and proves the manifest binds this check.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named test file, and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/T15.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "T15.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T15.json"
CHECK_ID = "T15-tool-gate"

#: the manifest gate's four capability clauses (SPEC_V2 §12) and the (test file, test
#: name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a tool generated from a spec is published and called by a job": (
        (
            "crates/actions/tests/tool_authoring.rs",
            "a_tool_generated_from_a_spec_is_published_and_called",
        ),
    ),
    "publication approval defaults to a human and is tenant-configurable": (
        (
            "crates/actions/tests/tool_authoring.rs",
            "publication_waits_for_a_human_by_default",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "a_tenant_policy_changes_the_publication_gate_without_a_code_change",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "the_tools_publish_policy_row_is_the_gate_the_action_reads",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "publication_refuses_an_unbounded_draft_and_defaults_the_class_to_read",
        ),
    ),
    "a BYO MCP server is bound, narrowed and audited": (
        (
            "crates/actions/tests/byo_tools.rs",
            "only_the_bound_subset_is_callable_and_each_call_is_audited",
        ),
        (
            "crates/actions/tests/byo_tools.rs",
            "a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped",
        ),
        (
            "crates/actions/tests/tool_byo_publication.rs",
            "a_byo_toolkit_publishes_or_is_waived",
        ),
    ),
    "a tenant cannot exceed its effect ceiling": (
        (
            "crates/actions/tests/tool_authoring.rs",
            "the_publishing_job_cannot_widen_its_own_effect_ceiling",
        ),
        (
            "crates/actions/tests/tool_bindings.rs",
            "the_ceiling_narrows_and_the_version_conflicts",
        ),
        (
            "crates/actions/tests/tool_budget.rs",
            "an_over_budget_tool_is_refused_before_the_backend",
        ),
        (
            "crates/actions/tests/tool_spend_budget.rs",
            "a_spend_call_with_no_budget_is_refused_tool_budget_exceeded",
        ),
    ),
}

#: conveyor#3139 contract clauses, mapped to the tests that prove them: `tools.publish`
#: requires a passing recorded-replay `tool_authoring.test` result at the draft's content hash,
#: and every call names the authoring job's binding so the effect ceiling cannot be skipped.
CONTRACT_CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "tools.publish requires a passing recorded-replay contract test": (
        (
            "crates/actions/tests/tool_authoring.rs",
            "publication_refuses_a_draft_with_no_passing_recorded_replay",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "a_failing_replay_is_recorded_and_a_passing_replay_admits_publication",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "publication_requires_a_passing_replay_for_every_operation",
        ),
    ),
    "tools.publish always enforces the authoring job's binding effect ceiling": (
        (
            "crates/actions/tests/tool_authoring.rs",
            "publishing_without_a_binding_is_refused_without_a_version_or_gate",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "the_publishing_job_cannot_widen_its_own_effect_ceiling",
        ),
    ),
}

#: the reconciled 2026-12-23 closure-review open items, mapped to the merged tests that
#: discharge them: the dedicated OpenAPI 3.1 typed-refusal fixture (T15-R1), the promotion
#: platform_version stamp (TOOL.9), and the BYO tenant-endpoint probe with no env fallback (#3431).
RECONCILED_CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "an OpenAPI 3.1 typed $ref is refused with a typed error (T15-R1)": (
        (
            "crates/actions/tests/openapi31.rs",
            "an_openapi31_typed_ref_is_refused",
        ),
    ),
    "a promotion stamps the platform version (TOOL.9)": (
        (
            "crates/actions/tests/tool_promotion.rs",
            "a_promotion_stamps_the_platform_version",
        ),
    ),
    "the BYO probe reads the tenant endpoint and has no environment fallback (#3431)": (
        (
            "crates/actions/tests/jeveration_text_to_image.rs",
            "tools_probe_reads_the_tenant_jeveration_endpoint",
        ),
        (
            "crates/actions/tests/jeveration_text_to_image.rs",
            "tools_probe_does_not_fall_back_to_env_for_byo",
        ),
    ),
}


def _tests_of(clauses: dict[str, tuple[tuple[str, str], ...]]) -> tuple[str, ...]:
    return tuple(
        dict.fromkeys(f"{path}::{name}" for entries in clauses.values() for path, name in entries)
    )


#: the file-qualified test filters a recorded run must carry, in order.
BASE_TESTS: tuple[str, ...] = _tests_of(CLAUSES)
CONTRACT_TESTS: tuple[str, ...] = _tests_of(CONTRACT_CLAUSES)
RECONCILED_TESTS: tuple[str, ...] = _tests_of(RECONCILED_CLAUSES)
TESTS: tuple[str, ...] = tuple(dict.fromkeys(BASE_TESTS + CONTRACT_TESTS + RECONCILED_TESTS))

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(
        path
        for path, _ in sum(
            (*CLAUSES.values(), *CONTRACT_CLAUSES.values(), *RECONCILED_CLAUSES.values()), ()
        )
    )
)

#: every `file::test` pair the gate maps, so the ignored-test check covers every clause.
REFS: tuple[str, ...] = tuple(
    dict.fromkeys(
        f"{path}::{name}"
        for entries in (*CLAUSES.values(), *CONTRACT_CLAUSES.values(), *RECONCILED_CLAUSES.values())
        for path, name in entries
    )
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"t15-tool-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"t15-tool-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    """The four clauses of the SPEC_V2 §12 sentence the declared gate quotes."""
    gate = str(manifest().get("project", {}).get("gate") or "")
    match = re.search(r"§12:\s*'(.*?)'", gate, re.S)
    if not match:
        return []
    sentence = re.sub(r"\s+", " ", match.group(1)).strip()
    return [part.strip() for part in sentence.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined in its file."""
    problems: list[str] = []
    declared = manifest_clauses()
    if len(declared) != len(CLAUSES):
        problems.append(
            f"the manifest gate declares {len(declared)} capability clause(s), "
            f"the mapping carries {len(CLAUSES)}"
        )
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no test")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    sources: dict[str, set[str]] = {}

    def check_entries(clause: str, entries: tuple[tuple[str, str], ...]) -> None:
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

    for clause, entries in CLAUSES.items():
        check_entries(clause, entries)
    for clause, entries in CONTRACT_CLAUSES.items():
        check_entries(clause, entries)
    for clause, entries in RECONCILED_CLAUSES.items():
        check_entries(clause, entries)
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
    elif "check-t15-tool-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-t15-tool-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"t15-tool-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t15-tool-gate: {len(CLAUSES)} clauses and {len(BASE_TESTS)} tests are mapped and "
        f"bound; {len(CONTRACT_CLAUSES)} contract clauses and {len(CONTRACT_TESTS)} tests "
        f"are bound; {len(RECONCILED_CLAUSES)} reconciled clauses and {len(RECONCILED_TESTS)} "
        "tests are bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"t15-tool-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T15",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"t15-tool-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"t15-tool-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t15-tool-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests; "
        f"{len(RECONCILED_TESTS)} reconciled open-item tests are bound"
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
