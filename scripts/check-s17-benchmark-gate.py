#!/usr/bin/env python3
"""The S17 native benchmark harness gate as an executable instrument.

`acceptance/programme/S17.toml` declares the gate:

    `conveyor-bench` is absorbed: the conveyor becomes the whole measurement loop — seed
    the SWE-bench subset, produce a patch per instance for an arm, run the graded test in
    a sandbox, parse the log with a ported swebench parser, resolve it, store the verdict,
    and compare runs.

This script binds every clause of that gate to named tests in the repository that prove it,
proves the implementation anchors the clauses name are present (the ported parsers and verdict
ladder, the seed artifact, the sandbox adapter, the producer, the store, the eight actions), and
can validate the recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named test
               exists in its named file, the implementation anchors and the seed are present and
               the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S17.json` records this
               check as passing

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
MANIFEST = ROOT / "acceptance" / "programme" / "S17.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S17.json"
CHECK_ID = "S17-benchmark-gate"
SEED = ROOT / "seed" / "benchmark" / "verified50-v1.json"
SEED_LOCK = ROOT / "seed" / "benchmark" / "images-verified50-v1.lock.json"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
#: Every mapped test runs in preflight/ci-public: the deployment-gated live sandbox proof
#: `apps/server/tests/sandbox_live.rs::the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes`
#: stays `#[ignore]` (registry marker `ignored-tests:server-sandbox-live`, live run recorded in
#: docs/evidence/S17-CORE.md, 2026-11-22) and is not mapped here — the hermetic tests
#: (benchmark_jobs.rs: the manifest isolation contract, the runner script order/markers and the
#: stub-Kubernetes driver tick) prove the sandbox clauses on every run, the same binding S16
#: adopted for its deployment-gated live test (#3130/#3133).
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "conveyor-bench is absorbed": (
        (
            "crates/domain/tests/benchmark_specgen.rs",
            "every_golden_script_is_reproduced_byte_for_byte",
        ),
        (
            "crates/actions/tests/benchmark_parity.rs",
            "every_banked_log_reproduces_its_banked_verdict",
        ),
        (
            "apps/server/tests/benchmark_improvement.rs",
            "the_loop_reads_and_compares_through_the_public_actions",
        ),
    ),
    "the conveyor becomes the whole measurement loop": (
        (
            "apps/server/tests/benchmark_jobs.rs",
            "the_driver_starts_grades_and_finishes_a_control_run",
        ),
        (
            "apps/server/tests/benchmark_producer.rs",
            "the_process_arm_collects_the_typed_patch_once",
        ),
        (
            "apps/server/tests/benchmark_producer.rs",
            "the_baseline_arm_fetches_the_source_and_records_a_patch",
        ),
        (
            "apps/server/tests/benchmark_improvement.rs",
            "the_loop_reads_and_compares_through_the_public_actions",
        ),
    ),
    "seed the SWE-bench subset": (
        (
            "crates/domain/tests/benchmark_specgen.rs",
            "every_golden_script_is_reproduced_byte_for_byte",
        ),
        (
            "crates/domain/tests/benchmark_specgen.rs",
            "every_golden_instance_names_a_parser_we_can_run",
        ),
        (
            "crates/api/tests/benchmark_rls.rs",
            "the_benchmark_tables_are_isolated_and_the_seed_is_immutable",
        ),
        (
            "crates/store/tests/benchmark_session.rs",
            "the_session_projection_omits_the_gold_patch_and_pass_to_pass",
        ),
    ),
    "produce a patch per instance for an arm": (
        (
            "apps/server/tests/benchmark_producer.rs",
            "the_process_arm_collects_the_typed_patch_once",
        ),
        (
            "apps/server/tests/benchmark_producer.rs",
            "the_baseline_arm_fetches_the_source_and_records_a_patch",
        ),
        (
            "apps/server/tests/benchmark_producer.rs",
            "the_snapshot_allowed_actions_are_the_model_tool_surface_and_the_workspace_is_the_patch",
        ),
        (
            "crates/api/tests/benchmark_arm.rs",
            "the_conveyor_arm_refuses_what_it_cannot_measure",
        ),
        (
            "crates/api/tests/benchmark_arm.rs",
            "a_ready_subject_is_measurable_and_the_run_pins_its_version",
        ),
    ),
    "run the graded test in a sandbox": (
        (
            "apps/server/tests/benchmark_jobs.rs",
            "the_driver_starts_grades_and_finishes_a_control_run",
        ),
        (
            "apps/server/tests/benchmark_jobs.rs",
            "the_manifest_carries_the_isolation_contract",
        ),
        (
            "apps/server/tests/benchmark_jobs.rs",
            "the_runner_script_keeps_swebench_order_and_markers",
        ),
    ),
    "parse the log with a ported swebench parser": (
        (
            "crates/domain/tests/benchmark_specgen.rs",
            "every_golden_instance_names_a_parser_we_can_run",
        ),
        (
            "crates/actions/tests/benchmark_parity.rs",
            "every_banked_log_reproduces_its_banked_verdict",
        ),
    ),
    "resolve it": (
        (
            "crates/actions/tests/benchmark_parity.rs",
            "every_banked_log_reproduces_its_banked_verdict",
        ),
        (
            "crates/domain/tests/benchmark_specgen.rs",
            "every_golden_script_yields_its_test_command",
        ),
    ),
    "store the verdict": (
        (
            "crates/store/tests/benchmark_session.rs",
            "recording_a_terminal_outcome_clears_the_session_binding",
        ),
        (
            "apps/server/tests/benchmark_jobs.rs",
            "the_driver_starts_grades_and_finishes_a_control_run",
        ),
        (
            "crates/actions/tests/benchmark_run_counts.rs",
            "the_measured_shape_publishes_its_real_denominator",
        ),
    ),
    "compare runs": (
        (
            "crates/actions/tests/benchmark_parity.rs",
            "the_banked_comparable_pair_is_p_0289_and_the_oracle_mismatch_is_refused",
        ),
        (
            "crates/api/tests/benchmark_trend.rs",
            "the_trend_reads_each_point_against_the_promoted_baseline",
        ),
        (
            "apps/server/tests/benchmark_improvement.rs",
            "the_loop_reads_and_compares_through_the_public_actions",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: implementation anchors each clause's tests exercise, checked statically (no cargo).
ANCHORS: tuple[tuple[str, str, str], ...] = (
    (
        "crates/domain/src/benchmark/parsers.rs",
        "swebench.harness.log_parsers",
        "the per-repo parsers are ported from swebench 5.0.2",
    ),
    ("crates/domain/src/benchmark/parsers.rs", "pub fn parser_for", "parser_for maps repos"),
    ("crates/domain/src/benchmark/parsers.rs", "pub fn parse(", "parse dispatches a log"),
    ("crates/domain/src/benchmark/grade.rs", "pub fn grade_log", "the verdict ladder entry"),
    (
        "crates/domain/src/benchmark/grade.rs",
        "GradeStatus::Resolved",
        "the ladder resolves a passing report",
    ),
    (
        "crates/domain/src/benchmark/grade.rs",
        "GradeStatus::Unresolved",
        "the ladder keeps an unresolved report",
    ),
    ("crates/domain/src/benchmark/specgen.rs", "pub fn eval_script", "the eval-script transform"),
    ("crates/domain/src/benchmark/mcnemar.rs", "pub fn compare", "the exact paired comparison"),
    ("crates/domain/src/benchmark/arm.rs", "pub fn derive", "arm derivation"),
    ("apps/server/src/sandbox.rs", "automountServiceAccountToken", "sandbox isolation contract"),
    ("apps/server/src/sandbox.rs", "pub fn manifests", "the sandbox job manifests"),
    ("apps/server/src/sandbox.rs", "pub fn runner_script", "the swebench runner script"),
    ("apps/server/src/benchmark_producer.rs", "pub async fn produce", "the per-case producer"),
    ("crates/store/src/benchmark.rs", "pub async fn seed_suite_tx", "the suite seed store"),
    ("crates/store/src/benchmark.rs", "pub async fn finalise_case_tx", "the verdict store"),
    ("crates/store/src/benchmark.rs", "pub async fn compare_cases_tx", "the run comparison store"),
    ("apps/server/src/worker.rs", "benchmark.run.poll", "the benchmark job driver"),
)

#: the eight benchmark actions the manifest's delivery names, served in the locked spec.
ACTIONS: tuple[str, ...] = (
    "benchmark_suites.list",
    "benchmark_runs.start",
    "benchmark_runs.get",
    "benchmark_runs.list",
    "benchmark_runs.cancel",
    "benchmark_runs.compare",
    "benchmark_runs.promote",
    "benchmark_cases.list",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s17-benchmark-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s17-benchmark-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def normalize_clause(clause: str) -> str:
    text = clause.replace("`", "")
    text = re.sub(r"\s+", " ", text).strip()
    if text.lower().startswith("and "):
        text = text[4:]
    return text.rstrip(".").strip()


def manifest_clauses() -> list[str]:
    """Split the declared gate on ':', ';', em-dash and comma into its clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    clauses: list[str] = []
    for part in re.split(r"\s*[:;—]\s*", gate):
        for item in re.split(r",\s+", part):
            clause = normalize_clause(item)
            if clause:
                clauses.append(clause)
    return clauses


