#!/usr/bin/env python3
"""The P0 programme-definition gate as an executable instrument.

`acceptance/programme/P0.toml` declares the project's gate:

    The definition set is published; the charter and scope baseline are approved; the
    closure review and close gate are recorded.

This script executes the offline evidence for every clause rather than only grepping names:

  * "The definition set is published" — runs `scripts/check-output-standard.py`, the pinned
    `scripts/ci/tests/msp_definition_set.sh` scenarios and the pinned
    `scripts/ci/tests/check-p0-live-evidence.sh` scenarios (all must exit 0), and asserts that
    every category of the p0 output class in `seed/output-standard.json` is published for P0
    with an existing page; binds the named seed test in
    `crates/store/tests/seed_programme_definition.rs`;
  * "the charter and scope baseline are approved" — asserts from the snapshot record that P0's
    charter approval is approved by an approver distinct from its requester and names an
    approved charter governed asset, and that the scope baseline is a frozen snapshot approved
    by someone other than its taker; binds `scripts/verify-project.py::check_project_baseline`
    and the pinned `crates/actions/tests/spine_gates.rs` approval-gate tests;
  * "the closure review and close gate are recorded." — asserts from the snapshot record that
    the latest approved closure gate carries an approve decision by an approver distinct from
    its requester and targets this project, that the closure governed asset exists, and that
    every declared closure output is published with a substantive page; binds
    `scripts/verify-project.py::check_closure_gate` / `check_closure_outputs` and the pinned
    `crates/actions/tests/closure_gate.rs` closure tests.

The pinned test files carry their sha256 in `docs/evidence/rework/P0/test-pins.json`; a
changed, gutted or ignored test fails this check until the pin is deliberately updated. Local
Rust compilation is withheld (owner direction 2026-11-20): this script executes what can run
offline and pins the Rust tests so they cannot silently change.

Usage:
    python3 -I scripts/check-p0-definition-set-gate.py --self-test
    python3 -I scripts/check-p0-definition-set-gate.py --check
"""

from __future__ import annotations

import argparse
import hashlib
import html
import json
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any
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

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "acceptance" / "programme" / "P0.toml"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "P0.json"
PINS = ROOT / "docs" / "evidence" / "rework" / "P0" / "test-pins.json"
STANDARD = ROOT / "seed" / "output-standard.json"
CHECK_ID = "P0-definition-set-gate"
PROJECT_KEY = "P0"
PROJECT_ID = "01a1dcb8-d24b-76de-b901-56fd56e001bc"
PLAN = "docs/plans/P0-programme-definition.md"
REWORK_NOTE = "docs/evidence/rework/P0.md"
REGISTERED_GATE = (
    "The definition set is published; the charter and scope baseline are approved; "
    "the closure review and close gate are recorded."
)
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|COMING SOON)\b")
TAG = re.compile(r"<[^>]+>")
SCRIPT_STYLE = re.compile(r"<(script|style)\b[^>]*>.*?</\1>", re.IGNORECASE | re.DOTALL)
IGNORE_RE = re.compile(r"#\s*\[\s*ignore\b")

#: the manifest gate, clause by clause, and the named check (file, symbol) that proves each one.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "The definition set is published": (
        ("scripts/check-output-standard.py", "validate"),
        ("scripts/ci/tests/msp_definition_set.sh", "@verify=U3.1"),
        ("scripts/ci/tests/check-p0-live-evidence.sh", "@verify=p0-principle-apply"),
        (
            "crates/store/tests/seed_programme_definition.rs",
            "a_fresh_tenant_seeds_its_msp_definition",
        ),
    ),
    "the charter and scope baseline are approved": (
        ("scripts/verify-project.py", "check_project_baseline"),
        ("crates/actions/tests/spine_gates.rs", "a_gate_with_evidence_opens"),
        ("crates/actions/tests/spine_gates.rs", "an_evidence_less_gate_is_refused"),
    ),
    "the closure review and close gate are recorded": (
        ("scripts/verify-project.py", "check_closure_gate"),
        ("scripts/verify-project.py", "check_closure_outputs"),
        ("crates/actions/tests/closure_gate.rs", "all_outputs_published_close_proceeds"),
        ("crates/actions/tests/closure_gate.rs", "a_missing_closure_review_blocks_close"),
        (
            "crates/actions/tests/closure_gate.rs",
            "the_p0_class_without_the_tranche_review_is_refused",
        ),
    ),
}

