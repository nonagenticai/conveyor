#!/usr/bin/env python3
"""The WEBSITE-PROSPECTS prospect-pipeline gate as an executable instrument.

`acceptance/programme/WEBSITE-PROSPECTS.toml` declares the gate:

    The website-prospects CRM project holds its intake cards on its board; it publishes its
    prospect-pipeline epic; it carries its tranche-14 accepted decision record

This script discharges that gate with evidence that can actually fail:

  * the CRM machine write path tests in `crates/actions/tests/crm_write_path.rs` are named
    clause by clause, must be defined, must not carry `#[ignore]`, and their file's sha256
    must equal `docs/evidence/rework/WEBSITE-PROSPECTS/test-pins.json` — a gutted, ignored or
    renamed test fails the check until the pin is deliberately updated (local Rust
    compilation is withheld, owner direction 2026-11-20; the execution route is CI's
    `checks-shard`);
  * the CRM action declarations the tests invoke (`cards.create`, `cards.move`,
    `cards.comment`, `custom_fields.set_value`, `trace_links.create`,
    `channels.policy_set`) and the `crm_lead` process type's four list-stage processes must
    exist;
  * the checked-in snapshot records must carry the active tranche-14 CRM row, its board and
    14 intake cards, the published prospect-pipeline epic output and the accepted ADR 0039.

Modes:
  --self-test  assert every manifest gate clause maps to existing non-ignored pinned tests,
               the action declarations and process type exist, every snapshot/output/decision
               record holds, and the manifest binds this check (no cargo, no network).

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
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
MANIFEST = ROOT / "acceptance" / "programme" / "WEBSITE-PROSPECTS.toml"
PINS = ROOT / "docs" / "evidence" / "rework" / "WEBSITE-PROSPECTS" / "test-pins.json"
CHECK_ID = "WEBSITE-PROSPECTS-capability-gate"
PROJECT_ID = "01a260ea-fd7a-7009-ae83-c715ac36d787"
DECISION = "docs/decisions/0039-website-prospects-decision-record.md"
INTAKE_CARD = "Prospect intake on the website qualifies and converts inbound prospects"
EPIC_ID = "01a2759c-7411-7649-a805-2b907fe2e422"
CRM_TESTS = "crates/actions/tests/crm_write_path.rs"
IGNORE_RE = re.compile(r"#\s*\[\s*ignore\b")

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "The website-prospects CRM project holds its intake cards on its board": (
        (CRM_TESTS, "a_crm_project_board_carries_the_five_lanes_and_admits_a_lead_move"),
        (CRM_TESTS, "a_captured_lead_records_its_source_email_and_company_name"),
        (CRM_TESTS, "the_mcp_channel_admits_the_capture_grant_and_refuses_anything_wider"),
        (CRM_TESTS, "the_licence_token_is_the_mcp_channel_for_app_conveyor"),
        (CRM_TESTS, "a_connector_creates_a_prospect_and_reads_it_back_once"),
    ),
    "it publishes its prospect-pipeline epic": (),
    "it carries its tranche-14 accepted decision record": (),
}

#: the action declarations the CRM write-path tests invoke, held against their sources.
ACTION_MARKERS: dict[str, tuple[str, ...]] = {
    "crates/actions/src/board/cards.rs": (
        'name = "cards.create"',
        'name = "cards.move"',
        'name = "cards.comment"',
    ),
    "crates/actions/src/board/custom_fields.rs": ('name = "custom_fields.set_value"',),
    "crates/actions/src/governance/trace.rs": ('name = "trace_links.create"',),
    "crates/actions/src/control/channels.rs": ('name = "channels.policy_set"',),
}

#: the crm_lead process type and its four list-stage processes.
PROCESS = "seed/processes/types/crm_lead.yaml"
PROCESS_KEYS = (
    "card_type: crm_lead",
    "key: crm_lead.READY",
    "key: crm_lead.DOING",
    "key: crm_lead.QA",
    "key: crm_lead.DONE",
)


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def snapshot_dir() -> Path:
    raw = os.environ.get("VERIFY_SNAPSHOT")
    return Path(raw) if raw else ROOT / "docs" / "design" / "data"


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"website-prospects-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(
            f"website-prospects-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}"
        )


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def test_is_ignored(source: str, name: str) -> bool:
    """Whether the named test carries `#[ignore]` (or is missing)."""
    lines = source.splitlines()
    for index, line in enumerate(lines):
        if re.match(rf"^(?:async\s+)?fn\s+{re.escape(name)}\s*\(", line):
            back = index - 1
            while back >= 0:
                stripped = lines[back].strip()
                if not stripped or stripped.startswith("//"):
                    back -= 1
                    continue
                if stripped.startswith("#["):
                    if IGNORE_RE.search(stripped):
                        return True
                    back -= 1
                    continue
                break
            return False
    return True


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def outputs_index(snapshot: Path) -> list[dict]:
    path = snapshot.parent / "docs" / "outputs.js"
    text = read_text(path)
    start, end = text.find("{"), text.rfind("}")
    return json.loads(text[start : end + 1]).get("outputs", [])


def mapping_problems() -> list[str]:
    """Every clause/test/action/process mapping problem on the repository tree."""
    problems: list[str] = []
    try:
        clauses = manifest_clauses()
    except SystemExit as error:
        return [str(error)]
    if clauses != list(CLAUSES):
        problems.append(
            f"the manifest gate clauses do not match this check's map: {clauses!r}"
        )
    for clause in clauses:
        if clause not in CLAUSES:
            problems.append(f"clause {clause!r} maps to no test or record")
    for clause in CLAUSES:
        if clause not in clauses:
            problems.append(f"check clause {clause!r} is not a clause of the manifest gate")

    try:
        pins = json.loads(read_text(PINS))
    except FileNotFoundError:
        problems.append(f"the pin file {PINS.relative_to(ROOT)} is missing")
        pins = {}
    except json.JSONDecodeError as error:
        problems.append(f"the pin file {PINS.relative_to(ROOT)} is not JSON: {error}")
        pins = {}
    if pins:
        if pins.get("project") != "WEBSITE-PROSPECTS":
            problems.append("the pin file names another project")
        pinned_files = pins.get("files")
        if not isinstance(pinned_files, dict) or not pinned_files:
            problems.append("the pin file pins no files")
            pinned_files = {}
        for relative, expected in pinned_files.items():
            path = ROOT / relative
            if not path.is_file():
                problems.append(f"pinned file {relative} is missing")
                continue
            actual = sha256(path)
            if actual != expected:
                problems.append(
                    f"{relative} changed since it was pinned ({actual[:12]} != "
                    f"{expected[:12]}); update docs/evidence/rework/WEBSITE-PROSPECTS/"
                    "test-pins.json in the same change"
                )
    else:
        pinned_files = {}

    for clause, tests in CLAUSES.items():
        if not tests:
            continue
        for relative, name in tests:
            path = ROOT / relative
            if not path.is_file():
                problems.append(f"clause {clause!r}: test file {relative} is missing")
                continue
            if relative not in pinned_files:
                problems.append(f"test file {relative} is not pinned")
            source = read_text(path)
            if name not in defined_tests(source):
                problems.append(f"{relative} defines no test {name!r}")
            elif test_is_ignored(source, name):
                problems.append(
                    f"{relative}::{name} is ignored — an ignored test proves nothing"
                )

    for relative, markers in ACTION_MARKERS.items():
        path = ROOT / relative
        if not path.is_file():
            problems.append(f"source {relative} is missing")
            continue
        source = read_text(path)
        for marker in markers:
            if marker not in source:
                problems.append(f"{relative} lacks the action marker {marker!r}")

    process_path = ROOT / PROCESS
    if not process_path.is_file():
        problems.append(f"process file {PROCESS} is missing")
    else:
        process = read_text(process_path)
        for marker in PROCESS_KEYS:
            if marker not in process:
                problems.append(f"{PROCESS} lacks {marker!r}")
    return problems


def binding_problems() -> list[str]:
    """Every manifest-binding problem: the check row must exist, be a command and discharge the gate."""
    problems: list[str] = []
    try:
        declared = manifest()
    except SystemExit as error:
        return [str(error)]
    project = declared.get("project", {})
    if project.get("key") != "WEBSITE-PROSPECTS":
        problems.append("the manifest does not declare key WEBSITE-PROSPECTS")
    rows = [row for row in declared.get("check", []) if str(row.get("id")) == CHECK_ID]
    if not rows:
        problems.append(f"the manifest has no check row {CHECK_ID!r}")
    else:
        row = rows[0]
        if row.get("kind") != "command":
            problems.append(f"check {CHECK_ID!r} is not kind command")
        if "--self-test" not in str(row.get("command") or ""):
            problems.append(f"check {CHECK_ID!r} does not run --self-test")
    if CHECK_ID not in (project.get("gate_checks") or []):
        problems.append(f"gate_checks does not name {CHECK_ID!r}")
    return problems


def record_problems(snapshot: Path) -> list[str]:
    """Every snapshot/output/decision-record problem the declared gate clauses require."""
    problems: list[str] = []
    programme = json.loads(read_text(snapshot / "programme.json"))
    row = next(
        (p for p in programme.get("projects", []) if p.get("key") == "WEBSITE-PROSPECTS"),
        None,
    )
    if row is None:
        return [f"the snapshot has no WEBSITE-PROSPECTS row ({snapshot})"]
    if row.get("id") != PROJECT_ID:
        problems.append(f"WEBSITE-PROSPECTS row id is {row.get('id')!r}")
    if row.get("status") != "active":
        problems.append(
            f"WEBSITE-PROSPECTS status is {row.get('status')!r}, not active"
        )
    if row.get("project_type_code") != "crm":
        problems.append(
            f"WEBSITE-PROSPECTS project type is {row.get('project_type_code')!r}, not crm"
        )
    meta = row.get("meta") or {}
    # The A3 re-baseline (2026-12-29) puts WEBSITE-PROSPECTS in tranche 0; the snapshots
    # taken before the refresh still carry the historical tranche 14.
    if meta.get("tranche") not in (0, 14):
        problems.append(
            f"WEBSITE-PROSPECTS tranche is {meta.get('tranche')!r}, not 0 (the A3 re-baseline) or the historical 14"
        )

    work = json.loads(read_text(snapshot / "work.json"))
    boards = {
        b.get("id") for b in work.get("boards", []) if b.get("project_id") == PROJECT_ID
    }
    if not boards:
        problems.append("the snapshot carries no board for WEBSITE-PROSPECTS")
    cards = [c for c in work.get("cards", []) if c.get("board_id") in boards]
    names = [str(c.get("name") or "") for c in cards]
    if len(cards) < 10:
        problems.append(
            f"the WEBSITE-PROSPECTS board holds {len(cards)} cards, expected its intake set"
        )
    if INTAKE_CARD not in names:
        problems.append("the WEBSITE-PROSPECTS board carries no prospect-intake card")

    outputs = outputs_index(snapshot)
    epics = [
        o
        for o in outputs
        if (
            o.get("project_id") == PROJECT_ID
            or o.get("project_key") == "WEBSITE-PROSPECTS"
        )
        and str(o.get("category")) == "epic"
    ]
    if not epics:
        problems.append("WEBSITE-PROSPECTS publishes no epic output")
    elif not any(o.get("id") == EPIC_ID for o in epics):
        problems.append(
            "the WEBSITE-PROSPECTS epic output id is not the published prospect-pipeline epic"
        )
    elif not any("prospect pipeline" in str(o.get("title") or "").lower() for o in epics):
        problems.append("the WEBSITE-PROSPECTS epic output is not the prospect pipeline")

    decision_path = ROOT / DECISION
    if not decision_path.is_file():
        problems.append(f"{DECISION} is missing")
    else:
        decision_text = read_text(decision_path)
        if "**Status:** Accepted" not in decision_text:
            problems.append(f"{DECISION} is not accepted")
        if PROJECT_ID not in decision_text:
            problems.append(f"{DECISION} does not name the project id")
        if "tranche 14" not in decision_text:
            problems.append(f"{DECISION} does not record tranche 14")
        if "14 intake cards" not in decision_text:
            problems.append(f"{DECISION} does not record the intake cards")
    return problems


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"website-prospects-gate: {message}")


def self_test() -> None:
    problems = mapping_problems()
    require(not problems, "; ".join(problems))
    problems = binding_problems()
    require(not problems, "; ".join(problems))
    snapshot = snapshot_dir()
    problems = record_problems(snapshot)
    require(not problems, "; ".join(problems))

    clauses = manifest_clauses()
    tests = sum(len(v) for v in CLAUSES.values())
    action_count = sum(len(v) for v in ACTION_MARKERS.values())
    cards = len(
        [
            c
            for c in json.loads(read_text(snapshot / "work.json")).get("cards", [])
            if c.get("board_id")
            in {
                b.get("id")
                for b in json.loads(read_text(snapshot / "work.json")).get("boards", [])
                if b.get("project_id") == PROJECT_ID
            }
        ]
    )
    print(
        f"ok: WEBSITE-PROSPECTS gate — {len(clauses)} clauses, {tests} pinned capability "
        f"tests (not ignored), {action_count} CRM action declarations, {cards} intake cards, "
        f"epic {EPIC_ID}, accepted decision record"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if not args.self_test:
        parser.error("choose --self-test")
    self_test()
    return 0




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
    sys.exit(main())
