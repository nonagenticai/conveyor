#!/usr/bin/env python3
"""Check the A2 architecture trace matrix against the programme definition record.

Reads the committed trace matrix (`docs/plans/architecture/a2-trace-matrix.json`), the
committed programme definition (`seed/programme.json`, `seed/programme-definition.json`,
`docs/design/data/actions.json`, the capability model, the ADM package, the findings register,
the truth pass and the committed programme mirror) and fails on:

  - orphan requirement  — a RQ/CON entry in no trace row or with no project/output chain;
  - orphan output       — a declared output whose project has no requirement chain, or that
                          resolves to no single owner project;
  - orphan benefit      — a benefit profile (B1…B12) with no resolved real-output link;
  - orphan project      — a seed/architecture project not traced to a capability;
  - duplicate owner     — a component, service, interface, data object, context or standard
                          listed twice in `owners`, an output listed twice with an owner, a
                          capability owner outside the capability's projects, or a seat cell
                          naming a project key;
  - reconciliation gap  — `capabilities[].projects` differs from capability-model §2
                          Delivered-by ∪ the project's primary capability, or
                          `capability_owners` differs from the capability's project set;
  - stale counts        — any `programme/p0/**/*.md` with a stale 48/14/7 count but no
                          reconciliation marker naming the measured 83/18/13 record;
  - open orphan finding — an orphan-class finding in the findings register not closed;
  - A1 ownership       — a truth-pass/matrix owner-direction split that is not 32 folded /
                          18 decided rows (the 16 answered 2026-12-27 plus OD-49 and OD-50), or that
                          disagrees with the source digest of the A1 register.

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
import shutil
import subprocess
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
PLAN = "docs/plans/architecture/a3-remediation-plan.json"
ACTIONS = "docs/design/data/actions.json"
PROGRAMME_MANIFEST = "programme/manifest.json"
OWNER_REGISTER = "docs/plans/owner-direction-register-2026-12-26.md"

SCHEMA = "conveyor-architecture-trace/v1"
A1_REGISTER_SHA256 = "9512827d04dcbe2a13d43be69f39365fbd47ea067e9dfdb1eabe3872ceb09223"
A1_REGISTER_REF = "owner-decisions-2026-12-27"
BASELINE_MAIN = "2546fb7273fe9d1bac4915834cae18fdc2582eb2"
BASELINE_CAPABILITY_MODEL_BLOB = "bced8385175d734b46a5cd87c583fa508cef2576"
BASELINE_SEED_PROGRAMME_BLOB = "c382eff3b2006de1169caa9b80b54e8abd20450a"
BENEFITS_STRATEGY = "docs/plans/benefits/BENEFITS-STRATEGY.md"
EXPECTED_SEED_BASELINE_VALUES = {
    "B1": 0.15861, "B2": 18.0, "B3": 0.0, "B4": 0.0, "B5": 1.0,
    "B6": 28.0, "B7": 0.0, "B9": 0.0, "B10": 0.0, "B11": 0.0, "B12": 0.0,
}
STALE_MARKER = "Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles"
CAPABILITY_IDS = [f"C-{n:02d}" for n in range(1, 25)]
REQUIREMENT_IDS = [f"RQ-{n:02d}" for n in range(1, 17)] + [f"CON-{n:02d}" for n in range(1, 9)]
SEED_BENEFITS = [f"B{n}" for n in range(1, 13)]
ARCH_PROJECTS = ["ARCH-PRELIM", "ARCH-PRINCIPLES", "ARCH-DATA", "ARCH-MODEL", "ARCH-BIZ"]
DOMAINS = {
    "strategy_architecture", "programme_benefits", "organisation_governance",
    "delivery_operations", "market_content", "measurement_data", "platform_tools",
}
REQ_TYPES = {"condition", "constraint", "assumption", "delta"}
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
DECIDED_DIRECTIONS = {
    "OD-01", "OD-14", "OD-22", "OD-27", "OD-33", "OD-34", "OD-35", "OD-36",
    "OD-37", "OD-38", "OD-39", "OD-40", "OD-41", "OD-42", "OD-43", "OD-44",
    "OD-49",
    "OD-50",
}
# every other decided direction carries 2026-12-27
DECIDED_AT = {"OD-50": "2026-12-31"}
# the owner answered every pending direction on 2026-12-27 (16) and decided OD-49 (REMED) the same day;
# OD-50 (registration of 2013-THE-RESEARCHER-TOOL-SCHEMAS) was decided on 2026-12-31
OWNER_DISPOSITIONS = {
    "in-scope-architected", "in-scope-unarchitected", "new-requirement",
    "supersedes", "retire",
}
REALIZATION_PLAN = "docs/plans/benefits/REALIZATION-PLAN.md"
BENEFITS_DIR = "docs/plans/benefits"
MEASURED_SEED_BENEFITS = ["B1", "B2", "B3", "B4", "B5", "B6", "B7", "B9", "B10", "B11", "B12"]
UNMEASURED_SEED_BENEFITS = ["B8"]
BENEFIT_PROFILE_DOCS = ["B9", "B10", "B11", "B12"]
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
STALE_PATTERN = re.compile(
    r"\b(?:48 projects?|48-project|48 project records|48 of 48|14 tranches?|14-tranche|"
    r"14 tranche records|14 tranche options|14 of 14|7 benefit profiles?|7-profile|7 benefits|"
    r"6 benefit profiles)\b",
    re.I,
)
STALE_OUTPUT_DOCS = {
    "programme/p0/projects-dossier/projects-dossier-the-48-projects-their-tranches-and-dependencies-01a2757c.md":
        ("83", "18", "13"),
    "programme/p0/tranche-plan/tranche-plan-the-14-tranches-their-criteria-and-sequencing-01a2757c.md":
        ("83", "18", "13"),
    "programme/p0/benefits-registry/benefits-registry-conveyor-buildout-retrospective-2026-11-22-01a27588.md":
        ("83", "18", "13"),
}
HISTORY_WORDS = (
    "historical", "superseded", "baseline", "not current", "stale", "2026-11-22 snapshot",
    "2026-11-21 snapshot", "retrospective snapshot", "reconciled",
)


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


def model_delivered_by(root: Path, universe: set[str]) -> dict[str, set[str]]:
    """The project keys in capability-model §2 Delivered-by (ranges expanded)."""
    text = (root / CAPABILITY_MODEL).read_text(encoding="utf-8")
    section = text.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    out: dict[str, set[str]] = {c: set() for c in CAPABILITY_IDS}
    for line in section.splitlines():
        match = re.match(
            r"^\|\s*\*\*(C-\d\d)\*\*\s*\|\s*([^|]+?)\s*\|[^|]*\|[^|]*\|\s*([^|]*?)\s*\|", line
        )
        if not match:
            continue
        cid, raw = match.group(1), match.group(3)
        # a project key may start with a digit (2013-THE-RESEARCHER-TOOL-SCHEMAS)
        tokens = set(re.findall(r"[A-Za-z0-9][A-Za-z0-9-]*", raw))
        for a, b in re.findall(r"\b(S\d+)\s*[–-]\s*(S\d+)\b", raw):
            n1, n2 = int(a[1:]), int(b[1:])
            for n in range(n1, n2 + 1):
                tokens.add(f"S{n}")
        out.setdefault(cid, set()).update(t for t in tokens if t in universe)
    return out


def seat_cells(root: Path) -> dict[str, str]:
    text = (root / CAPABILITY_MODEL).read_text(encoding="utf-8")
    section = text.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    out: dict[str, str] = {}
    for line in section.splitlines():
        if not re.match(r"^\|\s*\*\*C-\d\d\*\*\s*\|", line):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 5:
            out[cells[0].strip("*")] = cells[3]
    return out


def seed_declared_outputs(project: dict) -> list[str]:
    meta = project.get("meta") or {}
    expected = list(meta.get("expected_outputs") or [])
    closure = meta.get("closure_outputs") or []
    return expected + [c for c in closure if c not in expected]


def check_matrix(matrix: object, root: Path) -> list[str]:
    """Trace-matrix validation against the committed definition sources."""
    gaps: list[str] = []
    if not isinstance(matrix, dict):
        return ["matrix is not a JSON object"]
    if matrix.get("schema") != SCHEMA:
        gaps.append(f"schema is {matrix.get('schema')!r}, expected {SCHEMA!r}")

    seed = (read_json(root / SEED_PROGRAMME) or {}).get("projects") or []
    seed_by = {p["key"]: p for p in seed}
    definition = read_json(root / SEED_DEFINITION) or {}
    names = capability_names(root)
    # The A3 re-baselined plan (when present) is the authority for a project's tranche: the
    # seed carries the re-baselined tranche and the A2 matrix records the pre-rebaseline
    # `tranche_before`. Without the plan the matrix and the seed must agree directly.
    plan = read_json(root / PLAN) if (root / PLAN).is_file() else {}
    plan_projects: dict[str, dict] = {}
    if isinstance(plan, dict):
        for entry in plan.get("projects") or []:
            if isinstance(entry, dict) and entry.get("key"):
                plan_projects[entry["key"]] = entry

    caps = matrix.get("capabilities")
    cap_owners = matrix.get("capability_owners")
    reqs = matrix.get("requirements")
    projects = matrix.get("projects")
    outputs = matrix.get("outputs")
    benefits = matrix.get("benefits")
    trace = matrix.get("trace")
    owners = matrix.get("owners")
    for name, value, kind in (
        ("capabilities", caps, dict), ("capability_owners", cap_owners, dict),
        ("requirements", reqs, dict), ("projects", projects, dict),
        ("outputs", outputs, list), ("benefits", benefits, dict),
        ("trace", trace, list), ("owners", owners, list),
    ):
        if not isinstance(value, kind):
            gaps.append(f"{name} has the wrong shape (expected {kind.__name__})")
    if not all(isinstance(x, k) for x, k in (
        (caps, dict), (cap_owners, dict), (reqs, dict), (projects, dict),
        (outputs, list), (benefits, dict), (trace, list), (owners, list),
    )):
        return gaps

    # --- capabilities -----------------------------------------------------------------
    if sorted(caps) != CAPABILITY_IDS:
        gaps.append(f"capability set differs: missing {sorted(set(CAPABILITY_IDS) - set(caps))}, extra {sorted(set(caps) - set(CAPABILITY_IDS))}")
    if sorted(cap_owners) != CAPABILITY_IDS:
        gaps.append(f"capability_owners set differs: {sorted(set(CAPABILITY_IDS) ^ set(cap_owners))}")
    model_sets = model_delivered_by(root, set(projects))
    primary_sets: dict[str, set[str]] = {c: set() for c in CAPABILITY_IDS}
    for key, proj in projects.items():
        if isinstance(proj, dict) and proj.get("capability") in primary_sets:
            primary_sets[proj["capability"]].add(key)
    for cid in CAPABILITY_IDS:
        cap = caps.get(cid)
        if not isinstance(cap, dict):
            continue
        if names.get(cid) and cap.get("name") != names[cid]:
            gaps.append(f"{cid}: name {cap.get('name')!r} differs from capability-model.md {names[cid]!r}")
        if cap.get("domain") not in DOMAINS:
            gaps.append(f"{cid}: domain {cap.get('domain')!r} is not one of the seven L1 domains")
        if cap.get("state") != "active":
            gaps.append(f"{cid}: state {cap.get('state')!r}, expected 'active'")
        expected_projects = model_sets.get(cid, set()) | primary_sets.get(cid, set())
        if sorted(cap.get("projects") or []) != sorted(expected_projects):
            gaps.append(
                f"{cid}: projects {sorted(cap.get('projects') or [])} differ from "
                f"capability-model Delivered-by ∪ primary {sorted(expected_projects)}"
            )
        if sorted(cap.get("primary_projects") or []) != sorted(primary_sets.get(cid, set())):
            gaps.append(f"{cid}: primary_projects differ from the projects' primary capability map")
        if sorted(cap.get("model_delivered_by") or []) != sorted(model_sets.get(cid, set())):
            gaps.append(f"{cid}: model_delivered_by differs from capability-model.md §2 Delivered-by")
        if not cap.get("requirements"):
            gaps.append(f"{cid}: no requirement links (orphan capability)")
        if not expected_projects:
            gaps.append(f"{cid}: no project links")
        if not (cap.get("objectives") or cap.get("outcomes")):
            gaps.append(f"{cid}: no objective/outcome link")
        owner = cap_owners.get(cid)
        if owner not in projects:
            gaps.append(f"{cid}: canonical owner {owner!r} is not a project")
        elif owner not in expected_projects:
            gaps.append(f"{cid}: canonical owner {owner!r} is not in the capability's projects")
        if cap.get("canonical_owner") != owner:
            gaps.append(f"{cid}: capability.canonical_owner {cap.get('canonical_owner')!r} differs from capability_owners {owner!r}")

    # --- requirements -----------------------------------------------------------------
    if sorted(reqs) != sorted(REQUIREMENT_IDS):
        gaps.append(f"requirement set differs: missing {sorted(set(REQUIREMENT_IDS) - set(reqs))}, extra {sorted(set(reqs) - set(REQUIREMENT_IDS))}")
    trace_reqs = {r.get("requirement") for r in trace if isinstance(r, dict)}
    for rid in REQUIREMENT_IDS:
        req = reqs.get(rid)
        if not isinstance(req, dict):
            continue
        if req.get("type") not in REQ_TYPES:
            gaps.append(f"{rid}: type {req.get('type')!r} is not condition/constraint/assumption/delta")
        rcap = req.get("capabilities") or []
        if not rcap:
            gaps.append(f"orphan requirement {rid}: no capability")
        for c in rcap:
            if c not in caps:
                gaps.append(f"{rid}: unknown capability {c}")
        expected_projects = sorted({p for c in rcap if c in caps for p in (caps[c].get("projects") or [])})
        if sorted(req.get("projects") or []) != expected_projects:
            gaps.append(f"{rid}: projects differ from its capabilities' projects")
        if not expected_projects:
            gaps.append(f"orphan requirement {rid}: no project")
        if rid not in trace_reqs:
            gaps.append(f"orphan requirement {rid}: no trace row")
        if not req.get("benefits") and not req.get("objectives"):
            gaps.append(f"orphan requirement {rid}: no benefit or objective")

    # --- projects ---------------------------------------------------------------------
    missing_seed = sorted(set(seed_by) - set(projects))
    if missing_seed:
        gaps.append(f"untraced seed projects: {missing_seed}")
    if plan_projects:
        missing_plan = sorted(set(seed_by) - set(plan_projects))
        extra_plan = sorted(set(plan_projects) - set(seed_by))
        if missing_plan:
            gaps.append(f"seed projects absent from the A3 plan: {missing_plan[:5]}")
        if extra_plan:
            gaps.append(f"A3 plan projects absent from seed: {extra_plan[:5]}")
    for key in ARCH_PROJECTS:
        if key not in projects:
            gaps.append(f"untraced architecture project: {key}")
    for key, proj in projects.items():
        if not isinstance(proj, dict):
            gaps.append(f"project {key}: not an object")
            continue
        cap = proj.get("capability")
        if cap not in caps:
            gaps.append(f"orphan project {key}: capability {cap!r} is not in the catalogue")
        seed_has_outputs = key in seed_by and bool(seed_declared_outputs(seed_by[key]))
        # an explicit `output_class: none` declaration (the plan's output-less project class,
        # e.g. CODING-DRILL, WEBSITE-PROSPECTS, REMED) is not an orphan output
        if (
            not proj.get("outputs")
            and proj.get("output_class") != "none"
            and (key not in seed_by or seed_has_outputs)
        ):
            gaps.append(f"orphan project {key}: no declared output")
        if key in seed_by:
            want = sorted(seed_declared_outputs(seed_by[key]))
            got = sorted(proj.get("outputs") or [])
            if want != got:
                gaps.append(f"{key}: declared outputs differ from seed/programme.json")
            tranche = (seed_by[key].get("meta") or {}).get("tranche")
            if key in plan_projects:
                a3 = plan_projects[key]
                if tranche != a3.get("tranche"):
                    gaps.append(
                        f"{key}: seed tranche {tranche!r} differs from the A3 plan tranche {a3.get('tranche')!r}"
                    )
                # A project newly registered by the re-baseline has no pre-rebaseline tranche
                # (`tranche_before` null): its A2 matrix tranche is the re-baselined tranche.
                before = a3.get("tranche_before")
                if before is None:
                    before = a3.get("tranche")
                if proj.get("tranche") != before:
                    gaps.append(
                        f"{key}: tranche {proj.get('tranche')!r} differs from the A3 plan tranche_before {before!r}"
                    )
            elif proj.get("tranche") != tranche:
                gaps.append(f"{key}: tranche {proj.get('tranche')!r} differs from seed {tranche!r}")

    # --- trace rows -------------------------------------------------------------------
    trace_projects: set[str] = set()
    trace_benefits: set[str] = set()
    if not trace:
        gaps.append("no trace rows")
    rows_by_cap: dict[str, list[dict]] = {}
    for row in trace:
        if not isinstance(row, dict):
            gaps.append("trace row is not an object")
            continue
        c, r = row.get("capability"), row.get("requirement")
        if c not in caps:
            gaps.append(f"trace row names unknown capability {c!r}")
        if r not in reqs:
            gaps.append(f"trace row names unknown requirement {r!r}")
        if c in caps and r in reqs and r not in (caps.get(c, {}) or {}).get("requirements", []):
            gaps.append(f"trace row {c}/{r}: requirement {r!r} is not linked to capability {c}")
        rows_by_cap.setdefault(c, []).append(row)
        expected_projects = set(caps.get(c, {}).get("projects") or [])
        row_projects = set(row.get("projects") or [])
        if not row_projects:
            gaps.append(f"trace row {c}/{r}: no projects")
        if c in caps and row_projects != expected_projects:
            gaps.append(f"trace row {c}/{r}: projects differ from the capability's project set")
        for p in row_projects:
            if p not in projects:
                gaps.append(f"trace row {c}/{r}: unknown project {p!r}")
            else:
                trace_projects.add(p)
        for b in row.get("benefits") or []:
            if b not in benefits:
                gaps.append(f"trace row {c}/{r}: unknown benefit {b!r}")
            else:
                trace_benefits.add(b)
        if not (row.get("objectives") or row.get("outcomes")):
            gaps.append(f"trace row {c}/{r}: no objective/outcome")
    for cid in CAPABILITY_IDS:
        if cid not in rows_by_cap:
            gaps.append(f"capability {cid}: no trace row")
    for key in projects:
        if key not in trace_projects:
            gaps.append(f"orphan project {key}: in no trace row")

    # --- outputs (list of entries; duplicate owner is detectable) ---------------------
    outputs_by_id: dict[str, dict] = {}
    claims: dict[str, list[str]] = {}
    for entry in outputs:
        if not isinstance(entry, dict):
            gaps.append("output entry is not an object")
            continue
        oid, p = entry.get("id"), entry.get("project")
        if not oid:
            gaps.append("output entry has no id")
            continue
        claims.setdefault(oid, []).append(p)
        if oid.startswith("wbs:") and entry.get("kind") not in ("wbs_deliverable", "wbs_work_package"):
            gaps.append(f"output {oid}: kind {entry.get('kind')!r} is not a WBS deliverable/work_package")
        if p not in projects:
            gaps.append(f"orphan output {oid}: unknown owner project {p!r}")
        if not entry.get("title"):
            gaps.append(f"output {oid}: no title")
        outputs_by_id.setdefault(oid, entry)
    for oid, owners_list in claims.items():
        if len(owners_list) > 1:
            gaps.append(f"duplicate owner for output {oid}: {sorted(set(owners_list))} ({len(owners_list)} entries)")

    declared_owner: dict[str, set[str]] = {}
    for key, proj in projects.items():
        if not isinstance(proj, dict):
            continue
        for cat in proj.get("outputs") or []:
            declared_owner.setdefault(f"{key}:{cat}", set()).add(key)
    explicit_owner: dict[str, set[str]] = {}
    for oid, p in ((k, e.get("project")) for e in outputs if isinstance(e, dict) for k in [e.get("id")]):
        explicit_owner.setdefault(oid, set()).add(p)
    for oid, owners_set in explicit_owner.items():
        if len(owners_set) > 1:
            gaps.append(f"duplicate owner for output {oid}: {sorted(owners_set)}")
    all_owners: dict[str, set[str]] = {}
    for oid, owners_set in list(declared_owner.items()) + list(explicit_owner.items()):
        all_owners.setdefault(oid, set()).update(owners_set)
    for oid, owners_set in all_owners.items():
        if len(owners_set) > 1:
            gaps.append(f"duplicate owner for output {oid}: {sorted(owners_set)}")
        for key in owners_set:
            cap = projects.get(key, {}).get("capability")
            if not caps.get(cap, {}).get("requirements"):
                gaps.append(f"orphan output {oid}: project {key} capability {cap} has no requirement chain")
            if key not in trace_projects:
                gaps.append(f"orphan output {oid}: project {key} is in no trace row")

    # --- benefits ---------------------------------------------------------------------
    for b in SEED_BENEFITS:
        if b not in benefits:
            gaps.append(f"missing seed benefit profile {b}")
    seed_refs = {b.get("reference") for b in definition.get("benefits") or []}
    for b in SEED_BENEFITS:
        if b not in seed_refs:
            gaps.append(f"seed/programme-definition.json has no {b}")
    for bkey, ben in benefits.items():
        if not isinstance(ben, dict):
            gaps.append(f"benefit {bkey}: not an object")
            continue
        links = ben.get("links") or []
        if not links:
            gaps.append(f"orphan benefit {bkey}: no links")
        resolved_links = 0
        for li in links:
            lps = li.get("projects") or []
            louts = li.get("outputs") or []
            if not lps:
                gaps.append(f"orphan benefit {bkey}: link with no project")
            if not louts:
                gaps.append(f"orphan benefit {bkey}: link with no output")
            for p in lps:
                if p not in projects:
                    gaps.append(f"orphan benefit {bkey}: unknown project {p!r}")
            for oid in louts:
                if oid.startswith("wbs:"):
                    entry = outputs_by_id.get(oid)
                    owner = entry.get("project") if entry else None
                    if owner not in lps:
                        gaps.append(f"orphan benefit {bkey}: output {oid} is owned by {owner!r}, not {lps}")
                    elif len(claims.get(oid, [])) > 1:
                        gaps.append(f"orphan benefit {bkey}: output {oid} has a duplicate owner entry")
                    else:
                        resolved_links += 1
                elif ":" in oid:
                    key, cat = oid.split(":", 1)
                    if key not in lps or cat not in (projects.get(key, {}).get("outputs") or []):
                        gaps.append(f"orphan benefit {bkey}: output {oid} is not a declared output of {lps}")
                    else:
                        resolved_links += 1
                else:
                    gaps.append(f"orphan benefit {bkey}: output id {oid!r} has no owner form")
            for c in li.get("capability") or []:
                if c not in caps:
                    gaps.append(f"benefit {bkey}: unknown capability {c!r}")
        if resolved_links == 0:
            gaps.append(f"orphan benefit {bkey}: no resolved real-output link")
        if bkey not in trace_benefits:
            gaps.append(f"orphan benefit {bkey}: in no trace row")
        base = ben.get("baseline")
        if not isinstance(base, dict):
            gaps.append(f"{bkey}: baseline missing")
            continue
        if base.get("unmeasured"):
            if not base.get("evidence"):
                gaps.append(f"{bkey}: unmeasured baseline has no evidence reason")
        else:
            if base.get("value") is None or not base.get("measured_at") or not base.get("method"):
                gaps.append(f"{bkey}: measured baseline lacks value/measured_at/method")
            if base.get("measured_before_transition") is not True:
                gaps.append(f"{bkey}: baseline is not recorded as measured before the transition")
            enacted = base.get("transition_enacted_at")
            measured = base.get("baseline_measured_at") or base.get("measured_at")
            if enacted:
                if str(measured) > str(enacted):
                    gaps.append(f"{bkey}: baseline {measured} is after transition {enacted}")

    # --- owners -----------------------------------------------------------------------
    seen: dict[str, int] = {}
    kinds: dict[str, set[str]] = {}
    for entry in owners:
        if not isinstance(entry, dict):
            gaps.append("owner entry is not an object")
            continue
        subj = entry.get("subject")
        if not subj:
            gaps.append("owner entry has no subject")
            continue
        seen[subj] = seen.get(subj, 0) + 1
        kind = entry.get("kind")
        if kind not in OWNER_KINDS:
            gaps.append(f"owner {subj}: unknown kind {kind!r}")
        else:
            kinds.setdefault(kind, set()).add(subj)
        owner = entry.get("owner_project")
        if owner is None:
            if kind != "external-system" or not entry.get("note"):
                gaps.append(f"owner {subj}: no owner project and no reference-only note")
        elif owner not in projects:
            gaps.append(f"owner {subj}: unknown owner project {owner!r}")
        for s in entry.get("supporting") or []:
            if s not in projects:
                gaps.append(f"owner {subj}: unknown supporting project {s!r}")
            if s == owner:
                gaps.append(f"owner {subj}: owner {owner} also listed as supporting")
    for subj, count in seen.items():
        if count > 1:
            gaps.append(f"duplicate owner entry for {subj} ({count} entries)")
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
            gaps.append(f"missing {kind} owner entries: {missing}")
    ctx_present = kinds.get("data-context", set())
    if any(not s.startswith("context:") for s in ctx_present):
        gaps.append("data-context owner subjects must be 'context:<name>'")

    # --- A1 owner directions ----------------------------------------------------------
    ods = matrix.get("owner_directions")
    source = matrix.get("owner_directions_source")
    if not isinstance(source, dict):
        gaps.append("owner_directions_source is missing")
    else:
        if source.get("path") != OWNER_REGISTER:
            gaps.append(f"owner_directions_source.path is {source.get('path')!r}")
        if A1_REGISTER_REF not in str(source.get("ref") or ""):
            gaps.append(f"owner_directions_source.ref does not name the A1 register head {A1_REGISTER_REF}")
        if source.get("sha256") != A1_REGISTER_SHA256:
            gaps.append("owner_directions_source.sha256 does not equal the pinned A1 register digest")
    if not isinstance(ods, list) or len(ods) != 50:
        gaps.append("owner_directions must have 50 rows (OD-01..OD-50)")
    else:
        ids = [o.get("id") for o in ods if isinstance(o, dict)]
        if sorted(ids) != [f"OD-{n:02d}" for n in range(1, 51)]:
            gaps.append("owner_directions ids are not OD-01..OD-50 exactly once")
        decided = {o.get("id") for o in ods if isinstance(o, dict) and o.get("state") == "decided"}
        pending = {o.get("id") for o in ods if isinstance(o, dict) and o.get("state") == "pending-owner"}
        folded = {o.get("id") for o in ods if isinstance(o, dict) and o.get("state") == "folded"}
        if pending:
            gaps.append(f"owner_directions still pending: {sorted(pending)}")
        if decided != DECIDED_DIRECTIONS:
            gaps.append(f"owner_directions decided set differs: {sorted(decided ^ DECIDED_DIRECTIONS)}")
        if len(folded) != 32 or folded & decided:
            gaps.append("owner_directions must split into 32 folded and 18 decided rows")
        for o in ods:
            if not isinstance(o, dict):
                continue
            want = "decided" if o.get("id") in DECIDED_DIRECTIONS else "-"
            if o.get("confirm") != want:
                gaps.append(f"{o.get('id')}: confirm {o.get('confirm')!r} must be {want!r}")
            if o.get("id") in DECIDED_DIRECTIONS:
                if not str(o.get("answer") or "").strip():
                    gaps.append(f"{o.get('id')}: decided row has no answer")
                want_date = DECIDED_AT.get(o.get("id"), "2026-12-27")
                if o.get("decided_at") != want_date:
                    gaps.append(f"{o.get('id')}: decided_at {o.get('decided_at')!r} is not {want_date}")
    return gaps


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


def check_findings(root: Path) -> list[str]:
    path = root / FINDINGS
    if not path.is_file():
        return ["findings register is missing"]
    rows, gaps = parse_findings(path.read_text(encoding="utf-8"))
    if rows and not any(r["class"].startswith("orphan") or r["class"] == "untraced-project" for r in rows):
        gaps.append("findings register has no orphan/untraced-project class row")
    return gaps


def check_capability_model(root: Path) -> list[str]:
    """The A2 stale corrections applied to capability-model.md and their cross-checks."""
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
    # P2-04: a seat cell never names a project key
    seed = (read_json(root / SEED_PROGRAMME) or {}).get("projects") or []
    universe = {p.get("key") for p in seed} | set(ARCH_PROJECTS)
    for cid, cell in seat_cells(root).items():
        for token in re.findall(r"[A-Za-z0-9][A-Za-z0-9-]*", cell):
            if token in universe:
                gaps.append(f"capability-model.md {cid} seat cell names project key {token!r}")
        if not re.search(r"R-H\d\d|role|seat|manager|architect|owner|chair|SRO|BCM|Board|job", cell, re.I):
            gaps.append(f"capability-model.md {cid} seat cell names no human seat")
    return gaps


def parse_truth_directions(text: str) -> tuple[list[tuple[str, str, str, str]], list[str]]:
    rows: list[tuple[str, str, str, str]] = []
    for line in text.splitlines():
        m = re.match(
            r"^\|\s*(OD-\d\d)\s*\|\s*(folded|pending-owner|decided)\s*\|\s*([A-Za-z0-9-]+)\s*\|\s*(owner|-|decided)\s*\|",
            line,
        )
        if m:
            rows.append((m.group(1), m.group(2), m.group(3), m.group(4)))
    gaps: list[str] = []
    if len(rows) != 50:
        gaps.append(f"truth-pass owner-direction table has {len(rows)} rows, expected 50")
    decided = {r[0] for r in rows if r[1] == "decided"}
    pending = {r[0] for r in rows if r[1] == "pending-owner"}
    if pending:
        gaps.append(f"truth-pass still pending-owner: {sorted(pending)}")
    if decided != DECIDED_DIRECTIONS:
        gaps.append(f"truth-pass decided set differs: {sorted(decided ^ DECIDED_DIRECTIONS)}")
    if len({r[0] for r in rows}) != len(rows):
        gaps.append("truth-pass owner-direction table repeats an id")
    for oid, state, disposition, confirm in rows:
        if disposition not in OWNER_DISPOSITIONS:
            gaps.append(f"truth-pass owner direction {oid}: disposition {disposition!r} is not in the closed set")
        want_state = "decided" if confirm == "decided" else ("pending-owner" if confirm == "owner" else "folded")
        if state != want_state:
            gaps.append(f"truth-pass owner direction {oid}: state {state!r} disagrees with confirm {confirm!r}")
    return rows, gaps


def check_truth_pass(root: Path) -> list[str]:
    path = root / TRUTH_PASS
    if not path.is_file():
        return ["truth-pass document is missing"]
    text = path.read_text(encoding="utf-8")
    gaps: list[str] = []
    for marker in ("## Preliminary", "## A ", "## B ", "## C ", "## D "):
        if marker not in text:
            gaps.append(f"truth pass lacks the phase heading {marker!r}")
    if "B8" not in text:
        gaps.append("truth pass does not name the B8 collision")
    rows, dgaps = parse_truth_directions(text)
    gaps.extend(dgaps)
    truth_by_id = {r[0]: r for r in rows}
    # cross-check against the committed matrix owner_directions (id, state, disposition, confirm)
    matrix_path = root / MATRIX
    matrix = None
    if not matrix_path.is_file():
        gaps.append(f"trace matrix missing: {MATRIX}")
    else:
        matrix = read_json(matrix_path)
        if isinstance(matrix, dict):
            mrows: list[tuple] = []
            for o in matrix.get("owner_directions") or []:
                if not isinstance(o, dict):
                    continue
                oid = o.get("id")
                mrows.append((oid, o.get("state"), o.get("disposition"), o.get("confirm")))
                if o.get("disposition") not in OWNER_DISPOSITIONS:
                    gaps.append(
                        f"matrix owner_directions {oid}: disposition {o.get('disposition')!r} is not in the closed set"
                    )
                if not isinstance(o.get("requirement"), str) or not o.get("requirement").strip():
                    gaps.append(f"matrix owner_directions {oid}: empty requirement")
            if mrows != rows:
                diff = sorted(set(mrows) ^ set(rows))
                gaps.append(f"truth-pass owner directions differ from the matrix owner_directions: {diff[:6]}")
    # the A1 register is FAIL-CLOSED: the file must exist at the pinned path, its sha256 must equal
    # the pinned source digest, and every row's requirement, disposition, confirm and derived state
    # must agree with the matrix and the truth-pass table.
    reg = root / OWNER_REGISTER
    if not reg.is_file():
        gaps.append(f"owner-direction register is missing: {OWNER_REGISTER}")
        return gaps
    digest = hashlib.sha256(reg.read_bytes()).hexdigest()
    if digest != A1_REGISTER_SHA256:
        gaps.append(
            f"owner-direction register sha256 {digest} differs from the pinned A1 source digest {A1_REGISTER_SHA256}"
        )
    reg_rows: dict[str, tuple[str, str, str]] = {}
    for line in reg.read_text(encoding="utf-8").splitlines():
        if not line.startswith("| OD-"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) != 9:
            gaps.append(f"owner-direction register row has {len(cells)} cells, expected 9: {line[:60]}")
            continue
        oid = cells[0]
        if oid in reg_rows:
            gaps.append(f"owner-direction register repeats {oid}")
        requirement, disposition, confirm = cells[2], cells[3], cells[8]
        if not requirement:
            gaps.append(f"owner-direction register {oid}: empty requirement")
        if disposition not in OWNER_DISPOSITIONS:
            gaps.append(
                f"owner-direction register {oid}: disposition {disposition!r} is not in the closed set"
            )
        if confirm not in ("-", "owner", "decided"):
            gaps.append(f"owner-direction register {oid}: confirm {confirm!r} is not '-', 'owner' or 'decided'")
        reg_rows[oid] = (requirement, disposition, confirm)
    if len(reg_rows) != 50:
        gaps.append(f"owner-direction register has {len(reg_rows)} rows, expected 50")
    expected_ids = {f"OD-{n:02d}" for n in range(1, 51)}
    if set(reg_rows) != expected_ids:
        gaps.append(f"owner-direction register ids differ: {sorted(set(reg_rows) ^ expected_ids)[:6]}")
    matrix_ods = {}
    if isinstance(matrix, dict):
        matrix_ods = {
            o.get("id"): o
            for o in (matrix.get("owner_directions") or [])
            if isinstance(o, dict) and o.get("id")
        }
    for oid, (requirement, disposition, confirm) in sorted(reg_rows.items()):
        want_state = "decided" if confirm == "decided" else ("pending-owner" if confirm == "owner" else "folded")
        trow = truth_by_id.get(oid)
        if trow is None:
            gaps.append(f"owner-direction register {oid}: missing from the truth-pass table")
        else:
            if trow[1] != want_state:
                gaps.append(
                    f"owner-direction register {oid}: truth-pass state {trow[1]!r} disagrees with register confirm {confirm!r}"
                )
            if trow[2] != disposition:
                gaps.append(
                    f"owner-direction register {oid}: truth-pass disposition {trow[2]!r} disagrees with register {disposition!r}"
                )
            if trow[3] != confirm:
                gaps.append(
                    f"owner-direction register {oid}: truth-pass confirm {trow[3]!r} disagrees with register {confirm!r}"
                )
        mrow = matrix_ods.get(oid)
        if mrow is None:
            gaps.append(f"owner-direction register {oid}: missing from the matrix owner_directions")
        else:
            if mrow.get("state") != want_state:
                gaps.append(
                    f"owner-direction register {oid}: matrix state {mrow.get('state')!r} disagrees with register confirm {confirm!r}"
                )
            if mrow.get("disposition") != disposition:
                gaps.append(
                    f"owner-direction register {oid}: matrix disposition {mrow.get('disposition')!r} disagrees with register {disposition!r}"
                )
            if mrow.get("confirm") != confirm:
                gaps.append(
                    f"owner-direction register {oid}: matrix confirm {mrow.get('confirm')!r} disagrees with register {confirm!r}"
                )
            if mrow.get("requirement") != requirement:
                gaps.append(f"owner-direction register {oid}: matrix requirement disagrees with the register requirement")
    missing = sorted(set(reg_rows) ^ set(truth_by_id))
    if missing:
        gaps.append(f"owner-direction register and truth pass differ in ids: {missing[:6]}")
    return gaps


def baseline_model_named(text: str, universe: set[str]) -> tuple[set[str], set[str], set[str]]:
    """The baseline capability-model §2 Delivered-by literal tokens and range-expanded keys."""
    section = text.split("## 2. Capability catalogue", 1)[1].split("## 3.", 1)[0]
    literal: set[str] = set()
    expanded: set[str] = set()
    endpoints: set[str] = set()
    for line in section.splitlines():
        match = re.match(
            r"^\|\s*\*\*(C-\d\d)\*\*\s*\|\s*([^|]+?)\s*\|[^|]*\|[^|]*\|\s*([^|]*?)\s*\|", line
        )
        if not match:
            continue
        raw = match.group(3)
        tokens = {t for t in re.findall(r"[A-Za-z][A-Za-z0-9-]*", raw) if t in universe}
        literal |= tokens
        expanded |= tokens
        for a, b in re.findall(r"\b(S\d+)\s*[–-]\s*(S\d+)\b", raw):
            endpoints |= {a, b}
            for n in range(int(a[1:]), int(b[1:]) + 1):
                key = f"S{n}"
                if key in universe:
                    expanded.add(key)
    return literal, expanded, endpoints


def check_trace_coverage(root: Path) -> list[str]:
    """Verify the F-01 baseline coverage numbers and the finding/truth-pass text against them."""
    gaps: list[str] = []
    matrix_path = root / MATRIX
    if not matrix_path.is_file():
        return [f"trace matrix missing: {MATRIX}"]
    matrix = read_json(matrix_path)
    cov = matrix.get("baseline_trace_coverage") if isinstance(matrix, dict) else None
    if not isinstance(cov, dict):
        return ["baseline_trace_coverage is missing from the trace matrix"]
    seed = (read_json(root / SEED_PROGRAMME) or {}).get("projects") or []
    current_universe = {p.get("key") for p in seed if isinstance(p, dict) and p.get("key")}
    # F-01 is a measurement at BASELINE_MAIN of the baseline seed's projects. The A3 re-baseline
    # added the five ARCH-* projects after that baseline, so the coverage universe is the pinned
    # baseline seed blob, not the current seed's full key set; the current seed must still carry
    # every baseline project (a dropped baseline project is a gap).
    seed_blob = cov.get("seed_programme_blob")
    if seed_blob != BASELINE_SEED_PROGRAMME_BLOB:
        gaps.append(
            f"baseline_trace_coverage.seed_programme_blob {seed_blob!r} != pinned {BASELINE_SEED_PROGRAMME_BLOB}"
        )
    resolved_seed_blob = None
    try:
        srev = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "--verify",
             f"{BASELINE_MAIN}:{SEED_PROGRAMME}"],
            capture_output=True, text=True, timeout=30,
        )
    except Exception:
        srev = None
    if srev is None or srev.returncode != 0:
        gaps.append(
            f"baseline seed blob cannot be resolved from pinned {BASELINE_MAIN}:{SEED_PROGRAMME} (git history unavailable)"
        )
    else:
        resolved_seed_blob = srev.stdout.strip()
        if resolved_seed_blob != BASELINE_SEED_PROGRAMME_BLOB:
            gaps.append(
                f"baseline {BASELINE_MAIN}:{SEED_PROGRAMME} resolves to {resolved_seed_blob}, expected pinned {BASELINE_SEED_PROGRAMME_BLOB}"
            )
    baseline_universe: set[str] | None = None
    if resolved_seed_blob == BASELINE_SEED_PROGRAMME_BLOB:
        try:
            sproc = subprocess.run(
                ["git", "-C", str(root), "cat-file", "-p", BASELINE_SEED_PROGRAMME_BLOB],
                capture_output=True, text=True, timeout=30,
            )
        except Exception:
            sproc = None
        if sproc is None or sproc.returncode != 0:
            gaps.append(f"baseline seed blob {BASELINE_SEED_PROGRAMME_BLOB} is unavailable")
        else:
            try:
                baseline_doc = json.loads(sproc.stdout)
            except json.JSONDecodeError:
                baseline_doc = {}
            baseline_universe = {
                p.get("key")
                for p in (baseline_doc.get("projects") or [])
                if isinstance(p, dict) and p.get("key")
            }
    universe = baseline_universe if baseline_universe is not None else current_universe
    dropped = sorted(universe - current_universe)
    if dropped:
        gaps.append(f"seed/programme.json dropped baseline project(s): {dropped[:6]}")
    named = set(cov.get("named") or [])
    absent = set(cov.get("absent") or [])
    endpoints = set(cov.get("range_endpoints") or [])
    expanded_keys = set(cov.get("range_expanded_keys") or [])
    if cov.get("seed_projects") != len(universe):
        gaps.append(
            f"baseline_trace_coverage.seed_projects {cov.get('seed_projects')!r} differs from the baseline seed {len(universe)}"
        )
    if named & absent:
        gaps.append(f"baseline_trace_coverage named and absent overlap: {sorted(named & absent)[:6]}")
    if named | absent != universe:
        gaps.append(
            f"baseline_trace_coverage named∪absent differs from the baseline seed projects: {sorted((named | absent) ^ universe)[:6]}"
        )
    if cov.get("range_expanded_named") != len(named):
        gaps.append(
            f"baseline_trace_coverage.range_expanded_named {cov.get('range_expanded_named')!r} differs from len(named) {len(named)}"
        )
    if cov.get("absent_range_expanded") != len(absent):
        gaps.append(
            f"baseline_trace_coverage.absent_range_expanded {cov.get('absent_range_expanded')!r} differs from len(absent) {len(absent)}"
        )
    if len(named) + len(absent) != len(universe):
        gaps.append(f"baseline_trace_coverage named {len(named)} + absent {len(absent)} != {len(universe)} seed projects")
    rng = re.fullmatch(r"S(\d+)[–-]S(\d+)", str(cov.get("range") or ""))
    if not rng:
        gaps.append(f"baseline_trace_coverage.range {cov.get('range')!r} is not an S-a–S-b range")
    else:
        lo, hi = int(rng.group(1)), int(rng.group(2))
        full = {f"S{n}" for n in range(lo, hi + 1)}
        expected_endpoints = {f"S{lo}", f"S{hi}"}
        if endpoints != expected_endpoints:
            gaps.append(
                f"baseline_trace_coverage.range_endpoints {sorted(endpoints)} != {sorted(expected_endpoints)}"
            )
        if expanded_keys != full - endpoints:
            gaps.append(f"baseline_trace_coverage.range_expanded_keys {sorted(expanded_keys)} != {sorted(full - endpoints)}")
        if not endpoints <= named:
            gaps.append(f"baseline_trace_coverage range endpoints missing from named: {sorted(endpoints - named)}")
        if not expanded_keys <= named:
            gaps.append(f"baseline_trace_coverage expanded keys missing from named: {sorted(expanded_keys - named)}")
        if cov.get("literal_tokens_named") != len(named) - len(expanded_keys):
            gaps.append(
                f"baseline_trace_coverage.literal_tokens_named {cov.get('literal_tokens_named')!r} != named {len(named)} - expanded {len(expanded_keys)}"
            )
        literal_set = named - expanded_keys
        hyphenated = sorted(k for k in literal_set if "-" in k)
        if hyphenated != ["BLOG-PROGRAMME"]:
            gaps.append(f"baseline_trace_coverage hyphenated literal names {hyphenated} != ['BLOG-PROGRAMME']")
        simple = len(literal_set) - len(hyphenated) - len(endpoints)
        if cov.get("simple_key_literal_named") != simple:
            gaps.append(
                f"baseline_trace_coverage.simple_key_literal_named {cov.get('simple_key_literal_named')!r} != {simple}"
            )
        if cov.get("literal_names_uncredited_range") != len(literal_set) - len(endpoints):
            gaps.append(
                f"baseline_trace_coverage.literal_names_uncredited_range {cov.get('literal_names_uncredited_range')!r} != {len(literal_set) - len(endpoints)}"
            )
        if cov.get("absent_uncredited_range") != len(absent) + len(full):
            gaps.append(
                f"baseline_trace_coverage.absent_uncredited_range {cov.get('absent_uncredited_range')!r} != {len(absent) + len(full)}"
            )
    # Baseline provenance is pinned in code and fail-closed: the matrix metadata must equal the
    # pinned baseline, the blob is resolved from the pinned baseline commit (never trusted from
    # the editable matrix), and an unavailable git history/object is a gap.
    matrix_baseline = matrix.get("baseline") if isinstance(matrix, dict) else {}
    if not isinstance(matrix_baseline, dict):
        matrix_baseline = {}
    if cov.get("baseline_main") != BASELINE_MAIN:
        gaps.append(
            f"baseline_trace_coverage.baseline_main {cov.get('baseline_main')!r} != pinned {BASELINE_MAIN}"
        )
    if cov.get("capability_model_blob") != BASELINE_CAPABILITY_MODEL_BLOB:
        gaps.append(
            f"baseline_trace_coverage.capability_model_blob {cov.get('capability_model_blob')!r} != pinned {BASELINE_CAPABILITY_MODEL_BLOB}"
        )
    if matrix_baseline.get("main_sha") != BASELINE_MAIN:
        gaps.append(
            f"matrix baseline.main_sha {matrix_baseline.get('main_sha')!r} != pinned {BASELINE_MAIN}"
        )
    if matrix_baseline.get("capability_model_blob") != BASELINE_CAPABILITY_MODEL_BLOB:
        gaps.append(
            f"matrix baseline.capability_model_blob {matrix_baseline.get('capability_model_blob')!r} != pinned {BASELINE_CAPABILITY_MODEL_BLOB}"
        )
    resolved_blob = None
    try:
        rev = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "--verify",
             f"{BASELINE_MAIN}:{CAPABILITY_MODEL}"],
            capture_output=True, text=True, timeout=30,
        )
    except Exception:
        rev = None
    if rev is None or rev.returncode != 0:
        gaps.append(
            f"baseline capability-model blob cannot be resolved from pinned {BASELINE_MAIN}:{CAPABILITY_MODEL} (git history unavailable)"
        )
    else:
        resolved_blob = rev.stdout.strip()
        if resolved_blob != BASELINE_CAPABILITY_MODEL_BLOB:
            gaps.append(
                f"baseline {BASELINE_MAIN}:{CAPABILITY_MODEL} resolves to {resolved_blob}, expected pinned {BASELINE_CAPABILITY_MODEL_BLOB}"
            )
    if resolved_blob == BASELINE_CAPABILITY_MODEL_BLOB:
        try:
            proc = subprocess.run(
                ["git", "-C", str(root), "cat-file", "-p", BASELINE_CAPABILITY_MODEL_BLOB],
                capture_output=True, text=True, timeout=30,
            )
        except Exception:
            proc = None
        if proc is None or proc.returncode != 0:
            gaps.append(f"baseline capability-model blob {BASELINE_CAPABILITY_MODEL_BLOB} is unavailable")
        else:
            lit, exp, ends = baseline_model_named(proc.stdout, universe)
            if exp != named:
                gaps.append(
                    f"baseline_trace_coverage.named differs from baseline blob {BASELINE_CAPABILITY_MODEL_BLOB}: {sorted(exp ^ named)[:6]}"
                )
            if universe - exp != absent:
                gaps.append(
                    f"baseline_trace_coverage.absent differs from baseline blob {BASELINE_CAPABILITY_MODEL_BLOB}: {sorted((universe - exp) ^ absent)[:6]}"
                )
            if len(lit) != cov.get("literal_tokens_named"):
                gaps.append(
                    f"baseline_trace_coverage.literal_tokens_named {cov.get('literal_tokens_named')!r} differs from baseline blob {len(lit)}"
                )
            if ends != endpoints:
                gaps.append(
                    f"baseline_trace_coverage.range_endpoints {sorted(endpoints)} differ from baseline blob {sorted(ends)}"
                )
    # the finding row itself must state the measured numbers
    findings_path = root / FINDINGS
    if not findings_path.is_file():
        gaps.append("findings register is missing")
    else:
        f01 = None
        for line in findings_path.read_text(encoding="utf-8").splitlines():
            if line.startswith("| A2-F-01 |"):
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                if len(cells) >= 7:
                    f01 = (cells[2], cells[3])
                break
        if f01 is None:
            gaps.append("findings register has no A2-F-01 row")
        else:
            subject, evidence = f01
            if f"{len(absent)} of {len(universe)} seed projects absent" not in subject:
                gaps.append(
                    f"A2-F-01 subject does not state '{len(absent)} of {len(universe)} seed projects absent'"
                )
            for fragment in (
                f"{cov.get('literal_tokens_named')} literal seed-key tokens",
                f"{cov.get('simple_key_literal_named')} simple-key",
                "BLOG-PROGRAMME",
                f"{cov.get('range_expanded_named')} named after expanding",
                f"{cov.get('absent_range_expanded')} absent",
                f"{cov.get('literal_names_uncredited_range')} literal names",
                f"{cov.get('absent_uncredited_range')}-item absent list",
            ):
                if fragment not in evidence:
                    gaps.append(f"A2-F-01 evidence does not state {fragment!r}")
            if "36 simple-key project tokens named and 39 seed projects absent" in evidence:
                gaps.append("A2-F-01 evidence still carries the contradictory 36+1+39 count")
    truth_path = root / TRUTH_PASS
    if not truth_path.is_file():
        gaps.append("truth-pass document is missing")
    else:
        truth = truth_path.read_text(encoding="utf-8")
        if f"{cov.get('range_expanded_named')} of the {len(universe)} seed projects" not in truth:
            gaps.append(
                f"truth pass does not state '{cov.get('range_expanded_named')} of the {len(universe)} seed projects'"
            )
        if f"{cov.get('absent_range_expanded')} absent" not in truth:
            gaps.append(f"truth pass does not state '{cov.get('absent_range_expanded')} absent'")
        if "39 seed projects absent" in truth:
            gaps.append("truth pass still states the stale '39 seed projects absent'")
    return gaps


def measured_number(text: str) -> float | None:
    """The number stated after the first `measured` token in a baseline cell."""
    match = re.search(r"\bmeasured\s+([0-9]+(?:\.[0-9]+)?)", text, re.I)
    return float(match.group(1)) if match else None


def check_benefits_statements(root: Path) -> list[str]:
    """The benefit docs state the measured numeric record (11 of 12 measured; only seed B8 unmeasured)."""
    gaps: list[str] = []
    matrix_path = root / MATRIX
    if not matrix_path.is_file():
        gaps.append(f"trace matrix missing: {MATRIX}")
    else:
        matrix = read_json(matrix_path)
        benefits = matrix.get("benefits") if isinstance(matrix, dict) else None
        if not isinstance(benefits, dict):
            gaps.append("trace matrix has no benefits record")
        else:
            for b, want in EXPECTED_SEED_BASELINE_VALUES.items():
                ben = benefits.get(b)
                base = (ben or {}).get("baseline") if isinstance(ben, dict) else None
                if not isinstance(base, dict):
                    gaps.append(f"matrix benefits {b}: baseline missing")
                    continue
                if base.get("unmeasured") is True:
                    gaps.append(f"matrix benefits {b}: baseline is unmeasured but expected measured {want}")
                    continue
                value = base.get("value")
                if not isinstance(value, (int, float)) or abs(float(value) - want) > 1e-9:
                    gaps.append(f"matrix benefits {b}: baseline value {value!r} != measured {want}")
            b8 = benefits.get("B8")
            b8_base = (b8 or {}).get("baseline") if isinstance(b8, dict) else None
            if not isinstance(b8_base, dict) or b8_base.get("unmeasured") is not True:
                gaps.append("matrix benefits B8: seed B8 must remain the one unmeasured baseline")
    rp = root / REALIZATION_PLAN
    if not rp.is_file():
        gaps.append("benefits realization plan is missing")
        return gaps
    rows: dict[str, str] = {}
    in_transition = False
    for line in rp.read_text(encoding="utf-8").splitlines():
        if line.strip().lower() == "## transition":
            in_transition = True
            continue
        if in_transition and line.startswith("## "):
            break
        if not in_transition:
            continue
        m = re.match(r"^\|\s*(B\d{1,2})\s+", line)
        if not m:
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) >= 2:
            rows[m.group(1)] = cells[1]
    for b in MEASURED_SEED_BENEFITS:
        if b not in rows:
            gaps.append(f"REALIZATION-PLAN has no baseline row for {b}")
            continue
        baseline = rows[b].lower()
        if "not measured" in baseline:
            gaps.append(f"REALIZATION-PLAN {b}: baseline still states not measured")
        got = measured_number(baseline)
        want = EXPECTED_SEED_BASELINE_VALUES[b]
        if got is None:
            gaps.append(f"REALIZATION-PLAN {b}: baseline does not state a measured number (expected {want})")
        elif abs(got - want) > 1e-9:
            gaps.append(f"REALIZATION-PLAN {b}: baseline number {got!r} != measured {want}")
    for b in UNMEASURED_SEED_BENEFITS:
        if b not in rows:
            gaps.append(f"REALIZATION-PLAN has no baseline row for {b}")
        elif "unmeasured" not in rows[b].lower() and "not measured" not in rows[b].lower():
            gaps.append(f"REALIZATION-PLAN {b}: the unmeasured seed baseline is not reported unmeasured")
    for b in BENEFIT_PROFILE_DOCS:
        path = root / BENEFITS_DIR / f"{b}.md"
        if not path.is_file():
            gaps.append(f"benefit profile document missing: {BENEFITS_DIR}/{b}.md")
            continue
        lines = path.read_text(encoding="utf-8").splitlines()
        start = next((i for i, line in enumerate(lines) if line.strip().startswith("- **Baseline:**")), None)
        if start is None:
            gaps.append(f"{b}.md: no Baseline bullet")
            continue
        block_lines = [lines[start]]
        for following in lines[start + 1:]:
            if following.strip().startswith("- **"):
                break
            block_lines.append(following)
        block = " ".join(block_lines).lower()
        if "not measured" in block:
            gaps.append(f"{b}.md: baseline still states not measured")
        got = measured_number(block)
        if got is None:
            gaps.append(f"{b}.md: baseline does not state the measured number (expected 0)")
        elif abs(got - 0.0) > 1e-9:
            gaps.append(f"{b}.md: baseline number {got!r} != measured 0")
        if "2026-12-16" not in block:
            gaps.append(f"{b}.md: baseline does not state the 2026-12-16 measurement date")
    b8 = root / BENEFITS_DIR / "B8.md"
    if not b8.is_file():
        gaps.append(f"benefit profile document missing: {BENEFITS_DIR}/B8.md")
    else:
        lines = b8.read_text(encoding="utf-8").splitlines()
        start = next((i for i, line in enumerate(lines) if line.strip().startswith("- **Baseline:**")), None)
        if start is None or "not measured" not in " ".join(lines[start:start + 3]).lower():
            gaps.append("B8.md: seed B8 must remain reported as not measured")
    strategy = root / BENEFITS_STRATEGY
    if not strategy.is_file():
        gaps.append(f"benefits strategy document missing: {BENEFITS_STRATEGY}")
    else:
        st = strategy.read_text(encoding="utf-8")
        low = st.lower()
        if "does not yet exist" in low or "not yet measured" in low:
            gaps.append("BENEFITS-STRATEGY.md still states an instrument does not exist or a baseline is not yet measured")
        if "b9" not in low or "measured 0" not in low or "2026-12-16" not in low:
            gaps.append("BENEFITS-STRATEGY.md does not record B9's measured 0 baseline at 2026-12-16")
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
    # the three headline P0 outputs state the measured record and carry no stale count as current
    for rel in STALE_OUTPUT_DOCS:
        path = root / rel
        if not path.is_file():
            gaps.append(f"published output missing: {rel}")
            continue
        text = path.read_text(encoding="utf-8")
        for label, pattern in (
            ("projects", r"\b83\s+projects"),
            ("tranches", r"\b18\s+tranches"),
            ("benefit profiles", r"\b13\s+benefit profiles"),
        ):
            if not re.search(pattern, text):
                gaps.append(f"{rel}: does not state the measured {label}")
        for number, line in enumerate(text.splitlines(), 1):
            if re.search(r"\b(48 projects|14 tranches|7 benefit profiles)\b", line):
                low = line.lower()
                if not any(w in low for w in HISTORY_WORDS):
                    gaps.append(f"{rel}:{number}: states a stale count as current")
    # every programme/p0 output that carries a stale count must carry the reconciliation marker
    for path in sorted((root / "programme" / "p0").rglob("*.md")):
        text = path.read_text(encoding="utf-8")
        if not STALE_PATTERN.search(text):
            continue
        if STALE_MARKER not in text:
            gaps.append(
                f"{path.relative_to(root)}: carries a stale count without the reconciliation marker "
                f"({STALE_MARKER})"
            )
    # every manifest row matches its file and the tree shape is unchanged
    bad, missing = [], []
    for row in rows:
        rel = row.get("path")
        target = root / str(rel)
        if not target.is_file():
            missing.append(rel)
            continue
        if hashlib.sha256(target.read_bytes()).hexdigest() != row.get("sha256"):
            bad.append(rel)
    if bad:
        gaps.append(f"programme/manifest.json sha256 mismatch for {len(bad)} file(s): {bad[:3]}")
    if missing:
        gaps.append(f"programme/manifest.json names {len(missing)} missing file(s): {missing[:3]}")
    if len(rows) != 2083:
        gaps.append(f"programme manifest has {len(rows)} rows, expected 2083")
    tree_files = sum(len(files) for _, _, files in os.walk(root / "programme"))
    if tree_files != 2085:
        gaps.append(f"programme/ tree has {tree_files} files, expected 2085")
    return gaps


def check_repo(root: Path) -> tuple[list[str], dict]:
    matrix_path = root / MATRIX
    if not matrix_path.is_file():
        return [f"trace matrix missing: {MATRIX}"], {}
    matrix = read_json(matrix_path)
    gaps = check_matrix(matrix, root)
    gaps += check_capability_model(root)
    gaps += check_findings(root)
    gaps += check_truth_pass(root)
    gaps += check_trace_coverage(root)
    gaps += check_benefits_statements(root)
    gaps += check_stale_outputs(root)
    summary = {
        "capabilities": len(matrix.get("capabilities") or {}) if isinstance(matrix, dict) else 0,
        "capability_owners": len(matrix.get("capability_owners") or {}) if isinstance(matrix, dict) else 0,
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
    m = json.loads(json.dumps(matrix))
    m["trace"] = [r for r in m["trace"] if r.get("requirement") != "RQ-01"]
    expect("orphan requirement", m, "orphan requirement RQ-01")
    m = json.loads(json.dumps(matrix))
    m["trace"] = [{**r, "projects": [p for p in r.get("projects", []) if p != "T1"]} for r in m["trace"]]
    expect("orphan output", m, "orphan output T1:project-brief")
    m = json.loads(json.dumps(matrix))
    m["benefits"]["B1"]["links"] = []
    expect("orphan benefit", m, "orphan benefit B1")
    m = json.loads(json.dumps(matrix))
    m["projects"]["S00"]["capability"] = "C-99"
    expect("orphan project", m, "orphan project S00")
    m = json.loads(json.dumps(matrix))
    m["owners"].append(dict(m["owners"][0]))
    expect("duplicate owner", m, "duplicate owner entry")
    m = json.loads(json.dumps(matrix))
    m["outputs"].append(dict(m["outputs"][0]))
    expect("duplicate output owner", m, "duplicate owner for output")
    m = json.loads(json.dumps(matrix))
    m["capabilities"]["C-19"]["projects"] = ["ARCH-PRINCIPLES"]
    expect("capability/model mismatch", m, "C-19: projects")
    m = json.loads(json.dumps(matrix))
    m["capability_owners"]["C-19"] = "ARCH-PRINCIPLES"
    expect("capability owner off-set", m, "C-19: capability.canonical_owner")
    m = json.loads(json.dumps(matrix))
    row = m["trace"][0]
    cap_reqs = set(m["capabilities"][row["capability"]].get("requirements") or [])
    other_req = next(r for r in REQUIREMENT_IDS if r not in cap_reqs)
    row["requirement"] = other_req
    expect("unlinked trace requirement", m, f"trace row {row['capability']}/{other_req}: requirement {other_req!r} is not linked")
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        copy_names = (SEED_PROGRAMME, SEED_DEFINITION, CAPABILITY_MODEL, PROGRAMME_MANIFEST, ACTIONS)
        for rel in copy_names:
            target = tmp_root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text((root / rel).read_text(encoding="utf-8"), encoding="utf-8")
        for rel in ("programme/p0",):
            dst = tmp_root / rel
            if dst.exists():
                shutil.rmtree(dst)
            shutil.copytree(root / rel, dst)
        rel = next(iter(STALE_OUTPUT_DOCS))
        target = tmp_root / rel
        target.write_text("The dossier states 48 projects and 14 tranches as current.\n", encoding="utf-8")
        gaps = check_stale_outputs(tmp_root)
        if not any("states a stale count as current" in g for g in gaps):
            print("FAIL: self-test stale count was not refused:", gaps[:3])
            failures += 1
    # --- F-01 numbers, fail-closed register, benefit statements, requirement link ----------
    with tempfile.TemporaryDirectory() as tmp:
        tmp_root = Path(tmp)
        for rel in (FINDINGS, TRUTH_PASS, MATRIX, OWNER_REGISTER, SEED_PROGRAMME):
            target = tmp_root / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(root / rel, target)
        shutil.copytree(root / BENEFITS_DIR, tmp_root / BENEFITS_DIR)
        # The temp root borrows the real repository's git objects so baseline provenance resolves.
        gitdir = subprocess.run(
            ["git", "-C", str(root), "rev-parse", "--absolute-git-dir"],
            capture_output=True, text=True,
        ).stdout.strip()
        if gitdir:
            (tmp_root / ".git").write_text(f"gitdir: {gitdir}\n", encoding="utf-8")

        def expect_gaps(label: str, found: list[str], needle: str) -> None:
            nonlocal failures
            if not any(needle in g for g in found):
                print(f"FAIL: self-test {label}: {needle!r} not named in {found[:3]}")
                failures += 1

        clean = check_truth_pass(tmp_root) + check_trace_coverage(tmp_root) + check_benefits_statements(tmp_root)
        if clean:
            print("FAIL: self-test clean fixture is not clean:", clean[:3])
            failures += 1
        # F-01 drift
        fpath = tmp_root / FINDINGS
        original = fpath.read_text(encoding="utf-8")
        fpath.write_text(original.replace("42 named after expanding", "41 named after expanding", 1), encoding="utf-8")
        expect_gaps("F-01 drift", check_trace_coverage(tmp_root), "A2-F-01 evidence")
        fpath.write_text(original, encoding="utf-8")
        # forged provenance: swapped T1/T2 and a forged blob id in the editable matrix
        mtmp = tmp_root / MATRIX
        forged = read_json(tmp_root / MATRIX)
        cov = forged["baseline_trace_coverage"]
        cov["named"] = sorted((set(cov["named"]) - {"T1"}) | {"T2"})
        cov["absent"] = sorted((set(cov["absent"]) - {"T2"}) | {"T1"})
        cov["capability_model_blob"] = "0" * 40
        forged["baseline"]["capability_model_blob"] = "0" * 40
        mtmp.write_text(json.dumps(forged, indent=1, sort_keys=True) + "\n", encoding="utf-8")
        expect_gaps("forged provenance", check_trace_coverage(tmp_root), "capability_model_blob")
        mtmp.write_text((root / MATRIX).read_text(encoding="utf-8"), encoding="utf-8")
        # no git history: provenance fails closed rather than skipping recomputation
        with tempfile.TemporaryDirectory() as nogit:
            ng = Path(nogit)
            for rel in (FINDINGS, TRUTH_PASS, MATRIX, SEED_PROGRAMME):
                tgt = ng / rel
                tgt.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(root / rel, tgt)
            expect_gaps("no git provenance", check_trace_coverage(ng), "cannot be resolved")
        # deleted register
        reg = tmp_root / OWNER_REGISTER
        reg_text = reg.read_text(encoding="utf-8")
        reg.unlink()
        expect_gaps("deleted register", check_truth_pass(tmp_root), "owner-direction register is missing")
        # tampered register row (sha differs)
        reg.write_text(reg_text.replace("The real V2 UI is the app", "The real V2 UI is a mock", 1), encoding="utf-8")
        expect_gaps("tampered register", check_truth_pass(tmp_root), "sha256")
        reg.write_text(reg_text, encoding="utf-8")
        # tampered matrix requirement/disposition
        mpath = tmp_root / MATRIX
        mdata = read_json(mpath)
        mdata["owner_directions"][0]["disposition"] = "retire"
        mpath.write_text(json.dumps(mdata, indent=1, sort_keys=True) + "\n", encoding="utf-8")
        expect_gaps("matrix disposition", check_truth_pass(tmp_root), "OD-01")
        mdata = read_json(root / MATRIX)
        mdata["owner_directions"][0]["requirement"] = "tampered"
        mpath.write_text(json.dumps(mdata, indent=1, sort_keys=True) + "\n", encoding="utf-8")
        expect_gaps("matrix requirement", check_truth_pass(tmp_root), "OD-01")
        mpath.write_text((root / MATRIX).read_text(encoding="utf-8"), encoding="utf-8")
        # tampered truth-pass disposition
        tpath = tmp_root / TRUTH_PASS
        truth_text = tpath.read_text(encoding="utf-8")
        tpath.write_text(truth_text.replace("| OD-02 | folded | in-scope-architected | - |", "| OD-02 | folded | retire | - |", 1), encoding="utf-8")
        expect_gaps("truth-pass disposition", check_truth_pass(tmp_root), "OD-02")
        tpath.write_text(truth_text, encoding="utf-8")
        # benefit statements reverted to not measured
        rpath = tmp_root / REALIZATION_PLAN
        rtext = rpath.read_text(encoding="utf-8")
        rpath.write_text(
            re.sub(r"\| B1 Auditable decisions \|[^|]*\|", "| B1 Auditable decisions | not measured - no instrument exists |", rtext, count=1),
            encoding="utf-8",
        )
        expect_gaps("REALIZATION-PLAN stale", check_benefits_statements(tmp_root), "REALIZATION-PLAN B1")
        rpath.write_text(rtext, encoding="utf-8")
        rpath.write_text(rtext.replace("measured 0.15861 decisions", "measured 0.2 decisions", 1), encoding="utf-8")
        expect_gaps("REALIZATION-PLAN number", check_benefits_statements(tmp_root), "REALIZATION-PLAN B1")
        rpath.write_text(rtext, encoding="utf-8")
        b9 = tmp_root / BENEFITS_DIR / "B9.md"
        b9text = b9.read_text(encoding="utf-8")
        b9.write_text(
            re.sub(r"- \*\*Baseline:\*\*[^\n]*\n(?:  [^\n]*\n)*", "- **Baseline:** not measured - no instrument exists\n", b9text, count=1),
            encoding="utf-8",
        )
        expect_gaps("B9 stale", check_benefits_statements(tmp_root), "B9.md")
        b9.write_text(b9text, encoding="utf-8")
        spath = tmp_root / BENEFITS_STRATEGY
        stext = spath.read_text(encoding="utf-8")
        spath.write_text(
            stext.replace("For B9 the read instrument exists in the live record",
                          "A method that names an instrument that does not yet exist (B9) is recorded as a gap", 1),
            encoding="utf-8",
        )
        expect_gaps("strategy stale", check_benefits_statements(tmp_root), "BENEFITS-STRATEGY.md")
        spath.write_text(stext, encoding="utf-8")
    print("ok: self-test" if failures == 0 else f"FAIL: self-test ({failures} failures)")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the A2 architecture trace matrix")
    parser.add_argument("--check", action="store_true", help="validate the committed matrix (default)")
    parser.add_argument("--self-test", action="store_true", help="run the negative fixtures")
    parser.add_argument("--root", default=str(ROOT), help="repository root")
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
        "ok: trace matrix clean — {capabilities} capabilities ({capability_owners} owners), "
        "{requirements} requirements, {projects} projects, {benefits} benefit records, "
        "{owners} owners, {trace_rows} trace rows, 0 orphan requirement, 0 orphan output, "
        "0 orphan benefit, 0 orphan project, 0 duplicate owner".format(**summary)
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
