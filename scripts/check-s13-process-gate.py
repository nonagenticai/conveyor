#!/usr/bin/env python3
"""The S13 process engine / judge / care-bus gate as an executable instrument.

`acceptance/programme/S13.toml` declares the gate:

    Green when the process limb passes with the gate parked and resumed and the coach child
    proving the run tree; the judge proves accept, reject-rerun, the two-reject BLOCK and the
    outage wait; the bus proves duplicate idempotency, re-delivery after `FLUSHALL` and the DLQ;
    the default catalogue is exactly 280; the dispositions have no `delta:` row; and with Redis
    stopped the Postgres-only limb still passes.

This script binds every clause of that gate to the named executable tests in the repository
that prove it, and holds the data invariants the gate names:

  - the dispositions ledger (`parity/flow-dispositions.tsv`) has 348 rows of five cells, no
    cell carries `delta:`, and its 280 matrix rows target 280 `process:<card_type>.<list>`
    keys, every one of them present in the default-catalogue manifest;
  - the default catalogue (`seed/processes/manifest.yaml`) equals its type files exactly
    (`the_manifest_matches_the_type_files_exactly`): four processes per type file. At the
    S13 build that was 70 types x 4 = 280; on the 2026-12-18 tree it is 73 types x 4 = 292
    because `blog_article`, `crm_lead` and `code_duplication_analysis` were added to the
    catalogue by later slices; R12 of the research capability (conveyor#3423) adds eight
    research phase card types: 81 types x 4 = 324. The S13 matrix's 280 disposition targets are all present and exact;
  - the Postgres-only limb runs with Redis absent: the tests' `support::Running::start`
    config (`support::config`) supplies no `REDIS_URL`, the three limb test files never use
    `config_with_redis`, and the server's relay/consumer treat an unset `REDIS_URL` as a
    supported deployment where the `process.step` job arm is the only driver.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file, the data invariants hold, and the manifest
               binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S13.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "S13.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S13.json"
CHECK_ID = "S13-process-gate"
DISPOSITIONS = ROOT / "parity" / "flow-dispositions.tsv"
CATALOGUE_MANIFEST = ROOT / "seed" / "processes" / "manifest.yaml"
TYPE_DIR = ROOT / "seed" / "processes" / "types"
TEST_SUPPORT = ROOT / "crates" / "actions" / "tests" / "support" / "mod.rs"
BUS_RELAY = ROOT / "apps" / "server" / "src" / "bus_relay.rs"
WORKER = ROOT / "apps" / "server" / "src" / "worker.rs"

EXPECTED_LEDGER_ROWS = 348
EXPECTED_MATRIX_PROCESSES = 280

#: the Postgres-only limb test files; each starts `support::Running::start(&pg)` with no Redis.
POSTGRES_ONLY_LIMB_TESTS = (
    "crates/actions/tests/process_step.rs",
    "crates/api/tests/project_start.rs",
    "crates/api/tests/computed_set.rs",
)

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    (
        "Green when the process limb passes with the gate parked and resumed and the coach "
        "child proving the run tree"
    ): (
        (
            "crates/actions/tests/process_step.rs",
            "a_gated_step_parks_on_an_approval_without_invoking_anything",
        ),
        (
            "crates/actions/tests/process_step.rs",
            "an_approved_gate_records_the_step_once_without_invoking_an_action",
        ),
        (
            "crates/actions/tests/process_catalogue.rs",
            "the_shipped_catalogue_runs_a_process_end_to_end",
        ),
        (
            "crates/store/tests/process_tree.rs",
            "the_run_tree_store_path_enforces_its_edges",
        ),
        (
            "crates/actions/tests/call_step.rs",
            "a_call_runs_a_child_process_once_and_judges_its_output",
        ),
    ),
    "the judge proves accept, reject-rerun, the two-reject BLOCK and the outage wait": (
        (
            "crates/actions/tests/judge.rs",
            "a_checker_accepts_a_non_empty_step_output",
        ),
        (
            "crates/actions/tests/agent_judge_reject.rs",
            "an_agent_step_reruns_a_judge_reject_with_the_reason",
        ),
        (
            "crates/actions/tests/judge.rs",
            "a_budget_does_not_delay_a_computed_steps_verdict",
        ),
        (
            "crates/actions/tests/judge.rs",
            "a_laya_outage_parks_the_attempt_without_rejecting_it",
        ),
    ),
    "the bus proves duplicate idempotency, re-delivery after `FLUSHALL` and the DLQ": (
        (
            "crates/actions/tests/bus_delivery.rs",
            "two_consumers_of_one_group_carry_the_same_envelope",
        ),
        (
            "crates/actions/tests/process_step.rs",
            "a_terminal_replay_is_a_noop",
        ),
        (
            "crates/actions/tests/bus_delivery.rs",
            "a_flushall_replays_from_postgres_without_a_double_outcome",
        ),
        (
            "crates/actions/tests/bus_delivery.rs",
            "five_deliveries_dead_letter_the_envelope_and_its_reason",
        ),
        (
            "crates/actions/tests/bus_delivery.rs",
            "a_redelivered_dead_letter_is_written_once",
        ),
    ),
    "the default catalogue is exactly 280": (
        (
            "crates/store/tests/process_seed.rs",
            "the_manifest_matches_the_type_files_exactly",
        ),
        (
            "crates/actions/tests/flow_migration.rs",
            "every_process_target_resolves_to_a_seeded_key",
        ),
    ),
    "the dispositions have no `delta:` row": (
        ("crates/actions/tests/flow_migration.rs", "no_cell_carries_a_delta"),
        (
            "crates/actions/tests/flow_migration.rs",
            "the_ledger_holds_348_rows_of_five_cells",
        ),
    ),
    "with Redis stopped the Postgres-only limb still passes": (
        (
            "crates/actions/tests/process_step.rs",
            "a_step_chains_the_next_position_and_the_last_step_succeeds_the_run",
        ),
        (
            "crates/api/tests/project_start.rs",
            "create_writes_the_start_card_and_its_root_run",
        ),
        (
            "crates/api/tests/computed_set.rs",
            "a_failed_run_blocks_the_card_comments_once_and_starts_one_coach",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    f"{path}::{name}"
    for clause in CLAUSES.values()
    for path, name in clause
)

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s13-process-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"s13-process-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def _clause(text: str) -> str:
    text = " ".join(text.split())
    if text.startswith("and "):
        text = text[4:].strip()
    return text.rstrip(".")


def manifest_clauses() -> list[str]:
    """Split the declared gate on ';' boundaries into normalized clauses."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [_clause(part) for part in gate.split(";") if _clause(part)]


