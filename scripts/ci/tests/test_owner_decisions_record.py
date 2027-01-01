#!/usr/bin/env python3
"""Scenario tests for the 2026-12-27 owner decisions recorded in-tree (issue #4157).

Run through the harness:
    bash scripts/ci/tests/owner_decisions_record.sh ODREC.1
    ...
    bash scripts/ci/tests/owner_decisions_record.sh all

Scenarios ODREC.1-ODREC.8: the 2026-12-27 owner decisions plus OD-49, the REMED project,
and the A4 dossier 2026-12-29 remeasurement addendum.

Each scenario prints `ok: ODREC.n` on success and `FAIL: ODREC.n` with its gaps on failure.
Offline: reads committed files only; no network, no clock, no database.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
REGISTER = ROOT / "docs/plans/owner-direction-register-2026-12-26.md"
REQUEST = ROOT / "docs/plans/architecture/a4-owner-decision-request-2026-12-26.md"
DECISIONS_DOC = ROOT / "docs/plans/architecture/owner-decisions-2026-12-27.md"
PLAN = ROOT / "docs/plans/architecture/a3-remediation-plan.json"
MATRIX = ROOT / "docs/plans/architecture/a2-trace-matrix.json"
A4_DOSSIER = ROOT / "docs/plans/architecture/a4-acceptance-dossier.md"
MODEL = ROOT / "docs/plans/architecture/capability-model.md"
TRUTH = ROOT / "docs/plans/architecture/a2-truth-pass-2026-12-26.md"
SCENARIOS = ["ODREC.1", "ODREC.2", "ODREC.3", "ODREC.4", "ODREC.5", "ODREC.6", "ODREC.7", "ODREC.8"]
OD49_ID = "OD-49"
OD49_ANSWER = "Record the REMED project as an owner decision — REMED — Programme remediation, tranche 0, C-04, 11 work packages"
OD49_REQUIREMENT = "CR-OD-49: admit the REMED — Programme remediation project (tranche 0, capability C-04, 11 work packages) into the A3 plan"
REMED_STREAMS = [
    (0, "branch-model", "Branch and merge hierarchy (ADR 0044)"),
    (1, "lineage", "Work-package PR lineage (ADR 0043)"),
    (2, "board", "Programme board and truth surface"),
    (3, "titles", "Readable work-package and task titles"),
    (4, "rulesets", "Merge-queue ruleset HEADGREEN"),
    (5, "studio", "Studio programme plan"),
    (6, "decisions-record", "Owner decisions and A4 re-baseline record"),
    (7, "claude-setup", "Claude Code setup"),
    (8, "seed", "Seed, ledger and issue registry"),
    (9, "wave2", "Wave-2 acceptance truth"),
    (10, "reaudit", "Re-audit of claimed and closed units"),
]
REMED_NS = "41572027-0000-5000-8000-000000000001"

ANSWERS = {
 "OD-01": "Keep GEMBA-WALK in scope, tranche 0",
 "OD-14": "Confirm M2 in tranche 1 (C-02)",
 "OD-22": "Resume M6 in tranche 3",
 "OD-27": "Confirm the five ARCH-* projects in tranche 0",
 "OD-33": "Keep SAFe 6.0 conformance under T10, tranche 4",
 "OD-34": "New capability C-23 (research)",
 "OD-35": "Fold Strategy contract into M8 / C-18",
 "OD-36": "New capability C-24 (HR staffing)",
 "OD-37": "Fold conversation surface / principal presence into GEMBA-WALK",
 "OD-38": "Own project under C-04 (prompt-parts loop)",
 "OD-39": "Fold marketing/GTM core into M4 / C-10",
 "OD-40": "Register all architecture companion items",
 "OD-41": "Record conveyor-replaces-fr/n8n/kanban/w2v as an in-tree scope decision",
 "OD-42": "No retirement — MinIO stays in scope (REVERSES the A3-recorded retire disposition; the record must carry the reversal)",
 "OD-43": "Record tenant-only licences, map to T11 / C-07",
 "OD-44": "Confirm broad MCP grant surface (narrowing declined)",
 "DEC-M3-DEFERRAL": "Open M3 now — needs its own design/requirements session (precondition); prior sales implementation re-architected",
 "DEC-M7": "Narrow M7 to non-render (video/render deferred until M5V proves parity)",
 "DEC-W1": "Build W1 in tranche 6",
 "DEC-ASSET": "Build ASSET in tranche 6",
 "DEC-ORPHAN-WBS": "Re-home the 9 orphan phases to owning project M5V (owner-confirmed 2026-12-27)",
 "DEC-PROBES": "Register the 3 untranched snapshot rows as projects (need tranche, WBS and owner — derive from A3 and flag for confirmation)",
 "ADR-0043-1": "One Projects v2 board per project",
 "ADR-0043-2": "Required work-package anchor issue",
 "ADR-0043-3": "wp/<project-key>-<wp8>-<slug> branch convention",
 "ADR-0043-4": "GitHub App org Projects permission",
 "ADR-0043-5": "Merge queue HEADGREEN/build-1 + Claude architect agent signs ADR adoption",
}
OD50_ID = "OD-50"
OD50_ANSWER = "As its own project"
DECIDED_ODS = [k for k in ANSWERS if k.startswith("OD-")] + [OD49_ID, OD50_ID]
REGISTER_ANSWERS = {**ANSWERS, OD49_ID: OD49_ANSWER, OD50_ID: OD50_ANSWER}
DECIDED_AT = {"OD-50": "2026-12-31"}  # every other decision: 2026-12-27


def ok(condition: bool, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


def load_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def section_table(text: str, heading: str) -> dict[str, str]:
    """Rows of the first markdown table after a heading: first cell -> second cell."""
    m = re.search(rf"(?ms)^{re.escape(heading)}.*?\n(.*?)(?=^## |\Z)", text)
    if not m:
        return {}
    rows: dict[str, str] = {}
    for line in m.group(1).splitlines():
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 2 and cells[0] and not set(cells[0]) <= set("-| "):
            key = cells[0].strip("`").strip()
            rows[key] = cells[1]
    return rows


def scenario_1() -> list[str]:
    """The 29 owner decisions (27 answers + OD-49 + OD-50) are recorded decided with their date."""
    gaps: list[str] = []
    for path in (REGISTER, REQUEST, DECISIONS_DOC, PLAN):
        ok(path.is_file(), f"missing {path.relative_to(ROOT)}", gaps)
    if gaps:
        return gaps
    plan = load_json(PLAN)
    decisions = {d["id"]: d for d in plan.get("owner_decisions") or []}
    ok(sorted(decisions) == sorted(REGISTER_ANSWERS), "plan owner_decisions ids differ from the 29", gaps)
    for did, answer in REGISTER_ANSWERS.items():
        d = decisions.get(did) or {}
        ok(d.get("status") == "decided", f"{did}: plan status is {d.get('status')!r}", gaps)
        ok(d.get("answer") == answer, f"{did}: plan answer differs from the owner answer", gaps)
        ok(d.get("decided_at") == DECIDED_AT.get(did, "2026-12-27"), f"{did}: plan decided_at is {d.get('decided_at')!r}", gaps)

    register = REGISTER.read_text(encoding="utf-8")
    reg_rows = {}
    for line in register.splitlines():
        if line.startswith("| OD-"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) == 9:
                reg_rows[cells[0]] = cells
    ok(len(reg_rows) == 50, f"register has {len(reg_rows)} rows, expected 50", gaps)
    for did in DECIDED_ODS:
        ok((reg_rows.get(did) or [""] * 9)[8] == "decided", f"{did}: register confirm is not decided", gaps)
    for did, cells in reg_rows.items():
        if did not in DECIDED_ODS:
            ok(cells[8] == "-", f"{did}: record-derived row confirm is {cells[8]!r}", gaps)
    reg_s3 = section_table(register, "## 3. Owner decisions")
    ok("2026-12-27" in register, "register does not carry the 2026-12-27 date", gaps)
    for did, answer in REGISTER_ANSWERS.items():
        ok(reg_s3.get(did) == answer, f"{did}: register §3 answer missing or different", gaps)

    request = REQUEST.read_text(encoding="utf-8")
    req_answers = section_table(request, "Decision answers")
    for did, answer in ANSWERS.items():
        ok(req_answers.get(did) == answer, f"{did}: request answer missing or different", gaps)
    ok("unsigned" in request.lower(), "request must keep the acceptance unsigned", gaps)
    ok(not any(line.strip().lower().startswith("signed by:") for line in request.splitlines()),
       "request contains a signature line", gaps)

    matrix = load_json(MATRIX)
    m_ods = {o["id"]: o for o in matrix.get("owner_directions") or []}
    for did in DECIDED_ODS:
        o = m_ods.get(did) or {}
        ok(o.get("state") == "decided" and o.get("confirm") == "decided",
           f"{did}: matrix owner direction is not decided", gaps)
        ok(o.get("answer") == REGISTER_ANSWERS[did], f"{did}: matrix answer differs", gaps)
        ok(o.get("decided_at") == DECIDED_AT.get(did, "2026-12-27"), f"{did}: matrix decided_at differs", gaps)

    truth = TRUTH.read_text(encoding="utf-8")
    for did in DECIDED_ODS:
        ok(f"| {did} | decided |" in truth, f"{did}: truth pass row is not decided", gaps)
    return gaps


def scenario_2() -> list[str]:
    """The A3 plan carries the structural consequences and the plan checker exits 0."""
    gaps: list[str] = []
    plan = load_json(PLAN)
    decisions = {d["id"]: d for d in plan.get("owner_decisions") or []}
    ok(all(d.get("status") == "decided" for d in decisions.values()),
       "not all plan owner_decisions are decided", gaps)
    ok(plan.get("after", {}).get("owner_decisions_pending") == 0,
       "after.owner_decisions_pending is not 0", gaps)

    matrix = load_json(MATRIX)
    caps = matrix.get("capabilities") or {}
    for cid in ("C-23", "C-24"):
        ok(cid in caps, f"{cid} missing from the trace matrix", gaps)
    blocks = {b["subject"] for b in plan["solution_blocks"]["capabilities"]}
    for cid in ("C-23", "C-24"):
        ok(cid in blocks, f"{cid} missing from the plan capability solution blocks", gaps)

    projects = {e["key"]: e for e in plan["projects"]}
    pp = projects.get("PROMPT-PARTS")
    ok(pp is not None and pp.get("capability") == "C-04", "PROMPT-PARTS is not a C-04 project", gaps)
    probes = {
        "BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING": ("C-10", 0),
        "OPENPLANNER-V2-DEMO-PACKAGE-ASSE": ("C-04", 4),
        "PROCESS-FLOW-PROBE-2026-12-24": ("C-04", 8),
    }
    for key, (cap, tranche) in probes.items():
        e = projects.get(key)
        ok(e is not None, f"{key} is not registered as a project", gaps)
        if e:
            ok(e.get("capability") == cap, f"{key}: capability {e.get('capability')!r} != {cap}", gaps)
            ok(e.get("tranche") == tranche, f"{key}: tranche {e.get('tranche')!r} != {tranche}", gaps)
    ok(projects.get("RESEARCH", {}).get("capability") == "C-23", "RESEARCH is not a C-23 project", gaps)

    orphan = plan["dispositions"]["orphan_phases"]
    ok(len(orphan) == 9, "orphan phase dispositions are not 9", gaps)
    ok(all(r.get("disposition") == "re-homed" and r.get("owning_project") == "M5V" for r in orphan),
       "orphan phases are not re-homed to M5V", gaps)
    ok((decisions.get("DEC-ORPHAN-WBS") or {}).get("confirmed_owner") == "M5V",
       "DEC-ORPHAN-WBS does not record the owner-confirmed M5V", gaps)
    m7 = projects.get("M7") or {}
    ok("non-render" in str(m7.get("outcome") or "").lower(), "M7 outcome does not record the non-render narrowing", gaps)
    untranched = plan["dispositions"]["untranched_rows"]
    ok(all(r.get("disposition") == "registered-as-project" for r in untranched),
       "untranched rows are not dispositioned registered-as-project", gaps)
    check = subprocess.run([sys.executable, "-I", str(ROOT / "scripts/check-remediation-plan.py"), "--check"],
                           capture_output=True, text=True, cwd=str(ROOT))
    ok(check.returncode == 0, f"check-remediation-plan.py --check exited {check.returncode}: {check.stdout[:200]}", gaps)
    return gaps


def scenario_3() -> list[str]:
    """The capability model and trace matrix reflect the owner answers; the trace checker exits 0."""
    gaps: list[str] = []
    model = MODEL.read_text(encoding="utf-8")
    ok("**C-23**" in model and "**C-24**" in model, "capability-model lacks C-23 or C-24", gaps)
    ok("**24 defined**" in model, "capability-model does not state 24 defined", gaps)
    c11 = [l for l in model.splitlines() if re.match(r"^\|\s*\*\*C-11\*\*\s*\|", l)]
    ok(c11 and "DEFERRED" not in c11[0], "capability-model C-11 still DEFERRED", gaps)
    ok("RESEARCH" in model, "capability-model does not name RESEARCH", gaps)

    matrix = load_json(MATRIX)
    caps = matrix["capabilities"]
    ok(caps["C-11"]["state"] == "active", "C-11 state is not active", gaps)
    for cid in ("C-23", "C-24"):
        cap = caps.get(cid) or {}
        ok(cap.get("canonical_owner") in matrix["projects"], f"{cid}: canonical owner missing", gaps)
        ok(cap.get("requirements"), f"{cid}: no requirement link", gaps)
        ok(any(r.get("capability") == cid for r in matrix["trace"]), f"{cid}: no trace row", gaps)
    ods = {o["id"]: o for o in matrix["owner_directions"]}
    ok(ods["OD-42"]["disposition"] != "retire", "OD-42 disposition is still retire", gaps)
    ok(ods["OD-42"]["disposition"] == "in-scope-architected", "OD-42 is not in-scope-architected", gaps)
    # folds: the named capability project sets include the folded project
    for cid, proj in (("C-18", "M8"), ("C-10", "M4"), ("C-04", "PROMPT-PARTS"), ("C-07", "T11"),
                      ("C-01", "T10"), ("C-24", "GEMBA-WALK")):
        ok(proj in (caps[cid].get("projects") or []), f"{cid} projects omit {proj}", gaps)
    check = subprocess.run([sys.executable, "-I", str(ROOT / "scripts/check-architecture-trace.py"), "--check"],
                           capture_output=True, text=True, cwd=str(ROOT))
    ok(check.returncode == 0, f"check-architecture-trace.py --check exited {check.returncode}: {check.stdout[:200]}", gaps)
    return gaps


def scenario_4() -> list[str]:
    """The existing harnesses and the early gate exit 0 at the new counts."""
    gaps: list[str] = []
    for cmd in (
        ["bash", "scripts/ci/tests/remediation_plan.sh", "all"],
        ["bash", "scripts/ci/tests/architecture_trace_matrix.sh", "all"],
        ["bash", "scripts/ci/tests/owner_direction_register.sh", "all"],
        ["bash", "scripts/ci/tests/programme_rebaseline_record.sh", "all"],
        ["bash", "scripts/ci/early-gate.sh"],
    ):
        run = subprocess.run(cmd, capture_output=True, text=True, cwd=str(ROOT))
        ok(run.returncode == 0,
           f"{' '.join(cmd)} exited {run.returncode}: {(run.stdout + run.stderr)[-200:]}", gaps)
    return gaps




def scenario_5() -> list[str]:
    """OD-49 — the REMED owner decision of 2026-12-27 is recorded across the records."""
    gaps: list[str] = []
    for path in (REGISTER, DECISIONS_DOC, TRUTH, MATRIX, PLAN):
        ok(path.is_file(), f"missing {path.relative_to(ROOT)}", gaps)
    if gaps:
        return gaps
    doc = DECISIONS_DOC.read_text(encoding="utf-8")
    ok("OD-49" in doc, "owner-decisions record does not carry OD-49", gaps)
    ok("record the REMED project as an owner decision" in doc,
       "owner-decisions record does not carry the owner's verbatim decision", gaps)
    ok("REMED — Programme remediation" in doc, "owner-decisions record does not name the REMED project", gaps)
    ok(f"| `{OD49_ID}` | {OD49_ANSWER} |" in doc, "owner-decisions record does not carry the OD-49 answer row", gaps)

    register = REGISTER.read_text(encoding="utf-8")
    reg = {}
    for line in register.splitlines():
        if line.startswith("| OD-"):
            cells = [c.strip() for c in line.strip().strip("|").split("|")]
            if len(cells) == 9:
                reg[cells[0]] = cells
    ok(len(reg) == 50, f"register has {len(reg)} rows, expected 50", gaps)
    row = reg.get(OD49_ID) or []
    ok(len(row) == 9, "register OD-49 row is missing or malformed", gaps)
    if len(row) == 9:
        ok(row[3] == "new-requirement", f"OD-49 disposition is {row[3]!r}", gaps)
        ok(row[4] == "C-04", f"OD-49 capability is {row[4]!r}", gaps)
        ok(row[5] == "REMED", f"OD-49 project is {row[5]!r}", gaps)
        ok(row[8] == "decided", f"OD-49 confirm is {row[8]!r}", gaps)
        ok(row[2] == OD49_REQUIREMENT, "OD-49 register requirement differs", gaps)
    reg_s3 = section_table(register, "## 3. Owner decisions")
    ok(reg_s3.get(OD49_ID) == OD49_ANSWER, "register §3 OD-49 answer missing or different", gaps)

    truth = TRUTH.read_text(encoding="utf-8")
    ok("| OD-49 | decided | new-requirement | decided |" in truth, "truth pass lacks the OD-49 row", gaps)

    matrix = load_json(MATRIX)
    ods = {o.get("id"): o for o in matrix.get("owner_directions") or []}
    ok(len(ods) == 50, f"matrix owner_directions has {len(ods)} rows, expected 50", gaps)
    ok(sum(1 for o in ods.values() if o.get("state") == "folded") == 32,
       "matrix owner_directions does not keep 32 folded rows", gaps)
    ok(sum(1 for o in ods.values() if o.get("state") == "decided") == 18,
       "matrix owner_directions does not carry 18 decided rows", gaps)
    o49 = ods.get(OD49_ID) or {}
    ok(o49.get("state") == "decided" and o49.get("confirm") == "decided",
       "matrix OD-49 is not decided", gaps)
    ok(o49.get("answer") == OD49_ANSWER, "matrix OD-49 answer differs", gaps)
    ok(o49.get("decided_at") == "2026-12-27", "matrix OD-49 decided_at differs", gaps)
    ok(o49.get("disposition") == "new-requirement", "matrix OD-49 disposition differs", gaps)
    ok(o49.get("requirement") == OD49_REQUIREMENT, "matrix OD-49 requirement differs", gaps)

    check = subprocess.run([sys.executable, "-I", str(ROOT / "scripts/check-architecture-trace.py"), "--check"],
                           capture_output=True, text=True, cwd=str(ROOT))
    ok(check.returncode == 0, f"check-architecture-trace.py --check exited {check.returncode}: {check.stdout[:200]}", gaps)
    return gaps


def scenario_6() -> list[str]:
    """ODREC.6 — REMED is a traced tranche 0 project with 11 deterministic work packages."""
    gaps: list[str] = []
    plan = load_json(PLAN)
    matrix = load_json(MATRIX)
    model = MODEL.read_text(encoding="utf-8")
    projects = {e.get("key"): e for e in plan.get("projects") or []}
    remed = projects.get("REMED")
    ok(remed is not None, "REMED is not a project in the A3 plan", gaps)
    if remed:
        ok(remed.get("capability") == "C-04", f"REMED capability is {remed.get('capability')!r}", gaps)
        ok(remed.get("tranche") == 0, f"REMED tranche is {remed.get('tranche')!r}", gaps)
        ok(remed.get("name") == "Programme remediation", "REMED name differs", gaps)
        ok(remed.get("declared_outputs") == [] and remed.get("output_class") == "none",
           "REMED is not declared output-less (output_class none)", gaps)
        contract = remed.get("architecture_contract") or {}
        ok(contract.get("adm_phase") == "g" and contract.get("plateau") == "hld",
           "REMED architecture contract is not ADM phase g / plateau hld", gaps)
        ok(contract.get("mandatory_artefacts") == ["compliance_review"],
           "REMED mandatory artefacts are not [compliance_review]", gaps)
        ok(remed.get("requirements") == ["RQ-01", "RQ-05", "RQ-11"],
           f"REMED requirements are {remed.get('requirements')!r}", gaps)
        ok(remed.get("benefits") == [], "REMED benefits are not empty", gaps)
    t0 = next((t for t in plan.get("tranches") or [] if t.get("number") == 0), {})
    ok("REMED" in (t0.get("projects") or []), "REMED is not listed in tranche 0 projects", gaps)

    nodes = plan.get("wbs_nodes") or []
    wps = {n.get("id"): n for n in nodes if n.get("project_key") == "REMED" and n.get("kind") == "work_package"}
    phases = [n for n in nodes if n.get("project_key") == "REMED" and n.get("kind") == "phase"]
    deliverables = [n for n in nodes if n.get("project_key") == "REMED" and n.get("kind") == "deliverable"]
    ok(len(wps) == 11, f"REMED work packages: {len(wps)}, expected 11", gaps)
    ok(len(phases) == 2, f"REMED phases: {len(phases)}, expected 2", gaps)
    ok(len(deliverables) == 1, f"REMED deliverables: {len(deliverables)}, expected 1", gaps)
    ns = uuid.UUID(REMED_NS)
    for index, stream, name in REMED_STREAMS:
        wid = str(uuid.uuid5(ns, f"wp-REMED-{stream}"))
        node = wps.get(wid)
        ok(node is not None, f"REMED WP{index} ({stream}) is not the deterministic node {wid}", gaps)
        if node:
            ok(node.get("title") == f"REMED — {name}", f"REMED WP{index} title is {node.get('title')!r}", gaps)
            ok(node.get("scenarios") == [f"REMED.{index + 1}"],
               f"REMED WP{index} scenarios are {node.get('scenarios')!r}", gaps)
            ok("RQ-01" in (node.get("requirements") or []), f"REMED WP{index} lacks the RQ-01 requirement trace", gaps)
    ok(str(uuid.uuid5(ns, "project-REMED")) == (remed or {}).get("id"),
       "REMED project id is not the deterministic uuid5 project-REMED", gaps)
    inventory = {(e.get("id"), e.get("project")) for e in plan.get("scenario_inventory") or []}
    for index in range(11):
        ok((f"REMED.{index + 1}", "REMED") in inventory,
           f"scenario_inventory lacks REMED.{index + 1}", gaps)
    ok(plan.get("scope", {}).get("traced_projects") == 87, "plan scope.traced_projects is not 87", gaps)
    after = plan.get("after") or {}
    ok(after.get("traced_projects") == 87, "after.traced_projects is not 87", gaps)
    ok(after.get("work_packages") == 323, "after.work_packages is not 323", gaps)
    ok(after.get("phases") == 174, "after.phases is not 174", gaps)
    ok(after.get("deliverables") == 87, "after.deliverables is not 87", gaps)
    ok("REMED" in ((plan.get("dispositions") or {}).get("owner_decision_projects") or {}).get("new_projects", []),
       "REMED is not in dispositions.owner_decision_projects.new_projects", gaps)

    ok("REMED" in (matrix.get("projects") or {}), "trace matrix lacks the REMED project", gaps)
    cap = (matrix.get("capabilities") or {}).get("C-04") or {}
    for field in ("projects", "primary_projects", "model_delivered_by"):
        ok("REMED" in (cap.get(field) or []), f"trace matrix C-04 {field} omits REMED", gaps)
    for rid in ("RQ-01", "RQ-05", "RQ-11"):
        ok("REMED" in ((matrix.get("requirements") or {}).get(rid) or {}).get("projects", []),
           f"trace matrix {rid} projects omit REMED", gaps)
    for row in matrix.get("trace") or []:
        if row.get("capability") == "C-04":
            ok("REMED" in (row.get("projects") or []), f"trace row C-04/{row.get('requirement')} omits REMED", gaps)
    ok(matrix.get("scope", {}).get("projects") == 87, "trace matrix scope.projects is not 87", gaps)
    ok("REMED" in model, "capability model does not name REMED", gaps)
    c04_line = next((l for l in model.splitlines() if l.startswith("| **C-04** |")), "")
    ok("REMED" in c04_line, "capability-model C-04 Delivered-by omits REMED", gaps)

    for cmd in (
        [sys.executable, "-I", str(ROOT / "scripts/check-remediation-plan.py"), "--check"],
        [sys.executable, "-I", str(ROOT / "scripts/check-architecture-trace.py"), "--check"],
    ):
        run = subprocess.run(cmd, capture_output=True, text=True, cwd=str(ROOT))
        ok(run.returncode == 0, f"{cmd[-2]} --check exited {run.returncode}: {run.stdout[:200]}", gaps)
    return gaps


def scenario_7() -> list[str]:
    """ODREC.7 — the A4 dossier 2026-12-29 addendum states the remeasured A3 plan counts."""
    gaps: list[str] = []
    plan = load_json(PLAN)
    nodes = plan.get("wbs_nodes") or []
    counts = {
        "projects": len(plan.get("projects") or []),
        "wbs_nodes": len(nodes),
        "phases": sum(1 for n in nodes if n.get("kind") == "phase"),
        "work_packages": sum(1 for n in nodes if n.get("kind") == "work_package"),
        "deliverables": sum(1 for n in nodes if n.get("kind") == "deliverable"),
        "wbs_dependencies": len(plan.get("wbs_dependencies") or []),
        "project_dependencies": len(((plan.get("dependencies") or {}).get("edges")) or []),
        "tranches": len(plan.get("tranches") or []),
        "owner_decisions": len(plan.get("owner_decisions") or []),
    }
    expected = {
        "projects": 87, "wbs_nodes": 584, "phases": 174, "work_packages": 323,
        "deliverables": 87, "wbs_dependencies": 3155, "project_dependencies": 203,
        "tranches": 14, "owner_decisions": 29,
    }
    for key, value in expected.items():
        ok(counts[key] == value, f"plan {key} is {counts[key]}, expected {value}", gaps)
    ok(A4_DOSSIER.is_file(), "A4 acceptance dossier is missing", gaps)
    if A4_DOSSIER.is_file():
        text = A4_DOSSIER.read_text(encoding="utf-8")
        marker = "## 8. Addendum"
        ok(marker in text and "2026-12-29" in text,
           "A4 dossier lacks the dated 2026-12-29 addendum", gaps)
        addendum = text.split(marker, 1)[1].split("## 9. Addendum", 1)[0] if marker in text else ""
        for needle in ("86 projects", "579", "172 phases", "321 work packages", "86 deliverables",
                       "3,155", "203", "14 tranches", "28", "OD-49", "python3 -I",
                       "wbs_nodes", "Counter"):
            ok(needle in addendum, f"A4 dossier addendum missing {needle!r}", gaps)
        marker9 = "## 9. Addendum"
        ok(marker9 in text and "2027-01-01" in text, "A4 dossier lacks the dated 2027-01-01 addendum", gaps)
        latest = text.split(marker9, 1)[1] if marker9 in text else ""
        for needle in ("87 projects", "584", "174 phases", "323 work packages", "87 deliverables",
                       "3155", "203", "owner_decisions 29", "OD-50"):
            ok(needle in latest, f"A4 dossier 2027-01-01 addendum missing {needle!r}", gaps)
        for needle in ("Projects (87)", "Architecture contracts (87)",
                       "WBS skeleton (174 phases, 323 work packages, 87 deliverables) and 87 scope baselines",
                       "the 323 WBS work packages", "323 work_package cards",
                       "87 architecture contract requests", "§8", "§9"):
            ok(needle in text, f"A4 dossier current-state statement missing {needle!r}", gaps)
        for stale in ("Projects (80)", "Architecture contracts (80)", "80 scope baselines",
                      "80 architecture contract requests", "310 work_package"):
            ok(stale not in text, f"A4 dossier still states stale count {stale!r}", gaps)
        ok("historical 2026-12-26" in text, "A4 dossier does not label the 2026-12-26 output historical", gaps)
    check = subprocess.run([sys.executable, "-I", str(ROOT / "scripts/check-remediation-plan.py"), "--check"],
                           capture_output=True, text=True, cwd=str(ROOT))
    ok(check.returncode == 0, f"check-remediation-plan.py --check exited {check.returncode}: {check.stdout[:200]}", gaps)
    return gaps


def scenario_8() -> list[str]:
    """ODREC.8 — the plan checkers and the A4 fixture cross-check are green at 29 decisions."""
    gaps: list[str] = []
    plan = load_json(PLAN)
    decisions = plan.get("owner_decisions") or []
    ok(len(decisions) == 29, f"plan owner_decisions has {len(decisions)}, expected 29", gaps)
    by_id = {d.get("id"): d for d in decisions}
    ok(sorted(by_id) == sorted(REGISTER_ANSWERS),
       "plan owner_decisions ids are not the 27 answered plus OD-49 and OD-50", gaps)
    od49 = by_id.get(OD49_ID) or {}
    ok(od49.get("status") == "decided", f"OD-49 plan status is {od49.get('status')!r}", gaps)
    ok(od49.get("answer") == OD49_ANSWER, "OD-49 plan answer differs from the owner answer", gaps)
    ok(od49.get("decided_at") == "2026-12-27", f"OD-49 plan decided_at is {od49.get('decided_at')!r}", gaps)
    ok(all(d.get("status") == "decided" for d in decisions),
       "not all plan owner_decisions are decided", gaps)
    ok((plan.get("after") or {}).get("owner_decisions_pending") == 0,
       "after.owner_decisions_pending is not 0", gaps)
    projects = {e.get("key"): e for e in plan.get("projects") or []}
    remed = projects.get("REMED") or {}
    ok(remed.get("capability") == "C-04" and remed.get("tranche") == 0,
       "REMED is not a tranche 0 C-04 project", gaps)
    for cmd in (
        [sys.executable, "-I", str(ROOT / "scripts/check-remediation-plan.py"), "--check"],
        [sys.executable, "-I", str(ROOT / "scripts/check-architecture-trace.py"), "--check"],
        ["bash", "scripts/ci/tests/programme_rebaseline_record.sh", "A4REC.6"],
    ):
        run = subprocess.run(cmd, capture_output=True, text=True, cwd=str(ROOT))
        ok(run.returncode == 0,
           f"{' '.join(cmd)} exited {run.returncode}: {(run.stdout + run.stderr)[-200:]}", gaps)
    return gaps


SCENARIO_FUNCS = {
    "ODREC.1": scenario_1,
    "ODREC.2": scenario_2,
    "ODREC.3": scenario_3,
    "ODREC.4": scenario_4,
    "ODREC.5": scenario_5,
    "ODREC.6": scenario_6,
    "ODREC.7": scenario_7,
    "ODREC.8": scenario_8,
}


def main(argv: list[str]) -> int:
    only = argv[1] if len(argv) > 1 else "all"
    if only == "all":
        selected = SCENARIOS
    elif only in SCENARIO_FUNCS:
        selected = [only]
    else:
        print(f"usage: test_owner_decisions_record.py [all|{'|'.join(SCENARIOS)}]", file=sys.stderr)
        return 2
    failures = 0
    for name in selected:
        gaps = SCENARIO_FUNCS[name]()
        if gaps:
            print(f"FAIL: {name}")
            for gap in gaps[:20]:
                print("  - " + gap)
            failures += 1
        else:
            print(f"ok: {name}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
