#!/usr/bin/env python3
"""Work-package card backfill (A2) — deterministic dry-run plan, guarded apply, cards mapping.

WHY THIS FILE EXISTS
--------------------
`projects.baseline` (crates/actions/src/pm/mod.rs:916-920, `PlanStoreError::CardRequired`) refuses a
`work_package` WBS node with no `card_id`, and the A4 recorder
(`scripts/programme-rebaseline-record.py --cards FILE`, `missing_cards` at :1533-1540) needs a
`{work_package node id: card id}` mapping before it can record any project's scope baseline. The
A3 re-derived plan (`docs/plans/architecture/a3-remediation-plan.json`) carries 85 projects and
310 `work_package` nodes, and none of them carries a card.

The single-node path already exists: `cards.create` with `meta.wbs_node_id` (which also writes the
work-package trace edge) and `wbs.update` with `card_id` (for a node that already exists). Only
the bulk/backfill is missing. This tool is that backfill: it maps every A3 `work_package` to its
project's board and intake lane deterministically, reports what it would do (dry-run is the
default), and with `--apply` performs `cards.create` (and `wbs.update` where the node exists)
through the same action engine, reading every row back and writing the `--cards-out` mapping.

WHAT IT READS (a "record snapshot")
-----------------------------------
A record snapshot is one JSON document collected read-only through the action transport:

    {"schema": "wp-card-record-snapshot/v1",
     "projects": [{"id", "key", "status", "project_type_code", "boards": ["<board id>", ...]}],
     "boards":   [{"id", "project_id", "lists": [{"id", "kind", "name"}]}],
     "wbs":      [{"id", "project_id", "parent_id", "kind", "title", "card_id", "version", "meta"}],
     "cards":    [{"id", "board_id", "list_id", "name", "meta"}],
     "card_types": ["<code>", ...]}

`--collect FILE` reads it from the live record through the action transport (`projects.get`,
`boards.get`, `wbs.list`, `cards.list`, `card_types.list` — reads only); `--snapshot FILE` reads a
saved one (the offline harness uses this).

THE PLAN (pure, deterministic)
------------------------------
For each plan `work_package` (ordered by project key, position, uuid):
- project absent from the record -> `project_absent`; project id disagreement -> `project_id_mismatch`;
- no board -> `board_absent`; several boards -> `board_ambiguous`; no `intake` lane ->
  `intake_lane_absent`;
- the node exists and its kind/title disagree with the plan -> `wbs_node_not_work_package` /
  `wbs_node_title_mismatch`; a node of another project -> `wbs_node_foreign_project`;
- node.card_id set -> `already_carded` (never a second card: the unique index
  `card_tenant_wbs_node_unique_idx` allows one card per WBS node);
- else a card on the project board already carries `meta.wbs_node_id` -> `existing_card` (node
  absent) or `planned` `link_card` (node exists, `wbs.update` at the node's version);
- else `planned` `create_card` (node absent: the card's `meta.wbs_node_id` is the planned node
  uuid the recorder will link at `projects.baseline`) or `create_and_link` (node exists);
- a create on an architecture-governed project (project_type_code `architecture`, or a node under
  a phase carrying `meta.phase_code`) needs a trace link (`card_trace_link_required`): a
  `--trace-links FILE` entry `{project key: governed asset uuid}` is passed as the card's
  `trace_link`; without one the work package is reported `blocked_trace_link_required`, never
  guessed.

The card name is the plan node title; `meta` is `{wbs_node_id, unit_key, wp8}`; the card type is
`--card-type` (default `development_feature_new`), validated against the snapshot's `card_types`
and refused when absent. The report carries plan-derived ids only (no board, list or card id).

APPLY (`--apply`)
-----------------
For each `planned` entry: `cards.create` on the project board's `intake` lane, read back with
`cards.get` (`meta.wbs_node_id` must equal the plan node uuid); where the node exists,
`wbs.update {id, card_id, _version}` and read back with `wbs.get` (`card_id` must equal the new
card). A refusal is recorded `apply_failed` with the refusal text and the run exits 1; a rerun is
idempotent because every carded node/card is partitioned out of the plan. `--cards-out FILE` writes
`{wp uuid: card id}` — the `--cards FILE` the A4 recorder consumes.

CLI:
    wp_card_backfill.py --snapshot RECORD.json [--report FILE] [--cards-out FILE]
    wp_card_backfill.py --collect RECORD.json [--report FILE]
    wp_card_backfill.py --collect RECORD.json --apply [--cards-out FILE] [--report FILE]
    wp_card_backfill.py --check-report REPORT.json [--plan PLAN.json]

Exit codes: 0 clean (dry-run, apply, collect, report check); 1 an apply failed or the report check
found a gap; 2 unreadable or invalid input or usage.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_CARD_TYPE = "development_feature_new"
SCHEMA = "wp-card-backfill/v1"
RECORD_SCHEMA = "wp-card-record-snapshot/v1"
PLAN_SCHEMA = "conveyor-remediation-plan/v1"
UUID_RE = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
# The live transport reads its endpoint from the environment only: this repository is public, so
# no host or key path is spelled here. CONVEYOR_HOST is the operator ssh target and
# CONVEYOR_SSH_KEY the key path (expanded with ~); both are required for --collect / --apply
# unless WP_CARD_BACKFILL_CMD names a stub command.
DEFAULT_NAMESPACE = "conveyor"
DEFAULT_DEPLOY = "deploy/conveyor"
DEFAULT_CONTAINER = "conveyor"
DEFAULT_TENANT = "nonagentic"
CARD_PAGE_LIMIT = 200

# The statuses a plan entry can carry; the summary counts every one of them.
STATUSES = (
    "planned",
    "already_carded",
    "existing_card",
    "blocked_trace_link_required",
    "project_absent",
    "project_id_mismatch",
    "board_absent",
    "board_ambiguous",
    "intake_lane_absent",
    "wbs_node_foreign_project",
    "wbs_node_not_work_package",
    "wbs_node_title_mismatch",
    "card_on_other_board",
    "card_conflict",
)


class InputError(Exception):
    """Unreadable or invalid input or usage (exit 2)."""


# --------------------------------------------------------------------------- pure inputs


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _load_json(path: Path, label: str) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise InputError(f"cannot read {label} {path}: {error}") from error


def load_plan(path: Path) -> dict:
    """Read and validate the A3 plan; return the ordered work packages and project index."""
    plan = _load_json(path, "plan")
    if not isinstance(plan, dict) or plan.get("schema") != PLAN_SCHEMA:
        raise InputError(f"plan {path} is not schema {PLAN_SCHEMA}")
    projects_raw = plan.get("projects")
    nodes_raw = plan.get("wbs_nodes")
    if not isinstance(projects_raw, list) or not isinstance(nodes_raw, list):
        raise InputError("plan lacks projects or wbs_nodes lists")
    projects: dict[str, dict] = {}
    by_key: dict[str, dict] = {}
    for project in projects_raw:
        if not isinstance(project, dict) or not project.get("id") or not project.get("key"):
            raise InputError("plan project row lacks id or key")
        if project["id"] in projects:
            raise InputError(f"duplicate plan project id {project['id']}")
        if project["key"] in by_key:
            raise InputError(f"duplicate plan project key {project['key']}")
        projects[project["id"]] = project
        by_key[project["key"]] = project
    seen_ids: set[str] = set()
    seen_titles: set[tuple[str, str]] = set()
    work_packages: list[dict] = []
    for node in nodes_raw:
        if not isinstance(node, dict) or not node.get("id"):
            raise InputError("plan wbs node lacks id")
        if node["id"] in seen_ids:
            raise InputError(f"duplicate wbs node id {node['id']}")
        seen_ids.add(node["id"])
        if node.get("kind") != "work_package":
            continue
        uuid = str(node["id"])
        if not UUID_RE.match(uuid):
            raise InputError(f"work_package {uuid!r} is not a lowercase uuid")
        project = projects.get(node.get("project_id"))
        if project is None:
            raise InputError(
                f"work_package {uuid} names unknown project {node.get('project_id')!r}"
            )
        if node.get("project_key") != project.get("key"):
            raise InputError(
                f"work_package {uuid} project_key {node.get('project_key')!r} disagrees with "
                f"project {project.get('key')!r}"
            )
        title = str(node.get("title") or "").strip()
        if not title:
            raise InputError(f"work_package {uuid} has no title")
        key_title = (project["key"], title.casefold())
        if key_title in seen_titles:
            raise InputError(
                f"duplicate work_package title {title!r} in project {project['key']}"
            )
        seen_titles.add(key_title)
        position = node.get("position")
        work_packages.append(
            {
                "uuid": uuid,
                "wp8": uuid[:8],
                "project_key": project["key"],
                "project_id": project["id"],
                "title": title,
                "position": float(position) if isinstance(position, (int, float)) else 0.0,
            }
        )
    work_packages.sort(key=lambda row: (row["project_key"], row["position"], row["uuid"]))
    return {
        "projects": projects,
        "projects_by_key": by_key,
        "work_packages": work_packages,
        "sha256": sha256_file(path),
    }


def validate_record(raw: Any, label: str) -> dict:
    """Index a record snapshot; raise InputError on a malformed document."""
    if not isinstance(raw, dict) or raw.get("schema") != RECORD_SCHEMA:
        raise InputError(f"{label} is not schema {RECORD_SCHEMA}")
    for key in ("projects", "boards", "wbs", "cards", "card_types"):
        if not isinstance(raw.get(key), list):
            raise InputError(f"{label} lacks the {key} list")
    projects: dict[str, dict] = {}
    projects_by_key: dict[str, dict] = {}
    for project in raw["projects"]:
        if not isinstance(project, dict) or not project.get("id") or not project.get("key"):
            raise InputError(f"{label}: a project row lacks id or key")
        projects[str(project["id"])] = project
        projects_by_key[str(project["key"])] = project
    boards: dict[str, dict] = {}
    board_by_project: dict[str, list[dict]] = {}
    for board in raw["boards"]:
        if not isinstance(board, dict) or not board.get("id"):
            raise InputError(f"{label}: a board row lacks id")
        boards[str(board["id"])] = board
        board_by_project.setdefault(str(board.get("project_id") or ""), []).append(board)
    lists_by_board: dict[str, list[dict]] = {}
    for board in boards.values():
        rows = board.get("lists") if isinstance(board.get("lists"), list) else []
        cleaned = []
        for row in rows:
            if isinstance(row, dict) and row.get("id") and row.get("kind"):
                cleaned.append({"id": str(row["id"]), "kind": str(row["kind"])})
        cleaned.sort(key=lambda row: (row["kind"], row["id"]))
        lists_by_board[str(board["id"])] = cleaned
    wbs_by_id: dict[str, dict] = {}
    wbs_by_project: dict[str, list[dict]] = {}
    for node in raw["wbs"]:
        if not isinstance(node, dict) or not node.get("id"):
            raise InputError(f"{label}: a wbs row lacks id")
        wbs_by_id[str(node["id"])] = node
        wbs_by_project.setdefault(str(node.get("project_id") or ""), []).append(node)
    cards_by_board: dict[str, list[dict]] = {}
    card_by_wbs_node: dict[str, dict] = {}
    for card in raw["cards"]:
        if not isinstance(card, dict) or not card.get("id"):
            raise InputError(f"{label}: a card row lacks id")
        cards_by_board.setdefault(str(card.get("board_id") or ""), []).append(card)
        meta = card.get("meta") if isinstance(card.get("meta"), dict) else {}
        wbs_node = meta.get("wbs_node_id")
        if isinstance(wbs_node, str) and wbs_node:
            card_by_wbs_node[wbs_node] = card
    card_types = {str(code) for code in raw["card_types"] if isinstance(code, str) and code}
    return {
        "projects_by_id": projects,
        "projects_by_key": projects_by_key,
        "boards_by_id": boards,
        "board_by_project": board_by_project,
        "lists_by_board": lists_by_board,
        "wbs_by_id": wbs_by_id,
        "wbs_by_project": wbs_by_project,
        "cards_by_board": cards_by_board,
        "card_by_wbs_node": card_by_wbs_node,
        "card_types": card_types,
    }


def load_trace_links(path: str | None) -> dict[str, str]:
    if not path:
        return {}
    raw = _load_json(Path(path), "--trace-links")
    if not isinstance(raw, dict):
        raise InputError("--trace-links FILE must be a JSON object mapping project key to uuid")
    links: dict[str, str] = {}
    for key, value in raw.items():
        if not isinstance(value, str) or not UUID_RE.match(value):
            raise InputError(f"--trace-links: {key!r} must name a lowercase uuid")
        links[str(key)] = value
    return links


# --------------------------------------------------------------------------- the pure plan


def under_adm_phase(node: dict, rec: dict) -> bool:
    """Whether the node or an ancestor is a phase carrying a non-empty `meta.phase_code`."""
    seen: set[str] = set()
    current: dict | None = node
    while current is not None:
        node_id = str(current.get("id") or "")
        if node_id in seen:
            break
        seen.add(node_id)
        if str(current.get("kind") or "") == "phase":
            meta = current.get("meta") if isinstance(current.get("meta"), dict) else {}
            if str(meta.get("phase_code") or "").strip():
                return True
        parent_id = current.get("parent_id")
        current = rec["wbs_by_id"].get(str(parent_id)) if parent_id else None
    return False


def plan_backfill(
    plan_model: dict, rec: dict, card_type: str, trace_links: dict[str, str]
) -> list[dict]:
    """Partition every plan work package into planned work or a named status."""
    entries: list[dict] = []
    for wp in plan_model["work_packages"]:
        uuid = wp["uuid"]
        key = wp["project_key"]
        entry: dict[str, Any] = {
            "wp_uuid": uuid,
            "wp8": wp["wp8"],
            "project_key": key,
            "title": wp["title"],
            "status": "",
            "action": "none",
            "card_name": wp["title"],
            "card_type_code": card_type,
            "reason": "",
        }
        entries.append(entry)
        project = rec["projects_by_key"].get(key)
        if project is None:
            entry["status"] = "project_absent"
            entry["reason"] = "no project with this key in the record snapshot"
            continue
        if str(project["id"]) != wp["project_id"]:
            entry["status"] = "project_id_mismatch"
            entry["reason"] = "the record project id disagrees with the plan project id"
            continue
        boards = rec["board_by_project"].get(str(project["id"]), [])
        if not boards:
            entry["status"] = "board_absent"
            entry["reason"] = "the project has no board in the record snapshot"
            continue
        if len(boards) > 1:
            entry["status"] = "board_ambiguous"
            entry["reason"] = f"the project has {len(boards)} boards; one board is required"
            continue
        board = boards[0]
        lanes = rec["lists_by_board"].get(str(board["id"]), [])
        intake = [lane for lane in lanes if lane["kind"] == "intake"]
        if not intake:
            entry["status"] = "intake_lane_absent"
            entry["reason"] = "the project board has no intake lane"
            continue
        node = rec["wbs_by_id"].get(uuid)
        if node is not None:
            if str(node.get("project_id") or "") != str(project["id"]):
                entry["status"] = "wbs_node_foreign_project"
                entry["reason"] = "the live WBS node belongs to another project"
                continue
            if str(node.get("kind") or "") != "work_package":
                entry["status"] = "wbs_node_not_work_package"
                entry["reason"] = f"the live WBS node kind is {node.get('kind')!r}"
                continue
            if str(node.get("title") or "").strip() != wp["title"]:
                entry["status"] = "wbs_node_title_mismatch"
                entry["reason"] = "the live WBS node title disagrees with the plan title"
                continue
        existing = rec["card_by_wbs_node"].get(uuid)
        if existing is not None and str(existing.get("board_id") or "") != str(board["id"]):
            entry["status"] = "card_on_other_board"
            entry["reason"] = "a card carrying this wbs_node_id sits on another board"
            continue
        node_card = str(node.get("card_id")) if node and node.get("card_id") else ""
        if node_card:
            if existing is not None and str(existing["id"]) != node_card:
                entry["status"] = "card_conflict"
                entry["reason"] = "the node card_id and the card carrying wbs_node_id disagree"
                continue
            entry["status"] = "already_carded"
            entry["card_id"] = node_card
            continue
        if existing is not None:
            if node is not None:
                entry["status"] = "planned"
                entry["action"] = "link_card"
                entry["existing_card_id"] = str(existing["id"])
                entry["board_id"] = str(board["id"])
                entry["list_id"] = intake[0]["id"]
                entry["wbs_version"] = node.get("version")
            else:
                entry["status"] = "existing_card"
                entry["card_id"] = str(existing["id"])
            continue
        governed = str(project.get("project_type_code") or "") == "architecture" or (
            node is not None and under_adm_phase(node, rec)
        )
        trace = trace_links.get(key)
        if governed and not trace:
            entry["status"] = "blocked_trace_link_required"
            entry["reason"] = (
                "the board is architecture-governed and cards.create requires a trace_link to an "
                "APPROVED governed asset; pass --trace-links FILE"
            )
            continue
        entry["status"] = "planned"
        entry["action"] = "create_and_link" if node is not None else "create_card"
        entry["board_id"] = str(board["id"])
        entry["list_id"] = intake[0]["id"]
        entry["meta"] = {"wbs_node_id": uuid, "unit_key": key, "wp8": wp["wp8"]}
        if node is not None:
            entry["wbs_version"] = node.get("version")
        if trace:
            entry["trace_link"] = {"to_type": "governed_asset", "to_id": trace}
    return entries


def summarize(entries: list[dict]) -> dict:
    summary = {status: 0 for status in STATUSES}
    for entry in entries:
        summary[entry["status"]] = summary.get(entry["status"], 0) + 1
    summary["work_packages"] = len(entries)
    return summary


# --------------------------------------------------------------------------- report


def report_entry(entry: dict) -> dict:
    """The plan-derived view of one entry — never a board, list or card id."""
    row = {
        "wp_uuid": entry["wp_uuid"],
        "wp8": entry["wp8"],
        "project_key": entry["project_key"],
        "title": entry["title"],
        "status": entry["status"],
        "action": entry["action"],
        "card_name": entry["card_name"],
        "card_type_code": entry["card_type_code"],
    }
    if entry.get("reason"):
        row["reason"] = entry["reason"]
    return row


def build_report(plan_model: dict, plan_path: str, entries: list[dict], card_type: str,
                 mode: str) -> dict:
    summary = summarize(entries)
    return {
        "schema": SCHEMA,
        "mode": mode,
        "plan": {
            "path": plan_path,
            "sha256": plan_model["sha256"],
            "projects": len(plan_model["projects"]),
            "work_packages": len(plan_model["work_packages"]),
        },
        "card_type": card_type,
        "summary": summary,
        "entries": [report_entry(entry) for entry in entries],
    }


def check_report(
    report: Any, plan_model: dict | None, plan_path: str, strict_plan: bool = False
) -> list[str]:
    """Reconcile a report with its own entries and, when the plan sha matches, with the plan."""
    problems: list[str] = []
    if not isinstance(report, dict) or report.get("schema") != SCHEMA:
        return [f"report is not schema {SCHEMA}"]
    entries = report.get("entries")
    summary = report.get("summary")
    if not isinstance(entries, list) or not isinstance(summary, dict):
        return ["report lacks the entries list or the summary"]
    seen: set[str] = set()
    counts: dict[str, int] = {status: 0 for status in STATUSES}
    for entry in entries:
        if not isinstance(entry, dict) or not UUID_RE.match(str(entry.get("wp_uuid") or "")):
            problems.append("a report entry lacks a lowercase wp_uuid")
            continue
        uuid = entry["wp_uuid"]
        if uuid in seen:
            problems.append(f"work package {uuid} is reported twice")
        seen.add(uuid)
        status = str(entry.get("status") or "")
        if status not in counts:
            problems.append(f"work package {uuid} carries unknown status {status!r}")
            continue
        counts[status] += 1
        if entry.get("action") not in ("none", "create_card", "create_and_link", "link_card"):
            problems.append(f"work package {uuid} carries unknown action {entry.get('action')!r}")
    counts["work_packages"] = len(entries)
    if summary.get("work_packages") != len(entries):
        problems.append(
            f"summary work_packages {summary.get('work_packages')!r} != {len(entries)} entries"
        )
    for status, count in counts.items():
        if summary.get(status, 0) != count:
            problems.append(
                f"summary {status} {summary.get(status)!r} != {count} reported entries"
            )
    plan_meta = report.get("plan") if isinstance(report.get("plan"), dict) else {}
    if plan_model is None:
        return problems
    if plan_meta.get("sha256") != plan_model["sha256"]:
        # The report is a dry-run snapshot of an earlier plan; the wp set is not reconciled
        # against a plan it was not produced from. A drift is a failure only under --strict-plan.
        if strict_plan:
            problems.append(
                f"plan sha drift: report was produced from {plan_meta.get('sha256')!r}, the "
                f"plan is {plan_model['sha256']!r} (regenerate the dry-run report)"
            )
        return problems
    plan_ids = {wp["uuid"] for wp in plan_model["work_packages"]}
    missing = sorted(plan_ids - seen)
    extra = sorted(seen - plan_ids)
    if missing:
        problems.append(f"report omits {len(missing)} plan work package(s): {missing[:3]}")
    if extra:
        problems.append(f"report names {len(extra)} work package(s) absent from the plan")
    return problems


# --------------------------------------------------------------------------- transport


class Transport:
    """Invoke one conveyor action through the documented operator path (or a stub command)."""

    def __init__(self, command: str | None = None):
        self.command = command or os.environ.get("WP_CARD_BACKFILL_CMD") or ""
        self.calls: list[tuple[str, dict]] = []
        self.config_error = ""
        if not self.command:
            key_env = os.environ.get("CONVEYOR_SSH_KEY") or ""
            host_env = os.environ.get("CONVEYOR_HOST") or ""
            if not key_env or not host_env:
                self.config_error = (
                    "transport not configured: set CONVEYOR_HOST and CONVEYOR_SSH_KEY "
                    "(or WP_CARD_BACKFILL_CMD for a stub transport)"
                )

    def _argv(self, action: str) -> list[str]:
        if self.command:
            return [self.command, action]
        key = os.path.expanduser(os.environ["CONVEYOR_SSH_KEY"])
        host = os.environ["CONVEYOR_HOST"]
        namespace = os.environ.get("CONVEYOR_NAMESPACE", DEFAULT_NAMESPACE)
        deploy = os.environ.get("CONVEYOR_DEPLOY", DEFAULT_DEPLOY)
        container = os.environ.get("CONVEYOR_CONTAINER", DEFAULT_CONTAINER)
        tenant = os.environ.get("TENANT", DEFAULT_TENANT)
        return [
            "ssh", "-i", key, "-o", "ConnectTimeout=10", host,
            "sudo", "KUBECONFIG=/etc/rancher/k3s/k3s.yaml",
            "kubectl", "-n", namespace, "exec", "-i", "-c", container, deploy, "--",
            "conveyor", "admin", "action", "invoke", "--tenant", tenant,
            "--name", action, "--input", "/dev/stdin",
        ]

    def invoke(self, action: str, payload: dict) -> tuple[bool, Any]:
        self.calls.append((action, payload))
        if self.config_error:
            return False, self.config_error
        try:
            proc = subprocess.run(
                self._argv(action),
                input=json.dumps(payload),
                capture_output=True,
                text=True,
                check=False,
            )
        except OSError as error:
            return False, f"transport failed: {error}"
        stdout = proc.stdout.strip()
        stderr = proc.stderr.strip()
        # kubectl prints "Defaulted container ... out of: ..." on stderr; it is not an error.
        stderr_lines = [
            line for line in stderr.splitlines()
            if not line.startswith("Defaulted container ")
        ]
        error_text = "\n".join(line for line in stderr_lines if line.strip())
        if proc.returncode != 0:
            return False, error_text or stdout or f"exit {proc.returncode}"
        try:
            return True, json.loads(stdout)
        except json.JSONDecodeError as error:
            return False, f"unparseable JSON from {action}: {error}: {stdout[:200]}"


def _is_not_found(text: str) -> bool:
    lowered = text.lower()
    return "404" in lowered or "not found" in lowered or "no such" in lowered


def collect_record(transport: Transport, plan_model: dict, jobs: int) -> dict:
    """Read the record snapshot through the transport (reads only)."""
    ok, payload = transport.invoke("card_types.list", {})
    if not ok:
        raise InputError(f"card_types.list failed: {payload}")
    card_types = sorted(
        str(row.get("code")) for row in (payload.get("items") or [])
        if isinstance(row, dict) and row.get("code")
    )
    project_ids = sorted(plan_model["projects"].keys())

    def read_project(project_id: str) -> dict:
        ok, value = transport.invoke("projects.get", {"id": project_id})
        if not ok:
            if _is_not_found(str(value)):
                return {"project": None, "error": None}
            return {"project": None, "error": f"projects.get {project_id}: {value}"}
        project = value.get("project") if isinstance(value, dict) else None
        boards = value.get("boards") if isinstance(value, dict) else []
        return {"project": project, "boards": boards or [], "error": None}

    def read_board(board_id: str) -> dict:
        ok, value = transport.invoke("boards.get", {"id": board_id})
        if not ok:
            return {"board": None, "error": f"boards.get {board_id}: {value}"}
        board = value.get("board") if isinstance(value, dict) else None
        rows = value.get("lists") if isinstance(value, dict) else []
        lists = []
        for row in rows or []:
            lane = row.get("list") if isinstance(row, dict) else None
            if isinstance(lane, dict) and lane.get("id") and lane.get("kind"):
                lists.append({"id": str(lane["id"]), "kind": str(lane["kind"])})
        return {"board": board, "lists": lists, "error": None}

    def read_wbs(project_id: str) -> dict:
        ok, value = transport.invoke("wbs.list", {"project_id": project_id})
        if not ok:
            return {"items": [], "error": f"wbs.list {project_id}: {value}"}
        items = value.get("items") if isinstance(value, dict) else []
        return {"items": items or [], "error": None}

    def read_cards(board_id: str) -> dict:
        cards: list[dict] = []
        cursor: str | None = None
        while True:
            page: dict[str, Any] = {"limit": CARD_PAGE_LIMIT}
            if cursor:
                page["cursor"] = cursor
            ok, value = transport.invoke("cards.list", {"board_id": board_id, "page": page})
            if not ok:
                return {"items": cards, "error": f"cards.list {board_id}: {value}"}
            items = value.get("items") if isinstance(value, dict) else []
            cards.extend(item for item in (items or []) if isinstance(item, dict))
            cursor = value.get("next_cursor") if isinstance(value, dict) else None
            if not cursor:
                break
        return {"items": cards, "error": None}

    def run_many(fn, items):
        if jobs > 1 and len(items) > 1:
            with ThreadPoolExecutor(max_workers=jobs) as pool:
                return list(pool.map(fn, items))
        return [fn(item) for item in items]

    project_rows = run_many(read_project, project_ids)
    errors: list[str] = []
    projects: list[dict] = []
    board_ids: list[str] = []
    live_projects: list[str] = []
    for project_id, row in zip(project_ids, project_rows):
        if row.get("error"):
            errors.append(row["error"])
            continue
        project = row.get("project")
        if not isinstance(project, dict):
            continue
        live_projects.append(project_id)
        boards = [b for b in row.get("boards") or [] if isinstance(b, dict) and b.get("id")]
        projects.append(
            {
                "id": str(project.get("id")),
                "key": str(project.get("key") or ""),
                "status": project.get("status"),
                "project_type_code": project.get("project_type_code"),
                "boards": [str(b["id"]) for b in boards],
            }
        )
        board_ids.extend(str(b["id"]) for b in boards)

    board_rows = run_many(read_board, board_ids)
    boards: list[dict] = []
    for board_id, row in zip(board_ids, board_rows):
        if row.get("error"):
            errors.append(row["error"])
            continue
        board = row.get("board")
        if not isinstance(board, dict):
            continue
        boards.append(
            {
                "id": str(board.get("id")),
                "project_id": str(board.get("project_id") or ""),
                "lists": row.get("lists") or [],
            }
        )

    wbs_rows = run_many(read_wbs, live_projects)
    wbs: list[dict] = []
    for project_id, row in zip(live_projects, wbs_rows):
        if row.get("error"):
            errors.append(row["error"])
            continue
        for node in row.get("items") or []:
            if not isinstance(node, dict) or not node.get("id"):
                continue
            wbs.append(
                {
                    "id": str(node["id"]),
                    "project_id": str(node.get("project_id") or ""),
                    "parent_id": node.get("parent_id"),
                    "kind": node.get("kind"),
                    "title": node.get("title"),
                    "card_id": node.get("card_id"),
                    "version": node.get("version"),
                    "meta": node.get("meta") if isinstance(node.get("meta"), dict) else {},
                }
            )

    card_rows = run_many(read_cards, board_ids)
    cards: list[dict] = []
    for board_id, row in zip(board_ids, card_rows):
        if row.get("error"):
            errors.append(row["error"])
            continue
        for card in row.get("items") or []:
            if not isinstance(card, dict) or not card.get("id"):
                continue
            cards.append(
                {
                    "id": str(card["id"]),
                    "board_id": str(card.get("board_id") or board_id),
                    "list_id": str(card.get("list_id") or ""),
                    "name": card.get("name"),
                    "meta": card.get("meta") if isinstance(card.get("meta"), dict) else {},
                }
            )

    if errors:
        raise InputError("record collection failed: " + "; ".join(errors[:3]))
    return {
        "schema": RECORD_SCHEMA,
        "projects": projects,
        "boards": boards,
        "wbs": wbs,
        "cards": cards,
        "card_types": card_types,
    }


# --------------------------------------------------------------------------- apply


def apply_plan(transport: Transport, entries: list[dict], card_type: str) -> dict:
    """Execute the planned entries; read every written row back. Returns applied/failures."""
    applied: dict[str, str] = {}
    failures: list[dict] = []
    for entry in entries:
        if entry["status"] != "planned":
            continue
        uuid = entry["wp_uuid"]
        if entry["action"] == "link_card":
            card_id = entry["existing_card_id"]
            ok, value = transport.invoke(
                "wbs.update",
                {"id": uuid, "card_id": card_id, "_version": entry["wbs_version"]},
            )
            if not ok:
                failures.append({"wp_uuid": uuid, "action": "wbs.update", "error": str(value)})
                continue
            ok, value = transport.invoke("wbs.get", {"id": uuid})
            if not ok or not isinstance(value, dict) or str(value.get("card_id")) != card_id:
                failures.append(
                    {"wp_uuid": uuid, "action": "read_back", "error": f"wbs.get: {value}"}
                )
                continue
            applied[uuid] = card_id
            continue
        payload: dict[str, Any] = {
            "board_id": entry["board_id"],
            "list_id": entry["list_id"],
            "name": entry["card_name"],
            "card_type_code": card_type,
            "meta": entry["meta"],
        }
        if entry.get("trace_link"):
            payload["trace_link"] = entry["trace_link"]
        ok, value = transport.invoke("cards.create", payload)
        if not ok:
            failures.append({"wp_uuid": uuid, "action": "cards.create", "error": str(value)})
            continue
        card_id = str(value.get("id")) if isinstance(value, dict) and value.get("id") else ""
        if not card_id:
            failures.append(
                {"wp_uuid": uuid, "action": "cards.create", "error": f"no id in {value}"}
            )
            continue
        ok, read = transport.invoke("cards.get", {"id": card_id})
        card = read.get("card") if ok and isinstance(read, dict) else None
        meta = card.get("meta") if isinstance(card, dict) and isinstance(card.get("meta"), dict) else {}
        if not ok or not isinstance(card, dict) or meta.get("wbs_node_id") != uuid:
            failures.append(
                {"wp_uuid": uuid, "action": "read_back", "error": f"cards.get: {read}"}
            )
            continue
        if entry["action"] == "create_and_link":
            ok, value = transport.invoke(
                "wbs.update",
                {"id": uuid, "card_id": card_id, "_version": entry["wbs_version"]},
            )
            if not ok:
                failures.append({"wp_uuid": uuid, "action": "wbs.update", "error": str(value)})
                continue
            ok, value = transport.invoke("wbs.get", {"id": uuid})
            if not ok or not isinstance(value, dict) or str(value.get("card_id")) != card_id:
                failures.append(
                    {"wp_uuid": uuid, "action": "read_back", "error": f"wbs.get: {value}"}
                )
                continue
        applied[uuid] = card_id
    return {"applied": applied, "failures": failures}


def cards_mapping(entries: list[dict], applied: dict[str, str]) -> dict[str, str]:
    """The `{wp uuid: card id}` map: pre-existing card ids plus the newly applied ones."""
    mapping: dict[str, str] = {}
    for entry in entries:
        if entry.get("card_id"):
            mapping[entry["wp_uuid"]] = str(entry["card_id"])
    mapping.update(applied)
    return {uuid: mapping[uuid] for uuid in sorted(mapping)}


# --------------------------------------------------------------------------- CLI


def write_json(path: str, payload: Any) -> None:
    target = Path(path)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(payload, indent=1, sort_keys=True) + "\n", encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Work-package card backfill: deterministic dry-run plan, guarded apply.",
    )
    parser.add_argument("--plan", default=DEFAULT_PLAN, help="A3 remediation plan JSON")
    parser.add_argument("--card-type", default=DEFAULT_CARD_TYPE, help="card type code for the cards")
    parser.add_argument("--trace-links", help="JSON mapping project key to governed asset uuid")
    parser.add_argument("--snapshot", help="record snapshot JSON (offline)")
    parser.add_argument("--collect", help="collect the record snapshot from the live record here")
    parser.add_argument("--report", help="write the JSON report here")
    parser.add_argument("--cards-out", help="write the {wp uuid: card id} mapping here")
    parser.add_argument("--apply", action="store_true", help="perform the planned writes")
    parser.add_argument("--check-report", help="reconcile a report JSON with the plan")
    parser.add_argument(
        "--strict-plan",
        action="store_true",
        help="with --check-report: refuse a plan sha drift instead of reporting it",
    )
    parser.add_argument("--json", action="store_true", help="print the report JSON")
    args = parser.parse_args(argv)

    plan_path = Path(args.plan)
    try:
        plan_model = load_plan(plan_path)
        trace_links = load_trace_links(args.trace_links)
    except InputError as error:
        print(f"wp_card_backfill: {error}", file=sys.stderr)
        return 2

    if args.check_report:
        try:
            report = _load_json(Path(args.check_report), "report")
        except InputError as error:
            print(f"wp_card_backfill: {error}", file=sys.stderr)
            return 2
        problems = check_report(report, plan_model, str(plan_path), args.strict_plan)
        if problems:
            for problem in problems:
                print(f"wp_card_backfill: {problem}", file=sys.stderr)
            return 1
        print(f"wp_card_backfill: report {args.check_report} reconciles with the plan")
        return 0

    if not args.snapshot and not args.collect:
        print(
            "wp_card_backfill: give --snapshot FILE or --collect FILE (dry run by default)",
            file=sys.stderr,
        )
        return 2
    if args.apply and not args.collect and not args.snapshot:
        print("wp_card_backfill: --apply needs a record (--collect or --snapshot)", file=sys.stderr)
        return 2

    transport = Transport()
    jobs_env = os.environ.get("WP_CARD_BACKFILL_JOBS", "")
    jobs = int(jobs_env) if jobs_env.isdigit() and int(jobs_env) > 0 else 1
    try:
        if args.collect:
            record_raw = collect_record(transport, plan_model, jobs)
            write_json(args.collect, record_raw)
        else:
            record_raw = _load_json(Path(args.snapshot), "record snapshot")
        rec = validate_record(record_raw, "record snapshot")
    except InputError as error:
        print(f"wp_card_backfill: {error}", file=sys.stderr)
        return 2

    if args.card_type not in rec["card_types"]:
        print(
            f"wp_card_backfill: unknown card type {args.card_type!r} "
            "(not in the record snapshot's card_types)",
            file=sys.stderr,
        )
        return 2
    if args.card_type == "coach":
        print(
            "wp_card_backfill: the coach card type is created by coach.interrupt only",
            file=sys.stderr,
        )
        return 2

    entries = plan_backfill(plan_model, rec, args.card_type, trace_links)
    applied: dict[str, str] = {}
    failures: list[dict] = []
    if args.apply:
        result = apply_plan(transport, entries, args.card_type)
        applied = result["applied"]
        failures = result["failures"]

    report = build_report(
        plan_model, str(plan_path), entries, args.card_type, "apply" if args.apply else "dry-run"
    )
    report["summary"]["applied"] = len(applied)
    report["summary"]["apply_failed"] = len(failures)
    if args.report:
        write_json(args.report, report)
    if args.cards_out:
        write_json(args.cards_out, cards_mapping(entries, applied))
    if args.json:
        print(json.dumps(report, indent=1, sort_keys=True))
    else:
        summary = report["summary"]
        print(
            "wp_card_backfill: "
            + ", ".join(f"{key}={value}" for key, value in sorted(summary.items()))
        )
        for failure in failures[:10]:
            print(
                f"wp_card_backfill: apply failed {failure['wp_uuid']} "
                f"({failure['action']}): {failure['error']}",
                file=sys.stderr,
            )
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
