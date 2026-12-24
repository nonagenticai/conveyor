#!/usr/bin/env python3
"""The generic programme hierarchy resolver: tranche -> project -> work package.

The programme record already carries the three levels — `programme_tranche`, `project`
(`tranche_id` / legacy `meta.tranche` / `project_tranche_membership`) and `wbs_node`
(`kind='work_package'`, optionally linked to a card) — and the issue registry carries the
GitHub labels that point at them. This module is the one pure, record-driven resolver over both.
Nothing here names a particular programme, project key or tranche number: a caller supplies the
record and its link convention, so a new programme (or a different repository) reuses the same
code without editing it.

The link convention (defaults; all overridable through `LinkConfig`):

- an issue names its **project** by carrying exactly one project-key label (the project's `key`);
  the explicit form `project:<key>` is also accepted and rejects an unknown key;
- the `## Programme` table's `Tranche` value (and, when present, the milestone `T<n>`) must agree
  with that project's tranche in the record;
- an issue names its **work package** by carrying `wp:<wbs-node-uuid>` labels; each suffix must
  be a UUID naming a `wbs_node(kind='work_package')` of that issue's project.

The resolver is a report, never an invention: an unassigned project, a project with no work
packages, a work package with no issue and an issue with no project are named with their count.
A snapshot may carry a pre-derived hierarchy (`msp.hierarchy`, schema `programme-hierarchy/v1`);
the resolver reads its placement facts when present and falls back to the rows otherwise.

CLI:
    python3 scripts/ci/programme_hierarchy.py --record DIR_OR_JSON [--issues ISSUES_JSON]
        [--check] [--audit] [--json|--markdown] [--since YYYY-MM-DD] [--strict]
    python3 scripts/ci/programme_hierarchy.py --self-test

Exit codes: 0 clean / report written, 1 `--check` found a hierarchy violation for an issue
created on/after `--since`, 2 unreadable input or usage error.
"""

from __future__ import annotations

import argparse
import datetime
import json
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

HIERARCHY_SCHEMA = "programme-hierarchy/v1"
DEFAULT_SINCE = "2026-12-22"
UUID_RE = re.compile(
    r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
)
HEADING_RE = re.compile(r"^(#{2,3})\s+(.*?)\s*$")
TABLE_ROW_RE = re.compile(r"^\s*\|(.+)\|\s*$")


@dataclass(frozen=True)
class LinkConfig:
    """How a repository's issues name the programme hierarchy."""

    project_key_prefix: str = "project:"
    wp_label_prefix: str = "wp:"
    tranche_milestone_prefix: str = "T"
    programme_heading: str = "Programme"
    programme_field: str = "Tranche"
    work_package_kind: str = "work_package"
    # Optional issue-label filter (e.g. "unit"); empty means every issue in the registry.
    issue_label: str = ""
    # Reported as gaps only when the caller opts in (the strict forward gate does).
    require_work_package: bool = False
    require_milestone: bool = False


@dataclass
class Gap:
    code: str
    message: str

    def as_dict(self) -> dict[str, str]:
        return {"code": self.code, "message": self.message}


def _list(value: Any) -> list:
    return value if isinstance(value, list) else []


def _str(value: Any) -> str:
    return value if isinstance(value, str) else ("" if value is None else str(value))


def _parse_int(value: Any) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, float) and value.is_integer():
        return int(value)
    if isinstance(value, str):
        text = value.strip().strip("`").strip()
        if re.fullmatch(r"-?\d+", text):
            return int(text)
    return None


def _load_json(path: Path) -> Any:
    with path.open(encoding="utf-8") as handle:
        return json.load(handle)


def _read_paths(paths: Any) -> dict[str, Any]:
    """Load every JSON document the caller named, keyed by its stem."""
    if isinstance(paths, (str, Path)):
        paths = [paths]
    documents: dict[str, Any] = {}
    for raw in paths or []:
        path = Path(str(raw)).expanduser()
        if not path.exists():
            raise FileNotFoundError(str(path))
        if path.is_dir():
            for name in (
                "programme.json",
                "programme-definition.json",
                "msp.json",
                "work.json",
                "issues.json",
                "hierarchy.json",
            ):
                candidate = path / name
                if candidate.exists():
                    documents[candidate.stem] = _load_json(candidate)
        else:
            documents[path.stem] = _load_json(path)
            if path.stem == "programme":
                for sibling in ("programme-definition.json", "msp.json", "work.json", "issues.json"):
                    candidate = path.parent / sibling
                    if candidate.exists() and candidate.stem not in documents:
                        documents[candidate.stem] = _load_json(candidate)
    if not documents:
        raise FileNotFoundError("no programme record JSON was found")
    return documents


def _derived_hierarchy(documents: dict[str, Any]) -> dict[str, Any] | None:
    for section in (
        (documents.get("msp") or {}).get("hierarchy"),
        (documents.get("programme") or {}).get("hierarchy")
        if isinstance(documents.get("programme"), dict)
        else None,
        documents.get("hierarchy"),
    ):
        if isinstance(section, dict):
            return section
    return None