def defined_tests(source: str) -> set[str]:
    """Every top-level `fn` or `async fn` name in a test file."""
    return set(re.findall(r"(?m)^(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(", source))


def implementation_problems() -> list[str]:
    """The implementation anchors and seed artifact the gate clauses name are present."""
    problems: list[str] = []
    for path, needle, label in ANCHORS:
        file_path = ROOT / path
        if not file_path.is_file():
            problems.append(f"{path} is missing ({label})")
        elif needle not in read_text(file_path):
            problems.append(f"{path} does not carry {needle!r} ({label})")
    parsers = ROOT / "crates" / "domain" / "src" / "benchmark" / "parsers.rs"
    if parsers.is_file():
        count = len(re.findall(r"pub fn parse_log_\w+", read_text(parsers)))
        if count < 6:
            problems.append(f"parsers.rs defines {count} parser function(s), fewer than 6")
    spec = ROOT / "served-spec.lock.json"
    if not spec.is_file():
        problems.append("served-spec.lock.json is missing")
    else:
        text = read_text(spec)
        for action in ACTIONS:
            if action not in text:
                problems.append(f"served-spec.lock.json does not serve the action {action}")
    migration = ROOT / "migrations" / "0025_s17_benchmark.sql"
    if not migration.is_file():
        problems.append("migrations/0025_s17_benchmark.sql is missing")
    else:
        sql = read_text(migration)
        for table in ("benchmark_suite", "benchmark_instance", "benchmark_run", "benchmark_case"):
            if table not in sql:
                problems.append(f"migrations/0025_s17_benchmark.sql carries no {table} table")
    if not (ROOT / "tools" / "seed-benchmark" / "src" / "main.rs").is_file():
        problems.append("tools/seed-benchmark/src/main.rs is missing")
    if not SEED_LOCK.is_file():
        problems.append("seed/benchmark/images-verified50-v1.lock.json is missing")
    if not SEED.is_file():
        problems.append("seed/benchmark/verified50-v1.json is missing")
    else:
        try:
            seed = json.loads(read_text(SEED))
        except json.JSONDecodeError as error:
            problems.append(f"seed/benchmark/verified50-v1.json is not JSON: {error}")
        else:
            if "SWE-bench" not in str(seed.get("dataset") or ""):
                problems.append("the seed does not name the SWE-bench dataset")
            instances = seed.get("instances")
            if not isinstance(instances, list) or len(instances) != 50:
                count = len(instances) if isinstance(instances, list) else "no"
                problems.append(f"the seed carries {count} instance(s), expected 50")
            else:
                ids = [row.get("instance_id") for row in instances if isinstance(row, dict)]
                if len(set(ids)) != 50 or any(not i for i in ids):
                    problems.append("the seed's 50 instance ids are missing or not unique")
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
    problems.extend(implementation_problems())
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
    elif "check-s17-benchmark-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s17-benchmark-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s17-benchmark-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s17-benchmark-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s17-benchmark-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S17",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s17-benchmark-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"s17-benchmark-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s17-benchmark-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
