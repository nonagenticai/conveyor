#!/usr/bin/env python3
"""The S15 capability, knowledge and memory gate as an executable instrument.

`acceptance/programme/S15.toml` declares the gate:

    At the end, a card's run resolves its capability and executor, the capability's readiness is
    reported before the run starts, a cited passage is retrieved from a pinned `strata` pack,
    work-package memory is written, consolidated into `strata_rag`, and recalled by `source_id`.

This script binds every clause of that gate to the named tests in the repository that prove
it, proves the cold-recall path filters by the card's `source_id` format, and can validate the
recorded fresh-evidence receipt.

Modes:
  --self-test  assert every manifest gate clause maps to named existing tests, every named
               test exists in its named file and is not ignored, the recall and source-id
               wiring is present, and the manifest binds this check (no cargo)
  --check      validate the fresh-evidence receipt `docs/evidence/rework/S15.json` records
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
MANIFEST = ROOT / "acceptance" / "programme" / "S15.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "S15.json"
CHECK_ID = "S15-capability-gate"

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "At the end, a card's run resolves its capability and executor": (
        (
            "crates/actions/tests/run_capability.rs",
            "a_generic_run_resolves_its_capability_or_refuses",
        ),
        (
            "crates/actions/tests/run_capability.rs",
            "a_ready_capability_records_the_run_binding",
        ),
        (
            "crates/actions/tests/agent_run_resolved.rs",
            "the_run_declares_its_executor_and_the_step_resolves_the_config",
        ),
        (
            "crates/actions/tests/process_agent_resolved.rs",
            "a_process_step_resolves_its_executor_and_compiles_the_prompt_from_the_run",
        ),
    ),
    "the capability's readiness is reported before the run starts": (
        (
            "crates/api/tests/capability_readiness.rs",
            "a_blocked_capability_refuses_the_same_projection_before_any_run_row",
        ),
        (
            "crates/api/tests/capability_readiness.rs",
            "a_ready_capability_starts",
        ),
        (
            "crates/actions/tests/capability.rs",
            "readiness_reports_each_blocking_fact",
        ),
        (
            "crates/actions/tests/run_capability.rs",
            "no_active_agent_refuses_before_any_run_row",
        ),
    ),
    "a cited passage is retrieved from a pinned `strata` pack": (
        (
            "crates/actions/tests/knowledge_binding.rs",
            "a_pack_bound_capability_returns_a_hit_carrying_pack_and_layer",
        ),
        (
            "crates/actions/tests/prompt_knowledge.rs",
            "the_compile_carries_the_pack_content_the_memory_rows_and_the_card",
        ),
    ),
    "work-package memory is written": (
        (
            "crates/actions/tests/process_step.rs",
            "memory_remember_step_writes_row_and_event",
        ),
        (
            "crates/store/tests/memory.rs",
            "a_memory_round_trips_its_structured_metadata",
        ),
        (
            "crates/store/tests/run_memory.rs",
            "only_root_card_runs_record_memory",
        ),
    ),
    "consolidated into `strata_rag`": (
        (
            "apps/server/tests/memory_consolidate.rs",
            "a_digest_is_ingested_once_and_an_old_run_is_pruned",
        ),
        (
            "crates/store/tests/memory.rs",
            "a_digest_covers_the_unconsolidated_rows_once",
        ),
    ),
    "and recalled by `source_id`.": (
        (
            "crates/actions/tests/process_step.rs",
            "memory_remember_is_visible_to_recall",
        ),
        (
            "apps/server/tests/memory_consolidate.rs",
            "a_digest_is_ingested_once_and_an_old_run_is_pruned",
        ),
    ),
}

#: the file-qualified test filters a recorded run must carry, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)

#: the file-qualified test set the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(
    dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ()))
)

CLAUSE_SPLIT = re.compile(
    r";|,\s+(?=the capability's|a cited passage|work-package memory|consolidated into|and recalled by)",
    re.IGNORECASE,
)
IGNORE = re.compile(r"#\[\s*ignore(?:\s*=|\s*\])")


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"s15-capability-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"s15-capability-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_clauses() -> list[str]:
    """Split the declared gate into its clause boundaries."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in CLAUSE_SPLIT.split(gate) if part.strip()]


def defined_tests(source: str) -> dict[str, bool]:
    """Every top-level `fn` or `async fn` name in a test file, mapped to whether it is ignored."""
    result: dict[str, bool] = {}
    lines = source.splitlines()
    for index, line in enumerate(lines):
        match = re.match(r"^(?:async\s+)?fn\s+(\w+)\s*\(", line)
        if not match:
            continue
        ignored = False
        cursor = index - 1
        while cursor >= 0:
            candidate = lines[cursor].strip()
            if not candidate:
                cursor -= 1
                continue
            if candidate.startswith("#["):
                if candidate.startswith("#[ignore") or candidate.startswith("#[tokio::test"):
                    if IGNORE.search(candidate):
                        ignored = True
                if candidate.startswith("#[tokio::test") or candidate.startswith("#[test"):
                    break
                cursor -= 1
                continue
            break
        result[match.group(1)] = ignored
    return result


def wiring_problems() -> list[str]:
    """Cold recall must filter by the card's digest source_id (`conveyor:work:<card>`)."""
    problems: list[str] = []
    recall = ROOT / "crates" / "actions" / "src" / "memory" / "recall.rs"
    domain = ROOT / "crates" / "domain" / "src" / "memory.rs"
    if not recall.is_file():
        problems.append("crates/actions/src/memory/recall.rs is missing")
    elif '"source_ids": [digest_source_id(card_id)]' not in read_text(recall):
        problems.append(
            "crates/actions/src/memory/recall.rs does not filter cold recall by "
            "digest_source_id(card_id)"
        )
    if not domain.is_file():
        problems.append("crates/domain/src/memory.rs is missing")
    elif 'format!("conveyor:work:{card_id}")' not in read_text(domain):
        problems.append(
            "crates/domain/src/memory.rs digest_source_id does not format conveyor:work:<card>"
        )
    return problems


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined and enabled."""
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
    cache: dict[str, dict[str, bool]] = {}
    for clause, entries in CLAUSES.items():
        if not entries:
            problems.append(f"clause {clause!r} maps to no test")
        for path, name in entries:
            if path not in cache:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing")
                    cache[path] = {}
                else:
                    cache[path] = defined_tests(read_text(file_path))
            if name not in cache[path]:
                problems.append(f"{name} is not defined in {path}")
            elif cache[path][name]:
                problems.append(f"{name} in {path} is ignored, so it cannot prove the gate")
    problems.extend(wiring_problems())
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
    elif "check-s15-capability-gate.py" not in str(
        rows[0].get("command")
    ) or "--self-test" not in str(rows[0].get("command")):
        problems.append(f"{CHECK_ID} does not run check-s15-capability-gate.py --self-test")
    return problems


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    if problems:
        for problem in problems:
            print(f"s15-capability-gate: {problem}", file=sys.stderr)
        return 1
    print(
        f"s15-capability-gate: {len(CLAUSES)} clauses and {len(TESTS)} tests are mapped and bound"
    )
    return 0


def check() -> int:
    """The fresh-evidence receipt must record this capability check as passing."""
    if not EVIDENCE.is_file():
        print(
            f"s15-capability-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project S15",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"s15-capability-gate: the evidence is not JSON: {error}", file=sys.stderr)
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
            print(f"s15-capability-gate: {problem}", file=sys.stderr)
        return 1
    print(f"s15-capability-gate: the receipt records {CHECK_ID} passing over all {len(TESTS)} tests")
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
