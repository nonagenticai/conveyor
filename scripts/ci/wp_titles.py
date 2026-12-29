#!/usr/bin/env python3
"""Readable work-package and task issue titles (owner direction 2026-12-27).

The owner direction: "WP UUID" issue naming is terrible — move the UUID to the end of the title
so the hierarchy reads first. This module is the one deterministic title model every builder
(anchor creation, issue-structure rework, in-flight PR rework, live retitle) uses:

    WP anchor:  T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - <wp8>
    Task:       T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - IS<index> - <IssueName> - <wp8>
    PR:         T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - <Description> - <wp8>

- `<Ttranche>` is the tranche number (`T0`, `T1`, ...).
- `<TrancheName>` is the A3 plan's `tranches[].name` — the canonical readable tranche name
  recorded in `docs/plans/architecture/a3-remediation-plan.json` (derived from the tranche's
  `capabilities_delivered` names where it delivers capabilities, else from its projects' themes;
  see `docs/plans/work-package-pr-lineage.md` § Titles). A plan without a `tranches` list falls
  back to `Tranche <n>`.
- `<PROJECT-KEY>` is the A3 project key; `<ProjectName>` is `projects[].name` with a redundant
  leading `<KEY> — ` (or `<KEY> - ` / `<KEY>: `) prefix stripped.
- `<WP index>` is per project, ordered by (parent phase position, work-package position, uuid):
  `WP0`, `WP1`, ...
- `<WPName>` is the work-package `title` with its leading `<KEY> — ` prefix stripped.
- `<IS index>` is per work package, ordered by issue number: `IS0`, `IS1`, ...
- `<wp8>` is the first 8 hex characters of the work-package UUID; the full UUID stays in the
  `wp:<uuid>` label and the issue body.

Pure by construction: no network, git, clock or filesystem access. The matrix is
`scripts/ci/tests/wp_titles.sh`.
"""

from __future__ import annotations

import re
from typing import Any

SCHEMA = "wp-titles/v1"
SEPARATOR = " - "


def _int(value: Any, default: int = 0) -> int:
    if isinstance(value, bool):
        return default
    if isinstance(value, int):
        return value
    if isinstance(value, str) and re.fullmatch(r"-?\d+", value.strip()):
        return int(value.strip())
    return default


def _optional_int(value: Any) -> int | None:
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