def _labels(issue: dict) -> list[str]:
    names = []
    for label in _list(issue.get("labels")):
        if isinstance(label, str):
            names.append(label)
        elif isinstance(label, dict) and isinstance(label.get("name"), str):
            names.append(label["name"])
    return names


def _tranche_number(row: Any) -> int | None:
    if not isinstance(row, dict):
        return None
    for key in ("number", "tranche", "tranche_number"):
        if key in row:
            parsed = _parse_int(row.get(key))
            if parsed is not None:
                return parsed
    return None


def _milestone_name(issue: dict) -> str:
    milestone = issue.get("milestone")
    if isinstance(milestone, dict):
        return _str(milestone.get("title") or milestone.get("name") or milestone.get("number"))
    if milestone is not None:
        return _str(milestone)
    return ""


def _programme_table(body: str, config: LinkConfig) -> dict[str, str]:
    """The `## Programme` table rows of an issue body (h2 or h3 form)."""
    wanted = config.programme_heading.strip().lower()
    rows: dict[str, str] = {}
    in_section = False
    level = 0
    for line in (body or "").splitlines():
        heading = HEADING_RE.match(line)
        if heading:
            hash_count = len(heading.group(1))
            title = heading.group(2).strip().lower()
            if in_section and hash_count <= level:
                in_section = False
            if not in_section and title == wanted:
                in_section = True
                level = hash_count
            continue
        if not in_section:
            continue
        match = TABLE_ROW_RE.match(line)
        if not match:
            continue
        cells = [cell.strip() for cell in match.group(1).split("|")]
        if len(cells) != 2:
            continue
        key = cells[0].strip("*` ").strip()
        value = cells[1].strip()
        if key and key.lower() != "field" and not set(key) <= set("-: "):
            rows[key] = value
    return rows


def parse_tranche_field(value: str) -> int | None:
    """The tranche number in a `## Programme` Tranche cell, or None for none/pending/blank."""
    text = _str(value).strip().strip("`").strip()
    if not text:
        return None
    lowered = text.lower()
    if lowered.startswith(("none", "pending", "n/a", "—", "-", "–")):
        return None
    # A `#N` reference belongs to an issue, not to a tranche number.
    text = re.sub(r"#\s*\d+", "", text)
    match = re.search(r"(?i)\b(?:t|tranche)?\s*([0-9]+)\b", text)
    return int(match.group(1)) if match else None


