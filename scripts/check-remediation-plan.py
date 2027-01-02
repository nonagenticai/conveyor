#!/usr/bin/env python3
"""Check the A3 re-derived plan, dependency order and WBS skeleton (issue #3807).

Reads the committed A3 artefacts and the A2 trace matrix / seed they derive from, and fails
(non-zero, naming the defect) on:
  * a tranche inversion — a `needs` prerequisite not in a strictly earlier tranche;
  * an untyped dependency edge (project or WBS) — kind missing or not `needs`;
  * a dependency cycle (project edges or WBS `needs` edges);
  * an orphan WBS phase — a phase whose project is not a traced project or has no work package;
  * a project without a work package (and a project without a deliverable or a phase);
  * a missing requirement, output, benefit or scenario trace on a work package or project;
  * a duplicate canonical owner for a capability or owner subject;
  * a pending owner decision marked anything but `pending-owner`;
  * before/after metrics that do not match a recomputation from the snapshot extract and plan.

CLI:
    python3 -I scripts/check-remediation-plan.py --check
    python3 -I scripts/check-remediation-plan.py --self-test
    python3 -I scripts/check-remediation-plan.py --links
    python3 -I scripts/check-remediation-plan.py --root <repo-root>

Exit codes: 0 clean, 1 gaps (named), 2 unreadable input / usage.
"""

from __future__ import annotations

import argparse
import collections
import copy
import json
import re
import sys
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

PLAN = "docs/plans/architecture/a3-remediation-plan.json"
SNAPSHOT = "docs/evidence/architecture/a3-snapshot-input-2026-12-25.json"
A2_MATRIX = "docs/plans/architecture/a2-trace-matrix.json"
SEED_PROGRAMME = "seed/programme.json"
TAXONOMY = "docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md"

SCHEMA = "conveyor-remediation-plan/v1"
SNAPSHOT_SCHEMA = "conveyor-a3-snapshot-input/v1"
EXPECTED_SCOPE = {
    "traced_projects": 86,
    "seed_projects": 75,
    "capabilities": 24,
    "capability_owners": 24,
    "requirements": 24,
    "benefit_records": 14,
    "owner_subjects": 138,
    "tranches": 14,
}
EXPECTED_SCOPE_LISTS = {"arch_projects": 5, "untranched_rows": 3}
EXPECTED_AFTER = {"dependency_edges": 203, "owner_decisions_pending": 0}
REQUIRED_OWNER_DECISIONS = [
    "OD-01",
    "OD-14",
    "OD-22",
    "OD-27",
    "OD-33",
    "OD-34",
    "OD-35",
    "OD-36",
    "OD-37",
    "OD-38",
    "OD-39",
    "OD-40",
    "OD-41",
    "OD-42",
    "OD-43",
    "OD-44",
    "DEC-M3-DEFERRAL",
    "DEC-M7",
    "DEC-W1",
    "DEC-ASSET",
    "DEC-ORPHAN-WBS",
    "DEC-PROBES",
    "ADR-0043-1",
    "ADR-0043-2",
    "ADR-0043-3",
    "ADR-0043-4",
    "ADR-0043-5",
    "OD-49",
]
REQUIRED_DUPLICATE_FINDINGS = ["A2-F-04", "A2-F-07", "A2-F-10", "A2-F-16", "A2-F-19", "A2-F-20", "A2-F-24"]
BENEFIT_PROJECTS_WITHOUT_DELIVERABLE = ["A1", "C1", "M3", "M4", "M5A", "W1"]
VALID_PHASE = ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"]
SCENARIO_BEHAVIOURAL = "behavioural"
SCENARIO_NONE_YET = "no behavioural scenario yet"
VALID_SCENARIO_STATUS = [SCENARIO_BEHAVIOURAL, SCENARIO_NONE_YET]


def read_json(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SystemExit(f"unreadable input: {path} (missing)")
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"unreadable input: {path} ({error})")


def parse_taxonomy(root: Path) -> dict[str, dict]:
    path = root / TAXONOMY
    if not path.is_file():
        return {}
    text = path.read_text(encoding="utf-8")
    rows = re.findall(
        r"^\|\s*`([a-z0-9_]+)`\s*\|[^|]*\|\s*([a-z]+)\s*\|\s*(psa|hld)\s*\|\s*(yes|no)\s*\|",
        text,
        re.M,
    )
    out: dict[str, dict] = {}
    for key, phase, plateau, mand in rows:
        slot = out.setdefault(phase, {"plateau": plateau, "mandatory": [], "all": []})
        slot["all"].append(key)
        if mand == "yes":
            slot["mandatory"].append(key)
    for slot in out.values():
        slot["mandatory"] = sorted(slot["mandatory"])
        slot["all"] = sorted(slot["all"])
    return out


def _toml_scenario_rows(text: str) -> tuple[set[str], list[tuple[str, str]]]:
    """Scenario ids declared by a manifest's `[[scenario]]` rows.

    A row may name its id with `id = "..."` or `verify = "..."` (verify-project.py reads both);
    a row that carries both with different values is refused and named in the conflicts list.
    """
    conflicts: list[tuple[str, str]] = []
    refused: set[str] = set()
    blocks = re.split(r"(?m)^[ \t]*\[\[scenario\]\][ \t]*$", text)[1:]
    for block in blocks:
        block = re.split(r"(?m)^[ \t]*\[\[", block)[0]
        m_id = re.search(r'(?m)^[ \t]*id[ \t]*=[ \t]*"([^"]+)"', block)
        m_verify = re.search(r'(?m)^[ \t]*verify[ \t]*=[ \t]*"([^"]+)"', block)
        if m_id and m_verify and m_id.group(1) != m_verify.group(1):
            conflicts.append((m_id.group(1), m_verify.group(1)))
            refused.update((m_id.group(1), m_verify.group(1)))
    ids = set(
        re.findall(r'(?m)^[ \t]*(?:id|verify)[ \t]*=[ \t]*"([^"]+)"', text)
    ) - refused
    return ids, conflicts


def _toml_scenario_block_ids(text: str) -> set[str]:
    """The ids declared by a manifest's `[[scenario]]` rows (not its `[[check]]` rows)."""
    ids: set[str] = set()
    blocks = re.split(r"(?m)^[ \t]*\[\[scenario\]\][ \t]*$", text)[1:]
    for block in blocks:
        block = re.split(r"(?m)^[ \t]*\[\[", block)[0]
        m_id = re.search(r'(?m)^[ \t]*id[ \t]*=[ \t]*"([^"]+)"', block)
        m_verify = re.search(r'(?m)^[ \t]*verify[ \t]*=[ \t]*"([^"]+)"', block)
        if m_id and m_verify and m_id.group(1) != m_verify.group(1):
            continue
        match = m_id or m_verify
        if match:
            ids.add(match.group(1))
    return ids


def _is_behavioural_source(rel: str | None) -> bool:
    """A markdown plan document or a test_audit_*.py audit row is never a behavioural source."""
    if not rel:
        return False
    if rel.endswith(".md"):
        return False
    name = rel.rsplit("/", 1)[-1]
    if name.startswith("test_audit_") and name.endswith(".py"):
        return False
    return True


