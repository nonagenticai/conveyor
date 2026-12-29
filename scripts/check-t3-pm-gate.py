#!/usr/bin/env python3
"""Executable acceptance for T3's declared gate.

The declared gate in `acceptance/programme/T3.toml` is:

    PM runs a request end to end; cannot approve its own gate; a baseline change requires a
    change request.

This script binds every clause of that gate to the named tests in the repository that prove
it, and checks the snapshot record discharges the same clauses:

1. PM runs a request end to end: the T3 project row is recorded; the charter, baseline and
   closure gates are approved; a live board-approved delivery contract exists; every declared
   output is published with a real page and the closure-review is substantive.
2. cannot approve its own gate: every approved gate of the project and the live delivery
   contract is approved by a principal distinct from its requester, and no approving decision
   is recorded against the requester.
3. a baseline change requires a change request: an approved scope baseline exists, a later
   baseline of the same kind carries a `change_id`, and an approved change request exists for
   the project.

Modes:
  (default)    check the snapshot (`--snapshot`, `VERIFY_SNAPSHOT`, or `docs/design/data`)
  --self-test  prove the clause mapping and manifest binding and exercise the positive and
               refusal fixtures (no live transport, no cargo)
  --check      validate that the fresh-evidence receipt records this check as passing and that
               its recorded stdout names the PASS line

Dependency-free (standard library only).
"""

from __future__ import annotations

import argparse
import html
import json
import os
import re
import sys
import tempfile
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

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "acceptance" / "programme" / "T3.toml"
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
EVIDENCE = ROOT / "docs" / "evidence" / "rework" / "T3.json"
CHECK_ID = "T3-pm-gate"
PROJECT_KEY = "T3"
PROJECT_ID = "01a1d039-0d33-7915-8833-75f4dc31cc07"
PLACEHOLDER = re.compile(r"\b(TODO|TBD|FIXME|PLACEHOLDER|COMING SOON)\b", re.IGNORECASE)
TAG = re.compile(r"<[^>]+>")
SCRIPT_STYLE = re.compile(r"<(script|style)\b[^>]*>.*?</\1>", re.IGNORECASE | re.DOTALL)

#: the manifest gate, clause by clause, bound to the named executable tests that prove it.
CLAUSES: dict[str, tuple[tuple[str, str], ...]] = {
    "PM runs a request end to end": (
        ("crates/api/tests/pm_lifecycle.rs", "the_pm_charters_plans_and_baselines_a_request"),
        ( "crates/api/tests/pm_close_gate.rs", "a_project_closes_only_after_the_closure_gate"),
    ),
    "cannot approve its own gate": (
        ("crates/api/tests/pm_self_approval.rs", "the_pm_cannot_decide_its_own_gate"),
        ("crates/api/tests/pm_self_approval.rs", "a_distinct_approver_is_recorded"),
    ),
    "a baseline change requires a change request": (
        (
            "crates/api/tests/pm_baseline_change.rs",
            "a_new_baseline_without_a_change_request_is_refused",
        ),
        (
            "crates/api/tests/pm_baseline_change.rs",
            "approved_change_request_advances_the_baseline",
        ),
    ),
}

#: source markers each clause's bound tests must carry, so a binding cannot drift to an
#: unrelated test of the same name.
CLAUSE_MARKERS: dict[str, tuple[str, ...]] = {
    "PM runs a request end to end": ("pm.charter", "pm.plan", "pm.get"),
    "cannot approve its own gate": (
        "the requester cannot decide their own gate",
        "approval_decision",
    ),
    "a baseline change requires a change request": (
        "change_request_required",
        "changes.request",
    ),
}

#: the file-qualified test filters the proof names, in order.
TESTS: tuple[str, ...] = tuple(
    dict.fromkeys(f"{path}::{name}" for clause in CLAUSES.values() for path, name in clause)
)


class Refusal(RuntimeError):
    """The snapshot or manifest does not discharge T3's declared gate."""


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError as error:
        raise Refusal(f"{path} is missing") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path} is not JSON: {error}") from error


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