def _normalise(documents: dict[str, Any], config: LinkConfig) -> dict[str, Any]:
    programme_doc = documents.get("programme") if isinstance(documents.get("programme"), dict) else {}
    definition = (
        documents.get("programme-definition")
        if isinstance(documents.get("programme-definition"), dict)
        else documents.get("programme_definition")
        if isinstance(documents.get("programme_definition"), dict)
        else {}
    )
    msp = documents.get("msp") if isinstance(documents.get("msp"), dict) else {}
    if not msp and any(key in programme_doc for key in ("tranches", "wbs_nodes", "hierarchy")):
        # A compact record may keep the MSP rows beside the programme rows in one document.
        msp = programme_doc
    work = documents.get("work") if isinstance(documents.get("work"), dict) else {}
    derived = _derived_hierarchy(documents) or {}

    programmes_raw = programme_doc.get("programme")
    programmes = _list(programmes_raw) if isinstance(programmes_raw, list) else (
        [programmes_raw] if isinstance(programmes_raw, dict) else []
    )

    tranches: list[dict] = []
    seen_numbers: set[int] = set()
    for row in _list(msp.get("tranches")) + _list(definition.get("tranches")):
        if not isinstance(row, dict):
            continue
        number = _tranche_number(row)
        if number is None or number in seen_numbers:
            continue
        seen_numbers.add(number)
        tranches.append(
            {
                "id": _str(row.get("id") or f"tranche-{number}"),
                "number": number,
                "name": _str(row.get("name") or f"Tranche {number}"),
                "state": _str(row.get("state") or "planned"),
                "programme_id": _str(row.get("programme_id")),
                "review_at": row.get("review_at"),
                "entry_criteria": row.get("entry_criteria") or row.get("entry") or "",
                "exit_criteria": row.get("exit_criteria") or row.get("exit") or "",
            }
        )
    tranches.sort(key=lambda row: (row["number"], row["id"]))
    tranche_by_id = {row["id"]: row for row in tranches}
    tranche_by_number = {row["number"]: row for row in tranches}

    derived_projects = derived.get("projects") if isinstance(derived.get("projects"), dict) else {}
    projects: list[dict] = []
    for row in _list(programme_doc.get("projects")):
        if not isinstance(row, dict):
            continue
        project_id = _str(row.get("id") or row.get("key"))
        if not project_id:
            continue
        given = derived_projects.get(project_id) if isinstance(derived_projects, dict) else None
        given = given if isinstance(given, dict) else {}
        meta = row.get("meta") if isinstance(row.get("meta"), dict) else {}
        tranche_number = _parse_int(given.get("tranche_number"))
        if tranche_number is None:
            tranche_number = _parse_int(row.get("tranche_number"))
        if tranche_number is None:
            tranche_number = _parse_int(row.get("tranche"))
        if tranche_number is None:
            tranche_number = _parse_int(meta.get("tranche"))
        if tranche_number is None:
            tranche_id = _str(row.get("tranche_id") or given.get("tranche_id"))
            if tranche_id in tranche_by_id:
                tranche_number = tranche_by_id[tranche_id]["number"]
        projects.append(
            {
                "id": project_id,
                "key": _str(row.get("key") or given.get("key") or project_id),
                "name": _str(row.get("name") or given.get("name") or project_id),
                "status": _str(row.get("status") or given.get("status") or ""),
                "programme_id": _str(row.get("programme_id") or given.get("programme_id")),
                "tranche_number": tranche_number,
                "tranche_id": _str(row.get("tranche_id") or given.get("tranche_id")),
                "tranche_source": _str(given.get("tranche_source") or ""),
                "membership_disagreement": bool(given.get("membership_disagreement")),
                "declared_meta_tranche": _parse_int(meta.get("tranche")),
                "meta": meta,
            }
        )
    project_by_id = {row["id"]: row for row in projects}
    project_by_key = {row["key"]: row for row in projects}

    work_packages: list[dict] = []
    seen_nodes: set[str] = set()
    raw_nodes = _list(msp.get("wbs_nodes"))
    if not raw_nodes and isinstance(derived_projects, dict):
        for given in derived_projects.values():
            if isinstance(given, dict):
                for node in _list(given.get("work_packages")):
                    if isinstance(node, dict):
                        raw_nodes.append(
                            {**node, "project_id": node.get("project_id") or given.get("id")}
                        )
    for node in raw_nodes:
        if not isinstance(node, dict):
            continue
        node_id = _str(node.get("id") or node.get("node_id"))
        if not node_id or node_id in seen_nodes:
            continue
        kind = _str(node.get("kind") or config.work_package_kind)
        if kind != config.work_package_kind:
            continue
        seen_nodes.add(node_id)
        work_packages.append(
            {
                "id": node_id,
                "project_id": _str(node.get("project_id")),
                "title": _str(node.get("title") or node.get("name")),
                "status": _str(node.get("status") or "open"),
                "kind": kind,
                "card_id": node.get("card_id"),
                "position": node.get("position"),
            }
        )
    progress = (
        (work.get("progress") if isinstance(work.get("progress"), dict) else {}) or {}
    )

    issues_doc = documents.get("issues")
    if isinstance(issues_doc, dict):
        issues = _list(issues_doc.get("issues"))
    elif isinstance(issues_doc, list):
        issues = issues_doc
    else:
        issues = _list(
            ((programme_doc.get("issue_registry") or {}).get("issues"))
            if isinstance(programme_doc.get("issue_registry"), dict)
            else []
        )

    return {
        "programmes": programmes,
        "tranches": tranches,
        "tranche_by_number": tranche_by_number,
        "projects": projects,
        "project_by_id": project_by_id,
        "project_by_key": project_by_key,
        "work_packages": work_packages,
        "wbs_nodes": _list(msp.get("wbs_nodes")),
        "progress": progress,
        "issues": issues,
        "derived": derived,
    }


def load_record(paths: Any, config: LinkConfig | None = None) -> dict[str, Any]:
    """Load and normalise a snapshot/seed record from one or more paths."""
    config = config or LinkConfig()
    return _normalise(_read_paths(paths), config)


def _gap(gaps: list[Gap], code: str, message: str) -> None:
    gaps.append(Gap(code, message))


