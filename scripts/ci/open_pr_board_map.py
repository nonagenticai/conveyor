#!/usr/bin/env python3
"""Open-PR programme-board map (issue #4212).

Deterministic projection of the open pull requests onto the programme structure (ADR 0043):
reads the open-PR snapshot, the closing-issue snapshot, the A3 remediation plan and the REMED
remediation-project proposal, and writes the map JSON and its markdown rendering.

Every open PR gets one row: its number, title, head branch, closing issue(s), and its home —
an existing A3 work package (`existing_wp`), a proposed REMED remediation work package
(`proposed_remediation_wp`, not yet in the A3 plan), or `no_home` (declared automation). The map
also records the live board state and the stale `In Progress` items whose work packages derive
`Blocked` from the A3 plan's unaccepted `needs` prerequisites.

The map is pure: it reads JSON files and calls `work_package_lineage.project_board` for the
state derivation; it never touches GitHub, the clock or the network.

CLI:
    open_pr_board_map.py --inputs IN.json --plan PLAN.json --proposal PROPOSAL.json \\
        --out-json MAP.json --out-md MAP.md
    open_pr_board_map.py --check --inputs IN.json --plan PLAN.json --proposal PROPOSAL.json \\
        --out-json MAP.json --out-md MAP.md

Exit codes: 0 built/check passed, 1 check failed (drift or an unmapped PR), 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import work_package_lineage as lineage  # noqa: E402

SCHEMA = "open-pr-board-map/v1"
# The 20 open remediation PRs named in the owner observation (2026-12-27).
NAMED_PRS = (
    4204,
    4200,
    4199,
    4191,
    4189,
    4181,
    4180,
    4178,
    4175,
    4174,
    4172,
    4167,
    4163,
    4159,
    4152,
    3847,
    3845,
    3841,
    3837,
    3824,
)


def load_json(path: str | Path) -> Any:
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise SystemExit(f"open_pr_board_map: cannot read {path}: {error}")


def plan_facts(plan: dict[str, Any]) -> dict[str, Any]:
    record = lineage.normalize_record(plan)
    nodes = {
        str(node.get("id")): node
        for node in record["wbs_nodes"]
        if isinstance(node, dict) and node.get("id") is not None
    }
    projects = {
        str(project.get("key")): project
        for project in record["projects"]
        if isinstance(project, dict) and project.get("key")
    }
    wps = {
        node_id: node
        for node_id, node in nodes.items()
        if str(node.get("kind") or "").strip().lower() == "work_package"
    }
    return {"record": record, "nodes": nodes, "projects": projects, "wps": wps}


def classify(
    pr: dict[str, Any],
    facts: dict[str, Any],
    proposal: dict[str, Any],
) -> dict[str, Any]:
    """The PR's home: an existing A3 work package, a proposed REMED work package, or no home."""
    number = str(pr["number"])
    existing = (proposal.get("existing_wp_matches") or {}).get(number)
    if existing:
        wp_id = str(existing.get("wp_id") or "")
        node = facts["wps"].get(wp_id) or {}
        project_key = str(existing.get("project_key") or node.get("project_key") or "")
        project = facts["projects"].get(project_key) or {}
        tranche = lineage.project_tranche_number(facts["record"], project) if project else None
        return {
            "kind": "existing_wp",
            "project_key": project_key or None,
            "tranche": tranche,
            "wp_id": wp_id or None,
            "wp_title": node.get("title") or existing.get("wp_title"),
            "anchor_issue": existing.get("anchor_issue"),
            "how": existing.get("how"),
        }
    no_home = (proposal.get("no_home") or {}).get(number)
    if no_home:
        return {
            "kind": "no_home",
            "project_key": None,
            "tranche": None,
            "wp_id": None,
            "how": no_home.get("why"),
        }
    closing = set(pr.get("closing_issues") or [])
    for stream in proposal.get("streams") or []:
        if pr["number"] in (stream.get("prs") or []) or closing & set(stream.get("issues") or []):
            return {
                "kind": "proposed_remediation_wp",
                "project_key": proposal["project"]["key"],
                "tranche": proposal["project"]["tranche"],
                "wp_id": None,
                "stream": stream["stream"],
                "wp_index": stream["wp_index"],
                "wp_name": stream["wp_name"],
                "title_template": stream["title_template"],
                "scenario": stream.get("scenario"),
                "how": (
                    "proposed REMED work package (not in the A3 plan; the next A3/A4 re-baseline "
                    "applies it)"
                ),
            }
    return {
        "kind": "no_home",
        "project_key": None,
        "tranche": None,
        "wp_id": None,
        "how": "unmapped — no existing work package and no REMED stream",
    }