def defined_tests(source: str) -> set[str]:
    return set(re.findall(r"(?m)^(?:async\s+)?fn\s+(\w+)\s*\(", source))


def mapping_problems() -> list[str]:
    problems: list[str] = []
    declared = gate_clauses()
    if not declared:
        problems.append("the manifest declares no gate")
    for clause in declared:
        if clause not in CLAUSES:
            problems.append(f"manifest gate clause {clause!r} maps to no executable test")
    for clause in CLAUSES:
        if clause not in declared:
            problems.append(f"clause {clause!r} is not a clause of the manifest gate")
    sources: dict[str, str] = {}
    for clause, bindings in CLAUSES.items():
        if not bindings:
            problems.append(f"clause {clause!r} maps to no test")
        combined: list[str] = []
        for path, name in bindings:
            if path not in sources:
                file_path = ROOT / path
                if not file_path.is_file():
                    problems.append(f"{path} is missing (bound to {clause!r})")
                    sources[path] = ""
                else:
                    sources[path] = file_path.read_text(encoding="utf-8")
            source = sources[path]
            if source:
                combined.append(source)
                if name not in defined_tests(source):
                    problems.append(f"{name} is not defined in {path}")
        text = "\n".join(combined)
        for marker in CLAUSE_MARKERS.get(clause, ()):
            if marker not in text:
                problems.append(
                    f"clause {clause!r}: bound tests carry no marker {marker!r}"
                )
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
    elif "check-t3-pm-gate.py" not in str(rows[0].get("command") or ""):
        problems.append(f"{CHECK_ID} does not run check-t3-pm-gate.py")
    return problems


def visible_text(path: Path) -> str:
    raw = path.read_text(encoding="utf-8", errors="replace")
    raw = SCRIPT_STYLE.sub(" ", raw)
    text = html.unescape(TAG.sub(" ", raw))
    return re.sub(r"\s+", " ", text).strip()


def parse_outputs_index(path: Path) -> list[dict[str, Any]]:
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError as error:
        raise Refusal(f"{path} is missing (the snapshot output index)") from error
    marker = text.rfind("window.CONVEYOR_OUTPUTS")
    if marker < 0:
        raise Refusal(f"{path} carries no CONVEYOR_OUTPUTS assignment")
    start = text.find("{", marker)
    end = text.rfind("}")
    if start < 0 or end < start:
        raise Refusal(f"{path} carries no JSON object")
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