def resolve_issue(issue: dict, record: dict[str, Any], config: LinkConfig | None = None) -> dict:
    """Resolve one issue against the record: project, tranche, work packages and gaps."""
    config = config or LinkConfig()
    labels = _labels(issue)
    known_keys = record["project_by_key"]

    project_keys: list[str] = []
    explicit_project_keys: list[str] = []
    for label in labels:
        if label in known_keys and label not in project_keys:
            project_keys.append(label)
        elif label.startswith(config.project_key_prefix):
            explicit_project_keys.append(label[len(config.project_key_prefix):])
            if label[len(config.project_key_prefix):] in known_keys:
                if label[len(config.project_key_prefix):] not in project_keys:
                    project_keys.append(label[len(config.project_key_prefix):])

    gaps: list[Gap] = []
    # An unknown explicit `project:<key>` label is named even when a known project-key label is
    # also present, so the typo is never silently ignored.
    unknown_explicit = [key for key in explicit_project_keys if key not in known_keys]
    if unknown_explicit:
        _gap(gaps, "unknown_project", f"unknown project key: {', '.join(unknown_explicit)}")

    body = issue.get("body")
    has_body = isinstance(body, str) and body.strip() != ""
    field_rows = _programme_table(body if isinstance(body, str) else "", config)
    tranche_value = field_rows.get(config.programme_field, "")
    issue_tranche = parse_tranche_field(tranche_value)
    if has_body and config.programme_field not in field_rows:
        _gap(gaps, "no_programme_field", f"the Programme table has no {config.programme_field} row")

    milestone = _milestone_name(issue)
    milestone_tranche: int | None = None
    if milestone:
        match = re.match(
            rf"(?i)^{re.escape(config.tranche_milestone_prefix)}\s*(\d+)\b", milestone.strip()
        )
        if match:
            milestone_tranche = int(match.group(1))
        elif _parse_int(milestone) is not None:
            milestone_tranche = _parse_int(milestone)

    # A tranche label `T<n>` collides with the tranche project's own key (`T0`..`T20` are both
    # tranche labels and the per-tranche project keys). When an issue carries one or more tranche
    # labels beside exactly one specific project-key label, the `T<n>` labels name the tranche
    # and the other label names the project.
    if len(project_keys) > 1:
        tranche_labels = {
            f"{config.tranche_milestone_prefix}{number}"
            for number in record["tranche_by_number"]
        }
        specific = [key for key in project_keys if key not in tranche_labels]
        if len(specific) == 1:
            project_keys = specific

    project = None
    if len(project_keys) > 1:
        _gap(gaps, "multiple_projects", f"more than one project-key label: {', '.join(project_keys)}")
    elif not project_keys:
        if not explicit_project_keys:
            _gap(gaps, "no_project", "no project-key label")
    else:
        project = known_keys.get(project_keys[0])
        if project is None:
            _gap(gaps, "unknown_project", f"unknown project key: {project_keys[0]}")

    project_id = project["id"] if project else ""
    project_tranche = project["tranche_number"] if project else None

    if project is not None:
        if project_tranche is None:
            _gap(gaps, "no_tranche", f"project {project['key']} has no tranche in the record")
        else:
            if issue_tranche is not None and issue_tranche != project_tranche:
                _gap(
                    gaps,
                    "tranche_mismatch",
                    f"Programme Tranche says {issue_tranche}, project {project['key']} is in tranche {project_tranche}",
                )
            if milestone_tranche is not None and milestone_tranche != project_tranche:
                _gap(
                    gaps,
                    "milestone_mismatch",
                    f"milestone {milestone} does not match project {project['key']} tranche {project_tranche}",
                )
            if config.require_milestone and milestone_tranche is None:
                _gap(
                    gaps,
                    "missing_milestone",
                    f"no milestone {config.tranche_milestone_prefix}{project_tranche}",
                )
        if config.require_work_package and not any(
            label.startswith(config.wp_label_prefix) for label in labels
        ):
            if any(node["project_id"] == project_id for node in record["work_packages"]):
                _gap(
                    gaps,
                    "no_work_package_link",
                    f"project {project['key']} has work packages but the issue carries no {config.wp_label_prefix}<uuid> label",
                )

    node_by_id = {node["id"]: node for node in record["work_packages"]}
    resolved_nodes: list[dict] = []
    for label in labels:
        if not label.startswith(config.wp_label_prefix):
            continue
        suffix = label[len(config.wp_label_prefix):]
        if not suffix:
            _gap(gaps, "empty_wp_label", f"label {label!r} names no work package")
            continue
        if not UUID_RE.match(suffix):
            _gap(gaps, "malformed_wp_label", f"label {label} is not a WBS node UUID")
            continue
        node = node_by_id.get(suffix)
        if node is None:
            _gap(gaps, "unknown_work_package", f"label {label} names no work_package node")
            continue
        if project_id and node["project_id"] != project_id:
            _gap(
                gaps,
                "foreign_work_package",
                f"label {label} belongs to project {node['project_id']}, not {project_id}",
            )
            continue
        if node["id"] not in [row["id"] for row in resolved_nodes]:
            resolved_nodes.append(node)

    if project is not None and project.get("membership_disagreement"):
        _gap(
            gaps,
            "membership_disagreement",
            f"project {project['key']} membership disagrees with its legacy tranche reference",
        )

    return {
        "number": issue.get("number"),
        "title": _str(issue.get("title")),
        "state": _str(issue.get("state")).upper(),
        "state_reason": _str(issue.get("stateReason") or issue.get("state_reason")).upper(),
        "created_at": issue.get("createdAt") or issue.get("created_at"),
        "project_keys": project_keys,
        "project": project,
        "tranche_number": project_tranche,
        "issue_tranche_number": issue_tranche,
        "milestone_tranche_number": milestone_tranche,
        "work_package_ids": [node["id"] for node in resolved_nodes],
        "work_packages": resolved_nodes,
        "gaps": [gap.as_dict() for gap in gaps],
        "gap_codes": [gap.code for gap in gaps],
    }


