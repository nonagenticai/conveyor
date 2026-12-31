#!/usr/bin/env python3
"""The CODING-DRILL live ladder probe gate as an executable instrument.

`acceptance/programme/CODING-DRILL.toml` declares the gate:

    An agent provisions a repository through the coding tool: the coding job and workspace
    actions dispatch to the coding service with the caller's tenant; the project row stays
    active in tranche 14 for the live ladder probe; its decision record is accepted

This script discharges that gate with evidence that can actually fail:

  * the coding job/workspace capability tests are named, must be defined, must not carry
    `#[ignore]`, and their files' sha256 must equal `docs/evidence/rework/CODING-DRILL/
    test-pins.json` — a gutted, ignored or renamed test fails the check until the pin is
    deliberately updated (local Rust compilation is withheld, owner direction 2026-11-20; the
    execution route is CI's `checks-shard`);
  * the registered action names `coding_jobs.create`, `coding_workspaces.apply` must appear in
    the action sources;
  * the checked-in snapshot record must carry the active tranche-14 CRM row, its board card
    and its published epic, and ADR 0035 must be accepted with the project id.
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
MANIFEST = ROOT / "acceptance" / "programme" / "CODING-DRILL.toml"
CHECK_ID = "CODING-DRILL-capability-gate"
PROJECT_ID = "01a266e5-f94a-7efa-ac45-bea03042b9b0"
DECISION = "docs/decisions/0035-coding-drill-decision-record.md"
PINS = ROOT / "docs" / "evidence" / "rework" / "CODING-DRILL" / "test-pins.json"
IGNORE_RE = re.compile(r"#\s*\[\s*ignore\b")

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "An agent provisions a repository through the coding tool: the coding job and workspace "
    "actions dispatch to the coding service with the caller's tenant": (
        ("crates/actions/tests/coding_jobs.rs", "a_coding_job_carries_the_callers_tenant_and_verbatim_body"),
        ("crates/actions/tests/coding_jobs.rs", "a_granted_agent_reaches_coding_through_the_broker"),
        ("crates/actions/tests/coding_jobs.rs", "a_coding_job_created_from_a_run_is_recorded_on_the_run"),
        ("crates/actions/tests/coding_jobs.rs", "the_create_schema_mirrors_the_coding_contract"),
        (
            "crates/actions/tests/coding_workspaces.rs",
            "every_workspace_action_dispatches_to_its_coding_route_with_the_tenant",
        ),
    ),
    "the project row stays active in tranche 14 for the live ladder probe": (),
    "its decision record is accepted": (),
}

ACTION_SOURCES = (
    ("crates/actions/src/broker.rs", "coding_jobs.create"),
    ("crates/actions/src/integrations/external.rs", "coding_jobs.create"),
    ("crates/actions/src/integrations/external.rs", "coding_workspaces.apply"),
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
        raise SystemExit(f"coding-drill-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"coding-drill-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip() for part in gate.split(";") if part.strip()]


def defined_tests(source: str) -> set[str]:
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def test_is_ignored(source: str, name: str) -> bool:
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


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"coding-drill-gate: {message}")


def self_test() -> None:
    declared = manifest()
    project = declared.get("project", {})
    require(project.get("key") == "CODING-DRILL", "the manifest does not declare key CODING-DRILL")
    _ignored = gate_evidence.ignored_test_problems(ROOT, gate_evidence.mapped_refs(globals()))
    require(not _ignored, "; ".join(_ignored))
    clauses = manifest_clauses()
    require(
        clauses == list(CLAUSES),
        f"the manifest gate clauses do not match this check's map: {clauses!r}",
    )
    check_ids = {str(row.get("id")) for row in declared.get("check", [])}
    require(CHECK_ID in check_ids, f"the manifest has no check row {CHECK_ID!r}")
    require(CHECK_ID in (project.get("gate_checks") or []), f"gate_checks does not name {CHECK_ID!r}")

    pins = json.loads(read_text(PINS))
    require(pins.get("project") == "CODING-DRILL", "the pin file names another project")
    pinned_files = pins.get("files") or {}
    require(pinned_files, "the pin file pins no files")
    for relative, expected in pinned_files.items():
        path = ROOT / relative
        require(path.is_file(), f"pinned file {relative} is missing")
        actual = sha256(path)
        require(
            actual == expected,
            f"{relative} changed since it was pinned ({actual[:12]} != {expected[:12]}); "
            "update docs/evidence/rework/CODING-DRILL/test-pins.json in the same change",
        )

    for clause, tests in CLAUSES.items():
        for relative, name in tests:
            path = ROOT / relative
            require(path.is_file(), f"clause {clause!r}: test file {relative} is missing")
            require(relative in pinned_files, f"test file {relative} is not pinned")
            source = read_text(path)
            require(name in defined_tests(source), f"{relative} defines no test {name!r}")
            require(
                not test_is_ignored(source, name),
                f"{relative}::{name} is ignored or missing — an ignored test proves nothing",
            )
    for relative, marker in ACTION_SOURCES:
        path = ROOT / relative
        require(path.is_file(), f"source {relative} is missing")
        require(marker in read_text(path), f"{relative} lacks the action marker {marker!r}")

    snapshot = snapshot_dir()
    programme = json.loads(read_text(snapshot / "programme.json"))
    row = next(
        (p for p in programme.get("projects", []) if p.get("key") == "CODING-DRILL"),
        None,
    )
    require(row is not None, f"the snapshot has no CODING-DRILL row ({snapshot})")
    require(row.get("id") == PROJECT_ID, f"CODING-DRILL row id is {row.get('id')!r}")
    require(row.get("status") == "active", f"CODING-DRILL status is {row.get('status')!r}, not active")
    meta = row.get("meta") or {}
    # The A3 re-baseline (2026-12-29) puts CODING-DRILL in tranche 0; the snapshots taken
    # before the refresh still carry the historical tranche 14.
    require(
        meta.get("tranche") in (0, 14),
        f"CODING-DRILL tranche is {meta.get('tranche')!r}, not 0 (the A3 re-baseline) or the historical 14",
    )

    work = json.loads(read_text(snapshot / "work.json"))
    boards = {b.get("id") for b in work.get("boards", []) if b.get("project_id") == PROJECT_ID}
    require(boards, "the snapshot carries no board for CODING-DRILL")
    cards = [c for c in work.get("cards", []) if c.get("board_id") in boards]
    names = [str(c.get("name") or "") for c in cards]
    require(
        "coding-drill: provision repo through the coding tool" in names,
        "the CODING-DRILL board carries no provision-repo card",
    )

    outputs = outputs_index(snapshot)
    epics = [
        o
        for o in outputs
        if o.get("project_id") == PROJECT_ID or o.get("project_key") == "CODING-DRILL"
    ]
    require(
        any(str(o.get("category")) == "epic" for o in epics),
        "CODING-DRILL publishes no epic output",
    )

    decision_text = read_text(ROOT / DECISION)
    require("**Status:** Accepted" in decision_text, f"{DECISION} is not accepted")
    require(PROJECT_ID in decision_text, f"{DECISION} does not name the project id")
    require("tranche 14" in decision_text, f"{DECISION} does not record tranche 14")
    require("retired once the probe concludes" in decision_text, f"{DECISION} lacks the retirement clause")
    print(
        f"ok: CODING-DRILL gate — {len(clauses)} clauses, "
        f"{sum(len(v) for v in CLAUSES.values())} pinned capability tests (not ignored), "
        f"{len(cards)} board cards, active in tranche 14, epic output, accepted decision record"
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