def _derived_state(facts: dict[str, Any], wp_id: str, project_key: str) -> str | None:
    board = lineage.project_board(facts["record"], project_key, [], [])
    for row in board["items"]:
        if row["id"] == wp_id:
            return row["fields"]["State"]
    return None


def stale_items(inputs: dict[str, Any], facts: dict[str, Any]) -> list[dict[str, Any]]:
    """The board's non-anchor issue items; the two open ones are the stale `In Progress` rows."""
    out: list[dict[str, Any]] = []
    for item in (inputs.get("board") or {}).get("non_anchor_issue_items") or []:
        if str(item.get("state") or "OPEN").upper() == "CLOSED":
            continue
        wp_id = str(item.get("work_package") or "")
        node = facts["wps"].get(wp_id) or {}
        project_key = str(node.get("project_key") or item.get("project_key") or "")
        state = _derived_state(facts, wp_id, project_key) if wp_id and project_key else None
        out.append(
            {
                "number": item.get("number"),
                "title": item.get("title"),
                "labels": item.get("labels") or [],
                "work_package": wp_id or None,
                "project_key": project_key or None,
                "tranche": item.get("tranche"),
                "anchor_issue": item.get("anchor_issue"),
                "is_work_package_anchor": False,
                "derived_state": state,
                "recommendation": "Todo",
                "why": (
                    "a task issue (unit + wp:<uuid>), not a work-package anchor; its work package "
                    f"derives {state or 'unknown'} from the A3 plan's unaccepted needs "
                    "prerequisites, so the board row is the anchor issue and this item returns "
                    "to Todo (not In Progress)"
                ),
            }
        )
    return out


def build_map(
    inputs: dict[str, Any], plan: dict[str, Any], proposal: dict[str, Any]
) -> dict[str, Any]:
    facts = plan_facts(plan)
    prs = sorted(inputs.get("open_prs") or [], key=lambda p: int(p["number"]))
    rows: list[dict[str, Any]] = []
    for pr in prs:
        home = classify(pr, facts, proposal)
        rows.append(
            {
                "number": pr["number"],
                "title": pr.get("title"),
                "head_branch": pr.get("head_ref"),
                "closing_issues": pr.get("closing_issues") or [],
                "labels": pr.get("labels") or [],
                "home": home,
            }
        )
    homes: dict[str, int] = {}
    for row in rows:
        kind = row["home"]["kind"]
        homes[kind] = homes.get(kind, 0) + 1
    declared_no_home = {str(number) for number in (proposal.get("no_home") or {})}
    unmapped = [
        row["number"]
        for row in rows
        if row["home"]["kind"] == "no_home" and str(row["number"]) not in declared_no_home
    ]
    present = {row["number"] for row in rows}
    named_missing = [number for number in NAMED_PRS if number not in present]
    stale = stale_items(inputs, facts)
    board = dict(inputs.get("board") or {})
    board.pop("non_anchor_issue_items", None)
    board["stale_in_progress"] = stale
    return {
        "schema": SCHEMA,
        "generated_at": inputs.get("collected_at"),
        "repo": inputs.get("repo"),
        "main_sha": inputs.get("main_sha"),
        "plan": inputs.get("plan"),
        "inputs_snapshot": "docs/evidence/lineage/open-prs-board-map-2026-12-27.inputs.json",
        "board": board,
        "summary": {
            "open_prs": len(rows),
            "named_prs_expected": len(NAMED_PRS),
            "named_prs_present": not named_missing,
            "named_prs_missing": named_missing,
            "homes": homes,
            "unmapped": unmapped,
            "proposed_remediation_wps": len(proposal.get("streams") or []),
            "stale_in_progress": len(stale),
        },
        "prs": rows,
        "proposed_project": {
            "status": proposal.get("status"),
            "project": proposal.get("project"),
            "title_convention": proposal.get("title_convention"),
            "streams": proposal.get("streams"),
            "prepared_change": proposal.get("prepared_change"),
        },
        "applied_live": inputs.get("applied_live"),
    }


