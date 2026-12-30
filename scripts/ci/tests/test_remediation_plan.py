#!/usr/bin/env python3
"""Scenario tests for the A3 re-derived plan, dependency order and WBS skeleton (#3807).

Run through the harness:
    bash scripts/ci/tests/remediation_plan.sh REPLAN.1
    ...
    bash scripts/ci/tests/remediation_plan.sh all

Each scenario prints `ok: REPLAN.n` on success and `FAIL: REPLAN.n` with its gaps on failure.
Offline: reads committed files only; no network, no clock, no database.
"""

from __future__ import annotations

import collections
import copy
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CHECKER = ROOT / "scripts" / "check-remediation-plan.py"
DOC = ROOT / "docs/plans/architecture/a3-rebaseline-2026-12-26.md"

SCENARIOS = [f"REPLAN.{n}" for n in range(1, 8)]
EXPECTED_BENEFIT_PROJECTS = ["A1", "C1", "M3", "M4", "M5A", "W1"]
REQUIRED_DECISIONS = [
    "OD-01", "OD-14", "OD-22", "OD-27",
    *(f"OD-{n}" for n in range(33, 45)),
    "DEC-M3-DEFERRAL", "DEC-M7", "DEC-W1", "DEC-ASSET", "DEC-ORPHAN-WBS", "DEC-PROBES",
    *(f"ADR-0043-{n}" for n in range(1, 6)),
    "OD-49",
]


def load_checker():
    spec = importlib.util.spec_from_file_location("check_remediation_plan", CHECKER)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load {CHECKER}")
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


chk = load_checker()
PLAN, SNAPSHOT, A2, SEED = chk.load_all(ROOT)
A2_TRACED = sorted(A2["projects"])


