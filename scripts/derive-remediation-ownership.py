#!/usr/bin/env python3
"""Derive the ownership fields of the A3 remediation plan from the A2 owner map.

`docs/plans/architecture/a2-trace-matrix.json` `owners` is the one place that names the
canonical owner project of a component, service, interface, data subject or standard. The
remediation plan repeats that map per project and per solution block. This script derives those
repeats, so an ownership correction is made once, in A2:

  - `projects[].canonical_components`, `canonical_interfaces`, `supporting_components`, `boundary`
  - `solution_blocks.owners[]`

    derive-remediation-ownership.py --check    exit 1 when the committed plan differs
    derive-remediation-ownership.py --write    rewrite the plan
    derive-remediation-ownership.py --self-test
"""

from __future__ import annotations

import collections
import copy
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
A2 = ROOT / "docs/plans/architecture/a2-trace-matrix.json"
A3 = ROOT / "docs/plans/architecture/a3-remediation-plan.json"
BASIS = "a2-trace-matrix owners map"


def boundary(project: dict, components: list[str], interfaces: list[str], supporting: list[str]) -> str:
    parts = []
    if components:
        parts.append("owns " + ", ".join(components))
    if interfaces:
        parts.append("owns interfaces " + ", ".join(interfaces))
    if supporting:
        parts.append("supports " + ", ".join(supporting))
    if components or interfaces:
        return "; ".join(parts)
    # A project that owns no subject keeps its authored statement; only "supports" is derived.
    base = (
        f"capability-level delivery of {project['capability']} ({project['capability_name']}); "
        "owns no application-service, component, interface or data subject"
    )
    if not project.get("canonical_components") and not project.get("canonical_interfaces"):
        base = (project.get("boundary") or base).split("; supports ")[0]
    return "; ".join([base, *parts])


def solution_block(owner: dict) -> dict:
    subject, project = owner["subject"], owner.get("owner_project")
    supporting = sorted(owner.get("supporting") or [])
    candidates = []
    if project:
        candidates.append({"basis": BASIS, "project": project, "role": "canonical-owner"})
    candidates += [{"basis": BASIS, "project": key, "role": "supporting"} for key in supporting]
    gaps = [] if project else [{"kind": "reference-only", "note": owner["note"], "subject": subject}]
    return {
        "candidate_solutions": candidates,
        "canonical_owner_project": project,
        "gaps": gaps,
        "id": f"SB-{subject}",
        "kind": owner["kind"],
        "note": owner.get("note"),
        "subject": subject,
        "supporting_projects": supporting,
    }


def derive(a2: dict, a3: dict) -> dict:
    plan = copy.deepcopy(a3)
    held = collections.defaultdict(lambda: {"components": [], "interfaces": [], "supporting": []})
    for owner in a2["owners"]:
        if owner.get("owner_project"):
            slot = "interfaces" if owner["kind"] == "interface" else "components"
            held[owner["owner_project"]][slot].append(owner["subject"])
        for key in owner.get("supporting") or []:
            held[key]["supporting"].append(owner["subject"])
    for project in plan["projects"]:
        mine = {slot: sorted(values) for slot, values in held[project["key"]].items()}
        # the boundary reads the previous lists, so it is derived before they are replaced
        project["boundary"] = boundary(project, mine["components"], mine["interfaces"], mine["supporting"])
        project["canonical_components"] = mine["components"]
        project["canonical_interfaces"] = mine["interfaces"]
        project["supporting_components"] = mine["supporting"]
    by_subject = {owner["subject"]: owner for owner in a2["owners"]}
    order = [block["subject"] for block in plan["solution_blocks"]["owners"]]
    order += sorted(set(by_subject) - set(order))
    plan["solution_blocks"]["owners"] = [solution_block(by_subject[s]) for s in order if s in by_subject]
    return plan


def render(plan: dict) -> str:
    return json.dumps(plan, indent=1) + "\n"


def differences(want: dict, have: dict) -> list[str]:
    out = []
    fields = ("boundary", "canonical_components", "canonical_interfaces", "supporting_components")
    current = {project["key"]: project for project in have["projects"]}
    for project in want["projects"]:
        out += [
            f"{project['key']}.{field}: {current[project['key']].get(field)!r} should be {project[field]!r}"
            for field in fields
            if current[project["key"]].get(field) != project[field]
        ]
    blocks = {block["subject"]: block for block in have["solution_blocks"]["owners"]}
    for block in want["solution_blocks"]["owners"]:
        if blocks.pop(block["subject"], None) != block:
            out.append(f"solution block {block['subject']}: differs from the A2 owner map")
    return out + [f"solution block {subject}: not in the A2 owner map" for subject in blocks]


def self_test() -> int:
    a2, a3 = json.loads(A2.read_text()), json.loads(A3.read_text())
    clean = derive(a2, a3)
    assert differences(derive(a2, clean), clean) == [], "the derivation is not idempotent"
    moved = copy.deepcopy(a2)
    entry = next(o for o in moved["owners"] if o["kind"] == "interface" and o["owner_project"] != "T0")
    before, entry["owner_project"] = entry["owner_project"], "T0"
    entry["supporting"] = []
    found = differences(derive(moved, clean), clean)
    for needle in (f"{before}.boundary", "T0.canonical_interfaces", f"solution block {entry['subject']}"):
        assert any(line.startswith(needle) for line in found), f"a moved owner is not reported: {needle}"
    print("ok: self-test")
    return 0


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    if argv not in (["--check"], ["--write"]):
        print(__doc__)
        return 2
    a3 = json.loads(A3.read_text())
    plan = derive(json.loads(A2.read_text()), a3)
    if argv == ["--write"]:
        A3.write_text(render(plan))
        print(f"wrote {A3.relative_to(ROOT)}")
        return 0
    found = differences(plan, a3)
    for line in found:
        print(f"FAIL: {line}")
    if not found:
        print("ok: the remediation plan's ownership equals the A2 owner map")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
