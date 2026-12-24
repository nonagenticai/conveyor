#!/usr/bin/env python3
"""The S09 feature-list gate as an executable instrument.

`acceptance/programme/S09.toml` declares the gate:

    the feature-list items are green — a 1 MiB round-trip whose sha256 equals `content_hash`
    with the object key gone after delete, a 10 MiB upload refused `413`, secrets never
    returning plaintext, the workers page rendering live rows, every report number equal to
    its SQL count, `timeout_ms` on every external, and billing with no write action and no
    metering event

This script binds every clause of that gate to the named tests in the repository that prove
it, and proves the two source invariants the billing clause names: the only `billing.*`
actions are the read `billing.summary` and read `billing.rollup`, and the `billing.summary`
handler body emits no event or metering write.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the manifest binds this check, and the billing
               source invariants hold (no cargo)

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
MANIFEST = ROOT / "acceptance" / "programme" / "S09.toml"
CHECK_ID = "S09-feature-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
#: `.rs` tests are Rust `fn`/`async fn` names; `.ts` tests are the quoted Playwright test title.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "a 1 MiB round-trip whose sha256 equals `content_hash` with the object key gone after delete": (
        (
            "crates/api/tests/documents_roundtrip.rs",
            "a_document_round_trips_through_the_action_and_the_route",
        ),
        (
            "apps/server/tests/documents_purge.rs",
            "the_purge_removes_the_object_and_clears_the_key",
        ),
    ),
    "a 10 MiB upload refused `413`": (
        (
            "crates/api/tests/documents_limits.rs",
            "the_ten_mebibyte_cap_is_a_refusal_at_the_byte",
        ),
    ),
    "secrets never returning plaintext": (
        (
            "crates/api/tests/secrets_never_revealed.rs",
            "a_secret_is_written_read_rotated_and_never_returned",
        ),
    ),
    "the workers page rendering live rows": (
        (
            "crates/actions/tests/tool_destinations.rs",
            "workers_list_is_the_queue_and_the_host_registry",
        ),
        (
            "apps/web/e2e/admin.spec.ts",
            "the Workers tab lists a live lease and the answering build",
        ),
        (
            "apps/web/e2e/admin.spec.ts",
            "the registry, its schema, the audit trail, the licence and the honest externals",
        ),
    ),
    "every report number equal to its SQL count": (
        (
            "crates/api/tests/reports_match_sql.rs",
            "every_number_equals_its_sql_count",
        ),
    ),
    "`timeout_ms` on every external": (
        (
            "crates/api/tests/externals_declared.rs",
            "the_displays_are_read_only_and_carry_a_timeout",
        ),
        (
            "crates/api/tests/externals_declared.rs",
            "no_handler_calls_a_service_directly",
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
    "billing with no write action and no metering event": (
        (
            "crates/api/tests/externals_declared.rs",
            "the_displays_are_read_only_and_carry_a_timeout",
        ),
        (
            "crates/actions/tests/tool_destinations.rs",
            "billing_summary_is_the_ledger_figure",
        ),
        (
            "crates/actions/tests/registry.rs",
            "the_registry_is_exactly_the_declared_set",
        ),
    ),
}

#: every test the gate names, first-seen order, deduplicated.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(
        f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause
    )
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)

#: the billing action names the source declares.
BILLING_ACTIONS = {"billing.summary", "billing.rollup"}
#: tokens that would mean the billing.summary read writes an event or a metering row.
BILLING_WRITE_TOKENS = (
    "INSERT",
    "UPDATE ",
    "DELETE ",
    "usage_event",
    "audit_event",
    "emit(",
    "metering",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s09-feature-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"s09-feature-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    if " — " in gate:
        gate = gate.split(" — ", 1)[1]
    clauses: list[str] = []
    for part in gate.split(", "):
        clause = part.strip()
        if clause.startswith("and "):
            clause = clause[4:].strip()
        if clause:
            clauses.append(clause)
    return clauses


def defined_tests(path: str) -> set[str]:
    """Every top-level Rust test fn or quoted Playwright test title in the file."""
    source = read_text(ROOT / path)
    if path.endswith(".rs"):
        return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))
    if path.endswith(".ts"):
        return set(re.findall(r'(?m)^test\(\s*"([^"]+)"', source))
    return set()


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
                    sources[path] = defined_tests(path)
            if name not in sources[path]:
                problems.append(f"{name} is not defined in {path}")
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
    elif "check-s09-feature-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s09-feature-gate.py --self-test")
    return problems


def source_invariant_problems() -> list[str]:
    """The billing clause's source invariants, read from the Rust declarations."""
    problems: list[str] = []
    actions = ROOT / "crates" / "actions" / "src"

    # 1. The only billing.* actions declared anywhere are the two reads.
    names: set[str] = set()
    for path in actions.rglob("*.rs"):
        for match in re.finditer(r'name\s*[:=]\s*"(billing\.[^"]+)"', read_text(path)):
            names.add(match.group(1))
    if names != BILLING_ACTIONS:
        problems.append(
            f"declared billing.* actions are {sorted(names)}, expected {sorted(BILLING_ACTIONS)}"
        )

    # 2. billing.summary is an internal read with a bounded timeout.
    metrics = read_text(actions / "metrics" / "mod.rs")
    attr = re.search(
        r'#\[crate::action\((?P<body>(?:(?!\)\]).)*?name\s*=\s*"billing\.summary".*?)\)\]',
        metrics,
        re.S,
    )
    if not attr:
        problems.append("no #[crate::action] declaration for billing.summary")
    else:
        body = attr.group("body")
        if not re.search(r'kind\s*=\s*"internal"', body):
            problems.append("billing.summary is not an internal action")
        if not re.search(r'effect\s*=\s*"read"', body):
            problems.append("billing.summary is not a read action")
        timeout = re.search(r"timeout_ms\s*=\s*([0-9_]+)", body)
        if not timeout or int(timeout.group(1).replace("_", "")) <= 0:
            problems.append("billing.summary carries no positive timeout_ms")

    # 3. billing.rollup is a read with a bounded timeout.
    external = read_text(actions / "integrations" / "external.rs")
    rollup = re.search(r"fn billing_rollup\(\)(.*?)\ninventory::submit!", external, re.S)
    if not rollup:
        problems.append("no billing_rollup declaration in integrations/external.rs")
    else:
        block = rollup.group(1)
        if not re.search(r"effect:\s*Effect::Read", block):
            problems.append("billing.rollup is not a read action")
        timeout = re.search(r"timeout_ms:\s*([0-9_]+)", block)
        if not timeout or int(timeout.group(1).replace("_", "")) <= 0:
            problems.append("billing.rollup carries no positive timeout_ms")

    # 4. The billing.summary handler body writes no event or metering row.
    handler = re.search(
        r"async\s+fn\s+billing_summary\s*\(.*?\n\}", metrics, re.S
    )
    if not handler:
        problems.append("billing_summary handler not found in crates/actions/src/metrics/mod.rs")
    else:
        text = handler.group(0)
        for token in BILLING_WRITE_TOKENS:
            if token in text:
                problems.append(
                    f"billing_summary handler contains write token {token!r}: reads must not write"
                )
    return problems


def self_test() -> int:
    problems = (
        mapping_problems() + binding_problems() + source_invariant_problems()
    )
    if problems:
        for problem in problems:
            print(f"s09-feature-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s09-feature-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="check the mapping, binding and source invariants without cargo",
    )
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    parser.print_help()
    return 2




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