def check_snapshot(snapshot: Path) -> dict[str, Any]:
    programme = read_json(snapshot / "programme.json")
    rows = programme.get("projects") if isinstance(programme, dict) else None
    row = next(
        (
            item
            for item in rows or []
            if isinstance(item, dict) and item.get("key") == PROJECT_KEY
        ),
        None,
    )
    if row is None:
        raise Refusal("the snapshot carries no T3 project row")
    if row.get("id") != PROJECT_ID:
        raise Refusal(f"T3 project row id is {row.get('id')!r}, expected {PROJECT_ID}")
    status = str(row.get("status") or "")
    if status not in ("active", "closed"):
        raise Refusal(f"T3 status is {status!r}; expected active or closed")
    meta = row.get("meta") or {}

    # Clause 1: the project row, its gates, the live delivery contract and the outputs.
    work = read_json(snapshot / "work.json")
    approvals = [
        approval
        for approval in work.get("approvals", [])
        if approval.get("project_id") == PROJECT_ID
    ]
    decisions = work.get("approval_decisions", [])
    by_gate: dict[str, list[dict[str, Any]]] = {}
    for approval in approvals:
        by_gate.setdefault(str(approval.get("gate")), []).append(approval)
    approved_gates: dict[str, dict[str, Any]] = {}
    for gate_name in ("charter", "baseline", "change", "closure"):
        matching = [
            item for item in by_gate.get(gate_name, []) if item.get("status") == "approved"
        ]
        if not matching:
            raise Refusal(f"T3 has no approved {gate_name} gate")
        approved_gates[gate_name] = matching[-1]

    # Clause 2: no gate or contract is approved by its own requester, and no approving
    # decision is recorded against the requester.
    for approval in approvals:
        if approval.get("status") != "approved":
            continue
        approver = approval.get("requested_by")
        rows_for_gate = [
            decision
            for decision in decisions
            if decision.get("approval_id") == approval.get("id")
            and decision.get("decision") == "approve"
        ]
        if any(
            decision.get("approver_id")
            and decision.get("approver_id") == approver
            for decision in rows_for_gate
        ):
            raise Refusal(
                f"gate {approval.get('id')} ({approval.get('gate')}) was approved by its "
                "requester"
            )
        if not any(
            decision.get("approver_id")
            and decision.get("approver_id") != approver
            for decision in rows_for_gate
        ):
            raise Refusal(
                f"gate {approval.get('id')} ({approval.get('gate')}) carries no approving "
                "decision by an approver other than its requester"
            )

    architecture = read_json(snapshot / "architecture.json")
    live_contracts = [
        contract
        for contract in architecture.get("contracts", [])
        if contract.get("project_id") == PROJECT_ID
        and contract.get("status") == "live"
        and contract.get("kind") == "delivery_contract"
    ]
    if not live_contracts:
        raise Refusal("T3 has no live delivery contract")
    for contract in live_contracts:
        approved_by = contract.get("approved_by")
        requester = contract.get("requested_by")
        if not approved_by:
            raise Refusal(f"live delivery contract {contract.get('id')} is not approved")
        if requester and approved_by == requester:
            raise Refusal(
                f"live delivery contract {contract.get('id')} is approved by its requester"
            )
        if not approved_by or approved_by == requester:
            raise Refusal(
                f"live delivery contract {contract.get('id')} lacks a distinct approver"
            )

    outputs = parse_outputs_index(snapshot.parent / "docs" / "outputs.js")
    mine = [entry for entry in outputs if entry.get("project_id") == PROJECT_ID]
    if not mine:
        raise Refusal("T3 publishes no output")
    for entry in mine:
        page_path(snapshot, entry)
    expected = [str(item) for item in (meta.get("expected_outputs") or [])]
    if not expected:
        raise Refusal("T3 declares no expected_outputs")
    present = {str(entry.get("category")) for entry in mine}
    missing_outputs = sorted(category for category in expected if category not in present)
    if missing_outputs:
        raise Refusal(
            "declared outputs are not published: " + ", ".join(missing_outputs)
        )
    closure_reviews = [
        entry for entry in mine if entry.get("category") == "closure-review"
    ]
    if not closure_reviews:
        raise Refusal("T3 publishes no closure-review output")
    for entry in closure_reviews:
        text = visible_text(page_path(snapshot, entry))
        if len(text) < 120:
            raise Refusal(
                f"closure-review {entry.get('id')} is a thin placeholder ({len(text)} chars)"
            )
        if PLACEHOLDER.search(text):
            raise Refusal(f"closure-review {entry.get('id')} carries placeholder text")

    # Clause 3: an approved scope baseline and a change request behind any later baseline.
    msp = read_json(snapshot / "msp.json")
    baselines = [
        baseline
        for baseline in msp.get("project_baselines", [])
        if baseline.get("project_id") == PROJECT_ID
    ]
    approved_baselines = [
        baseline for baseline in baselines if baseline.get("approved_by")
    ]
    if not approved_baselines:
        raise Refusal("T3 has no approved scope baseline")
    scopes = [
        baseline
        for baseline in approved_baselines
        if str(baseline.get("kind") or "") == "scope"
    ]
    if not scopes:
        raise Refusal("T3 has no approved scope baseline")
    by_kind: dict[str, list[dict[str, Any]]] = {}
    for baseline in baselines:
        by_kind.setdefault(str(baseline.get("kind") or ""), []).append(baseline)
    for kind, items in by_kind.items():
        ordered = sorted(items, key=lambda item: str(item.get("created_at") or ""))
        for later in ordered[1:]:
            if not later.get("change_id"):
                raise Refusal(
                    f"T3 baseline {later.get('id')} ({kind}) advances the approved baseline "
                    "without a change_id"
                )
    changes = [
        item
        for item in msp.get("register_items", [])
        if item.get("project_id") == PROJECT_ID
        and item.get("kind") == "change"
        and str(item.get("status") or "") in ("approved", "accepted")
    ]
    if not changes:
        raise Refusal("T3 has no approved change request for its baseline")
    if not changes and not approved_gates.get("change"):
        raise Refusal("T3 has no approved change request gate")

    return {
        "project": PROJECT_KEY,
        "status": status,
        "baselines": len(baselines),
        "change_requests": len(changes),
        "outputs": len(mine),
        "gates": ",".join(sorted(approved_gates)),
    }


