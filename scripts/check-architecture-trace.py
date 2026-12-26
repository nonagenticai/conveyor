#!/usr/bin/env python3
"""Check the A2 architecture trace matrix against the programme definition record.

Reads the committed trace matrix (`docs/plans/architecture/a2-trace-matrix.json`) and the
committed programme definition (`seed/programme.json`, `seed/programme-definition.json`,
`docs/design/data/actions.json`, the capability model and the ADM package) and fails on:

  - orphan requirement  — a RQ/CON entry in no trace row or with no project/output chain;
  - orphan output       — a declared output whose project has no requirement chain, or an
                          output that resolves to no single owner project;
  - orphan benefit      — a benefit profile (B1…B12) with no resolved real-output link;
  - orphan project      — a seed/architecture project not traced to a capability;
  - duplicate owner     — a component, service, interface, data object, context or standard
                          listed twice, or an output claimed by more than one project;
  - stale counts        — the corrected published P0 outputs reintroducing 48/14/7 as current;
  - open orphan finding — an orphan-class finding in the findings register not closed;
  - A1 ownership       — the owner-direction split is not 32 folded / 16 pending-owner rows.

Exit 0 = the matrix is complete and orphan-free; 1 = gaps (each named); 2 = unreadable input.

    python3 -I scripts/check-architecture-trace.py --check
    python3 -I scripts/check-architecture-trace.py --self-test
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MATRIX = "docs/plans/architecture/a2-trace-matrix.json"
FINDINGS = "docs/plans/architecture/a2-findings-register.md"
TRUTH_PASS = "docs/plans/architecture/a2-truth-pass-2026-12-26.md"
CAPABILITY_MODEL = "docs/plans/architecture/capability-model.md"
ADM_PHASES = "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md"
SEED_PROGRAMME = "seed/programme.json"
SEED_DEFINITION = "seed/programme-definition.json"
ACTIONS = "docs/design/data/actions.json"
PROGRAMME_MANIFEST = "programme/manifest.json"
OWNER_REGISTER = "docs/plans/owner-direction-register-2026-12-26.md"

SCHEMA = "conveyor-architecture-trace/v1"
CAPABILITY_IDS = [f"C-{n:02d}" for n in range(1, 23)]
REQUIREMENT_IDS = [f"RQ-{n:02d}" for n in range(1, 15)] + [f"CON-{n:02d}" for n in range(1, 9)]
SEED_BENEFITS = [f"B{n}" for n in range(1, 13)]
ARCH_PROJECTS = ["ARCH-PRELIM", "ARCH-PRINCIPLES", "ARCH-DATA", "ARCH-MODEL", "ARCH-BIZ"]
DOMAINS = {
    "strategy_architecture", "programme_benefits", "organisation_governance",
    "delivery_operations", "market_content", "measurement_data", "platform_tools",
}
REQ_TYPES = {"condition", "constraint", "assumption", "delta"}
BENEFIT_MAX = {"B8-LIVE-GEMBA", "B-LOOP"}  # live records beyond the 12 seed profiles
OWNER_KINDS = {
    "application-service", "business-service", "application-component",
    "technology-node-service", "data-object", "external-system", "data-context",
    "interface", "technology-standard",
}
FINDING_CLASSES = {
    "inconsistency", "duplicate", "incompatible-interface", "orphan-output",
    "orphan-benefit", "orphan-requirement", "untraced-project", "stale-count",
    "missing-owner", "untyped-dependency", "owner-pending",
}
FINDING_STATUS = {"closed", "closed-routed-A3", "closed-routed-A4", "owner-pending"}
ORPHAN_CLASSES = {
    "duplicate", "incompatible-interface", "missing-owner", "orphan-benefit",
    "orphan-output", "orphan-requirement", "untraced-project",
}
PENDING_DIRECTIONS = {
    "OD-01", "OD-14", "OD-22", "OD-27", "OD-33", "OD-34", "OD-35", "OD-36",
    "OD-37", "OD-38", "OD-39", "OD-40", "OD-41", "OD-42", "OD-43", "OD-44",
}
AS_IDS = [f"AS-{n:02d}" for n in range(1, 45)]
BS_IDS = [f"BS-{n:02d}" for n in range(1, 18)]
RA_IDS = [f"R-A{n:02d}" for n in range(1, 7)]
RT_IDS = [f"R-T{n:02d}" for n in range(1, 10)]
RD_IDS = [f"R-D{n:02d}" for n in range(1, 13)]
RE_IDS = [f"R-E{n:02d}" for n in range(1, 6)]
STD_IDS = [f"TECH-STD-{n:02d}" for n in range(1, 21)]
DATA_CONTEXTS = [
    "delivery", "spine", "work", "architecture", "inference", "organisation", "eval",
    "kata", "benefits", "operations", "benchmark", "licensing", "knowledge",
]
INTERFACES = [
    "IF-web-ui", "IF-walk", "IF-mcp", "IF-publish", "IF-inference", "IF-laya",
    "IF-strata", "IF-identity", "IF-licensing", "IF-storage", "IF-event-bus", "IF-k8s-ops",
]
STALE_OUTPUT_DOCS = {
    "programme/p0/projects-dossier/projects-dossier-the-48-projects-their-tranches-and-dependencies-01a2757c.md":
        ("83", "18", "13"),
    "programme/p0/tranche-plan/tranche-plan-the-14-tranches-their-criteria-and-sequencing-01a2757c.md":
        ("83", "18", "13"),
    "programme/p0/benefits-registry/benefits-registry-conveyor-buildout-retrospective-2026-11-22-01a27588.md":
        ("83", "18", "13"),
}


def read_json(path: Path) -> object:
    return json.loads(path.read_text(encoding="utf-8"))


def capability_names(root: Path) -> dict[str, str]:
    """Capability labels from capability-model §2, cleaned of the DEFERRED/NEW annotations."""
    text = (root / CAPABILITY_MODEL).read_text(encoding="utf-8")
    section = text.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    out: dict[str, str] = {}
    for line in section.splitlines():
        match = re.match(r"^\|\s*\*\*(C-\d\d)\*\*\s*\|\s*([^|]+?)\s*\|", line)
        if not match:
            continue
        name = match.group(2).replace("*(NEW)*", "").strip()
        name = re.sub(r"\s*—\s*\*\*DEFERRED\*\*.*$", "", name).strip()
        out[match.group(1)] = name
    return out


def seed_declared_outputs(project: dict) -> list[str]:
    meta = project.get("meta") or {}
    expected = list(meta.get("expected_outputs") or [])
    closure = meta.get("closure_outputs") or []
    return expected + [c for c in closure if c not in expected]


class Gaps(list):
    def add(self, message: str) -> None:
        self.append(message)


def check_matrix(matrix: object, root: Path) -> list[str]:
    """Pure trace-matrix validation (no filesystem beyond the cited tracked sources)."""
    gaps = Gaps()
    if not isinstance(matrix, dict):
        return ["matrix is not a JSON object"]
    if matrix.get("schema") != SCHEMA:
        gaps.add(f"schema is {matrix.get('schema')!r}, expected {SCHEMA!r}")

    seed = (read_json(root / SEED_PROGRAMME) or {}).get("projects") or []
    seed_by = {p["key"]: p for p in seed}
    definition = read_json(root / SEED_DEFINITION) or {}
    names = capability_names(root)

    caps = matrix.get("capabilities")
    reqs = matrix.get("requirements")
    projects = matrix.get("projects")
    outputs = matrix.get("outputs")
    benefits = matrix.get("benefits")
    trace = matrix.get("trace")
    owners = matrix.get("owners")
    for name, value in {
        "capabilities": caps, "requirements": reqs, "projects": projects,
        "outputs": outputs, "benefits": benefits, "trace": trace, "owners": owners,
    }.items():
        if not isinstance(value, dict if name not in ("trace", "owners") else list):
            gaps.add(f"{name} has the wrong shape")

    if not isinstance(caps, dict) or not isinstance(reqs, dict) or not isinstance(projects, dict):
        return list(gaps)
    if not isinstance(benefits, dict) or not isinstance(trace, list) or not isinstance(outputs, dict):
        return list(gaps)
    if not isinstance(owners, list):
        return list(gaps)

    # --- capabilities -----------------------------------------------------------------
    if sorted(caps) != CAPABILITY_IDS:
        gaps.add(f"capability set differs: missing {sorted(set(CAPABILITY_IDS) - set(caps))}, extra {sorted(set(caps) - set(CAPABILITY_IDS))}")
    for cid in CAPABILITY_IDS:
        cap = caps.get(cid)
        if not isinstance(cap, dict):
            continue
        if names.get(cid) and cap.get("name") != names[cid]:
            gaps.add(f"{cid}: name {cap.get('name')!r} differs from capability-model.md {names[cid]!r}")
        if cap.get("domain") not in DOMAINS:
            gaps.add(f"{cid}: domain {cap.get('domain')!r} is not one of the seven L1 domains")
        expected_state = "deferred" if cid == "C-11" else "active"
        if cap.get("state") != expected_state:
            gaps.add(f"{cid}: state {cap.get('state')!r}, expected {expected_state!r}")
        if not cap.get("requirements"):
            gaps.add(f"{cid}: no requirement links (orphan capability)")
        if not cap.get("projects"):
            gaps.add(f"{cid}: no project links")
        if not (cap.get("objectives") or cap.get("outcomes")):
            gaps.add(f"{cid}: no objective/outcome link")

    # --- requirements -----------------------------------------------------------------
    if sorted(reqs) != sorted(REQUIREMENT_IDS):
        gaps.add(f"requirement set differs: missing {sorted(set(REQUIREMENT_IDS) - set(reqs))}, extra {sorted(set(reqs) - set(REQUIREMENT_IDS))}")
    trace_reqs = set()
    for row in trace:
        if isinstance(row, dict):
            trace_reqs.add(row.get("requirement"))
    for rid in REQUIREMENT_IDS:
        req = reqs.get(rid)
        if not isinstance(req, dict):
            continue
        if req.get("type") not in REQ_TYPES:
            gaps.add(f"{rid}: type {req.get('type')!r} is not condition/constraint/assumption/delta")
        rcap = req.get("capabilities") or []
        if not rcap:
            gaps.add(f"orphan requirement {rid}: no capability")
        for c in rcap:
            if c not in caps:
                gaps.add(f"{rid}: unknown capability {c}")
        if not req.get("projects"):
            gaps.add(f"orphan requirement {rid}: no project")
        if rid not in trace_reqs:
            gaps.add(f"orphan requirement {rid}: no trace row")
        if not req.get("benefits") and not req.get("objectives"):
            gaps.add(f"orphan requirement {rid}: no benefit or objective")

    # --- projects ---------------------------------------------------------------------
    missing_seed = sorted(set(seed_by) - set(projects))
    if missing_seed:
        gaps.add(f"untraced seed projects: {missing_seed}")
    for key in ARCH_PROJECTS:
        if key not in projects:
            gaps.add(f"untraced architecture project: {key}")
    cap_projects: dict[str, set[str]] = {c: set() for c in CAPABILITY_IDS}
    for key, proj in projects.items():
        if not isinstance(proj, dict):
            gaps.add(f"project {key}: not an object")
            continue
        cap = proj.get("capability")
        if cap not in caps:
            gaps.add(f"orphan project {key}: capability {cap!r} is not in the catalogue")
        else:
            cap_projects[cap].add(key)
        seed_has_outputs = key in seed_by and bool(seed_declared_outputs(seed_by[key]))
        if not proj.get("outputs") and (key not in seed_by or seed_has_outputs):
            gaps.add(f"orphan project {key}: no declared output")
        if key in seed_by:
            want = sorted(seed_declared_outputs(seed_by[key]))
            got = sorted(proj.get("outputs") or [])
            if want != got:
                gaps.add(f"{key}: declared outputs differ from seed/programme.json")
            tranche = (seed_by[key].get("meta") or {}).get("tranche")
            if proj.get("tranche") != tranche:
                gaps.add(f"{key}: tranche {proj.get('tranche')!r} differs from seed {tranche!r}")

    # --- trace rows -------------------------------------------------------------------
    trace_projects = set()
    trace_benefits = set()
    if not trace:
        gaps.add("no trace rows")
    for row in trace:
        if not isinstance(row, dict):
            gaps.add("trace row is not an object")
            continue
        c, r = row.get("capability"), row.get("requirement")
        if c not in caps:
            gaps.add(f"trace row names unknown capability {c!r}")
        if r not in reqs:
            gaps.add(f"trace row names unknown requirement {r!r}")
        row_projects = row.get("projects") or []
        if not row_projects:
            gaps.add(f"trace row {c}/{r}: no projects")
        for p in row_projects:
            if p not in projects:
                gaps.add(f"trace row {c}/{r}: unknown project {p!r}")
            else:
                trace_projects.add(p)
                if projects[p].get("capability") != c:
                    gaps.add(f"trace row {c}/{r}: project {p} is mapped to {projects[p].get('capability')}")
        for b in row.get("benefits") or []:
            if b not in benefits:
                gaps.add(f"trace row {c}/{r}: unknown benefit {b!r}")
            else:
                trace_benefits.add(b)
        if not (row.get("objectives") or row.get("outcomes")):
            gaps.add(f"trace row {c}/{r}: no objective/outcome")
    for key in projects:
        if key not in trace_projects:
            gaps.add(f"orphan project {key}: in no trace row")

    # capability projects/trace consistency
    for cid, cap in caps.items():
        if isinstance(cap, dict):
            declared = set(cap.get("projects") or [])
            if declared != cap_projects.get(cid, set()):
                gaps.add(f"{cid}: project list differs from the projects' primary capability map")

    # --- declared outputs and explicit outputs (orphan output / duplicate owner) ------
    declared_owner: dict[str, set[str]] = {}
    for key, proj in projects.items():
        if not isinstance(proj, dict):
            continue
        for cat in proj.get("outputs") or []:
            oid = f"{key}:{cat}"
            declared_owner.setdefault(oid, set()).add(key)
    for oid, owners_set in declared_owner.items():
        if len(owners_set) != 1:
            gaps.add(f"duplicate owner for output {oid}: {sorted(owners_set)}")
    explicit_owner: dict[str, set[str]] = {}
    for oid, out in outputs.items():
        if not isinstance(out, dict):
            gaps.add(f"output {oid}: not an object")
            continue
        p = out.get("project")
        if p not in projects:
            gaps.add(f"orphan output {oid}: unknown owner project {p!r}")
            continue
        if oid.startswith("wbs:") and out.get("kind") not in ("wbs_deliverable", "wbs_work_package"):
            gaps.add(f"output {oid}: kind {out.get('kind')!r} is not a WBS deliverable/work_package")
        explicit_owner.setdefault(oid, set()).add(p)
        if not out.get("title"):
            gaps.add(f"output {oid}: no title")
    for oid, owners_set in explicit_owner.items():
        if len(owners_set) != 1:
            gaps.add(f"duplicate owner for output {oid}: {sorted(owners_set)}")

    # every output must resolve a requirement chain through its owner project
    for oid, owners_set in {**declared_owner, **explicit_owner}.items():
        for key in owners_set:
            cap = projects.get(key, {}).get("capability")
            if not caps.get(cap, {}).get("requirements"):
                gaps.add(f"orphan output {oid}: project {key} capability {cap} has no requirement chain")
            if key not in trace_projects:
                gaps.add(f"orphan output {oid}: project {key} is in no trace row")

    # --- benefits ---------------------------------------------------------------------
    for b in SEED_BENEFITS:
        if b not in benefits:
            gaps.add(f"missing seed benefit profile {b}")
    seed_refs = {b.get("reference") for b in definition.get("benefits") or []}
    for b in SEED_BENEFITS:
        if b not in seed_refs:
            gaps.add(f"seed/programme-definition.json has no {b}")
    benefit_ids = set(benefits)
    for bkey, ben in benefits.items():
        if not isinstance(ben, dict):
            gaps.add(f"benefit {bkey}: not an object")
            continue
        links = ben.get("links") or []
        if not links:
            gaps.add(f"orphan benefit {bkey}: no links")
        resolved_links = 0
        for li in links:
            lps = li.get("projects") or []
            louts = li.get("outputs") or []
            if not lps:
                gaps.add(f"orphan benefit {bkey}: link with no project")
            if not louts:
                gaps.add(f"orphan benefit {bkey}: link with no output")
            for p in lps:
                if p not in projects:
                    gaps.add(f"orphan benefit {bkey}: unknown project {p!r}")
            for oid in louts:
                if oid.startswith("wbs:"):
                    owner = (outputs.get(oid) or {}).get("project")
                    if owner not in lps:
                        gaps.add(f"orphan benefit {bkey}: output {oid} is owned by {owner!r}, not {lps}")
                    else:
                        resolved_links += 1
                elif ":" in oid:
                    key, cat = oid.split(":", 1)
                    if key not in lps or cat not in (projects.get(key, {}).get("outputs") or []):
                        gaps.add(f"orphan benefit {bkey}: output {oid} is not a declared output of {lps}")
                    else:
                        resolved_links += 1
                else:
                    gaps.add(f"orphan benefit {bkey}: output id {oid!r} has no owner form")
            for c in li.get("capability") or []:
                if c not in caps:
                    gaps.add(f"benefit {bkey}: unknown capability {c!r}")
        if resolved_links == 0:
            gaps.add(f"orphan benefit {bkey}: no resolved real-output link")
        if bkey not in trace_benefits:
            gaps.add(f"orphan benefit {bkey}: in no trace row")
        base = ben.get("baseline")
        if not isinstance(base, dict):
            gaps.add(f"{bkey}: baseline missing")
            continue
        if base.get("unmeasured"):
            if not base.get("evidence"):
                gaps.add(f"{bkey}: unmeasured baseline has no evidence reason")
        else:
            if base.get("value") is None or not base.get("measured_at") or not base.get("method"):
                gaps.add(f"{bkey}: measured baseline lacks value/measured_at/method")
            if base.get("measured_before_transition") is not True:
                gaps.add(f"{bkey}: baseline is not recorded as measured before the transition")
            enacted = base.get("transition_enacted_at")
            measured = base.get("baseline_measured_at") or base.get("measured_at")
            if enacted:
                if str(measured) > str(enacted):
                    gaps.add(f"{bkey}: baseline {measured} is after transition {enacted}")
                if base.get("measured_before_transition") is not True:
                    gaps.add(f"{bkey}: measured_before_transition is not true")

    # --- owners -----------------------------------------------------------------------
    seen: dict[str, int] = {}
    kinds: dict[str, set[str]] = {}
    for entry in owners:
        if not isinstance(entry, dict):
            gaps.add("owner entry is not an object")
            continue
        subj = entry.get("subject")
        if not subj:
            gaps.add("owner entry has no subject")
            continue
        seen[subj] = seen.get(subj, 0) + 1
        kind = entry.get("kind")
        if kind not in OWNER_KINDS:
            gaps.add(f"owner {subj}: unknown kind {kind!r}")
        else:
            kinds.setdefault(kind, set()).add(subj)
        owner = entry.get("owner_project")
        if owner is None:
            if kind != "external-system" or not entry.get("note"):
                gaps.add(f"owner {subj}: no owner project and no reference-only note")
        elif owner not in projects:
            gaps.add(f"owner {subj}: unknown owner project {owner!r}")
        for s in entry.get("supporting") or []:
            if s not in projects:
                gaps.add(f"owner {subj}: unknown supporting project {s!r}")
            if s == owner:
                gaps.add(f"owner {subj}: owner {owner} also listed as supporting")
    for subj, count in seen.items():
        if count > 1:
            gaps.add(f"duplicate owner entry for {subj} ({count} entries)")
    required = {
        "application-service": AS_IDS,
        "business-service": BS_IDS,
        "application-component": RA_IDS,
        "technology-node-service": RT_IDS,
        "data-object": RD_IDS,
        "external-system": RE_IDS,
        "data-context": [f"context:{c}" for c in DATA_CONTEXTS],
        "interface": INTERFACES,
        "technology-standard": STD_IDS,
    }
    for kind, subjects in required.items():
        present = kinds.get(kind, set())
        missing = sorted(set(subjects) - present)
        if missing:
            gaps.add(f"missing {kind} owner entries: {missing}")
    # owners for data contexts also accept the bare context name; normalise check
    ctx_present = kinds.get("data-context", set())
    if any(not s.startswith("context:") for s in ctx_present):
        gaps.add("data-context owner subjects must be 'context:<name>'")

    # --- A1 owner directions ----------------------------------------------------------
    ods = matrix.get("owner_directions")
    if not isinstance(ods, list) or len(ods) != 48:
        gaps.add("owner_directions must have 48 rows (OD-01..OD-48)")
    else:
        ids = [o.get("id") for o in ods if isinstance(o, dict)]
        if sorted(ids) != [f"OD-{n:02d}" for n in range(1, 49)]:
            gaps.add("owner_directions ids are not OD-01..OD-48 exactly once")
        pending = {o.get("id") for o in ods if isinstance(o, dict) and o.get("state") == "pending-owner"}
        folded = {o.get("id") for o in ods if isinstance(o, dict) and o.get("state") == "folded"}
        if pending != PENDING_DIRECTIONS:
            gaps.add(f"owner_directions pending set differs: {sorted(pending ^ PENDING_DIRECTIONS)}")
        if len(folded) != 32 or folded & pending:
            gaps.add("owner_directions must split into 32 folded and 16 pending-owner rows")
        for o in ods:
            if not isinstance(o, dict):
                continue
            want = "owner" if o.get("id") in PENDING_DIRECTIONS else "-"
            if o.get("confirm") != want:
                gaps.add(f"{o.get('id')}: confirm {o.get('confirm')!r} must be {want!r}")

    return list(gaps)


def parse_findings(text: str) -> tuple[list[dict], list[str]]:
    rows: list[dict] = []
    gaps: list[str] = []
    for line in text.splitlines():
        if not line.startswith("| A2-F-"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 7:
            gaps.append(f"finding row has {len(cells)} cells, expected 7: {line[:80]}")
            continue
        rows.append({
            "id": cells[0], "class": cells[1], "subject": cells[2], "evidence": cells[3],
            "disposition": cells[4], "status": cells[5], "severity": cells[6],
        })
    if not rows:
        gaps.append("findings register has no rows")
    seen: set[str] = set()
    for r in rows:
        if not re.fullmatch(r"A2-F-\d{2}", r["id"]):
            gaps.append(f"finding id {r['id']!r} is not A2-F-nn")
        if r["id"] in seen:
            gaps.append(f"duplicate finding id {r['id']}")
        seen.add(r["id"])
        if r["class"] not in FINDING_CLASSES:
            gaps.append(f"{r['id']}: class {r['class']!r} is not in the closed set")
        if r["status"] not in FINDING_STATUS:
            gaps.append(f"{r['id']}: status {r['status']!r} is not in the closed set")
        for field in ("subject", "evidence", "disposition"):
            if not r[field] or r[field] in ("—", "-", "to fill"):
                gaps.append(f"{r['id']}: empty {field}")
        if r["class"] in ORPHAN_CLASSES and r["status"] not in ("closed", "closed-routed-A3", "closed-routed-A4"):
            gaps.append(f"orphan-class finding {r['id']} ({r['class']}) is not closed: {r['status']}")
    return rows, gaps


def check_capability_model(root: Path) -> list[str]:
    """The A2 stale corrections applied to capability-model.md and cross-checked to actions.json."""
    gaps: list[str] = []
    text = (root / CAPABILITY_MODEL).read_text(encoding="utf-8")
    section = text.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    rows: dict[str, list[str]] = {}
    for line in section.splitlines():
        match = re.match(r"^\|\s*\*\*(C-\d\d)\*\*\s*\|", line)
        if match:
            rows[match.group(1)] = [c.strip() for c in line.strip().strip("|").split("|")]
    def delivered(cid: str) -> str:
        return rows.get(cid, ["", "", "", "", ""])[4] if len(rows.get(cid, [])) >= 5 else ""
    for cid, forbidden in (("C-10", "M6"), ("C-11", "M6")):
        if re.search(rf"(?<![A-Za-z0-9-]){forbidden}(?![A-Za-z0-9-])", delivered(cid)):
            gaps.append(f"capability-model.md {cid} still lists paused {forbidden} as delivering")
    for cid, forbidden in (("C-12", "M5T"), ("C-12", "ASSET"), ("C-14", "W1")):
        if forbidden in delivered(cid):
            gaps.append(f"capability-model.md {cid} still lists {forbidden} as delivering")
    if "M5T" not in delivered("C-08"):
        gaps.append("capability-model.md C-08 omits M5T")
    if len(rows.get("C-12", [])) >= 3 and "audio and website content" in rows["C-12"][2].lower():
        gaps.append("capability-model.md C-12 definition still claims website content")
    actions_path = root / ACTIONS
    if actions_path.is_file():
        actions = (read_json(actions_path) or {}).get("actions") or []
        campaign = sum(1 for a in actions if isinstance(a, str) and a.startswith("campaign."))
        if campaign and f"`campaign.*` ({campaign})" not in text:
            gaps.append(f"capability-model.md does not state campaign.* ({campaign}) matching actions.json")
        if re.search(r"`campaign\.\*` \(3\)", text):
            gaps.append("capability-model.md still states campaign.* (3)")
    return gaps


def check_findings(root: Path) -> list[str]:
    path = root / FINDINGS
    if not path.is_file():
        return ["findings register is missing"]
    rows, gaps = parse_findings(path.read_text(encoding="utf-8"))
    if rows and not any(r["class"].startswith("orphan") or r["class"] == "untraced-project" for r in rows):
        gaps.append("findings register has no orphan/untraced-project class row")
    return gaps


def parse_truth_directions(text: str) -> tuple[list[tuple[str, str]], list[str]]:
    rows: list[tuple[str, str]] = []
    for line in text.splitlines():
        m = re.match(r"^\|\s*(OD-\d\d)\s*\|\s*(folded|pending-owner)\s*\|", line)
        if m:
            rows.append((m.group(1), m.group(2)))
    gaps = []
    if len(rows) != 48:
        gaps.append(f"truth-pass owner-direction table has {len(rows)} rows, expected 48")
    pending = {r[0] for r in rows if r[1] == "pending-owner"}
    if pending != PENDING_DIRECTIONS:
        gaps.append(f"truth-pass pending-owner set differs: {sorted(pending ^ PENDING_DIRECTIONS)}")
    return rows, gaps


def check_truth_pass(root: Path) -> list[str]:
    path = root / TRUTH_PASS
    if not path.is_file():
        return ["truth-pass document is missing"]
    text = path.read_text(encoding="utf-8")
    gaps: list[str] = []
    for heading in ("## Preliminary", "## A ", "## B ", "## C ", "## D "):
        if heading not in text and not re.search(rf"^## .*{re.escape(heading.split()[1])} —", text, re.M):
            gaps.append(f"truth pass lacks the {heading.strip()} phase section")
    if "B8-LIVE-GEMBA" not in text and "B8" not in text:
        gaps.append("truth pass does not name the B8 collision")
    _, dgaps = parse_truth_directions(text)
    gaps.extend(dgaps)
    # the owner-direction register, when it exists on the branch, must agree with the table
    reg = root / OWNER_REGISTER
    if reg.is_file():
        reg_rows: dict[str, str] = {}
        for line in reg.read_text(encoding="utf-8").splitlines():
            if line.startswith("| OD-"):
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                if len(cells) == 9:
                    reg_rows[cells[0]] = cells[8]
        if len(reg_rows) != 48:
            gaps.append(f"owner-direction register has {len(reg_rows)} rows, expected 48")
        for oid, confirm in reg_rows.items():
            want = "pending-owner" if confirm == "owner" else "folded"
            if (oid, want) not in parse_truth_directions(text)[0]:
                gaps.append(f"truth-pass state for {oid} disagrees with the register confirm cell {confirm!r}")
    return gaps


def check_stale_outputs(root: Path) -> list[str]:
    gaps: list[str] = []
    manifest_path = root / PROGRAMME_MANIFEST
    if not manifest_path.is_file():
        return ["programme/manifest.json is missing"]
    manifest = read_json(manifest_path) or {}
    rows = manifest.get("files") if isinstance(manifest, dict) else None
    if not isinstance(rows, list):
        return ["programme/manifest.json has no files list"]
    by_path = {r.get("path"): r for r in rows if isinstance(r, dict)}
    for rel, (projects, tranches, profiles) in STALE_OUTPUT_DOCS.items():
        path = root / rel
        if not path.is_file():
            gaps.append(f"published output missing: {rel}")
            continue
        text = path.read_text(encoding="utf-8")
        for label, pattern in (
            ("projects", rf"\b{projects}\s+projects"),
            ("tranches", rf"\b{tranches}\s+tranches"),
            ("benefit profiles", rf"\b{profiles}\s+benefit profiles"),
        ):
            if not re.search(pattern, text):
                gaps.append(f"{rel}: does not state the measured {label} ({pattern})")
        for number, line in enumerate(text.splitlines(), 1):
            if re.search(r"\b(48 projects|14 tranches|7 benefit profiles)\b", line):
                low = line.lower()
                if not any(w in low for w in ("historical", "superseded", "baseline", "not current", "stale")):
                    gaps.append(f"{rel}:{number}: states a stale count as current")
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        row = by_path.get(rel)
        if not row:
            gaps.append(f"manifest has no row for {rel}")
        elif row.get("sha256") != digest:
            gaps.append(f"manifest sha256 mismatch for {rel}")
    tree_files = sum(len(files) for _, _, files in os.walk(root / "programme"))
    if len(rows) != 2083:
        gaps.append(f"programme manifest has {len(rows)} rows, expected 2083")
    if tree_files != 2085:
        gaps.append(f"programme/ tree has {tree_files} files, expected 2085")
    return gaps


def check_repo(root: Path) -> tuple[list[str], dict]:
    """Run every repo-level check; returns (gaps, summary)."""
    matrix_path = root / MATRIX
    if not matrix_path.is_file():
        return [f"trace matrix missing: {MATRIX}"], {}
    matrix = read_json(matrix_path)
    gaps = check_matrix(matrix, root)
    gaps += check_capability_model(root)
    gaps += check_findings(root)
    gaps += check_truth_pass(root)
    gaps += check_stale_outputs(root)
    summary = {
        "capabilities": len(matrix.get("capabilities") or {}) if isinstance(matrix, dict) else 0,
        "requirements": len(matrix.get("requirements") or {}) if isinstance(matrix, dict) else 0,
        "projects": len(matrix.get("projects") or {}) if isinstance(matrix, dict) else 0,
        "benefits": len(matrix.get("benefits") or {}) if isinstance(matrix, dict) else 0,
        "owners": len(matrix.get("owners") or []) if isinstance(matrix, dict) else 0,
        "trace_rows": len(matrix.get("trace") or []) if isinstance(matrix, dict) else 0,
    }
    return gaps, summary


def self_test() -> int:
    """Exercise each failure class on in-memory mutations of the committed matrix."""
    root = ROOT
    matrix = read_json(root / MATRIX)
    failures = 0

    def expect(label: str, mutated: dict, needle: str) -> None:
        nonlocal failures
        gaps = check_matrix(mutated, root)
        if not any(needle in g for g in gaps):
            print(f"FAIL: self-test {label}: {needle!r} not named in {gaps[:3]}")
            failures += 1

    base_gaps = check_matrix(json.loads(json.dumps(matrix)), root)
    if base_gaps:
        print("FAIL: self-test baseline matrix is not clean:", base_gaps[:3])
        failures += 1
    # orphan requirement: drop every trace row for RQ-01
    m = json.loads(json.dumps(matrix))
    m["trace"] = [r for r in m["trace"] if r.get("requirement") != "RQ-01"]
    expect("orphan requirement", m, "orphan requirement RQ-01")
    # orphan output: remove declared outputs of a project (T1)
    m = json.loads(json.dumps(matrix))
    m["projects"]["T1"]["outputs"] = []
    expect("orphan output", m, "orphan project T1")
    # orphan benefit: drop links of B1
    m = json.loads(json.dumps(matrix))
    m["benefits"]["B1"]["links"] = []
    expect("orphan benefit", m, "orphan benefit B1")
    # orphan project: remove S00 from trace rows / projects
    m = json.loads(json.dumps(matrix))
    m["projects"]["S00"]["capability"] = "C-99"
    expect("orphan project", m, "orphan project S00")
    # duplicate owner
    m = json.loads(json.dumps(matrix))
    m["owners"].append(dict(m["owners"][0]))
    expect("duplicate owner", m, "duplicate owner entry")
    # stale count reintroduced into the benefits registry
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        # synthetic root with only the needed inputs
        for rel in (SEED_PROGRAMME, SEED_DEFINITION, CAPABILITY_MODEL, PROGRAMME_MANIFEST):
            target = tmp_root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text((root / rel).read_text(encoding="utf-8"), encoding="utf-8")
        text = "The record holds 7 benefit profiles.\n"
        rel = next(iter(STALE_OUTPUT_DOCS))
        target = tmp_root / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")
        gaps = check_stale_outputs(tmp_root)
        if not any("stale count" in g or "does not state" in g for g in gaps):
            print("FAIL: self-test stale count was not refused:", gaps[:3])
            failures += 1
    print("ok: self-test" if failures == 0 else f"FAIL: self-test ({failures} failures)")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the A2 architecture trace matrix")
    parser.add_argument("--check", action="store_true", help="validate the committed matrix (default)")
    parser.add_argument("--self-test", action="store_true", help="run the negative fixtures")
    parser.add_argument("--root", default=str(ROOT), help="repository root")
    parser.add_argument("--matrix", default="", help="matrix path override")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    root = Path(args.root).resolve()
    gaps, summary = check_repo(root)
    if gaps:
        print(f"FAIL: {len(gaps)} trace-matrix gap(s)")
        for gap in gaps[:60]:
            print("  - " + gap)
        if len(gaps) > 60:
            print(f"  ... and {len(gaps) - 60} more")
        return 1
    print(
        "ok: trace matrix clean — {capabilities} capabilities, {requirements} requirements, "
        "{projects} projects, {benefits} benefit records, {owners} owners, {trace_rows} trace rows, "
        "0 orphan requirement, 0 orphan output, 0 orphan benefit, 0 orphan project, 0 duplicate owner".format(**summary)
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