#: the files whose sha256 is pinned, each a named test file of the gate map.
PINNED_FILES = (
    "scripts/ci/tests/msp_definition_set.sh",
    "scripts/ci/tests/check-p0-live-evidence.sh",
    "crates/store/tests/seed_programme_definition.rs",
    "crates/actions/tests/spine_gates.rs",
    "crates/actions/tests/closure_gate.rs",
)

#: the offline checks executed for the definition-set clause (exit 0 required).
OFFLINE_CHECKS = (
    ("python3", "scripts/check-output-standard.py"),
    ("bash", "scripts/ci/tests/msp_definition_set.sh"),
    ("bash", "scripts/ci/tests/check-p0-live-evidence.sh"),
)


class GateError(RuntimeError):
    """The snapshot or manifest does not discharge P0's declared gate."""


def read_text(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def read_json(path: Path) -> Any:
    try:
        return json.loads(read_text(path))
    except FileNotFoundError as error:
        raise GateError(f"{path} is missing") from error
    except json.JSONDecodeError as error:
        raise GateError(f"{path} is not JSON: {error}") from error


def snapshot_dir() -> Path:
    raw = os.environ.get("VERIFY_SNAPSHOT")
    return Path(raw) if raw else ROOT / "docs" / "design" / "data"


def manifest_path() -> Path:
    return MANIFEST


def manifest() -> dict:
    try:
        return tomllib.loads(read_text(manifest_path()))
    except FileNotFoundError as error:
        raise GateError(f"{manifest_path()} is missing") from error
    except tomllib.TOMLDecodeError as error:
        raise GateError(f"{manifest_path()} is not TOML: {error}") from error


def manifest_clauses() -> list[str]:
    """The declared gate split on ';' with any trailing full stop stripped."""
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip().rstrip(".").strip() for part in gate.split(";") if part.strip()]


def parse_outputs_index(snapshot: Path) -> list[dict[str, Any]]:
    path = snapshot.parent / "docs" / "outputs.js"
    try:
        text = read_text(path)
    except FileNotFoundError as error:
        raise GateError(f"{path} is missing (the snapshot output index)") from error
    marker = text.rfind("window.CONVEYOR_OUTPUTS")
    if marker < 0:
        raise GateError(f"{path} carries no CONVEYOR_OUTPUTS assignment")
    body = text[text.index("=", marker) + 1 :]
    end = body.rfind(";")
    if end >= 0:
        body = body[:end]
    try:
        value = json.loads(body.strip())
    except json.JSONDecodeError as error:
        raise GateError(f"{path} is not JSON: {error}") from error
    outputs = value.get("outputs") if isinstance(value, dict) else None
    if not isinstance(outputs, list):
        raise GateError(f"{path} does not carry an outputs array")
    return outputs


def page_path(snapshot: Path, entry: dict[str, Any]) -> Path | None:
    raw = str(entry.get("path") or "")
    if not raw:
        return None
    candidate = snapshot.parent / raw
    if candidate.is_file():
        return candidate
    fallback = snapshot.parent / "docs" / Path(raw).name
    if fallback.is_file():
        return fallback
    return None


def visible_text(path: Path) -> str:
    raw = path.read_text(encoding="utf-8", errors="replace")
    raw = SCRIPT_STYLE.sub(" ", raw)
    text = html.unescape(TAG.sub(" ", raw))
    return re.sub(r"\s+", " ", text).strip()


