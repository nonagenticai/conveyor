#!/usr/bin/env python3
"""Executable acceptance for S00's declared gate.

The declared gate in `acceptance/programme/S00.toml` is:

    The A–D artefacts, the closure review and the declared outputs exist; the project
    re-closes through the one gate.

This check proves all clauses of that gate from the snapshot record (``VERIFY_SNAPSHOT``,
``--snapshot`` or ``docs/design/data``) and the signed parity contract:

1. The A–D artefacts exist: the snapshot carries at least one approved architecture artefact
   for each of phases A, B, C and D for the project, and the project's tracked model-artefact
   pack under `docs/architecture/s00/` names existing, parseable files.
2. The closure review exists: the project publishes at least one `closure-review` output whose
   page exists and carries substantive text (not a thin placeholder).
3. The declared outputs exist: every category in the project's `meta.expected_outputs` has at
   least one published output, and every output entry names an existing page.
4. The project re-closes through the one gate: the project row is `closed`, its latest approved
   `closure` gate targets `project/<id>/close`, and that gate carries an approve decision by an
   approver distinct from its requester.
5. The parity contract itself validates: `scripts/check-parity.py` exits 0 over the signed
   `parity/parity.yaml` and its native acceptance map.

The gate clauses are bound to named executable checks in `CLAUSES`; `--self-test` proves the
mapping and binding and exercises one positive fixture plus refusal fixtures for every clause.

Usage:
    python3 scripts/check-s00-parity-gate.py
    python3 scripts/check-s00-parity-gate.py --snapshot /tmp/snap/data
    python3 scripts/check-s00-parity-gate.py --self-test
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime, timezone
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
MANIFEST = ROOT / "acceptance" / "programme" / "S00.toml"
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
ARCHIVE_PACK = ROOT / "docs" / "architecture" / "s00"
CHECK_ID = "S00-parity-gate"
PROJECT_KEY = "S00"
PROJECT_ID = "01a1d039-0d26-7573-9b0c-e0f60af92003"
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE)
TAG = re.compile(r"<[^>]+>")
SCRIPT_STYLE = re.compile(r"<(script|style)\b[^>]*>.*?</\1>", re.IGNORECASE | re.DOTALL)

#: the manifest gate, clause by clause, bound to the named executable checks that prove it.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "The A–D artefacts, the closure review and the declared outputs exist": (
        ("scripts/check-parity.py", "validate"),
        ("scripts/check-parity.py", "main"),
        ("scripts/verify-project.py", "check_closure_outputs"),
        ("scripts/verify-project.py", "check_artefact_standard"),
    ),
    "the project re-closes through the one gate": (
        ("scripts/verify-project.py", "check_project"),
        ("scripts/verify-project.py", "check_closure_gate"),
        ("scripts/verify-project.py", "gate_problem"),
    ),
}


class Refusal(RuntimeError):
    """The snapshot does not discharge S00's declared gate."""


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise Refusal(f"{path} is missing") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path} is not JSON: {error}") from error


def parse_outputs_index(path: Path) -> list[dict[str, Any]]:
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError as error:
        raise Refusal(f"{path} is missing (the snapshot output index)") from error
    marker = text.rfind("window.CONVEYOR_OUTPUTS")
    start = text.find("{", marker if marker >= 0 else 0)
    end = text.rfind("}")
    if marker < 0 or start < 0 or end < start:
        raise Refusal(f"{path} carries no CONVEYOR_OUTPUTS assignment")
    try:
        value = json.loads(text[start : end + 1])
    except json.JSONDecodeError as error:
        raise Refusal(f"{path} is not JSON: {error}") from error
    outputs = value.get("outputs") if isinstance(value, dict) else None
    if not isinstance(outputs, list):
        raise Refusal(f"{path} does not carry an outputs array")
    return outputs