def check_cycles(edges: list[tuple[str, str]]) -> list[str]:
    """Kahn over (dependent -> prerequisite); return the nodes in a cycle (empty = acyclic)."""
    adj: dict[str, list[str]] = collections.defaultdict(list)
    nodes: set[str] = set()
    for source, target in edges:
        nodes.add(source)
        nodes.add(target)
        adj[source].append(target)
    # detect cycle by DFS colouring on the directed graph source -> target
    colour: dict[str, int] = {}
    cycle_nodes: list[str] = []

    def dfs(node: str) -> bool:
        colour[node] = 1
        for nxt in adj.get(node, []):
            state = colour.get(nxt, 0)
            if state == 1:
                cycle_nodes.append(f"{node}->{nxt}")
                return True
            if state == 0 and dfs(nxt):
                return True
        colour[node] = 2
        return False

    for node in sorted(nodes):
        if colour.get(node, 0) == 0:
            if dfs(node):
                break
    return cycle_nodes


def check_plan(plan: dict, snapshot: dict, a2: dict, seed: dict, root: Path) -> list[str]:
    gaps: list[str] = []
    if not isinstance(plan, dict):
        return ["the plan is not a JSON object"]
    if plan.get("schema") != SCHEMA:
        gaps.append(f"plan schema is {plan.get('schema')!r}, expected {SCHEMA!r}")
    if snapshot.get("schema") != SNAPSHOT_SCHEMA:
        gaps.append(f"snapshot schema is {snapshot.get('schema')!r}, expected {SNAPSHOT_SCHEMA!r}")

    seed_projects = {p["key"]: p for p in seed.get("projects", [])}
    traced = sorted(a2.get("projects", {}).keys())
    traced_set = set(traced)
    scope = plan.get("scope") or {}
    for key, want in EXPECTED_SCOPE.items():
        if scope.get(key) != want:
            gaps.append(f"scope.{key} is {scope.get(key)!r}, expected {want}")
    for key, want in EXPECTED_SCOPE_LISTS.items():
        value = scope.get(key)
        if not isinstance(value, list) or len(value) != want:
            gaps.append(f"scope.{key} is {value!r}, expected a list of {want}")

    taxonomy = parse_taxonomy(root)
    if not taxonomy:
        gaps.append("artifact taxonomy could not be read")

    projects = plan.get("projects") or []
    by_key: dict[str, dict] = {}
    for entry in projects:
        key = entry.get("key")
        if key in by_key:
            gaps.append(f"duplicate project entry {key}")
        by_key[key] = entry
    if sorted(by_key) != traced:
        missing = sorted(traced_set - set(by_key))
        extra = sorted(set(by_key) - traced_set)
        gaps.append(f"projects are not exactly the {len(traced)} traced keys (missing {missing[:5]}, extra {extra[:5]})")

    # recompute the A2-derived projections
    owners_by_project: dict[str, dict[str, list[str]]] = collections.defaultdict(
        lambda: {"components": [], "interfaces": [], "supporting": []}
    )
    for owner in a2.get("owners", []):
        subject = owner["subject"]
        if owner.get("owner_project"):
            slot = "interfaces" if owner["kind"] == "interface" else "components"
            owners_by_project[owner["owner_project"]][slot].append(subject)
        for sup in owner.get("supporting") or []:
            owners_by_project[sup]["supporting"].append(subject)
    reqs_by_project: dict[str, list[str]] = collections.defaultdict(list)
    for rid, req in (a2.get("requirements") or {}).items():
        for key in req.get("projects", []):
            if key in traced_set:
                reqs_by_project[key].append(rid)
    bens_by_project: dict[str, list[str]] = collections.defaultdict(list)
    for bid, ben in (a2.get("benefits") or {}).items():
        for link in ben.get("links", []):
            for key in link.get("projects", []):
                if key in traced_set:
                    bens_by_project[key].append(bid)

    tranche_number = {e.get("key"): e.get("tranche") for e in projects}
    aid_ids = {p["id"] for p in snapshot.get("projects", [])}
    dispositions = plan.get("dispositions") or {}
    # Projects registered by the 2026-12-27 owner decisions carry a new deterministic UUID rather
    # than a snapshot project id; the declaration in dispositions is the authority for that set.
    owner_new_projects = set(
        ((dispositions.get("owner_decision_projects") or {}).get("new_projects") or [])
    )
    # Projects registered by the 2026-12-27 owner decisions carry a new deterministic UUID rather
    # than a snapshot project id; the declaration in dispositions is the authority for that set.
    owner_new_projects = set(
        ((dispositions.get("owner_decision_projects") or {}).get("new_projects") or [])
    )

    # ---- scenario status: behavioural scenarios or an explicit, recorded gap ----
    gap_projects: list[str] = []
    for key in traced:
        entry = by_key.get(key) or {}
        status = entry.get("scenario_status")
        ids = entry.get("scenario_ids") or []
        scs = entry.get("scenarios") or []
        if status not in VALID_SCENARIO_STATUS:
            gaps.append(f"{key}: scenario_status is {status!r}, expected one of {VALID_SCENARIO_STATUS}")
        elif status == SCENARIO_NONE_YET:
            gap_projects.append(key)
            if ids or scs:
                declared = sorted(set(ids) | set(scs))
                gaps.append(
                    f"{key}: scenario_status is {SCENARIO_NONE_YET!r} but the project declares scenarios {declared[:4]}"
                )
        elif not ids or not scs:
            gaps.append(f"{key}: scenario_status is {SCENARIO_BEHAVIOURAL!r} but the project declares no scenarios")
    gap_projects = sorted(gap_projects)

    # ---- P1 project re-baseline ----
    for key in traced:
        entry = by_key.get(key)
        if entry is None:
            continue
        source = a2["projects"].get(key, {})
        for field in ("outcome", "boundary", "capability", "capability_name"):
            if not isinstance(entry.get(field), str) or not entry.get(field, "").strip():
                gaps.append(f"{key}: missing {field}")
        if entry.get("capability") != source.get("capability"):
            gaps.append(f"{key}: capability {entry.get('capability')!r} != trace matrix {source.get('capability')!r}")
        if entry.get("name") != source.get("name"):
            gaps.append(f"{key}: name does not match the trace matrix")
        if entry.get("id") not in aid_ids:
            if key not in owner_new_projects:
                gaps.append(f"{key}: project id {entry.get('id')!r} is not a snapshot project id")
            else:
                try:
                    uuid.UUID(str(entry.get("id")))
                except ValueError:
                    gaps.append(f"{key}: new-project id {entry.get('id')!r} is not a valid UUID")
        expected_outputs = [f"{key}:{c}" for c in source.get("outputs", [])]
        if entry.get("declared_outputs") != expected_outputs:
            gaps.append(f"{key}: declared_outputs do not match the A2 trace matrix")
        if not entry.get("declared_outputs") and not entry.get("output_class"):
            gaps.append(f"{key}: no declared outputs and no recorded output_class")
        expected_reqs = sorted(set(reqs_by_project.get(key, [])))
        if entry.get("requirements") != expected_reqs:
            gaps.append(f"{key}: requirements do not match the A2 trace matrix")
        if not expected_reqs:
            gaps.append(f"{key}: missing requirement trace (no requirement names the project)")
        expected_bens = sorted(set(bens_by_project.get(key, [])))
        if entry.get("benefits") != expected_bens:
            gaps.append(f"{key}: benefits do not match the A2 benefit links")
        comps = sorted(owners_by_project[key]["components"])
        ifaces = sorted(owners_by_project[key]["interfaces"])
        sup = sorted(owners_by_project[key]["supporting"])
        if entry.get("canonical_components") != comps:
            gaps.append(f"{key}: canonical_components do not match the A2 owners map")
        if entry.get("canonical_interfaces") != ifaces:
            gaps.append(f"{key}: canonical_interfaces do not match the A2 owners map")
        if entry.get("supporting_components") != sup:
            gaps.append(f"{key}: supporting_components do not match the A2 owners map")
        contract = entry.get("architecture_contract")
        if not isinstance(contract, dict):
            gaps.append(f"{key}: missing architecture_contract")
        else:
            phase = contract.get("adm_phase")
            if phase not in VALID_PHASE:
                gaps.append(f"{key}: architecture_contract.adm_phase {phase!r} is not an ADM phase")
            else:
                want_plateau = taxonomy.get(phase, {}).get("plateau")
                want_mandatory = taxonomy.get(phase, {}).get("mandatory", [])
                if contract.get("plateau") != want_plateau:
                    gaps.append(f"{key}: architecture_contract.plateau {contract.get('plateau')!r} != {want_plateau!r}")
                if contract.get("mandatory_artefacts") != want_mandatory:
                    gaps.append(f"{key}: architecture_contract.mandatory_artefacts do not match the taxonomy for phase {phase}")
                if not want_mandatory:
                    gaps.append(f"{key}: architecture_contract has no mandatory artefacts for phase {phase}")
            gate = contract.get("compliance_gate")
            if not isinstance(gate, dict) or gate.get("artefact") != "compliance_review":
                gaps.append(f"{key}: architecture_contract.compliance_gate must name the compliance_review artefact")
            else:
                seed_gate = (seed_projects.get(key, {}).get("meta") or {}).get("gate")
                if gate.get("gate") != (seed_gate or None):
                    gaps.append(f"{key}: compliance_gate.gate does not match the seed gate")

    # ---- untranched snapshot rows ----
    # The untranched snapshot rows are the snapshot projects that carried no tranche in the
    # 2026-12-25 snapshot (the three probe rows). Owner decision DEC-PROBES registered them as
    # projects, so the current seed carries them; the disposition still names them.
    untranched_expected = sorted(
        p["key"] for p in snapshot.get("projects", []) if p.get("tranche") is None
    )
    untranched_rows = dispositions.get("untranched_rows") or []
    if sorted(r.get("key") for r in untranched_rows) != untranched_expected:
        gaps.append("untranched_rows disposition does not match the 3 untranched snapshot rows")
    for row in untranched_rows:
        if not str(row.get("disposition") or "").strip():
            gaps.append(f"untranched row {row.get('key')} has no disposition")
        if row.get("disposition") == "registered-as-project" and row.get("key") not in traced_set:
            gaps.append(f"untranched row {row.get('key')} is declared registered-as-project but is not a traced project")

    # ---- P2 solution blocks ----
    blocks = plan.get("solution_blocks") or {}
    cap_blocks = blocks.get("capabilities") or []
    seen_caps = collections.Counter(b.get("subject") for b in cap_blocks)
    for cid, count in seen_caps.items():
        if count != 1:
            gaps.append(f"{cid}: {count} capability solution blocks (exactly one canonical owner expected)")
    if sorted(seen_caps) != sorted(a2.get("capabilities", {})):
        gaps.append("capability solution blocks are not exactly the 22 A2 capabilities")
    for block in cap_blocks:
        cid = block.get("subject")
        owner = block.get("canonical_owner_project")
        want_owner = (a2.get("capability_owners") or {}).get(cid)
        if owner != want_owner:
            gaps.append(f"{cid}: canonical owner {owner!r} != A2 capability_owners {want_owner!r}")
        if owner not in traced_set:
            gaps.append(f"{cid}: canonical owner {owner!r} is not a traced project")
        candidates = [c.get("project") for c in block.get("candidate_solutions") or []]
        if owner not in candidates:
            gaps.append(f"{cid}: candidate_solutions do not name the canonical owner")
        if not isinstance(block.get("gaps"), list):
            gaps.append(f"{cid}: solution block has no gaps list")
    owner_blocks = blocks.get("owners") or []
    seen_subjects = collections.Counter(b.get("subject") for b in owner_blocks)
    for subject, count in seen_subjects.items():
        if count != 1:
            gaps.append(f"{subject}: {count} owner solution blocks (duplicate owner entry)")
    want_subjects = sorted(o["subject"] for o in a2.get("owners", []))
    if sorted(seen_subjects) != want_subjects:
        gaps.append("owner solution blocks are not exactly the 138 A2 owner subjects")
    for block in owner_blocks:
        subject = block.get("subject")
        owner = block.get("canonical_owner_project")
        if owner is None:
            if not block.get("gaps"):
                gaps.append(f"{subject}: no canonical owner and no recorded gap")
            continue
        if owner not in traced_set:
            gaps.append(f"{subject}: canonical owner {owner!r} is not a traced project")
        candidates = [c.get("project") for c in block.get("candidate_solutions") or []]
        if owner not in candidates:
            gaps.append(f"{subject}: candidate_solutions do not name the canonical owner")
    dup = {d.get("finding"): d for d in (blocks.get("duplicate_resolutions") or [])}
    for finding in REQUIRED_DUPLICATE_FINDINGS:
        if finding not in dup:
            gaps.append(f"duplicate_resolutions missing {finding}")
        elif not str(dup[finding].get("disposition") or "").strip():
            gaps.append(f"duplicate resolution {finding} has no disposition")

    # ---- P3 migration plan: typed, acyclic, topological tranches ----
    deps = plan.get("dependencies") or {}
    edges = deps.get("edges") or []
    if len(edges) != EXPECTED_AFTER["dependency_edges"]:
        gaps.append(f"dependency edges are {len(edges)}, expected 203")
    project_needs: dict[str, list[str]] = collections.defaultdict(list)
    for edge in edges:
        source = edge.get("from")
        target = edge.get("to")
        kind = edge.get("kind")
        if kind != "needs":
            gaps.append(f"untyped dependency edge {source}->{target} kind={kind!r} (must be needs)")
        if source not in traced_set or target not in traced_set:
            gaps.append(f"dependency edge {source}->{target} names a non-traced project")
            continue
        if source == target:
            gaps.append(f"dependency edge {source}->{source} is a self edge")
        project_needs[source].append(target)
    # compare with the seed declarations: exactly the same 203 directed pairs
    seed_pairs = set()
    for p in seed.get("projects", []):
        for item in (p.get("meta") or {}).get("depends_on") or []:
            pre = item.get("to") if isinstance(item, dict) else item
            seed_pairs.add((p["key"], pre))
    plan_pairs = {(e.get("from"), e.get("to")) for e in edges}
    if plan_pairs != seed_pairs:
        gaps.append(
            f"plan dependency pairs differ from the seed: missing {sorted(seed_pairs - plan_pairs)[:3]}, extra {sorted(plan_pairs - seed_pairs)[:3]}"
        )
    cycles = check_cycles([(e.get("from"), e.get("to")) for e in edges])
    if cycles:
        gaps.append(f"dependency cycle: {', '.join(cycles[:3])}")

    # tranche sequence
    tranches = plan.get("tranches") or []
    numbers = sorted(t.get("number") for t in tranches)
    if numbers != list(range(len(tranches))) or not tranches:
        gaps.append(f"tranche numbers are not contiguous from 0: {numbers[:5]}")
    tranche_by_number = {t.get("number"): t for t in tranches}
    for entry in projects:
        key = entry.get("key")
        number = entry.get("tranche")
        if number not in tranche_by_number:
            gaps.append(f"{key}: tranche {number!r} has no tranche row")
            continue
        if key not in (tranche_by_number[number].get("projects") or []):
            gaps.append(f"{key}: not listed in tranche {number}.projects")
        meta_tranche = (entry.get("meta") or {}).get("tranche")
        if meta_tranche != number:
            gaps.append(f"{key}: meta.tranche {meta_tranche!r} != tranche {number!r}")
    for number, row in tranche_by_number.items():
        listed = sorted(row.get("projects") or [])
        expected = sorted(k for k in traced if tranche_number.get(k) == number)
        if listed != expected:
            gaps.append(f"tranche {number}: projects list does not match the project tranches")
        if not row.get("entry_criteria") or not row.get("exit_criteria"):
            gaps.append(f"tranche {number}: missing entry or exit criteria")
        exit_text = str(row.get("exit_criteria") or "")
        if "capabilities delivered and proven:" not in exit_text:
            gaps.append(f"tranche {number}: exit criteria does not name capabilities delivered/proven")
        if "benefit transitions realised:" not in exit_text:
            gaps.append(f"tranche {number}: exit criteria does not name benefit transitions")
        for prior in row.get("depends_on_tranches") or []:
            if not isinstance(prior, int) or prior >= number:
                gaps.append(f"tranche {number}: depends_on_tranches names {prior!r}, not an earlier tranche")
        if row.get("state") != "planned":
            gaps.append(f"tranche {number}: state {row.get('state')!r} is not the re-baselined planned state")

    inversions = 0
    same_tranche = 0
    for edge in edges:
        source = edge.get("from")
        target = edge.get("to")
        if source not in tranche_number or target not in tranche_number:
            continue
        ts = tranche_number.get(source)
        tt = tranche_number.get(target)
        if ts == tt:
            same_tranche += 1
            gaps.append(f"inversion: {source} (tranche {ts}) needs {target} in the same tranche")
        elif isinstance(ts, int) and isinstance(tt, int) and tt > ts:
            inversions += 1
            gaps.append(f"inversion: {source} (tranche {ts}) needs {target} (tranche {tt})")
    if plan.get("after", {}).get("tranche_inversions") != inversions:
        gaps.append(f"after.tranche_inversions is {plan.get('after', {}).get('tranche_inversions')!r}, recomputed {inversions}")
    if plan.get("after", {}).get("same_tranche_edges") != same_tranche:
        gaps.append(f"after.same_tranche_edges is {plan.get('after', {}).get('same_tranche_edges')!r}, recomputed {same_tranche}")

    # capabilities delivered/proven and benefit transitions scheduled per tranche
    cap_owner = a2.get("capability_owners") or {}
    cap_sched: dict[str, int] = {}
    for cid, owner in cap_owner.items():
        cap_sched[cid] = tranche_number.get(owner)
    for number, row in tranche_by_number.items():
        want = sorted(c for c, tr in cap_sched.items() if tr == number)
        if sorted(row.get("capabilities_delivered") or []) != want:
            gaps.append(f"tranche {number}: capabilities_delivered does not match the canonical owners in this tranche")
    scheduled_caps = sorted(
        c for row in tranches for c in (row.get("capabilities_delivered") or [])
    )
    if scheduled_caps != sorted(a2.get("capabilities", {})):
        gaps.append("capabilities delivered/proven are not scheduled exactly once across the tranches")

    benefit_schedule = plan.get("benefit_schedule") or []
    sched_ids = sorted(b.get("benefit") for b in benefit_schedule)
    if sched_ids != sorted(a2.get("benefits", {})):
        gaps.append("benefit_schedule is not exactly the 14 A2 benefit records")
    benefit_tranche = {}
    for item in benefit_schedule:
        bid = item.get("benefit")
        projs = item.get("projects") or []
        if not projs:
            gaps.append(f"benefit {bid}: no projects scheduled")
            continue
        want_tr = max(tranche_number.get(p, -1) for p in projs)
        if item.get("tranche") != want_tr:
            gaps.append(f"benefit {bid}: tranche {item.get('tranche')!r} != max link project tranche {want_tr}")
        benefit_tranche[bid] = item.get("tranche")
    for number, row in tranche_by_number.items():
        want_ben = sorted(b for b, tr in benefit_tranche.items() if tr == number)
        if sorted(row.get("benefits_realised") or []) != want_ben:
            gaps.append(f"tranche {number}: benefits_realised does not match the benefit schedule")

    # ---- P4 WBS skeleton ----
    wbs_nodes = plan.get("wbs_nodes") or []
    node_by_id: dict[str, dict] = {}
    for node in wbs_nodes:
        nid = node.get("id")
        if not nid:
            gaps.append("a WBS node has no id")
            continue
        if nid in node_by_id:
            gaps.append(f"duplicate WBS node id {nid}")
        node_by_id[nid] = node
    wp_nodes = [n for n in wbs_nodes if n.get("kind") == "work_package"]
    phase_nodes = [n for n in wbs_nodes if n.get("kind") == "phase"]
    deliverable_nodes = [n for n in wbs_nodes if n.get("kind") == "deliverable"]
    wp_ids = {n["id"] for n in wp_nodes if n.get("id")}
    wp_by_project: dict[str, list[dict]] = collections.defaultdict(list)
    phase_ids_by_project: dict[str, set[str]] = collections.defaultdict(set)
    deliverable_by_project: dict[str, list[dict]] = collections.defaultdict(list)
    new_project_ids = {e.get("id") for e in projects if e.get("key") in owner_new_projects}
    for node in phase_nodes:
        project_key = node.get("project_key")
        if project_key not in traced_set or (
            node.get("project_id") not in aid_ids and node.get("project_id") not in new_project_ids
        ):
            gaps.append(f"orphan phase {node.get('id')}: project {project_key!r} is not a traced project")
            continue
        phase_ids_by_project[project_key].add(node.get("id"))
        if node.get("parent_id") is not None:
            gaps.append(f"phase {node.get('id')}: parent_id must be null")
    for node in wp_nodes:
        project_key = node.get("project_key")
        if project_key not in traced_set:
            gaps.append(f"work package {node.get('id')}: project {project_key!r} is not a traced project")
            continue
        parent = node.get("parent_id")
        if parent not in phase_ids_by_project.get(project_key, set()):
            gaps.append(f"work package {node.get('id')}: parent phase {parent!r} is not a phase of {project_key}")
        wp_by_project[project_key].append(node)
    for node in deliverable_nodes:
        project_key = node.get("project_key")
        if project_key not in traced_set:
            gaps.append(f"deliverable {node.get('id')}: project {project_key!r} is not a traced project")
            continue
        deliverable_by_project[project_key].append(node)

    for key in traced:
        if not phase_ids_by_project.get(key):
            gaps.append(f"orphan phase: project {key} has no phase")
        if not wp_by_project.get(key):
            gaps.append(f"project without work package: {key} has no work_package node")
        if not deliverable_by_project.get(key):
            gaps.append(f"project without deliverable: {key} has no deliverable node")
    for node in phase_nodes:
        project_key = node.get("project_key")
        if project_key in traced_set and not any(
            wp.get("parent_id") == node.get("id") for wp in wp_by_project.get(project_key, [])
        ):
            gaps.append(f"orphan phase {node.get('id')}: phase has no work_package child")

    for key in traced:
        entry = by_key.get(key) or {}
        allowed_reqs = set(entry.get("requirements") or [])
        allowed_outputs = set(entry.get("declared_outputs") or [])
        allowed_scenarios = set(entry.get("scenario_ids") or [])
        unproven = key in gap_projects
        for node in wp_by_project.get(key, []):
            nid = node.get("id")
            reqs = node.get("requirements") or []
            if not reqs:
                gaps.append(f"missing requirement trace on work package {nid} ({key})")
            for rid in reqs:
                if rid not in allowed_reqs:
                    gaps.append(f"work package {nid} ({key}): requirement {rid} is not traced to the project")
            outputs = node.get("outputs") or []
            if not outputs and allowed_outputs:
                gaps.append(f"missing output trace on work package {nid} ({key})")
            for out in outputs:
                if out not in allowed_outputs:
                    gaps.append(f"work package {nid} ({key}): output {out} is not a declared output of the project")
            scenarios = node.get("scenarios") or []
            if unproven:
                if scenarios:
                    gaps.append(
                        f"work package {nid} ({key}): carries scenario trace {scenarios[:3]} but scenario_status is {SCENARIO_NONE_YET!r}"
                    )
            else:
                if not scenarios:
                    gaps.append(f"missing scenario trace on work package {nid} ({key})")
                for sid in scenarios:
                    if sid not in allowed_scenarios:
                        gaps.append(f"work package {nid} ({key}): scenario {sid} is not in the project's scenario set")
        for dl in deliverable_by_project.get(key, []):
            if not (dl.get("requirements") or []):
                gaps.append(f"missing requirement trace on deliverable {dl.get('id')} ({key})")
            if allowed_outputs and not (dl.get("outputs") or []):
                gaps.append(f"missing output trace on deliverable {dl.get('id')} ({key})")
            dl_scenarios = dl.get("scenarios") or []
            if unproven:
                if dl_scenarios:
                    gaps.append(
                        f"deliverable {dl.get('id')} ({key}): carries scenario trace {dl_scenarios[:3]} but scenario_status is {SCENARIO_NONE_YET!r}"
                    )
            elif not dl_scenarios:
                gaps.append(f"missing scenario trace on deliverable {dl.get('id')} ({key})")
        if key in BENEFIT_PROJECTS_WITHOUT_DELIVERABLE:
            dl_ids = {d.get("id") for d in deliverable_by_project.get(key, [])}
            if not dl_ids:
                gaps.append(f"benefit project {key} has no deliverable")

    # scenario inventory: every referenced scenario resolves to a committed source that carries it
    inventory = {}
    for item in plan.get("scenario_inventory") or []:
        inventory[(item.get("id"), item.get("project"))] = item.get("source")
    source_cache: dict[str, str | None] = {}

    def source_text(rel: str):
        if rel not in source_cache:
            path = root / rel
            source_cache[rel] = path.read_text(encoding="utf-8", errors="ignore") if path.is_file() else None
        return source_cache[rel]

    toml_rows: dict[str, tuple[set[str], list[tuple[str, str]]]] = {}
    for (sid, key), rel in inventory.items():
        if not rel or not rel.endswith(".toml") or rel in toml_rows:
            continue
        text = source_text(rel)
        toml_rows[rel] = _toml_scenario_rows(text) if text is not None else (set(), [])
        for a, b in toml_rows[rel][1]:
            gaps.append(
                f"scenario source {rel} has a [[scenario]] row with id {a!r} and verify {b!r}: "
                "a row carrying both with different values is refused"
            )

    def scenario_valid(sid: str, key: str) -> bool:
        rel = inventory.get((sid, key))
        if not rel:
            return False
        text = source_text(rel)
        if text is None:
            return False
        if rel.endswith(".toml"):
            ids, conflicts = toml_rows.get(rel) or _toml_scenario_rows(text)
            if any(sid in pair for pair in conflicts):
                return False
            return sid in ids
        return ("@verify=" + sid) in text

    used_scenarios = set()
    for node in wp_nodes + deliverable_nodes:
        key = node.get("project_key")
        for sid in node.get("scenarios") or []:
            used_scenarios.add((sid, key))
    for sid, key in sorted(used_scenarios):
        if not scenario_valid(sid, key):
            gaps.append(f"scenario {sid} ({key}) does not resolve to a committed source carrying it")
    for (sid, key), rel in inventory.items():
        if not scenario_valid(sid, key):
            gaps.append(f"scenario inventory entry {sid} ({key}) -> {rel} does not carry the id")

    # a behavioural project's scenarios are never sourced to a markdown plan document or a
    # test_audit_*.py audit row (a scenario that is only prose or an audit-tooling check is not
    # behavioural evidence).
    for key in traced:
        if key in gap_projects:
            continue
        entry = by_key.get(key) or {}
        for sid in entry.get("scenario_ids") or []:
            rel = inventory.get((sid, key))
            if rel and not _is_behavioural_source(rel):
                gaps.append(
                    f"{key}: scenario {sid} is sourced to {rel}, which is not a behavioural source "
                    "(markdown plan document or test_audit *.py audit row)"
                )

    # WBS typed needs edges
    wbs_edges = plan.get("wbs_dependencies") or []
    project_of_node = {n["id"]: n.get("project_key") for n in wbs_nodes if n.get("id")}
    wp_edge_pairs = []
    for edge in wbs_edges:
        source = edge.get("from")
        target = edge.get("to")
        if edge.get("kind") != "needs":
            gaps.append(f"untyped WBS edge {source}->{target} kind={edge.get('kind')!r} (must be needs)")
        if source not in wp_ids or target not in wp_ids:
            gaps.append(f"WBS edge {source}->{target} names a node that is not a work_package")
            continue
        if source == target:
            gaps.append(f"WBS edge {source}->{source} is a self edge")
        wp_edge_pairs.append((source, target))
        src_key = project_of_node.get(source)
        tgt_key = project_of_node.get(target)
        ts = tranche_number.get(src_key)
        tt = tranche_number.get(tgt_key)
        if isinstance(ts, int) and isinstance(tt, int):
            if tt == ts:
                gaps.append(f"WBS inversion: {source} ({src_key} tranche {ts}) needs {target} ({tgt_key} same tranche)")
            elif tt > ts:
                gaps.append(f"WBS inversion: {source} ({src_key} tranche {ts}) needs {target} ({tgt_key} tranche {tt})")
    wbs_cycles = check_cycles(wp_edge_pairs)
    if wbs_cycles:
        gaps.append(f"WBS dependency cycle: {', '.join(wbs_cycles[:3])}")
    # coverage: every project-level needs edge has at least one WBS needs edge between the projects
    wbs_project_pairs = {
        (project_of_node.get(s), project_of_node.get(t)) for s, t in wp_edge_pairs
    }
    for source, target in plan_pairs:
        if (source, target) not in wbs_project_pairs:
            gaps.append(f"WBS needs edges do not cover project edge {source}->{target}")

    # R2 sequencing-table shape (scripts/ci/sequencing.py normalize_table reads these keys)
    for field in ("tranches", "wbs_nodes"):
        if not isinstance(plan.get(field), list):
            gaps.append(f"sequencing shape: {field} is not a list")
    for field in ("wbs_dependencies", "project_baselines"):
        if not isinstance(plan.get(field), list):
            gaps.append(f"sequencing shape: {field} is not a list")
    if not isinstance(plan.get("dependencies"), dict):
        gaps.append("sequencing shape: dependencies is not an object")
    if not isinstance(plan.get("projects"), list):
        gaps.append("sequencing shape: projects is not a list")
    for node in wp_nodes:
        for field in ("project_id", "kind", "status", "id"):
            if node.get(field) is None:
                gaps.append(f"sequencing shape: work_package {node.get('id')} lacks {field}")
    for row in tranches:
        if not isinstance(row.get("number"), int) or not row.get("state"):
            gaps.append(f"sequencing shape: tranche row lacks number/state: {row.get('name')}")

    # ---- P6 owner decisions ----
    decisions = plan.get("owner_decisions") or []
    by_decision: dict[str, dict] = {}
    for decision in decisions:
        did = decision.get("id")
        if did in by_decision:
            gaps.append(f"duplicate owner decision {did}")
        by_decision[did] = decision
        status = decision.get("status")
        if status not in ("pending-owner", "decided"):
            gaps.append(f"owner decision {did} status is {status!r}, expected pending-owner or decided")
        elif status == "decided":
            if not str(decision.get("answer") or "").strip():
                gaps.append(f"owner decision {did} is decided but carries no answer")
            if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", str(decision.get("decided_at") or "")):
                gaps.append(f"owner decision {did} is decided but carries no decided_at date")
        blocks = decision.get("blocks")
        if not isinstance(blocks, dict) or not str(blocks.get("summary") or "").strip():
            gaps.append(f"owner decision {did}: blocks.summary is missing")
        else:
            for proj in blocks.get("projects") or []:
                if proj not in traced_set:
                    gaps.append(f"owner decision {did}: blocks project {proj!r} is not a traced project")
            for tr in blocks.get("tranches") or []:
                if tr not in tranche_by_number:
                    gaps.append(f"owner decision {did}: blocks tranche {tr!r} that does not exist")
    for did in REQUIRED_OWNER_DECISIONS:
        if did not in by_decision:
            gaps.append(f"owner decision {did} is missing from the register")
    # the named topics block the sequence/skeleton parts the plan names
    descendants: dict[str, set[str]] = collections.defaultdict(set)
    for source in traced:
        stack = [source]
        while stack:
            cur = stack.pop()
            for dep, pres in project_needs.items():
                if cur in pres and dep not in descendants[source]:
                    descendants[source].add(dep)
                    stack.append(dep)
    m2_blocked = {"M2"} | descendants.get("M2", set())
    od14 = by_decision.get("OD-14", {}).get("blocks", {}).get("projects", [])
    for key in sorted(m2_blocked):
        if key not in od14:
            gaps.append(f"owner decision OD-14 (M2) does not name blocked project {key}")
    if "M6" not in (by_decision.get("OD-22", {}).get("blocks", {}).get("projects") or []):
        gaps.append("owner decision OD-22 does not name M6")
    m3_blocks = by_decision.get("DEC-M3-DEFERRAL", {}).get("blocks", {}).get("projects", [])
    for key in ("M3", "M6", "M7"):
        if key not in m3_blocks:
            gaps.append(f"owner decision DEC-M3-DEFERRAL does not name blocked project {key}")
    for did, key in (("DEC-M7", "M7"), ("DEC-W1", "W1"), ("DEC-ASSET", "ASSET"), ("OD-01", "GEMBA-WALK")):
        if key not in (by_decision.get(did, {}).get("blocks", {}).get("projects") or []):
            gaps.append(f"owner decision {did} does not name blocked project {key}")
    arch_blocked = by_decision.get("OD-27", {}).get("blocks", {}).get("projects", [])
    for key in EXPECTED_ARCH:
        if key not in arch_blocked:
            gaps.append(f"owner decision OD-27 does not name blocked project {key}")
    if len(by_decision.get("DEC-ORPHAN-WBS", {}).get("blocks", {}).get("skeleton") or []) != 9:
        gaps.append("owner decision DEC-ORPHAN-WBS does not name the 9 orphan phase nodes")

    # ---- dispositions ----
    gap_disp = dispositions.get("behavioural_scenario_gaps") or {}
    declared_gaps = sorted(r.get("project") for r in (gap_disp.get("projects") or []))
    if gap_disp.get("count") != len(gap_projects):
        gaps.append(
            f"dispositions.behavioural_scenario_gaps.count is {gap_disp.get('count')!r}, expected {len(gap_projects)}"
        )
    if declared_gaps != gap_projects:
        gaps.append(
            "dispositions.behavioural_scenario_gaps.projects does not equal the projects with "
            f"scenario_status {SCENARIO_NONE_YET!r}: missing {sorted(set(gap_projects) - set(declared_gaps))[:4]}, "
            f"extra {sorted(set(declared_gaps) - set(gap_projects))[:4]}"
        )
    for row in gap_disp.get("projects") or []:
        if not str(row.get("reason") or "").strip():
            gaps.append(f"behavioural_scenario_gaps row {row.get('project')} has no reason")
    gap_removed = {
        row.get("project"): set(row.get("removed_scenario_ids") or [])
        for row in (gap_disp.get("projects") or [])
    }
    for key in gap_projects:
        manifest_file = root / "acceptance" / "programme" / f"{key}.toml"
        if not manifest_file.is_file():
            continue
        manifest_ids = _toml_scenario_block_ids(manifest_file.read_text(encoding="utf-8", errors="ignore"))
        unexpected = sorted(manifest_ids - gap_removed.get(key, set()))
        if unexpected:
            gaps.append(
                f"{key}: scenario_status is {SCENARIO_NONE_YET!r} but its manifest declares scenario rows "
                f"{unexpected[:4]} not recorded in dispositions.behavioural_scenario_gaps.removed_scenario_ids"
            )
    snap_orphan = sorted(
        w["id"]
        for w in snapshot.get("wbs_nodes", [])
        if w.get("kind") == "phase" and w.get("project_id") not in aid_ids
    )
    orphan_rows = dispositions.get("orphan_phases") or []
    if sorted(r.get("id") for r in orphan_rows) != snap_orphan:
        gaps.append("dispositions.orphan_phases does not match the 9 snapshot orphan phases")
    for row in orphan_rows:
        if not str(row.get("disposition") or "").strip():
            gaps.append(f"orphan phase {row.get('id')} has no disposition")
    benefit_rows = dispositions.get("benefit_projects_without_deliverable") or []
    if sorted(r.get("project") for r in benefit_rows) != BENEFIT_PROJECTS_WITHOUT_DELIVERABLE:
        gaps.append("dispositions.benefit_projects_without_deliverable does not name the 6 A2-F-20 projects")
    for row in benefit_rows:
        node = node_by_id.get(row.get("deliverable"))
        if not node or node.get("kind") != "deliverable" or node.get("project_key") != row.get("project"):
            gaps.append(
                f"benefit project {row.get('project')} deliverable {row.get('deliverable')!r} is not a deliverable node of that project"
            )

    # ---- before / after metrics recomputed ----
    before = plan.get("before") or {}
    recomputed = recompute_before(snapshot, seed, a2)
    for field, value in recomputed.items():
        if before.get(field) != value:
            gaps.append(f"before.{field} is {before.get(field)!r}, recomputed {value!r}")
    after_expected = {
        "traced_projects": len(traced),
        "untranched_rows_dispositioned": len(untranched_rows),
        "projects_with_work_package": len(wp_by_project),
        "projects_without_work_package": len(traced) - len(wp_by_project),
        "work_packages": len(wp_nodes),
        "deliverables": len(deliverable_nodes),
        "phases": len(phase_nodes),
        "orphan_phases": sum(
            1 for n in phase_nodes if (n.get("project_key") not in traced_set)
        ),
        "orphan_phases_dispositioned": len(orphan_rows),
        "benefit_projects_without_deliverable": sum(
            1 for k in BENEFIT_PROJECTS_WITHOUT_DELIVERABLE if not deliverable_by_project.get(k)
        ),
        "dependency_edges": len(edges),
        "typed_needs_edges": sum(1 for e in edges if e.get("kind") == "needs"),
        "untyped_edges": sum(1 for e in edges if e.get("kind") != "needs"),
        "tranches": len(tranches),
        "capabilities_scheduled": len(scheduled_caps),
        "benefit_records_scheduled": len(benefit_schedule),
        "wbs_dependencies": len(wbs_edges),
        "owner_decisions_pending": sum(
            1 for d in decisions if d.get("status") == "pending-owner"
        ),
    }
    after = plan.get("after") or {}
    for field, value in after_expected.items():
        if after.get(field) != value:
            gaps.append(f"after.{field} is {after.get(field)!r}, recomputed {value!r}")
    return gaps


