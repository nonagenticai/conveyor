#!/usr/bin/env python3
"""GitHub Projects v2 projection and sync for the work-package lineage (ADR 0043).

WHY THIS FILE EXISTS
--------------------
ADR 0043 (docs/decisions/0043-work-package-pr-lineage.md, Decision 2) makes a conveyor project
an observable GitHub Project: one Projects v2 board per conveyor `project`, carrying fields
`Project`, `Tranche`, `Work package`, `Delivery PR`, `PR link`, `State`, `Owner`, `Acceptance`,
`Merge SHA`, `Scenarios` and `Tasks`. The programme record plus the A3 re-derived plan
(docs/plans/architecture/a3-remediation-plan.json: 80 projects, 14 tranches, 294 work packages)
is the plan authority; GitHub issues and pull requests are the execution facts. This module:

- projects the record + A3 plan + issues + PRs to boards through
  `scripts/ci/work_package_lineage.py:project_board` (the one state derivation: Ready |
  In delivery | Blocked | Accepted | Cancelled) and adds the fields the lineage projection does
  not carry — `PR link`, `Owner` and `Acceptance` — sourced only from the record, the WBS node
  and the delivery PR; when there is no source the value is null, never invented;
- supports the recommended default (`--mode projects`: one board per conveyor project) and the
  alternative ADR 0043 open decision 1 topology (`--mode programme`: one board with a `Project`
  field and project grouping);
- plans an idempotent GraphQL sync (`build_sync_plan`) against the existing Projects v2 state:
  missing fields are created, missing items are added (a work package with no anchor issue or PR
  becomes a draft issue item keyed by its WBS id), changed field values are written, null values
  are cleared, stale extra items are reported and never deleted, and a second run changes
  nothing;
- runs the live sync through the GitHub API (`--sync`) only with an explicit Projects-capable
  token (env `PROJECT_BOARD_TOKEN`), and fails closed with the exact grant the owner must supply
  when the token is absent or the owner cannot create projects. The Actions `GITHUB_TOKEN`
  cannot manage organisation Projects v2 boards; the human-maintained fallback of ADR 0043
  open decision 4 is `--dry-run` output.

PURE BY CONSTRUCTION: the projection, plan and mutation builders have no network, git or clock
access. The CLI's live paths go through `GitHubClient`, which shells out to `gh api`; the
offline harness `scripts/ci/tests/project_board.sh` drives the pure paths and the failure gates.

CLI
    project_board.py --record DIR_OR_JSON --plan FILE --project KEY [--issues FILE] [--prs FILE]
                     [--repo OWNER/NAME] [--json]
    project_board.py --record DIR_OR_JSON --plan FILE --mode programme [--issues FILE]
                     [--prs FILE] [--repo OWNER/NAME] [--json]
    project_board.py --sync --repo OWNER/NAME [--record DIR_OR_JSON] [--plan FILE]
                     [--mode projects|programme] [--project KEY] [--dry-run] [--json]
    project_board.py --sync-plan --board-file FILE [--existing FILE] [--project-id ID] [--json]
    project_board.py --self-test

Exit codes: 0 projection/plan/sync ok, 1 sync plan has unresolved errors (field type mismatch,
missing single-select options, public board refused, stale extras are reported only), 2
unreadable input, usage error or a failed token/permission gate.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from collections.abc import Callable
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import work_package_lineage as lineage

BOARD_SCHEMA = "github-project-board/v1"
BUNDLE_SCHEMA = "github-project-board-bundle/v1"
SYNC_SCHEMA = "github-project-board-sync/v1"
TOKEN_ENV = "PROJECT_BOARD_TOKEN"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_SNAPSHOT = "docs/design/data"
MAX_TEXT_FIELD = 1024

# Transient GitHub transport failures (HTTP/2 REFUSED_STREAM, connection reset, 5xx, rate
# limit) are retried with a bounded exponential backoff: a long Projects v2 sync makes
# thousands of sequential `gh api` calls, and one dropped connection must not abort it
# part-way. The sync is idempotent, so repeating the same request is safe.
GH_RETRY_ATTEMPTS = 5
GH_RETRY_BASE_SECONDS = 2.0
GH_RETRY_MAX_SECONDS = 30.0
GH_TRANSIENT_MARKERS = (
    "stream error",
    "refused_stream",
    "connection reset",
    "connection refused",
    "broken pipe",
    "unexpected eof",
    "i/o timeout",
    "timeout",
    "tls handshake",
    "http2",
    "bad gateway",
    "service unavailable",
    "gateway timeout",
    "too many requests",
    "rate limit",
    "secondary rate limit",
    "try again",
    "http 500",
    "http 502",
    "http 503",
    "http 504",
)

BOARD_FIELDS = (
    "Project",
    "Tranche",
    "Work package",
    "Delivery PR",
    "PR link",
    "State",
    "Status",
    "Owner",
    "Acceptance",
    "Merge SHA",
    "Scenarios",
    "Tasks",
)

STATE_OPTIONS = (
    ("Ready", "GRAY", "No delivery PR yet; no unaccepted needs prerequisite"),
    ("In delivery", "YELLOW", "A work-package PR is open"),
    ("Blocked", "RED", "An unaccepted needs prerequisite, or merged awaiting acceptance"),
    ("Accepted", "GREEN", "The WBS work-package row is accepted with its merge receipt"),
    ("Cancelled", "PURPLE", "The WBS work-package row is cancelled"),
)

# The native Projects v2 `Status` lane, projected from the lineage `State` and the merged
# fact by `work_package_lineage._board_status` (one derivation, no second source):
# Ready -> Ready, In delivery -> In Progress, merged-awaiting-acceptance (State=Blocked) -> QA,
# Accepted -> Done, blocked-by-prerequisite or cancelled -> Todo.
# The five options (names, colours, descriptions) are the owner's 2026-12-27 addendum; the sync
# ensures every board carries exactly them (creating the field, or updating it when incomplete).
STATUS_OPTIONS = (
    ("Todo", "GREEN", "This item hasn't been started"),
    ("Ready", "GRAY", "These items have fully met their DoR"),
    ("In Progress", "YELLOW", "This is actively being worked on"),
    ("QA", "GRAY", "These items are ready for QA"),
    ("Done", "PURPLE", "This has been completed"),
)

FIELD_SPECS: tuple[dict[str, Any], ...] = (
    {"name": "Project", "data_type": "TEXT"},
    {"name": "Tranche", "data_type": "NUMBER"},
    {"name": "Work package", "data_type": "TEXT"},
    {"name": "Delivery PR", "data_type": "NUMBER"},
    {"name": "PR link", "data_type": "TEXT"},
    {
        "name": "State",
        "data_type": "SINGLE_SELECT",
        "options": [
            {"name": name, "color": color, "description": description}
            for name, color, description in STATE_OPTIONS
        ],
    },
    {
        "name": "Status",
        "data_type": "SINGLE_SELECT",
        "options": [
            {"name": name, "color": color, "description": description}
            for name, color, description in STATUS_OPTIONS
        ],
    },
    {"name": "Owner", "data_type": "TEXT"},
    {"name": "Acceptance", "data_type": "TEXT"},
    {"name": "Merge SHA", "data_type": "TEXT"},
    {"name": "Scenarios", "data_type": "TEXT"},
    {"name": "Tasks", "data_type": "NUMBER"},
)

# --------------------------------------------------------------------------- token gates

TOKEN_REQUIREMENT = (
    "project_board: a Projects v2 write token is required; the repository secret "
    f"{TOKEN_ENV} is not set.\n"
    "  Grant one of:\n"
    "  - Classic PAT: scopes 'project' and 'read:org' (plus 'repo' to read issues and PRs)\n"
    "  - Fine-grained PAT: Organization permission 'Projects: Read and write' and repository "
    "permissions 'Issues: Read', 'Pull requests: Read', 'Contents: Read'\n"
    "  - GitHub App installed on the organisation: Organization permission "
    "'Projects: Read and write' and repository permissions 'Issues: Read', "
    "'Pull requests: Read', 'Contents: Read'\n"
    "  Creating a missing board also needs organisation project-create permission "
    "(viewerCanCreateProjects: true for a user token; the GitHub App organisation permission "
    "'Projects: Read and write' for an App installation token, which reports "
    "viewerCanCreateProjects=false because it is not an organisation member).\n"
    "  The Actions GITHUB_TOKEN cannot manage organisation Projects v2 boards.\n"
    "  Fallback (ADR 0043 decision 4): run `project_board.py --json > board.json` offline and "
    "maintain the board by hand."
)

PERMISSION_REFUSAL = (
    "project_board: owner {owner!r} reports viewerCanCreateProjects=false — the token can read "
    "the organisation but cannot create Projects v2 boards.\n"
    "  The owner must grant organisation project-create permission (organisation role with "
    "'Create projects' or an organisation owner) and a token with the 'project' scope or the "
    "GitHub App organisation permission 'Projects: Read and write'.\n"
    "  This check applies only when a board must be created; an existing board is updated "
    "without it."
)

PUBLIC_BOARD_REFUSAL = (
    "project_board: existing board {title!r} is PUBLIC; refusing to write programme work-package "
    "fields to a public board. Make the board private or use a private programme board."
)


# --------------------------------------------------------------------------- pure projection


def load_board_record(
    record_source: str | Path | None = None, plan_source: str | Path | None = None
):
    """Load the programme record and/or the A3 plan and merge them for projection.

    The A3 plan is authoritative for the work-package skeleton (projects, tranches, wbs_nodes,
    wbs_dependencies); the programme record fills fields the plan does not carry (for example a
    WBS node's `acceptance` statement or an explicit `owner` field) without overwriting plan
    values. Both inputs are normalised through `work_package_lineage` so the two modules cannot
    drift on the record shape.
    """
    if record_source:
        record_path = Path(str(record_source)).expanduser()
        if record_path.is_dir() and not (record_path / "msp.json").is_file():
            raise ValueError(
                f"{record_path}/msp.json is missing: docs/design/data is a gitignored build "
                "output (.gitignore: /docs/design/data/*); materialise it first with "
                "`bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data`, "
                "or pass --plan alone (the committed A3 plan carries the WBS skeleton)."
            )
    base = lineage.load_record_source(record_source) if record_source else None
    plan = lineage.load_record_source(plan_source) if plan_source else None
    if base is None and plan is None:
        raise ValueError("one of --record or --plan is required")
    if base is None:
        return plan
    if plan is None:
        return base
    merged = {key: list(plan.get(key) or []) for key in lineage_record_keys()}
    base_nodes = {
        str(node.get("id")): node
        for node in base.get("wbs_nodes") or []
        if isinstance(node, dict) and node.get("id") is not None
    }
    for node in merged["wbs_nodes"]:
        if not isinstance(node, dict):
            continue
        source = base_nodes.get(str(node.get("id")))
        if source is None:
            continue
        for key, value in source.items():
            if key not in node or node[key] in (None, "", []):
                node[key] = value
    base_projects_by_id = {
        str(p.get("id")): p for p in base.get("projects") or [] if isinstance(p, dict)
    }
    base_projects_by_key = {
        str(p.get("key")): p for p in base.get("projects") or [] if isinstance(p, dict)
    }
    for project in merged["projects"]:
        if not isinstance(project, dict):
            continue
        source = base_projects_by_id.get(str(project.get("id"))) or base_projects_by_key.get(
            str(project.get("key"))
        )
        if source is None:
            continue
        for key, value in source.items():
            if key not in project or project[key] in (None, "", []):
                project[key] = value
    return merged


def lineage_record_keys() -> tuple[str, ...]:
    return ("tranches", "projects", "wbs_nodes", "project_baselines", "wbs_dependencies")


def _int_value(value: Any) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, float) and value.is_integer():
        return int(value)
    if isinstance(value, str):
        text = value.strip().strip("`").strip()
        if text.lstrip("-").isdigit():
            return int(text)
    return None


def _text(value: Any) -> str | None:
    if value is None:
        return None
    text = str(value).strip()
    return text or None


def _author_login(pr: dict[str, Any] | None) -> str | None:
    if not isinstance(pr, dict):
        return None
    for key in ("author_login", "user_login"):
        value = _text(pr.get(key))
        if value:
            return value
    for key in ("user", "author"):
        value = pr.get(key)
        if isinstance(value, dict):
            login = _text(value.get("login"))
            if login:
                return login
        elif isinstance(value, str):
            login = _text(value)
            if login:
                return login
    return None


def _pr_url(pr: dict[str, Any] | None, repo: str | None) -> str | None:
    if not isinstance(pr, dict):
        return None
    for key in ("html_url", "url"):
        value = _text(pr.get(key))
        if value:
            return value
    number = _int_value(pr.get("number"))
    if number is not None and repo:
        return f"https://github.com/{repo}/pull/{number}"
    return None


def _owner(
    node: dict[str, Any], project: dict[str, Any], pr: dict[str, Any] | None
) -> tuple[str | None, str | None]:
    """Owner from a record owner field or the delivery PR author; never invented."""
    for source, obj in (("wbs_node", node), ("project", project)):
        if not isinstance(obj, dict):
            continue
        for key in ("owner", "owner_login", "owner_handle"):
            value = _text(obj.get(key))
            if value:
                return value, f"{source}.{key}"
        meta = obj.get("meta") if isinstance(obj.get("meta"), dict) else {}
        value = _text(meta.get("owner"))
        if value:
            return value, f"{source}.meta.owner"
    author = _author_login(pr)
    if author:
        return author, "delivery_pr.author"
    return None, None


def _acceptance(
    node: dict[str, Any], item: dict[str, Any], project: dict[str, Any] | None = None
) -> tuple[str | None, dict[str, Any]]:
    """Acceptance from the record WBS node and the PR scenario evidence; never invented.

    When the WBS node declares a scenario list, the count is taken over that list only: the
    total is its length and the evidence is the number of its ids the delivery PR evidences
    (a PR carrying extra scenarios from another unit does not inflate either number). When the
    node declares no scenarios, the delivery PR's own scenario ids and total are used. A project
    whose plan row declares `scenario_status: "no behavioural scenario yet"` carries an explicit
    NOT PROVEN acceptance text instead of an empty field.
    """
    statement = node.get("acceptance")
    if isinstance(statement, list):
        statement_text = "; ".join(str(part).strip() for part in statement if str(part).strip())
    elif isinstance(statement, str):
        statement_text = statement.strip()
    else:
        statement_text = ""
    node_scenarios = [str(s).strip() for s in node.get("scenarios") or [] if str(s).strip()]
    pr_scenarios = item.get("scenarios") if isinstance(item.get("scenarios"), dict) else {}
    pr_ids = [str(s).strip() for s in pr_scenarios.get("ids") or [] if str(s).strip()]
    evidenced = _int_value(pr_scenarios.get("evidenced")) or 0
    evidenced_ids = [
        str(s).strip() for s in pr_scenarios.get("evidenced_ids") or [] if str(s).strip()
    ]
    if node_scenarios:
        total = len(node_scenarios)
        scenario_ids = node_scenarios
        if evidenced_ids or pr_ids:
            # Count only the node's declared scenario ids as evidenced.
            evidenced_set = set(evidenced_ids)
            evidenced = sum(1 for scenario in node_scenarios if scenario in evidenced_set)
        else:
            # An item without per-id evidence (an older producer) cannot name which ids were
            # evidenced; bound its count by the node's declared total.
            evidenced = min(evidenced, total)
    else:
        total = _int_value(pr_scenarios.get("total")) or 0
        scenario_ids = pr_ids
    parts: list[str] = []
    sources: list[str] = []
    if statement_text:
        parts.append(statement_text)
        sources.append("wbs_node.acceptance")
    if total:
        parts.append(f"{evidenced}/{total} scenarios")
        sources.append("wbs_node.scenarios" if node_scenarios else "delivery_pr.scenarios")
    if node_scenarios and not statement_text:
        parts.append(", ".join(node_scenarios))
    unproven = str((project or {}).get("scenario_status") or "") == "no behavioural scenario yet"
    if unproven and not node_scenarios:
        parts.append("NOT PROVEN: no behavioural scenario yet")
        sources.append("project.scenario_status")
    text = "; ".join(parts)
    if len(text) > MAX_TEXT_FIELD:
        text = text[: MAX_TEXT_FIELD - 1] + "…"
    detail = {
        "statement": statement_text or None,
        "scenarios_total": total,
        "scenarios_evidenced": evidenced,
        "scenario_ids": scenario_ids,
        "source": sources[0] if sources else None,
        "sources": sources,
    }
    return (text or None), detail


def _enrich_board(
    board: dict[str, Any],
    record: dict[str, Any],
    project: dict[str, Any],
    pull_requests: Any,
    repo: str | None,
) -> dict[str, Any]:
    nodes = {
        str(node.get("id")): node
        for node in record.get("wbs_nodes") or []
        if isinstance(node, dict) and node.get("id") is not None
    }
    prs_by_number: dict[int, dict[str, Any]] = {}
    for pr in pull_requests or []:
        if isinstance(pr, dict) and _int_value(pr.get("number")) is not None:
            prs_by_number[_int_value(pr.get("number"))] = pr
    items: list[dict[str, Any]] = []
    for item in board.get("items") or []:
        node = nodes.get(str(item.get("id")), {})
        delivery = item.get("delivery") if isinstance(item.get("delivery"), dict) else {}
        pr = prs_by_number.get(_int_value(delivery.get("pr_number")))
        owner, owner_source = _owner(node, project, pr)
        acceptance, acceptance_detail = _acceptance(node, item, project)
        pr_url = _pr_url(pr, repo)
        merged_fields = dict(item.get("fields") or {})
        merged_fields.update({"PR link": pr_url, "Owner": owner, "Acceptance": acceptance})
        items.append(
            {
                **item,
                "fields": {field: merged_fields.get(field) for field in BOARD_FIELDS},
                "owner": owner,
                "owner_source": owner_source,
                "acceptance": acceptance_detail,
                "delivery": {
                    **delivery,
                    "pr_url": pr_url,
                    "author": _author_login(pr),
                },
            }
        )
    return {
        **board,
        "schema": BOARD_SCHEMA,
        "fields": list(BOARD_FIELDS),
        "field_types": {spec["name"]: spec["data_type"] for spec in FIELD_SPECS},
        "items": items,
        "counts": {
            **(board.get("counts") if isinstance(board.get("counts"), dict) else {}),
            "states": _state_counts(items),
            "statuses": _status_counts(items),
        },
    }


def _ordered_projects(record: dict[str, Any]) -> list[dict[str, Any]]:
    def sort_key(project: dict[str, Any]) -> tuple[int, str]:
        tranche = lineage.project_tranche_number(record, project)
        return (tranche if tranche is not None else 10**9, str(project.get("key") or ""))

    return sorted(
        (project for project in record.get("projects") or [] if isinstance(project, dict)),
        key=sort_key,
    )


def project_board_bundle(
    record: dict[str, Any],
    issues: Any = (),
    pull_requests: Any = (),
    keys: Any = None,
    mode: str = "projects",
    repo: str | None = None,
) -> dict[str, Any]:
    """Project the record to one board per project (default) or one programme board."""
    record = lineage.normalize_record(record)
    projects = _ordered_projects(record)
    if keys:
        wanted = {str(key) for key in keys}
        selected = [
            project
            for project in projects
            if str(project.get("key")) in wanted or str(project.get("id")) in wanted
        ]
        known = {str(p.get("key")) for p in projects} | {
            str(p.get("id")) for p in projects if p.get("id") is not None
        }
        unknown = sorted(wanted - known)
        if unknown:
            raise ValueError(f"unknown project {unknown[0]!r}")
        projects = selected
    boards: list[dict[str, Any]] = []
    for project in projects:
        key = str(project.get("key") or project.get("id"))
        raw = lineage.project_board(record, key, issues, pull_requests)
        boards.append(_enrich_board(raw, record, project, pull_requests, repo))
    if mode == "programme":
        items: list[dict[str, Any]] = []
        groups: list[dict[str, Any]] = []
        for board in boards:
            groups.append(
                {
                    "project_key": board["project_key"],
                    "name": board["name"],
                    "tranche": board["tranche"],
                    "state": board["state"],
                    "work_packages": len(board["items"]),
                    "states": _state_counts(board["items"]),
                }
            )
            items.extend(board["items"])
        return {
            "schema": BUNDLE_SCHEMA,
            "mode": "programme",
            "name": "conveyor programme",
            "repo": repo,
            "fields": list(BOARD_FIELDS),
            "field_types": {spec["name"]: spec["data_type"] for spec in FIELD_SPECS},
            "groups": groups,
            "items": items,
            "counts": {
                "projects": len(boards),
                "tranches": len({b["tranche"] for b in boards if b["tranche"] is not None}),
                "work_packages": len(items),
                "states": _state_counts(items),
                "statuses": _status_counts(items),
            },
        }
    return {
        "schema": BUNDLE_SCHEMA,
        "mode": "projects",
        "repo": repo,
        "fields": list(BOARD_FIELDS),
        "field_types": {spec["name"]: spec["data_type"] for spec in FIELD_SPECS},
        "boards": boards,
        "counts": {
            "projects": len(boards),
            "tranches": len({b["tranche"] for b in boards if b["tranche"] is not None}),
            "work_packages": sum(len(board["items"]) for board in boards),
            "states": _state_counts(
                [item for board in boards for item in board.get("items") or []]
            ),
            "statuses": _status_counts(
                [item for board in boards for item in board.get("items") or []]
            ),
        },
    }


def _state_counts(items: Any) -> dict[str, int]:
    counts: dict[str, int] = {}
    for item in items or []:
        state = _text((item.get("fields") or {}).get("State")) or "unknown"
        counts[state] = counts.get(state, 0) + 1
    return dict(sorted(counts.items()))


def _status_counts(items: Any) -> dict[str, int]:
    counts: dict[str, int] = {}
    for item in items or []:
        status = _text((item.get("fields") or {}).get("Status")) or "unknown"
        counts[status] = counts.get(status, 0) + 1
    return dict(sorted(counts.items()))


def single_board_from_bundle(bundle: dict[str, Any]) -> dict[str, Any]:
    """The first board of a `projects` bundle, or the programme board itself."""
    if bundle.get("mode") == "programme":
        return {
            "schema": BOARD_SCHEMA,
            "name": bundle.get("name") or "conveyor programme",
            "mode": "programme",
            "fields": list(BOARD_FIELDS),
            "items": bundle.get("items") or [],
            "counts": bundle.get("counts") or {},
        }
    boards = bundle.get("boards") or []
    if not boards:
        raise ValueError("the projection has no board")
    return boards[0]


# --------------------------------------------------------------------------- sync plan (pure)


def desired_board(board: dict[str, Any] | None = None, bundle: dict[str, Any] | None = None):
    """Turn a projection (single board or programme bundle) into the desired Projects v2 state."""
    if bundle is not None and bundle.get("mode") == "programme":
        name = bundle.get("name") or "conveyor programme"
        items = bundle.get("items") or []
    elif bundle is not None:
        boards = bundle.get("boards") or []
        if not boards:
            raise ValueError("the bundle has no board")
        name = boards[0].get("name") or "project board"
        items = boards[0].get("items") or []
    elif board is not None:
        name = board.get("name") or "project board"
        items = board.get("items") or []
    else:
        raise ValueError("a board or bundle is required")
    out_items: list[dict[str, Any]] = []
    for item in items:
        fields = item.get("fields") or {}
        delivery = item.get("delivery") if isinstance(item.get("delivery"), dict) else {}
        anchor = _int_value(item.get("anchor_issue"))
        pr_number = _int_value(delivery.get("pr_number"))
        if anchor is not None:
            content: dict[str, Any] | None = {"kind": "issue", "number": anchor}
        elif pr_number is not None:
            content = {"kind": "pull_request", "number": pr_number}
        else:
            content = None
        wp_id = str(item.get("id") or "")
        title = str(item.get("title") or "")
        project_key = _text(fields.get("Project")) or ""
        out_items.append(
            {
                "key": wp_id,
                "title": title,
                "content": content,
                "draft_title": f"{project_key} · {wp_id[:8]} · {title}".strip(" ·"),
                "draft_body": (
                    f"Work package `wp:{wp_id}` (project {project_key}, "
                    f"tranche {fields.get('Tranche')}). Projected by scripts/ci/project_board.py."
                ),
                "fields": {field: fields.get(field) for field in BOARD_FIELDS},
            }
        )
    return {"name": name, "fields": [dict(spec) for spec in FIELD_SPECS], "items": out_items}


def _same_value(left: Any, right: Any) -> bool:
    if left is None and right is None:
        return True
    if left is None or right is None:
        return False
    if isinstance(left, int | float) and isinstance(right, int | float):
        return float(left) == float(right)
    return str(left) == str(right)


def existing_state(project: dict[str, Any] | None = None) -> dict[str, Any]:
    """The normalised existing Projects v2 state shape used by the sync planner."""
    project = project or {}
    return {
        "project": {
            "id": project.get("id"),
            "title": project.get("title"),
            "number": project.get("number"),
            "public": project.get("public"),
            "url": project.get("url"),
        },
        "fields": project.get("fields") or {},
        "items": project.get("items") or [],
    }


def _normalise_existing(existing: dict[str, Any] | None) -> dict[str, Any]:
    """Accept either the normalised state or a flat project dict with fields/items."""
    if not isinstance(existing, dict):
        return existing_state(None)
    if isinstance(existing.get("project"), dict):
        return {
            "project": existing["project"],
            "fields": existing.get("fields") if isinstance(existing.get("fields"), dict) else {},
            "items": existing.get("items") if isinstance(existing.get("items"), list) else [],
        }
    if "fields" in existing or "items" in existing:
        return existing_state(existing)
    return existing_state(None)


def _desired_options(spec: dict[str, Any]) -> list[dict[str, str]]:
    """The spec's single-select options in the GraphQL input shape (name/color/description)."""
    return [
        {
            "name": str(option.get("name") or ""),
            "color": str(option.get("color") or "GRAY").upper(),
            "description": str(option.get("description") or ""),
        }
        for option in spec.get("options") or []
        if isinstance(option, dict)
    ]


def _option_signature(option: dict[str, Any]) -> tuple[str, str, str]:
    return (
        str(option.get("name") or ""),
        str(option.get("color") or "GRAY").upper(),
        str(option.get("description") or ""),
    )


def _options_match(field_meta: dict[str, Any], spec: dict[str, Any]) -> bool:
    """Whether an existing single-select field carries exactly the spec's options.

    Compares name, colour and description. When the existing state has no option metadata
    (older offline fixtures), falls back to comparing the option name set.
    """
    desired = [_option_signature(option) for option in _desired_options(spec)]
    details = field_meta.get("option_specs")
    if isinstance(details, list) and details:
        have = [_option_signature(option) for option in details if isinstance(option, dict)]
        return set(have) == set(desired) and len(have) == len(desired)
    have_names = set((field_meta.get("options") or {}).keys())
    return have_names == {name for name, _color, _description in desired} and len(
        have_names
    ) == len(desired)


def build_sync_plan(
    desired: dict[str, Any],
    existing: dict[str, Any] | None = None,
    project_id: str | None = None,
    owner: str | None = None,
) -> dict[str, Any]:
    """Diff the desired board against the existing Projects v2 state (pure, idempotent).

    A second run over the state the first run produced returns an empty change set. Extra items
    are listed under `extras` and never deleted; a field with a different data type or a
    single-select missing a required option is an unresolved error the sync refuses. The
    `Status` single-select is reconciled instead: an existing field whose options are incomplete
    or differ in name/colour/description plans an `updateProjectV2Field` mutation, and because
    that mutation clears the field's item values on GitHub the plan re-applies every desired
    item's Status (and restores an extra item's existing Status) after the option update.
    """
    existing = _normalise_existing(existing)
    ex_project = existing.get("project") or {}
    resolved_id = project_id or ex_project.get("id")
    title = desired.get("name") or "project board"
    errors: list[str] = []
    if ex_project.get("public") is True:
        errors.append(PUBLIC_BOARD_REFUSAL.format(title=title))
    ex_fields = existing.get("fields") or {}
    create_fields: list[dict[str, Any]] = []
    update_fields: list[dict[str, Any]] = []
    type_mismatches: list[dict[str, Any]] = []
    missing_options: list[dict[str, Any]] = []
    for spec in desired.get("fields") or FIELD_SPECS:
        name = spec["name"]
        current = ex_fields.get(name)
        if not isinstance(current, dict):
            create_fields.append(spec)
            continue
        current_type = str(current.get("data_type") or "").upper()
        if current_type != spec["data_type"]:
            type_mismatches.append(
                {"field": name, "existing": current_type, "expected": spec["data_type"]}
            )
            continue
        if spec["data_type"] == "SINGLE_SELECT" and not _options_match(current, spec):
            if name == "Status":
                update_fields.append(
                    {
                        "field": name,
                        "field_id": current.get("id"),
                        "data_type": "SINGLE_SELECT",
                        "options": _desired_options(spec),
                        "from": [
                            {
                                "name": option.get("name"),
                                "color": option.get("color"),
                                "description": option.get("description"),
                            }
                            for option in current.get("option_specs") or []
                            if isinstance(option, dict)
                        ],
                    }
                )
            else:
                have = set((current.get("options") or {}).keys())
                missing = [
                    opt["name"] for opt in spec.get("options") or [] if opt["name"] not in have
                ]
                if missing:
                    missing_options.append({"field": name, "missing": missing})
    if type_mismatches:
        errors.extend(
            f"field {item['field']!r} has data type {item['existing']}, expected {item['expected']}"
            for item in type_mismatches
        )
    if missing_options:
        errors.extend(
            f"field {item['field']!r} is missing single-select options: "
            f"{', '.join(item['missing'])}"
            for item in missing_options
        )

    ex_items = [item for item in existing.get("items") or [] if isinstance(item, dict)]
    by_number: dict[tuple[str, int], dict[str, Any]] = {}
    by_wp: dict[str, dict[str, Any]] = {}
    by_draft_title: dict[str, dict[str, Any]] = {}
    for ex in ex_items:
        content = ex.get("content") if isinstance(ex.get("content"), dict) else {}
        ctype = str(content.get("content_type") or "").lower()
        number = _int_value(content.get("number"))
        if number is not None and ctype in ("issue", "pullrequest", "pull_request"):
            kind = "issue" if ctype == "issue" else "pull_request"
            by_number[(kind, number)] = ex
        wp_value = _text((ex.get("fields") or {}).get("Work package"))
        if wp_value:
            by_wp[wp_value] = ex
        if ctype == "draft":
            # A draft item created before an interrupted sync may carry no Work package field
            # yet; its deterministic draft title still identifies the work package so a re-run
            # resumes instead of adding a duplicate draft.
            draft_title = _text(content.get("title"))
            if draft_title:
                by_draft_title[draft_title] = ex

    matched_ids: set[int] = set()
    matched_items: dict[str, str] = {}
    create_items: list[dict[str, Any]] = []
    create_drafts: list[dict[str, Any]] = []
    update_values: list[dict[str, Any]] = []
    clear_values: list[dict[str, Any]] = []
    unchanged_items = 0
    # An option update on a single-select wipes that field's item values on GitHub (measured
    # 2026-12-27 on board #82); every item's intended value is written back after the update.
    rewrite_fields = {entry["field"] for entry in update_fields}
    for item in desired.get("items") or []:
        key = item["key"]
        content = item.get("content")
        ex = None
        if content:
            ex = by_number.get((content["kind"], int(content["number"])))
        if ex is None:
            ex = by_wp.get(key)
        if ex is None and not content:
            ex = by_draft_title.get(item.get("draft_title") or "")
        if ex is None:
            if content:
                create_items.append(
                    {"key": key, "title": item["title"], "content": content}
                )
            else:
                create_drafts.append(
                    {"key": key, "title": item["draft_title"], "body": item["draft_body"]}
                )
            for field in BOARD_FIELDS:
                value = item["fields"].get(field)
                if value is not None:
                    update_values.append(
                        {"item_key": key, "field": field, "from": None, "to": value}
                    )
            continue
        matched_ids.add(id(ex))
        item_id = ex.get("item_id")
        if item_id:
            matched_items[key] = str(item_id)
        ex_fields_map = ex.get("fields") if isinstance(ex.get("fields"), dict) else {}
        changed_any = False
        for field in BOARD_FIELDS:
            target = item["fields"].get(field)
            current = ex_fields_map.get(field)
            if _same_value(current, target) and not (
                field in rewrite_fields and target is not None
            ):
                continue
            changed_any = True
            if target is None:
                clear_values.append(
                    {"item_key": key, "item_id": item_id, "field": field, "from": current}
                )
            else:
                update_values.append(
                    {
                        "item_key": key,
                        "item_id": item_id,
                        "field": field,
                        "from": current,
                        "to": target,
                    }
                )
        if not changed_any:
            unchanged_items += 1
    extras = [
        {
            "item_id": ex.get("item_id"),
            "title": (ex.get("content") or {}).get("title")
            or (ex.get("fields") or {}).get("Work package"),
            "content": ex.get("content"),
        }
        for ex in ex_items
        if id(ex) not in matched_ids
    ]
    if "Status" in rewrite_fields:
        # Preserve an extra (unmanaged) item's Status across the option update too: the wipe
        # clears it, and restoring it is not a modification of the extra's managed fields.
        for ex in ex_items:
            if id(ex) in matched_ids:
                continue
            ex_fields_map = ex.get("fields") if isinstance(ex.get("fields"), dict) else {}
            current = ex_fields_map.get("Status")
            if current is None:
                continue
            update_values.append(
                {
                    "item_key": f"extra:{ex.get('item_id')}",
                    "item_id": ex.get("item_id"),
                    "field": "Status",
                    "from": current,
                    "to": current,
                }
            )
    action = "reuse" if resolved_id else "create"
    pid = resolved_id or "$projectId"
    mutations: list[dict[str, Any]] = []
    if action == "create":
        mutations.append(
            {
                "op": "createProjectV2",
                "variables": {"ownerId": "$ownerId", "title": title},
            }
        )
    for spec in create_fields:
        if spec["data_type"] == "SINGLE_SELECT":
            mutations.append(
                {
                    "op": "createProjectV2Field",
                    "variables": {
                        "projectId": pid,
                        "name": spec["name"],
                        "dataType": "SINGLE_SELECT",
                        "singleSelectOptions": spec.get("options") or [],
                    },
                }
            )
        else:
            mutations.append(
                {
                    "op": "createProjectV2Field",
                    "variables": {
                        "projectId": pid,
                        "name": spec["name"],
                        "dataType": spec["data_type"],
                    },
                }
            )
    for spec in update_fields:
        mutations.append(
            {
                "op": "updateProjectV2Field",
                "variables": {
                    "fieldId": spec.get("field_id"),
                    "name": spec["field"],
                    "dataType": "SINGLE_SELECT",
                    "singleSelectOptions": spec.get("options") or [],
                },
            }
        )
    for item in create_items:
        mutations.append(
            {
                "op": "addProjectV2ItemById",
                "variables": {
                    "projectId": pid,
                    "content": item["content"],
                    "itemKey": item["key"],
                },
            }
        )
    for item in create_drafts:
        mutations.append(
            {
                "op": "addProjectV2DraftIssue",
                "variables": {
                    "projectId": pid,
                    "title": item["title"],
                    "body": item["body"],
                    "itemKey": item["key"],
                },
            }
        )
    for update in update_values:
        mutations.append(
            {
                "op": "updateProjectV2ItemFieldValue",
                "variables": {
                    "projectId": pid,
                    "itemKey": update["item_key"],
                    "itemId": update.get("item_id"),
                    "field": update["field"],
                    "value": update["to"],
                },
            }
        )
    for clear in clear_values:
        mutations.append(
            {
                "op": "clearProjectV2ItemFieldValue",
                "variables": {
                    "projectId": pid,
                    "itemKey": clear["item_key"],
                    "itemId": clear.get("item_id"),
                    "field": clear["field"],
                },
            }
        )
    changed = bool(
        action == "create"
        or create_fields
        or update_fields
        or create_items
        or create_drafts
        or update_values
        or clear_values
    )
    return {
        "schema": SYNC_SCHEMA,
        "board": title,
        "project": {
            "action": action,
            "id": resolved_id,
            "title": title,
            "owner": owner,
        },
        "errors": errors,
        "changes": {
            "create_fields": create_fields,
            "update_fields": update_fields,
            "type_mismatches": type_mismatches,
            "missing_options": missing_options,
            "create_items": create_items,
            "create_drafts": create_drafts,
            "update_values": update_values,
            "clear_values": clear_values,
            "unchanged_items": unchanged_items,
            "extras": extras,
        },
        "matched_items": matched_items,
        "mutations": mutations,
        "changed": changed,
    }


# --------------------------------------------------------------------------- GitHub API layer


class GitHubError(RuntimeError):
    """A GitHub API or gh-cli failure with the server message preserved."""


def _is_transient_gh_error(message: str) -> bool:
    """True for a transport/rate-limit failure worth retrying (never a 4xx validation error)."""
    lowered = message.lower()
    return any(marker in lowered for marker in GH_TRANSIENT_MARKERS)


def gh_runner(token: str | None, repo: str | None = None):
    """Return a callable running `gh api ...` with the token in GH_TOKEN.

    A transient transport failure is retried with bounded exponential backoff so a long sync
    survives a dropped HTTP/2 stream; a non-transient failure (4xx validation, auth) is raised
    at once.
    """

    env = dict(os.environ)
    env["GH_SHIM"] = "off"
    if token:
        env["GH_TOKEN"] = token

    def run(args: list[str], stdin: str | None = None) -> str:
        delay = GH_RETRY_BASE_SECONDS
        last_error = ""
        for attempt in range(1, GH_RETRY_ATTEMPTS + 1):
            proc = subprocess.run(
                ["gh", *args], input=stdin, capture_output=True, text=True, env=env
            )
            if proc.returncode == 0:
                return proc.stdout
            last_error = (proc.stderr or proc.stdout or "gh failed").strip()
            if attempt >= GH_RETRY_ATTEMPTS or not _is_transient_gh_error(last_error):
                break
            time.sleep(delay)
            delay = min(GH_RETRY_MAX_SECONDS, delay * 2)
        raise GitHubError(last_error)

    return run


class GitHubClient:
    """GraphQL + REST access to GitHub through `gh api`."""

    def __init__(self, repo: str, token: str, runner: Callable[..., str] | None = None):
        self.repo = repo
        self.token = token
        self._run = runner or gh_runner(token, repo)
        self._node_ids: dict[tuple[str, int], str] = {}

    def graphql(self, query: str, variables: dict[str, Any] | None = None) -> dict[str, Any]:
        payload = json.dumps({"query": query, "variables": variables or {}})
        delay = GH_RETRY_BASE_SECONDS
        for attempt in range(1, GH_RETRY_ATTEMPTS + 1):
            out = self._run(["api", "graphql", "--input", "-"], stdin=payload)
            try:
                data = json.loads(out)
            except json.JSONDecodeError as error:
                raise GitHubError(f"invalid GraphQL response: {error}") from error
            if data.get("errors"):
                messages = "; ".join(str(item.get("message", item)) for item in data["errors"])
                if attempt < GH_RETRY_ATTEMPTS and _is_transient_gh_error(messages):
                    time.sleep(delay)
                    delay = min(GH_RETRY_MAX_SECONDS, delay * 2)
                    continue
                raise GitHubError(messages)
            return data.get("data") or {}
        raise GitHubError("gh api graphql failed after retries")

    def rest_paginated(self, path: str) -> list[Any]:
        out = self._run(["api", "--paginate", "--slurp", path])
        pages = json.loads(out)
        if not isinstance(pages, list):
            return [pages]
        flat: list[Any] = []
        for page in pages:
            if isinstance(page, list):
                flat.extend(page)
            elif isinstance(page, dict) and isinstance(page.get("items"), list):
                flat.extend(page["items"])
            else:
                flat.append(page)
        return flat

    def content_node_id(self, kind: str, number: int) -> str:
        key = (kind, int(number))
        if key in self._node_ids:
            return self._node_ids[key]
        path = (
            f"repos/{self.repo}/pulls/{number}"
            if kind == "pull_request"
            else f"repos/{self.repo}/issues/{number}"
        )
        raw = json.loads(self._run(["api", path]))
        node_id = raw.get("node_id")
        if not node_id:
            raise GitHubError(f"no node_id for {kind} #{number}")
        self._node_ids[key] = node_id
        return node_id


QUERY_ORG = """
query($login: String!, $cursor: String) {
  organization(login: $login) {
    id
    login
    viewerCanCreateProjects
    projectsV2(first: 100, after: $cursor) {
      pageInfo { hasNextPage endCursor }
      nodes { id number title public url }
    }
  }
}
"""

QUERY_USER = """
query($login: String!, $cursor: String) {
  user(login: $login) {
    id
    login
    projectsV2(first: 100, after: $cursor) {
      pageInfo { hasNextPage endCursor }
      nodes { id number title public url }
    }
  }
}
"""

QUERY_PROJECT = """
query($projectId: ID!, $cursor: String) {
  node(id: $projectId) {
    ... on ProjectV2 {
      id
      title
      number
      public
      url
      fields(first: 50) {
        nodes {
          ... on ProjectV2FieldCommon { id name dataType }
          ... on ProjectV2SingleSelectField {
            id
            name
            dataType
            options { id name color description }
          }
        }
      }
      items(first: 100, after: $cursor) {
        pageInfo { hasNextPage endCursor }
        nodes {
          id
          content {
            __typename
            ... on Issue { id number title }
            ... on PullRequest { id number title }
            ... on DraftIssue { id title }
          }
          fieldValues(first: 30) {
            nodes {
              __typename
              ... on ProjectV2ItemFieldTextValue {
                text
                field { ... on ProjectV2FieldCommon { name } }
              }
              ... on ProjectV2ItemFieldNumberValue {
                number
                field { ... on ProjectV2FieldCommon { name } }
              }
              ... on ProjectV2ItemFieldSingleSelectValue {
                name
                field { ... on ProjectV2FieldCommon { name } }
              }
            }
          }
        }
      }
    }
  }
}
"""

MUTATION_CREATE_PROJECT = """
mutation($ownerId: ID!, $title: String!) {
  createProjectV2(input: {ownerId: $ownerId, title: $title}) {
    projectV2 { id number title public url }
  }
}
"""

MUTATION_CREATE_FIELD = """
mutation($projectId: ID!, $name: String!, $dataType: ProjectV2CustomFieldType!) {
  createProjectV2Field(input: {projectId: $projectId, name: $name, dataType: $dataType}) {
    projectV2Field { ... on ProjectV2FieldCommon { id name dataType } }
  }
}
"""

MUTATION_CREATE_SINGLE_SELECT = """
mutation(
  $projectId: ID!,
  $name: String!,
  $options: [ProjectV2SingleSelectFieldOptionInput!]!
) {
  createProjectV2Field(input: {
    projectId: $projectId,
    name: $name,
    dataType: SINGLE_SELECT,
    singleSelectOptions: $options
  }) {
    projectV2Field {
      ... on ProjectV2SingleSelectField { id name dataType options { id name } }
    }
  }
}
"""

MUTATION_UPDATE_SINGLE_SELECT = """
mutation(
  $fieldId: ID!,
  $name: String!,
  $options: [ProjectV2SingleSelectFieldOptionInput!]!
) {
  updateProjectV2Field(input: {
    fieldId: $fieldId,
    name: $name,
    singleSelectOptions: $options
  }) {
    projectV2Field {
      ... on ProjectV2SingleSelectField {
        id
        name
        dataType
        options { id name color description }
      }
    }
  }
}
"""

MUTATION_ADD_ITEM = """
mutation($projectId: ID!, $contentId: ID!) {
  addProjectV2ItemById(input: {projectId: $projectId, contentId: $contentId}) {
    item { id }
  }
}
"""

MUTATION_ADD_DRAFT = """
mutation($projectId: ID!, $title: String!, $body: String) {
  addProjectV2DraftIssue(input: {projectId: $projectId, title: $title, body: $body}) {
    projectItem { id }
  }
}
"""

MUTATION_SET_VALUE = """
mutation($projectId: ID!, $itemId: ID!, $fieldId: ID!, $value: ProjectV2FieldValue!) {
  updateProjectV2ItemFieldValue(
    input: {projectId: $projectId, itemId: $itemId, fieldId: $fieldId, value: $value}
  ) {
    projectV2Item { id }
  }
}
"""

MUTATION_CLEAR_VALUE = """
mutation($projectId: ID!, $itemId: ID!, $fieldId: ID!) {
  clearProjectV2ItemFieldValue(
    input: {projectId: $projectId, itemId: $itemId, fieldId: $fieldId}
  ) {
    projectV2Item { id }
  }
}
"""


def normalize_github_issue(raw: dict[str, Any]) -> dict[str, Any]:
    return {
        "number": raw.get("number"),
        "title": raw.get("title") or "",
        "labels": [
            label.get("name") if isinstance(label, dict) else str(label)
            for label in raw.get("labels") or []
        ],
        "state": raw.get("state"),
        "body": raw.get("body") or "",
    }


def normalize_github_pr(raw: dict[str, Any]) -> dict[str, Any]:
    head = raw.get("head") if isinstance(raw.get("head"), dict) else {}
    user = raw.get("user") if isinstance(raw.get("user"), dict) else {}
    return {
        "number": raw.get("number"),
        "title": raw.get("title") or "",
        "head_ref": head.get("ref") or raw.get("headRefName"),
        "head_sha": head.get("sha") or raw.get("head_sha"),
        "body": raw.get("body") or "",
        "labels": [
            label.get("name") if isinstance(label, dict) else str(label)
            for label in raw.get("labels") or []
        ],
        "state": raw.get("state"),
        "merged": bool(raw.get("merged_at") or raw.get("merged")),
        "merged_at": raw.get("merged_at"),
        "merge_commit_sha": raw.get("merge_commit_sha"),
        "user": {"login": user.get("login")} if user.get("login") else None,
        "html_url": raw.get("html_url"),
        "created_at": raw.get("created_at"),
    }


def fetch_issues_and_prs(client: GitHubClient) -> tuple[list[dict], list[dict]]:
    raw_issues = client.rest_paginated(
        f"repos/{client.repo}/issues?state=all&per_page=100"
    )
    issues: list[dict] = []
    for raw in raw_issues:
        if not isinstance(raw, dict):
            continue
        if raw.get("pull_request") is not None:
            continue
        issues.append(normalize_github_issue(raw))
    raw_prs = client.rest_paginated(f"repos/{client.repo}/pulls?state=all&per_page=100")
    prs = [normalize_github_pr(raw) for raw in raw_prs if isinstance(raw, dict)]
    return issues, prs


def existing_state_from_graphql(node: dict[str, Any]) -> dict[str, Any]:
    fields: dict[str, Any] = {}
    raw_fields = ((node.get("fields") or {}).get("nodes")) or []
    for field in raw_fields:
        if not isinstance(field, dict) or not field.get("name"):
            continue
        name = field["name"]
        options: dict[str, Any] = {}
        option_specs: list[dict[str, Any]] = []
        for option in field.get("options") or []:
            if not isinstance(option, dict) or not option.get("name"):
                continue
            options[option["name"]] = option.get("id")
            option_specs.append(
                {
                    "id": option.get("id"),
                    "name": option["name"],
                    "color": option.get("color"),
                    "description": option.get("description"),
                }
            )
        fields[name] = {
            "id": field.get("id"),
            "data_type": field.get("dataType"),
            "options": options,
        }
        if option_specs:
            fields[name]["option_specs"] = option_specs
    items: list[dict[str, Any]] = []
    raw_items = ((node.get("items") or {}).get("nodes")) or []
    for item in raw_items:
        if not isinstance(item, dict):
            continue
        content = item.get("content") if isinstance(item.get("content"), dict) else {}
        ctype = content.get("__typename")
        kind = {
            "Issue": "issue",
            "PullRequest": "pull_request",
            "DraftIssue": "draft",
        }.get(str(ctype), str(ctype).lower() or None)
        values: dict[str, Any] = {}
        for value in ((item.get("fieldValues") or {}).get("nodes")) or []:
            if not isinstance(value, dict):
                continue
            field = value.get("field") if isinstance(value.get("field"), dict) else {}
            name = field.get("name")
            if not name:
                continue
            typename = value.get("__typename")
            if typename == "ProjectV2ItemFieldTextValue":
                values[name] = value.get("text")
            elif typename == "ProjectV2ItemFieldNumberValue":
                values[name] = value.get("number")
            elif typename == "ProjectV2ItemFieldSingleSelectValue":
                values[name] = value.get("name")
        items.append(
            {
                "item_id": item.get("id"),
                "content": {
                    "content_type": kind,
                    "number": content.get("number"),
                    "title": content.get("title"),
                    "node_id": content.get("id"),
                },
                "fields": values,
            }
        )
    return {
        "project": {
            "id": node.get("id"),
            "title": node.get("title"),
            "number": node.get("number"),
            "public": node.get("public"),
            "url": node.get("url"),
        },
        "fields": fields,
        "items": items,
    }


def _resolve_owner(client: GitHubClient, owner_login: str, owner_kind: str) -> dict[str, Any]:
    """Read the owner node id and its projects (paginated), with the create-projects flag.

    `viewerCanCreateProjects` is a property of the viewer account: a GitHub App installation
    token reports false even when the App carries the organisation Projects permission (it is
    not an organisation member). The refusal is therefore applied in `_require_project_create`
    only where a board must actually be created — an existing board needs only Projects write.
    """
    query = QUERY_ORG if owner_kind == "org" else QUERY_USER
    projects: list[dict[str, Any]] = []
    cursor: str | None = None
    owner_id: str | None = None
    can_create: bool | None = None
    while True:
        data = client.graphql(query, {"login": owner_login, "cursor": cursor})
        owner = data.get("organization") if owner_kind == "org" else data.get("user")
        if not isinstance(owner, dict):
            raise GitHubError(f"owner {owner_login!r} not found as {owner_kind}")
        owner_id = owner.get("id")
        if owner_kind == "org":
            can_create = owner.get("viewerCanCreateProjects")
        section = owner.get("projectsV2") or {}
        for node in section.get("nodes") or []:
            if isinstance(node, dict):
                projects.append(node)
        page = section.get("pageInfo") or {}
        if not page.get("hasNextPage"):
            break
        cursor = page.get("endCursor")
    return {
        "id": owner_id,
        "login": owner_login,
        "kind": owner_kind,
        "viewer_can_create_projects": can_create,
        "projects": projects,
    }


def _require_project_create(
    owner: dict[str, Any], plan: dict[str, Any], owner_login: str
) -> None:
    """Refuse a board creation when the token reports viewerCanCreateProjects=false.

    The check is scoped to the one operation that needs project-create permission: a plan
    whose project action is `create`. Updating an existing board (its fields, items and field
    values) needs only the Projects write permission, so a GitHub App installation token (which
    always reports viewerCanCreateProjects=false) can sync an existing board.
    """
    if (plan.get("project") or {}).get("action") != "create":
        return
    if owner.get("viewer_can_create_projects") is False:
        raise PermissionError(PERMISSION_REFUSAL.format(owner=owner_login))


def _fetch_project_node(client: GitHubClient, project_id: str) -> dict[str, Any]:
    node: dict[str, Any] | None = None
    raw_items: list[dict[str, Any]] = []
    cursor: str | None = None
    while True:
        data = client.graphql(QUERY_PROJECT, {"projectId": project_id, "cursor": cursor})
        current = data.get("node")
        if not isinstance(current, dict):
            raise GitHubError(f"project {project_id!r} not found")
        if node is None:
            node = dict(current)
            node["items"] = {"nodes": []}
        items = current.get("items") or {}
        raw_items.extend(items.get("nodes") or [])
        page = items.get("pageInfo") or {}
        if not page.get("hasNextPage"):
            break
        cursor = page.get("endCursor")
    assert node is not None
    node["items"] = {"nodes": raw_items}
    return node


def _field_value_payload(spec_type: str, value: Any, field_meta: dict[str, Any]) -> Any:
    if spec_type == "SINGLE_SELECT":
        options = field_meta.get("options") or {}
        option_id = options.get(str(value))
        if not option_id:
            raise GitHubError(
                f"single-select field has no option {value!r}; options are {sorted(options)}"
            )
        return {"singleSelectOptionId": option_id}
    if spec_type == "NUMBER":
        return {"number": float(value)}
    return {"text": str(value)}


def _update_single_select_field(
    client: GitHubClient,
    fields_meta: dict[str, dict[str, Any]],
    field_id: str,
    name: str,
    options: list[dict[str, Any]],
) -> dict[str, Any]:
    """Call updateProjectV2Field with the full option list and refresh the field metadata.

    GitHub clears every item value of a single-select field when its options are updated, so
    the caller must write the intended item values back afterwards.
    """
    data = client.graphql(
        MUTATION_UPDATE_SINGLE_SELECT,
        {
            "fieldId": field_id,
            "name": name,
            "options": [
                {
                    "name": option["name"],
                    "color": option.get("color", "GRAY"),
                    "description": option.get("description") or "",
                }
                for option in options or []
            ],
        },
    )
    field = ((data.get("updateProjectV2Field") or {}).get("projectV2Field")) or {}
    option_list = [
        option
        for option in field.get("options") or []
        if isinstance(option, dict) and option.get("name")
    ]
    fields_meta[name] = {
        "id": field.get("id") or field_id,
        "data_type": "SINGLE_SELECT",
        "options": {option["name"]: option.get("id") for option in option_list},
        "option_specs": [
            {
                "id": option.get("id"),
                "name": option["name"],
                "color": option.get("color"),
                "description": option.get("description"),
            }
            for option in option_list
        ],
    }
    return field


def execute_sync(
    client: GitHubClient,
    plan: dict[str, Any],
    owner_id: str | None,
    existing: dict[str, Any] | None = None,
) -> dict[str, Any]:
    """Execute a sync plan through GraphQL; returns the executed mutation outcomes."""
    if plan.get("errors"):
        raise GitHubError("; ".join(plan["errors"]))
    existing = _normalise_existing(existing)
    fields_meta: dict[str, dict[str, Any]] = dict(existing.get("fields") or {})
    item_ids: dict[str, str] = dict(plan.get("matched_items") or {})
    project_id = plan["project"].get("id")
    executed: list[dict[str, Any]] = []
    if plan["project"]["action"] == "create":
        if not owner_id:
            raise GitHubError("createProjectV2 needs an ownerId")
        data = client.graphql(
            MUTATION_CREATE_PROJECT,
            {"ownerId": owner_id, "title": plan["project"]["title"]},
        )
        created = ((data.get("createProjectV2") or {}).get("projectV2")) or {}
        project_id = created.get("id")
        if not project_id:
            raise GitHubError("createProjectV2 returned no project id")
        executed.append({"op": "createProjectV2", "project_id": project_id})
        # createProjectV2 creates GitHub's default fields (including Status with only
        # Todo/In Progress/Done). Read them so a planned createProjectV2Field for an existing
        # name reconciles its options with updateProjectV2Field instead of colliding.
        node = _fetch_project_node(client, project_id)
        created_fields = existing_state_from_graphql(node).get("fields") or {}
        for field_name, meta in created_fields.items():
            fields_meta.setdefault(field_name, meta)
    assert project_id is not None
    for mutation in plan.get("mutations") or []:
        op = mutation["op"]
        variables = mutation["variables"]
        if op == "createProjectV2":
            continue
        if op == "createProjectV2Field":
            existing_field = fields_meta.get(variables["name"])
            if existing_field is not None:
                existing_type = str(existing_field.get("data_type") or "").upper()
                if (
                    variables["dataType"] != "SINGLE_SELECT"
                    or existing_type != "SINGLE_SELECT"
                ):
                    raise GitHubError(
                        f"field {variables['name']!r} already exists with data type "
                        f"{existing_type or 'unknown'}"
                    )
                desired_options = variables.get("singleSelectOptions") or []
                if not _options_match(existing_field, {"options": desired_options}):
                    field_id = existing_field.get("id")
                    if not field_id:
                        raise GitHubError(
                            f"updateProjectV2Field: no field id for {variables['name']!r}"
                        )
                    _update_single_select_field(
                        client,
                        fields_meta,
                        str(field_id),
                        variables["name"],
                        desired_options,
                    )
                    executed.append({"op": "updateProjectV2Field", "field": variables["name"]})
                continue
            if variables["dataType"] == "SINGLE_SELECT":
                data = client.graphql(
                    MUTATION_CREATE_SINGLE_SELECT,
                    {
                        "projectId": project_id,
                        "name": variables["name"],
                        "options": [
                            {
                                "name": option["name"],
                                "color": option.get("color", "GRAY"),
                                "description": option.get("description") or "",
                            }
                            for option in variables.get("singleSelectOptions") or []
                        ],
                    },
                )
                field = ((data.get("createProjectV2Field") or {}).get("projectV2Field")) or {}
                fields_meta[variables["name"]] = {
                    "id": field.get("id"),
                    "data_type": "SINGLE_SELECT",
                    "options": {
                        option["name"]: option.get("id")
                        for option in field.get("options") or []
                    },
                }
            else:
                data = client.graphql(
                    MUTATION_CREATE_FIELD,
                    {
                        "projectId": project_id,
                        "name": variables["name"],
                        "dataType": variables["dataType"],
                    },
                )
                field = ((data.get("createProjectV2Field") or {}).get("projectV2Field")) or {}
                fields_meta[variables["name"]] = {
                    "id": field.get("id"),
                    "data_type": variables["dataType"],
                    "options": {},
                }
            executed.append({"op": op, "field": variables["name"]})
            continue
        if op == "updateProjectV2Field":
            field_id = variables.get("fieldId")
            if not field_id:
                raise GitHubError(f"{op}: no field id for {variables.get('name')!r}")
            _update_single_select_field(
                client,
                fields_meta,
                str(field_id),
                variables["name"],
                variables.get("singleSelectOptions") or [],
            )
            executed.append({"op": op, "field": variables["name"]})
            continue
        if op == "addProjectV2ItemById":
            content = variables["content"]
            content_id = client.content_node_id(content["kind"], int(content["number"]))
            data = client.graphql(
                MUTATION_ADD_ITEM, {"projectId": project_id, "contentId": content_id}
            )
            new_id = ((data.get("addProjectV2ItemById") or {}).get("item") or {}).get("id")
            if new_id:
                item_ids[variables["itemKey"]] = new_id
            executed.append({"op": op, "item_key": variables["itemKey"], "item_id": new_id})
            continue
        if op == "addProjectV2DraftIssue":
            data = client.graphql(
                MUTATION_ADD_DRAFT,
                {
                    "projectId": project_id,
                    "title": variables["title"],
                    "body": variables.get("body"),
                },
            )
            new_id = ((data.get("addProjectV2DraftIssue") or {}).get("projectItem") or {}).get(
                "id"
            )
            if new_id:
                item_ids[variables["itemKey"]] = new_id
            executed.append({"op": op, "item_key": variables["itemKey"], "item_id": new_id})
            continue
        if op in ("updateProjectV2ItemFieldValue", "clearProjectV2ItemFieldValue"):
            item_key = variables.get("itemKey")
            item_id = variables.get("itemId") or (item_ids.get(item_key) if item_key else None)
            if not item_id:
                raise GitHubError(f"{op}: no item id for item key {item_key!r}")
            field_name = variables["field"]
            field_meta = fields_meta.get(field_name)
            if not field_meta or not field_meta.get("id"):
                raise GitHubError(f"{op}: no field id for {field_name!r}")
            if op == "clearProjectV2ItemFieldValue":
                client.graphql(
                    MUTATION_CLEAR_VALUE,
                    {
                        "projectId": project_id,
                        "itemId": item_id,
                        "fieldId": field_meta["id"],
                    },
                )
                executed.append({"op": op, "item_key": item_key, "field": field_name})
                continue
            spec_type = next(
                (s["data_type"] for s in FIELD_SPECS if s["name"] == field_name), "TEXT"
            )
            value = _field_value_payload(spec_type, variables.get("value"), field_meta)
            client.graphql(
                MUTATION_SET_VALUE,
                {
                    "projectId": project_id,
                    "itemId": item_id,
                    "fieldId": field_meta["id"],
                    "value": value,
                },
            )
            executed.append({"op": op, "item_key": item_key, "field": field_name})
            continue
        raise GitHubError(f"unknown sync mutation {op!r}")
    return {"project_id": project_id, "executed": executed, "changed": bool(executed)}


# --------------------------------------------------------------------------- CLI helpers


def _read_json(path: str | Path) -> Any:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def _print(payload: Any, as_json: bool) -> None:
    print(json.dumps(payload, indent=2, sort_keys=True))


def _sync_live(
    args: argparse.Namespace,
    record: dict[str, Any],
    token: str,
) -> int:
    client = GitHubClient(args.repo, token)
    try:
        issues = _read_json(args.issues) if args.issues else None
        prs = _read_json(args.prs) if args.prs else None
        if issues is None or prs is None:
            fetched_issues, fetched_prs = fetch_issues_and_prs(client)
            issues = fetched_issues if issues is None else issues
            prs = fetched_prs if prs is None else prs
        keys = [args.project] if args.project else None
        bundle = project_board_bundle(
            record, issues, prs, keys=keys, mode=args.mode, repo=args.repo
        )
        owner_login = args.owner_login or args.repo.split("/", 1)[0]
        owner = _resolve_owner(client, owner_login, args.owner_kind)
        boards = (
            [single_board_from_bundle(bundle)]
            if args.mode == "programme"
            else list(bundle.get("boards") or [])
        )
        reports: list[dict[str, Any]] = []
        for board in boards:
            desired = (
                desired_board(bundle=bundle)
                if args.mode == "programme"
                else desired_board(board=board)
            )
            existing = None
            project_id = None
            match = next(
                (p for p in owner["projects"] if p.get("title") == desired["name"]), None
            )
            if match is not None:
                project_id = match.get("id")
                node = _fetch_project_node(client, project_id)
                existing = existing_state_from_graphql(node)
            plan = build_sync_plan(
                desired, existing=existing, project_id=project_id, owner=owner_login
            )
            _require_project_create(owner, plan, owner_login)
            if args.dry_run or plan["errors"]:
                reports.append(plan)
                continue
            if not args.project and args.mode == "programme":
                pass  # programme board is one board, handled below
            result = execute_sync(client, plan, owner_id=owner["id"], existing=existing)
            reports.append({"plan": plan, "executed": result})
            if args.mode == "programme":
                break
        payload = {
            "schema": SYNC_SCHEMA,
            "mode": args.mode,
            "repo": args.repo,
            "owner": owner_login,
            "dry_run": bool(args.dry_run),
            "boards": reports,
        }
        _print(payload, True)
        errors = [r for r in reports if r.get("errors")]
        return 1 if errors else 0
    except PermissionError as error:
        print(str(error), file=sys.stderr)
        return 2
    except GitHubError as error:
        message = str(error)
        if "Projects" in message or "project" in message.lower():
            print(f"project_board: GitHub API refused the request: {message}", file=sys.stderr)
        else:
            print(f"project_board: GitHub API failed: {message}", file=sys.stderr)
        return 2
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"project_board: {error}", file=sys.stderr)
        return 2