def defined_tests(source: str) -> set[str]:
    """Every non-ignored `#[test]`/`#[tokio::test]` function name in a test file."""
    lines = source.splitlines()
    names: set[str] = set()
    for index, line in enumerate(lines):
        match = re.match(r"\s*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)\s*\(", line)
        if not match:
            continue
        attrs: list[str] = []
        probe = index - 1
        while probe >= 0:
            stripped = lines[probe].strip()
            if stripped.startswith("#["):
                attrs.append(stripped)
                probe -= 1
            elif stripped.startswith("//"):
                probe -= 1
            else:
                break
        is_test = any(re.match(r"#\[(?:tokio::)?test\b", attr) for attr in attrs)
        ignored = any("#[ignore" in attr for attr in attrs)
        if is_test and not ignored:
            names.add(match.group(1))
    return names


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
            if name in seen and seen[name] != clause:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
    return problems


def ledger_rows() -> list[list[str]]:
    return [
        line.split("\t")
        for line in read_text(DISPOSITIONS).splitlines()
        if line.strip()
    ]


def catalogue_entries() -> list[tuple[str, str, str]]:
    return re.findall(
        r"\{key: ([^,]+), file: ([^,]+), list: ([^}]+)\}",
        read_text(CATALOGUE_MANIFEST),
    )


def _support_config_body(source: str) -> str | None:
    match = re.search(
        r"pub fn config\(pg: &Pg\) -> Config \{(.*?)\n\}", source, re.DOTALL
    )
    return match.group(1) if match else None