def _md_escape(text: Any) -> str:
    return str(text if text is not None else "").replace("|", "\\|").replace("\n", " ")


def render_md(doc: dict[str, Any]) -> str:
    lines: list[str] = []
    add = lines.append
    summary = doc["summary"]
    board = doc["board"]
    project = doc["proposed_project"]["project"]
    add("# Open-PR programme-board map — 2026-12-27")
    add("")
    add(
        f"Deterministic map of the {summary['open_prs']} open pull requests on "
        f"`{doc['repo']}` onto the programme structure (ADR 0043 work-package PR lineage), from "
        f"the snapshot `{doc['inputs_snapshot']}`, the A3 plan "
        f"`{doc['plan']['path']}` (sha256 `{doc['plan']['sha256'][:12]}…`, "
        f"{doc['plan']['projects']} projects / {doc['plan']['tranches']} tranches / "
        f"{doc['plan']['work_packages']} work packages) at `main@{str(doc['main_sha'])[:10]}`."
    )
    add("")
    add(
        "Generated by `scripts/ci/open_pr_board_map.py`; regenerate/verify with "
        "`python3 scripts/ci/open_pr_board_map.py --check`."
    )
    add("")
    add("## Summary")
    add("")
    add("| Measure | Value |")
    add("|---|---:|")
    add(f"| Open PRs mapped | {summary['open_prs']} |")
    add(
        f"| The 20 named remediation PRs present | "
        f"{'yes' if summary['named_prs_present'] else 'no — missing ' + ', '.join(map(str, summary['named_prs_missing']))} |"
    )
    add(f"| Home `existing_wp` | {summary['homes'].get('existing_wp', 0)} |")
    add(
        f"| Home `proposed_remediation_wp` | "
        f"{summary['homes'].get('proposed_remediation_wp', 0)} |"
    )
    add(f"| Home `no_home` (automation) | {summary['homes'].get('no_home', 0)} |")
    add(f"| Unmapped PRs (check fails) | {len(summary['unmapped'])} |")
    add(f"| Proposed REMED work packages | {summary['proposed_remediation_wps']} |")
    add(f"| Stale `In Progress` board items | {summary['stale_in_progress']} |")
    add("")
    add("## Live board state (`conveyor programme`, org project #2)")
    add("")
    add("| Measure | Value |")
    add("|---|---|")
    add(f"| Board | `{board.get('name')}` (#{board.get('number')}, `{board.get('id')}`) |")
    add(f"| Items | {board.get('items_total')} |")
    add(
        f"| Composition | {board.get('anchor_items')} work-package anchors + "
        f"{board.get('draft_items')} S06a draft items + 3 stray task issues |"
    )
    add(
        "| Status counts | "
        + ", ".join(f"{k} {v}" for k, v in (board.get("status_counts") or {}).items())
        + " |"
    )
    add(
        "| State counts | "
        + ", ".join(f"{k} {v}" for k, v in (board.get("state_counts") or {}).items())
        + " |"
    )
    add(
        "| Delivery PRs linked | 0 before the one label applied in this unit (PR #4167 → "
        "`wp:2d93498a…`); every other PR maps to a proposed REMED work package that the next "
        "A3/A4 re-baseline must add before the board can show it |"
    )
    add("")
    add("### Stale `In Progress` items")
    add("")
    add(
        "The two `In Progress` board items are not work-package anchors: they are legacy task "
        "issues (`unit` + `wp:<uuid>`) that carry a `wp:` label; the board's row for their work "
        "package is the anchor issue, and their work packages derive `Blocked` from the A3 "
        "plan's unaccepted `needs` prerequisites. Both should be **Todo**, not In Progress."
    )
    add("")
    add("| Issue | Work package | Project | Tranche | Anchor | Derived State | Recommendation |")
    add("|---:|---|---|---:|---:|---|---|")
    for item in board.get("stale_in_progress") or []:
        add(
            f"| #{item['number']} | `{str(item.get('work_package') or '')[:8]}` "
            f"{_md_escape(item.get('title'))} | {item.get('project_key')} | "
            f"{item.get('tranche')} | #{item.get('anchor_issue')} | "
            f"{item.get('derived_state')} | {item.get('recommendation')} |"
        )
    add("")
    add(
        "Labels: #2042 carries `status:ready` and `status:not-ready` (a conflict) plus "
        "`wp:02aa2910…`; #3023 carries `status:needs-human` plus `wp:9ad92de0…`. No label is "
        "deleted by this unit (releasing a claim is a human decision)."
    )
    add("")
    add("## PR → home mapping")
    add("")
    add("| PR | Title | Head branch | Closes | Home | Project | Work package |")
    add("|---:|---|---|---|---|---|---|")
    for row in sorted(doc["prs"], key=lambda r: -int(r["number"])):
        home = row["home"]
        closes = ", ".join(f"#{n}" for n in row.get("closing_issues") or []) or "—"
        if home["kind"] == "existing_wp":
            wp = f"`wp:{home.get('wp_id')}` {_md_escape(home.get('wp_title'))}"
        elif home["kind"] == "proposed_remediation_wp":
            wp = (
                f"REMED WP{home.get('wp_index')} {_md_escape(home.get('wp_name'))} "
                f"(`{home.get('stream')}`, proposed)"
            )
        else:
            wp = "— (" + _md_escape(home.get("how")) + ")"
        add(
            f"| #{row['number']} | {_md_escape(row.get('title'))} | "
            f"`{row.get('head_branch')}` | {closes} | `{home['kind']}` | "
            f"{home.get('project_key') or '—'} | {wp} |"
        )
    add("")
    add("## Proposed remediation project — `REMED`")
    add("")
    add(
        f"**Status: {doc['proposed_project'].get('status')}.** No remediation project exists in "
        "the A3 plan (80 projects) or the live record (83 projects): the 294 A3 work packages "
        "are requirement-level work packages of the 80 traced projects. `REMED` is the one "
        "project proposed to give the remediation PRs a home."
    )
    add("")
    add("| Field | Value |")
    add("|---|---|")
    add(f"| Key | `{project.get('key')}` |")
    add(f"| Name | {project.get('name')} |")
    add(
        f"| Capability | {project.get('capability')} {project.get('capability_name')} |"
    )
    add(f"| Tranche | {project.get('tranche')} — {project.get('tranche_name')} |")
    add(
        f"| ADM phase / plateau | {project.get('adm_phase')} / {project.get('plateau')} "
        f"(mandatory artefacts: {', '.join(project.get('mandatory_artefacts') or [])}) |"
    )
    add(
        f"| Requirement | {project.get('requirement')} — {project.get('requirement_name')} |"
    )
    add(f"| Benefits | none (enabling) |")
    add(f"| Status | {project.get('status')} |")
    add("")
    add(f"Title convention: `{doc['proposed_project'].get('title_convention')}`.")
    add("")
    add("| WP | Stream | WP name | Title template | Scenarios | Issues | PRs |")
    add("|---:|---|---|---|---|---|---|")
    for stream in doc["proposed_project"].get("streams") or []:
        add(
            f"| WP{stream['wp_index']} | `{stream['stream']}` | {_md_escape(stream['wp_name'])} "
            f"| `{_md_escape(stream['title_template'])}` | {stream.get('scenario')} | "
            + ", ".join(f"#{n}" for n in stream.get("issues") or [])
            + " | "
            + ", ".join(f"#{n}" for n in stream.get("prs") or [])
            + " |"
        )
    add("")
    for stream in doc["proposed_project"].get("streams") or []:
        if stream.get("note"):
            add(f"- **{stream['stream']}** — {stream['note']}")
    add("")
    add("### Prepared change (for the next A3/A4 re-baseline)")
    add("")
    prepared = doc["proposed_project"].get("prepared_change") or {}
    add(f"**Blocked by:** {prepared.get('blocked_by')}")
    add("")
    add("Files to update:")
    add("")
    for path in prepared.get("files") or []:
        add(f"- `{path}`")
    add("")
    add("Rows to add:")
    add("")
    for row in prepared.get("rows") or []:
        add(f"- {row}")
    add("")
    add(f"**Owner decision:** {prepared.get('owner_decision')}")
    add("")
    add("## Applied live")
    add("")
    applied = doc.get("applied_live") or {}
    for item in applied.get("labels_added") or []:
        add(
            f"- **Label added**: PR #{item['pr']} ← `{item['label']}` at {item.get('at')} — "
            f"{item.get('why')}"
        )
    for item in applied.get("labels_not_added") or []:
        add(
            f"- **Label not added**: {', '.join('#' + str(n) for n in item.get('prs') or [])} "
            f"← `{item['label']}` — {item.get('why')}"
        )
    add("")
    add(f"{applied.get('note')}")
    add("")
    return "\n".join(lines).rstrip() + "\n"


