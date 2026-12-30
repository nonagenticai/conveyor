#!/usr/bin/env python3
"""Does the design-pack snapshot contradict an `accepted` node of the A3 plan? (#4451)

The A3 plan (`docs/plans/architecture/a3-remediation-plan.json`) is a planning document; a work
package is accepted on the live record. This module compares the two through the snapshot of that
record (`docs/design/data/msp.json` and `programme.json`) and names every plan node marked
`accepted` that the snapshot does not support. It compares statuses only: a supported node matches
the live status, which is not proof that the work was done or tested.

Only snapshot rows of the node's own project and kind count. The plan's node ids are not the live
ids, so an accepted node is matched, in this order, by:
  1. id: the row with the node's id, or the live id its evidence names (`deliverable_id`). A named
     live id that is not a row of the node's project and kind is refused;
  2. title: the one row with the node's title; a title that several rows share is refused;
  3. peers: every row of the kind in the project, for the nodes in PEER_MATCHED only.
Every matched row must be accepted and at least one must exist. An accepted node whose evidence is
not an object is refused.

PEER_MATCHED can only shrink: a listed node that is gone, is no longer accepted, belongs to another
project than the list says, or has a row by id or title is reported until it is removed from the
list, and `test_audit_t0.py` refuses an entry that is not in its own copy of the list.

A live row supports one plan node: two accepted nodes matched by id or title to the same row are
refused, also when they share an id. A peers match names no row, so it cannot show that its row is
not also another node's: that is part of why those nodes are matched, not proven. PEER_MATCHED
holds work packages only.

The status check is one-directional: a plan node left `open` while the record is accepted is not
a false claim. Without a snapshot no acceptance can be shown, so every accepted node is refused.
Whether the installed snapshot is the pinned one is T0CL.4's check, not this module's.

Offline: reads the installed snapshot, else the pinned bundle commit when git already has it.
"""

from __future__ import annotations

import json
import re
import subprocess
from collections import Counter
from pathlib import Path

PIN = "docs/evidence/design-pack-snapshot-pin.json"
DATA = "docs/design/data"
FILES = ("msp.json", "programme.json")
INSTALL_HINT = "run scripts/ci/fetch-design-pack.sh && scripts/ci/install-design-pack-pin.sh"
STATUSES = ("open", "accepted")
PENDING = "acceptance is pending"
# Accepted nodes with no live row of their id or title (the live breakdown of these projects
# differs), and their projects. Do not add to this list.
PEER_MATCHED = {
    "b9e20b7d-9223-5649-b4a8-8c8900d7ae4c": "ARCH-BIZ",
    "e2e77d57-d61a-5f8a-be49-a5b4089644d4": "ARCH-BIZ",
    "1836d29b-7d81-5ad6-8ba6-e1a16bbdaded": "ARCH-DATA",
    "02dad2e7-fabe-58f9-91e9-58fa3b59842b": "ARCH-DATA",
    "e82596a8-89aa-5e6e-badd-ffc4e30465b7": "ARCH-DATA",
    "195a158a-bec8-5a58-bb4b-8bb57b78bbd6": "ARCH-DATA",
    "004a6bf0-9401-5193-81e5-c2bd4757830c": "ARCH-DATA",
    "d0cac381-d29d-5c8a-b1d8-5ec11fb91223": "ARCH-MODEL",
    "37224e68-b927-58c9-aa46-c726de7e23c8": "ARCH-MODEL",
    "14c49271-ff54-580b-bff4-5e7418191ee1": "ARCH-MODEL",
    "7198601b-2eda-5630-ad9d-634b193e073e": "ARCH-PRELIM",
    "cfdd6ef2-6ddf-57d0-8a4f-beb5d610b7ff": "ARCH-PRELIM",
    "71698e8a-99bd-5a04-bd9b-f84d7def3e99": "ARCH-PRINCIPLES",
    "3c1bb130-52d0-52fc-949e-c2232956ec78": "ARCH-PRINCIPLES",
    "1676f572-7613-55ae-8a13-6ee9cf522c5a": "ARCH-PRINCIPLES",
}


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


def label(node: dict) -> str:
    return f"{node.get('project_key')} {node.get('kind')} {node.get('id')}"


def in_scope(plan: dict, projects) -> list[dict]:
    return [
        node for node in plan.get("wbs_nodes") or []
        if projects is None or node.get("project_key") in projects
    ]


