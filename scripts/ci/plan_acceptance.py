#!/usr/bin/env python3
"""Does the design-pack snapshot support every `accepted` node of the A3 plan? (#4451)

The A3 plan (`docs/plans/architecture/a3-remediation-plan.json`) is a planning document; a work
package is accepted on the live record. `unsupported_acceptance` compares the two through the
snapshot of that record (`docs/design/data/msp.json` and `programme.json`) and names every plan
node marked `accepted` that the snapshot does not support.

The plan's node ids are not the live ids, so an accepted node is matched, in this order, to:
  1. the snapshot row with the node's id, or the live id its evidence names (`deliverable_id`);
  2. the project's snapshot rows of the same kind and title;
  3. when neither exists (the live breakdown differs), every row of that kind in the project.
Every matched row must be accepted and at least one must exist.

The check is one-directional: a plan node left `open` while the record is accepted is not a
false claim. Without a snapshot no acceptance can be shown, so every accepted node is reported.
Whether the installed snapshot is the pinned one is T0CL.4's check, not this module's.

Offline: reads the installed snapshot, else the pinned bundle commit when git already has it.
"""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

PIN = "docs/evidence/design-pack-snapshot-pin.json"
DATA = "docs/design/data"
FILES = ("msp.json", "programme.json")
INSTALL_HINT = "run scripts/ci/fetch-design-pack.sh && scripts/ci/install-design-pack-pin.sh"


def load_snapshot(root: Path) -> dict | None:
    """`{"msp": ..., "programme": ...}` from the installed snapshot or the pinned bundle."""
    if all((root / DATA / name).is_file() for name in FILES):
        texts = [(root / DATA / name).read_text(encoding="utf-8") for name in FILES]
    else:
        try:
            pin = json.loads((root / PIN).read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            return None
        bundle = str(pin.get("bundle_commit") or "").strip()
        if not bundle:
            return None
        texts = []
        for name in FILES:
            show = subprocess.run(
                ["git", "show", f"{bundle}:{DATA}/{name}"],
                cwd=str(root), capture_output=True, text=True, timeout=120,
            )
            if show.returncode != 0:
                return None
            texts.append(show.stdout)
    return {"msp": json.loads(texts[0]), "programme": json.loads(texts[1])}


def is_accepted(row: dict) -> bool:
    return str(row.get("status") or "").strip().lower() == "accepted"


def unsupported_acceptance(plan: dict, snapshot: dict | None, projects=None) -> list[str]:
    """One problem per accepted plan node (of `projects`, or of any) the snapshot does not support."""
    accepted = [
        node
        for node in plan.get("wbs_nodes") or []
        if is_accepted(node) and (projects is None or node.get("project_key") in projects)
    ]
    if not accepted:
        return []
    if snapshot is None:
        return [
            f"{node.get('project_key')} {node.get('kind')} {node.get('id')} is accepted in the A3 "
            f"plan, but no design-pack snapshot is available to support it ({INSTALL_HINT})"
            for node in accepted
        ]
    key_of = {str(row.get("id")): row.get("key") for row in snapshot["programme"].get("projects") or []}
    by_id: dict[str, dict] = {}
    by_project: dict[tuple, list[dict]] = {}
    for row in snapshot["msp"].get("wbs_nodes") or []:
        by_id[str(row.get("id"))] = row
        by_project.setdefault((key_of.get(str(row.get("project_id"))), row.get("kind")), []).append(row)
    problems = []
    for node in accepted:
        key, kind = node.get("project_key"), node.get("kind")
        evidence = node.get("evidence") if isinstance(node.get("evidence"), dict) else {}
        peers = by_project.get((key, kind), [])
        rows = [by_id[i] for i in (str(node.get("id")), str(evidence.get("deliverable_id"))) if i in by_id]
        rows = rows or [row for row in peers if row.get("title") == node.get("title")] or peers
        still_open = [row for row in rows if not is_accepted(row)]
        if rows and not still_open:
            continue
        found = (
            f"the snapshot has {len(still_open)} of {len(rows)} matching rows not accepted"
            if rows
            else f"the snapshot has no {kind} row for the project"
        )
        problems.append(f"{key} {kind} {node.get('id')} is accepted in the A3 plan, but {found}")
    return problems


def wording_problems(plan: dict, projects=None) -> list[str]:
    """Nodes that are not accepted but whose text reads as an acceptance.

    A node with an evidence block says what its command proves; until the node is accepted its
    sentence must also say that acceptance is pending.
    """
    problems = []
    for node in plan.get("wbs_nodes") or []:
        if is_accepted(node) or (projects is not None and node.get("project_key") not in projects):
            continue
        text = " ".join(str(item) for item in node.get("acceptance") or [])
        label = f"{node.get('project_key')} {node.get('kind')} {node.get('id')}"
        if "accepted on merge" in text:
            problems.append(f"{label} is {node.get('status')} but its text says accepted on merge")
        elif node.get("evidence") and "acceptance is pending" not in text:
            problems.append(f"{label} is {node.get('status')} but its text does not say acceptance is pending")
    return problems


def acceptance_problems(plan: dict, root: Path, projects=None) -> list[str]:
    """Every way the plan claims an acceptance the snapshot under `root` does not support."""
    return unsupported_acceptance(plan, load_snapshot(root), projects) + wording_problems(plan, projects)