class TitleModel:
    """The deterministic title model built from one A3 remediation plan."""

    def __init__(self, plan: dict[str, Any] | None):
        plan = plan if isinstance(plan, dict) else {}
        projects: dict[str, dict[str, Any]] = {}
        for row in plan.get("projects") or []:
            if isinstance(row, dict) and row.get("key"):
                projects[str(row["key"])] = row
        self.projects = projects

        tranches: dict[int, str] = {}
        for row in plan.get("tranches") or []:
            if not isinstance(row, dict) or row.get("number") is None:
                continue
            number = _optional_int(row.get("number"))
            if number is None:
                continue
            name = str(row.get("name") or "").strip() or f"Tranche {number}"
            tranches[number] = name
        self.tranches = tranches

        nodes = [
            node
            for node in (plan.get("wbs_nodes") or [])
            if isinstance(node, dict) and node.get("id")
        ]
        by_id = {str(node["id"]): node for node in nodes}
        self.nodes = by_id

        wps: dict[str, dict[str, Any]] = {}
        groups: dict[str, list[dict[str, Any]]] = {}
        for node in nodes:
            if str(node.get("kind") or "").strip().lower() != "work_package":
                continue
            uuid = str(node["id"])
            wps[uuid] = node
            key = str(node.get("project_key") or "")
            if not key:
                key = self._project_key_for_id(str(node.get("project_id") or ""))
            groups.setdefault(key, []).append(node)
        self.wps = wps

        indices: dict[str, int] = {}
        for rows in groups.values():
            ordered = sorted(rows, key=self._order_key)
            for index, node in enumerate(ordered):
                indices[str(node["id"])] = index
        self.indices = indices

    # ------------------------------------------------------------------ resolution helpers

    def _project_key_for_id(self, project_id: str) -> str:
        for key, row in self.projects.items():
            if str(row.get("id") or "") == project_id:
                return key
        return ""

    def _order_key(self, node: dict[str, Any]) -> tuple[int, int, str]:
        parent = self.nodes.get(str(node.get("parent_id") or "")) or {}
        return (
            _int(parent.get("position"), 0),
            _int(node.get("position"), 0),
            str(node.get("id") or ""),
        )

    def has_wp(self, wp_uuid: str) -> bool:
        return str(wp_uuid) in self.wps

    def wp(self, wp_uuid: str) -> dict[str, Any]:
        node = self.wps.get(str(wp_uuid))
        if node is None:
            raise KeyError(f"unknown work_package {wp_uuid!r}")
        return node

    def project_key(self, wp_uuid: str) -> str:
        node = self.wp(wp_uuid)
        key = str(node.get("project_key") or "")
        if not key:
            key = self._project_key_for_id(str(node.get("project_id") or ""))
        return key

    def project(self, wp_uuid: str) -> dict[str, Any]:
        return self.projects.get(self.project_key(wp_uuid)) or {}

    def project_name(self, wp_uuid: str) -> str:
        key = self.project_key(wp_uuid)
        row = self.project(wp_uuid)
        return strip_key_prefix(key, str(row.get("name") or key))

    def tranche_number(self, wp_uuid: str) -> int | None:
        project = self.project(wp_uuid)
        meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
        for candidate in (
            meta.get("tranche"),
            project.get("tranche"),
            project.get("tranche_number"),
        ):
            number = _optional_int(candidate)
            if number is not None:
                return number
        return None

    def tranche_name(self, wp_uuid: str) -> str:
        number = self.tranche_number(wp_uuid)
        if number is None:
            return "Tranche ?"
        return self.tranches.get(number, f"Tranche {number}")

    def tranche_label(self, wp_uuid: str) -> str:
        number = self.tranche_number(wp_uuid)
        prefix = f"T{number}" if number is not None else "T?"
        return f"{prefix} - {self.tranche_name(wp_uuid)}"

    def wp_index(self, wp_uuid: str) -> int:
        self.wp(wp_uuid)
        return self.indices.get(str(wp_uuid), 0)

    def wp_name(self, wp_uuid: str) -> str:
        node = self.wp(wp_uuid)
        key = self.project_key(wp_uuid)
        return strip_key_prefix(key, str(node.get("title") or ""))

    # ------------------------------------------------------------------ renderers

    def identity(self, wp_uuid: str) -> str:
        """`T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName>`."""
        return SEPARATOR.join(
            (
                self.tranche_label(wp_uuid),
                self.project_key(wp_uuid),
                self.project_name(wp_uuid),
                f"WP{self.wp_index(wp_uuid)}",
                self.wp_name(wp_uuid),
            )
        )

    def anchor_title(self, wp_uuid: str) -> str:
        return f"{self.identity(wp_uuid)}{SEPARATOR}{str(wp_uuid)[:8]}"

    def task_title(self, wp_uuid: str, is_index: int, issue_name: str) -> str:
        name = (issue_name or "").strip() or "untitled"
        return (
            f"{self.identity(wp_uuid)}{SEPARATOR}IS{int(is_index)}"
            f"{SEPARATOR}{name}{SEPARATOR}{str(wp_uuid)[:8]}"
        )

    def pr_title(self, wp_uuid: str, description: str) -> str:
        desc = (description or "").strip() or self.wp_name(wp_uuid)
        return f"{self.identity(wp_uuid)}{SEPARATOR}{desc}{SEPARATOR}{str(wp_uuid)[:8]}"


def build_title_model(plan: dict[str, Any] | None) -> TitleModel:
    return TitleModel(plan)


def task_indices(wp_uuids_by_issue: dict[int, str | None]) -> dict[int, int]:
    """IS index per issue number, ordered by issue number within each work package."""
    ordered = sorted(
        (int(number), str(wp)) for number, wp in wp_uuids_by_issue.items() if wp
    )
    seen: dict[str, int] = {}
    result: dict[int, int] = {}
    for number, wp in ordered:
        index = seen.get(wp, 0)
        result[number] = index
        seen[wp] = index + 1
    return result


def extract_task_name(title: str, identity: str, wp8: str) -> str:
    """The issue name from an old `Task #N KEY — name` or a readable task title."""
    text = (title or "").strip()
    text = re.sub(r"^Task #\d+\s+\S+\s+—\s+", "", text, count=1).strip()
    prefix = f"{identity}{SEPARATOR}"
    if text.startswith(prefix):
        rest = text[len(prefix) :]
        match = re.match(rf"^IS\d+{re.escape(SEPARATOR)}(.*){re.escape(SEPARATOR)}{re.escape(wp8)}$", rest)
        if match:
            return match.group(1).strip()
    return text


def extract_pr_description(title: str, identity: str, wp8: str) -> str:
    """The description from an old `WP <wp8> KEY — desc` or a readable PR title."""
    text = (title or "").strip()
    prefix = f"{identity}{SEPARATOR}"
    if text.startswith(prefix):
        rest = text[len(prefix) :]
        suffix = f"{SEPARATOR}{wp8}"
        if rest.endswith(suffix) and len(rest) > len(suffix):
            return rest[: -len(suffix)].strip()
    return text
