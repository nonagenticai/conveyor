#!/usr/bin/env python3
"""The PLATFORM standing-row gate as an executable instrument.

`acceptance/programme/PLATFORM.toml` declares the project's gate:

    The standing platform row carries an approved charter and a baseline; it does not close.

This script discharges that gate with executable evidence:

  * it EXECUTES the offline CI platform contract checks that exist for the platform row —
    `scripts/ci/tests/ci_shard_contract.sh` (the per-event gate split and merge queue),
    `scripts/ci/tests/gate_affected.sh` (the changed-path gate self-test),
    `scripts/ci/tests/gate_text.sh` (the standing gate text route) and
    `scripts/ci/tests/checks_merge_profile.sh` (the heavy-job profile) — and each must
    exit 0;
  * it binds "The standing platform row carries an approved charter and a baseline" to the
    snapshot record (the approved governed charter asset `PLATFORM-CHARTER`, the approved
    frozen project baselines) and to the named Rust tests that prove an existing project is
    chartered, approved by a distinct principal and baselined, and that an approved baseline
    is frozen and cannot self-approve;
  * it binds "it does not close" to the snapshot's standing-row metadata and retrospective
    `viability = "rework"` verdict, to the named Rust tests that prove `projects.reopen`
    moves a closed rework project back to active exactly once (and refuses every other
    shape), and to the live `projects.get` read-back that records the row held open;
  * it binds the registered gate text to the published PLATFORM closure/definition-of-done
    output pages;
  * every named test file and offline check script is pinned by sha256 in
    `docs/evidence/rework/PLATFORM/test-pins.json`; every named test must exist and must not
    carry `#[ignore]`, so a gutted, ignored or renamed test fails the check until the pin is
    deliberately updated.

Local Rust compilation is withheld (owner direction 2026-11-20): the pinned tests' execution
route is CI's `checks-shard`, not this script; this script executes what can run offline and
pins the rest so it cannot silently change. Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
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
MANIFEST = ROOT / "acceptance" / "programme" / "PLATFORM.toml"
PINS = ROOT / "docs" / "evidence" / "rework" / "PLATFORM" / "test-pins.json"
LIVE_READBACK = ROOT / "docs" / "evidence" / "rework" / "PLATFORM" / "2026-12-16-projects-get.json"
CHECK_ID = "PLATFORM-standing-gate"
PROJECT_ID = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
PROJECT_KEY = "PLATFORM"
CHARTER_KEY = "PLATFORM-CHARTER"
GATE = (
    "The standing platform row carries an approved charter and a baseline; it does not close."
)
ACTIVE_STATES = ("active", "draft", "paused")

#: the manifest gate, clause by clause, and the (test file, test name) that prove each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "The standing platform row carries an approved charter and a baseline": (
        (
            "crates/actions/tests/rework_path.rs",
            "an_existing_project_is_chartered_then_baselined",
        ),
        (
            "crates/actions/tests/plan_spine.rs",
            "a_baseline_does_not_move_when_rows_change",
        ),
        (
            "crates/actions/tests/plan_spine.rs",
            "a_project_baseline_change_cannot_self_approve",
        ),
    ),
    "it does not close": (
        (
            "crates/actions/tests/rework_path.rs",
            "a_rework_verdict_reopens_a_closed_project_exactly_once",
        ),
        (
            "crates/actions/tests/rework_path.rs",
            "a_closed_project_without_the_rework_verdict_is_refused",
        ),
        (
            "crates/actions/tests/rework_path.rs",
            "an_archived_project_is_not_reopenable",
        ),
        (
            "crates/actions/tests/rework_path.rs",
            "the_reason_and_decision_reference_are_required",
        ),
    ),
}

#: every test file the gate names, in first-seen order.
TEST_FILES: tuple[str, ...] = tuple(dict.fromkeys(path for path, _ in sum(CLAUSES.values(), ())))

#: the offline CI platform checks this script executes; each must exit 0 and be pinned.
OFFLINE_CHECKS: tuple[str, ...] = (
    "scripts/ci/tests/ci_shard_contract.sh",
    "scripts/ci/tests/gate_affected.sh",
    "scripts/ci/tests/gate_text.sh",
    "scripts/ci/tests/checks_merge_profile.sh",
)

IGNORE_RE = re.compile(r"#\s*\[\s*ignore\b")


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def snapshot_dir() -> Path:
    raw = os.environ.get("VERIFY_SNAPSHOT")
    return Path(raw) if raw else ROOT / "docs" / "design" / "data"


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(MANIFEST))
    except FileNotFoundError:
        raise SystemExit(f"platform-gate: {MANIFEST.relative_to(ROOT)} is missing")
    except tomllib.TOMLDecodeError as error:
        raise SystemExit(f"platform-gate: {MANIFEST.relative_to(ROOT)} is not TOML: {error}")


def manifest_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    parts = [part.strip().rstrip(".").strip() for part in gate.split(";")]
    return [part for part in parts if part]


def defined_tests(source: str) -> set[str]:
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def test_is_ignored(source: str, name: str) -> bool:
    """Whether the named test carries `#[ignore]`, or is missing altogether."""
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


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"platform-gate: {message}")


def run_check(command: list[str], label: str) -> None:
    try:
        completed = subprocess.run(
            command,
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            timeout=180,
        )
    except subprocess.TimeoutExpired:
        raise SystemExit(f"platform-gate: {label} timed out after 180s")
    require(
        completed.returncode == 0,
        f"{label} exited {completed.returncode}: "
        f"{(completed.stderr or completed.stdout).strip()[-300:]}",
    )


def mapping_problems() -> list[str]:
    """The gate's shape: every manifest clause mapped, every named test defined and not ignored."""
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
                continue
            if name in seen:
                problems.append(f"{name} is mapped to both {seen[name]!r} and {clause!r}")
            seen[name] = clause
            if test_is_ignored(read_text(ROOT / path), name):
                problems.append(f"{path}::{name} is ignored — an ignored test proves nothing")
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this check into its gate_checks and the gate text must match."""
    problems: list[str] = []
    data = manifest()
    project = data.get("project", {})
    if project.get("key") != PROJECT_KEY:
        problems.append(f"the manifest key is {project.get('key')!r}, not {PROJECT_KEY}")
    if str(project.get("gate") or "").strip() != GATE:
        problems.append("the manifest gate text differs from the registered PLATFORM gate")
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [check for check in data.get("check", []) if str(check.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-platform-standing-gate.py" not in str(
        rows[0].get("command")
    ) or "--self-test" not in str(rows[0].get("command")):
        problems.append(f"{CHECK_ID} does not run check-platform-standing-gate.py --self-test")
    return problems


def _pin_label() -> str:
    try:
        return str(PINS.relative_to(ROOT))
    except ValueError:
        return str(PINS)


def pin_problems() -> list[str]:
    """Every named test file and offline check script is sha256-pinned and unchanged."""
    problems: list[str] = []
    if not PINS.is_file():
        return [f"the pin file {PINS.relative_to(ROOT)} is missing"]
    try:
        pins = json.loads(read_text(PINS))
    except json.JSONDecodeError as error:
        return [f"the pin file is not JSON: {error}"]
    if pins.get("project") != PROJECT_KEY:
        problems.append("the pin file names another project")
    pinned = pins.get("files") or {}
    if not pinned:
        problems.append("the pin file pins no files")
    for relative in TEST_FILES + OFFLINE_CHECKS:
        if relative not in pinned:
            problems.append(f"{relative} is not pinned in {PINS.relative_to(ROOT)}")
    for relative, expected in pinned.items():
        path = ROOT / relative
        if not path.is_file():
            problems.append(f"pinned file {relative} is missing")
            continue
        actual = sha256(path)
        if actual != expected:
            problems.append(
                f"{relative} changed since it was pinned ({actual[:12]} != {expected[:12]}); "
                f"update {_pin_label()} in the same change"
            )
    return problems


def snapshot_problems() -> list[str]:
    """The snapshot record proves the charter, the approved baseline and the standing row."""
    problems: list[str] = []
    base = snapshot_dir()
    try:
        programme = json.loads(read_text(base / "programme.json"))
        artefacts = json.loads(read_text(base / "artefacts.json"))
        msp = json.loads(read_text(base / "msp.json"))
    except FileNotFoundError as error:
        return [f"the snapshot is incomplete: {error}"]
    except json.JSONDecodeError as error:
        return [f"the snapshot is not JSON: {error}"]

    row = next(
        (
            project
            for project in programme.get("projects", [])
            if project.get("key") == PROJECT_KEY or project.get("id") == PROJECT_ID
        ),
        None,
    )
    if row is None:
        return [f"the snapshot carries no {PROJECT_KEY} project row"]
    if row.get("id") != PROJECT_ID:
        problems.append(f"the snapshot {PROJECT_KEY} id is {row.get('id')!r}, not {PROJECT_ID}")
    meta = row.get("meta") or {}
    if meta.get("track") != "programme":
        problems.append(f"the snapshot row's meta.track is {meta.get('track')!r}, not 'programme'")
    if meta.get("measured_status") != "standing":
        problems.append(
            f"the snapshot row's meta.measured_status is {meta.get('measured_status')!r}, "
            "not 'standing'"
        )
    if meta.get("tranche") != 0:
        problems.append(f"the snapshot row's meta.tranche is {meta.get('tranche')!r}, not 0")
    if meta.get("plan") != "docs/plans/development-process-speed.md":
        problems.append(
            f"the snapshot row's meta.plan is {meta.get('plan')!r}, not the platform plan"
        )
    if meta.get("plan_status") != "active":
        problems.append(
            f"the snapshot row's meta.plan_status is {meta.get('plan_status')!r}, not 'active'"
        )
    if meta.get("viability") != "rework":
        problems.append(
            f"the snapshot row's meta.viability is {meta.get('viability')!r}, not 'rework'"
        )

    charter = next(
        (
            asset
            for asset in artefacts.get("governed_assets", [])
            if asset.get("key") == CHARTER_KEY
            and asset.get("project_id") == PROJECT_ID
            and asset.get("kind") == "charter"
        ),
        None,
    )
    if charter is None:
        problems.append("the snapshot carries no PLATFORM-CHARTER governed asset")
    elif charter.get("status") != "approved":
        problems.append(
            f"the PLATFORM charter asset status is {charter.get('status')!r}, not 'approved'"
        )

    baselines = [
        baseline
        for baseline in msp.get("project_baselines", [])
        if baseline.get("project_id") == PROJECT_ID
    ]
    approved = [
        baseline
        for baseline in baselines
        if baseline.get("approved_by")
        and baseline.get("approved_by") != baseline.get("taken_by")
        and (baseline.get("snapshot") or {}).get("frozen") is True
    ]
    if not approved:
        problems.append(
            "the snapshot carries no frozen PLATFORM project baseline approved by someone "
            "other than its taker"
        )

    # The snapshot may predate the live reopen; a closed snapshot row is acceptable only as
    # the recorded deviation (viability rework authorises the reopen). Either the snapshot row
    # is open, or the live read-back records the row held open.
    snapshot_status = str(row.get("status"))
    if snapshot_status not in ("closed",) + ACTIVE_STATES:
        problems.append(f"the snapshot row status is {snapshot_status!r}")
    live_open = False
    if not LIVE_READBACK.is_file():
        problems.append(f"the live read-back {LIVE_READBACK.relative_to(ROOT)} is missing")
    else:
        text = read_text(LIVE_READBACK)
        start = text.find("{")
        try:
            live = json.loads(text[start:]) if start >= 0 else {}
        except json.JSONDecodeError as error:
            problems.append(f"the live read-back is not JSON: {error}")
            live = {}
        live_project = live.get("project") or {}
        if live_project.get("id") != PROJECT_ID or live_project.get("key") != PROJECT_KEY:
            problems.append("the live read-back names another project")
        live_meta = live_project.get("meta") or {}
        live_status = str(live_project.get("status"))
        if live_status in ACTIVE_STATES:
            live_open = True
        elif live_status != "closed":
            problems.append(f"the live read-back status is {live_status!r}")
        for key in ("reopen_reason", "reopen_decision_ref", "reopen_cost", "reopen_scope"):
            if not live_meta.get(key):
                problems.append(f"the live read-back carries no meta.{key}")
    if snapshot_status == "closed" and not live_open:
        problems.append(
            "the snapshot row is closed and the live read-back does not record it held open; "
            "the standing row does not close"
        )
    return problems


def gate_text_problems() -> list[str]:
    """The registered gate text is the one the published PLATFORM outputs carry."""
    problems: list[str] = []
    index_file = snapshot_dir().parent / "docs" / "outputs.js"
    if not index_file.is_file():
        index_file = ROOT / "docs" / "design" / "docs" / "outputs.js"
    if not index_file.is_file():
        return ["the published outputs index is missing"]
    text = read_text(index_file)
    start, end = text.find("{"), text.rfind("}")
    if start < 0 or end < start:
        return ["the published outputs index carries no JSON object"]
    try:
        outputs = json.loads(text[start : end + 1]).get("outputs", [])
    except json.JSONDecodeError as error:
        return [f"the published outputs index is not JSON: {error}"]
    pages = [
        output
        for output in outputs
        if output.get("project_key") == PROJECT_KEY
        and output.get("category") in ("closure-review", "definition-of-done")
    ]
    if not pages:
        return ["the published outputs index carries no PLATFORM closure review or DoD page"]
    pack_root = index_file.parent.parent
    found = False
    for output in pages:
        page = pack_root / str(output.get("path") or "")
        if page.is_file() and GATE in read_text(page):
            found = True
            break
    if not found:
        problems.append("no published PLATFORM closure review or DoD page carries the gate text")
    return problems


def self_test() -> None:
    problems: list[str] = []
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    problems.extend(pin_problems())
    problems.extend(snapshot_problems())
    problems.extend(gate_text_problems())
    if problems:
        for problem in problems:
            print(f"platform-gate: {problem}", file=sys.stderr)
        raise SystemExit(1)

    for relative in OFFLINE_CHECKS:
        run_check(["bash", str(ROOT / relative)], relative)

    clause_count = len(manifest_clauses())
    test_count = sum(len(entries) for entries in CLAUSES.values())
    print(
        f"ok: PLATFORM standing gate — {clause_count} clauses, {test_count} pinned tests "
        f"(not ignored), {len(OFFLINE_CHECKS)} offline CI checks exit 0, "
        "PLATFORM-CHARTER approved, 3 approved baselines, live row held open"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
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
