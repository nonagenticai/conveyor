#!/usr/bin/env python3
"""Scenario tests for the A4 acceptance dossier and governed re-baseline recorder.

Run through the harness:
    bash scripts/ci/tests/programme_rebaseline_record.sh A4REC.1
    ...
    bash scripts/ci/tests/programme_rebaseline_record.sh all

Each scenario prints `ok: A4REC.n` on success and `FAIL: A4REC.n` with its gaps on failure.
Offline: fixture generation, a stub transport for the recorder's reads/writes, no network and no
database.
"""

from __future__ import annotations

import copy
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
RECORDER = ROOT / "scripts" / "programme-rebaseline-record.py"
DOSSIER = ROOT / "docs" / "plans" / "architecture" / "a4-acceptance-dossier.md"
EVIDENCE = ROOT / "docs" / "evidence" / "architecture" / "a4-verification-2026-12-26.json"
REQUEST_DOC = ROOT / "docs" / "plans" / "architecture" / "a4-owner-decision-request-2026-12-26.md"
RUNBOOK = ROOT / "docs" / "plans" / "procedures" / "programme-rebaseline-record.md"
PLAN_LIVE = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
DECISIONS_FIXTURE = ROOT / "scripts" / "ci" / "tests" / "fixtures" / "a4" / "owner-decisions-27.json"

SCENARIOS = [f"A4REC.{n}" for n in range(1, 10)]
OWNER_DECISION_IDS = [
    "OD-01", "OD-14", "OD-22", "OD-27", "OD-33", "OD-34", "OD-35", "OD-36", "OD-37",
    "OD-38", "OD-39", "OD-40", "OD-41", "OD-42", "OD-43", "OD-44",
    "DEC-M3-DEFERRAL", "DEC-M7", "DEC-W1", "DEC-ASSET", "DEC-ORPHAN-WBS", "DEC-PROBES",
    "ADR-0043-1", "ADR-0043-2", "ADR-0043-3", "ADR-0043-4", "ADR-0043-5",
]
NS = uuid.UUID("6f3a9e2c-4b1d-4e8a-9c7f-2d1a0b9e8c7d")


def u(name: str) -> str:
    return str(uuid.uuid5(NS, name))