def ok(condition: bool, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


def gaps_of(plan: dict) -> list[str]:
    return chk.check_plan(plan, SNAPSHOT, A2, SEED, ROOT)


def scenario_1() -> list[str]:
    """Every traced project is re-baselined; the 3 untranched rows are dispositioned."""
    gaps: list[str] = []
    gaps.extend(gaps_of(PLAN))
    projects = PLAN.get("projects") or []
    ok(len(projects) == 86, f"projects count is {len(projects)}, expected 86", gaps)
    ok(sorted(e.get("key") for e in projects) == A2_TRACED,
       "project keys are not exactly the 86 traced A2 projects", gaps)
    for entry in projects:
        key = entry.get("key")
        for field in ("outcome", "boundary", "capability", "architecture_contract",
                      "declared_outputs", "requirements", "benefits", "canonical_components",
                      "canonical_interfaces", "tranche"):
            ok(field in entry, f"{key}: missing field {field}", gaps)
        contract = entry.get("architecture_contract") or {}
        for field in ("adm_phase", "plateau", "mandatory_artefacts", "compliance_gate"):
            ok(field in contract, f"{key}: architecture_contract missing {field}", gaps)
        ok(bool(entry.get("requirements")), f"{key}: no requirement ids", gaps)
        ok(isinstance(entry.get("declared_outputs"), list), f"{key}: declared_outputs not a list", gaps)
    untranched = (PLAN.get("dispositions") or {}).get("untranched_rows") or []
    ok(len(untranched) == 3, f"untranched rows dispositioned: {len(untranched)}, expected 3", gaps)
    # negative fixture: drop one project's architecture contract
    bad = copy.deepcopy(PLAN)
    bad["projects"][0].pop("architecture_contract", None)
    ok(any("missing architecture_contract" in g for g in gaps_of(bad)),
       "negative fixture: a project without an architecture contract passed", gaps)
    # negative fixture: drop an untranched disposition
    bad = copy.deepcopy(PLAN)
    bad["dispositions"]["untranched_rows"] = bad["dispositions"]["untranched_rows"][:2]
    ok(any("untranched_rows disposition" in g for g in gaps_of(bad)),
       "negative fixture: only 2 untranched dispositions passed", gaps)
    return gaps


def scenario_2() -> list[str]:
    """One canonical owner per capability and owner subject; duplicates dispositioned."""
    gaps: list[str] = []
    gaps.extend(gaps_of(PLAN))
    # every repeat of the owner map in the plan is the derived one, and the derivation can fail
    for mode in ("--check", "--self-test"):
        derived = subprocess.run(
            [sys.executable, "-I", str(ROOT / "scripts/derive-remediation-ownership.py"), mode],
            capture_output=True, text=True, check=False,
        )
        ok(derived.returncode == 0, f"derived ownership {mode}: {derived.stdout.strip()}", gaps)
    blocks = PLAN.get("solution_blocks") or {}
    caps = blocks.get("capabilities") or []
    owners = blocks.get("owners") or []
    ok(len(caps) == 24, f"capability blocks: {len(caps)}, expected 24", gaps)
    ok(len(owners) == 138, f"owner blocks: {len(owners)}, expected 138", gaps)
    cap_owners = {b.get("subject"): b.get("canonical_owner_project") for b in caps}
    ok(cap_owners == (A2.get("capability_owners") or {}),
       "capability canonical owners do not match the A2 capability_owners", gaps)
    for block in owners:
        if block.get("subject") == "R-E04":
            ok(block.get("canonical_owner_project") is None and block.get("gaps"),
               "R-E04 must be reference-only with a recorded gap", gaps)
        else:
            ok(block.get("canonical_owner_project") in A2_TRACED,
               f"{block.get('subject')}: canonical owner does not resolve", gaps)
        ok(isinstance(block.get("candidate_solutions"), list),
           f"{block.get('subject')}: no candidate_solutions", gaps)
    findings = {d.get("finding"): d for d in blocks.get("duplicate_resolutions") or []}
    for finding in ("A2-F-04", "A2-F-07", "A2-F-10", "A2-F-16", "A2-F-19", "A2-F-20", "A2-F-24"):
        ok(finding in findings, f"duplicate resolution for {finding} missing", gaps)
    # negative fixture: second canonical owner for a capability
    bad = copy.deepcopy(PLAN)
    extra = copy.deepcopy(bad["solution_blocks"]["capabilities"][0])
    extra["canonical_owner_project"] = "T2"
    bad["solution_blocks"]["capabilities"].append(extra)
    ok(any("capability solution blocks" in g or "duplicate" in g.lower() for g in gaps_of(bad)),
       "negative fixture: a duplicate capability owner passed", gaps)
    # negative fixture: duplicate owner subject
    bad = copy.deepcopy(PLAN)
    bad["solution_blocks"]["owners"].append(copy.deepcopy(bad["solution_blocks"]["owners"][0]))
    ok(any("duplicate owner entry" in g for g in gaps_of(bad)),
       "negative fixture: a duplicate owner subject passed", gaps)
    return gaps


def scenario_3() -> list[str]:
    """203 typed needs edges; tranche sequence is their topological order, zero inversions."""
    gaps: list[str] = []
    gaps.extend(gaps_of(PLAN))
    edges = (PLAN.get("dependencies") or {}).get("edges") or []
    ok(len(edges) == 203, f"dependency edges: {len(edges)}, expected 203", gaps)
    untyped = [e for e in edges if e.get("kind") != "needs"]
    ok(not untyped, f"{len(untyped)} untyped edges remain", gaps)
    ok(sum(1 for e in edges if e.get("was_untyped")) == 28,
       "the 28 previously untyped edges are not recorded", gaps)
    tranche = {e.get("key"): e.get("tranche") for e in PLAN.get("projects") or []}
    inversions = [e for e in edges if tranche.get(e.get("to"), -1) >= tranche.get(e.get("from"), -1)]
    ok(not inversions, f"{len(inversions)} edges are not strictly earlier-tranche", gaps)
    ok(chk.check_cycles([(e.get("from"), e.get("to")) for e in edges]) == [],
       "the project needs graph has a cycle", gaps)
    before = PLAN.get("before") or {}
    after = PLAN.get("after") or {}
    ok(before.get("untyped_edges") == 28, "before.untyped_edges is not 28", gaps)
    ok(before.get("same_tranche_edges") == 6, "before.same_tranche_edges is not 6", gaps)
    ok(before.get("claimed_status_violation_clusters") == 3,
       "before.claimed_status_violation_clusters is not 3", gaps)
    ok(after.get("untyped_edges") == 0, "after.untyped_edges is not 0", gaps)
    ok(after.get("same_tranche_edges") == 0, "after.same_tranche_edges is not 0", gaps)
    ok(after.get("tranche_inversions") == 0, "after.tranche_inversions is not 0", gaps)
    ok(after.get("claimed_status_violation_clusters") == 0,
       "after.claimed_status_violation_clusters is not 0", gaps)
    tranches = PLAN.get("tranches") or []
    ok(len(tranches) == 14, f"tranches: {len(tranches)}, expected 14", gaps)
    for row in tranches:
        ok(row.get("state") == "planned", f"tranche {row.get('number')} state is not planned", gaps)
        ok("capabilities delivered and proven:" in str(row.get("exit_criteria")),
           f"tranche {row.get('number')} exit criteria lack capabilities", gaps)
        ok("benefit transitions realised:" in str(row.get("exit_criteria")),
           f"tranche {row.get('number')} exit criteria lack benefit transitions", gaps)
        ok(bool(row.get("entry_criteria")), f"tranche {row.get('number')} lacks entry criteria", gaps)
    ok(sum(len(t.get("capabilities_delivered") or []) for t in tranches) == 24,
       "capabilities are not scheduled exactly once across tranches", gaps)
    ok(len(PLAN.get("benefit_schedule") or []) == 14,
       "benefit schedule is not the 14 benefit records", gaps)
    # negative fixtures: inversion, untyped edge, cycle
    bad = copy.deepcopy(PLAN)
    for entry in bad["projects"]:
        if entry["key"] == "M2":
            entry["tranche"] = 5
            entry["meta"]["tranche"] = 5
    ok(any("inversion" in g for g in gaps_of(bad)),
       "negative fixture: an inverted edge passed", gaps)
    bad = copy.deepcopy(PLAN)
    bad["dependencies"]["edges"][0]["kind"] = ""
    ok(any("untyped dependency edge" in g for g in gaps_of(bad)),
       "negative fixture: an untyped edge passed", gaps)
    bad = copy.deepcopy(PLAN)
    bad["dependencies"]["edges"].append({"from": "T0", "to": "T12", "kind": "needs"})
    ok(any("dependency cycle" in g for g in gaps_of(bad)),
       "negative fixture: a dependency cycle passed", gaps)
    bad = copy.deepcopy(PLAN)
    bad["tranches"][0]["exit_criteria"] = "done"
    ok(any("exit criteria" in g for g in gaps_of(bad)),
       "negative fixture: a tranche without capability/benefit criteria passed", gaps)
    return gaps


def scenario_4() -> list[str]:
    """WBS skeleton: every project has phases -> work packages traced to requirement/output/scenario."""
    gaps: list[str] = []
    gaps.extend(gaps_of(PLAN))
    nodes = PLAN.get("wbs_nodes") or []
    wps = [n for n in nodes if n.get("kind") == "work_package"]
    phases = [n for n in nodes if n.get("kind") == "phase"]
    deliverables = [n for n in nodes if n.get("kind") == "deliverable"]
    ok(len(phases) == 172, f"phases: {len(phases)}, expected 172", gaps)
    ok(len(wps) == 321, f"work packages: {len(wps)}, expected 321", gaps)
    ok(len(deliverables) == 86, f"deliverables: {len(deliverables)}, expected 86", gaps)
    remed = [p for p in PLAN.get("projects") or [] if p.get("key") == "REMED"]
    ok(len(remed) == 1 and remed[0].get("capability") == "C-04" and remed[0].get("tranche") == 0,
       "REMED is not one tranche 0 project under C-04", gaps)
    remed_wps = [n for n in wps if n.get("project_key") == "REMED"]
    ok(len(remed_wps) == 11, f"REMED work packages: {len(remed_wps)}, expected 11", gaps)
    by_project_wp = collections.Counter(n.get("project_key") for n in wps)
    for key in A2_TRACED:
        ok(by_project_wp.get(key, 0) >= 1, f"{key}: no work_package", gaps)
    unproven = {
        p.get("key")
        for p in PLAN.get("projects") or []
        if p.get("scenario_status") == "no behavioural scenario yet"
    }
    declared_gaps = (PLAN.get("dispositions") or {}).get("behavioural_scenario_gaps") or {}
    ok(declared_gaps.get("count") == len(unproven),
       f"behavioural_scenario_gaps.count {declared_gaps.get('count')!r} != {len(unproven)} unproven projects", gaps)
    for node in wps:
        ok(len(node.get("requirements") or []) >= 1, f"{node.get('id')}: no requirement trace", gaps)
        if node.get("project_key") in unproven:
            ok(not (node.get("scenarios") or []),
               f"{node.get('id')}: project without a behavioural scenario carries a scenario trace", gaps)
        else:
            ok(len(node.get("scenarios") or []) >= 1, f"{node.get('id')}: no scenario trace", gaps)
    for key in EXPECTED_BENEFIT_PROJECTS:
        ok(any(d.get("project_key") == key for d in deliverables),
           f"benefit project {key} has no deliverable", gaps)
    dispositioned = (PLAN.get("dispositions") or {}).get("orphan_phases") or []
    ok(len(dispositioned) == 9, f"orphan phase dispositions: {len(dispositioned)}, expected 9", gaps)
    orphan_ids = {d.get("id") for d in dispositioned}
    ok(not any(n.get("id") in orphan_ids for n in nodes),
       "an orphan phase node is still in the skeleton", gaps)
    ok(not any(n.get("kind") == "phase" and n.get("project_key") not in A2_TRACED for n in nodes),
       "the skeleton carries an orphan phase", gaps)
    wbs_edges = PLAN.get("wbs_dependencies") or []
    ok(all(e.get("kind") == "needs" for e in wbs_edges), "WBS edges are not all typed needs", gaps)
    ok(len(wbs_edges) == 3155, f"WBS needs edges: {len(wbs_edges)}, expected 3155", gaps)
    # R2 sequencing-table shape (scripts/ci/sequencing.py normalize_table reads these keys)
    for field, kind in (("tranches", list), ("wbs_nodes", list), ("wbs_dependencies", list),
                        ("project_baselines", list), ("dependencies", dict), ("projects", list)):
        ok(isinstance(PLAN.get(field), kind), f"sequencing shape: {field} missing or wrong type", gaps)
    for node in wps:
        for field in ("id", "project_id", "kind", "status"):
            ok(node.get(field) is not None, f"work_package {node.get('id')}: lacks {field}", gaps)
    for row in PLAN.get("tranches") or []:
        ok(isinstance(row.get("number"), int) and row.get("state"), "tranche row lacks number/state", gaps)
    ok(all((p.get("meta") or {}).get("tranche") == p.get("tranche") for p in PLAN.get("projects") or []),
       "project meta.tranche does not match tranche", gaps)
    # negative fixtures
    bad = copy.deepcopy(PLAN)
    bad["wbs_nodes"] = [n for n in bad["wbs_nodes"]
                        if not (n.get("kind") == "work_package" and n.get("project_key") == "S00")]
    ok(any("project without work package: S00" in g for g in gaps_of(bad)),
       "negative fixture: a project without work packages passed", gaps)
    bad = copy.deepcopy(PLAN)
    bad["wbs_nodes"].append({"id": "00000000-0000-0000-0000-000000000001",
                             "project_id": "00000000-0000-0000-0000-000000000002",
                             "project_key": "GHOST", "parent_id": None, "kind": "phase",
                             "title": "orphan", "status": "open", "position": 0})
    ok(any("orphan phase" in g for g in gaps_of(bad)),
       "negative fixture: an orphan phase passed", gaps)
    bad = copy.deepcopy(PLAN)
    bad["wbs_nodes"] = [n for n in bad["wbs_nodes"]
                        if not (n.get("kind") == "deliverable" and n.get("project_key") == "M3")]
    ok(any("benefit project M3 has no deliverable" in g for g in gaps_of(bad)),
       "negative fixture: a benefit project without a deliverable passed", gaps)
    return gaps


def scenario_5() -> list[str]:
    """The check script refuses each defect class; the unmutated artefact is clean."""
    gaps: list[str] = []
    check = subprocess.run(
        [sys.executable, "-I", str(CHECKER), "--check", "--root", str(ROOT)],
        capture_output=True, text=True,
    )
    ok(check.returncode == 0, f"--check exited {check.returncode}: {check.stdout[:200]} {check.stderr[:200]}", gaps)
    ok("ok: remediation plan clean" in check.stdout, "--check did not print ok", gaps)
    self_test = subprocess.run(
        [sys.executable, "-I", str(CHECKER), "--self-test"],
        capture_output=True, text=True, cwd=str(ROOT),
    )
    ok(self_test.returncode == 0,
       f"--self-test exited {self_test.returncode}: {self_test.stdout[:300]} {self_test.stderr[:200]}", gaps)
    ok("ok: self-test" in self_test.stdout, "--self-test did not print ok: self-test", gaps)
    return gaps


def scenario_6() -> list[str]:
    """The 28 owner decisions are recorded decided 2026-12-27 with answer and date."""
    gaps: list[str] = []
    gaps.extend(gaps_of(PLAN))
    decisions = PLAN.get("owner_decisions") or []
    ok(len(decisions) == 28, f"owner decisions: {len(decisions)}, expected 28", gaps)
    by_id = {d.get("id"): d for d in decisions}
    for did in REQUIRED_DECISIONS:
        ok(did in by_id, f"owner decision {did} missing", gaps)
    for d in decisions:
        ok(d.get("status") == "decided", f"{d.get('id')}: status {d.get('status')!r}", gaps)
        ok(bool(str(d.get("answer") or "").strip()), f"{d.get('id')}: no owner answer", gaps)
        ok(d.get("decided_at") == "2026-12-27", f"{d.get('id')}: decided_at {d.get('decided_at')!r}", gaps)
        ok(bool((d.get("blocks") or {}).get("summary")), f"{d.get('id')}: no blocks summary", gaps)
    for key in ("M3", "M6", "M7"):
        ok(key in ((by_id.get("DEC-M3-DEFERRAL") or {}).get("blocks") or {}).get("projects", []),
           f"DEC-M3-DEFERRAL does not name {key}", gaps)
    for key in ("ARCH-PRELIM", "ARCH-PRINCIPLES", "ARCH-DATA", "ARCH-MODEL", "ARCH-BIZ"):
        ok(key in ((by_id.get("OD-27") or {}).get("blocks") or {}).get("projects", []),
           f"OD-27 does not name {key}", gaps)
    ok(len(((by_id.get("DEC-ORPHAN-WBS") or {}).get("blocks") or {}).get("skeleton", [])) == 9,
       "DEC-ORPHAN-WBS does not name the 9 orphan phase nodes", gaps)
    ok((by_id.get("OD-49") or {}).get("answer") == "Record the REMED project as an owner decision — REMED — Programme remediation, tranche 0, C-04, 11 work packages",
       "OD-49 does not carry the recorded REMED owner answer", gaps)
    # negative fixture: an unknown owner-decision status and a decided decision with no answer
    bad = copy.deepcopy(PLAN)
    bad["owner_decisions"][0]["status"] = "done"
    ok(any("expected pending-owner or decided" in g for g in gaps_of(bad)),
       "negative fixture: an invalid owner decision status passed", gaps)
    bad = copy.deepcopy(PLAN)
    bad["owner_decisions"][0]["answer"] = ""
    ok(any("carries no answer" in g for g in gaps_of(bad)),
       "negative fixture: a decided owner decision without an answer passed", gaps)
    # negative fixture: a required decision missing
    bad = copy.deepcopy(PLAN)
    bad["owner_decisions"] = [d for d in bad["owner_decisions"] if d.get("id") != "OD-33"]
    ok(any("OD-33 is missing" in g for g in gaps_of(bad)),
       "negative fixture: a missing A1 owner-confirmation row passed", gaps)
    # negative fixture: a decision that no longer names its blocked project
    bad = copy.deepcopy(PLAN)
    for d in bad["owner_decisions"]:
        if d["id"] == "DEC-M3-DEFERRAL":
            d["blocks"]["projects"] = [p for p in d["blocks"]["projects"] if p != "M3"]
    ok(any("DEC-M3-DEFERRAL does not name blocked project M3" in g for g in gaps_of(bad)),
       "negative fixture: a decision that dropped its blocked project passed", gaps)
    return gaps


def scenario_7() -> list[str]:
    """Existing trace gates green; before/after counts recorded in the plan document."""
    gaps: list[str] = []
    trace = subprocess.run(
        [sys.executable, "-I", str(ROOT / "scripts" / "check-architecture-trace.py"), "--check"],
        capture_output=True, text=True, cwd=str(ROOT),
    )
    ok(trace.returncode == 0, f"check-architecture-trace.py --check exited {trace.returncode}: {trace.stdout[:200]} {trace.stderr[:200]}", gaps)
    harness = subprocess.run(
        ["bash", str(ROOT / "scripts/ci/tests/architecture_trace_matrix.sh"), "all"],
        capture_output=True, text=True, cwd=str(ROOT),
    )
    ok(harness.returncode == 0, f"architecture_trace_matrix.sh all exited {harness.returncode}: {harness.stdout[-200:]}", gaps)
    ok("ok: ARCHTRACE" in harness.stdout, "architecture_trace_matrix.sh all did not print ok: ARCHTRACE", gaps)
    ok(DOC.is_file(), "the A3 plan document is missing", gaps)
    if DOC.is_file():
        text = DOC.read_text(encoding="utf-8")
        for row in (
            "| Untyped edges | 28 | 0 |",
            "| Tranche inversions | 0 | 0 |",
            "| Same-tranche edges | 6 | 0 |",
            "| Projects with ≥1 work package | 12 | 86 |",
            "| Orphan WBS phases | 9 | 0 |",
            "| Claimed-status violation clusters | 3 | 0 |",
            "| Benefit projects without a deliverable | 6 | 0 |",
            "| Owner decisions pending (recorded) | 0 | 0 |",
        ):
            ok(row in text, f"the plan document lacks before/after row {row!r}", gaps)
        ok("scripts/check-remediation-plan.py --check" in text, "the plan document lacks the evidence commands", gaps)
    return gaps


SCENARIO_FUNCS = {
    "REPLAN.1": scenario_1,
    "REPLAN.2": scenario_2,
    "REPLAN.3": scenario_3,
    "REPLAN.4": scenario_4,
    "REPLAN.5": scenario_5,
    "REPLAN.6": scenario_6,
    "REPLAN.7": scenario_7,
}


def main(argv: list[str]) -> int:
    only = argv[1] if len(argv) > 1 else "all"
    if only == "all":
        selected = SCENARIOS
    elif only in SCENARIO_FUNCS:
        selected = [only]
    else:
        print(f"usage: test_remediation_plan.py [all|{'|'.join(SCENARIOS)}]", file=sys.stderr)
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