def _self_test() -> int:
    wp_id = "01a20255-b2e2-70b9-89e9-e0ad09906d65"
    record = {
        "tranches": [{"id": "t2", "number": 2, "state": "authorised"}],
        "projects": [{"id": "p1", "key": "T1", "name": "Smoke", "status": "active",
                      "meta": {"tranche": 2}}],
        "wbs_nodes": [
            {"id": wp_id, "project_id": "p1", "kind": "work_package", "title": "smoke",
             "status": "open", "scenarios": ["S.1"], "acceptance": ["smoke passes"]}
        ],
        "project_baselines": [],
        "wbs_dependencies": [],
    }
    bundle = project_board_bundle(record, [], [], mode="projects", repo="o/r")
    board = bundle["boards"][0]
    item = board["items"][0]
    if item["fields"]["State"] != "Ready" or item["fields"]["Status"] != "Ready":
        print("FAIL: self-test expected State/Status Ready", file=sys.stderr)
        return 1
    if item["fields"]["Owner"] is not None:
        print("FAIL: self-test expected no owner", file=sys.stderr)
        return 1
    if item["fields"]["Acceptance"] != "smoke passes; 0/1 scenarios":
        print(f"FAIL: self-test acceptance {item['fields']['Acceptance']!r}", file=sys.stderr)
        return 1
    plan = build_sync_plan(desired_board(board=board))
    if not plan["changed"] or plan["project"]["action"] != "create":
        print("FAIL: self-test expected a create plan", file=sys.stderr)
        return 1
    result = existing_state(
        {
            "id": "PVT_x",
            "title": board["name"],
            "public": False,
            "fields": {},
            "items": [],
        }
    )
    plan2 = build_sync_plan(desired_board(board=board), result, project_id="PVT_x")
    if not plan2["changed"]:
        print("FAIL: self-test expected field/item creation", file=sys.stderr)
        return 1
    print("project_board: self-test passed")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__.splitlines()[0], formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--record", metavar="DIR_OR_JSON", help="programme snapshot or record JSON")
    parser.add_argument("--plan", metavar="FILE", help="A3 remediation plan JSON")
    parser.add_argument("--project", metavar="KEY", help="one project key or id")
    parser.add_argument("--mode", choices=("projects", "programme"), default="projects")
    parser.add_argument("--issues", metavar="FILE", help="issues JSON array (offline)")
    parser.add_argument("--prs", metavar="FILE", help="pull requests JSON array (offline)")
    parser.add_argument("--repo", metavar="OWNER/NAME", help="repository for PR links and sync")
    parser.add_argument("--sync", action="store_true", help="sync boards to GitHub Projects v2")
    parser.add_argument("--dry-run", action="store_true", help="print the sync plan, write nothing")
    parser.add_argument("--sync-plan", action="store_true", help="offline sync plan from files")
    parser.add_argument("--board-file", metavar="FILE", help="projection JSON for --sync-plan")
    parser.add_argument("--existing", metavar="FILE", help="existing Projects v2 state JSON")
    parser.add_argument("--project-id", metavar="ID", help="existing project node id")
    parser.add_argument("--owner-login", metavar="LOGIN", help="org or user owning the boards")
    parser.add_argument("--owner-kind", choices=("org", "user"), default="org")
    parser.add_argument("--token-env", default=TOKEN_ENV, help="env var holding the token")
    parser.add_argument("--json", action="store_true", help="machine-readable JSON output")
    parser.add_argument("--self-test", action="store_true", help="run the in-module smoke check")
    args = parser.parse_args(argv)
    if args.self_test:
        return _self_test()
    if args.sync_plan:
        try:
            if not args.board_file:
                print("project_board: --sync-plan needs --board-file", file=sys.stderr)
                return 2
            payload = _read_json(args.board_file)
            existing = _read_json(args.existing) if args.existing else None
            if "boards" in payload or payload.get("mode") == "programme":
                desired = desired_board(bundle=payload)
            else:
                desired = desired_board(board=payload)
            plan = build_sync_plan(
                desired, existing=existing, project_id=args.project_id, owner=args.owner_login
            )
        except (OSError, ValueError, json.JSONDecodeError) as error:
            print(f"project_board: {error}", file=sys.stderr)
            return 2
        _print(plan, args.json)
        return 1 if plan.get("errors") else 0
    if args.sync:
        if not args.repo:
            print("project_board: --sync needs --repo OWNER/NAME", file=sys.stderr)
            return 2
        token = os.environ.get(args.token_env, "").strip()
        if not token:
            print(TOKEN_REQUIREMENT, file=sys.stderr)
            return 2
        record_path = args.record
        plan_path = args.plan
        if record_path is None and plan_path is None:
            plan_path = DEFAULT_PLAN
        try:
            record = load_board_record(record_path, plan_path)
        except (OSError, ValueError, json.JSONDecodeError) as error:
            print(f"project_board: {error}", file=sys.stderr)
            return 2
        return _sync_live(args, record, token)
    try:
        if args.record is None and args.plan is None:
            plan_path = DEFAULT_PLAN
            if not Path(plan_path).is_file():
                print(
                    "project_board: give --record and/or --plan (default A3 plan not found)",
                    file=sys.stderr,
                )
                return 2
            record = load_board_record(None, plan_path)
        else:
            record = load_board_record(args.record, args.plan)
        issues = _read_json(args.issues) if args.issues else []
        prs = _read_json(args.prs) if args.prs else []
        keys = [args.project] if args.project else None
        bundle = project_board_bundle(
            record, issues, prs, keys=keys, mode=args.mode, repo=args.repo
        )
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"project_board: {error}", file=sys.stderr)
        return 2
    _print(bundle, args.json)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