def _project_tranche_label(project: dict) -> str:
    return "" if project["tranche_number"] is None else str(project["tranche_number"])


def _phase_of(row: dict) -> str:
    state = row.get("state") or ""
    if state == "CLOSED":
        return "Not planned" if row.get("state_reason") == "NOT_PLANNED" else "Completed"
    if state == "OPEN":
        return "Open"
    return state.title() if state else "Unknown"


def build_hierarchy(
    record: dict[str, Any], issues: Any = (), config: LinkConfig | None = None
) -> dict[str, Any]:
    """Build the tranche -> project -> work package tree with gaps and honest counts."""
    config = config or LinkConfig()
    issue_rows = _list(issues) if issues else record.get("issues", [])
    if config.issue_label:
        issue_rows = [
            issue
            for issue in issue_rows
            if isinstance(issue, dict) and config.issue_label in _labels(issue)
        ]
    resolved = [resolve_issue(issue, record, config) for issue in issue_rows]
    for row in resolved:
        row["phase"] = _phase_of(row)

    nodes_by_project: dict[str, list[dict]] = {}
    for node in record["work_packages"]:
        nodes_by_project.setdefault(node["project_id"], []).append(node)
    for nodes in nodes_by_project.values():
        nodes.sort(key=lambda node: (_parse_int(node.get("position")) if node.get("position") is not None else 0, node["id"]))

    issues_by_node: dict[str, list[dict]] = {}
    project_issues: dict[str, list[dict]] = {}
    for row in resolved:
        project = row["project"]
        if not project:
            continue
        project_issues.setdefault(project["id"], []).append(row)
        for node_id in row["work_package_ids"]:
            issues_by_node.setdefault(node_id, []).append(row)

    progress_projects = (record.get("progress") or {}).get("project") or {}

    project_entries: list[dict] = []
    by_tranche: dict[int, list[dict]] = {}
    unassigned: list[dict] = []
    for project in sorted(record["projects"], key=lambda row: (row["key"], row["id"])):
        nodes = nodes_by_project.get(project["id"], [])
        wp_rows = []
        for node in nodes:
            linked = issues_by_node.get(node["id"], [])
            wp_rows.append(
                {
                    "id": node["id"],
                    "title": node["title"],
                    "status": node["status"],
                    "accepted": node["status"] == "accepted",
                    "card_id": node["card_id"],
                    "kind": node["kind"],
                    "issues": [
                        {
                            "number": row["number"],
                            "title": row["title"],
                            "phase": row["phase"],
                            "state": row["state"],
                            "state_reason": row["state_reason"],
                        }
                        for row in linked
                    ],
                    "gap": None if linked else "no_issue",
                }
            )
        accepted = sum(1 for node in wp_rows if node["accepted"])
        progress_entry = progress_projects.get(project["id"]) if isinstance(progress_projects, dict) else None
        p_gaps: list[Gap] = []
        if project["tranche_number"] is None:
            _gap(p_gaps, "no_tranche", "project has no tranche")
        elif project["tranche_number"] not in record["tranche_by_number"]:
            _gap(p_gaps, "undeclared_tranche", f"tranche {project['tranche_number']} is not declared in the record")
        if not wp_rows:
            _gap(p_gaps, "no_work_packages", "project has no WBS work_package nodes")
        if project.get("membership_disagreement"):
            _gap(p_gaps, "membership_disagreement", "membership disagrees with the legacy tranche reference")
        missing_issue_count = sum(1 for node in wp_rows if node["gap"])
        if missing_issue_count:
            _gap(
                p_gaps,
                "work_package_without_issue",
                f"{missing_issue_count} work package(s) have no linked issue",
            )
        entry = {
            "id": project["id"],
            "key": project["key"],
            "name": project["name"],
            "status": project["status"],
            "programme_id": project["programme_id"],
            "tranche_number": project["tranche_number"],
            "tranche_id": project["tranche_id"],
            "tranche_source": project["tranche_source"],
            "membership_disagreement": project["membership_disagreement"],
            "work_packages": wp_rows,
            "work_package_counts": {
                "accepted": accepted,
                "open": sum(1 for node in wp_rows if node["status"] == "open"),
                "cancelled": sum(1 for node in wp_rows if node["status"] == "cancelled"),
                "total": len(wp_rows),
            },
            "progress": progress_entry if wp_rows else None,
            "measured": progress_entry is not None and bool(wp_rows),
            "issues": [
                {"number": row["number"], "title": row["title"], "phase": row["phase"]}
                for row in project_issues.get(project["id"], [])
            ],
            "gaps": [gap.as_dict() for gap in p_gaps],
            "gap_codes": [gap.code for gap in p_gaps],
        }
        project_entries.append(entry)
        number = project["tranche_number"]
        if number is None or number not in record["tranche_by_number"]:
            unassigned.append(entry)
        else:
            by_tranche.setdefault(number, []).append(entry)

    tranche_entries = []
    for tranche in record["tranches"]:
        members = by_tranche.get(tranche["number"], [])
        wp_total = sum(p["work_package_counts"]["total"] for p in members)
        wp_accepted = sum(p["work_package_counts"]["accepted"] for p in members)
        tranche_entries.append(
            {
                **tranche,
                "projects": [
                    {
                        "id": p["id"],
                        "key": p["key"],
                        "name": p["name"],
                        "status": p["status"],
                        "tranche_number": p["tranche_number"],
                        "work_package_counts": p["work_package_counts"],
                        "progress": p["progress"],
                        "measured": p["measured"],
                        "gaps": p["gaps"],
                        "gap_codes": p["gap_codes"],
                    }
                    for p in members
                ],
                "project_count": len(members),
                "work_package_counts": {
                    "accepted": wp_accepted,
                    "total": wp_total,
                    "open": sum(p["work_package_counts"]["open"] for p in members),
                    "cancelled": sum(p["work_package_counts"]["cancelled"] for p in members),
                },
            }
        )

    gap_counts: dict[str, int] = {}
    gap_samples: dict[str, list] = {}
    for row in resolved:
        for code in row["gap_codes"]:
            gap_counts[code] = gap_counts.get(code, 0) + 1
            gap_samples.setdefault(code, [])
            if row.get("number") is not None and len(gap_samples[code]) < 10:
                gap_samples[code].append(row["number"])
    for project in project_entries:
        codes = set(project["gap_codes"])
        for code in codes - {"work_package_without_issue"}:
            gap_counts[code] = gap_counts.get(code, 0) + 1
            gap_samples.setdefault(code, [])
            if len(gap_samples[code]) < 10:
                gap_samples[code].append(project["key"])
        missing_issue_count = sum(1 for node in project["work_packages"] if node["gap"])
        if missing_issue_count:
            code = "work_package_without_issue"
            gap_counts[code] = gap_counts.get(code, 0) + missing_issue_count
            gap_samples.setdefault(code, [])
            if len(gap_samples[code]) < 10:
                gap_samples[code].append(project["key"])

    return {
        "schema": HIERARCHY_SCHEMA,
        "tranches": tranche_entries,
        "unassigned": {"project_count": len(unassigned), "projects": unassigned},
        "projects": project_entries,
        "issues": resolved,
        "totals": {
            "tranches": len(record["tranches"]),
            "projects": len(record["projects"]),
            "work_packages": len(record["work_packages"]),
            "work_packages_accepted": sum(1 for node in record["work_packages"] if node["status"] == "accepted"),
            "unassigned_projects": len(unassigned),
            "issues": len(resolved),
        },
        "gaps": {
            "counts": dict(sorted(gap_counts.items())),
            "samples": {key: gap_samples[key] for key in sorted(gap_samples)},
        },
    }


