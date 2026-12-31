#!/usr/bin/env python3
"""Issue-structure rework for the ADR 0043 work-package -> task GitHub lineage (issue #3849).

WHY THIS FILE EXISTS
--------------------
Owner direction 2026-12-27 asks for every open GitHub issue to be reworked to the new lineage
structure: work-package anchor issues (label `work-package` + `wp:<uuid>`, created in parallel by
another agent), task issues nested under an anchor (native sub-issue link), project-key labels,
and titles in the readable structure convention
(`T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <wp8>` for anchors;
`... - IS<n> - <IssueName> - <wp8>` for tasks, owner direction 2026-12-27). This tool computes that rework
deterministically from the A3 remediation plan (`docs/plans/architecture/a3-remediation-plan.json`),
the committed issue registry (`docs/design/data/issues.json`) and live GitHub issues, reports both
the matched and the ambiguous/unmatched remainder without guessing, and applies only the planned
mutations with `--apply`.

WHAT IT DOES (pure rules, no invention)
--------------------------------------
Project resolution for an open issue:
- exactly one known project-key label (`<KEY>` or `project:<KEY>`); a `T<n>` tranche label beside
  one other specific key resolves to the specific key; two or more remaining keys are
  `multiple_project_labels` (ambiguous, never guessed);
- else a title prefix `<KEY> —`/`<KEY>:` (signal `title_prefix`);
- else `<KEY>:<output>` deliverable references whose output class that project declares
  (`wbs_deliverable_ref`); conflicting signals are `project_signals_disagree` (ambiguous); none is
  `no_project_signal` (unmatched).
Work package resolution within the resolved project:
- an A3 `wp:<uuid>` label (`wp_label`); a pre-A3 `wp:` label is `stale_wp_label` and never
  re-pointed; a full A3 UUID in title/body (`wp_uuid`); a `<KEY>:<output>` token naming exactly
  one work package of the project (`wp_output_ref`); the work-package topic phrase (>= 14 chars)
  appearing in the text (`wp_topic_phrase`); more than one candidate is `multiple_work_packages`
  (ambiguous); none is `no_work_package_signal` (unmatched).

Anchors are detected only from the live repository: an OPEN issue labelled `work-package` whose
labels carry exactly one valid A3 `wp:<uuid>`. This tool NEVER creates an anchor or a label that
anchors need (a parallel agent owns anchor creation); when no anchor exists for a matched work
package the issue is reported `blocked_on_anchor` with its pending actions and left untouched.

Actions for an OPEN, non-protected, anchor-independent unit/task issue:
- `add_project_label`: the resolved project key is not on the issue labels;
- when the resolved work package has an OPEN anchor: `add_wp_label` (`wp:<uuid>`),
  `link_subissue` (native sub-issue of the anchor via the GitHub sub-issues endpoint) and
  `retitle_task` (`... - IS<n> - <IssueName> - <wp8>`);
- an OPEN anchor issue itself gets `retitle_anchor` (`T<tranche> - <TrancheName> - <KEY> -
  <ProjectName> - WP<n> - <WPName> - <wp8>`) and its project label when missing.
Never: bodies are never written (no body code path); closed issues, decision/superseded/record/
programme/rollup issues, non-unit issues, issues with conflicting `wp:` labels and issues whose
parent is already a different issue are never modified. Dry-run is the default and performs zero
GitHub writes; `--apply` performs only the planned writes; a second run plans zero actions.

CLI:
    issue_structure_rework.py [--repo OWNER/NAME] [--plan PATH] [--registry PATH]
                              [--apply] [--verify-idempotent]
                              [--report PATH] [--report-check PATH]
                              [--json] [--summary]
Exit codes: 0 report/dry-run/apply/report-check clean; 1 report-check mismatch or apply failure;
2 unreadable input, missing gh or usage error.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Callable, Iterable

sys.path.insert(0, str(Path(__file__).resolve().parent))
import wp_titles  # noqa: E402  (the one readable title model)

SCHEMA = "issue-structure-rework/v1"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_REGISTRY = "docs/design/data/issues.json"
DEFAULT_REPO = "nonagenticai/conveyor"
WP_LABEL_PREFIX = "wp:"
PROJECT_LABEL_PREFIX = "project:"
ANCHOR_LABEL = "work-package"
UNIT_LABELS = frozenset({"unit", "task"})
PROTECTED_LABELS = frozenset({"decision", "superseded", "record", "programme", "rollup"})
PROTECTED_TITLE_RE = re.compile(r"^\s*(?:superseded\b|decision\b|record\s*:)", re.IGNORECASE)
MIN_TOPIC_LEN = 14
OUTCOMES = (
    "changed",
    "unchanged",
    "ambiguous",
    "unmatched",
    "blocked_on_anchor",
    "protected",
    "not_unit",
    "anchor_unmatched",
)
ACTION_KINDS = (
    "add_project_label",
    "add_wp_label",
    "link_subissue",
    "retitle_task",
    "retitle_anchor",
)
CONVENTION = {
    "anchor_title": (
        "T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - <wp8>"
    ),
    "task_title": (
        "T<tranche> - <TrancheName> - <PROJECT-KEY> - <ProjectName> - WP<index> - <WPName> - "
        "IS<index> - <IssueName> - <wp8>"
    ),
    "task_labels": ["<PROJECT>", "wp:<uuid>"],
    "subissue_link": "POST repos/<repo>/issues/<anchor>/sub_issues {sub_issue_id: <child database id>}",
    "wp8": "first 8 hex characters of the WBS work_package UUID",
    "wp_index": "per project, ordered by (parent phase position, work-package position, uuid)",
    "is_index": "per work package, ordered by issue number",
}

UUID_RE = re.compile(
    r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
)
OUTPUT_TOKEN_RE = re.compile(r"(?<![A-Za-z0-9_-])([A-Za-z][A-Za-z0-9-]{0,24}):([a-z][a-z0-9-]{1,40})")
TASK_PREFIX_RE = re.compile(r"^Task #\d+\s+\S+\s+—\s+")
ANCHOR_TITLE_RE = re.compile(r"^T\d+ - .+ - WP\d+ - .+ - [0-9a-f]{8}$")


def sha256_file(path: str | Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _load_json(path: str | Path) -> Any:
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def labels_of(item: dict[str, Any]) -> list[str]:
    names: list[str] = []
    for label in item.get("labels") or []:
        if isinstance(label, str):
            name = label.strip()
        elif isinstance(label, dict) and isinstance(label.get("name"), str):
            name = label["name"].strip()
        else:
            continue
        if name and name not in names:
            names.append(name)
    return names


def state_of(item: dict[str, Any]) -> str:
    raw = item.get("state")
    if not isinstance(raw, str) or not raw.strip():
        return ""
    return raw.strip().upper()


def _topic(title: str) -> str:
    text = title.split("—", 1)[1].strip() if "—" in title else title.strip()
    text = re.sub(r"\s*\((?:RQ|CON)-[0-9A-Za-z-]+\)\s*$", "", text).strip()
    return text.lower()


@dataclass(frozen=True)
class Project:
    key: str
    id: str
    name: str
    tranche: int | None
    output_classes: frozenset[str]


@dataclass(frozen=True)
class WorkPackage:
    id: str
    project_key: str
    project_id: str
    title: str
    topic: str
    outputs: tuple[str, ...]
    requirements: tuple[str, ...]
    scenarios: tuple[str, ...]
    status: str

    @property
    def wp8(self) -> str:
        return self.id[:8]


@dataclass
class PlanIndex:
    projects: dict[str, Project]
    wps_by_id: dict[str, WorkPackage]
    wps_by_project: dict[str, list[WorkPackage]]
    tranche_keys: frozenset[str]
    titles: Any


def build_plan_index(plan: dict[str, Any]) -> PlanIndex:
    projects: dict[str, Project] = {}
    for row in plan.get("projects") or []:
        if not isinstance(row, dict):
            continue
        key = str(row.get("key") or "").strip()
        if not key:
            continue
        tranche = row.get("tranche")
        if tranche is None and isinstance(row.get("meta"), dict):
            tranche = row["meta"].get("tranche")
        try:
            tranche = int(tranche) if tranche is not None else None
        except (TypeError, ValueError):
            tranche = None
        classes = {
            str(item).split(":", 1)[-1]
            for item in (row.get("declared_outputs") or [])
            if isinstance(item, str)
        }
        projects[key] = Project(
            key=key,
            id=str(row.get("id") or ""),
            name=str(row.get("name") or key),
            tranche=tranche,
            output_classes=frozenset(classes),
        )

    wps_by_id: dict[str, WorkPackage] = {}
    wps_by_project: dict[str, list[WorkPackage]] = {}
    extra_classes: dict[str, set[str]] = {}
    for node in plan.get("wbs_nodes") or []:
        if not isinstance(node, dict) or node.get("kind") != "work_package":
            continue
        node_id = str(node.get("id") or "")
        if not node_id:
            continue
        key = str(node.get("project_key") or "")
        if not key and node.get("project_id"):
            for project in projects.values():
                if project.id == node["project_id"]:
                    key = project.key
                    break
        title = str(node.get("title") or node_id)
        outputs = tuple(str(o) for o in (node.get("outputs") or []) if isinstance(o, str))
        wp = WorkPackage(
            id=node_id,
            project_key=key,
            project_id=str(node.get("project_id") or ""),
            title=title,
            topic=_topic(title),
            outputs=outputs,
            requirements=tuple(str(r) for r in (node.get("requirements") or []) if isinstance(r, str)),
            scenarios=tuple(str(s) for s in (node.get("scenarios") or []) if isinstance(s, str)),
            status=str(node.get("status") or "open"),
        )
        wps_by_id[node_id] = wp
        wps_by_project.setdefault(key, []).append(wp)
        for output in outputs:
            extra_classes.setdefault(key, set()).add(output.split(":", 1)[-1])

    for key, classes in extra_classes.items():
        if key in projects:
            current = projects[key]
            projects[key] = Project(
                key=current.key,
                id=current.id,
                name=current.name,
                tranche=current.tranche,
                output_classes=current.output_classes | frozenset(classes),
            )
    tranche_keys = frozenset(k for k in projects if re.fullmatch(r"T\d+", k))
    return PlanIndex(
        projects=projects,
        wps_by_id=wps_by_id,
        wps_by_project=wps_by_project,
        tranche_keys=tranche_keys,
        titles=wp_titles.build_title_model(plan),
    )


# --------------------------------------------------------------------------- resolution


def label_project(issue: dict[str, Any], index: PlanIndex) -> dict[str, Any]:
    labels = labels_of(issue)
    explicit_unknown: list[str] = []
    known: list[str] = []
    for label in labels:
        if label.startswith(PROJECT_LABEL_PREFIX):
            key = label[len(PROJECT_LABEL_PREFIX):]
            if key in index.projects:
                if key not in known:
                    known.append(key)
            else:
                explicit_unknown.append(label)
        elif label in index.projects and label not in known:
            known.append(label)
    if len(known) > 1:
        specific = [k for k in known if k not in index.tranche_keys]
        if len(specific) == 1:
            return {"project": specific[0], "signal": "project_label_specific", "candidates": specific}
        return {
            "project": None,
            "ambiguous": True,
            "reason": "multiple_project_labels",
            "candidates": known,
        }
    if len(known) == 1:
        return {"project": known[0], "signal": "project_label", "candidates": known}
    if explicit_unknown:
        return {"project": None, "reason": "unknown_project_label", "candidates": explicit_unknown}
    return {"project": None, "candidates": []}


def title_prefix_project(title: str, index: PlanIndex) -> str | None:
    for key in sorted(index.projects, key=len, reverse=True):
        if re.match(re.escape(key) + r"\s*(?:—|–|-|:)\s+", title or ""):
            return key
    return None


def output_ref_projects(text: str, index: PlanIndex) -> set[str]:
    found: set[str] = set()
    for match in OUTPUT_TOKEN_RE.finditer(text or ""):
        key, output = match.group(1), match.group(2)
        project = index.projects.get(key)
        if project is None:
            continue
        if output not in project.output_classes:
            continue
        found.add(key)
    return found


def resolve_project(issue: dict[str, Any], index: PlanIndex) -> dict[str, Any]:
    labelled = label_project(issue, index)
    if labelled.get("ambiguous"):
        return {
            "project": None,
            "status": "ambiguous",
            "reason": labelled["reason"],
            "candidates": labelled.get("candidates", []),
        }
    if labelled.get("project"):
        return {
            "project": labelled["project"],
            "status": "matched",
            "signal": labelled["signal"],
            "signals": [labelled["signal"]],
            "candidates": [labelled["project"]],
        }
    title = str(issue.get("title") or "")
    body = str(issue.get("body") or "")
    text = f"{title}\n{body}"
    signal_sets: list[tuple[str, set[str]]] = []
    prefix = title_prefix_project(title, index)
    if prefix:
        signal_sets.append(("title_prefix", {prefix}))
    outputs = output_ref_projects(text, index)
    if outputs:
        signal_sets.append(("wbs_deliverable_ref", outputs))
    union: set[str] = set()
    for _, candidates in signal_sets:
        union |= candidates
    if len(union) == 1:
        key = next(iter(union))
        signals = [name for name, candidates in signal_sets if key in candidates]
        return {
            "project": key,
            "status": "matched",
            "signal": signals[0],
            "signals": signals,
            "candidates": [key],
        }
    if len(union) > 1:
        return {
            "project": None,
            "status": "ambiguous",
            "reason": "project_signals_disagree",
            "candidates": sorted(union),
        }
    if labelled.get("reason"):
        return {
            "project": None,
            "status": "unmatched",
            "reason": labelled["reason"],
            "candidates": labelled.get("candidates", []),
        }
    return {"project": None, "status": "unmatched", "reason": "no_project_signal", "candidates": []}


def resolve_work_package(
    issue: dict[str, Any],
    project: str | None,
    index: PlanIndex,
) -> dict[str, Any]:
    labels = labels_of(issue)
    title = str(issue.get("title") or "")
    body = str(issue.get("body") or "")
    text = f"{title}\n{body}"
    text_lower = text.lower()
    candidates: dict[str, list[str]] = {}
    stale_labels: list[str] = []
    foreign: list[str] = []
    invalid: list[str] = []

    def add(wp_id: str, signal: str) -> None:
        candidates.setdefault(wp_id, []).append(signal)

    for label in labels:
        if not label.startswith(WP_LABEL_PREFIX):
            continue
        suffix = label[len(WP_LABEL_PREFIX):]
        if not UUID_RE.fullmatch(suffix):
            invalid.append(label)
            continue
        node = index.wps_by_id.get(suffix)
        if node is None:
            stale_labels.append(label)
            continue
        if project and node.project_key != project:
            foreign.append(label)
            continue
        add(node.id, "wp_label")

    for match in UUID_RE.finditer(text):
        node = index.wps_by_id.get(match.group(0))
        if node is None:
            continue
        if project and node.project_key != project:
            foreign.append(match.group(0))
            continue
        add(node.id, "wp_uuid")

    if project:
        for node in index.wps_by_project.get(project, []):
            for output in node.outputs:
                if output in text:
                    add(node.id, f"wp_output_ref:{output}")
            if len(node.topic) >= MIN_TOPIC_LEN and node.topic in text_lower:
                add(node.id, "wp_topic_phrase")

    if len(candidates) == 1:
        wp_id = next(iter(candidates))
        return {
            "work_package": wp_id,
            "status": "matched",
            "signal": candidates[wp_id][0],
            "signals": sorted(set(candidates[wp_id])),
            "candidates": [wp_id],
        }
    if len(candidates) > 1:
        return {
            "work_package": None,
            "status": "ambiguous",
            "reason": "multiple_work_packages",
            "candidates": sorted(candidates),
        }
    reason = "no_work_package_signal"
    detail: list[str] = []
    if stale_labels:
        reason = "stale_wp_label"
        detail = stale_labels
    elif invalid:
        reason = "invalid_wp_label"
        detail = invalid
    elif foreign:
        reason = "foreign_wp_label"
        detail = foreign
    return {
        "work_package": None,
        "status": "unmatched",
        "reason": reason,
        "candidates": [],
        "detail": detail,
    }


# --------------------------------------------------------------------------- anchors


def build_anchors(anchor_issues: Iterable[dict[str, Any]], index: PlanIndex) -> dict[str, Any]:
    """Index OPEN `work-package` anchor issues by the single valid A3 `wp:<uuid>` label."""
    by_wp: dict[str, int] = {}
    ambiguous_wp: dict[str, list[int]] = {}
    unmatched: list[dict[str, Any]] = []
    ignored_closed = 0
    found = 0
    for issue in anchor_issues:
        if state_of(issue) != "OPEN":
            ignored_closed += 1
            continue
        found += 1
        number = int(issue["number"])
        labels = labels_of(issue)
        wp_labels = [l for l in labels if l.startswith(WP_LABEL_PREFIX)]
        valid = [l[len(WP_LABEL_PREFIX):] for l in wp_labels if l[len(WP_LABEL_PREFIX):] in index.wps_by_id]
        if len(valid) != 1:
            unmatched.append(
                {
                    "number": number,
                    "reason": "no_valid_wp_label" if not valid else "multiple_wp_labels",
                    "wp_labels": wp_labels,
                }
            )
            continue
        wp_id = valid[0]
        if wp_id in by_wp:
            ambiguous_wp.setdefault(wp_id, [by_wp.pop(wp_id)]).append(number)
        elif wp_id in ambiguous_wp:
            ambiguous_wp[wp_id].append(number)
        else:
            by_wp[wp_id] = number
    for wp_id in ambiguous_wp:
        ambiguous_wp[wp_id] = sorted(set(ambiguous_wp[wp_id]))
    by_wp = dict(sorted(by_wp.items()))
    return {
        "found": found,
        "by_wp": by_wp,
        "ambiguous_wp": dict(sorted(ambiguous_wp.items())),
        "unmatched": sorted(unmatched, key=lambda item: item["number"]),
        "ignored_closed": ignored_closed,
    }


# --------------------------------------------------------------------------- titles


def anchor_title(titles: Any, wp: WorkPackage) -> str:
    return titles.anchor_title(wp.id)


def task_title(titles: Any, wp: WorkPackage, is_index: int, original: str) -> str:
    identity = titles.identity(wp.id)
    name = wp_titles.extract_task_name(original, identity, wp.wp8)
    return titles.task_title(wp.id, is_index, name)


def has_project_label(labels: Iterable[str], project: str) -> bool:
    names = list(labels)
    return project in names or f"{PROJECT_LABEL_PREFIX}{project}" in names


def has_any_project_label(labels: Iterable[str], index: PlanIndex) -> list[str]:
    return [
        label
        for label in labels
        if label in index.projects or (label.startswith(PROJECT_LABEL_PREFIX) and label[len(PROJECT_LABEL_PREFIX):] in index.projects)
    ]


def protection_reason(issue: dict[str, Any]) -> str | None:
    labels = {label.lower() for label in labels_of(issue)}
    title = str(issue.get("title") or "")
    body = str(issue.get("body") or "")
    if "decision" in labels or "<!-- decision -->" in body or re.match(r"^\s*decision\b", title, re.I):
        return "decision"
    if "superseded" in labels or re.match(r"^\s*superseded\b", title, re.I):
        return "superseded"
    if "programme" in labels or "rollup" in labels:
        return "programme_or_rollup"
    if "record" in labels or PROTECTED_TITLE_RE.match(title):
        return "record"
    return None


# --------------------------------------------------------------------------- planning


def _record(issue: dict[str, Any], outcome: str, **extra: Any) -> dict[str, Any]:
    record: dict[str, Any] = {
        "number": int(issue["number"]),
        "title": str(issue.get("title") or ""),
        "state": state_of(issue),
        "outcome": outcome,
        "reason": None,
        "candidates": [],
        "project": None,
        "project_status": None,
        "project_signal": None,
        "work_package": None,
        "wp_status": None,
        "wp_reason": None,
        "wp_candidates": [],
        "anchor": None,
        "is_anchor": False,
        "actions": [],
        "pending_actions": [],
        "notes": [],
    }
    record.update(extra)
    return record


def _plan_anchor(issue: dict[str, Any], index: PlanIndex, anchors: dict[str, Any]) -> dict[str, Any]:
    number = int(issue["number"])
    labels = labels_of(issue)
    wp_labels = [l for l in labels if l.startswith(WP_LABEL_PREFIX)]
    valid = [l[len(WP_LABEL_PREFIX):] for l in wp_labels if l[len(WP_LABEL_PREFIX):] in index.wps_by_id]
    if len(valid) != 1:
        return _record(
            issue,
            "anchor_unmatched",
            is_anchor=True,
            reason="no_valid_wp_label" if not valid else "multiple_wp_labels",
            wp_candidates=valid,
            wp_labels=wp_labels,
        )
    wp = index.wps_by_id[valid[0]]
    project = wp.project_key
    actions: list[dict[str, Any]] = []
    notes: list[dict[str, Any]] = []
    other_project_labels = [l for l in has_any_project_label(labels, index) if l not in (project, f"{PROJECT_LABEL_PREFIX}{project}")]
    if other_project_labels and not has_project_label(labels, project):
        return _record(
            issue,
            "anchor_unmatched",
            is_anchor=True,
            reason="anchor_project_conflict",
            project=project,
            project_status="conflict",
            work_package=wp.id,
            wp_status="matched",
            notes=[{"kind": "conflicting_project_labels", "labels": other_project_labels}],
        )
    if not has_project_label(labels, project):
        actions.append({"kind": "add_project_label", "issue": number, "label": project})
    target = anchor_title(index.titles, wp)
    if str(issue.get("title") or "") != target:
        actions.append({"kind": "retitle_anchor", "issue": number, "title": target})
    outcome = "changed" if actions else "unchanged"
    return _record(
        issue,
        outcome,
        is_anchor=True,
        project=project,
        project_status="matched",
        project_signal="wp_label",
        work_package=wp.id,
        wp_status="matched",
        wp_reason=None,
        anchor=number,
        actions=actions,
        notes=notes,
    )


def _resolve_issue(
    issue: dict[str, Any],
    index: PlanIndex,
) -> tuple[dict[str, Any], dict[str, Any], str | None]:
    """Resolve the project and work package of one unit issue (the one rule for both passes)."""
    project_res = resolve_project(issue, index)
    project = project_res.get("project")
    wp_res = resolve_work_package(issue, project, index)
    if project_res.get("status") == "unmatched" and wp_res.get("status") == "matched":
        node = index.wps_by_id[wp_res["work_package"]]
        project_res = {
            "project": node.project_key,
            "status": "matched",
            "signal": "work_package_ref",
            "signals": ["work_package_ref"],
            "candidates": [node.project_key],
        }
        project = node.project_key
        wp_res = resolve_work_package(issue, project, index)
    return project_res, wp_res, project


def _task_wp_by_issue(
    index: PlanIndex, issues: list[dict[str, Any]]
) -> dict[int, str | None]:
    """issue number -> matched work-package uuid (None when unmatched) for task IS indexing."""
    mapping: dict[int, str | None] = {}
    for issue in issues:
        labels = labels_of(issue)
        if ANCHOR_LABEL in labels or not (UNIT_LABELS & set(labels)):
            continue
        if protection_reason(issue):
            continue
        _, wp_res, _ = _resolve_issue(issue, index)
        mapping[int(issue["number"])] = (
            wp_res.get("work_package") if wp_res.get("status") == "matched" else None
        )
    return mapping


def plan_issue(
    issue: dict[str, Any],
    index: PlanIndex,
    anchors: dict[str, Any],
    is_index: int | None = None,
) -> dict[str, Any]:
    number = int(issue["number"])
    labels = labels_of(issue)
    if ANCHOR_LABEL in labels:
        return _plan_anchor(issue, index, anchors)
    protected = protection_reason(issue)
    if protected:
        return _record(issue, "protected", reason=protected)
    if not (UNIT_LABELS & set(labels)):
        return _record(issue, "not_unit", reason="no_unit_label")

    project_res, wp_res, project = _resolve_issue(issue, index)

    record = _record(
        issue,
        "unchanged",
        project=project,
        project_status=project_res.get("status"),
        project_signal=project_res.get("signal"),
        work_package=wp_res.get("work_package"),
        wp_status=wp_res.get("status"),
        wp_reason=wp_res.get("reason"),
        wp_candidates=wp_res.get("candidates", []),
        wp_detail=wp_res.get("detail", []),
    )
    if project_res.get("status") == "ambiguous":
        record["outcome"] = "ambiguous"
        record["reason"] = project_res.get("reason")
        record["candidates"] = project_res.get("candidates", [])
        return record
    if project_res.get("status") != "matched":
        record["outcome"] = "unmatched"
        record["reason"] = project_res.get("reason") or "no_project_signal"
        record["candidates"] = project_res.get("candidates", [])
        return record

    assert project is not None
    actions: list[dict[str, Any]] = []
    pending: list[dict[str, Any]] = []
    notes: list[dict[str, Any]] = []
    if not has_project_label(labels, project):
        actions.append({"kind": "add_project_label", "issue": number, "label": project})

    wp_status = wp_res.get("status")
    if wp_status == "matched":
        wp_id = wp_res["work_package"]
        wp = index.wps_by_id[wp_id]
        existing_wp_labels = [l for l in labels if l.startswith(WP_LABEL_PREFIX)]
        if existing_wp_labels and f"{WP_LABEL_PREFIX}{wp_id}" not in existing_wp_labels:
            notes.append({"kind": "existing_wp_label_conflict", "labels": existing_wp_labels})
            record["actions"] = actions
            record["outcome"] = "changed" if actions else "ambiguous"
            record["reason"] = "existing_wp_label_conflict"
            record["candidates"] = [wp_id] + sorted(existing_wp_labels)
            record["notes"] = notes
            return record
        anchor_number = anchors["by_wp"].get(wp_id)
        if anchor_number is None:
            reason = "anchor_ambiguous" if wp_id in anchors["ambiguous_wp"] else "anchor_not_created"
            pending = [
                {"kind": "add_wp_label", "issue": number, "label": f"{WP_LABEL_PREFIX}{wp_id}"},
                {"kind": "link_subissue", "issue": number, "work_package": wp_id},
                {"kind": "retitle_task", "issue": number, "work_package": wp_id, "project": project},
            ]
            record["actions"] = actions
            record["pending_actions"] = pending
            record["outcome"] = "changed" if actions else "blocked_on_anchor"
            record["reason"] = reason
            record["anchor"] = None
            record["notes"] = notes
            return record

        record["anchor"] = anchor_number
        if f"{WP_LABEL_PREFIX}{wp_id}" not in labels:
            actions.append({"kind": "add_wp_label", "issue": number, "label": f"{WP_LABEL_PREFIX}{wp_id}"})
        parent_url = str(issue.get("parent_issue_url") or "").rstrip("/")
        if parent_url:
            if not parent_url.endswith(f"/issues/{anchor_number}"):
                notes.append({"kind": "parent_conflict", "parent_issue_url": parent_url, "anchor": anchor_number})
        else:
            database_id = issue.get("database_id")
            if isinstance(database_id, int) and not isinstance(database_id, bool):
                actions.append(
                    {
                        "kind": "link_subissue",
                        "issue": number,
                        "anchor": anchor_number,
                        "sub_issue_id": database_id,
                    }
                )
            else:
                notes.append({"kind": "missing_issue_database_id"})
        target = task_title(index.titles, wp, is_index or 0, str(issue.get("title") or ""))
        if str(issue.get("title") or "") != target:
            actions.append({"kind": "retitle_task", "issue": number, "title": target, "anchor": anchor_number})
        record["actions"] = actions
        record["outcome"] = "changed" if actions else "unchanged"
        record["anchor"] = anchor_number
        record["notes"] = notes
        return record

    record["actions"] = actions
    record["notes"] = notes
    if wp_status == "ambiguous":
        record["outcome"] = "changed" if actions else "ambiguous"
        record["reason"] = wp_res.get("reason") or "multiple_work_packages"
        record["candidates"] = wp_res.get("candidates", [])
        return record
    record["outcome"] = "changed" if actions else "unmatched"
    record["reason"] = wp_res.get("reason") or "no_work_package_signal"
    return record


def normalize_issue(item: dict[str, Any]) -> dict[str, Any]:
    raw_id = item.get("database_id")
    if not isinstance(raw_id, int) or isinstance(raw_id, bool):
        raw_id = item.get("id")
    database_id = raw_id if isinstance(raw_id, int) and not isinstance(raw_id, bool) else None
    return {
        "number": int(item["number"]),
        "database_id": database_id,
        "title": str(item.get("title") or ""),
        "body": str(item.get("body") or ""),
        "state": state_of(item),
        "state_reason": str(item.get("state_reason") or item.get("stateReason") or ""),
        "labels": labels_of(item),
        "parent_issue_url": str(item.get("parent_issue_url") or ""),
    }


def plan_all(
    index: PlanIndex,
    open_issues: list[dict[str, Any]],
    anchor_issues: list[dict[str, Any]],
    inputs: dict[str, Any],
    repo: str,
) -> dict[str, Any]:
    anchors = build_anchors(anchor_issues, index)
    normalized: list[dict[str, Any]] = []
    seen: set[int] = set()
    skipped_closed = 0
    for issue in sorted(open_issues, key=lambda it: int(it["number"])):
        number = int(issue["number"])
        if number in seen:
            continue
        seen.add(number)
        if state_of(issue) != "OPEN":
            skipped_closed += 1
            continue
        normalized.append(normalize_issue(issue))
    is_indices = wp_titles.task_indices(_task_wp_by_issue(index, normalized))
    records = [
        plan_issue(issue, index, anchors, is_indices.get(int(issue["number"])))
        for issue in normalized
    ]

    outcomes = {name: 0 for name in OUTCOMES}
    planned = {kind: 0 for kind in ACTION_KINDS}
    for record in records:
        outcomes[record["outcome"]] = outcomes.get(record["outcome"], 0) + 1
        for action in record.get("actions") or []:
            planned[action["kind"]] = planned.get(action["kind"], 0) + 1
    pending = {kind: 0 for kind in ("add_wp_label", "link_subissue", "retitle_task")}
    for record in records:
        for action in record.get("pending_actions") or []:
            pending[action["kind"]] = pending.get(action["kind"], 0) + 1

    summary = {
        "open_issues_examined": len(records),
        "outcomes": outcomes,
        "left_ambiguous": outcomes.get("ambiguous", 0),
        "left_unmatched": outcomes.get("unmatched", 0),
        "left_blocked_on_anchor": outcomes.get("blocked_on_anchor", 0),
        "protected": outcomes.get("protected", 0),
        "not_unit": outcomes.get("not_unit", 0),
        "anchor_issues": sum(1 for r in records if r.get("is_anchor")),
        "anchors_found": anchors["found"],
        "project_matched": sum(1 for r in records if r.get("project_status") == "matched"),
        "work_package_matched": sum(1 for r in records if r.get("wp_status") == "matched"),
        "changed_issues": outcomes.get("changed", 0),
        "actions_planned": planned,
        "actions_planned_total": sum(planned.values()),
        "pending_when_anchor_exists": pending,
        "skipped_closed_in_input": skipped_closed,
        "gh_write_calls": 0,
    }

    def sample(outcome: str, limit: int = 8) -> list[dict[str, Any]]:
        return [
            {
                "number": r["number"],
                "title": r["title"],
                "reason": r.get("reason"),
                "project": r.get("project"),
                "work_package": r.get("work_package"),
            }
            for r in records
            if r["outcome"] == outcome
        ][:limit]

    return {
        "schema": SCHEMA,
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "repo": repo,
        "inputs": inputs,
        "convention": CONVENTION,
        "anchors": anchors,
        "summary": summary,
        "issues": records,
        "samples": {
            "changed": [r for r in records if r["outcome"] == "changed"][:10],
            "ambiguous": [r for r in records if r["outcome"] == "ambiguous"][:10],
            "unmatched": sample("unmatched", 10),
            "protected": sample("protected", 10),
            "not_unit": sample("not_unit", 10),
            "blocked_on_anchor": [r for r in records if r["outcome"] == "blocked_on_anchor"][:10],
            "anchor_unmatched": [r for r in records if r["outcome"] == "anchor_unmatched"][:10],
        },
        "dry_run": True,
        "apply": {
            "performed": False,
            "method": "gh api / gh issue edit",
            "planned_count": sum(planned.values()),
            "applied_count": 0,
            "applied": [],
            "failed": [],
            "write_calls": 0,
            "idempotence_rerun": None,
        },
    }


# --------------------------------------------------------------------------- github IO


def run_gh(argv: list[str]) -> str:
    proc = subprocess.run(["gh", *argv], capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"gh {' '.join(argv)} failed: {proc.stderr.strip()}")
    return proc.stdout


def _flatten_pages(raw: str) -> list[dict[str, Any]]:
    parsed = json.loads(raw or "[]")
    pages: list[Any] = parsed if isinstance(parsed, list) else [parsed]
    items: list[dict[str, Any]] = []
    for page in pages:
        if isinstance(page, list):
            items.extend(it for it in page if isinstance(it, dict))
        elif isinstance(page, dict):
            items.append(page)
    return [it for it in items if "pull_request" not in it]


def load_open_issues(repo: str, runner: Callable[[list[str]], str] = run_gh) -> list[dict[str, Any]]:
    raw = runner(["api", "--paginate", "--slurp", f"repos/{repo}/issues?state=open&per_page=100"])
    return [normalize_issue(item) for item in _flatten_pages(raw)]


def load_anchor_issues(repo: str, runner: Callable[[list[str]], str] = run_gh) -> list[dict[str, Any]]:
    raw = runner(
        ["api", "--paginate", "--slurp", f"repos/{repo}/issues?state=all&labels={ANCHOR_LABEL}&per_page=100"]
    )
    return [normalize_issue(item) for item in _flatten_pages(raw)]


def apply_actions(
    report: dict[str, Any],
    repo: str,
    runner: Callable[[list[str]], str] = run_gh,
) -> dict[str, Any]:
    applied: list[dict[str, Any]] = []
    failed: list[dict[str, Any]] = []
    write_calls = 0
    for record in report["issues"]:
        actions = record.get("actions") or []
        if not actions:
            continue
        number = record["number"]
        label_actions = [a for a in actions if a["kind"] in ("add_project_label", "add_wp_label")]
        title_actions = [a for a in actions if a["kind"] in ("retitle_task", "retitle_anchor")]
        link_actions = [a for a in actions if a["kind"] == "link_subissue"]
        if label_actions:
            argv = ["issue", "edit", str(number), "--repo", repo]
            for action in label_actions:
                argv.extend(["--add-label", action["label"]])
            try:
                runner(argv)
                write_calls += 1
                for action in label_actions:
                    applied.append({"issue": number, **action, "ok": True})
            except RuntimeError as error:
                for action in label_actions:
                    failed.append({"issue": number, **action, "ok": False, "error": str(error)})
        for action in title_actions:
            argv = ["issue", "edit", str(number), "--repo", repo, "--title", action["title"]]
            try:
                runner(argv)
                write_calls += 1
                applied.append({"issue": number, **action, "ok": True})
            except RuntimeError as error:
                failed.append({"issue": number, **action, "ok": False, "error": str(error)})
        for action in link_actions:
            argv = [
                "api",
                "-X",
                "POST",
                f"repos/{repo}/issues/{action['anchor']}/sub_issues",
                "-F",
                f"sub_issue_id={action['sub_issue_id']}",
            ]
            try:
                runner(argv)
                write_calls += 1
                applied.append({"issue": number, **action, "ok": True})
            except RuntimeError as error:
                failed.append({"issue": number, **action, "ok": False, "error": str(error)})
    report["dry_run"] = False
    report["apply"] = {
        "performed": True,
        "method": "gh api / gh issue edit",
        "planned_count": report["summary"]["actions_planned_total"],
        "applied_count": len(applied),
        "applied": applied,
        "failed": failed,
        "write_calls": write_calls,
        "idempotence_rerun": None,
    }
    report["summary"]["gh_write_calls"] = write_calls
    report["summary"]["actions_applied"] = _count_applied(applied)
    return report


def _count_applied(applied: Iterable[dict[str, Any]]) -> dict[str, int]:
    counts = {kind: 0 for kind in ACTION_KINDS}
    for item in applied:
        kind = item.get("kind")
        if kind in counts:
            counts[kind] += 1
    return counts


# --------------------------------------------------------------------------- report check


def check_report(report: Any) -> list[str]:
    problems: list[str] = []
    if not isinstance(report, dict):
        return ["report is not a JSON object"]
    if report.get("schema") != SCHEMA:
        problems.append(f"schema is {report.get('schema')!r}, expected {SCHEMA!r}")
    for key in ("generated_at", "repo", "inputs", "convention", "anchors", "summary", "issues", "dry_run", "apply"):
        if key not in report:
            problems.append(f"missing top-level key {key}")
    issues = report.get("issues")
    if not isinstance(issues, list):
        problems.append("issues is not a list")
        return problems
    summary = report.get("summary")
    if not isinstance(summary, dict):
        problems.append("summary is not an object")
        return problems
    anchors = report.get("anchors")
    if not isinstance(anchors, dict):
        problems.append("anchors is not an object")
        return problems
    apply_section = report.get("apply")
    if not isinstance(apply_section, dict):
        problems.append("apply is not an object")
        return problems

    outcomes = {name: 0 for name in OUTCOMES}
    planned = {kind: 0 for kind in ACTION_KINDS}
    numbers: set[int] = set()
    changed_without_actions = 0
    for record in issues:
        if not isinstance(record, dict):
            problems.append("an issue record is not an object")
            continue
        number = record.get("number")
        if not isinstance(number, int) or isinstance(number, bool):
            problems.append("an issue record has no integer number")
            continue
        if number in numbers:
            problems.append(f"issue #{number} appears twice")
        numbers.add(number)
        outcome = record.get("outcome")
        if outcome not in OUTCOMES:
            problems.append(f"issue #{number} has unknown outcome {outcome!r}")
            continue
        if record.get("state") != "OPEN":
            problems.append(f"issue #{number} is not OPEN (state {record.get('state')!r})")
        outcomes[outcome] += 1
        actions = record.get("actions")
        if not isinstance(actions, list):
            problems.append(f"issue #{number} actions is not a list")
            actions = []
        if outcome in ("protected", "not_unit", "ambiguous", "unmatched", "blocked_on_anchor", "anchor_unmatched"):
            if actions:
                problems.append(f"issue #{number} outcome {outcome} carries actions")
        if outcome == "changed" and not actions:
            changed_without_actions += 1
        for action in actions:
            kind = action.get("kind") if isinstance(action, dict) else None
            if kind not in ACTION_KINDS:
                problems.append(f"issue #{number} has unknown action kind {kind!r}")
            else:
                planned[kind] += 1
        if outcome == "blocked_on_anchor" and not record.get("pending_actions"):
            problems.append(f"issue #{number} outcome blocked_on_anchor has no pending_actions")
        if outcome == "changed" and record.get("actions") and actions:
            if actions[0].get("kind") == "add_wp_label" and not record.get("anchor"):
                problems.append(f"issue #{number} adds wp label without an anchor")

    if changed_without_actions:
        problems.append(f"{changed_without_actions} changed issue(s) carry no planned action")
    if summary.get("open_issues_examined") != len(issues):
        problems.append("summary.open_issues_examined != len(issues)")
    declared_outcomes = summary.get("outcomes")
    if declared_outcomes != outcomes:
        problems.append("summary.outcomes does not match the issue records")
    if summary.get("left_ambiguous") != outcomes.get("ambiguous", 0):
        problems.append("summary.left_ambiguous does not match the issue records")
    if summary.get("left_unmatched") != outcomes.get("unmatched", 0):
        problems.append("summary.left_unmatched does not match the issue records")
    if summary.get("left_blocked_on_anchor") != outcomes.get("blocked_on_anchor", 0):
        problems.append("summary.left_blocked_on_anchor does not match the issue records")
    if summary.get("actions_planned") != planned:
        problems.append("summary.actions_planned does not match the issue records")
    if summary.get("actions_planned_total") != sum(planned.values()):
        problems.append("summary.actions_planned_total does not equal the sum of actions_planned")
    if summary.get("changed_issues") != outcomes.get("changed", 0):
        problems.append("summary.changed_issues does not match the issue records")

    by_wp = anchors.get("by_wp")
    ambiguous_wp = anchors.get("ambiguous_wp")
    unmatched_anchors = anchors.get("unmatched")
    found = anchors.get("found")
    if not isinstance(found, int) or isinstance(found, bool):
        problems.append("anchors.found is not an integer")
    elif not isinstance(by_wp, dict) or not isinstance(ambiguous_wp, dict) or not isinstance(unmatched_anchors, list):
        problems.append("anchors sections have the wrong shape")
    else:
        accounted = len(by_wp) + sum(len(v) for v in ambiguous_wp.values()) + len(unmatched_anchors)
        if found != accounted:
            problems.append(f"anchors.found {found} != accounted anchors {accounted}")
    if summary.get("anchors_found") != found:
        problems.append("summary.anchors_found does not match anchors.found")

    performed = apply_section.get("performed")
    if not isinstance(performed, bool):
        problems.append("apply.performed is not a boolean")
    elif performed:
        if report.get("dry_run") is not False:
            problems.append("apply.performed is true but dry_run is not false")
        applied = apply_section.get("applied")
        failed = apply_section.get("failed")
        if not isinstance(applied, list) or not isinstance(failed, list):
            problems.append("apply.applied or apply.failed is not a list")
        elif failed:
            problems.append(f"apply.failed carries {len(failed)} failed action(s)")
        if apply_section.get("applied_count") != (len(applied) if isinstance(applied, list) else None):
            problems.append("apply.applied_count != len(apply.applied)")
        if apply_section.get("planned_count") != summary.get("actions_planned_total"):
            problems.append("apply.planned_count != summary.actions_planned_total")
        rerun = apply_section.get("idempotence_rerun")
        if not isinstance(rerun, dict):
            problems.append("apply.idempotence_rerun is missing for an applied report")
        else:
            if rerun.get("pending_actions") != 0:
                problems.append("apply.idempotence_rerun.pending_actions is not 0")
            if rerun.get("pending_changes") != 0:
                problems.append("apply.idempotence_rerun.pending_changes is not 0")
        if summary.get("actions_applied") != _count_applied(applied if isinstance(applied, list) else []):
            problems.append("summary.actions_applied does not match apply.applied")
    else:
        if report.get("dry_run") is not True:
            problems.append("apply.performed is false but dry_run is not true")
        if apply_section.get("applied_count") not in (0, None):
            problems.append("dry-run report has applied_count > 0")
    return problems


# --------------------------------------------------------------------------- output


def summary_lines(report: dict[str, Any]) -> list[str]:
    s = report["summary"]
    a = report["anchors"]
    lines = [
        f"issue_structure_rework: {s['open_issues_examined']} open issues examined "
        f"(repo {report['repo']})",
        f"  anchors: found={a['found']} by_wp={len(a['by_wp'])} "
        f"ambiguous_wp={len(a['ambiguous_wp'])} unmatched={len(a['unmatched'])} "
        f"ignored_closed={a['ignored_closed']}",
        f"  outcomes: {s['outcomes']}",
        f"  project_matched={s['project_matched']} work_package_matched={s['work_package_matched']} "
        f"changed={s['changed_issues']}",
        f"  actions planned={s['actions_planned_total']} {s['actions_planned']}",
        f"  pending when anchor exists: {s['pending_when_anchor_exists']}",
        f"  dry_run={report['dry_run']} apply.performed={report['apply']['performed']} "
        f"applied={report['apply']['applied_count']} write_calls={report['apply']['write_calls']}",
    ]
    if report["apply"].get("idempotence_rerun"):
        rerun = report["apply"]["idempotence_rerun"]
        lines.append(
            f"  idempotence re-run: pending_actions={rerun.get('pending_actions')} "
            f"pending_changes={rerun.get('pending_changes')}"
        )
    return lines


def write_report(report: dict[str, Any], path: str) -> None:
    target = Path(path)
    target.parent.mkdir(parents=True, exist_ok=True)
    with target.open("w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")


# --------------------------------------------------------------------------- CLI


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Idempotent issue-structure rework to the ADR 0043 work-package lineage"
    )
    parser.add_argument("--repo", default=DEFAULT_REPO, help="GitHub owner/name")
    parser.add_argument("--plan", default=DEFAULT_PLAN, help="A3 remediation plan JSON")
    parser.add_argument("--registry", default=DEFAULT_REGISTRY, help="issue-registry/v1 JSON")
    parser.add_argument("--apply", action="store_true", help="apply the planned GitHub writes (default dry-run)")
    parser.add_argument(
        "--verify-idempotent",
        action="store_true",
        help="with --apply: re-read GitHub after applying and record the pending-change count",
    )
    parser.add_argument("--report", help="write the JSON report to this path")
    parser.add_argument("--report-check", help="validate a committed report (offline)")
    parser.add_argument("--json", action="store_true", help="print the full JSON report")
    parser.add_argument("--summary", action="store_true", help="print the human summary (default)")
    args = parser.parse_args(argv)

    if args.report_check:
        if args.apply:
            print("issue_structure_rework: --apply cannot be combined with --report-check", file=sys.stderr)
            return 2
        try:
            committed = _load_json(args.report_check)
        except (OSError, json.JSONDecodeError) as error:
            print(f"issue_structure_rework: {error}", file=sys.stderr)
            return 2
        problems = check_report(committed)
        if problems:
            for problem in problems:
                print(f"FAIL: {problem}", file=sys.stderr)
            return 1
        print(f"issue_structure_rework: report ok ({args.report_check})")
        return 0

    try:
        plan = _load_json(args.plan)
        registry = _load_json(args.registry)
        if not isinstance(plan, dict):
            raise ValueError(f"{args.plan}: expected a JSON object")
        if not isinstance(registry, dict) or not isinstance(registry.get("issues"), list):
            raise ValueError(f"{args.registry}: expected an issue-registry/v1 document")
        index = build_plan_index(plan)
        inputs = {
            "plan": {"path": str(args.plan), "sha256": sha256_file(args.plan), "projects": len(index.projects)},
            "registry": {"path": str(args.registry), "sha256": sha256_file(args.registry), "issues": len(registry["issues"])},
            "live": {"source": "gh api", "open_issues": None, "anchors": None},
        }
        open_issues = load_open_issues(args.repo)
        anchor_issues = load_anchor_issues(args.repo)
        inputs["live"] = {
            "source": "gh api",
            "open_issues": len(open_issues),
            "anchors": sum(1 for a in anchor_issues if state_of(a) == "OPEN"),
        }
        report = plan_all(index, open_issues, anchor_issues, inputs, args.repo)
    except (OSError, ValueError, json.JSONDecodeError, RuntimeError) as error:
        print(f"issue_structure_rework: {error}", file=sys.stderr)
        return 2

    if args.apply:
        try:
            report = apply_actions(report, args.repo)
        except RuntimeError as error:
            print(f"issue_structure_rework: {error}", file=sys.stderr)
            return 2
        if args.verify_idempotent:
            try:
                fresh_open = load_open_issues(args.repo)
                fresh_anchors = load_anchor_issues(args.repo)
                rerun = plan_all(index, fresh_open, fresh_anchors, report["inputs"], args.repo)
            except (RuntimeError, ValueError, json.JSONDecodeError) as error:
                print(f"issue_structure_rework: idempotence re-read failed: {error}", file=sys.stderr)
                return 2
            report["apply"]["idempotence_rerun"] = {
                "performed": True,
                "pending_actions": rerun["summary"]["actions_planned_total"],
                "pending_changes": rerun["summary"]["outcomes"].get("changed", 0),
                "outcomes": rerun["summary"]["outcomes"],
                "anchors_found": rerun["summary"]["anchors_found"],
            }
        if report["apply"]["failed"]:
            if args.report:
                write_report(report, args.report)
            for failure in report["apply"]["failed"]:
                print(f"FAIL: apply issue #{failure['issue']} {failure['kind']}: {failure['error']}", file=sys.stderr)
            return 1

    if args.report:
        write_report(report, args.report)
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        for line in summary_lines(report):
            print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