EXPECTED_ARCH = ["ARCH-BIZ", "ARCH-DATA", "ARCH-MODEL", "ARCH-PRELIM", "ARCH-PRINCIPLES"]


def recompute_before(snapshot: dict, seed: dict, a2: dict) -> dict:
    projects = snapshot.get("projects", [])
    by_id = {p["id"]: p for p in projects}
    by_key = {p["key"]: p for p in projects}
    wbs = snapshot.get("wbs_nodes", [])
    deps = snapshot.get("dependencies", [])
    # The before state is the 2026-12-25 snapshot: a traced project must exist in that snapshot
    # (the owner-decision projects added later are not part of the before measurement). The
    # snapshot rows with no tranche are the untranched rows registered by DEC-PROBES.
    untranched = sorted(p["key"] for p in projects if p.get("tranche") is None)
    traced = (set(a2.get("projects", {}).keys()) & set(by_key)) - set(untranched)
    wp_projects = {w["project_id"] for w in wbs if w.get("kind") == "work_package"}
    dl_projects = {w["project_id"] for w in wbs if w.get("kind") == "deliverable"}
    phase_nodes = [w for w in wbs if w.get("kind") == "phase"]
    orphan = [w for w in phase_nodes if w.get("project_id") not in by_id]
    benefit_projects = set()
    for ben in a2.get("benefits", {}).values():
        for link in ben.get("links", []):
            for key in link.get("projects", []):
                if key in traced:
                    benefit_projects.add(key)
    benefit_without_deliverable = sorted(
        k for k in benefit_projects if by_key[k]["id"] not in dl_projects
    )
    # A2-F-20: the 6 projects whose benefit links resolve to declared-output prose, not a WBS node
    benefit_without_declared_deliverable = sorted(
        k
        for k in BENEFIT_PROJECTS_WITHOUT_DELIVERABLE
        if by_key[k]["id"] not in dl_projects
    )
    edges = []
    for p in seed.get("projects", []):
        for item in (p.get("meta") or {}).get("depends_on") or []:
            pre = item.get("to") if isinstance(item, dict) else item
            edges.append((p["key"], pre, not isinstance(item, dict)))
    tranche = {p["key"]: p.get("tranche") for p in projects}
    measured = {p["key"]: p.get("measured_status") for p in projects}
    same = sorted(
        [d, p]
        for d, p, _u in edges
        if tranche.get(d) is not None and tranche.get(p) is not None and tranche[d] == tranche[p]
    )
    inversions = sorted(
        [d, p]
        for d, p, _u in edges
        if tranche.get(d) is not None
        and tranche.get(p) is not None
        and tranche[p] > tranche[d]
    )
    clusters = {}
    cluster_edges = 0
    for d, p, _u in edges:
        if measured.get(p) == "proposed":
            clusters.setdefault(d, []).append(p)
            cluster_edges += 1
    return {
        "snapshot_projects": len(projects),
        "traced_projects": len(traced),
        "untranched_rows": len(untranched),
        "projects_with_work_package": len(wp_projects),
        "projects_without_work_package": len(projects) - len(wp_projects),
        "work_packages": sum(1 for w in wbs if w.get("kind") == "work_package"),
        "deliverables": sum(1 for w in wbs if w.get("kind") == "deliverable"),
        "deliverable_projects": len(dl_projects),
        "benefit_projects_without_deliverable": len(benefit_without_declared_deliverable),
        "wbs_nodes": len(wbs),
        "phases": len(phase_nodes),
        "orphan_phases": len(orphan),
        "dependency_edges": len(edges),
        "typed_needs_edges": sum(1 for e in deps if e.get("typed") and e.get("kind") == "needs"),
        "untyped_edges": sum(1 for e in deps if not e.get("typed")),
        "same_tranche_edges": len(same),
        "inversions": len(inversions),
        "claimed_status_violation_clusters": len(clusters),
        "claimed_status_violation_edges": cluster_edges,
    }