def audit(
    record: dict[str, Any], issues: Any = (), config: LinkConfig | None = None
) -> dict[str, Any]:
    """The full hierarchy audit: tree, totals, gap counts and per-issue resolution."""
    tree = build_hierarchy(record, issues, config)
    return {
        "schema": HIERARCHY_SCHEMA,
        "tree": tree,
        "totals": tree["totals"],
        "gaps": tree["gaps"],
    }


def check_violations(tree: dict[str, Any], since: str = DEFAULT_SINCE) -> list[str]:
    """Issue-level hierarchy gaps for issues with a creation date on/after `since`.

    Forward-only: an issue whose creation date the record does not carry is never made a
    violation by a rule it may predate.
    """
    violations: list[str] = []
    for row in tree.get("issues", []):
        created = row.get("created_at")
        if not created:
            # Forward-only: an issue whose creation date the record does not carry is never
            # made a violation by a rule it may predate.
            continue
        day = str(created)[:10]
        if day < since:
            continue
        codes = row.get("gap_codes") or []
        if not codes:
            continue
        number = row.get("number")
        violations.append(f"#{number}: {', '.join(codes)}")
    return violations


def _markdown(report: dict[str, Any]) -> str:
    tree = report["tree"]
    totals = report["totals"]
    lines = [
        "# Programme hierarchy",
        "",
        f"Schema `{report['schema']}`.",
        "",
        "| Measure | Value |",
        "|---|---|",
        f"| Tranches | {totals['tranches']} |",
        f"| Projects | {totals['projects']} |",
        f"| Work packages | {totals['work_packages']} ({totals['work_packages_accepted']} accepted) |",
        f"| Unassigned projects | {totals['unassigned_projects']} |",
        f"| Issues | {totals['issues']} |",
        "",
        "## Gaps",
        "",
    ]
    if report["gaps"]["counts"]:
        lines.extend(["| Gap | Count | Samples |", "|---|---|---|"])
        for code, count in report["gaps"]["counts"].items():
            samples = ", ".join(f"#{value}" if isinstance(value, int) else str(value) for value in report["gaps"]["samples"].get(code, []))
            lines.append(f"| `{code}` | {count} | {samples} |")
    else:
        lines.append("No gaps.")
    lines.extend(["", "## Tranches", "", "| Tranche | State | Projects | Work packages |", "|---|---|---|---|"])
    for tranche in tree["tranches"]:
        counts = tranche["work_package_counts"]
        lines.append(
            f"| {tranche['number']} · {tranche['name']} | {tranche['state']} | {tranche['project_count']} | {counts['accepted']}/{counts['total']} accepted |"
        )
    if tree["unassigned"]["project_count"]:
        lines.append(f"| unassigned | — | {tree['unassigned']['project_count']} | — |")
    return "\n".join(lines) + "\n"


