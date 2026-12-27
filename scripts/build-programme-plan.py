#!/usr/bin/env python3
"""Build `docs/design/programme-plan.js` from the A3 remediation plan.

The studio programme view (`docs/design/v2.js` `programmePlan()`) renders the A3 plan of record:
work packages with their Ready/Blocked state derived from the plan's typed `needs` graph, the 14
tranches 0-13 and the retired 14-17, the plan's projects, each work package's readable anchor
title and `wp:<uuid>` anchor, the 27 owner decisions and the `conveyor programme` Projects board
link. The live snapshot (`docs/design/data/*.json`) still carries the pre-A3 record until A4
re-baselines it, so the plan is projected from the tracked plan JSON instead.

The generator is deterministic: no network, no clock. `scripts/ci/build-design-pack.sh` runs it
on every pack build, so the published pack follows the plan at main.

    python3 scripts/build-programme-plan.py
    python3 scripts/build-programme-plan.py --check
    python3 scripts/build-programme-plan.py --plan FIXTURE.json --out /tmp/plan.js

State derivation mirrors `scripts/ci/work_package_lineage.py:_board_state`:
  - a work package with no unaccepted `needs` prerequisite is Ready;
  - one with an unaccepted (or absent) `needs` prerequisite is Blocked;
  - an accepted node is Accepted, a cancelled node is Cancelled.

Titles follow the readable convention (#4164 `scripts/ci/wp_titles.py`):
  T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - <wp8>
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_PLAN = ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"
DEFAULT_OUT = ROOT / "docs" / "design" / "programme-plan.js"
SCHEMA = "programme-plan/v1"
BOARD = {
    "name": "conveyor programme",
    "url": "https://github.com/orgs/nonagenticai/projects/2",
}
REPO = "nonagenticai/conveyor"
# The 2026-12-26 restructure retired tranches 14-17: the A3 plan covers 0-13 and the live record's
# msp.tranches marks 14-17 `retired`. Recorded here so the studio names them instead of omitting
# them (the plan JSON carries only the active tranches).
RETIRED_TRANCHES = (14, 15, 16, 17)
SEPARATOR = " - "


def _int(value, default: int = 0) -> int:
    if isinstance(value, bool):
        return default
    if isinstance(value, int):
        return value
    if isinstance(value, str) and re.fullmatch(r"-?\d+", value.strip()):
        return int(value.strip())
    return default


def _optional_int(value):
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, str) and re.fullmatch(r"-?\d+", value.strip()):
        return int(value.strip())
    return None


def strip_key_prefix(key: str, text: str) -> str:
    """`<KEY> — <name>` -> `<name>`; any other text is returned stripped, unchanged."""
    name = (text or "").strip()
    if not key:
        return name
    folded = name.casefold()
    for sep in (" — ", " - ", ": ", " – "):
        prefix = f"{key}{sep}".casefold()
        if folded.startswith(prefix):
            return name[len(prefix) :].strip()
    return name


def needs_edges(plan: dict) -> dict[str, list[str]]:
    """Typed `needs` prerequisite edges between work packages: dependent -> prerequisites."""
    edges: dict[str, list[str]] = {}

    def add(dependent, prerequisite) -> None:
        if dependent is None or prerequisite is None:
            return
        source, target = str(dependent), str(prerequisite)
        if not source or not target or source == target:
            return
        bucket = edges.setdefault(source, [])
        if target not in bucket:
            bucket.append(target)

    for edge in plan.get("wbs_dependencies") or []:
        if not isinstance(edge, dict):
            continue
        kind = str(edge.get("kind") or "needs").strip().lower()
        if kind != "needs":
            continue
        add(
            edge.get("from") or edge.get("source") or edge.get("node") or edge.get("dependent"),
            edge.get("to") or edge.get("target") or edge.get("prerequisite") or edge.get("needs"),
        )
    for node in plan.get("wbs_nodes") or []:
        if not isinstance(node, dict) or node.get("id") is None:
            continue
        meta = node.get("meta") if isinstance(node.get("meta"), dict) else {}
        for container in (node, meta):
            for field in ("needs", "depends_on"):
                items = container.get(field)
                if not isinstance(items, list):
                    continue
                for item in items:
                    if isinstance(item, str):
                        kind = field if field == "needs" else None
                        target = item
                    elif isinstance(item, dict):
                        kind = str(item.get("kind") or field or "").strip().lower()
                        target = (
                            item.get("to")
                            or item.get("project")
                            or item.get("prerequisite")
                            or item.get("id")
                        )
                    else:
                        continue
                    if kind == "needs":
                        add(node.get("id"), target)
    return edges


def project_tranche(project: dict):
    meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
    for candidate in (meta.get("tranche"), project.get("tranche"), project.get("tranche_number")):
        number = _optional_int(candidate)
        if number is not None:
            return number
    return None


def build_projection(plan: dict, plan_path: str, plan_sha256: str) -> dict:
    projects = [p for p in (plan.get("projects") or []) if isinstance(p, dict) and p.get("key")]
    project_by_key = {str(p["key"]): p for p in projects}
    project_by_id = {str(p.get("id")): p for p in projects if p.get("id")}

    nodes = {
        str(n["id"]): n
        for n in (plan.get("wbs_nodes") or [])
        if isinstance(n, dict) and n.get("id")
    }
    nodes_by_kind: dict[str, list[dict]] = {}
    for node in nodes.values():
        kind = str(node.get("kind") or "").strip().lower()
        nodes_by_kind.setdefault(kind, []).append(node)

    tranche_names: dict[int, str] = {}
    plan_tranches: list[dict] = []
    for row in plan.get("tranches") or []:
        if not isinstance(row, dict):
            continue
        number = _optional_int(row.get("number"))
        if number is None:
            continue
        name = str(row.get("name") or "").strip() or f"Tranche {number}"
        tranche_names[number] = name
        plan_tranches.append(
            {
                "number": number,
                "name": name,
                "state": str(row.get("state") or "planned"),
                "depends_on_tranches": [
                    _int(x)
                    for x in (row.get("depends_on_tranches") or [])
                    if _optional_int(x) is not None
                ],
            }
        )
    plan_tranches.sort(key=lambda row: row["number"])

    def tranche_name(number) -> str:
        if number is None:
            return "Tranche ?"
        return tranche_names.get(number, f"Tranche {number}")

    def project_key_for(node: dict) -> str:
        key = str(node.get("project_key") or "")
        if key:
            return key
        row = project_by_id.get(str(node.get("project_id") or ""))
        return str(row.get("key")) if row else ""

    # Work-package index per project: ordered by (parent phase position, wp position, uuid).
    wp_nodes = [
        n
        for n in nodes.values()
        if str(n.get("kind") or "").strip().lower() == "work_package"
    ]
    groups: dict[str, list[dict]] = {}
    for node in wp_nodes:
        groups.setdefault(project_key_for(node), []).append(node)
    indices: dict[str, int] = {}
    for rows in groups.values():
        ordered = sorted(
            rows,
            key=lambda n: (
                _int((nodes.get(str(n.get("parent_id") or "")) or {}).get("position"), 0),
                _int(n.get("position"), 0),
                str(n.get("id")),
            ),
        )
        for index, node in enumerate(ordered):
            indices[str(node["id"])] = index

    edges = needs_edges(plan)
    edge_total = sum(len(v) for v in edges.values())

    def wp_state(node: dict) -> tuple[str, list[str], list[str]]:
        prereqs = edges.get(str(node["id"]), [])
        status = str(node.get("status") or "").strip().lower()
        blocked_by = [
            p
            for p in prereqs
            if str((nodes.get(p) or {}).get("status") or "").strip().lower() != "accepted"
        ]
        if status == "accepted":
            return "Accepted", prereqs, blocked_by
        if status == "cancelled":
            return "Cancelled", prereqs, blocked_by
        return ("Blocked" if blocked_by else "Ready"), prereqs, blocked_by

    work_packages: list[dict] = []
    counts: dict[str, dict[str, int]] = {}
    for node in sorted(
        wp_nodes,
        key=lambda n: (project_key_for(n), indices.get(str(n["id"]), 0), str(n["id"])),
    ):
        wp_id = str(node["id"])
        key = project_key_for(node)
        project = project_by_key.get(key) or {}
        project_name = strip_key_prefix(key, str(project.get("name") or key))
        tranche = project_tranche(project) if project else None
        index = indices.get(wp_id, 0)
        wp_name = strip_key_prefix(key, str(node.get("title") or node.get("name") or ""))
        anchor_title = SEPARATOR.join(
            (
                f"T{tranche}" if tranche is not None else "T?",
                tranche_name(tranche),
                key or "?",
                project_name or "?",
                f"WP{index}",
                wp_name or "untitled",
            )
        ) + SEPARATOR + wp_id[:8]
        state, prereqs, blocked_by = wp_state(node)
        work_packages.append(
            {
                "id": wp_id,
                "wp8": wp_id[:8],
                "project": key,
                "project_name": project_name,
                "tranche": tranche,
                "tranche_name": tranche_name(tranche),
                "index": index,
                "title": wp_name,
                "anchor_title": anchor_title,
                "anchor_label": f"wp:{wp_id}",
                "anchor_url": f"https://github.com/{REPO}/issues?q=label%3A%22wp%3A{wp_id}%22",
                "state": state,
                "status": str(node.get("status") or "open"),
                "needs": prereqs,
                "needs_count": len(prereqs),
                "blocked_by": blocked_by,
            }
        )
        bucket = counts.setdefault(key, {"work_packages": 0, "ready": 0, "blocked": 0})
        bucket["work_packages"] += 1
        if state == "Ready":
            bucket["ready"] += 1
        elif state == "Blocked":
            bucket["blocked"] += 1

    project_rows = []
    for project in sorted(
        projects,
        key=lambda p: (
            project_tranche(p) if project_tranche(p) is not None else 999,
            str(p.get("key")),
        ),
    ):
        key = str(project["key"])
        bucket = counts.get(key, {"work_packages": 0, "ready": 0, "blocked": 0})
        project_rows.append(
            {
                "key": key,
                "name": str(project.get("name") or key),
                "display_name": strip_key_prefix(key, str(project.get("name") or key)),
                "tranche": project_tranche(project),
                "capability": project.get("capability"),
                "capability_name": project.get("capability_name"),
                "disposition": project.get("disposition"),
                "status": project.get("status"),
                "work_packages": bucket["work_packages"],
                "ready": bucket["ready"],
                "blocked": bucket["blocked"],
            }
        )

    by_project_tranche: dict[int, list[str]] = {}
    for row in project_rows:
        if row["tranche"] is not None:
            by_project_tranche.setdefault(row["tranche"], []).append(row["key"])
    wp_by_tranche: dict[int, dict[str, int]] = {}
    for wp in work_packages:
        if wp["tranche"] is None:
            continue
        bucket = wp_by_tranche.setdefault(wp["tranche"], {"total": 0, "ready": 0, "blocked": 0})
        bucket["total"] += 1
        if wp["state"] == "Ready":
            bucket["ready"] += 1
        elif wp["state"] == "Blocked":
            bucket["blocked"] += 1

    tranche_rows = []
    for row in plan_tranches:
        number = row["number"]
        wp_counts = wp_by_tranche.get(number, {"total": 0, "ready": 0, "blocked": 0})
        tranche_rows.append(
            {
                "number": number,
                "name": row["name"],
                "state": row["state"],
                "retired": False,
                "depends_on_tranches": row["depends_on_tranches"],
                "projects": sorted(by_project_tranche.get(number, [])),
                "work_packages": wp_counts["total"],
                "ready": wp_counts["ready"],
                "blocked": wp_counts["blocked"],
            }
        )
    known = {row["number"] for row in tranche_rows}
    for number in RETIRED_TRANCHES:
        if number in known:
            continue
        tranche_rows.append(
            {
                "number": number,
                "name": f"Tranche {number}",
                "state": "retired",
                "retired": True,
                "depends_on_tranches": [],
                "projects": [],
                "work_packages": 0,
                "ready": 0,
                "blocked": 0,
            }
        )
    tranche_rows.sort(key=lambda row: row["number"])

    decisions = []
    for row in plan.get("owner_decisions") or []:
        if not isinstance(row, dict):
            continue
        blocks = row.get("blocks") if isinstance(row.get("blocks"), dict) else {}
        decisions.append(
            {
                "id": row.get("id"),
                "topic": row.get("topic"),
                "question": row.get("question"),
                "status": row.get("status"),
                "answer": row.get("answer"),
                "decided_at": row.get("decided_at"),
                "source": row.get("source"),
                "blocks": {
                    "summary": blocks.get("summary"),
                    "projects": list(blocks.get("projects") or []),
                    "tranches": list(blocks.get("tranches") or []),
                },
            }
        )
    decided = sum(1 for row in decisions if str(row.get("status") or "") == "decided")

    tranche_states: dict[str, int] = {}
    for row in tranche_rows:
        tranche_states[row["state"]] = tranche_states.get(row["state"], 0) + 1

    summary = {
        "projects": len(project_rows),
        "tranches": len(plan_tranches),
        "retired_tranches": sum(1 for row in tranche_rows if row["retired"]),
        "work_packages": len(work_packages),
        "ready": sum(1 for wp in work_packages if wp["state"] == "Ready"),
        "blocked": sum(1 for wp in work_packages if wp["state"] == "Blocked"),
        "needs_edges": edge_total,
        "wbs_nodes": len(nodes),
        "phases": len(nodes_by_kind.get("phase", [])),
        "deliverables": len(nodes_by_kind.get("deliverable", [])),
        "owner_decisions": len(decisions),
        "owner_decisions_decided": decided,
        "owner_decisions_pending": len(decisions) - decided,
        "tranche_states": dict(sorted(tranche_states.items())),
    }

    return {
        "schema": SCHEMA,
        "source": {
            "path": plan_path,
            "sha256": plan_sha256,
            "plan_schema": plan.get("schema"),
            "measured_at": plan.get("measured_at"),
        },
        "generated_by": "scripts/build-programme-plan.py",
        "board": dict(BOARD),
        "summary": summary,
        "tranches": tranche_rows,
        "projects": project_rows,
        "work_packages": work_packages,
        "owner_decisions": decisions,
    }


def render(projection: dict) -> str:
    return (
        "window.CONVEYOR_PROGRAMME_PLAN = "
        + json.dumps(projection, indent=2, ensure_ascii=False)
        + ";\n"
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", type=Path, default=DEFAULT_PLAN)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT)
    parser.add_argument(
        "--check",
        action="store_true",
        help="verify the checked-in projection matches the plan (no write)",
    )
    args = parser.parse_args()

    plan_bytes = args.plan.read_bytes()
    plan = json.loads(plan_bytes.decode("utf-8"))
    try:
        plan_label = args.plan.resolve().relative_to(ROOT).as_posix()
    except ValueError:
        plan_label = args.plan.as_posix()
    projection = build_projection(plan, plan_label, hashlib.sha256(plan_bytes).hexdigest())
    text = render(projection)

    if args.check:
        if not args.out.is_file():
            print(f"build-programme-plan: {args.out} is missing", file=sys.stderr)
            return 1
        current = args.out.read_text(encoding="utf-8")
        if current != text:
            print(
                f"build-programme-plan: {args.out} is stale against {args.plan}; "
                "regenerate with python3 scripts/build-programme-plan.py",
                file=sys.stderr,
            )
            return 1
        print(
            f"ok: build-programme-plan: {args.out} matches {args.plan} "
            f"({projection['summary']['work_packages']} work packages, "
            f"{projection['summary']['ready']} Ready, {projection['summary']['blocked']} Blocked)"
        )
        return 0

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(text, encoding="utf-8")
    s = projection["summary"]
    print(
        f"build-programme-plan: wrote {args.out} — {s['projects']} projects, {s['tranches']} tranches "
        f"(+{s['retired_tranches']} retired), {s['work_packages']} work packages "
        f"({s['ready']} Ready / {s['blocked']} Blocked), {s['needs_edges']} needs edges, "
        f"{s['owner_decisions']} owner decisions"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