def check_receipt() -> int:
    if not EVIDENCE.is_file():
        print(
            f"check-t3-pm-gate: no evidence at {EVIDENCE.relative_to(ROOT)}; run "
            "verify-project.py --project T3",
            file=sys.stderr,
        )
        return 1
    try:
        evidence = json.loads(EVIDENCE.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        print(f"check-t3-pm-gate: the evidence is not JSON: {error}", file=sys.stderr)
        return 1
    problems: list[str] = []
    rows = [row for row in evidence.get("checks", []) if str(row.get("id")) == CHECK_ID]
    if len(rows) != 1:
        problems.append(f"the receipt carries {len(rows)} {CHECK_ID} check row(s)")
    else:
        if rows[0].get("result") != "pass":
            problems.append(f"the receipt records {CHECK_ID} as {rows[0].get('result')!r}")
        if "check-t3-pm-gate: PASS project=T3" not in str(rows[0].get("stdout") or ""):
            problems.append(f"the receipt's {CHECK_ID} stdout carries no PASS line")
    problems.extend(mapping_problems())
    problems.extend(binding_problems())
    if problems:
        for problem in problems:
            print(f"check-t3-pm-gate: {problem}", file=sys.stderr)
        return 1
    print(f"check-t3-pm-gate: the receipt records {CHECK_ID} passing over {len(TESTS)} tests")
    return 0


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
                    "status": "active",
                    "meta": {
                        "closure_outputs": ["closure-review"],
                        "expected_outputs": ["project-brief", "closure-review", "evidence"],
                    },
                }
            ]
        }
        architecture: dict[str, Any] = {
            "contracts": [
                {
                    "id": "contract-1",
                    "project_id": PROJECT_ID,
                    "kind": "delivery_contract",
                    "status": "live",
                    "requested_by": "u-requester",
                    "approved_by": "u-approver",
                }
            ]
        }
        work: dict[str, Any] = {
            "approvals": [
                {
                    "id": f"gate-{name}",
                    "project_id": PROJECT_ID,
                    "gate": name,
                    "status": "approved",
                    "requested_by": "u-requester",
                    "created_at": f"2026-11-2{index}T12:00:00+00:00",
                }
                for index, name in enumerate(("charter", "baseline", "change", "closure"))
            ],
            "approval_decisions": [
                {
                    "approval_id": f"gate-{name}",
                    "decision": "approve",
                    "approver_id": "u-approver",
                }
                for name in ("charter", "baseline", "change", "closure")
            ],
        }
        msp: dict[str, Any] = {
            "project_baselines": [
                {
                    "id": "baseline-scope",
                    "project_id": PROJECT_ID,
                    "kind": "scope",
                    "approved_by": "u-approver",
                    "created_at": "2026-11-28T12:00:00+00:00",
                }
            ],
            "register_items": [
                {
                    "id": "change-1",
                    "project_id": PROJECT_ID,
                    "kind": "change",
                    "status": "approved",
                    "title": "Accept the T3 deliverables",
                }
            ],
        }
        outputs: dict[str, Any] = {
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
                "<main><h1>Closure review — T3 PM job</h1>"
                "<p>The PM runs a request end to end; no gate is approved by its requester; "
                "a baseline change requires a change request; the scope baseline is approved "
                "and every declared output is published.</p></main>"
            ),
            "output-doc-brief.html": "<main><h1>Project brief</h1><p>PM job brief.</p></main>",
            "output-doc-evidence.html": "<main><h1>Evidence</h1><p>Evidence record.</p></main>",
        }
        state: dict[str, Any] = {"pages": pages}
        if mutate is not None:
            mutate(programme, architecture, work, msp, outputs, state)
        (data / "programme.json").write_text(json.dumps(programme), encoding="utf-8")
        (data / "architecture.json").write_text(json.dumps(architecture), encoding="utf-8")
        (data / "work.json").write_text(json.dumps(work), encoding="utf-8")
        (data / "msp.json").write_text(json.dumps(msp), encoding="utf-8")
        (docs / "outputs.js").write_text(
            "window.CONVEYOR_OUTPUTS = " + json.dumps(outputs) + ";\n", encoding="utf-8"
        )
        for name, body in state["pages"].items():
            (docs / name).write_text(body, encoding="utf-8")
        return data

    with tempfile.TemporaryDirectory(prefix="check-t3-pm-gate-") as tmp:
        base = Path(tmp)
        positive = fixture(base / "positive")
        result = check_snapshot(positive)
        if result["project"] != PROJECT_KEY or result["status"] != "active":
            failures.append(f"positive fixture returned an unexpected result: {result!r}")
        if result["outputs"] != 3 or result["change_requests"] != 1:
            failures.append(f"positive fixture counts are unexpected: {result!r}")

        def expect_refusal(name: str, mutate, needle: str) -> None:
            case = fixture(base / name, mutate)
            try:
                check_snapshot(case)
            except Refusal as error:
                if needle not in str(error):
                    failures.append(f"{name}: refusal {error!s} does not name {needle!r}")
            else:
                failures.append(f"{name}: the check passed a fixture it must refuse")

        def missing_project(programme, architecture, work, msp, outputs, state) -> None:
            programme["projects"] = []

        def unapproved_charter(programme, architecture, work, msp, outputs, state) -> None:
            for approval in work["approvals"]:
                if approval["gate"] == "charter":
                    approval["status"] = "pending"

        def self_approved(programme, architecture, work, msp, outputs, state) -> None:
            work["approval_decisions"][3]["approver_id"] = "u-requester"

        def contract_self_approved(programme, architecture, work, msp, outputs, state) -> None:
            architecture["contracts"][0]["approved_by"] = "u-requester"

        def no_closure_review(programme, architecture, work, msp, outputs, state) -> None:
            for item in outputs["outputs"]:
                if item["category"] == "closure-review":
                    item["category"] = "evidence"

        def thin_closure_review(programme, architecture, work, msp, outputs, state) -> None:
            state["pages"]["output-doc-closure.html"] = (
                "<main><p>Closure review placeholder</p></main>"
            )

        def placeholder_closure_review(programme, architecture, work, msp, outputs, state) -> None:
            state["pages"]["output-doc-closure.html"] = (
                "<main><h1>Closure review</h1><p>TODO write the PM job closure review of "
                "the T3 gates and baseline changes here later, with enough words to pass "
                "the length check of one hundred and twenty characters for the closure "
                "review page.</p></main>"
            )

        def drop_declared_output(programme, architecture, work, msp, outputs, state) -> None:
            outputs["outputs"] = [
                item for item in outputs["outputs"] if item["category"] != "project-brief"
            ]

        def missing_output_page(programme, architecture, work, msp, outputs, state) -> None:
            state["pages"].pop("output-doc-evidence.html")

        def unapproved_baseline(programme, architecture, work, msp, outputs, state) -> None:
            msp["project_baselines"][0].pop("approved_by")

        def second_baseline_without_change(
            programme, architecture, work, msp, outputs, state
        ) -> None:
            msp["project_baselines"].append(
                {
                    "id": "baseline-scope-2",
                    "project_id": PROJECT_ID,
                    "kind": "scope",
                    "approved_by": "u-approver",
                    "created_at": "2026-12-01T12:00:00+00:00",
                }
            )

        def no_change_request(programme, architecture, work, msp, outputs, state) -> None:
            msp["register_items"] = []

        expect_refusal("missing-project", missing_project, "no T3 project row")
        expect_refusal("unapproved-charter", unapproved_charter, "approved charter gate")
        expect_refusal("self-approved", self_approved, "approved by its requester")
        expect_refusal("contract-self-approved", contract_self_approved, "approved by its requester")
        expect_refusal("no-closure-review", no_closure_review, "closure-review")
        expect_refusal("thin-closure-review", thin_closure_review, "thin placeholder")
        expect_refusal("placeholder-closure-review", placeholder_closure_review, "placeholder")
        expect_refusal("drop-declared-output", drop_declared_output, "project-brief")
        expect_refusal("missing-output-page", missing_output_page, "missing page")
        expect_refusal("unapproved-baseline", unapproved_baseline, "approved scope baseline")
        expect_refusal(
            "second-baseline-without-change",
            second_baseline_without_change,
            "change_id",
        )
        expect_refusal("no-change-request", no_change_request, "approved change request")

        # Negative fixtures for the clause map and the manifest binding.
        original = CLAUSES
        try:
            invented = dict(original)
            first = next(iter(invented))
            invented[first] = (("crates/api/tests/pm_lifecycle.rs", "an_invented_test"),)
            CLAUSES = invented
            if not any(
                "an_invented_test" in item for item in mapping_problems()
            ):
                failures.append("an invented bound test was not refused")
            dropped = dict(original)
            dropped.pop(next(iter(dropped)))
            CLAUSES = dropped
            if not any(
                "maps to no executable test" in item for item in mapping_problems()
            ):
                failures.append("an unmapped manifest gate clause was not refused")
        finally:
            CLAUSES = original

        original_manifest = MANIFEST
        with tempfile.TemporaryDirectory() as manifest_tmp:
            text = re.sub(r',\s*"T3-pm-gate"', "", MANIFEST.read_text(encoding="utf-8"), count=1)
            path = Path(manifest_tmp) / "T3.toml"
            path.write_text(text, encoding="utf-8")
            MANIFEST = path
            try:
                if not any(CHECK_ID in item for item in binding_problems()):
                    failures.append("dropping T3-pm-gate from gate_checks was not refused")
            finally:
                MANIFEST = original_manifest

    if failures:
        print("check-t3-pm-gate: SELF-TEST FAILED")
        for failure in failures:
            print(f"  - {failure}")
        return 1
    print(
        f"check-t3-pm-gate: self-test OK ({len(CLAUSES)} clauses, {len(TESTS)} tests, "
        "1 positive, 12 refusals)"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--snapshot", type=Path, default=None)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--self-test", action="store_true")
    mode.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        problems = mapping_problems() + binding_problems()
        if problems:
            for problem in problems:
                print(f"check-t3-pm-gate: {problem}", file=sys.stderr)
            return 1
        return self_test()
    if args.check:
        return check_receipt()
    snapshot = args.snapshot
    if snapshot is None:
        raw = os.environ.get("VERIFY_SNAPSHOT")
        snapshot = Path(raw) if raw else DEFAULT_SNAPSHOT
    try:
        result = check_snapshot(snapshot)
    except Refusal as error:
        print(f"check-t3-pm-gate: {error}", file=sys.stderr)
        return 1
    print(
        f"check-t3-pm-gate: PASS project={result['project']} status={result['status']} "
        f"baselines={result['baselines']} change_requests={result['change_requests']} "
        f"outputs={result['outputs']} gates={result['gates']}"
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

_gate_original_check_receipt = check_receipt


def check_receipt(*args, **kwargs):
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
    return _gate_original_check_receipt(*args, **kwargs)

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
    sys.exit(main())