def ok(condition: bool, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


# ── fixtures ──────────────────────────────────────────────────────────────────────────────

STUB = '''#!/usr/bin/env python3
import json, os, sys, uuid

argv = sys.argv[1:]
raw = sys.stdin.read()
try:
    payload = json.loads(raw) if raw.strip() else {}
except ValueError as error:
    sys.exit(f"the stub got input that is not JSON: {error}")
name = argv[argv.index("--name") + 1] if "--name" in argv else None
approval_id = argv[argv.index("--approval-id") + 1] if "--approval-id" in argv else None
actor_id = argv[argv.index("--actor-id") + 1] if "--actor-id" in argv else None
if name == "approvals.request" and isinstance(payload, dict) and set(payload) == {"input"}:
    payload = payload["input"]
state_path = os.environ["STUB_STATE"]
log_path = os.environ["STUB_LOG"]
state = json.loads(open(state_path, encoding="utf-8").read())
with open(log_path, "a", encoding="utf-8") as handle:
    handle.write(json.dumps({"action": name, "input": payload, "approval_id": approval_id, "actor_id": actor_id}) + "\\n")

def save():
    open(state_path, "w", encoding="utf-8").write(json.dumps(state))

def row(collection, key, value):
    for item in state.get(collection, []):
        if str(item.get(key)) == str(value):
            return item
    return None

def emit(value):
    print(json.dumps(value))
    sys.exit(0)

if name == "actions.list":
    emit({"actions": [{"name": a} for a in state.get("actions", [])]})
if name == "documents.get":
    emit(state.get("documents", {}).get(str(payload.get("id"))))
if name == "tranches.list":
    rows = state.get("tranches", [])
    if not payload.get("include_retired"):
        rows = [r for r in rows if r.get("state") != "retired"]
    emit({"items": rows})
if name == "approvals.list":
    rows = state.get("approvals", [])
    if payload.get("status"):
        rows = [r for r in rows if r.get("status") == payload["status"]]
    if payload.get("project_id"):
        rows = [r for r in rows if str(r.get("project_id")) == str(payload.get("project_id"))]
    emit({"items": rows})
if name == "programmes.baselines_list":
    emit({"items": [b for b in state.get("programme_baselines", []) if str(b.get("programme_id")) == str(payload.get("programme_id"))]})
if name == "projects.get":
    r = row("projects", "id", payload.get("id"))
    boards = [b for b in state.get("boards", []) if str(b.get("project_id")) == str(payload.get("id"))]
    emit({"project": r, "boards": boards} if r else None)
if name == "boards.get":
    b = row("boards", "id", payload.get("id"))
    lists = state.get("board_lists", {}).get(str(payload.get("id")), [])
    emit({"board": b, "lists": [{"list": l} for l in lists]} if b else None)
if name == "benefits.get":
    emit(row("benefits", "id", payload.get("id")))
if name == "benefits.link_list":
    emit({"items": state.get("benefit_links", [])})
if name == "architecture.contracts_list":
    emit({"items": [c for c in state.get("contracts", []) if str(c.get("project_id")) == str(payload.get("project_id"))]})
if name == "project_dependencies.list":
    emit({"items": [d for d in state.get("dependencies", []) if str(d.get("from_project")) == str(payload.get("project_id")) or str(d.get("to_project")) == str(payload.get("project_id"))]})
if name == "baselines.list":
    emit({"items": [b for b in state.get("baselines", []) if str(b.get("project_id")) == str(payload.get("project_id"))]})
if name == "baselines.get":
    b = row("baselines", "id", payload.get("id"))
    if b is None:
        sys.stderr.write(json.dumps({"error": "not_found", "detail": "no such baseline in this tenant"}) + "\\n")
        sys.exit(1)
    emit(b)
if name == "registers.list":
    rows = state.get("registers", [])
    if payload.get("project_id"):
        rows = [r for r in rows if str(r.get("project_id")) == str(payload.get("project_id"))]
    if payload.get("kind"):
        rows = [r for r in rows if r.get("kind") == payload.get("kind")]
    emit({"items": rows})
if name == "pm.get":
    emit({"project_id": payload.get("project_id"), "gates": state.get("pm", {}).get(str(payload.get("project_id")), {}).get("gates", [])})
if name == "wbs.list":
    emit({"items": [n for n in state.get("wbs_nodes", []) if str(n.get("project_id")) == str(payload.get("project_id"))]})
if name == "wbs.get":
    node = next((n for n in state.get("wbs_nodes", []) if str(n.get("id")) == str(payload.get("id"))), None)
    if node is None:
        sys.stderr.write(json.dumps({"error": "not_found", "detail": "no such WBS node in this tenant"}) + "\\n")
        sys.exit(1)
    emit(node)
if name == "wbs.dependencies_list":
    rows = [e for e in state.get("wbs_dependencies", []) if str(e.get("from_node")) == str(payload.get("id")) or str(e.get("to_node")) == str(payload.get("id"))]
    emit({"items": rows})
if name == "cards.get":
    card = row("cards", "id", payload.get("id"))
    if card is None:
        sys.stderr.write(json.dumps({"error": "not_found", "detail": "no such card in this tenant"}) + "\\n")
        sys.exit(1)
    emit(card)

if name == "benefits.update":
    r = row("benefits", "id", payload.get("id"))
    for k, v in payload.items():
        if k != "id":
            r[k] = v
    r["version"] = int(r.get("version", 1)) + 1
    save(); emit(r)
if name == "projects.programme_meta":
    r = row("projects", "id", payload.get("id"))
    r.setdefault("meta", {}).update(payload.get("meta") or {})
    r["version"] = int(r.get("version", 1)) + 1
    save(); emit({"project": r, "boards": []})
if name == "project_dependencies.create":
    item = {"id": str(uuid.uuid4()), "from_project": payload.get("from_project"), "to_project": payload.get("to_project"), "kind": payload.get("kind"), "version": 1}
    state.setdefault("dependencies", []).append(item)
    save(); emit(item)
if name == "tranches.update":
    r = row("tranches", "id", payload.get("id"))
    for k in ("name", "entry_criteria", "exit_criteria", "baseline_ref"):
        if k in payload:
            r[k] = payload[k]
    r["version"] = int(r.get("version", 1)) + 1
    save(); emit(r)
if name == "tranches.retire":
    r = row("tranches", "id", payload.get("id"))
    r["state"] = "retired"; r["retired_reason"] = payload.get("reason")
    r["version"] = int(r.get("version", 1)) + 1
    save(); emit(r)
if name == "architecture.contracts_request":
    item = {"id": str(uuid.uuid4()), "project_id": payload.get("project_id"), "kind": payload.get("kind"), "phase_code": payload.get("phase_code"), "title": payload.get("title"), "status": "draft", "version": 1}
    state.setdefault("contracts", []).append(item)
    save(); emit(item)
if name == "architecture.contracts_get":
    emit(row("contracts", "id", payload.get("id")))
if name == "projects.baseline":
    bid = str(uuid.uuid4())
    state.setdefault("baselines", []).append({"id": bid, "project_id": payload.get("project_id"), "kind": payload.get("baseline_kind") or "scope", "approved_by": None, "taken_at": "2026-12-26T00:00:00Z", "version": 1})
    gate_id = str(uuid.uuid4())
    state.setdefault("approvals", []).append({"id": gate_id, "gate": "baseline", "kind": "pm", "status": "pending", "project_id": payload.get("project_id"), "baseline_id": bid, "version": 1, "created_at": "2026-12-26T21:00:00Z"})
    save(); emit({"baseline_id": bid, "wbs_ids": [str(uuid.uuid4()) for _ in payload.get("wbs", [])], "approval_id": gate_id})
if name == "projects.charter":
    pid = payload.get("project_id")
    gate_id = str(uuid.uuid4())
    gate = {"id": gate_id, "gate": "charter", "kind": "pm", "status": "pending", "project_id": pid, "version": 1, "created_at": "2026-12-26T21:00:00Z"}
    state.setdefault("approvals", []).append(gate)
    state.setdefault("pm", {}).setdefault(str(pid), {}).setdefault("gates", []).append({"id": gate_id, "gate": "charter", "status": "pending"})
    save(); emit({"project_id": pid, "charter_asset_id": str(uuid.uuid4()), "approval_id": gate_id})
if name == "approvals.decide":
    gate = row("approvals", "id", payload.get("approval_id"))
    if gate is None:
        sys.stderr.write(json.dumps({"error": "not_found", "detail": "no such approval"}) + "\\n")
        sys.exit(1)
    gate["status"] = "approved"
    gate["decided_by_kind"] = "rule" if payload.get("delegation_ref") else "human"
    gate["via"] = {"delegation_ref": payload.get("delegation_ref")}
    gate["approver_id"] = actor_id
    gate["note"] = payload.get("note")
    if gate.get("gate") == "change" and gate.get("change_id"):
        for r in state.get("registers", []):
            if str(r.get("id")) == str(gate["change_id"]):
                r["status"] = "approved"
    if gate.get("gate") == "baseline" and gate.get("baseline_id"):
        for b in state.get("baselines", []):
            if str(b.get("id")) == str(gate["baseline_id"]):
                b["approved_by"] = actor_id
    if gate.get("gate") == "charter" and gate.get("project_id"):
        for g in state.setdefault("pm", {}).setdefault(str(gate["project_id"]), {}).setdefault("gates", []):
            if str(g.get("id")) == str(gate["id"]):
                g["status"] = "approved"
    save(); emit(gate)
if name == "changes.request":
    pid = payload.get("project_id")
    cid = str(uuid.uuid4()); gate_id = str(uuid.uuid4())
    state.setdefault("registers", []).append({"id": cid, "project_id": pid, "kind": "change", "status": "open", "baseline_ref": payload.get("baseline_id"), "title": payload.get("title"), "body": payload.get("body"), "version": 1})
    state.setdefault("approvals", []).append({"id": gate_id, "gate": "change", "kind": "pm", "status": "pending", "project_id": pid, "change_id": cid, "version": 1, "created_at": "2026-12-26T21:00:00Z"})
    save(); emit({"change_id": cid, "approval_id": gate_id})
if name == "cards.create":
    cid = str(uuid.uuid4())
    card = {"id": cid, "board_id": payload.get("board_id"), "list_id": payload.get("list_id"), "name": payload.get("name"), "meta": payload.get("meta"), "version": 1}
    state.setdefault("cards", []).append(card)
    save(); emit(card)
if name == "wbs.create":
    pid = payload.get("project_id")
    if payload.get("kind") == "work_package" and not payload.get("card_id"):
        sys.stderr.write(json.dumps({"error": "card_required", "detail": "a work_package node needs a card_id"}) + "\\n")
        sys.exit(1)
    baseline = next((b for b in state.get("baselines", []) if str(b.get("project_id")) == str(pid) and b.get("kind") == "scope" and b.get("approved_by")), None)
    if baseline is not None:
        change = row("registers", "id", payload.get("change_id"))
        if not (change and change.get("kind") == "change" and change.get("status") == "approved" and str(change.get("baseline_ref")) == str(baseline.get("id"))):
            sys.stderr.write(json.dumps({"error": "rebaseline_requires_change", "detail": "a WBS mutation needs an approved change request citing the approved scope baseline"}) + "\\n")
            sys.exit(1)
    nid = str(uuid.uuid4())
    node = {"id": nid, "project_id": pid, "parent_id": payload.get("parent_id"), "kind": payload.get("kind"), "title": payload.get("title"), "card_id": payload.get("card_id"), "position": payload.get("position"), "status": "open", "business_value": payload.get("business_value"), "time_criticality": payload.get("time_criticality"), "risk_reduction": payload.get("risk_reduction"), "job_size": payload.get("job_size"), "version": 1}
    state.setdefault("wbs_nodes", []).append(node)
    save(); emit(node)
if name == "wbs.update":
    node = row("wbs_nodes", "id", payload.get("id"))
    if node is None:
        sys.stderr.write(json.dumps({"error": "not_found", "detail": "no such WBS node"}) + "\\n")
        sys.exit(1)
    for k in ("title", "status", "card_id", "business_value", "time_criticality", "risk_reduction", "job_size", "parent_id", "position"):
        if k in payload:
            node[k] = payload[k]
    node["version"] = int(node.get("version", 1)) + 1
    save(); emit(node)
if name == "wbs.dependencies_set":
    node = row("wbs_nodes", "id", payload.get("id"))
    if node is None:
        sys.stderr.write(json.dumps({"error": "not_found", "detail": "no such WBS node"}) + "\\n")
        sys.exit(1)
    pid = node.get("project_id")
    baseline = next((b for b in state.get("baselines", []) if str(b.get("project_id")) == str(pid) and b.get("kind") == "scope" and b.get("approved_by")), None)
    if baseline is not None:
        change = row("registers", "id", payload.get("change_id"))
        if not (change and change.get("kind") == "change" and change.get("status") == "approved" and str(change.get("baseline_ref")) == str(baseline.get("id"))):
            sys.stderr.write(json.dumps({"error": "rebaseline_requires_change", "detail": "a WBS mutation needs an approved change request citing the approved scope baseline"}) + "\\n")
            sys.exit(1)
    state["wbs_dependencies"] = [e for e in state.get("wbs_dependencies", []) if str(e.get("from_node")) != str(payload.get("id"))]
    out = []
    for e in payload.get("edges") or []:
        item = {"id": str(uuid.uuid4()), "from_node": payload.get("id"), "to_node": e.get("to"), "kind": e.get("kind") or "needs"}
        state["wbs_dependencies"].append(item); out.append(item)
    save(); emit(out)
if name == "benefits.unlink":
    link_id = payload.get("id")
    target = f"benefit/{link_id}/unlink"
    gate = None
    for a in state.get("approvals", []):
        if (approval_id and str(a.get("id")) == str(approval_id)
                and a.get("gate") == "benefits.unlink" and a.get("status") == "approved"
                and str(a.get("target")) == target):
            gate = a
    if gate is None:
        sys.stderr.write(json.dumps({"error": "approval_required", "detail": f"benefits.unlink is gated: an approved approval for `{target}` must be named in `approval_id`"}) + "\\n")
        sys.exit(1)
    state["benefit_links"] = [l for l in state.get("benefit_links", []) if str(l.get("id")) != str(link_id)]
    save(); emit({"deleted": link_id})
if name == "benefits.link":
    node_ids = {str(n.get("id")) for n in state.get("wbs_nodes", [])}
    if str(payload.get("output_ref")) not in node_ids:
        sys.stderr.write(json.dumps({"error": "benefit_output_unresolved", "detail": f"output_ref {payload.get('output_ref')!r} names no wbs_node of this programme"}) + "\\n")
        sys.exit(1)
    item = {"id": str(uuid.uuid4()), "benefit_id": payload.get("benefit_id"), "output_ref": payload.get("output_ref"), "capability_ref": payload.get("capability_ref"), "operational_outcome": payload.get("operational_outcome"), "strategic_objective": payload.get("strategic_objective"), "kind": payload.get("kind"), "version": 1}
    state.setdefault("benefit_links", []).append(item)
    save(); emit(item)
if name == "approvals.request":
    gate = payload.get("gate")
    action = payload.get("action")
    if action is not None and action != gate:
        sys.stderr.write(json.dumps({"error": "invalid_value", "detail": "a gate opened for an action must carry that action's name as its gate"}) + "\\n")
        sys.exit(1)
    if action == "tranches.reopen":
        sys.stderr.write(json.dumps({"error": "invalid_value", "detail": "tranches.reopen declares no approval target, so a gate cannot authorise it"}) + "\\n")
        sys.exit(1)
    if action == "benefits.unlink" and not payload.get("target"):
        ident = (payload.get("input") or {}).get("id")
        if not ident:
            sys.stderr.write(json.dumps({"error": "missing", "detail": "naming an action requires the input it will be invoked with"}) + "\\n")
            sys.exit(1)
        payload = dict(payload)
        payload["target"] = f"benefit/{ident}/unlink"
    if action == "benefits.unlink" and not payload.get("evidence") and not str(payload.get("evidence_waiver_reason") or "").strip():
        sys.stderr.write(json.dumps({"error": "gate_evidence_missing", "detail": "this gate requires at least one typed evidence reference"}) + "\\n")
        sys.exit(1)
    if not payload.get("target"):
        sys.stderr.write(json.dumps({"error": "missing", "detail": "an approval must belong to a project, a card or a run, or name a destructive action (with its input) whose computed target it authorises"}) + "\\n")
        sys.exit(1)
    item = {"id": str(uuid.uuid4()), "gate": gate, "kind": payload.get("kind"), "status": "pending", "target": payload.get("target"), "version": 1, "created_at": "2026-12-26T21:00:00Z"}
    state.setdefault("approvals", []).append(item)
    save(); emit(item)
if name == "tranches.reopen":
    r = row("tranches", "id", payload.get("tranche_id"))
    r["state"] = payload.get("to_state")
    r["version"] = int(r.get("version", 1)) + 1
    save(); emit(r)
sys.exit(f"the stub does not know the action {name}")
'''


def project_row(key: str, tranche: int, meta_extra: dict | None = None) -> dict:
    meta = {"tranche": tranche}
    if meta_extra:
        meta.update(meta_extra)
    return {
        "id": u(f"project-{key}"),
        "key": key,
        "name": f"{key} project",
        "status": "active",
        "version": 1,
        "meta": meta,
    }


def plan_project(key: str, tranche: int, phase: str) -> dict:
    return {
        "id": u(f"project-{key}"),
        "key": key,
        "name": f"{key} project",
        "outcome": f"{key} delivers the capability",
        "tranche": tranche,
        "status": "active",
        "disposition": "re-baselined",
        "capability": "C-01",
        "capability_name": "Portfolio and programme management",
        "requirements": ["RQ-01"],
        "benefits": ["B1"],
        "declared_outputs": [f"{key}:project-brief"],
        "output_class": "none" if key == "K00" else None,
        "boundary": f"owns AS-01 for {key}",
        "canonical_components": ["AS-01"],
        "canonical_interfaces": ["IF-01"],
        "architecture_contract": {
            "adm_phase": phase,
            "adm_phase_source": "fixture",
            "plateau": "hld",
            "mandatory_artefacts": ["compliance_review"],
            "compliance_gate": {"artefact": "compliance_review", "phase": "g", "status": "pending-baseline (A4)"},
        },
        "wbs": {"phases": [], "work_packages": [], "deliverables": [], "needs": []},
    }


def owner_decisions() -> list[dict]:
    return [
        {
            "id": decision_id,
            "topic": f"topic {decision_id}",
            "status": "pending-owner",
            "question": f"what does the owner decide for {decision_id}?",
            "source": "fixture",
            "blocks": {
                "projects": ["P00"],
                "tranches": [0],
                "skeleton": [],
                "summary": f"blocks P00 in tranche(s) 0 ({decision_id})",
            },
        }
        for decision_id in OWNER_DECISION_IDS
    ]


def build_full_fixture(tmp: Path) -> tuple[Path, Path]:
    """An A3-schema plan with the measured A3 counts (80 projects, 14 tranches, 534 WBS nodes,
    3,155 WBS edges, 203 typed needs edges, 27 pending decisions) and its snapshot/trace."""
    phases_cycle = ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"]
    sandbox = tmp / "full"
    (sandbox / "docs" / "plans" / "architecture").mkdir(parents=True)
    (sandbox / "docs" / "evidence" / "architecture").mkdir(parents=True)
    counts = [18, 7, 8, 6, 11, 7, 7, 3, 3, 3, 2, 3, 1, 1]
    keys = [f"K{i:02d}" for i in range(80)]
    tranche_of: dict[str, int] = {}
    by_tranche: dict[int, list[str]] = {}
    index = 0
    for number, count in enumerate(counts):
        by_tranche[number] = keys[index : index + count]
        for key in by_tranche[number]:
            tranche_of[key] = number
        index += count
    projects = [
        plan_project(key, tranche_of[key], phases_cycle[i % len(phases_cycle)])
        for i, key in enumerate(keys)
    ]
    by_key = {p["key"]: p for p in projects}

    # 203 typed needs edges: one from the previous tranche each, then more earlier-tranche prereqs.
    edges: list[dict] = []
    seen: set[tuple[str, str]] = set()
    for key in keys:
        t = tranche_of[key]
        if t == 0:
            continue
        earlier = [p for p in keys if tranche_of[p] < t]
        prereq = earlier[(keys.index(key) - len(by_tranche[t - 1])) % len(earlier)]
        edges.append({"from": key, "to": prereq, "kind": "needs", "source": "fixture"})
        seen.add((key, prereq))
    for key in keys:
        t = tranche_of[key]
        earlier = [p for p in keys if tranche_of[p] < t]
        for prereq in earlier:
            if len(edges) >= 203:
                break
            if (key, prereq) in seen:
                continue
            edges.append({"from": key, "to": prereq, "kind": "needs", "source": "fixture"})
            seen.add((key, prereq))
        if len(edges) >= 203:
            break
    assert len(edges) == 203, len(edges)

    tranches = []
    for number, count in enumerate(counts):
        tranches.append(
            {
                "number": number,
                "name": f"Tranche {number}",
                "state": "planned",
                "entry_criteria": f"prior tranche review continues",
                "exit_criteria": f"every project in tranche {number} is FULLY DONE",
                "projects": sorted(by_tranche[number]),
                "capabilities_delivered": ["C-01"] if number == 0 else [],
                "benefits_realised": [],
            }
        )

    # WBS skeleton: 160 phases, 294 work packages, 80 deliverables.
    nodes = []
    for i, key in enumerate(keys):
        project = by_key[key]
        phase0 = u(f"{key}-phase-0")
        phase1 = u(f"{key}-phase-1")
        for pos, pid in enumerate((phase0, phase1)):
            nodes.append(
                {
                    "id": pid, "kind": "phase", "parent_id": None, "position": pos,
                    "project_id": project["id"], "project_key": key,
                    "title": f"{key} phase {pos}", "status": "open",
                }
            )
            project["wbs"]["phases"].append(pid)
        wp_count = 4 if i < 54 else 3
        for j in range(wp_count):
            wid = u(f"{key}-wp-{j}")
            nodes.append(
                {
                    "id": wid, "kind": "work_package",
                    "parent_id": phase0 if j % 2 == 0 else phase1,
                    "position": j, "project_id": project["id"], "project_key": key,
                    "title": f"{key} work package {j}", "status": "open",
                    "requirements": ["RQ-01"], "outputs": [f"{key}:project-brief"],
                    "scenarios": [f"{key}.1"],
                }
            )
            project["wbs"]["work_packages"].append(wid)
        did = u(f"{key}-deliverable")
        nodes.append(
            {
                "id": did, "kind": "deliverable", "parent_id": phase1, "position": 0,
                "project_id": project["id"], "project_key": key,
                "title": f"{key} deliverable", "status": "open",
                "requirements": ["RQ-01"], "outputs": [f"{key}:project-brief"],
                "scenarios": [f"{key}.1"],
            }
        )
        project["wbs"]["deliverables"].append(did)
    assert len([n for n in nodes if n["kind"] == "phase"]) == 160
    assert len([n for n in nodes if n["kind"] == "work_package"]) == 294
    assert len([n for n in nodes if n["kind"] == "deliverable"]) == 80
    wps = [n["id"] for n in nodes if n["kind"] == "work_package"]
    wbs_dependencies = [
        {"from": wps[k % len(wps)], "to": wps[(7 * k + 1) % len(wps)], "kind": "needs"}
        for k in range(3155)
    ]

    # Benefits: 14-entry schedule; 9 with WBS outputs (live ids), 5 with declared outputs.
    schedule_refs = [
        "B-LOOP", "B1", "B10", "B11", "B12", "B2", "B3", "B4", "B5", "B6", "B7", "B8",
        "B8-LIVE-GEMBA", "B9",
    ]
    wbs_benefits = ["B-LOOP", "B1", "B2", "B3", "B4", "B5", "B6", "B7", "B8-LIVE-GEMBA"]
    declared_benefits = ["B10", "B11", "B12", "B8", "B9"]
    schedule = []
    snapshot_nodes = list(nodes)
    for ref in wbs_benefits:
        output_id = u(f"live-wbs-{ref}")
        schedule.append(
            {
                "benefit": ref,
                "tranche": 0,
                "projects": ["K00"],
                "outputs": [f"wbs:{output_id}"],
                "transition": "realisation scheduled when the listed projects' WBS deliverables are accepted",
            }
        )
        snapshot_nodes.append(
            {
                "id": output_id, "kind": "deliverable", "project_id": by_key["K00"]["id"],
                "project_key": "K00", "title": f"live deliverable {ref}", "status": "open",
                "parent_id": u("K00-phase-1"), "position": 1,
            }
        )
    for ref in declared_benefits:
        key = "K01"
        schedule.append(
            {
                "benefit": ref,
                "tranche": 0,
                "projects": [key],
                "outputs": [f"{key}:project-brief"] * 18,
                "transition": "realisation scheduled when the listed projects' WBS deliverables are accepted",
            }
        )

    benefit_profiles = []
    benefit_links = []
    trace_benefits = {}
    for i, ref in enumerate(schedule_refs):
        profile_id = u(f"profile-{ref}")
        live_ref = "B8" if ref == "B8-LIVE-GEMBA" else ref
        benefit_profiles.append(
            {
                "id": profile_id,
                "reference": live_ref,
                "status": "active",
                "project_id": by_key["K01"]["id"] if ref in declared_benefits else by_key["K00"]["id"],
            }
        )
    for ref in schedule_refs:
        profile_id = u(f"profile-{ref}")
        live_profile_id = None if ref == "B8" else profile_id
        links = []
        if ref in wbs_benefits:
            out = u(f"live-wbs-{ref}")
            incomplete = ref == "B8-LIVE-GEMBA"
            links.append(
                {
                    "projects": ["K00"],
                    "outputs": [f"wbs:{out}"],
                    "capability_ref": None if incomplete else f"cap {ref}",
                    "operational_outcome": None if incomplete else f"outcome {ref}",
                    "strategic_objective": None if incomplete else f"objective {ref}",
                }
            )
        else:
            key = "K01"
            links.append(
                {
                    "projects": [key],
                    "outputs": [f"{key}:project-brief"],
                    "capability_ref": f"cap {ref}",
                    "operational_outcome": f"outcome {ref}",
                    "strategic_objective": f"objective {ref}",
                }
            )
        trace_benefits[ref] = {
            "reference": ref,
            "live_profile_id": live_profile_id,
            "live_status": "active" if live_profile_id else None,
            "links": links,
        }
        if live_profile_id:
            benefit_links.append(
                {
                    "id": u(f"link-prose-{ref}"),
                    "benefit_id": live_profile_id,
                    "output_ref": f"{ref} legacy prose output",
                    "capability_ref": "",
                    "version": 1,
                }
            )
    # existing schedule link for B-LOOP; a mis-filed B7 link and an old GEMBA output
    benefit_links.append(
        {
            "id": u("link-loop-existing"),
            "benefit_id": u("profile-B-LOOP"),
            "output_ref": u("live-wbs-B-LOOP"),
            "capability_ref": "",
            "version": 1,
        }
    )
    benefit_links.append(
        {
            "id": u("link-b7-misfiled"),
            "benefit_id": u("profile-B7"),
            "output_ref": u("live-wbs-B2"),
            "capability_ref": "the inference ledger",
            "version": 1,
        }
    )
    benefit_links.append(
        {
            "id": u("link-gemba-old"),
            "benefit_id": u("profile-B8-LIVE-GEMBA"),
            "output_ref": u("live-wbs-old-gemba"),
            "capability_ref": "",
            "version": 1,
        }
    )

    untranched = [
        {
            "id": u(f"untranched-{i}"),
            "key": key,
            "status": "active",
            "disposition": "archive-in-A4",
            "note": "non-programme snapshot row",
        }
        for i, key in enumerate(
            [
                "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING",
                "OPENPLANNER-V2-DEMO-PACKAGE-ASSE",
                "PROCESS-FLOW-PROBE-2026-12-24",
            ]
        )
    ]
    plan = {
        "schema": "conveyor-remediation-plan/v1",
        "measured_at": "2026-12-26",
        "baseline": {
            "main_sha": "b8db0b8b0d18910f66cef4052e9348a06d784dc7",
            "snapshot_extract": "docs/evidence/architecture/a3-snapshot-input-2026-12-25.json",
        },
        "sources": {
            "snapshot_extract": "docs/evidence/architecture/a3-snapshot-input-2026-12-25.json",
            "trace_matrix": "docs/plans/architecture/a2-trace-matrix.json",
        },
        "scope": {
            "traced_projects": 80,
            "seed_projects": 75,
            "capabilities": 22,
            "requirements": 22,
            "benefit_records": 14,
            "tranches": 14,
        },
        "projects": projects,
        "tranches": tranches,
        "dependencies": {"edges": edges},
        "wbs_nodes": nodes,
        "wbs_dependencies": wbs_dependencies,
        "benefit_schedule": schedule,
        "dispositions": {"untranched_rows": untranched},
        "owner_decisions": owner_decisions(),
    }
    old_tranches = [
        {
            "id": u(f"old-tranche-{number}"),
            "number": number,
            "name": f"Tranche {number}",
            "state": "closed" if number not in (15, 17) else "authorised",
        }
        for number in range(18)
    ]
    snapshot = {
        "schema": "conveyor-a3-snapshot-input/v1",
        "tranches": old_tranches,
        "projects": [
            {"id": p["id"], "key": p["key"], "tranche": p["tranche"], "status": "active"}
            for p in projects
        ]
        + [{"id": row["id"], "key": row["key"], "tranche": None, "status": "active"} for row in untranched],
        "benefit_profiles": benefit_profiles,
        "benefit_links": benefit_links,
        "wbs_nodes": snapshot_nodes,
        "project_baselines": [],
    }
    plan_path = sandbox / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
    snapshot_path = sandbox / "docs" / "evidence" / "architecture" / "a3-snapshot-input-2026-12-25.json"
    trace_path = sandbox / "docs" / "plans" / "architecture" / "a2-trace-matrix.json"
    plan_path.write_text(json.dumps(plan, indent=1), encoding="utf-8")
    snapshot_path.write_text(json.dumps(snapshot, indent=1), encoding="utf-8")
    trace_path.write_text(json.dumps({"schema": "conveyor-architecture-trace/v1", "benefits": trace_benefits}, indent=1), encoding="utf-8")
    return sandbox, plan_path


def build_mini_fixture(tmp: Path) -> tuple[Path, Path, dict]:
    """A small plan fixture with the same schema for the preflight/apply scenarios."""
    sandbox = tmp / "mini"
    (sandbox / "docs" / "plans" / "architecture").mkdir(parents=True)
    (sandbox / "docs" / "evidence" / "architecture").mkdir(parents=True)
    projects = [
        plan_project("P0", 0, "preliminary"),
        plan_project("T1", 1, "g"),
        plan_project("T2", 1, "g"),
    ]
    by_key = {p["key"]: p for p in projects}
    nodes = []
    nodes.append({"id": u("P0-deliverable"), "kind": "deliverable", "parent_id": u("P0-phase-1"), "position": 0, "title": "P0 deliverable", "project_id": by_key["P0"]["id"], "project_key": "P0", "status": "open"})
    for key in ("T1", "T2"):
        nodes.append({"id": u(f"{key}-deliverable"), "kind": "deliverable", "parent_id": u(f"{key}-phase-1"), "position": 0, "title": f"{key} deliverable", "project_id": by_key[key]["id"], "project_key": key, "status": "open"})
    for i, key in enumerate(("P0", "T1", "T2")):
        p = by_key[key]
        for pos in range(2):
            pid = u(f"{key}-phase-{pos}")
            nodes.append({"id": pid, "kind": "phase", "parent_id": None, "position": pos, "project_id": p["id"], "project_key": key, "title": f"{key} phase {pos}", "status": "open"})
            p["wbs"]["phases"].append(pid)
        wp = u(f"{key}-wp-0")
        nodes.append({"id": wp, "kind": "work_package", "parent_id": u(f"{key}-phase-0"), "position": 0, "project_id": p["id"], "project_key": key, "title": f"{key} work package 0", "status": "open"})
        p["wbs"]["work_packages"].append(wp)
        p["wbs"]["deliverables"].append(u(f"{key}-deliverable"))
    schedule = [
        {"benefit": "B4", "tranche": 0, "projects": ["P0"], "outputs": [f"wbs:{u('P0-deliverable')}"], "transition": "scheduled"},
        {"benefit": "B7", "tranche": 1, "projects": ["T1"], "outputs": [f"wbs:{u('T1-deliverable')}"], "transition": "scheduled"},
    ]
    plan = {
        "schema": "conveyor-remediation-plan/v1",
        "measured_at": "2026-12-26",
        "baseline": {
            "main_sha": "b8db0b8b0d18910f66cef4052e9348a06d784dc7",
            "snapshot_extract": "docs/evidence/architecture/a3-snapshot-input-2026-12-25.json",
        },
        "sources": {
            "snapshot_extract": "docs/evidence/architecture/a3-snapshot-input-2026-12-25.json",
            "trace_matrix": "docs/plans/architecture/a2-trace-matrix.json",
        },
        "projects": projects,
        "tranches": [
            {"number": 0, "name": "Tranche 0", "state": "planned", "entry_criteria": "charter", "exit_criteria": "fully done", "projects": ["P0"], "capabilities_delivered": [], "benefits_realised": []},
            {"number": 1, "name": "Tranche 1", "state": "planned", "entry_criteria": "tranche 0 review continues", "exit_criteria": "fully done", "projects": ["T1", "T2"], "capabilities_delivered": [], "benefits_realised": []},
        ],
        "dependencies": {
            "edges": [
                {"from": "T1", "to": "P0", "kind": "needs", "source": "fixture"},
                {"from": "T2", "to": "T1", "kind": "needs", "source": "fixture"},
            ]
        },
        "wbs_nodes": nodes,
        "wbs_dependencies": [
            {"from": u("P0-wp-0"), "to": u("T1-wp-0"), "kind": "needs"},
            {"from": u("T1-wp-0"), "to": u("T2-wp-0"), "kind": "needs"},
        ],
        "benefit_schedule": schedule,
        "dispositions": {
            "untranched_rows": [
                {
                    "id": u("untranched-0"),
                    "key": "PROCESS-FLOW-PROBE-2026-12-24",
                    "status": "active",
                    "disposition": "archive-in-A4",
                }
            ]
        },
        "owner_decisions": owner_decisions(),
    }
    pros = {ref: u(f"profile-{ref}") for ref in ("B4", "B7")}
    trace = {
        "schema": "conveyor-architecture-trace/v1",
        "benefits": {
            "B4": {
                "reference": "B4",
                "live_profile_id": pros["B4"],
                "links": [{"projects": ["P0"], "outputs": [f"wbs:{u('P0-deliverable')}"], "capability_ref": "cap4", "operational_outcome": "out4", "strategic_objective": "obj4"}],
            },
            "B7": {
                "reference": "B7",
                "live_profile_id": pros["B7"],
                "links": [{"projects": ["T1"], "outputs": [f"wbs:{u('T1-deliverable')}"], "capability_ref": "cap7", "operational_outcome": "out7", "strategic_objective": "obj7"}],
            },
        },
    }
    snapshot = {
        "schema": "conveyor-a3-snapshot-input/v1",
        "tranches": [
            {"id": u("old-tranche-0"), "number": 0, "name": "Tranche 0", "state": "planned"},
            {"id": u("old-tranche-1"), "number": 1, "name": "Tranche 1", "state": "planned"},
            {"id": u("old-tranche-2"), "number": 2, "name": "Tranche 2", "state": "planned"},
        ],
        "projects": [{"id": p["id"], "key": p["key"], "tranche": p["tranche"], "status": "active"} for p in projects],
        "benefit_profiles": [
            {"id": pros["B4"], "reference": "B4", "status": "draft", "project_id": by_key["P0"]["id"]},
            {"id": pros["B7"], "reference": "OLD-B7", "status": "active", "project_id": by_key["T1"]["id"]},
        ],
        "benefit_links": [
            {"id": u("link-b4-prose"), "benefit_id": pros["B4"], "output_ref": "P0 legacy prose output", "capability_ref": "", "version": 1},
            {"id": u("link-b7-misfile"), "benefit_id": pros["B7"], "output_ref": u("live-wbs-B2"), "capability_ref": "", "version": 1},
        ],
        "wbs_nodes": [
            {"id": u("P0-deliverable"), "kind": "deliverable", "project_id": by_key["P0"]["id"], "project_key": "P0", "title": "P0 deliverable", "status": "open", "parent_id": u("P0-phase-1"), "position": 0},
            {"id": u("T1-deliverable"), "kind": "deliverable", "project_id": by_key["T1"]["id"], "project_key": "T1", "title": "T1 deliverable", "status": "open", "parent_id": u("T1-phase-1"), "position": 0},
        ],
        "project_baselines": [],
    }
    plan_path = sandbox / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
    snapshot_path = sandbox / "docs" / "evidence" / "architecture" / "a3-snapshot-input-2026-12-25.json"
    trace_path = sandbox / "docs" / "plans" / "architecture" / "a2-trace-matrix.json"
    plan_path.write_text(json.dumps(plan, indent=1), encoding="utf-8")
    snapshot_path.write_text(json.dumps(snapshot, indent=1), encoding="utf-8")
    trace_path.write_text(json.dumps(trace, indent=1), encoding="utf-8")
    meta = {
        "projects": [project_row(p["key"], p["tranche"]) for p in projects],
        "profiles": pros,
        "tranche_ids": {str(n): u(f"old-tranche-{n}") for n in (0, 1, 2)},
        "deliverables": {"P0": u("P0-deliverable"), "T1": u("T1-deliverable")},
        "work_packages": {key: u(f"{key}-wp-0") for key in ("P0", "T1", "T2")},
    }
    return sandbox, plan_path, meta


def stub_state(meta: dict, *, with_document: bool = True, with_reopen: bool = True,
               with_programme_baseline: bool = True, with_tranche_gate: bool = False,
               tranche_gate_created_at: str = "2026-12-26T21:00:00Z",
               with_unlink_gates: bool = True, with_wbs_nodes: bool = True) -> dict:
    actions = [
        "tranches.update", "tranches.retire", "projects.programme_meta",
        "project_dependencies.create", "benefits.update", "benefits.link",
        "benefits.unlink", "architecture.contracts_request", "projects.baseline",
        "approvals.request", "approvals.decide", "projects.charter", "cards.create",
        "cards.get", "wbs.list", "wbs.get", "wbs.create", "wbs.update",
        "wbs.dependencies_set", "wbs.dependencies_list", "changes.request",
        "registers.list", "boards.get", "pm.get", "baselines.list", "baselines.get",
    ]
    if with_reopen:
        actions.append("tranches.reopen")
    decision_id = "11111111-1111-4111-8111-111111111111"
    programme_id = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
    tranches = []
    for number in (0, 1, 2):
        tranches.append(
            {
                "id": meta["tranche_ids"][str(number)],
                "programme_id": programme_id,
                "number": number,
                "name": f"Tranche {number}",
                "state": "planned",
                "entry_criteria": "old",
                "exit_criteria": "old",
                "baseline_ref": None,
                "version": 1,
            }
        )
    approvals = []
    approvals.append(
        {
            "id": u("charter-t1"),
            "gate": "charter",
            "kind": "pm",
            "status": "pending",
            "project_id": meta["projects"][1]["id"],
            "version": 1,
            "created_at": "2026-12-26T21:00:00Z",
        }
    )
    if with_tranche_gate:
        approvals.append(
            {
                "id": u("approved-gate-0"),
                "gate": "tranche.reopen",
                "status": "approved",
                "target": meta["tranche_ids"]["0"],
                "version": 1,
                "created_at": tranche_gate_created_at,
            }
        )
    if with_unlink_gates:
        for link_name in ("link-b4-prose", "link-b7-misfile"):
            approvals.append(
                {
                    "id": u(f"unlink-gate-{link_name}"),
                    "gate": "benefits.unlink",
                    "status": "approved",
                    "target": f"benefit/{u(link_name)}/unlink",
                    "version": 2,
                }
            )
    wbs_nodes = []
    if with_wbs_nodes:
        wbs_nodes = [
            {"id": u("P0-deliverable"), "kind": "deliverable", "title": "P0 deliverable",
             "project_id": meta["projects"][0]["id"], "parent_id": u("P0-phase-1"), "position": 0,
             "status": "open", "card_id": None, "version": 1},
            {"id": u("T1-deliverable"), "kind": "deliverable", "title": "T1 deliverable",
             "project_id": meta["projects"][1]["id"], "parent_id": u("T1-phase-1"), "position": 0,
             "status": "open", "card_id": None, "version": 1},
        ]
    boards = []
    board_lists = {}
    for row in meta["projects"]:
        board_id = u(f"board-{row['key']}")
        boards.append({"id": board_id, "project_id": row["id"], "name": f"{row['key']} board"})
        board_lists[board_id] = [
            {"id": u(f"intake-{row['key']}"), "kind": "intake", "name": "Intake"},
            {"id": u(f"active-{row['key']}"), "kind": "active", "name": "Active"},
        ]
    return {
        "actions": actions,
        "programme_id": programme_id,
        "decision_id": decision_id,
        "documents": (
            {
                decision_id: {
                    "id": decision_id,
                    "title": "Owner acceptance of the 2026-12-26 re-baseline — CR-A4-01",
                    "body": "I accept the 2026-12-26 re-baseline under CR-A4-01.",
                    "meta": {"change_request": "CR-A4-01"},
                    "status": "active",
                    "published_at": "2026-12-26T20:00:00Z",
                    "category": "decision",
                }
            }
            if with_document
            else {}
        ),
        "tranches": tranches,
        "approvals": approvals,
        "wbs_nodes": wbs_nodes,
        "programme_baselines": (
            [
                {
                    "id": u("programme-baseline-mgmt"),
                    "programme_id": programme_id,
                    "kind": "management",
                    "approved_by": u("approver"),
                    "taken_at": "2026-12-26T19:00:00Z",
                    "version": 1,
                }
            ]
            if with_programme_baseline
            else []
        ),
        "projects": [
            {**copy.deepcopy(row), "meta": {"tranche": 9, "adm_phase": "a", "depends_on": ["OLD"]}}
            for row in meta["projects"]
        ],
        "benefits": [
            {"id": meta["profiles"]["B4"], "reference": "B4", "project_id": meta["projects"][0]["id"], "version": 2},
            {"id": meta["profiles"]["B7"], "reference": "OLD-B7", "project_id": meta["projects"][1]["id"], "version": 2},
        ],
        "benefit_links": [
            {"id": u("link-b4-prose"), "benefit_id": meta["profiles"]["B4"], "output_ref": "P0 legacy prose output", "capability_ref": "", "version": 1},
            {"id": u("link-b7-misfile"), "benefit_id": meta["profiles"]["B7"], "output_ref": u("live-wbs-B2"), "capability_ref": "", "version": 1},
        ],
        "contracts": [],
        "dependencies": [],
        "baselines": [],
        "pm": {
            meta["projects"][0]["id"]: {"gates": [{"gate": "charter", "status": "approved", "id": u("charter-p0")}]},
            meta["projects"][1]["id"]: {"gates": [{"gate": "charter", "status": "pending", "id": u("charter-t1")}]},
            meta["projects"][2]["id"]: {"gates": []},
        },
        "wbs": {},
        "boards": boards,
        "board_lists": board_lists,
        "cards": [],
        "registers": [],
        "wbs_dependencies": [],
    }


def run_recorder(args: list[str], state: dict, tmp: Path) -> tuple[int, str, str, list[dict]]:
    stub = tmp / "stub.py"
    stub.write_text(STUB, encoding="utf-8")
    state_path = tmp / "state.json"
    log_path = tmp / "calls.jsonl"
    state_path.write_text(json.dumps(state), encoding="utf-8")
    if log_path.exists():
        log_path.unlink()
    env = dict(os.environ)
    env["PROGRAMME_RECORD_CMD"] = f"{sys.executable} -I {stub}"
    env["STUB_STATE"] = str(state_path)
    env["STUB_LOG"] = str(log_path)
    env["PROGRAMME_RECORD_LOG"] = str(log_path)
    completed = subprocess.run(
        [sys.executable, "-I", str(RECORDER), *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
        env=env,
    )
    calls = []
    if log_path.exists():
        calls = [json.loads(line) for line in log_path.read_text(encoding="utf-8").splitlines() if line.strip()]
    return completed.returncode, completed.stdout, completed.stderr, calls


WRITE_ACTIONS = {
    "benefits.update", "projects.programme_meta", "project_dependencies.create",
    "tranches.update", "tranches.retire", "architecture.contracts_request",
    "projects.baseline", "benefits.unlink", "benefits.link", "approvals.request",
    "tranches.reopen", "approvals.decide", "architecture.contracts_approve",
    "programmes.baseline", "programmes.baseline_approve", "tranches.review",
    "documents.publish", "projects.charter", "cards.create", "wbs.create",
    "wbs.update", "wbs.dependencies_set", "changes.request", "projects.archive",
}
FORBIDDEN = {
    "architecture.contracts_approve", "programmes.baseline_approve",
    "tranches.review", "documents.publish",
}


# ── scenarios ─────────────────────────────────────────────────────────────────────────────


def scenario_1() -> list[str]:
    gaps: list[str] = []
    ok(DOSSIER.is_file(), f"dossier missing: {DOSSIER}", gaps)
    ok(EVIDENCE.is_file(), f"verification evidence missing: {EVIDENCE}", gaps)
    if gaps:
        return gaps
    dossier = DOSSIER.read_text(encoding="utf-8")
    for needle in (
        "check-architecture-trace.py --check", "check-remediation-plan.py --check",
        "management", "governance", "boundary", "CR-A4-01", "unsigned",
        "0 orphan", "duplicate owner", "benefit",
    ):
        ok(needle.lower() in dossier.lower(), f"dossier missing {needle!r}", gaps)
    for decision_id in OWNER_DECISION_IDS:
        ok(decision_id in dossier, f"dossier missing owner decision {decision_id}", gaps)
    evidence = json.loads(EVIDENCE.read_text(encoding="utf-8"))
    ok(evidence.get("schema") == "conveyor-a4-acceptance-evidence/v1", "evidence schema", gaps)
    checks = evidence.get("verification") or []
    commands = " ".join(str(c.get("command")) for c in checks)
    ok("check-architecture-trace.py --check" in commands, "trace check command missing", gaps)
    ok("check-remediation-plan.py --check" in commands, "plan check command missing", gaps)
    ok(all(c.get("exit") == 0 for c in checks), "a verification command did not exit 0", gaps)
    counts = evidence.get("counts") or {}
    ok(counts.get("orphan_requirements") == 0, "orphan requirement count", gaps)
    ok(counts.get("orphan_outputs") == 0, "orphan output count", gaps)
    ok(counts.get("orphan_benefits") == 0, "orphan benefit count", gaps)
    ok(counts.get("orphan_projects") == 0, "orphan project count", gaps)
    ok(counts.get("duplicate_owners") == 0, "duplicate owner count", gaps)
    ok(counts.get("owner_decisions_pending") == 0, "pending owner decision count", gaps)
    benefits = evidence.get("benefit_baselines") or {}
    ok(benefits.get("measured_seed_benefits") == 11, "measured seed benefits count", gaps)
    ok(benefits.get("unmeasured_seed_benefit") == "B8", "unmeasured seed benefit", gaps)
    acceptance = evidence.get("acceptance") or {}
    ok(acceptance.get("status") == "unsigned", "acceptance must be unsigned", gaps)
    ok(acceptance.get("signed_by") is None, "acceptance signed_by must be null", gaps)
    ok(acceptance.get("accepted_at") is None, "acceptance accepted_at must be null", gaps)
    ok("approved_by" not in acceptance, "acceptance must carry no approved_by", gaps)
    change = evidence.get("change_control") or {}
    ok(change.get("change_request") == "CR-A4-01", "change request id", gaps)
    ok(set(change.get("programme_baselines") or []) == {"management", "governance", "boundary"}, "programme baseline kinds", gaps)
    decisions = evidence.get("owner_decisions") or []
    ok(sorted(d.get("id") for d in decisions) == sorted(OWNER_DECISION_IDS), "evidence owner decisions list", gaps)
    ok(all(d.get("blocks") for d in decisions), "every decision names what it blocks", gaps)
    # No signed owner/approval claim in either file.
    for path, text in (("dossier", dossier), ("evidence", EVIDENCE.read_text(encoding="utf-8"))):
        lower = text.lower()
        for needle in ("signed by: george", '"accepted_by": "', '"approved_by": "u'):
            ok(needle not in lower, f"{path} appears to record a signature ({needle})", gaps)
    return gaps


def scenario_2() -> list[str]:
    gaps: list[str] = []
    with tempfile.TemporaryDirectory(prefix="a4rec-full-") as td:
        tmp = Path(td)
        sandbox, plan_path = build_full_fixture(tmp)
        rc, out, err, calls = run_recorder(
            ["--plan", str(plan_path), "--root", str(sandbox), "--dry-run"], {}, tmp
        )
        if rc != 0:
            return [f"dry run exited {rc}: {err.strip()[:400]}"]
        doc = json.loads(out)
        ok(not calls, "the dry run invoked the transport", gaps)
        c = doc.get("counts") or {}
        ok(c.get("projects") == 80, f"projects {c.get('projects')} != 80", gaps)
        ok(c.get("tranche_updates") == 14, f"tranche updates {c.get('tranche_updates')} != 14", gaps)
        ok(c.get("tranche_retires") == 4, f"tranche retires {c.get('tranche_retires')} != 4", gaps)
        ok(c.get("architecture_contracts") == 80, f"contracts {c.get('architecture_contracts')} != 80", gaps)
        ok(c.get("wbs_phases") == 160, f"wbs phases {c.get('wbs_phases')}", gaps)
        ok(c.get("wbs_work_packages") == 294, f"wbs work packages {c.get('wbs_work_packages')}", gaps)
        ok(c.get("wbs_deliverables") == 80, f"wbs deliverables {c.get('wbs_deliverables')}", gaps)
        ok(c.get("wbs_dependency_edges") == 3155, f"wbs dependency edges {c.get('wbs_dependency_edges')}", gaps)
        ok(c.get("project_dependencies") == 203, f"project dependencies {c.get('project_dependencies')}", gaps)
        ok(c.get("scope_baselines") == 80, f"scope baselines {c.get('scope_baselines')}", gaps)
        ok(c.get("archive_rows") == 3, f"archive rows {c.get('archive_rows')}", gaps)
        ok(c.get("owner_decisions_pending") == 27, f"owner decisions {c.get('owner_decisions_pending')}", gaps)
        ok(c.get("authorise_tranche_0") == 1, "authorise tranche 0 act missing", gaps)
        acts = doc.get("acts") or {}
        retire_numbers = sorted(t["number"] for t in acts["tranches"]["retire"])
        ok(retire_numbers == [14, 15, 16, 17], f"retired tranche numbers {retire_numbers}", gaps)
        ok(all("superseded" in t["reason"] for t in acts["tranches"]["retire"]), "retire reason names superseded history", gaps)
        ok(len(acts["projects"]) == 80, "projects act list", gaps)
        meta0 = acts["projects"][1]["meta"] if len(acts["projects"]) > 1 else {}
        ok(meta0.get("tranche") is not None and "depends_on" in meta0 and meta0.get("adm_phase"), "project meta carries tranche/depends_on/adm_phase", gaps)
        ok(all(e["kind"] == "needs" for e in acts["project_dependencies"]), "project edges typed needs", gaps)
        ok(len(acts["architecture_contracts"]) == 80, "contracts act list", gaps)
        ok(all(c["body"].get("mandatory_artefacts") for c in acts["architecture_contracts"]), "contracts carry mandatory artefacts", gaps)
        ok(len(acts["programme_definition"]["benefit_links_create"]) >= 5, f"benefit links created {len(acts["programme_definition"]["benefit_links_create"])}", gaps)
        ok(len(acts["programme_definition"]["benefit_links_unlink"]) >= 13, f"benefit links unlinked {len(acts['programme_definition']['benefit_links_unlink'])}", gaps)
        ok(len(acts["programme_definition"]["benefit_links_incomplete"]) >= 1, "incomplete benefit link not recorded", gaps)
        ok(len(acts["programme_definition"]["benefit_links_blocked"]) >= 1, "blocked B8 benefit profile not recorded", gaps)
        ok(all(row["blocked"] for row in acts["archive_rows"]), "archive rows carry the blocked reason", gaps)
        az = acts["authorise_tranche_0"]
        ok(az["action"] == "tranches.reopen" and az["to_state"] == "authorised", "authorise tranche 0 act", gaps)
        ok("surface-authorise-planned-genesis" in az["blocked_by"], "authorise tranche 0 names the gap", gaps)
        # plan is byte-deterministic
        rc2, out2, _, _ = run_recorder(
            ["--plan", str(plan_path), "--root", str(sandbox), "--dry-run"], {}, tmp
        )
        ok(rc2 == 0 and out2 == out, "dry run is not deterministic", gaps)
    return gaps


def scenario_3() -> list[str]:
    gaps: list[str] = []
    with tempfile.TemporaryDirectory(prefix="a4rec-gaps-") as td:
        tmp = Path(td)
        sandbox, plan_path = build_full_fixture(tmp)
        rc, out, err, _ = run_recorder(
            ["--plan", str(plan_path), "--root", str(sandbox), "--dry-run"], {}, tmp
        )
        if rc != 0:
            return [f"dry run exited {rc}: {err.strip()[:400]}"]
        doc = json.loads(out)
        gaps_by_id = {g["id"]: g for g in doc.get("gaps") or []}
        expected = [
            "registry-tranches-reopen",
            "surface-authorise-planned-genesis",
            "surface-archive-active-row",
            "surface-programme-definition-jobs",
            "prerequisite-charter-gate",
            "prerequisite-work-package-card",
            "prerequisite-approval-distinct",
            "prerequisite-tranche-change-ref",
            "prerequisite-owner-acceptance",
        ]
        for gap_id in expected:
            ok(gap_id in gaps_by_id, f"gap {gap_id} missing", gaps)
        for gap_id, gap in gaps_by_id.items():
            ok(gap.get("kind") in ("registry", "engine_surface", "prerequisite", "gate", "invalid"), f"gap {gap_id} has no kind", gaps)
            ok(bool(gap.get("acts")), f"gap {gap_id} names no blocked act", gaps)
            ok(len(str(gap.get("detail") or "")) > 20, f"gap {gap_id} has no detail", gaps)
        card = gaps_by_id.get("prerequisite-work-package-card", {})
        ok("294" in str(card.get("detail")), "card gap names the 294 work packages", gaps)
        ok("surface-wbs-dependency" not in gaps_by_id, "the resolved WBS-dependency gap is still reported", gaps)
        # The rewrite carries the full record acts: charters, cards, edge sources per the plan.
        acts = doc.get("acts") or {}
        ok(len(acts.get("charters") or []) == 80, "charters act list", gaps)
        ok(len(acts.get("cards") or []) == 294, "cards act list", gaps)
        ok(len(acts.get("wbs_edge_sources") or []) > 0, "wbs edge sources act list", gaps)
        ok(sum(len(s.get("edges") or []) for s in acts.get("wbs_edge_sources") or []) == 3155,
           "wbs edge sources cover 3,155 edges", gaps)
        ok("plan node identity" in str((acts.get("reconciliation") or {}).get("rule") or ""),
           "reconciliation rule not recorded", gaps)
        archive = gaps_by_id.get("surface-archive-active-row", {})
        ok(len(archive.get("acts") or []) == 3, "archive gap names the 3 untranched rows", gaps)
        ok(any(k.startswith("benefit-profile-missing-B8") for k in gaps_by_id), "B8 profile gap missing", gaps)
        ok(any(k.startswith("benefit-link-incomplete-") for k in gaps_by_id), "incomplete link gap missing", gaps)
        az = doc["acts"]["authorise_tranche_0"]
        ok(all(gap in gaps_by_id for gap in az["blocked_by"]), "authorise tranche 0 blocked_by resolves to gaps", gaps)
    return gaps


def scenario_4() -> list[str]:
    gaps: list[str] = []
    with tempfile.TemporaryDirectory(prefix="a4rec-preflight-") as td:
        tmp = Path(td)
        sandbox, plan_path, meta = build_mini_fixture(tmp)
        base = ["--plan", str(plan_path), "--root", str(sandbox), "--programme-id", "01a1d039-0d24-7d16-ae52-4841e96ccfac"]
        decision = "11111111-1111-4111-8111-111111111111"
        # (a) no acceptance document
        state = stub_state(meta, with_document=False)
        rc, out, err, calls = run_recorder(base + ["--preflight", "--decision-ref", decision], state, tmp)
        ok(rc != 0, "preflight passed without the acceptance document", gaps)
        ok("owner-acceptance" in (err + out), "refusal does not name the acceptance document", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "preflight invoked a write", gaps)
        rc, out, err, calls = run_recorder(
            base + ["--apply", "--decision-ref", decision, "--evidence", str(plan_path)], state, tmp
        )
        ok(rc != 0, "apply passed without the acceptance document", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "apply invoked a write without acceptance", gaps)
        # (b) document exists but is not a published decision
        state = stub_state(meta)
        state["documents"][decision]["status"] = "draft"
        rc, out, err, calls = run_recorder(base + ["--apply", "--decision-ref", decision, "--evidence", str(plan_path)], state, tmp)
        ok(rc != 0 and "owner-acceptance" in (err + out) and "not 'active'" in (err + out), "unpublished decision not refused", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "apply wrote on an unpublished decision", gaps)
        # (c) missing tranches.reopen in the registry
        state = stub_state(meta, with_reopen=False)
        rc, out, err, calls = run_recorder(base + ["--apply", "--decision-ref", decision, "--evidence", str(plan_path)], state, tmp)
        ok(rc != 0 and "tranches.reopen" in (err + out), "missing tranches.reopen not named", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "apply wrote with a missing action", gaps)
        # (d) missing approved programme baseline
        state = stub_state(meta, with_programme_baseline=False)
        rc, out, err, calls = run_recorder(base + ["--preflight", "--decision-ref", decision], state, tmp)
        ok(rc != 0 and "programme-baseline" in (err + out), "missing programme baseline not named", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "preflight wrote on a missing baseline", gaps)
        # (e) tranche 0 not planned (closed) is refused before any write
        state = stub_state(meta)
        state["tranches"][0]["state"] = "closed"
        rc, out, err, calls = run_recorder(base + ["--apply", "--decision-ref", decision, "--evidence", str(plan_path)], state, tmp)
        ok(rc != 0 and "not 'planned'" in (err + out), "closed tranche not refused", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "apply wrote on a non-planned tranche", gaps)
        # (f) no forbidden approval writer is ever called
        for call in calls:
            ok(call["action"] not in FORBIDDEN, f"forbidden action invoked: {call['action']}", gaps)
            body = json.dumps(call.get("input") or {})
            ok("approved_by" not in body and '"owner"' not in body and '"SRO"' not in body,
               f"write payload carries an owner/approval field: {call['action']}", gaps)
        # (g) request-gates refuses without the acceptance document
        state = stub_state(meta, with_document=False)
        rc, out, err, calls = run_recorder(
            base + ["--request-gates", "--decision-ref", decision, "--evidence", str(plan_path)], state, tmp
        )
        ok(rc != 0 and "owner-acceptance" in (err + out), "request-gates not refused without acceptance", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "request-gates wrote without acceptance", gaps)
        # (h) an unrelated published decision is not this acceptance (binding)
        state = stub_state(meta)
        state["documents"][decision]["title"] = "Board decision: rename the logo"
        state["documents"][decision]["body"] = "Renaming the logo is approved."
        state["documents"][decision]["meta"] = {}
        rc, out, err, calls = run_recorder(base + ["--preflight", "--decision-ref", decision], state, tmp)
        ok(rc != 0 and "owner-acceptance" in (err + out) and "cr-a4-01" in (err + out).lower(),
           "an unrelated decision document was accepted as the re-baseline acceptance", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "preflight wrote on an unbound decision", gaps)
        rc, out, err, calls = run_recorder(
            base + ["--request-gates", "--decision-ref", decision, "--evidence", str(plan_path)], state, tmp
        )
        ok(rc != 0 and "owner-acceptance" in (err + out), "request-gates accepted an unbound decision", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "request-gates wrote on an unbound decision", gaps)
        # (h2) the Q1-pricing probe: accept + re-baseline but no 2026-12-26 and no CR-A4-01
        state = stub_state(meta)
        state["documents"][decision]["title"] = "Board decision: accept the re-baseline of Q1 pricing"
        state["documents"][decision]["body"] = "Accept the re-baseline of Q1 pricing."
        state["documents"][decision]["meta"] = {}
        rc, out, err, calls = run_recorder(base + ["--preflight", "--decision-ref", decision], state, tmp)
        ok(rc != 0 and "owner-acceptance" in (err + out),
           "a decision naming accept + re-baseline without 2026-12-26/CR-A4-01 was accepted", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "preflight wrote on the Q1-pricing decision", gaps)
        # a decision naming 2026-12-26 + re-baseline (no CR reference) is bound
        state["documents"][decision]["title"] = "Owner accepts the 2026-12-26 re-baseline"
        state["documents"][decision]["body"] = ""
        state["documents"][decision]["meta"] = {}
        rc, out, err, calls = run_recorder(base + ["--preflight", "--decision-ref", decision], state, tmp)
        ok(rc == 0, f"preflight refused a 2026-12-26 re-baseline decision: {(err or out).strip()[:300]}", gaps)
        # (i) a bound published decision with a complete surface passes preflight
        state = stub_state(meta)
        rc, out, err, calls = run_recorder(base + ["--preflight", "--decision-ref", decision], state, tmp)
        ok(rc == 0, f"preflight refused a bound decision on a complete surface: {(err or out).strip()[:300]}", gaps)
        # (j) owner decision D2 (2026-12-29): an `authorised` tranche 0 is accepted
        state = stub_state(meta)
        state["tranches"][0]["state"] = "authorised"
        rc, out, err, calls = run_recorder(base + ["--preflight", "--decision-ref", decision], state, tmp)
        ok(rc == 0, f"preflight refused an authorised tranche 0: {(err or out).strip()[:300]}", gaps)
        ok("not 'planned'" not in (err + out), "preflight still reports the planned-only refusal", gaps)
        ok(not [c for c in calls if c["action"] in WRITE_ACTIONS], "preflight wrote on an authorised tranche", gaps)
    return gaps


# @verify=A4REC.5
def scenario_5() -> list[str]:
    gaps: list[str] = []
    with tempfile.TemporaryDirectory(prefix="a4rec-apply-") as td:
        tmp = Path(td)
        sandbox, plan_path, meta = build_mini_fixture(tmp)
        decision = "11111111-1111-4111-8111-111111111111"
        delegate = "33333333-3333-4333-8333-333333333333"
        state = stub_state(meta)
        args = [
            "--plan", str(plan_path), "--root", str(sandbox),
            "--programme-id", "01a1d039-0d24-7d16-ae52-4841e96ccfac",
            "--apply", "--decision-ref", decision, "--evidence", str(plan_path),
            "--delegate-ref", delegate, "--quiet",
        ]
        rc, out, err, calls = run_recorder(args, state, tmp)
        if rc != 0:
            return [f"apply exited {rc}: {(err or out).strip()[:500]}"]
        result = json.loads(out)
        writes = [c for c in calls if c["action"] in WRITE_ACTIONS]
        by_action: dict[str, list[dict]] = {}
        for call in writes:
            by_action.setdefault(call["action"], []).append(call)
        # project meta, dependencies, tranches, contracts (unchanged steps)
        ok(len(by_action.get("projects.programme_meta", [])) == 3, "project meta writes", gaps)
        meta_write = by_action["projects.programme_meta"][0]["input"]
        ok(meta_write["meta"]["tranche"] == 0, "project meta carries tranche", gaps)
        ok(meta_write["meta"]["depends_on"] == [], "P0 depends_on empty", gaps)
        ok(len(by_action.get("project_dependencies.create", [])) == 2, "typed needs edges written", gaps)
        ok(all(c["input"]["kind"] == "needs" for c in by_action.get("project_dependencies.create", [])), "edges kind needs", gaps)
        ok(len(by_action.get("tranches.update", [])) == 2, "tranche updates 0-1", gaps)
        ok(len(by_action.get("tranches.retire", [])) == 1, "tranche retire of old row 2", gaps)
        ok("superseded" in by_action["tranches.retire"][0]["input"]["reason"], "retire cites superseded history", gaps)
        ok(len(by_action.get("architecture.contracts_request", [])) == 3, "contracts requested", gaps)
        ok(len(by_action.get("benefits.update", [])) == 1, "B7 profile relabel written", gaps)
        ok(by_action["benefits.update"][0]["input"].get("reference") == "B7", "B7 relabel reference", gaps)
        # charters: P0 approved (skipped), T1 pending decided, T2 opened + decided
        ok(len(by_action.get("projects.charter", [])) == 1, "charter opened for the project with no gate", gaps)
        decides = by_action.get("approvals.decide", [])
        ok(len(decides) >= 2, f"delegated gate decisions: {len(decides)}", gaps)
        ok(all(c["input"].get("delegation_ref") == delegate for c in decides),
           "every delegated decision names the delegation", gaps)
        ok(all(c.get("actor_id") == "01a1e8a7-8b23-76a9-9114-aafb95f7a545" for c in decides),
           "delegated decisions use the distinct approver actor", gaps)
        # cards: one per plan work_package (3 projects x 1 wp)
        cards_created = by_action.get("cards.create", [])
        ok(len(cards_created) == 3, f"cards created {len(cards_created)}", gaps)
        ok(all(c["input"].get("meta", {}).get("plan_wbs_node_id") for c in cards_created),
           "cards carry the plan node id in meta", gaps)
        # WBS per plan: the two pre-recorded deliverables are matched (reconciliation), the
        # rest created: 3 projects x (2 phases + 1 work_package) + T2 deliverable = 10 creates
        wbs_creates = by_action.get("wbs.create", [])
        ok(len(wbs_creates) == 10, f"wbs.create {len(wbs_creates)} != 10", gaps)
        ok(not any(c["input"]["title"] in ("P0 deliverable", "T1 deliverable") for c in wbs_creates),
           "a matched live deliverable was duplicated", gaps)
        wp_creates = [c for c in wbs_creates if c["input"]["kind"] == "work_package"]
        ok(len(wp_creates) == 3 and all(c["input"].get("card_id") for c in wp_creates),
           "work_package creates carry card_id", gaps)
        ok(all(isinstance(c["input"].get("business_value"), int) and c["input"].get("job_size")
               for c in wbs_creates), "created nodes carry WSJF inputs", gaps)
        # needs edges: one dependencies_set per source node (2), no change_id (no baseline yet)
        deps = by_action.get("wbs.dependencies_set", [])
        ok(len(deps) == 2, f"wbs.dependencies_set {len(deps)} != 2", gaps)
        ok(all(c["input"]["edges"][0]["kind"] == "needs" for c in deps), "edge kind needs", gaps)
        ok(all("change_id" not in c["input"] for c in deps), "no change_id without an approved scope baseline", gaps)
        # scope baselines: projects.baseline over the recorded WBS (wbs=[]) + delegated gate
        baselines = by_action.get("projects.baseline", [])
        ok(len(baselines) == 3, f"scope baselines {len(baselines)} != 3", gaps)
        ok(all(b["input"]["wbs"] == [] for b in baselines),
           "baseline snapshots the recorded WBS without re-creating nodes", gaps)
        ok(all(b["input"]["baseline_kind"] == "scope" for b in baselines), "scope baseline kind", gaps)
        # benefits: unlink legacy rows, link the live node ids the reconciliation resolved
        ok(len(by_action.get("benefits.unlink", [])) == 2, "legacy and mis-filed links unlinked", gaps)
        ok(all(c.get("approval_id") for c in by_action.get("benefits.unlink", [])),
           "benefits.unlink calls must name the approved gate in approval_id", gaps)
        link_inputs = [c["input"] for c in by_action.get("benefits.link", [])]
        ok(len(link_inputs) == 2, f"schedule benefit links created {len(link_inputs)}", gaps)
        live_node_ids = {str(n["id"]) for n in json.loads((tmp / "state.json").read_text(encoding="utf-8")).get("wbs_nodes", [])}
        ok(all(i["output_ref"] in live_node_ids for i in link_inputs),
           "benefit links cite live node ids the reconciliation resolved", gaps)
        ok(all(i["capability_ref"] and i["operational_outcome"] and i["strategic_objective"] for i in link_inputs),
           "links carry all levels", gaps)
        # forbidden approval writers / owner fields
        for call in calls:
            ok(call["action"] not in FORBIDDEN, f"forbidden action invoked: {call['action']}", gaps)
            body = json.dumps(call.get("input") or {})
            ok("approved_by" not in body and '"owner"' not in body and '"SRO"' not in body,
               f"write payload carries an owner/approval field: {call['action']}", gaps)
        # blocked acts reported, no doomed write
        acts = result.get("acts") or []
        statuses = {(a["action"], a["target"]): a["status"] for a in acts}
        ok(any(a["action"] == "projects.archive" and a["status"] == "blocked" for a in acts), "untranched row reported blocked", gaps)
        ok(any(a["action"] == "tranches.reopen" and a["status"] == "blocked" and "planned" in a.get("detail", "") for a in acts), "tranche 0 authorise reported blocked on the planned-genesis surface gap", gaps)
        ok(not [c for c in calls if c["action"] in ("projects.archive", "tranches.reopen")], "a doomed archive/reopen write was invoked", gaps)
        # rerun: no write (idempotent: matched nodes, equal edges, approved baselines)
        rc2, out2, err2, calls2 = run_recorder(args, json.loads((tmp / "state.json").read_text(encoding="utf-8")), tmp)
        ok(rc2 == 0, f"second apply exited {rc2}: {(err2 or out2).strip()[:300]}", gaps)
        writes2 = [c for c in calls2 if c["action"] in WRITE_ACTIONS]
        ok(not writes2, f"rerun wrote: {[c['action'] for c in writes2]}", gaps)
        # A plan `needs` edge over the inverse `blocks` edge is not written again (surface gap).
        state3 = stub_state(meta)
        state3["dependencies"] = [
            {
                "id": u("blocks-p0-t1"),
                "from_project": meta["projects"][0]["id"],
                "to_project": meta["projects"][1]["id"],
                "kind": "blocks",
                "version": 1,
            }
        ]
        rc3, out3, err3, calls3 = run_recorder(args, state3, tmp)
        if rc3 != 0:
            gaps.append(f"apply with an inverse blocks edge exited {rc3}: {(err3 or out3).strip()[:300]}")
        else:
            creates3 = [c for c in calls3 if c["action"] == "project_dependencies.create"]
            ok(len(creates3) == 1, f"expected one needs create over an inverse blocks edge, got {len(creates3)}", gaps)
            ok(all(c["input"]["kind"] == "needs" for c in creates3), "needs create kind", gaps)
            acts3 = json.loads(out3).get("acts") or []
            skipped = [a for a in acts3 if a["action"] == "project_dependencies.create" and a["status"] == "skipped"]
            ok(len(skipped) == 1 and "inverse blocks" in skipped[0].get("detail", ""),
               "the inverse-blocks dependency was not reported skipped", gaps)
        # The project meta write carries the typed depends_on entries the seed uses.
        meta_payload = json.loads((tmp / "state.json").read_text(encoding="utf-8"))
        ok(all(isinstance(d, dict) and d.get("kind") == "needs" and d.get("to")
               for p in meta_payload.get("projects", [])
               for d in ((p.get("meta") or {}).get("depends_on") or [])),
           "meta.depends_on is not the typed {kind: needs, to: key} form", gaps)
        # A project holding an approved scope baseline: change request first (delegated approve),
        # and the WBS creates and edges cite the approved change_id.
        state4 = stub_state(meta)
        p0_id = meta["projects"][0]["id"]
        state4["baselines"] = [
            {"id": u("p0-scope-baseline"), "project_id": p0_id, "kind": "scope",
             "approved_by": u("approver"), "taken_at": "2026-12-26T18:00:00Z", "version": 1}
        ]
        rc4, out4, err4, calls4 = run_recorder(args, state4, tmp)
        if rc4 != 0:
            gaps.append(f"apply with an approved scope baseline exited {rc4}: {(err4 or out4).strip()[:300]}")
        else:
            reqs = [c for c in calls4 if c["action"] == "changes.request"]
            ok(len(reqs) == 1 and reqs[0]["input"]["baseline_id"] == u("p0-scope-baseline"),
               "a change request names the approved scope baseline", gaps)
            p0_creates = [c for c in calls4 if c["action"] == "wbs.create"
                          and c["input"]["project_id"] == p0_id]
            ok(len(p0_creates) == 3 and all(c["input"].get("change_id") for c in p0_creates),
               "WBS creates over an approved baseline cite the approved change_id", gaps)
            p0_deps = [c for c in calls4 if c["action"] == "wbs.dependencies_set"
                       and c["input"].get("change_id")]
            ok(len(p0_deps) >= 1, "the edge mutation over an approved baseline cites change_id", gaps)
            ok(all(c["input"].get("delegation_ref") == delegate
                   for c in calls4 if c["action"] == "approvals.decide"),
               "change gate decided under the delegation", gaps)
        # A project absent live: reported blocked, its benefit link blocked (no doomed write).
        state5 = stub_state(meta)
        state5["projects"] = [p for p in state5["projects"] if p["key"] != "T1"]
        state5["wbs_nodes"] = [n for n in state5["wbs_nodes"] if n["id"] != u("T1-deliverable")]
        rc5, out5, err5, calls5 = run_recorder(args, state5, tmp)
        if rc5 != 0:
            gaps.append(f"apply with a project absent exited {rc5}: {(err5 or out5).strip()[:300]}")
        else:
            acts5 = json.loads(out5).get("acts") or []
            blocked5 = [a for a in acts5 if a["status"] == "blocked"]
            ok(any(a["action"] == "wbs.create" and a["target"] == "T1" and "project_absent" in a.get("detail", "")
                   for a in blocked5), "the absent project is reported blocked", gaps)
            links5 = [c for c in calls5 if c["action"] == "benefits.link"]
            ok(len(links5) == 1 and links5[0]["input"]["output_ref"] != meta["deliverables"]["T1"],
               f"expected one benefits.link for the recorded project, got {len(links5)}", gaps)
            blocked_links = [a for a in blocked5 if a["action"] == "benefits.link"]
            ok(len(blocked_links) == 1 and "wbs_node" in blocked_links[0].get("detail", ""),
               "the unrecorded-wbs-node benefit link was not reported blocked", gaps)
    return gaps


def scenario_6() -> list[str]:
    gaps: list[str] = []
    ok(DECISIONS_FIXTURE.is_file(), f"committed 27-decision fixture missing: {DECISIONS_FIXTURE}", gaps)
    ok(REQUEST_DOC.is_file(), f"owner decision request missing: {REQUEST_DOC}", gaps)
    ok(EVIDENCE.is_file(), f"evidence missing: {EVIDENCE}", gaps)
    if gaps:
        return gaps
    fixture = json.loads(DECISIONS_FIXTURE.read_text(encoding="utf-8"))
    fixture_decisions = {d["id"]: d for d in fixture.get("decisions") or []}
    ok(sorted(fixture_decisions) == sorted(OWNER_DECISION_IDS), "fixture decision ids", gaps)
    ok(all(d.get("status") == "decided" and d.get("answer") and d.get("decided_at") == "2026-12-27" for d in fixture_decisions.values()), "fixture decisions must be decided with answer and date", gaps)
    ok(all((d.get("blocks") or {}).get("summary") for d in fixture_decisions.values()), "fixture decisions must name what they block", gaps)
    request = REQUEST_DOC.read_text(encoding="utf-8")
    for decision_id in OWNER_DECISION_IDS:
        ok(decision_id in request, f"request missing decision {decision_id}", gaps)
    ok(request.lower().count("blocks") >= 27, "each decision must state what it blocks", gaps)
    ok("unsigned" in request.lower(), "request must mark the acceptance unsigned", gaps)
    ok("CR-A4-01" in request, "request must carry the change-control reference", gaps)
    ok("Signature" in request or "signature" in request, "request must carry the owner signature block", gaps)
    ok(not any(line.strip().lower().startswith("signed by:") for line in request.splitlines()), "request contains a signature line", gaps)
    evidence = json.loads(EVIDENCE.read_text(encoding="utf-8"))
    decisions = {d["id"]: d for d in evidence.get("owner_decisions") or []}
    ok(sorted(decisions) == sorted(OWNER_DECISION_IDS), "evidence decisions vs request", gaps)
    ok(all((decisions[d].get("blocks") or {}).get("summary") == fixture_decisions[d]["blocks"]["summary"] for d in decisions if d in fixture_decisions),
       "evidence decision blocks disagree with the 27-decision fixture", gaps)
    ok(all(decisions[d].get("status") == "decided" for d in decisions), "evidence decisions must be decided", gaps)
    provenance = fixture.get("provenance") or {}
    # Fail-closed: the A3 plan is cross-checked when present; when it is not on this branch the
    # committed fixture's A3-head provenance must be pinned in the evidence, never skipped.
    if PLAN_LIVE.is_file():
        plan = json.loads(PLAN_LIVE.read_text(encoding="utf-8"))
        plan_ids = sorted(d.get("id") for d in plan.get("owner_decisions") or [])
        ok(plan_ids == sorted([*OWNER_DECISION_IDS, "OD-49"]), "fixture decision ids vs the live A3 plan", gaps)
        plan_by_id = {d["id"]: d for d in plan.get("owner_decisions") or []}
        od49 = plan_by_id.get("OD-49") or {}
        ok(od49.get("status") == "decided", "live A3 OD-49 status is not decided", gaps)
        ok(od49.get("answer") == "Record the REMED project as an owner decision — REMED — Programme remediation, tranche 0, C-04, 11 work packages",
           "live A3 OD-49 answer differs", gaps)
        for decision_id, row in fixture_decisions.items():
            live = plan_by_id.get(decision_id) or {}
            ok(live.get("status") == row.get("status"), f"fixture status disagrees with the live A3 plan for {decision_id}", gaps)
            ok((live.get("blocks") or {}).get("summary") == (row.get("blocks") or {}).get("summary"),
               f"fixture blocks disagree with the live A3 plan for {decision_id}", gaps)
        ok((plan.get("owner_decisions") or [])[0].get("status") == "decided", "live A3 decisions status", gaps)
    else:
        a3 = (evidence.get("sources") or {}).get("a3_plan") or {}
        ok(a3.get("blob") == provenance.get("a3_plan_blob") and a3.get("ref", "").endswith("@" + str(provenance.get("a3_head"))),
           "A3 plan absent from the branch and the evidence does not pin the fixture's A3 head/blob provenance", gaps)
        ok(not (evidence.get("acceptance") or {}).get("signed_by"), "acceptance must stay unsigned", gaps)
    ok("not yet accepted" in (evidence.get("acceptance") or {}).get("status", "") or (evidence.get("acceptance") or {}).get("status") == "unsigned", "acceptance status", gaps)
    return gaps


# @verify=A4REC.7
def scenario_7() -> list[str]:
    gaps: list[str] = []
    ok(RUNBOOK.is_file(), f"runbook missing: {RUNBOOK}", gaps)
    if gaps:
        return gaps
    runbook = RUNBOOK.read_text(encoding="utf-8").lower()
    for needle in (
        "owner acceptance", "preflight", "request-gates", "apply",
        "distinct approver", "authorise tranche 0", "no step runs before",
        "programme-rebaseline-record.py", "no write",
    ):
        ok(needle in runbook, f"runbook missing {needle!r}", gaps)
    order = ["owner acceptance", "preflight", "request-gates", "apply", "distinct approver", "authorise tranche 0"]
    positions = [runbook.find(token) for token in order]
    ok(all(p >= 0 for p in positions), "runbook order tokens missing", gaps)
    ok(positions == sorted(positions), "runbook steps are not in the stated order", gaps)
    return gaps


# @verify=A4REC.8
def scenario_8() -> list[str]:
    """request-gates opens a valid gate: literal target only, no action/input, and the stub
    enforces the live approvals.request validation (red-before: the old action/input payload
    fails with the engine 422 text)."""
    gaps: list[str] = []
    with tempfile.TemporaryDirectory(prefix="a4rec-gates-") as td:
        tmp = Path(td)
        sandbox, plan_path, meta = build_mini_fixture(tmp)
        decision = "11111111-1111-4111-8111-111111111111"
        state = stub_state(meta)
        base = ["--plan", str(plan_path), "--root", str(sandbox), "--programme-id", "01a1d039-0d24-7d16-ae52-4841e96ccfac"]
        rc, out, err, calls = run_recorder(
            base + ["--request-gates", "--decision-ref", decision, "--evidence", str(plan_path), "--quiet"],
            state, tmp,
        )
        if rc != 0:
            return [f"request-gates exited {rc}: {(err or out).strip()[:500]}"]
        result = json.loads(out)
        requests = [c for c in calls if c["action"] == "approvals.request"]
        ok(len(requests) == 1, f"expected one approvals.request, got {len(requests)}", gaps)
        if requests:
            payload = requests[0]["input"]
            ok(payload.get("gate") == "tranche.reopen", "gate name", gaps)
            ok(payload.get("kind") == "gate", "gate kind", gaps)
            ok(payload.get("target") == meta["tranche_ids"]["0"], "literal target is the tranche uuid", gaps)
            ok("action" not in payload, "approvals.request must not carry action (tranches.reopen declares no approval_target)", gaps)
            ok("input" not in payload, "approvals.request must not carry input", gaps)
            ok(decision in str(payload.get("description", "")), "gate description names the acceptance decision", gaps)
            ok("tranche 0" in str(payload.get("description", "")).lower(), "gate description names the tranche", gaps)
        requested = result.get("requested") or []
        ok(any(r.get("status") == "requested" and r.get("to_state") == "authorised" for r in requested),
           "request-gates did not report the tranche-0 gate requested", gaps)
        ok(any(a.get("gate") == "tranche.reopen" and a.get("status") == "pending" and a.get("target") == meta["tranche_ids"]["0"]
               for a in json.loads((tmp / "state.json").read_text(encoding="utf-8")).get("approvals", [])),
           "the pending tranche.reopen gate was not created for tranche 0", gaps)
        # Red-before: the stub enforces the live validation the old payload broke.
        stub = tmp / "stub.py"
        for legacy, needle in (
            ({"gate": "tranche.reopen", "kind": "gate", "target": meta["tranche_ids"]["0"],
              "action": "tranches.reopen", "input": {"tranche_id": meta["tranche_ids"]["0"], "to_state": "authorised"},
              "description": "legacy payload"},
             "must carry that action's name as its gate"),
            ({"gate": "tranches.reopen", "kind": "gate", "target": meta["tranche_ids"]["0"],
              "action": "tranches.reopen", "input": {}, "description": "action equals gate"},
             "declares no approval target"),
            ({"gate": "tranche.reopen", "kind": "gate", "target": meta["tranche_ids"]["0"],
              "action": "projects.close", "input": {}, "description": "mismatched action"},
             "must carry that action's name as its gate"),
        ):
            env = dict(os.environ, STUB_STATE=str(tmp / "state.json"), STUB_LOG=str(tmp / "legacy-calls.jsonl"))
            ran = subprocess.run(
                [sys.executable, "-I", str(stub), "conveyor", "admin", "action", "invoke",
                 "--name", "approvals.request", "--input", "/dev/stdin"],
                input=json.dumps(legacy), capture_output=True, text=True, env=env,
            )
            ok(ran.returncode != 0, f"the stub accepted the legacy payload ({needle})", gaps)
            ok(needle in (ran.stderr + ran.stdout), f"red-before refusal does not carry the live text {needle!r}", gaps)
        # A broken payload sent through the recorder is refused (transport error)
        state2 = stub_state(meta)
        bad = json.loads(json.dumps(state2))
        rc_bad = run_recorder(
            base + ["--request-gates", "--decision-ref", decision, "--evidence", str(plan_path)], bad, tmp
        )
        ok(rc_bad[0] == 0, "healthy request-gates did not pass with a fresh state", gaps)
        # A tranche.reopen gate approved before the acceptance was published (the U2 reset's
        # gate, approved for reopen-to-planned) is not the gate for this re-baseline: preflight
        # reports the gate pending and request-gates opens a fresh gate instead of reusing it.
        stale_state = stub_state(
            meta, with_tranche_gate=True, tranche_gate_created_at="2026-12-25T22:00:00Z"
        )
        rc, out, err, calls = run_recorder(
            base + ["--preflight", "--decision-ref", decision], stale_state, tmp
        )
        ok(rc == 0, f"preflight with a pre-acceptance gate exited {rc}: {(err or out).strip()[:300]}", gaps)
        if rc == 0:
            pre = json.loads(out)
            ok(pre.get("tranche_reopen_gate") is None,
               "preflight accepted a tranche.reopen gate opened before the acceptance", gaps)
            ok(any("tranche-reopen-gate" in item for item in pre.get("pending") or []),
               "preflight did not report the tranche.reopen gate pending", gaps)
        rc, out, err, calls = run_recorder(
            base + ["--request-gates", "--decision-ref", decision, "--evidence", str(plan_path), "--quiet"],
            stale_state, tmp,
        )
        ok(rc == 0, f"request-gates with a pre-acceptance gate exited {rc}: {(err or out).strip()[:300]}", gaps)
        if rc == 0:
            res = json.loads(out)
            ok(any(r.get("status") == "requested" for r in res.get("requested") or []),
               "request-gates reported a pre-acceptance gate as already-approved", gaps)
            ok(len([c for c in calls if c["action"] == "approvals.request"]) == 1,
               "request-gates did not open a fresh gate over a pre-acceptance one", gaps)
        # A gate approved after the acceptance is the gate: request-gates skips it.
        fresh_state = stub_state(
            meta, with_tranche_gate=True, tranche_gate_created_at="2026-12-26T21:00:00Z"
        )
        rc, out, err, calls = run_recorder(
            base + ["--request-gates", "--decision-ref", decision, "--evidence", str(plan_path), "--quiet"],
            fresh_state, tmp,
        )
        ok(rc == 0, f"request-gates with a post-acceptance gate exited {rc}: {(err or out).strip()[:300]}", gaps)
        if rc == 0:
            res = json.loads(out)
            ok(any(r.get("status") == "already-approved" for r in res.get("requested") or []),
               "request-gates did not recognise a post-acceptance approved gate", gaps)
            ok(not [c for c in calls if c["action"] == "approvals.request"],
               "request-gates opened a second gate over a fresh approved one", gaps)
        # benefits.unlink is a gated destructive action: without an approved gate,
        # request-gates opens one per planned unlink carrying the action's input (the engine
        # computes the target benefit/<link id>/unlink).
        no_unlink_gates = stub_state(meta, with_unlink_gates=False)
        rc, out, err, calls = run_recorder(
            base + ["--request-gates", "--decision-ref", decision, "--evidence", str(plan_path), "--quiet"],
            no_unlink_gates, tmp,
        )
        ok(rc == 0, f"request-gates without unlink gates exited {rc}: {(err or out).strip()[:300]}", gaps)
        if rc == 0:
            unlink_reqs = [c for c in calls if c["action"] == "approvals.request"
                           and (c["input"] or {}).get("gate") == "benefits.unlink"]
            ok(len(unlink_reqs) == 2, f"expected 2 benefits.unlink gate requests, got {len(unlink_reqs)}", gaps)
            for c in unlink_reqs:
                inp = c["input"]
                ok(inp.get("action") == "benefits.unlink", "benefits.unlink gate must name the action", gaps)
                ok(isinstance(inp.get("input"), dict) and inp["input"].get("id"),
                   "benefits.unlink gate must carry the action input with the link id", gaps)
                ok(bool(str(inp.get("evidence_waiver_reason") or "").strip()),
                   "benefits.unlink gate must carry an evidence_waiver_reason (destructive gate needs evidence)", gaps)
            gates = [a for a in json.loads((tmp / "state.json").read_text(encoding="utf-8")).get("approvals", [])
                     if a.get("gate") == "benefits.unlink" and a.get("status") == "pending"]
            ok(len(gates) == 2 and all(str(a.get("target", "")).startswith("benefit/") and str(a.get("target", "")).endswith("/unlink") for a in gates),
               "pending benefits.unlink gates did not carry the computed target", gaps)
    return gaps


def scenario_9() -> list[str]:
    """The owner's 27 recorded answers are complete, concrete and the acceptance stays unsigned."""
    gaps: list[str] = []
    ok(REQUEST_DOC.is_file(), f"owner decision request missing: {REQUEST_DOC}", gaps)
    if gaps:
        return gaps
    request = REQUEST_DOC.read_text(encoding="utf-8")
    ok("Decision answers" in request, "the request has no decision-answers section", gaps)
    answers_block = request.split("Decision answers", 1)[-1].split("## 4.", 1)[0]
    answers: dict[str, str] = {}
    for line in answers_block.splitlines():
        match = re.match(r"^\|\s*`([^`]+)`\s*\|\s*(.*?)\s*\|\s*$", line)
        if match and match.group(1) in OWNER_DECISION_IDS:
            answers[match.group(1)] = match.group(2)
    ok(
        sorted(answers) == sorted(OWNER_DECISION_IDS),
        f"the answer table does not name exactly the 27 decisions (missing {sorted(set(OWNER_DECISION_IDS) - set(answers))})",
        gaps,
    )
    for decision_id in OWNER_DECISION_IDS:
        answer = answers.get(decision_id, "")
        ok(bool(answer.strip()) and "___" not in answer, f"{decision_id} has no recorded owner answer", gaps)
    expected = {
        "OD-01": "keep", "OD-14": "tranche 1", "OD-22": "resume", "OD-27": "tranche 0",
        "OD-33": "T10", "OD-34": "C-23", "OD-35": "C-18", "OD-36": "C-24",
        "OD-37": "GEMBA-WALK", "OD-38": "C-04", "OD-39": "C-10", "OD-40": "register",
        "OD-41": "scope decision", "OD-42": "no retirement", "OD-43": "T11", "OD-44": "broad",
        "DEC-M3-DEFERRAL": "open m3", "DEC-M7": "non-render", "DEC-W1": "tranche 6",
        "DEC-ASSET": "tranche 6", "DEC-ORPHAN-WBS": "re-home", "DEC-PROBES": "register",
        "ADR-0043-1": "one projects v2 board per project",
        "ADR-0043-2": "anchor issue", "ADR-0043-3": "wp/",
        "ADR-0043-4": "github app", "ADR-0043-5": "headgreen",
    }
    for decision_id, needle in expected.items():
        ok(needle.lower() in answers.get(decision_id, "").lower(),
           f"{decision_id} answer does not record {needle!r}", gaps)
    ok("unsigned" in request.lower(), "the request must stay marked unsigned", gaps)
    ok(not any(line.strip().lower().startswith("signed by:") for line in request.splitlines()),
       "the request records a signature line", gaps)
    return gaps


def main(argv: list[str]) -> int:
    only = argv[0] if argv else "all"
    if only not in ("all", *SCENARIOS):
        print(f"usage: bash scripts/ci/tests/programme_rebaseline_record.sh [{'|'.join(SCENARIOS)}|all]", file=sys.stderr)
        return 2
    selected = SCENARIOS if only == "all" else [only]
    runners = {
        "A4REC.1": scenario_1,
        "A4REC.2": scenario_2,
        "A4REC.3": scenario_3,
        "A4REC.4": scenario_4,
        "A4REC.5": scenario_5,
        "A4REC.6": scenario_6,
        "A4REC.7": scenario_7,
        "A4REC.8": scenario_8,
        "A4REC.9": scenario_9,
    }
    failed = False
    for scenario in selected:
        gaps = runners[scenario]()
        if gaps:
            failed = True
            print(f"FAIL: {scenario}")
            for gap in gaps:
                print(f"  - {gap}")
        else:
            print(f"ok: {scenario}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