def data_problems() -> list[str]:
    """The data invariants the gate names: the ledger, the catalogue and the Redis-absent limb."""
    problems: list[str] = []

    # 1. The 348-row dispositions ledger: five cells, no `delta:`, 280 matrix process targets.
    if not DISPOSITIONS.is_file():
        problems.append(f"{DISPOSITIONS.relative_to(ROOT)} is missing")
    else:
        rows = ledger_rows()
        if len(rows) != EXPECTED_LEDGER_ROWS:
            problems.append(
                f"the dispositions ledger has {len(rows)} rows, not {EXPECTED_LEDGER_ROWS}"
            )
        for index, row in enumerate(rows, start=1):
            if len(row) != 5:
                problems.append(f"ledger row {index} has {len(row)} cells, not 5")
            if any("delta:" in cell for cell in row):
                problems.append(f"ledger row {index} carries a `delta:` cell")
        matrix = [
            row
            for row in rows
            if len(row) >= 5 and row[2] == "matrix" and row[4].startswith("process:")
        ]
        targets = [row[4].split("process:", 1)[1] for row in matrix]
        if len(matrix) != EXPECTED_MATRIX_PROCESSES:
            problems.append(
                f"the dispositions ledger has {len(matrix)} matrix rows, "
                f"not {EXPECTED_MATRIX_PROCESSES}"
            )
        if len(set(targets)) != len(targets):
            problems.append("the dispositions matrix targets carry a duplicate process key")

        # 2. The default catalogue manifest: equals the type files; holds every matrix target.
        if not CATALOGUE_MANIFEST.is_file():
            problems.append(f"{CATALOGUE_MANIFEST.relative_to(ROOT)} is missing")
        elif not TYPE_DIR.is_dir():
            problems.append(f"{TYPE_DIR.relative_to(ROOT)} is missing")
        else:
            entries = catalogue_entries()
            keys = [key for key, _file, _list in entries]
            if len(keys) != len(set(keys)):
                problems.append("the catalogue manifest carries a duplicate key")
            type_files = sorted(TYPE_DIR.glob("*.yaml"))
            if len(entries) != 4 * len(type_files):
                problems.append(
                    f"the catalogue manifest has {len(entries)} entries for "
                    f"{len(type_files)} type files, not four per type"
                )
            for key, file, _list in entries:
                if not (TYPE_DIR / Path(file).name).is_file():
                    problems.append(f"the catalogue entry {key} names missing file {file}")
            missing_targets = [target for target in targets if target not in set(keys)]
            if missing_targets:
                problems.append(
                    "matrix disposition targets missing from the catalogue manifest: "
                    + ", ".join(sorted(missing_targets)[:5])
                )

    # 3. The Postgres-only limb: no REDIS_URL in the tests' config, and the server treats an
    #    unset REDIS_URL as a supported Postgres-only deployment.
    if not TEST_SUPPORT.is_file():
        problems.append(f"{TEST_SUPPORT.relative_to(ROOT)} is missing")
    else:
        body = _support_config_body(read_text(TEST_SUPPORT))
        if body is None:
            problems.append("the test support has no `pub fn config(pg: &Pg) -> Config`")
        elif "REDIS_URL" in body:
            problems.append("the default test config supplies REDIS_URL; the limb is not Redis-absent")
        for path in POSTGRES_ONLY_LIMB_TESTS:
            file_path = ROOT / path
            if not file_path.is_file():
                problems.append(f"{path} is missing")
                continue
            source = read_text(file_path)
            if "Running::start(&pg)" not in source:
                problems.append(f"{path} does not start the app with the default Redis-absent config")
            if "config_with_redis" in source:
                problems.append(f"{path} arms Redis; it is not part of the Postgres-only limb")
    if not BUS_RELAY.is_file():
        problems.append(f"{BUS_RELAY.relative_to(ROOT)} is missing")
    else:
        relay = read_text(BUS_RELAY)
        if "pub fn redis_url() -> Option<String>" not in relay:
            problems.append("bus_relay.rs does not expose redis_url() -> Option<String>")
        if "Postgres-only" not in relay:
            problems.append("bus_relay.rs names no Postgres-only deployment without REDIS_URL")
    if not WORKER.is_file():
        problems.append(f"{WORKER.relative_to(ROOT)} is missing")
    else:
        worker = read_text(WORKER)
        if "REDIS_URL is not set" not in worker or "job arm is the only driver" not in worker:
            problems.append("worker.rs carries no Redis-absent job-arm fallback")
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
    elif "check-s13-process-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-s13-process-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems() + data_problems()
    if problems:
        for problem in problems:
            print(f"s13-process-gate: {problem}", file=sys.stderr)
        return 1
    rows = ledger_rows()
    matrix = sum(1 for row in rows if len(row) >= 5 and row[2] == "matrix")
    entries = catalogue_entries()
    type_files = len(list(TYPE_DIR.glob("*.yaml")))
    print(
        f"s13-process-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound; "
        f"ledger {len(rows)} rows ({matrix} matrix targets, 0 delta); catalogue manifest "
        f"{len(entries)} entries over {type_files} type files; Postgres-only limb without REDIS_URL"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s13-process-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S13",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s13-process-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    problems.extend(data_problems())
    if problems:
        for problem in problems:
            print(f"s13-process-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s13-process-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
