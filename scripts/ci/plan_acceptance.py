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
  2. title: the rows with the node's title;
  3. peers: when neither exists (the live breakdown differs), every row of the kind in the project.
Every matched row must be accepted and at least one must exist.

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


def match_accepted(plan: dict, snapshot: dict | None, projects=None) -> tuple[Counter, list[str]]:
    """How many accepted nodes the snapshot supports by `id`, `title` and `peers`; and the problems."""
    accepted = [node for node in in_scope(plan, projects) if is_accepted(node)]
    matched: Counter = Counter()
    if snapshot is None:
        return matched, [
            f"{label(node)} is accepted in the A3 plan, but no design-pack snapshot is available "
            f"to support it ({INSTALL_HINT})"
            for node in accepted
        ]
    key_of = {str(row.get("id")): row.get("key") for row in snapshot["programme"].get("projects") or []}
    rows = snapshot["msp"].get("wbs_nodes") or []
    all_ids = {str(row.get("id")) for row in rows}
    problems = []
    for node in accepted:
        key, kind = node.get("project_key"), node.get("kind")
        peers = [r for r in rows if r.get("kind") == kind and key_of.get(str(r.get("project_id"))) == key]
        peer_by_id = {str(row.get("id")): row for row in peers}
        evidence = node.get("evidence") if isinstance(node.get("evidence"), dict) else {}
        named = {str(evidence["deliverable_id"])} if evidence.get("deliverable_id") else set()
        if str(node.get("id")) in all_ids:
            named.add(str(node.get("id")))
        foreign = sorted(named - peer_by_id.keys())
        titled = [row for row in peers if row.get("title") == node.get("title")]
        if foreign:
            found = f"the live id {foreign[0]} it names is no {kind} row of {key} in the snapshot"
        else:
            how, candidates = (
                ("id", [peer_by_id[i] for i in named]) if named
                else ("title", titled) if titled
                else ("peers", peers)
            )
            still_open = [row for row in candidates if not is_accepted(row)]
            if candidates and not still_open:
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