def dump_json(doc: dict[str, Any]) -> str:
    return json.dumps(doc, indent=1, sort_keys=False) + "\n"


def check(
    inputs: dict[str, Any],
    plan: dict[str, Any],
    proposal: dict[str, Any],
    out_json: str,
    out_md: str,
) -> int:
    doc = build_map(inputs, plan, proposal)
    gaps: list[str] = []
    if doc["summary"]["unmapped"]:
        gaps.append(
            "unmapped PRs: " + ", ".join(f"#{n}" for n in doc["summary"]["unmapped"])
        )
    if not doc["summary"]["named_prs_present"]:
        gaps.append(
            "missing named PRs: "
            + ", ".join(f"#{n}" for n in doc["summary"]["named_prs_missing"])
        )
    try:
        current_json = Path(out_json).read_text(encoding="utf-8")
    except OSError:
        current_json = None
    if current_json != dump_json(doc):
        gaps.append(f"{out_json} does not match the generated map")
    try:
        current_md = Path(out_md).read_text(encoding="utf-8")
    except OSError:
        current_md = None
    if current_md != render_md(doc):
        gaps.append(f"{out_md} does not match the generated markdown")
    if gaps:
        for gap in gaps:
            print(f"FAIL: {gap}", file=sys.stderr)
        return 1
    print(
        f"ok: open-pr-board-map — {doc['summary']['open_prs']} PRs, "
        f"{doc['summary']['homes'].get('existing_wp', 0)} existing WP, "
        f"{doc['summary']['homes'].get('proposed_remediation_wp', 0)} proposed REMED WP, "
        f"{doc['summary']['homes'].get('no_home', 0)} no home, 0 unmapped"
    )
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--inputs", required=True, metavar="FILE")
    parser.add_argument("--plan", required=True, metavar="FILE")
    parser.add_argument("--proposal", required=True, metavar="FILE")
    parser.add_argument("--out-json", metavar="FILE")
    parser.add_argument("--out-md", metavar="FILE")
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args(argv)
    inputs = load_json(args.inputs)
    plan = load_json(args.plan)
    proposal = load_json(args.proposal)
    if args.check:
        if not args.out_json or not args.out_md:
            print("open_pr_board_map: --check needs --out-json and --out-md", file=sys.stderr)
            return 2
        return check(inputs, plan, proposal, args.out_json, args.out_md)
    doc = build_map(inputs, plan, proposal)
    if args.out_json:
        Path(args.out_json).write_text(dump_json(doc), encoding="utf-8")
    if args.out_md:
        Path(args.out_md).write_text(render_md(doc), encoding="utf-8")
    if not args.out_json and not args.out_md:
        print(dump_json(doc), end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