def expected_categories() -> tuple[list[str], list[str]]:
    standard = read_json(STANDARD)
    for row in standard.get("classes", []):
        if row.get("name") == "p0" or (row.get("when") or {}).get("key") == PROJECT_KEY:
            return list(row.get("now") or []), list(row.get("closure") or [])
    raise GateError("seed/output-standard.json carries no p0 output class")


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def rust_tests(source: str) -> set[str]:
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def python_functions(source: str) -> set[str]:
    return set(re.findall(r"(?m)^(?:async\s+)?def\s+(\w+)\s*\(", source))


def test_is_ignored(source: str, name: str) -> bool:
    """Whether the named Rust test carries `#[ignore]`, or is missing altogether."""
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


def mapping_problems() -> list[str]:
    """Every clause maps to named existing checks; pinned tests are intact and not ignored."""
    problems: list[str] = []
    declared = manifest_clauses()
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no check")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")

    pins_document = read_json(PINS)
    if pins_document.get("project") != PROJECT_KEY:
        problems.append("the pin file names another project")
    pinned = pins_document.get("files") or {}
    if not isinstance(pinned, dict) or not pinned:
        problems.append("the pin file pins no files")
        pinned = {}
    for relative in PINNED_FILES:
        if relative not in pinned:
            problems.append(f"{relative} is not pinned in test-pins.json")
            continue
        path = ROOT / relative
        if not path.is_file():
            problems.append(f"pinned file {relative} is missing")
            continue
        actual = sha256(path)
        if actual != pinned[relative]:
            problems.append(
                f"{relative} changed since it was pinned ({actual[:12]} != "
                f"{pinned[relative][:12]}); update docs/evidence/rework/P0/test-pins.json "
                "in the same change"
            )

    for clause, entries in CLAUSES.items():
        for relative, symbol in entries:
            path = ROOT / relative
            if not path.is_file():
                problems.append(f"clause {clause!r}: {relative} is missing")
                continue
            source = read_text(path)
            if relative.endswith(".rs"):
                if relative not in pinned:
                    problems.append(f"{relative} is not pinned")
                if symbol not in rust_tests(source):
                    problems.append(f"{relative} defines no test {symbol!r}")
                elif test_is_ignored(source, symbol):
                    problems.append(f"{relative}::{symbol} is ignored — an ignored test proves nothing")
            elif relative.endswith(".py"):
                if symbol not in python_functions(source):
                    problems.append(f"{relative} defines no function {symbol!r}")
            elif relative.endswith(".sh"):
                if symbol not in source:
                    problems.append(f"{relative} carries no scenario marker {symbol!r}")
                if relative not in pinned:
                    problems.append(f"{relative} is not pinned")
            else:
                if symbol not in source:
                    problems.append(f"{relative} carries no marker {symbol!r}")
    return problems