def _fixture(prefix: str, keys: tuple[str, str], numbers: tuple[int, int], with_tranche: bool = True) -> tuple[dict, list]:
    """A self-test programme fixture; the same shape for any name/keys/numbers."""
    p1, p2 = keys
    t1 = numbers[0]
    t2 = numbers[1]
    record = {
        "programmes": [{"name": f"{prefix} programme"}],
        "tranches": [
            {"id": f"{prefix}-t{t1}", "number": t1, "name": f"Tranche {t1}", "state": "active", "programme_id": f"{prefix}-p"},
            {"id": f"{prefix}-t{t2}", "number": t2, "name": f"Tranche {t2}", "state": "planned", "programme_id": f"{prefix}-p"},
        ],
        "tranche_by_number": {},
        "projects": [
            {"id": f"{prefix}-1", "key": p1, "name": f"{p1} project", "status": "active", "programme_id": f"{prefix}-p", "tranche_number": t1 if with_tranche else None, "tranche_id": f"{prefix}-t{t1}" if with_tranche else "", "tranche_source": "membership" if with_tranche else "none", "membership_disagreement": False, "declared_meta_tranche": t1 if with_tranche else None},
            {"id": f"{prefix}-2", "key": p2, "name": f"{p2} project", "status": "active", "programme_id": f"{prefix}-p", "tranche_number": t2 if with_tranche else None, "tranche_id": f"{prefix}-t{t2}" if with_tranche else "", "tranche_source": "membership" if with_tranche else "none", "membership_disagreement": False, "declared_meta_tranche": t2 if with_tranche else None},
        ],
        "project_by_id": {},
        "project_by_key": {},
        "work_packages": [
            {"id": f"00000000-0000-4000-8000-{prefix.lower().encode().hex()[:8]:0>12}"[:36], "project_id": f"{prefix}-1", "title": "first", "status": "accepted", "kind": "work_package", "card_id": None, "position": 1},
        ],
        "progress": {"project": {}},
        "issues": [],
    }
    # Build valid distinct UUIDs for nodes deterministically.
    import hashlib
    def node_id(tag: str) -> str:
        digest = hashlib.sha256(f"{prefix}:{tag}".encode()).hexdigest()
        return f"{digest[:8]}-{digest[8:12]}-4{digest[13:16]}-8{digest[17:20]}-{digest[20:32]}"
    record["work_packages"] = [
        {"id": node_id("wp1"), "project_id": f"{prefix}-1", "title": "first work package", "status": "accepted", "kind": "work_package", "card_id": None, "position": 1},
        {"id": node_id("wp2"), "project_id": f"{prefix}-1", "title": "second work package", "status": "open", "kind": "work_package", "card_id": None, "position": 2},
    ]
    record["project_by_id"] = {p["id"]: p for p in record["projects"]}
    record["project_by_key"] = {p["key"]: p for p in record["projects"]}
    record["tranche_by_number"] = {t["number"]: t for t in record["tranches"]}
    good_body = f"## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | {t1} |\n"
    issues = [
        {"number": 10, "title": "good", "state": "OPEN", "body": good_body, "labels": [p1, f"wp:{record['work_packages'][0]['id']}"], "createdAt": "2026-12-22T00:00:00Z", "milestone": f"T{t1}"},
        {"number": 11, "title": "no project", "state": "OPEN", "body": good_body, "labels": [], "createdAt": "2026-12-22T00:00:00Z"},
        {"number": 12, "title": "tranche mismatch", "state": "OPEN", "body": good_body, "labels": [p2], "createdAt": "2026-12-22T00:00:00Z"},
        {"number": 13, "title": "bad wp", "state": "OPEN", "body": good_body, "labels": [p1, "wp:not-a-uuid"], "createdAt": "2026-12-22T00:00:00Z"},
        {"number": 14, "title": "foreign wp", "state": "OPEN", "body": good_body, "labels": [p2, f"wp:{record['work_packages'][0]['id']}"], "createdAt": "2026-12-22T00:00:00Z"},
        {"number": 15, "title": "old issue", "state": "OPEN", "body": "", "labels": [], "createdAt": "2026-12-21T00:00:00Z"},
    ]
    return record, issues