def match_accepted(
    plan: dict, snapshot: dict | None, projects=None, peer_matched=PEER_MATCHED
) -> tuple[Counter, list[str]]:
    """How many accepted nodes the snapshot supports by `id`, `title` and `peers`; and the problems."""
    accepted = [node for node in in_scope(plan, projects) if is_accepted(node)]
    accepted_ids = {str(node.get("id")) for node in accepted}
    matched: Counter = Counter()
    problems = [
        f"{key} node {node_id} is in PEER_MATCHED but is not an accepted node of the A3 plan: "
        "remove it from the list"
        for node_id, key in peer_matched.items()
        if (projects is None or key in projects) and node_id not in accepted_ids
    ]
    problems += [
        f"{label(node)} is in PEER_MATCHED under {peer_matched[str(node.get('id'))]}, not its own "
        "project: remove it from the list"
        for node in plan.get("wbs_nodes") or []
        if peer_matched.get(str(node.get("id")), node.get("project_key")) != node.get("project_key")
    ]
    if snapshot is None:
        return matched, problems + [
            f"{label(node)} is accepted in the A3 plan, but no design-pack snapshot is available "
            f"to support it ({INSTALL_HINT})"
            for node in accepted
        ]
    key_of = {str(row.get("id")): row.get("key") for row in snapshot["programme"].get("projects") or []}
    rows = snapshot["msp"].get("wbs_nodes") or []
    all_ids = {str(row.get("id")) for row in rows}
    used: dict[str, dict] = {}
    for node in accepted:
        key, kind = node.get("project_key"), node.get("kind")
        peers = [r for r in rows if r.get("kind") == kind and key_of.get(str(r.get("project_id"))) == key]
        peer_by_id = {str(row.get("id")): row for row in peers}
        evidence = node.get("evidence")
        if not isinstance(evidence, dict):
            problems.append(f"{label(node)} is accepted in the A3 plan, but its evidence is not an object")
            continue
        named = {str(evidence["deliverable_id"])} if evidence.get("deliverable_id") else set()
        if str(node.get("id")) in all_ids:
            named.add(str(node.get("id")))
        foreign = sorted(named - peer_by_id.keys())
        titled = [row for row in peers if row.get("title") == node.get("title")]
        listed = kind == "work_package" and peer_matched.get(str(node.get("id"))) == key
        if listed and (named or titled):
            problems.append(
                f"{label(node)} is in PEER_MATCHED but the snapshot has a row for its "
                f"{'id' if named else 'title'}: remove it from the list"
            )
        if foreign:
            found = f"the live id {foreign[0]} it names is no {kind} row of {key} in the snapshot"
        elif not named and len(titled) > 1:
            found = f"{len(titled)} {kind} rows of the project share its title"
        elif not named and not titled and not listed:
            found = f"the snapshot has no {kind} row of the project with its id or title"
        else:
            how, candidates = (
                ("id", [peer_by_id[i] for i in named]) if named
                else ("title", titled) if titled
                else ("peers", peers)
            )
            still_open = [row for row in candidates if not is_accepted(row)]
            if candidates and not still_open:
                for row in candidates if how != "peers" else []:
                    first = used.setdefault(str(row.get("id")), node)
                    if first is not node:
                        problems.append(
                            f"{label(node)} is accepted in the A3 plan, but live row {row.get('id')} "
                            f"already supports {label(first)}"
                        )
                matched[how] += 1
                continue
            found = (
                f"the snapshot has {len(still_open)} of {len(candidates)} matching rows not accepted"
                if candidates
                else f"the snapshot has no {kind} row for the project"
            )
        problems.append(f"{label(node)} is accepted in the A3 plan, but {found}")
    return matched, problems


def wording_problems(plan: dict, projects=None) -> list[str]:
    """Nodes whose status is unknown, or that are open while their text claims an acceptance.

    The text of an open node never says "accepted"; one with an evidence block, which says what
    its command proves, must also say that acceptance is pending.
    """
    problems = []
    for node in in_scope(plan, projects):
        if node.get("status") not in STATUSES:
            problems.append(f"{label(node)} status is {node.get('status')!r}, expected open or accepted")
        if is_accepted(node):
            continue
        acceptance = node.get("acceptance") or []
        text = " ".join(map(str, acceptance if isinstance(acceptance, list) else [acceptance])).lower()
        if re.search(r"\baccepted\b", text):
            problems.append(f"{label(node)} is {node.get('status')} but its text says accepted")
        elif node.get("evidence") and PENDING not in text:
            problems.append(f"{label(node)} is {node.get('status')} but its text does not say {PENDING}")
    return problems


def acceptance_problems(plan: dict, root: Path, projects=None) -> list[str]:
    """Every way the plan claims an acceptance the snapshot under `root` does not support."""
    return match_accepted(plan, load_snapshot(root), projects)[1] + wording_problems(plan, projects)
