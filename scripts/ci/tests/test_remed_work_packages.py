#!/usr/bin/env python3
"""Scenario tests for the OD-49 REMED work packages in the A3 plan (owner decision 2026-12-27).

Run through the harness:
    bash scripts/ci/tests/remed_work_packages.sh REMED.7
    ...
    bash scripts/ci/tests/remed_work_packages.sh all

Each scenario prints `ok: REMED.n` on success and `FAIL: REMED.n` with its gaps on failure.
Offline: reads the committed A3 plan and, for a node marked accepted, the design-pack snapshot;
no network, no clock, no database.
"""

from __future__ import annotations

import importlib.util
import json
import sys
import uuid
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PLAN = ROOT / "docs/plans/architecture/a3-remediation-plan.json"
SOURCE = "acceptance/programme/REMED.toml"  # behavioural scenario source (the plan re-sourced REMED from the owner-decisions markdown)

REMED_NS = "41572027-0000-5000-8000-000000000001"
REMED_ID = "69eb632f-13e3-5e37-9197-aaf76909898d"

# scenario id -> (wp index, stream, work-package name)
SCENARIOS = {
    "REMED.7": (6, "decisions-record", "Owner decisions and A4 re-baseline record"),
    "REMED.8": (7, "claude-setup", "Claude Code setup"),
    "REMED.9": (8, "seed", "Seed, ledger and issue registry"),
    "REMED.10": (9, "wave2", "Wave-2 acceptance truth"),
    "REMED.11": (10, "reaudit", "Re-audit of claimed and closed units"),
}


def ok(condition: bool, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


def load_plan_acceptance():
    """scripts/ci/plan_acceptance.py: does the design-pack snapshot support the plan's acceptances?"""
    spec = importlib.util.spec_from_file_location(
        "plan_acceptance", ROOT / "scripts" / "ci" / "plan_acceptance.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def scenario(verify_id: str, plan: dict) -> list[str]:
    index, stream, name = SCENARIOS[verify_id]
    gaps: list[str] = []
    projects = {p.get("key"): p for p in plan.get("projects") or []}
    remed = projects.get("REMED")
    ok(remed is not None, "REMED is not a project in the A3 plan", gaps)
    if remed:
        ok(remed.get("id") == REMED_ID, f"REMED id is {remed.get('id')!r}, expected {REMED_ID}", gaps)
        ok(remed.get("name") == "Programme remediation",
           f"REMED name is {remed.get('name')!r}, expected Programme remediation", gaps)
        ok(remed.get("capability") == "C-04",
           f"REMED capability is {remed.get('capability')!r}, expected C-04", gaps)
        ok(remed.get("tranche") == 0 and (remed.get("meta") or {}).get("tranche") == 0,
           "REMED is not in tranche 0", gaps)
    t0 = next((t for t in plan.get("tranches") or [] if t.get("number") == 0), {})
    ok("REMED" in (t0.get("projects") or []), "REMED is not listed in tranche 0's projects", gaps)
    ok("C-04" in (t0.get("capabilities_delivered") or []),
       "tranche 0 does not deliver C-04", gaps)

    wp_id = str(uuid.uuid5(uuid.UUID(REMED_NS), f"wp-REMED-{stream}"))
    node = next((n for n in plan.get("wbs_nodes") or [] if n.get("id") == wp_id), None)
    ok(node is not None,
       f"REMED WP{index} ({stream}) is not the deterministic work-package node {wp_id}", gaps)
    if node:
        ok(node.get("kind") == "work_package",
           f"node {wp_id} kind is {node.get('kind')!r}, expected work_package", gaps)
        ok(node.get("project_key") == "REMED",
           f"node {wp_id} project_key is {node.get('project_key')!r}, expected REMED", gaps)
        ok(node.get("title") == f"REMED — {name}",
           f"node {wp_id} title is {node.get('title')!r}, expected 'REMED — {name}'", gaps)
        ok(node.get("scenarios") == [verify_id],
           f"node {wp_id} scenarios are {node.get('scenarios')!r}, expected ['{verify_id}']", gaps)
        ok("RQ-01" in (node.get("requirements") or []),
           f"node {wp_id} lacks the RQ-01 requirement trace", gaps)
        ok(node.get("status") in ("open", "accepted"),
           f"node {wp_id} status is {node.get('status')!r}, expected open or accepted", gaps)
        gaps.extend(load_plan_acceptance().acceptance_problems({"wbs_nodes": [node]}, ROOT, {"REMED"}))
    ok(wp_id in ((remed or {}).get("wbs") or {}).get("work_packages", []),
       f"REMED wbs.work_packages omits {wp_id}", gaps)

    inventory = {
        (e.get("id"), e.get("project"), e.get("source"))
        for e in plan.get("scenario_inventory") or []
    }
    ok((verify_id, "REMED", SOURCE) in inventory,
       f"scenario_inventory lacks {verify_id} for REMED sourced at {SOURCE}", gaps)
    return gaps


def main(argv: list[str]) -> int:
    only = argv[1] if len(argv) > 1 else "all"
    if only == "all":
        ids = list(SCENARIOS)
    elif only in SCENARIOS:
        ids = [only]
    else:
        print(f"usage: test_remed_work_packages.py [all|{'|'.join(SCENARIOS)}]", file=sys.stderr)
        return 2
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    rc = 0
    for verify_id in ids:
        gaps = scenario(verify_id, plan)
        if gaps:
            for gap in gaps:
                print(f"FAIL: {verify_id}: {gap}")
            rc = 1
        else:
            print(f"ok: {verify_id}")
    return rc


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