def unnamed_links(plan: dict) -> tuple[list[str], int]:
    """(each link that does not name the result it uses, the number of links).

    A link names that result in `result`. A link without one is only reported: it stays in the plan
    and every order and cycle check still counts it, until somebody decides on it (#4749).
    """
    titles = {
        node.get("id"): f"{node.get('title') or node.get('name')} ({node.get('id')})"
        for node in plan.get("wbs_nodes") or []
    }
    links = [
        *(("project", edge) for edge in (plan.get("dependencies") or {}).get("edges") or []),
        *(("work package", edge) for edge in plan.get("wbs_dependencies") or []),
    ]
    unnamed = [
        f"{level} link: {titles.get(edge.get('from'), edge.get('from'))} needs "
        f"{titles.get(edge.get('to'), edge.get('to'))}"
        for level, edge in links
        if not (isinstance(edge.get("result"), str) and edge["result"].strip())
    ]
    return unnamed, len(links)


def load_all(root: Path):
    plan = read_json(root / PLAN)
    snapshot = read_json(root / SNAPSHOT)
    a2 = read_json(root / A2_MATRIX)
    seed = read_json(root / SEED_PROGRAMME)
    return plan, snapshot, a2, seed


def self_test() -> int:
    root = ROOT
    plan, snapshot, a2, seed = load_all(root)
    failures = 0

    def expect(label: str, mutated: dict, needle: str) -> None:
        nonlocal failures
        found = check_plan(mutated, snapshot, a2, seed, root)
        if not any(needle in g for g in found):
            print(f"FAIL: self-test {label}: {needle!r} not named in {found[:3]}")
            failures += 1

    clean = check_plan(plan, snapshot, a2, seed, root)
    if clean:
        print("FAIL: self-test clean plan is not clean:", clean[:5])
        failures += 1

    # 1. inversion: move a prerequisite to a later tranche than its dependent
    bad = copy.deepcopy(plan)
    for entry in bad["projects"]:
        if entry["key"] == "M2":
            entry["tranche"] = 5
            entry["meta"]["tranche"] = 5
    expect("inversion", bad, "inversion")

    # 2. untyped edge
    bad = copy.deepcopy(plan)
    bad["dependencies"]["edges"][0]["kind"] = ""
    expect("untyped edge", bad, "untyped dependency edge")
    bad = copy.deepcopy(plan)
    bad["wbs_dependencies"][0]["kind"] = "informs"
    expect("untyped WBS edge", bad, "untyped WBS edge")

    # 3. cycle: add a root edge back to the last tranche
    bad = copy.deepcopy(plan)
    bad["dependencies"]["edges"].append({"from": "T0", "to": "T12", "kind": "needs"})
    expect("project cycle", bad, "dependency cycle")
    bad = copy.deepcopy(plan)
    wp0 = next(n["id"] for n in bad["wbs_nodes"] if n["kind"] == "work_package" and n["project_key"] == "T0")
    wp12 = next(n["id"] for n in bad["wbs_nodes"] if n["kind"] == "work_package" and n["project_key"] == "T12")
    bad["wbs_dependencies"].append({"from": wp0, "to": wp12, "kind": "needs"})
    expect("WBS cycle", bad, "WBS dependency cycle")

    # 4. orphan phase
    bad = copy.deepcopy(plan)
    bad["wbs_nodes"].append(
        {
            "id": "00000000-0000-0000-0000-000000000001",
            "project_id": "00000000-0000-0000-0000-000000000002",
            "project_key": "GHOST",
            "parent_id": None,
            "kind": "phase",
            "title": "orphan phase",
            "status": "open",
            "position": 0,
        }
    )
    expect("orphan phase", bad, "orphan phase")

    # 5. project without work package
    bad = copy.deepcopy(plan)
    bad["wbs_nodes"] = [
        n for n in bad["wbs_nodes"] if not (n["kind"] == "work_package" and n["project_key"] == "S00")
    ]
    expect("project without WP", bad, "project without work package: S00")

    # 6. missing requirement / output / benefit trace
    bad = copy.deepcopy(plan)
    wp = next(n for n in bad["wbs_nodes"] if n["kind"] == "work_package")
    wp["requirements"] = []
    expect("missing requirement trace", bad, "missing requirement trace")
    bad = copy.deepcopy(plan)
    wp = next(
        n
        for n in bad["wbs_nodes"]
        if n["kind"] == "work_package" and n["project_key"] == "T1"
    )
    wp["outputs"] = []
    expect("missing output trace", bad, "missing output trace")
    bad = copy.deepcopy(plan)
    bad["benefit_schedule"] = bad["benefit_schedule"][1:]
    expect("missing benefit trace", bad, "benefit_schedule is not exactly the 14")

    # 7. duplicate canonical owner
    bad = copy.deepcopy(plan)
    extra = copy.deepcopy(bad["solution_blocks"]["capabilities"][0])
    extra["canonical_owner_project"] = "T2"
    bad["solution_blocks"]["capabilities"].append(extra)
    expect("duplicate canonical owner", bad, "capability solution blocks")

    # 8. an unknown owner-decision status and a decided decision without an answer
    bad = copy.deepcopy(plan)
    bad["owner_decisions"][0]["status"] = "done"
    expect("invalid owner decision status", bad, "expected pending-owner or decided")
    bad = copy.deepcopy(plan)
    bad["owner_decisions"][0]["answer"] = ""
    expect("decided without answer", bad, "carries no answer")

    # 9. before / after drift
    bad = copy.deepcopy(plan)
    bad["before"]["untyped_edges"] = 0
    expect("before drift", bad, "before.untyped_edges")
    bad = copy.deepcopy(plan)
    bad["after"]["orphan_phases"] = 9
    expect("after drift", bad, "after.orphan_phases")

    # 10. missing architecture contract
    bad = copy.deepcopy(plan)
    del bad["projects"][0]["architecture_contract"]
    expect("missing architecture contract", bad, "missing architecture_contract")

    # 11. scenario_status: missing, unknown, inconsistent either way, and gap-list drift
    bad = copy.deepcopy(plan)
    del bad["projects"][0]["scenario_status"]
    expect("missing scenario_status", bad, "scenario_status is None")
    bad = copy.deepcopy(plan)
    bad["projects"][0]["scenario_status"] = "maybe"
    expect("unknown scenario_status", bad, "scenario_status is 'maybe'")
    bad = copy.deepcopy(plan)
    behavioural = next(p for p in bad["projects"] if p.get("scenario_status") == SCENARIO_BEHAVIOURAL)
    behavioural["scenario_ids"] = []
    behavioural["scenarios"] = []
    expect("behavioural without scenarios", bad, "declares no scenarios")
    bad = copy.deepcopy(plan)
    gap_row = next(p for p in bad["projects"] if p.get("scenario_status") == SCENARIO_NONE_YET)
    gap_row["scenario_ids"] = ["GHOST.1"]
    gap_row["scenarios"] = ["GHOST.1"]
    expect("gap with scenarios", bad, "but the project declares scenarios")
    bad = copy.deepcopy(plan)
    bad["dispositions"]["behavioural_scenario_gaps"]["count"] = 0
    expect("gap count drift", bad, "behavioural_scenario_gaps.count")
    bad = copy.deepcopy(plan)
    bad["dispositions"]["behavioural_scenario_gaps"]["projects"] = bad["dispositions"][
        "behavioural_scenario_gaps"
    ]["projects"][1:]
    expect("gap list drift", bad, "behavioural_scenario_gaps.projects")
    bad = copy.deepcopy(plan)
    behavioural_entry = next(p for p in bad["projects"] if p.get("scenario_status") == SCENARIO_BEHAVIOURAL)
    bid = behavioural_entry["scenario_ids"][0]
    inv_row = next(i for i in bad["scenario_inventory"] if i["project"] == behavioural_entry["key"] and i["id"] == bid)
    inv_row["source"] = "docs/plans/architecture/a3-rebaseline-2026-12-26.md"
    expect("markdown scenario source", bad, "which is not a behavioural source")
    bad = copy.deepcopy(plan)
    inv_row = next(i for i in bad["scenario_inventory"] if i["project"] == behavioural_entry["key"] and i["id"] == bid)
    inv_row["source"] = "scripts/ci/tests/test_audit_p0.py"
    expect("audit scenario source", bad, "which is not a behavioural source")
    bad = copy.deepcopy(plan)
    gap_row = next(r for r in bad["dispositions"]["behavioural_scenario_gaps"]["projects"] if r["project"] == "P0")
    gap_row["removed_scenario_ids"] = [s for s in gap_row["removed_scenario_ids"] if s != "P0.1"]
    expect("gap manifest row not recorded", bad, "not recorded in dispositions.behavioural_scenario_gaps.removed_scenario_ids")

    ids, conflicts = _toml_scenario_rows('[[scenario]]\nid = "X.1"\nverify = "Y.1"\n')
    if ids or conflicts != [("X.1", "Y.1")]:
        print(f"FAIL: self-test toml conflict: ids={ids!r} conflicts={conflicts!r}")
        failures += 1
    ids, conflicts = _toml_scenario_rows('[[scenario]]\nid = "X.1"\n[[scenario]]\nverify = "Y.1"\n')
    if sorted(ids) != ["X.1", "Y.1"] or conflicts:
        print(f"FAIL: self-test toml id/verify rows: ids={ids!r} conflicts={conflicts!r}")
        failures += 1

    print("ok: self-test" if failures == 0 else f"FAIL: self-test ({failures} failures)")
    return 1 if failures else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Check the A3 re-derived plan and WBS skeleton")
    parser.add_argument("--check", action="store_true", help="validate the committed artefacts (default)")
    parser.add_argument("--self-test", action="store_true", help="run the negative fixtures")
    parser.add_argument(
        "--links", action="store_true", help="list each link that does not name the result it uses"
    )
    parser.add_argument("--root", default=str(ROOT), help="repository root")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    root = Path(args.root).resolve()
    if args.links:
        unnamed, total = unnamed_links(read_json(root / PLAN))
        for link in unnamed:
            print(f"  - {link}: names no result; it stays in force until it is decided")
        print(f"{len(unnamed)} of {total} link(s) name no result")
        return 1 if unnamed or not total else 0
    plan, snapshot, a2, seed = load_all(root)
    gaps = check_plan(plan, snapshot, a2, seed, root)
    not_proven = sorted(
        p.get("key") for p in plan.get("projects", []) if p.get("scenario_status") == SCENARIO_NONE_YET
    )
    print(
        f"NOT PROVEN: {len(not_proven)} project(s) have no behavioural scenario yet: "
        + ", ".join(not_proven)
    )
    if gaps:
        print(f"FAIL: {len(gaps)} remediation-plan gap(s)")
        for gap in gaps[:80]:
            print("  - " + gap)
        if len(gaps) > 80:
            print(f"  ... and {len(gaps) - 80} more")
        return 1
    after = plan.get("after", {})
    print(
        "ok: remediation plan clean — {projects} projects re-baselined, {edges} typed needs edges, "
        "0 inversion, 0 untyped edge, 0 cycle, 0 orphan phase, 0 project without work package, "
        "{wps} work packages, {tranches} tranches".format(
            projects=after.get("traced_projects"),
            edges=after.get("dependency_edges"),
            wps=after.get("work_packages"),
            tranches=after.get("tranches"),
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
