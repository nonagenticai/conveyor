#!/usr/bin/env python3
"""REMED.6 — the programme-plan projection derives Ready/Blocked from the typed needs graph.

The studio mock UI was removed by conveyor#4366; the live A3 plan projection is produced by
`scripts/build-programme-plan.py` (run by `scripts/ci/build-design-pack.sh`). This harness
loads that generator, builds the projection over the committed plan, then mutates a copy:
  * a work package with no unaccepted `needs` prerequisite is Ready;
  * adding a `needs` edge to an unaccepted prerequisite makes it Blocked (blocked_by names it);
  * accepting that prerequisite makes it Ready again;
  * accepting the work package itself makes it Accepted.

Offline: reads committed files only, no network, no clock, no database, no compile.
Prints `ok: programme-plan Ready` on success; exit 0 pass, 1 fail.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
GENERATOR = ROOT / "scripts" / "build-programme-plan.py"
PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"


def fail(message: str) -> int:
    print(f"FAIL: REMED.6 {message}", file=sys.stderr)
    return 1


def load_generator():
    spec = importlib.util.spec_from_file_location("build_programme_plan", GENERATOR)
    if spec is None or spec.loader is None:
        raise SystemExit(f"cannot load {GENERATOR}")
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def states(module, plan: dict) -> dict[str, dict]:
    projection = module.build_projection(plan, "plan.json", "0" * 64)
    return {wp["id"]: wp for wp in projection["work_packages"]}


def main() -> int:
    module = load_generator()
    plan = json.loads(PLAN.read_text(encoding="utf-8"))
    base = states(module, plan)

    ready = next(
        (w for w in base.values() if w["state"] == "Ready" and not w["needs"]),
        None,
    )
    if ready is None:
        return fail("the committed plan has no Ready work package with no needs edge")
    target = next(
        (
            w
            for w in base.values()
            if w["id"] != ready["id"]
            and w["state"] not in ("Accepted", "Cancelled")
            and not any(n.get("id") == w["id"] and (n.get("status") or "") == "accepted" for n in plan["wbs_nodes"])
        ),
        None,
    )
    if target is None:
        return fail("the committed plan has no unaccepted prerequisite candidate")

    edge = {"from": ready["id"], "to": target["id"], "kind": "needs"}

    blocked_plan = copy.deepcopy(plan)
    blocked_plan["wbs_dependencies"].append(dict(edge))
    blocked = states(module, blocked_plan)[ready["id"]]
    if blocked["state"] != "Blocked" or target["id"] not in blocked["blocked_by"]:
        return fail(
            f"a Ready work package with an unaccepted needs prerequisite is {blocked['state']!r}, "
            f"blocked_by={blocked['blocked_by']!r}"
        )

    unblocked_plan = copy.deepcopy(blocked_plan)
    for node in unblocked_plan["wbs_nodes"]:
        if node.get("id") == target["id"]:
            node["status"] = "accepted"
    unblocked = states(module, unblocked_plan)[ready["id"]]
    if unblocked["state"] != "Ready" or unblocked["blocked_by"]:
        return fail(
            f"accepting the only needs prerequisite left the work package {unblocked['state']!r}, "
            f"blocked_by={unblocked['blocked_by']!r}"
        )

    accepted_plan = copy.deepcopy(unblocked_plan)
    for node in accepted_plan["wbs_nodes"]:
        if node.get("id") == ready["id"]:
            node["status"] = "accepted"
    accepted = states(module, accepted_plan)[ready["id"]]
    if accepted["state"] != "Accepted":
        return fail(f"an accepted work package projects as {accepted['state']!r}")

    print(
        "ok: programme-plan Ready — a work package is Ready only without an unaccepted needs "
        f"prerequisite; Blocked when one is unaccepted; Accepted when accepted ({ready['id'][:8]})"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