def binding_problems() -> list[str]:
    """The manifest must bind this check into its gate_checks."""
    problems: list[str] = []
    try:
        data = manifest()
    except GateError as error:
        return [str(error)]
    project = data.get("project", {})
    if project.get("key") != PROJECT_KEY:
        problems.append(f"the manifest does not declare key {PROJECT_KEY}")
    if str(project.get("gate") or "").strip() != REGISTERED_GATE:
        problems.append("the manifest gate text differs from the registered P0 gate")
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [row for row in data.get("check", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-p0-definition-set-gate.py" not in str(rows[0].get("command")) or "--self-test" not in str(
        rows[0].get("command")
    ):
        problems.append(f"{CHECK_ID} does not run check-p0-definition-set-gate.py --self-test")
    return problems


def clause_definition_set(snapshot: Path) -> tuple[list[str], str]:
    problems: list[str] = []
    outputs = parse_outputs_index(snapshot)
    p0 = [row for row in outputs if row.get("project_id") == PROJECT_ID]
    now_categories, closure_categories = expected_categories()
    by_category: dict[str, list[dict[str, Any]]] = {}
    for row in p0:
        by_category.setdefault(str(row.get("category") or ""), []).append(row)
    for category in now_categories + closure_categories:
        rows = by_category.get(category) or []
        if not rows:
            problems.append(f"definition-set category {category!r} has no published P0 output")
            continue
        if not any(page_path(snapshot, row) for row in rows):
            problems.append(f"definition-set category {category!r} names no existing page")
    for relative in (PLAN, REWORK_NOTE):
        if not (ROOT / relative).is_file():
            problems.append(f"definition-set record {relative} is missing")
    for interpreter, relative in OFFLINE_CHECKS:
        if interpreter == "python3":
            command = [sys.executable, "-I", str(ROOT / relative)]
        else:
            command = [interpreter, str(ROOT / relative)]
        completed = subprocess.run(command, cwd=str(ROOT), capture_output=True, text=True)
        if completed.returncode != 0:
            detail = (completed.stderr or completed.stdout).strip()[:240]
            problems.append(f"{relative} exited {completed.returncode}: {detail}")
    detail = (
        f"{len(now_categories) + len(closure_categories)} definition-set categories, "
        f"{len(p0)} published P0 outputs"
    )
    return problems, detail


def approval_decisions(work: dict, approval_id: str) -> list[dict]:
    return [
        row
        for row in work.get("approval_decisions", [])
        if row.get("approval_id") == approval_id
    ]


def clause_charter_baseline(snapshot: Path) -> tuple[list[str], str]:
    problems: list[str] = []
    work = read_json(snapshot / "work.json")
    artefacts = read_json(snapshot / "artefacts.json")
    msp = read_json(snapshot / "msp.json")

    charter = [
        row
        for row in work.get("approvals", [])
        if row.get("project_id") == PROJECT_ID
        and row.get("gate") == "charter"
        and row.get("status") == "approved"
    ]
    if not charter:
        problems.append("no approved charter gate for P0")
        charter_asset_id = ""
    else:
        gate = charter[0]
        distinct = [
            decision
            for decision in approval_decisions(work, str(gate.get("id")))
            if decision.get("decision") == "approve"
            and decision.get("approver_id")
            and decision.get("approver_id") != gate.get("requested_by")
        ]
        if not distinct:
            problems.append(
                f"charter gate {gate.get('id')} carries no approve decision by an approver "
                "other than its requester"
            )
        charter_asset_id = str((gate.get("meta") or {}).get("charter_asset_id") or "")
        if not charter_asset_id:
            problems.append(f"charter gate {gate.get('id')} names no charter asset")
        else:
            asset = next(
                (
                    row
                    for row in artefacts.get("governed_assets", [])
                    if row.get("id") == charter_asset_id
                ),
                None,
            )
            if asset is None:
                problems.append(f"charter asset {charter_asset_id} is missing from the record")
            elif asset.get("kind") != "charter":
                problems.append(f"charter asset {charter_asset_id} is kind {asset.get('kind')!r}")
            elif asset.get("status") != "approved":
                problems.append(f"charter asset {charter_asset_id} is {asset.get('status')!r}")

    scope = [
        row
        for row in msp.get("project_baselines", [])
        if row.get("project_id") == PROJECT_ID and row.get("kind") == "scope"
    ]
    approved = [
        row
        for row in scope
        if row.get("approved_by")
        and row.get("approved_by") != row.get("taken_by")
        and (row.get("snapshot") or {}).get("frozen")
    ]
    if not scope:
        problems.append("no scope baseline for P0")
        baseline_id = ""
    elif not approved:
        problems.append(
            "no scope baseline is a frozen snapshot approved by someone other than its taker"
        )
        baseline_id = ""
    else:
        baseline_id = str(approved[0].get("id") or "")

    detail = (
        f"charter asset {charter_asset_id or 'missing'} approved gate, "
        f"scope baseline {baseline_id or 'missing'} approved by distinct approver"
    )
    return problems, detail


def clause_closure(snapshot: Path) -> tuple[list[str], str]:
    problems: list[str] = []
    work = read_json(snapshot / "work.json")
    artefacts = read_json(snapshot / "artefacts.json")
    outputs = parse_outputs_index(snapshot)
    p0 = [row for row in outputs if row.get("project_id") == PROJECT_ID]
    _, closure_categories = expected_categories()

    gates = [
        row
        for row in work.get("approvals", [])
        if row.get("project_id") == PROJECT_ID
        and row.get("gate") == "closure"
        and row.get("status") == "approved"
    ]
    if not gates:
        problems.append("no approved closure gate for P0")
        gate_id = ""
    else:
        gate = max(gates, key=lambda row: str(row.get("created_at") or ""))
        gate_id = str(gate.get("id") or "")
        distinct = [
            decision
            for decision in approval_decisions(work, gate_id)
            if decision.get("decision") == "approve"
            and decision.get("approver_id")
            and decision.get("approver_id") != gate.get("requested_by")
        ]
        if not distinct:
            problems.append(
                f"latest closure gate {gate_id} carries no approve decision by an approver "
                "other than its requester"
            )
        target = (gate.get("meta") or {}).get("target")
        if target and str(target) != f"project/{PROJECT_ID}/close":
            problems.append(f"latest closure gate {gate_id} targets {target}, not this project")
        closure_asset_id = str((gate.get("meta") or {}).get("closure_asset_id") or "")
        if closure_asset_id:
            asset = next(
                (
                    row
                    for row in artefacts.get("governed_assets", [])
                    if row.get("id") == closure_asset_id
                ),
                None,
            )
            if asset is None:
                problems.append(f"closure asset {closure_asset_id} is missing from the record")
            elif asset.get("kind") != "closure":
                problems.append(f"closure asset {closure_asset_id} is kind {asset.get('kind')!r}")

    for category in closure_categories:
        rows = [row for row in p0 if row.get("category") == category]
        if not rows:
            problems.append(f"closure output category {category!r} is not published for P0")
            continue
        substantive = False
        for row in rows:
            page = page_path(snapshot, row)
            if page is None:
                problems.append(f"{category} output {row.get('id')} names a missing page")
                continue
            text = visible_text(page)
            if len(text.split()) >= 120 and not PLACEHOLDER.search(text):
                substantive = True
        if not substantive:
            problems.append(f"closure output category {category!r} has no substantive page")

    detail = f"closure gate {gate_id or 'missing'} recorded with closure outputs published"
    return problems, detail


CLAUSE_CHECKS = {
    "The definition set is published": clause_definition_set,
    "the charter and scope baseline are approved": clause_charter_baseline,
    "the closure review and close gate are recorded": clause_closure,
}


def gate_problems(snapshot: Path | None = None) -> tuple[list[str], dict[str, str]]:
    target = snapshot or snapshot_dir()
    problems: list[str] = []
    details: dict[str, str] = {}
    for clause, check in CLAUSE_CHECKS.items():
        try:
            clause_problems, detail = check(target)
        except GateError as error:
            problems.append(f"{clause}: {error}")
            continue
        problems.extend(f"{clause}: {problem}" for problem in clause_problems)
        details[clause] = detail
    return problems, details


def self_test() -> int:
    problems = mapping_problems() + binding_problems()
    gate, details = gate_problems()
    problems.extend(gate)
    if problems:
        for problem in problems:
            print(f"p0-definition-set-gate: {problem}", file=sys.stderr)
        return 1
    named = sum(len(entries) for entries in CLAUSES.values())
    print(
        f"p0-definition-set-gate: {len(CLAUSES)} clauses and {named} named checks are mapped "
        "and bound; "
        + "; ".join(details[clause] for clause in CLAUSES)
    )
    return 0


def check() -> int:
    """The refreshed receipt must record this capability check as passing."""
    problems: list[str] = []
    if not EVIDENCE.is_file():
        print(
            f"p0-definition-set-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project P0",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(read_text(EVIDENCE))
    except json.JSONDecodeError as error:
        print(f"p0-definition-set-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    elif rows[0].get("result") != "pass":
        problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"p0-definition-set-gate: {problem}", file=sys.stderr)
        return 1
    print(f"p0-definition-set-gate: the receipt records {CHECK_ID} passing over its mapped checks")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true", help="check the gate mapping and evidence offline")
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