def page_path(snapshot: Path, entry: dict[str, Any]) -> Path:
    raw = str(entry.get("path") or "")
    if not raw:
        raise Refusal(f"output {entry.get('id')} carries no path")
    candidate = snapshot.parent / raw
    if candidate.is_file():
        return candidate
    fallback = snapshot.parent / "docs" / Path(raw).name
    if fallback.is_file():
        return fallback
    raise Refusal(f"output {entry.get('id')} names a missing page: {raw}")


def visible_text(path: Path) -> str:
    raw = path.read_text(encoding="utf-8", errors="replace")
    raw = SCRIPT_STYLE.sub(" ", raw)
    text = html.unescape(TAG.sub(" ", raw))
    return re.sub(r"\s+", " ", text).strip()


def timestamp(value: Any) -> datetime:
    try:
        parsed = datetime.fromisoformat(str(value).replace("Z", "+00:00"))
    except (TypeError, ValueError):
        return datetime.min.replace(tzinfo=timezone.utc)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=timezone.utc)
    return parsed


def manifest() -> dict:
    try:
        return tomllib.loads(MANIFEST.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise Refusal(f"{MANIFEST.relative_to(ROOT)} is missing") from error
    except tomllib.TOMLDecodeError as error:
        raise Refusal(f"{MANIFEST.relative_to(ROOT)} is not TOML: {error}") from error


def gate_clauses() -> list[str]:
    gate = str(manifest().get("project", {}).get("gate") or "").strip()
    return [part.strip().rstrip(".").strip() for part in gate.split(";") if part.strip()]


def defined_symbols(source: str) -> set[str]:
    return set(re.findall(r"(?m)^def (\w+)\(", source))


def mapping_problems() -> list[str]:
    problems: list[str] = []
    declared = gate_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} is bound to no executable check")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    for clause, bindings in CLAUSES.items():
        if not bindings:
            problems.append(f"clause {clause!r} names no executable check")
        for path, symbol in bindings:
            file_path = ROOT / path
            if not file_path.is_file():
                problems.append(f"{path} is missing (bound to {clause!r})")
                continue
            if symbol not in defined_symbols(file_path.read_text(encoding="utf-8")):
                problems.append(f"{symbol} is not defined in {path}")
    return problems