def _self_test() -> int:
    failures = []
    for prefix, keys, numbers in (
        ("conveyor", ("ALPHA", "BRAVO"), (0, 1)),
        ("another", ("GAMMA", "DELTA"), (3, 4)),
    ):
        record, issues = _fixture(prefix, keys, numbers)
        tree = build_hierarchy(record, issues)
        good = next(row for row in tree["issues"] if row["number"] == 10)
        if good["gap_codes"]:
            failures.append(f"{prefix}: good issue has gaps {good['gap_codes']}")
        if good["tranche_number"] != numbers[0]:
            failures.append(f"{prefix}: good issue tranche {good['tranche_number']}")
        if good["work_package_ids"] != [record["work_packages"][0]["id"]]:
            failures.append(f"{prefix}: good issue work packages {good['work_package_ids']}")
        by_number = {row["number"]: row for row in tree["issues"]}
        for number, expected in ((11, "no_project"), (12, "tranche_mismatch"), (13, "malformed_wp_label"), (14, "foreign_work_package")):
            if expected not in by_number[number]["gap_codes"]:
                failures.append(f"{prefix}: #{number} expected {expected}, got {by_number[number]['gap_codes']}")
        old = by_number[15]
        if not old["gap_codes"]:
            failures.append(f"{prefix}: old issue should still carry gaps in the audit")
        violations = check_violations(tree, since=DEFAULT_SINCE)
        if any("#15" in line for line in violations):
            failures.append(f"{prefix}: old issue was not exempted by --since")
        if len(violations) != 4:
            failures.append(f"{prefix}: expected 4 violations for new issues, got {len(violations)}")
        if tree["tranches"][0]["projects"][0]["key"] != keys[0]:
            failures.append(f"{prefix}: projects not grouped under their tranche")
        if tree["totals"]["work_packages"] != 2:
            failures.append(f"{prefix}: work packages count {tree['totals']['work_packages']}")

    # An unassigned project and an empty work-package list are honest, not 0%.
    record, issues = _fixture("empty", ("ONE", "TWO"), (1, 2), with_tranche=False)
    tree = build_hierarchy(record, [])
    if tree["unassigned"]["project_count"] != 2:
        failures.append("unassigned projects not counted")
    if tree["totals"]["work_packages"] != 2 or any(p["progress"] is not None for p in tree["projects"]):
        failures.append("empty progress was invented")
    if not any(g["code"] == "no_tranche" for p in tree["projects"] for g in p["gaps"]):
        failures.append("no_tranche gap missing")

    for failure in failures:
        print(f"FAIL: {failure}")
    if failures:
        return 1
    print("programme_hierarchy: self-test passed (two independently named programmes + gaps)")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--record", help="snapshot/seed directory or JSON file")
    parser.add_argument("--issues", help="issue registry JSON (defaults to the record's own)")
    parser.add_argument("--check", action="store_true", help="exit 1 on hierarchy violations for issues created on/after --since")
    parser.add_argument("--audit", action="store_true", help="print the hierarchy audit")
    parser.add_argument("--json", action="store_true", help="machine-readable JSON output")
    parser.add_argument("--markdown", action="store_true", help="Markdown audit output")
    parser.add_argument("--since", default=DEFAULT_SINCE, help="forward-only issue creation date for --check")
    parser.add_argument("--strict", action="store_true", help="require a work-package link and milestone on project issues")
    parser.add_argument("--issue-label", default="", help="only audit issues carrying this label (e.g. unit)")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return _self_test()
    if not args.record:
        parser.print_usage(sys.stderr)
        print("programme_hierarchy: --record or --self-test is required", file=sys.stderr)
        return 2
    config = LinkConfig(
        require_work_package=args.strict,
        require_milestone=args.strict,
        issue_label=args.issue_label,
    )
    try:
        documents = _read_paths([args.record] + ([args.issues] if args.issues else []))
        record = _normalise(documents, config)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"programme_hierarchy: {error}", file=sys.stderr)
        return 2
    report = audit(record, record["issues"], config)
    if args.check:
        violations = check_violations(report["tree"], since=args.since)
        if args.json:
            print(json.dumps({"schema": HIERARCHY_SCHEMA, "since": args.since, "violations": violations}, indent=2))
        else:
            for line in violations:
                print(line)
            if not violations:
                print(f"programme_hierarchy: no hierarchy violations on/after {args.since}")
        return 1 if violations else 0
    if args.markdown:
        sys.stdout.write(_markdown(report))
        return 0
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
        return 0
    # Default human summary.
    totals = report["totals"]
    print(
        f"tranches={totals['tranches']} projects={totals['projects']} "
        f"work_packages={totals['work_packages']} accepted={totals['work_packages_accepted']} "
        f"unassigned_projects={totals['unassigned_projects']} issues={totals['issues']}"
    )
    for code, count in report["gaps"]["counts"].items():
        print(f"gap {code}: {count}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
