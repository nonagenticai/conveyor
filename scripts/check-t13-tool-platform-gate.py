#!/usr/bin/env python3
"""The T13 tool platform gate as an executable instrument.

`acceptance/programme/T13.toml` declares the gate:

    a development job calls coding through the broker (not `nonagenticai_mcp_server`);
    a `tool_call` is recorded; a destructive call without the tenant's configured
    approvals is refused; schema-invalid input is refused before the backend call;
    a job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt.

This script binds every clause of that gate to the named tests in the repository that prove
it, binds the reconciled 2026-12-23 closure-review open items (`RECONCILED_CLAUSES`) to their
merged tests, proves the broker code carries the schema/approval/ledger anchors and the storage
adapter carries the tenant prefix, and proves the middleman is absent from the runtime crates
and apps. It can also validate the recorded fresh-evidence receipt.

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
import subprocess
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
MANIFEST = ROOT / "acceptance" / "programme" / "T13.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T13.json"
WIRE_PROOF_REL = "docs/evidence/rework/T13/s3-wire-proof.json"
WIRE_PROOF = ROOT / WIRE_PROOF_REL
WIRE_PROOF_SCHEMA = "s3-wire-proof/v1"
CHECK_ID = "T13-tool-platform-gate"
MIDDLEMAN = "nonagenticai_mcp_server"
MIDDLEMAN_ROOTS = ("crates", "apps")
BROKER = "crates/actions/src/broker.rs"
STORAGE = "crates/actions/src/storage.rs"
TOOL_TESTS = "crates/actions/tests/tool_platform.rs"
PROVE_S3 = "scripts/prove-s3.sh"
CI_PUBLIC = ".github/workflows/ci-public.yml"

#: the executed wire-proof tests (T13 P1): the un-ignored S3 wire round trip, the sealed
#: job-storage adapter over the wire, and the cross-process adapter round trip.
WIRE_TESTS: tuple[str, ...] = (
    "crates/actions/tests/s3_wire.rs::the_s3_wire_round_trips_over_http_with_sigv4",
    "crates/actions/tests/s3_wire.rs::the_job_storage_adapter_round_trips_under_the_tenant_prefix",
    "crates/actions/tests/tool_job_storage.rs::a_job_storage_round_trip_survives_a_new_process",
)
WIRE_TEST_FILES: tuple[str, ...] = (
    "crates/actions/tests/s3_wire.rs",
    "crates/actions/tests/tool_job_storage.rs",
)
WIRE_SOURCE_FILES: tuple[str, ...] = (
    "crates/actions/src/integrations/objects.rs",
    "crates/actions/src/storage.rs",
    "crates/actions/src/storage_actions.rs",
    PROVE_S3,
)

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
            "the_s3_wire_round_trips_over_http_with_sigv4",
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

#: the reconciled open items the 2026-12-14 published closure review left open, mapped to the
#: merged tests at this head that discharge them. Kept separate from CLAUSES so the recorded
#: content-bound receipt over the five declared gate clauses keeps its exact digest binding.
RECONCILED_CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "v1-p116-1 a missing operation opens a tool request": (
        (
            "crates/actions/tests/sop_ingestion.rs",
            "a_missing_operation_opens_a_tool_request_and_binds_once_published",
        ),
    ),
    "v1-p111-1 a production tool_binding writer": (
        (
            "crates/actions/tests/tool_platform.rs",
            "a_registered_binding_writer_creates_the_grant",
        ),
        (
            "crates/actions/tests/tool_bindings.rs",
            "the_production_path_writes_a_binding",
        ),
    ),
    "v1-p1110-1 no endpoint refuses instead of falling back to memory": (
        (
            "crates/actions/tests/tool_store.rs",
            "no_endpoint_refuses_instead_of_falling_back_to_memory",
        ),
        (
            "crates/actions/tests/storage_actions.rs",
            "a_job_object_round_trips_through_the_actions_and_a_cross_tenant_name_is_refused",
        ),
    ),
    "the destructive execution path executes under its gate": (
        (
            "crates/actions/tests/tool_execution_destructive.rs",
            "a_destructive_tool_executes_under_its_gate",
        ),
    ),
    "the kag-era toolkit and V1 external-action migration run live": (
        (
            "crates/actions/tests/toolkit_publish_live.rs",
            "coding_and_kagera_toolkits_publish_with_probes",
        ),
        (
            "crates/actions/tests/tool_v1_migration.rs",
            "a_v1_external_action_migrates_and_runs_live",
        ),
    ),
    "v1-w4a-5 v1-p111-3 v1-p118-2 v1-w4a-6 sub-features": (
        (
            "crates/actions/tests/tool_platform.rs",
            "a_call_over_the_tool_timeout_is_pending_and_resumes",
        ),
        (
            "crates/actions/tests/tool_platform.rs",
            "a_declared_redact_field_is_replaced",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "a_published_tool_carries_its_idempotency_and_output_schema",
        ),
        (
            "crates/actions/tests/byo_tools.rs",
            "only_the_bound_subset_is_callable_and_each_call_is_audited",
        ),
        (
            "crates/actions/tests/byo_tools.rs",
            "a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped",
        ),
        (
            "crates/actions/tests/tool_authoring.rs",
            "the_publishing_job_cannot_widen_its_own_effect_ceiling",
        ),
    ),
}

#: the file-qualified tests of the reconciled open items (presence, definition and #[ignore]).
RECONCILED_TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(
        f"{path}::{name}"
        for entries in RECONCILED_CLAUSES.values()
        for path, name in entries
    )
)

#: the tested source files and the recorded wire-proof receipt the content binding covers.
SOURCE_FILES: tuple[str, ...] = (
    BROKER,
    STORAGE,
    "crates/actions/src/storage_actions.rs",
    "crates/actions/src/integrations/objects.rs",
    "crates/actions/src/integrations/external.rs",
    "crates/actions/src/invoke.rs",
    "crates/actions/src/toolkits/usage.rs",
    "crates/store/src/tool.rs",
    PROVE_S3,
    WIRE_PROOF_REL,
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


def wire_script_problems(root: Path = ROOT) -> list[str]:
    """The prove-s3 harness: real endpoint, SSE-S3 configured, refuses memory, no SSE escape."""
    problems: list[str] = []
    path = root / PROVE_S3
    if not path.is_file():
        return [f"{PROVE_S3} is missing"]
    script = read_text(path)
    for needle, meaning in (
        ("s3_wire", "runs the s3_wire test target"),
        ("tool_job_storage", "runs the tool_job_storage test target"),
        ("S3_WIRE_PROVEN", "prints the proof marker"),
        ("RUSTFS_SSE_S3_MASTER_KEY", "configures the S3 server to accept SSE-S3"),
        ("CONVEYOR_S3_BACKEND", "refuses the in-memory backend"),
        ("memory", "names the refused memory backend"),
    ):
        if needle not in script:
            problems.append(f"{PROVE_S3} does not {meaning} ({needle!r})")
    if "CONVEYOR_S3_" + "SSE" in script:
        problems.append(f"{PROVE_S3} still names the removed CONVEYOR_S3_SSE escape")
    if "--ignored" in script:
        problems.append(f"{PROVE_S3} still passes --ignored; the wire tests must run un-ignored")
    # The in-memory backend must be refused before any cargo test runs.
    refusal = re.search(
        r'CONVEYOR_S3_BACKEND[^\n]*memory[^\n]*\n(?:[^\n]*\n){0,4}?[^\n]*exit\s+1',
        script,
    )
    if not refusal:
        problems.append(f"{PROVE_S3} does not exit 1 on a CONVEYOR_S3_BACKEND=memory run")
    return problems


def ci_proof_problems(root: Path = ROOT) -> list[str]:
    """CI runs a real S3-compatible endpoint (RustFS + SSE-S3) for the un-ignored wire tests.

    #1893/#3374: the checks-shard legs consume balanced filter lists of the compile-once
    nextest archive, not package subsets, so any leg can carry the two wire tests. The workflow
    asks `scripts/ci/shard_s3_profile.py --archive` before the RustFS step; every shard gets
    `needs_s3=true`, and the real endpoint is exported on every leg, never the memory backend.
    """
    problems: list[str] = []
    path = root / CI_PUBLIC
    if not path.is_file():
        return [f"{CI_PUBLIC} is missing"]
    text = read_text(path)
    if "rustfs" not in text.lower():
        problems.append(f"{CI_PUBLIC} carries no RustFS real-S3 step for the wire proof")
    if "RUSTFS_SSE_S3_MASTER_KEY" not in text:
        problems.append(f"{CI_PUBLIC} does not configure SSE-S3 for the proof server")
    if "CONVEYOR_S3_ENDPOINT" not in text:
        problems.append(f"{CI_PUBLIC} does not export the real S3 endpoint for the wire tests")
    if "scripts/ci/shard_s3_profile.py" not in text:
        problems.append(
            f"{CI_PUBLIC} does not decide the RustFS shards from scripts/ci/shard_s3_profile.py"
        )
    if "needs_s3 == 'true'" not in text:
        problems.append(f"{CI_PUBLIC} does not gate the RustFS step on the shard's wire selection")
    if "scripts/ci/shard_s3_profile.py --archive" not in text:
        problems.append(f"{CI_PUBLIC} does not pass the archive shard flag to shard_s3_profile.py")
    helper = root / "scripts/ci/shard_s3_profile.py"
    if not helper.is_file():
        problems.append("scripts/ci/shard_s3_profile.py is missing")
        return problems
    selected = subprocess.run(
        [sys.executable, "-I", str(helper), "--archive"],
        cwd=root, capture_output=True, text=True, timeout=30, check=False,
    )
    if selected.returncode != 0:
        problems.append(
            f"scripts/ci/shard_s3_profile.py --archive exited "
            f"{selected.returncode} (every archive leg must get RustFS)"
        )
    return problems


def wire_proof_problems(root: Path = ROOT, proof_path: Path | None = None) -> list[str]:
    """The recorded wire proof binds the un-ignored wire tests at the current tree content."""
    problems: list[str] = []
    path = proof_path if proof_path is not None else root / WIRE_PROOF_REL
    if not path.is_file():
        return [
            f"no wire proof receipt at {display_path(path, root)}; "
            "dispatch gate-evidence.yml with s3_wire_proof=true and commit its artifact there"
        ]
    try:
        proof = json.loads(read_text(path))
    except json.JSONDecodeError as error:
        return [f"the wire proof receipt is not JSON: {error}"]
    if not isinstance(proof, dict):
        return ["the wire proof receipt is not a JSON object"]
    if proof.get("schema") != WIRE_PROOF_SCHEMA:
        problems.append(
            f"the wire proof schema is {proof.get('schema')!r}, not {WIRE_PROOF_SCHEMA!r}"
        )
    if proof.get("marker") != "S3_WIRE_PROVEN":
        problems.append(f"the wire proof marker is {proof.get('marker')!r}, not 'S3_WIRE_PROVEN'")
    if proof.get("exit") != 0:
        problems.append(f"the wire proof records exit {proof.get('exit')!r}, not 0")
    if str(proof.get("sse") or "").upper() != "AES256":
        problems.append(f"the wire proof does not record SSE-S3 AES256: {proof.get('sse')!r}")
    backend = str(proof.get("backend") or "").strip().lower()
    if not backend or backend == "memory":
        problems.append(f"the wire proof backend is {proof.get('backend')!r}, not a real S3 endpoint")
    # CON-08: the proof compiles Rust, so a receipt is evidence only when a hosted run made it.
    runner = proof.get("runner")
    runner = runner if isinstance(runner, dict) else {}
    if runner.get("environment") != "github-hosted" or not str(runner.get("run_id") or "").isdigit():
        problems.append("the wire proof was not recorded by a GitHub-hosted run (CON-08)")
    tests = proof.get("tests")
    if not isinstance(tests, list) or not all(isinstance(item, str) for item in tests):
        problems.append("the wire proof carries no executed test list")
    else:
        missing = [test for test in WIRE_TESTS if test not in tests]
        if missing:
            problems.append("the wire proof does not name: " + ", ".join(missing))
    for field, paths in (("test_files", WIRE_TEST_FILES), ("source_files", WIRE_SOURCE_FILES)):
        recorded = proof.get(field)
        if not isinstance(recorded, dict):
            problems.append(f"the wire proof carries no {field.replace('_', ' ')} digests")
            continue
        try:
            expected = gate_evidence.file_digests(root, paths)
        except FileNotFoundError as error:
            problems.append(str(error))
            continue
        if recorded != expected:
            changed = sorted(
                key for key in set(expected) | set(recorded) if recorded.get(key) != expected.get(key)
            )
            problems.append(
                f"a wire-proof {field.replace('_', ' ')} digest does not match the current tree: "
                + ", ".join(changed)
            )
    problems.extend(wire_script_problems(root))
    problems.extend(ci_proof_problems(root))
    return problems


def display_path(path: Path, root: Path) -> str:
    try:
        return str(path.resolve().relative_to(Path(root).resolve()))
    except ValueError:
        return str(path)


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
    for clause, entries in RECONCILED_CLAUSES.items():
        if not entries:
            problems.append(f"reconciled clause {clause!r} maps to no test")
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
    problems.extend(gate_evidence.ignored_test_problems(ROOT, RECONCILED_TESTS))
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
    problems = mapping_problems() + binding_problems() + wire_proof_problems()
    if problems:
        for problem in problems:
            print(f"t13-tool-platform-gate: {problem}", file=sys.stderr)
        return 1
    proof = ROOT / WIRE_PROOF_REL
    proof_digest = gate_evidence.sha256_file(proof) if proof.is_file() else "none"
    print(
        f"t13-tool-platform-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and "
        f"bound; {len(RECONCILED_CLAUSES)} reconciled clauses and {len(RECONCILED_TESTS)} tests "
        f"are bound; wire proof S3_WIRE_PROVEN AES256 {proof_digest}"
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
    problems.extend(wire_proof_problems())
    if problems:
        for problem in problems:
            print(f"t13-tool-platform-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"t13-tool-platform-gate: the receipt records {CHECK_ID} passing over all "
        f"{len(TESTS)} tests; {len(RECONCILED_TESTS)} reconciled open-item tests are bound"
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