def binding_problems() -> list[str]:
    problems: list[str] = []
    try:
        data = manifest()
    except Refusal as error:
        return [str(error)]
    project = data.get("project", {})
    gate_checks = project.get("gate_checks")
    if not isinstance(gate_checks, list) or CHECK_ID not in gate_checks:
        problems.append(f"{CHECK_ID} is not in the manifest gate_checks")
    rows = [row for row in data.get("check", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the manifest carries {len(rows)} check row(s) with id {CHECK_ID}")
    elif str(rows[0].get("kind")) != "command":
        problems.append(f"{CHECK_ID} is not a command check")
    elif "check-s00-parity-gate.py" not in str(rows[0].get("command") or ""):
        problems.append(f"{CHECK_ID} does not run check-s00-parity-gate.py")
    return problems


def check_model_pack() -> tuple[int, int]:
    """The tracked model-artefact pack exists, parses and names existing files."""
    manifest_path = ARCHIVE_PACK / "manifest.json"
    if not manifest_path.is_file():
        raise Refusal(f"{manifest_path.relative_to(ROOT)} is missing")
    try:
        pack = json.loads(manifest_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise Refusal(f"{manifest_path.relative_to(ROOT)} is not JSON: {error}") from error
    if pack.get("schema") != "model-artefacts/v1":
        raise Refusal(f"{manifest_path.relative_to(ROOT)} schema is {pack.get('schema')!r}")
    if pack.get("project_key") != PROJECT_KEY or pack.get("project_id") != PROJECT_ID:
        raise Refusal(f"{manifest_path.relative_to(ROOT)} does not name {PROJECT_KEY}")
    models = pack.get("models") or []
    artefacts = pack.get("artefacts") or []
    if len(models) < 2 or len(artefacts) < 2:
        raise Refusal("the model-artefact pack carries fewer than two models or two artefacts")
    for entry in list(models) + [{"path": item} for item in artefacts]:
        rel = entry.get("path") if isinstance(entry, dict) else str(entry)
        target = ARCHIVE_PACK / str(rel)
        if not target.is_file():
            raise Refusal(f"model-artefact pack names missing file {rel}")
        try:
            json.loads(target.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            raise Refusal(f"model-artefact file {rel} is not JSON: {error}") from error
    return len(models), len(artefacts)


def check_parity_contract() -> str:
    completed = subprocess.run(
        [sys.executable, "-I", str(ROOT / "scripts" / "check-parity.py")],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if completed.returncode != 0:
        detail = (completed.stderr or completed.stdout).strip().splitlines()
        raise Refusal("scripts/check-parity.py failed: " + (detail[-1] if detail else "exit 1"))
    return completed.stdout.strip()


def check_closure_gate(snapshot: Path, row: dict[str, Any]) -> str:
    work = read_json(snapshot / "work.json")
    gates = [
        gate
        for gate in work.get("approvals", [])
        if gate.get("project_id") == row.get("id")
        and gate.get("gate") == "closure"
        and gate.get("status") == "approved"
    ]
    if not gates:
        raise Refusal("no approved closure gate for S00")
    gate = max(gates, key=lambda item: timestamp(item.get("created_at")))
    decisions = [
        decision
        for decision in work.get("approval_decisions", [])
        if decision.get("approval_id") == gate.get("id")
        and decision.get("decision") == "approve"
        and decision.get("approver_id")
        and decision.get("approver_id") != gate.get("requested_by")
    ]
    if not decisions:
        raise Refusal(
            f"closure gate {gate.get('id')} carries no approve decision by an approver "
            "other than its requester"
        )
    target = (gate.get("meta") or {}).get("target")
    expected = f"project/{row.get('id')}/close"
    if target and str(target) != expected:
        raise Refusal(f"closure gate {gate.get('id')} targets {target}, not {expected}")
    return str(gate.get("id"))


def check(snapshot: Path) -> dict[str, Any]:
    programme = read_json(snapshot / "programme.json")
    rows = programme.get("projects") if isinstance(programme, dict) else None
    row = next(
        (item for item in rows or [] if isinstance(item, dict) and item.get("key") == PROJECT_KEY),
        None,
    )
    if row is None:
        raise Refusal("the snapshot carries no S00 project row")
    if row.get("id") != PROJECT_ID:
        raise Refusal(f"S00 project row id is {row.get('id')!r}, expected {PROJECT_ID}")
    if str(row.get("status")) != "closed":
        raise Refusal(f"S00 is {row.get('status')!r}, not closed through its one gate")
    meta = row.get("meta") or {}
    if "closure-review" not in (meta.get("closure_outputs") or []):
        raise Refusal("S00 declares no closure-review closure output")

    # Clause 1a: the A–D artefacts — approved artefacts in phases a, b, c and d.
    architecture = read_json(snapshot / "architecture.json")
    approved_phases: dict[str, int] = {}
    for artefact in architecture.get("artifacts", []):
        if artefact.get("project_id") != PROJECT_ID:
            continue
        if artefact.get("status") != "approved":
            continue
        phase = str(artefact.get("phase_code") or "").lower()
        approved_phases[phase] = approved_phases.get(phase, 0) + 1
    missing_phases = [phase for phase in ("a", "b", "c", "d") if not approved_phases.get(phase)]
    if missing_phases:
        raise Refusal(
            "approved A–D artefacts are missing for phase(s): " + ", ".join(missing_phases)
        )
    models, artefacts = check_model_pack()

    # Clause 1b/1c: the closure review and every declared output exist as real pages.
    outputs = parse_outputs_index(snapshot.parent / "docs" / "outputs.js")
    mine = [entry for entry in outputs if entry.get("project_id") == PROJECT_ID]
    if not mine:
        raise Refusal("S00 publishes no output")
    closure_reviews = [
        entry for entry in mine if entry.get("category") == "closure-review"
    ]
    if not closure_reviews:
        raise Refusal("S00 publishes no closure-review output")
    for entry in closure_reviews:
        text = visible_text(page_path(snapshot, entry))
        if len(text) < 120:
            raise Refusal(
                f"closure-review {entry.get('id')} is a thin placeholder ({len(text)} chars)"
            )
        if PLACEHOLDER.search(text):
            raise Refusal(f"closure-review {entry.get('id')} carries placeholder text")
        if "closure review" not in text.lower():
            raise Refusal(f"closure-review {entry.get('id')} does not read as a closure review")

    expected = [str(item) for item in (meta.get("expected_outputs") or [])]
    if not expected:
        raise Refusal("S00 declares no expected_outputs")
    present = {str(entry.get("category")) for entry in mine}
    missing_outputs = [category for category in expected if category not in present]
    if missing_outputs:
        raise Refusal(
            "declared outputs are not published: " + ", ".join(sorted(missing_outputs))
        )
    for entry in mine:
        page_path(snapshot, entry)

    # Clause 2: the project re-closes through the one gate.
    closure_gate = check_closure_gate(snapshot, row)

    # The signed parity contract itself is S00's executable capability.
    parity = check_parity_contract()

    return {
        "project": PROJECT_KEY,
        "project_id": PROJECT_ID,
        "closure_gate": closure_gate,
        "closure_reviews": [str(entry.get("id")) for entry in closure_reviews],
        "outputs": len(mine),
        "artefact_models": models,
        "artefact_artefacts": artefacts,
        "approved_phases": {phase: approved_phases[phase] for phase in sorted(approved_phases)},
        "parity": parity,
    }


def self_test() -> int:
    global CLAUSES, MANIFEST
    failures: list[str] = []

    def fixture(root: Path, mutate=None) -> Path:
        data = root / "data"
        docs = root / "docs"
        data.mkdir(parents=True)
        docs.mkdir(parents=True)
        programme: dict[str, Any] = {
            "projects": [
                {
                    "key": PROJECT_KEY,
                    "id": PROJECT_ID,
                    "status": "closed",
                    "meta": {
                        "closure_outputs": ["closure-review"],
                        "expected_outputs": ["project-brief", "closure-review", "evidence"],
                    },
                }
            ]
        }
        architecture: dict[str, Any] = {
            "artifacts": [
                {
                    "id": f"art-{phase}",
                    "project_id": PROJECT_ID,
                    "phase_code": phase,
                    "status": "approved",
                    "title": f"Artefact {phase.upper()}",
                }
                for phase in ("a", "b", "c", "d")
            ]
        }
        work: dict[str, Any] = {
            "approvals": [
                {
                    "id": "gate-1",
                    "project_id": PROJECT_ID,
                    "gate": "closure",
                    "status": "approved",
                    "requested_by": "u-requester",
                    "created_at": "2026-11-21T17:42:39+00:00",
                    "meta": {"target": f"project/{PROJECT_ID}/close"},
                }
            ],
            "approval_decisions": [
                {
                    "approval_id": "gate-1",
                    "decision": "approve",
                    "approver_id": "u-approver",
                }
            ],
        }
        outputs = {
            "schema": "design-outputs/v1",
            "outputs": [
                {
                    "id": "doc-closure",
                    "project_id": PROJECT_ID,
                    "project_key": PROJECT_KEY,
                    "category": "closure-review",
                    "path": "docs/output-doc-closure.html",
                    "published_at": "2026-12-11T18:16:09+00:00",
                },
                {
                    "id": "doc-brief",
                    "project_id": PROJECT_ID,
                    "project_key": PROJECT_KEY,
                    "category": "project-brief",
                    "path": "docs/output-doc-brief.html",
                    "published_at": "2026-12-11T18:16:09+00:00",
                },
                {
                    "id": "doc-evidence",
                    "project_id": PROJECT_ID,
                    "project_key": PROJECT_KEY,
                    "category": "evidence",
                    "path": "docs/output-doc-evidence.html",
                    "published_at": "2026-12-11T18:16:09+00:00",
                },
            ],
        }
        pages = {
            "output-doc-closure.html": (
                "<main><h1>Closure review — S00 usage inventory</h1>"
                "<p>The A–D artefacts, the signed parity contract and the declared outputs "
                "exist and the project re-closes through the one gate; the inventory records "
                "1,300 surfaces with 244 dropped and 543 unused.</p></main>"
            ),
            "output-doc-brief.html": "<main><h1>Project brief</h1><p>Usage inventory brief.</p></main>",
            "output-doc-evidence.html": "<main><h1>Evidence</h1><p>Signed evidence.</p></main>",
        }
        state: dict[str, Any] = {"pages": pages}
        if mutate is not None:
            mutate(programme, architecture, work, outputs, state)
        (data / "programme.json").write_text(json.dumps(programme), encoding="utf-8")
        (data / "architecture.json").write_text(json.dumps(architecture), encoding="utf-8")
        (data / "work.json").write_text(json.dumps(work), encoding="utf-8")
        (docs / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
        )
        for name, body in state["pages"].items():
            (docs / name).write_text(body, encoding="utf-8")
        return data

    with tempfile.TemporaryDirectory(prefix="check-s00-parity-gate-") as tmp:
        base = Path(tmp)
        positive = fixture(base / "positive")
        result = check(positive)
        if result["project"] != PROJECT_KEY or result["closure_reviews"] != ["doc-closure"]:
            failures.append(f"positive fixture returned an unexpected result: {result!r}")
        if result["outputs"] != 3 or result["closure_gate"] != "gate-1":
            failures.append(f"positive fixture counts are unexpected: {result!r}")

        def expect_refusal(name: str, mutate, needle: str) -> None:
            case = fixture(base / name, mutate)
            try:
                check(case)
            except Refusal as error:
                if needle not in str(error):
                    failures.append(f"{name}: refusal {error!s} does not name {needle!r}")
            else:
                failures.append(f"{name}: the check passed a fixture it must refuse")

        def drop_phase_d(programme, architecture, work, outputs, state) -> None:
            architecture["artifacts"] = [
                item
                for item in architecture["artifacts"]
                if not (item["phase_code"] == "d" and item["status"] == "approved")
            ]

        def unapprove_phase_b(programme, architecture, work, outputs, state) -> None:
            for item in architecture["artifacts"]:
                if item["phase_code"] == "b":
                    item["status"] = "superseded"

        def drop_closure_review(programme, architecture, work, outputs, state) -> None:
            for item in outputs["outputs"]:
                if item["category"] == "closure-review":
                    item["category"] = "evidence"

        def thin_closure_review(programme, architecture, work, outputs, state) -> None:
            state["pages"]["output-doc-closure.html"] = (
                "<main><p>Closure review placeholder</p></main>"
            )

        def placeholder_closure_review(programme, architecture, work, outputs, state) -> None:
            state["pages"]["output-doc-closure.html"] = (
                "<main><h1>Closure review</h1><p>TODO write the closure review of the "
                "signed parity contract and its declared outputs here later.</p></main>"
            )

        def drop_declared_output(programme, architecture, work, outputs, state) -> None:
            outputs["outputs"] = [
                item
                for item in outputs["outputs"]
                if item["category"] != "project-brief"
            ]

        def missing_output_page(programme, architecture, work, outputs, state) -> None:
            state["pages"].pop("output-doc-evidence.html")

        def self_approved_gate(programme, architecture, work, outputs, state) -> None:
            work["approval_decisions"][0]["approver_id"] = "u-requester"

        def no_closure_gate(programme, architecture, work, outputs, state) -> None:
            work["approvals"] = []

        def wrong_target(programme, architecture, work, outputs, state) -> None:
            work["approvals"][0]["meta"]["target"] = "project/other/close"

        def project_active(programme, architecture, work, outputs, state) -> None:
            programme["projects"][0]["status"] = "active"

        def no_expected_outputs(programme, architecture, work, outputs, state) -> None:
            programme["projects"][0]["meta"].pop("expected_outputs")

        expect_refusal("missing-phase-d", drop_phase_d, "phase(s): d")
        expect_refusal("unapproved-phase-b", unapprove_phase_b, "phase(s): b")
        expect_refusal("missing-closure-review", drop_closure_review, "closure-review")
        expect_refusal("thin-closure-review", thin_closure_review, "thin placeholder")
        expect_refusal("placeholder-closure-review", placeholder_closure_review, "placeholder")
        expect_refusal("missing-declared-output", drop_declared_output, "project-brief")
        expect_refusal("missing-output-page", missing_output_page, "missing page")
        expect_refusal("self-approved-gate", self_approved_gate, "other than its requester")
        expect_refusal("no-closure-gate", no_closure_gate, "no approved closure gate")
        expect_refusal("wrong-target", wrong_target, "targets")
        expect_refusal("project-active", project_active, "not closed")
        expect_refusal("no-expected-outputs", no_expected_outputs, "expected_outputs")

        # Negative fixtures for the clause map and the manifest binding.
        original = CLAUSES
        try:
            invented = json.loads(json.dumps(original))
            first = next(iter(invented))
            invented[first] = [["scripts/check-parity.py", "an_invented_symbol"]]
            CLAUSES = {key: tuple(tuple(pair) for pair in value) for key, value in invented.items()}
            if not any("an_invented_symbol" in item for item in mapping_problems()):
                failures.append("an invented bound symbol was not refused")
            dropped = dict(original)
            dropped.pop(next(iter(dropped)))
            CLAUSES = dropped
            if not any("bound to no executable check" in item for item in mapping_problems()):
                failures.append("an unbound manifest gate clause was not refused")
        finally:
            CLAUSES = original

        original_manifest = MANIFEST
        with tempfile.TemporaryDirectory() as manifest_tmp:
            text = MANIFEST.read_text(encoding="utf-8").replace(', "S00-parity-gate"]', "]")
            path = Path(manifest_tmp) / "S00.toml"
            path.write_text(text, encoding="utf-8")
            MANIFEST = path
            try:
                if not any(CHECK_ID in item for item in binding_problems()):
                    failures.append("dropping S00-parity-gate from gate_checks was not refused")
            finally:
                MANIFEST = original_manifest

    if failures:
        print("check-s00-parity-gate: SELF-TEST FAILED")
        for failure in failures:
            print(f"  - {failure}")
        return 1
    print("check-s00-parity-gate: self-test OK (1 positive, 12 refusals)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--snapshot", type=Path, default=None)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        if mapping_problems() or binding_problems():
            for problem in mapping_problems() + binding_problems():
                print(f"check-s00-parity-gate: {problem}", file=sys.stderr)
            return 1
        return self_test()
    snapshot = args.snapshot
    if snapshot is None:
        raw = os.environ.get("VERIFY_SNAPSHOT")
        snapshot = Path(raw) if raw else DEFAULT_SNAPSHOT
    try:
        result = check(snapshot)
    except Refusal as error:
        print(f"check-s00-parity-gate: {error}", file=sys.stderr)
        return 1
    print(
        f"check-s00-parity-gate: PASS project={result['project']} "
        f"phases={result['approved_phases']} closure_reviews="
        f"{','.join(result['closure_reviews'])} outputs={result['outputs']} "
        f"gate={result['closure_gate']}"
    )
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
