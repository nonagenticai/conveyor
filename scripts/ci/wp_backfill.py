#!/usr/bin/env python3
"""Work-package lineage backfill mapping (ADR 0043) — deterministic mapping, report, guarded apply.

WHY THIS FILE EXISTS
--------------------
ADR 0043 (`docs/decisions/0043-work-package-pr-lineage.md`) settles the delivery lineage:
programme -> tranche -> project -> work package (anchor issue `wp:<uuid>`, one PR) -> task.
The 2026-12-26 A3 re-baseline (`docs/plans/architecture/a3-remediation-plan.json`) carries the
80 traced projects, 294 WBS `work_package` nodes and 3,155 typed `needs` edges; the snapshot programme's embedded
issue registry (`docs/design/data/programme.json`) carries the existing issues and their linked PRs.
Almost no existing unit issue carries a `wp:<uuid>` label and none names an A3 work package, so
the honest move is a deterministic mapping of what can be inferred WITHOUT guessing, a report of
the matched / ambiguous / unmatched sets with reasons, and an explicit, idempotent label apply
that never rewrites bodies and never touches closed superseded/decision/record issues.

THE RULES (pure and evidence-based; never invent a link)
--------------------------------------------------------
Project for an issue:
- exactly one known project-key label (plain `<KEY>` or `project:<KEY>`); a stale tranche label
  `T<n>` beside one other specific key resolves to the specific key; two or more remaining keys
  are `multiple_project_labels` (ambiguous);
- else a title prefix `<KEY> —`/`<KEY>:` (signal `title_prefix`);
- else WBS deliverable/output references `<KEY>:<output>` whose output class is declared by
  that project (signal `wbs_deliverable_ref`; several distinct keys are ambiguous);
- else the linked PRs' projects when they agree on one (signal `closes_pr_evidence`); PRs that
  resolve to different projects are `pr_projects_disagree`;
- conflicting signals across these rules are `project_signals_disagree`; none is
  `no_project_signal`.

Work package for an issue (within its resolved project, plus explicit UUID references):
- a `wp:<uuid>` label naming an A3 work package of the project (signal `wp_label`); a label
  whose UUID is not an A3 work package is reported `stale_wp_label` and never re-pointed;
- a full A3 work-package UUID in title/body (signal `wp_uuid`);
- a `<KEY>:<output>` token naming exactly one work package of the project (`wp_output_ref`);
- a work-package topic phrase (the title after the em dash, trailing `(RQ-xx)`/`(CON-xx)`
  stripped, >= 14 chars) appearing in the text and naming exactly one work package of the
  project (`wp_topic_phrase`);
- more than one candidate is `multiple_work_packages` (ambiguous); none is
  `no_work_package_signal`.

PR for a project/work package:
- labels / title prefix / body output refs as above; a `wp/<KEY>-<wp8>-<slug>` branch whose
  `wp8` names exactly one A3 work package (signals `branch_wp`, `wp_branch`);
- the projects/work packages of the issues it closes (`Closes #N` in the body,
  `closingIssuesReferences`, or the registry's `issue/<n>-` linkage);
- conflicting closed-issue projects are ambiguous (`pr_close_projects_disagree`).

APPLY (dry-run by default; `--apply` is the explicit flag)
-----------------------------------------------------------
Only `unit` issues whose state is explicitly `OPEN`, that are unprotected and unambiguously
matched are candidates:
- add the plain project-key label when the issue carries no project-key / `project:<KEY>` label;
- add `wp:<uuid>` when the work package matched and no `wp:` label is already present; an
  existing different/stale `wp:` label skips the whole candidate (`existing_wp_label`) so no
  project label is added either — the conflicting label is never stacked with a second one;
- a missing or unknown state is refused fail-closed (`state_not_open`); closed issues are never
  touched (`closed_issue`); issues closed as superseded/decision/record are reported `protected`
  regardless of state; bodies are NEVER rewritten (no code path).
The apply is idempotent: labels already present on the issue record need no call, so a second
run makes zero `gh` calls.

CLI:
    wp_backfill.py [--plan PATH] [--issues PATH] [--repo OWNER/NAME]
                   [--gh-issues FILE] [--gh-prs FILE] [--gh-live]
                   [--apply] [--report PATH] [--report-check PATH] [--json] [--summary]
Exit codes: 0 report/dry-run/application/check clean; 1 report-check mismatch or apply refusal;
2 unreadable input, missing gh or usage error.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any, Callable, Iterable

SCHEMA = "wp-backfill/v1"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_ISSUES = "docs/design/data/programme.json"
DEFAULT_REPO = "nonagenticai/conveyor"
MIN_TOPIC_LEN = 14

UUID_RE = re.compile(
    r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
)
OUTPUT_TOKEN_RE = re.compile(r"(?<![A-Za-z0-9_-])([A-Za-z][A-Za-z0-9-]{0,24}):([a-z][a-z0-9-]{1,40})")
CLOSES_RE = re.compile(r"(?i)\b(?:closes|fixes|resolves)\s*:?\s*#(\d+)\b")
ISSUE_BRANCH_RE = re.compile(r"^issue/(\d+)-")
WP_BRANCH_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
TITLE_SEP_RE = re.compile(r"\s*(?:—|–|-|:)\s+")
TOPIC_TAIL_RE = re.compile(r"\s*\((?:RQ|CON)-[0-9A-Za-z-]+\)\s*$")
PROTECTED_TITLE_RE = re.compile(r"^\s*(?:superseded\b|decision\b|record\s*:)", re.IGNORECASE)
PROTECTED_LABELS = frozenset({"decision", "superseded", "record"})


def sha256_file(path: str | Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _load_json(path: str | Path) -> Any:
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def _issue_labels(item: dict) -> list[str]:
    names: list[str] = []
    for label in item.get("labels") or []:
        if isinstance(label, str):
            names.append(label)
        elif isinstance(label, dict) and isinstance(label.get("name"), str):
            names.append(label["name"])
    return names


def _state(item: dict) -> str:
    """The issue state, explicitly — missing or blank is empty (never a default OPEN)."""
    raw = item.get("state")
    if not isinstance(raw, str) or not raw.strip():
        return ""
    return raw.strip().upper()


def _state_reason(item: dict) -> str:
    value = item.get("state_reason") or item.get("stateReason") or ""
    return str(value).strip().lower().replace("-", "_")


def _topic(title: str) -> str:
    text = title.split("—", 1)[1].strip() if "—" in title else title.strip()
    text = TOPIC_TAIL_RE.sub("", text).strip()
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
    needs_count: int


@dataclass
class PlanIndex:
    projects: dict[str, Project]
    project_order: list[str]
    wps_by_id: dict[str, WorkPackage]
    wps_by_project: dict[str, list[WorkPackage]]
    typed_needs_edges: int
    tranche_keys: frozenset[str] = field(default_factory=frozenset)

    def wp8(self, project_key: str, prefix: str) -> list[WorkPackage]:
        return [wp for wp in self.wps_by_project.get(project_key, []) if wp.id.startswith(prefix)]


def build_plan_index(plan: dict) -> PlanIndex:
    projects: dict[str, Project] = {}
    order: list[str] = []
    for row in plan.get("projects") or []:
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
        order.append(key)

    edges = plan.get("wbs_dependencies") or []
    needs_count: dict[str, int] = {}
    for edge in edges:
        if isinstance(edge, dict) and edge.get("from"):
            needs_count[str(edge["from"])] = needs_count.get(str(edge["from"]), 0) + 1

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
            needs_count=needs_count.get(node_id, 0),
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
    order.sort()
    tranche_keys = frozenset(k for k in projects if re.fullmatch(r"T\d+", k))
    return PlanIndex(
        projects=projects,
        project_order=order,
        wps_by_id=wps_by_id,
        wps_by_project=wps_by_project,
        typed_needs_edges=sum(1 for e in edges if isinstance(e, dict) and e.get("kind") == "needs"),
        tranche_keys=tranche_keys,
    )


# --------------------------------------------------------------------------- matching


def _label_project(issue: dict, index: PlanIndex) -> dict:
    labels = _issue_labels(issue)
    explicit_unknown: list[str] = []
    known: list[str] = []
    for label in labels:
        if label.startswith("project:"):
            key = label[len("project:"):]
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
            return {
                "project": specific[0],
                "signal": "project_label_specific",
                "candidates": specific,
            }
        return {
            "project": None,
            "ambiguous": True,
            "reason": "multiple_project_labels",
            "candidates": known,
        }
    if len(known) == 1:
        return {"project": known[0], "signal": "project_label", "candidates": known}
    if explicit_unknown:
        return {
            "project": None,
            "reason": "unknown_project_label",
            "candidates": explicit_unknown,
        }
    return {"project": None, "candidates": []}


def _title_prefix_project(title: str, index: PlanIndex) -> str | None:
    for key in sorted(index.projects, key=len, reverse=True):
        match = re.match(re.escape(key) + r"\s*(?:—|–|-|:)\s+", title or "")
        if match:
            return key
    return None


def _output_ref_projects(text: str, index: PlanIndex) -> tuple[set[str], dict[str, list[str]]]:
    found: set[str] = set()
    tokens: dict[str, list[str]] = {}
    for match in OUTPUT_TOKEN_RE.finditer(text or ""):
        key, output = match.group(1), match.group(2)
        project = index.projects.get(key)
        if project is None:
            continue
        if output not in project.output_classes:
            continue
        found.add(key)
        tokens.setdefault(key, []).append(f"{key}:{output}")
    return found, tokens


def _resolve_project(
    issue: dict,
    index: PlanIndex,
    linked_pr_projects: Iterable[str] = (),
    pr_projects_ambiguous: bool = False,
) -> dict:
    labelled = _label_project(issue, index)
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
    if not body and isinstance(issue.get("readiness"), dict):
        body = ""
    text = f"{title}\n{body}"

    signal_sets: list[tuple[str, set[str]]] = []
    prefix = _title_prefix_project(title, index)
    if prefix:
        signal_sets.append(("title_prefix", {prefix}))
    output_projects, _ = _output_ref_projects(text, index)
    if output_projects:
        signal_sets.append(("wbs_deliverable_ref", output_projects))
    pr_set = {p for p in linked_pr_projects if p}
    if pr_set:
        if pr_projects_ambiguous or len(pr_set) > 1:
            return {
                "project": None,
                "status": "ambiguous",
                "reason": "pr_projects_disagree",
                "candidates": sorted(pr_set),
            }
        signal_sets.append(("closes_pr_evidence", pr_set))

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
    return {
        "project": None,
        "status": "unmatched",
        "reason": "no_project_signal",
        "candidates": [],
    }


def _resolve_work_package(
    issue: dict,
    project: str | None,
    index: PlanIndex,
    linked_wps: Iterable[str] = (),
) -> dict:
    labels = _issue_labels(issue)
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
        if not label.startswith("wp:"):
            continue
        suffix = label[len("wp:"):]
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

    for wp_id in linked_wps:
        node = index.wps_by_id.get(wp_id)
        if node and (project is None or node.project_key == project):
            add(node.id, "linked_issue_work_package")

    if project:
        project_wps = index.wps_by_project.get(project, [])
        for node in project_wps:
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


# --------------------------------------------------------------------------- records


def _issue_record(number: int, raw: dict, project_res: dict, wp_res: dict) -> dict:
    record: dict[str, Any] = {
        "number": number,
        "state": _state(raw),
        "unit": "unit" in _issue_labels(raw),
        "title": str(raw.get("title") or ""),
    }
    if project_res.get("status") == "matched":
        record["project"] = project_res["project"]
        record["project_signal"] = project_res.get("signal")
        record["project_signals"] = project_res.get("signals", [])
    elif project_res.get("status") == "ambiguous":
        record["reason"] = project_res.get("reason")
        record["candidates"] = project_res.get("candidates", [])
    else:
        record["reason"] = project_res.get("reason")
        if project_res.get("candidates"):
            record["candidates"] = project_res.get("candidates")

    if wp_res.get("status") == "matched":
        record["work_package"] = wp_res["work_package"]
        record["work_package_signal"] = wp_res.get("signal")
        record["work_package_status"] = "matched"
    elif wp_res.get("status") == "ambiguous":
        record["work_package_status"] = "ambiguous"
        record["work_package_reason"] = wp_res.get("reason")
        record["work_package_candidates"] = wp_res.get("candidates", [])
    else:
        record["work_package_status"] = "unmatched"
        record["work_package_reason"] = wp_res.get("reason")
        if wp_res.get("detail"):
            record["work_package_detail"] = wp_res["detail"]
    return record


def _pr_refs(pr_number: int, pr_meta: dict, registry_refs: dict[int, set[int]]) -> set[int]:
    refs = set(registry_refs.get(pr_number, set()))
    if pr_meta:
        for ref in pr_meta.get("closingIssuesReferences") or []:
            if isinstance(ref, dict) and ref.get("number") is not None:
                refs.add(int(ref["number"]))
        for match in CLOSES_RE.finditer(str(pr_meta.get("body") or "")):
            refs.add(int(match.group(1)))
        branch = str(pr_meta.get("headRefName") or "")
        match = ISSUE_BRANCH_RE.match(branch)
        if match:
            refs.add(int(match.group(1)))
    return refs


def _branch_wp(
    branch: str, index: PlanIndex
) -> tuple[str | None, str | None, list[str]]:
    match = WP_BRANCH_RE.match(branch or "")
    if not match:
        return None, None, []
    key = match.group("project")
    wp8 = match.group("wp8")
    if key not in index.projects:
        return None, None, [f"unknown_project:{key}"]
    hits = index.wp8(key, wp8)
    if len(hits) == 1:
        return key, hits[0].id, []
    if len(hits) > 1:
        return key, None, [f"ambiguous_wp8:{wp8}"]
    return key, None, [f"unknown_wp8:{wp8}"]


def _resolve_pr(
    pr_number: int,
    meta: dict | None,
    refs: set[int],
    index: PlanIndex,
    issue_projects: dict[int, str | None],
    issue_wps: dict[int, str | None],
) -> dict:
    meta = meta or {}
    record: dict[str, Any] = {
        "number": pr_number,
        "state": str(meta.get("state") or ("MERGED" if meta.get("mergedAt") else "UNKNOWN")),
        "issues": sorted(refs),
    }
    label_res = _label_project(meta, index) if meta else {"project": None, "candidates": []}
    if label_res.get("ambiguous"):
        return {
            **record,
            "status": "ambiguous",
            "reason": label_res["reason"],
            "candidates": label_res.get("candidates", []),
        }
    branch_key, branch_wp, branch_notes = _branch_wp(str(meta.get("headRefName") or ""), index)
    if branch_notes:
        record["branch_notes"] = branch_notes

    signal_sets: list[tuple[str, set[str]]] = []
    if label_res.get("project"):
        signal_sets.append((label_res.get("signal") or "project_label", {label_res["project"]}))
    if branch_key:
        signal_sets.append(("branch_wp", {branch_key}))
    if meta:
        prefix = _title_prefix_project(str(meta.get("title") or ""), index)
        if prefix:
            signal_sets.append(("title_prefix", {prefix}))
        text = f"{meta.get('title') or ''}\n{meta.get('body') or ''}"
        output_projects, _ = _output_ref_projects(text, index)
        if output_projects:
            signal_sets.append(("wbs_deliverable_ref", output_projects))
    closed_projects = {issue_projects[n] for n in refs if issue_projects.get(n)}
    if closed_projects:
        signal_sets.append(("closes_issue_project", closed_projects))

    union: set[str] = set()
    for _, candidates in signal_sets:
        union |= candidates
    if len(union) > 1:
        return {
            **record,
            "status": "ambiguous",
            "reason": "pr_close_projects_disagree",
            "candidates": sorted(union),
        }
    if not union:
        reason = "no_linked_issue" if not refs else "no_project_signal"
        return {**record, "status": "unmatched", "reason": reason}
    project = next(iter(union))
    signals = [name for name, candidates in signal_sets if project in candidates]
    record.update({"project": project, "project_signal": signals[0], "project_signals": signals})

    # work package: branch wp8 first, then closed issues and text references
    wp_candidates: dict[str, list[str]] = {}
    if branch_wp:
        wp_candidates.setdefault(branch_wp, []).append("wp_branch")
    for n in refs:
        wp_id = issue_wps.get(n)
        if wp_id:
            node = index.wps_by_id.get(wp_id)
            if node and node.project_key == project:
                wp_candidates.setdefault(wp_id, []).append("closed_issue_work_package")
    if meta:
        text = f"{meta.get('title') or ''}\n{meta.get('body') or ''}"
        for node in index.wps_by_project.get(project, []):
            for output in node.outputs:
                if output in text:
                    wp_candidates.setdefault(node.id, []).append(f"wp_output_ref:{output}")
            if len(node.topic) >= MIN_TOPIC_LEN and node.topic in text.lower():
                wp_candidates.setdefault(node.id, []).append("wp_topic_phrase")
        for match in UUID_RE.finditer(text):
            node = index.wps_by_id.get(match.group(0))
            if node and node.project_key == project:
                wp_candidates.setdefault(node.id, []).append("wp_uuid")
    if len(wp_candidates) == 1:
        wp_id = next(iter(wp_candidates))
        record["work_package"] = wp_id
        record["work_package_signal"] = wp_candidates[wp_id][0]
        record["work_package_status"] = "matched"
    elif len(wp_candidates) > 1:
        record["work_package_status"] = "ambiguous"
        record["work_package_reason"] = "multiple_work_packages"
        record["work_package_candidates"] = sorted(wp_candidates)
    else:
        record["work_package_status"] = "unmatched"
        record["work_package_reason"] = "no_work_package_signal"
    record["status"] = "matched"
    return record


# --------------------------------------------------------------------------- inputs


def load_inputs(
    plan_path: str,
    issues_path: str,
    gh_issues_path: str | None = None,
    gh_prs_path: str | None = None,
    gh_live: bool = False,
    repo: str = DEFAULT_REPO,
    runner: Callable[[list[str]], str] | None = None,
) -> dict[str, Any]:
    plan = _load_json(plan_path)
    registry = _load_json(issues_path)
    if isinstance(registry, dict) and not isinstance(registry.get("issues"), list):
        embedded = registry.get("issue_registry")
        if isinstance(embedded, dict):
            registry = embedded
    if not isinstance(registry, dict) or not isinstance(registry.get("issues"), list):
        raise ValueError(f"{issues_path}: expected an issue-registry/v1 document with an issues list")

    gh_issues: list[dict] = []
    gh_prs: list[dict] = []
    inputs: dict[str, Any] = {
        "plan": {"path": str(plan_path), "sha256": sha256_file(plan_path)},
        "issues": {"path": str(issues_path), "sha256": sha256_file(issues_path)},
    }
    if gh_issues_path:
        raw = _load_json(gh_issues_path)
        gh_issues.extend(
            raw if isinstance(raw, list) else ([raw] if "number" in raw else raw.get("issues", []))
        )
        inputs["gh_issues"] = {"path": str(gh_issues_path), "sha256": sha256_file(gh_issues_path)}
    if gh_prs_path:
        raw = _load_json(gh_prs_path)
        gh_prs.extend(
            raw if isinstance(raw, list) else ([raw] if "number" in raw else raw.get("prs", []))
        )
        inputs["gh_prs"] = {"path": str(gh_prs_path), "sha256": sha256_file(gh_prs_path)}

    if gh_live:
        call = runner or _default_runner
        issue_raw = call(
            [
                "issue",
                "list",
                "--repo",
                repo,
                "--state",
                "all",
                "--limit",
                "3000",
                "--json",
                "number,title,body,labels,state,stateReason,createdAt,closedAt",
            ]
        )
        pr_raw = call(
            [
                "pr",
                "list",
                "--repo",
                repo,
                "--state",
                "all",
                "--limit",
                "3000",
                "--json",
                "number,title,body,headRefName,state,mergedAt,closingIssuesReferences,labels,createdAt,url",
            ]
        )
        live_issues = json.loads(issue_raw or "[]")
        live_prs = json.loads(pr_raw or "[]")
        gh_issues = live_issues
        gh_prs = live_prs
        inputs["gh_live"] = {
            "issues": len(live_issues),
            "prs": len(live_prs),
        }

    registry_issues = list(registry.get("issues") or [])
    issues_by_number: dict[int, dict] = {}
    for item in registry_issues:
        if isinstance(item, dict) and item.get("number") is not None:
            issues_by_number[int(item["number"])] = dict(item)
    # gh issues enrich the registry (body/state) and add issues newer than the registry snapshot.
    for item in gh_issues:
        if not isinstance(item, dict) or item.get("number") is None:
            continue
        number = int(item["number"])
        if number in issues_by_number:
            merged = dict(issues_by_number[number])
            merged["title"] = item.get("title") or merged.get("title") or ""
            if item.get("body") is not None:
                merged["body"] = item.get("body")
            if item.get("state"):
                merged["state"] = item.get("state")
            if item.get("stateReason") is not None:
                merged["stateReason"] = item.get("stateReason")
            if item.get("labels") is not None:
                merged["labels"] = item.get("labels")
            issues_by_number[number] = merged
        else:
            issues_by_number[number] = dict(item)

    prs_by_number: dict[int, dict] = {}
    for item in gh_prs:
        if isinstance(item, dict) and item.get("number") is not None:
            prs_by_number[int(item["number"])] = dict(item)

    registry_refs: dict[int, set[int]] = {}
    for number, item in issues_by_number.items():
        for pr in item.get("prs") or []:
            pr_number = pr.get("number") if isinstance(pr, dict) else pr
            if pr_number is None:
                continue
            registry_refs.setdefault(int(pr_number), set()).add(number)
            if int(pr_number) not in prs_by_number:
                prs_by_number[int(pr_number)] = {"number": int(pr_number)}

    return {
        "plan": plan,
        "inputs": inputs,
        "issues_by_number": issues_by_number,
        "prs_by_number": prs_by_number,
        "registry_refs": registry_refs,
    }


def _default_runner(argv: list[str]) -> str:
    proc = subprocess.run(["gh", *argv], capture_output=True, text=True)
    if proc.returncode != 0:
        raise RuntimeError(f"gh {' '.join(argv)} failed: {proc.stderr.strip()}")
    return proc.stdout


# --------------------------------------------------------------------------- mapping


def map_all(data: dict[str, Any], protection_aware: bool = True) -> dict[str, Any]:
    plan = data["plan"]
    index = build_plan_index(plan)
    issues_by_number: dict[int, dict] = data["issues_by_number"]
    prs_by_number: dict[int, dict] = data["prs_by_number"]
    registry_refs: dict[int, set[int]] = data["registry_refs"]

    pr_refs: dict[int, set[int]] = {}
    for pr_number, meta in prs_by_number.items():
        pr_refs[pr_number] = _pr_refs(pr_number, meta, registry_refs)
    issue_to_prs: dict[int, set[int]] = {}
    for pr_number, refs in pr_refs.items():
        for issue_number in refs:
            issue_to_prs.setdefault(issue_number, set()).add(pr_number)

    # pass 1: issues without PR evidence; then PRs; then issues with PR evidence; then PRs final.
    first_projects: dict[int, dict] = {}
    for number, item in issues_by_number.items():
        first_projects[number] = _resolve_project(item, index)
    issue_projects = {
        n: res.get("project") if res.get("status") == "matched" else None
        for n, res in first_projects.items()
    }
    issue_wps: dict[int, str | None] = {n: None for n in issues_by_number}
    for number, item in issues_by_number.items():
        project = issue_projects.get(number)
        wp_res = _resolve_work_package(item, project, index)
        issue_wps[number] = wp_res.get("work_package") if wp_res.get("status") == "matched" else None

    pr_records: dict[int, dict] = {}
    for pr_number, meta in prs_by_number.items():
        pr_records[pr_number] = _resolve_pr(
            pr_number, meta, pr_refs[pr_number], index, issue_projects, issue_wps
        )

    # pass 2: issue project resolution with PR evidence
    final_issue_res: dict[int, dict] = {}
    for number, item in issues_by_number.items():
        linked_projects: list[str] = []
        ambiguous = False
        for pr_number in issue_to_prs.get(number, set()):
            rec = pr_records.get(pr_number) or {}
            if rec.get("status") == "matched" and rec.get("project"):
                linked_projects.append(rec["project"])
            elif rec.get("status") == "ambiguous":
                ambiguous = True
        project_res = _resolve_project(item, index, linked_projects, ambiguous)
        project = project_res.get("project")
        wp_res = _resolve_work_package(item, project, index)
        if project_res.get("status") != "matched" and project_res.get("status") != "ambiguous":
            if wp_res.get("status") == "matched":
                node = index.wps_by_id.get(wp_res["work_package"])
                if node and node.project_key in index.projects:
                    project_res = {
                        "project": node.project_key,
                        "status": "matched",
                        "signal": "work_package_ref",
                        "signals": ["work_package_ref"],
                        "candidates": [node.project_key],
                    }
                    wp_res = _resolve_work_package(item, node.project_key, index)
        final_issue_res[number] = project_res

    issue_records: dict[int, dict] = {}
    for number in sorted(issues_by_number):
        item = issues_by_number[number]
        project_res = final_issue_res[number]
        project = project_res.get("project")
        wp_res = _resolve_work_package(item, project, index)
        issue_records[number] = _issue_record(number, item, project_res, wp_res)

    final_issue_projects = {
        n: rec.get("project") for n, rec in issue_records.items()
        if "project" in rec
    }
    final_issue_wps = {
        n: rec.get("work_package") for n, rec in issue_records.items()
        if rec.get("work_package")
    }
    final_pr_records: dict[int, dict] = {}
    for pr_number, meta in prs_by_number.items():
        final_pr_records[pr_number] = _resolve_pr(
            pr_number, meta, pr_refs[pr_number], index, final_issue_projects, final_issue_wps
        )

    return _build_report(
        plan=plan,
        index=index,
        data=data,
        issue_records=issue_records,
        pr_records=final_pr_records,
        issues_by_number=issues_by_number,
        protection_aware=protection_aware,
    )


def _count_by(items: list[dict], key: str) -> dict[str, int]:
    counts: dict[str, int] = {}
    for item in items:
        value = item.get(key)
        if value is None:
            continue
        counts[str(value)] = counts.get(str(value), 0) + 1
    return dict(sorted(counts.items()))


def _build_report(
    plan: dict,
    index: PlanIndex,
    data: dict[str, Any],
    issue_records: dict[int, dict],
    pr_records: dict[int, dict],
    issues_by_number: dict[int, dict],
    protection_aware: bool,
) -> dict[str, Any]:
    matched: list[dict] = []
    ambiguous: list[dict] = []
    unmatched: list[dict] = []
    for number in sorted(issue_records):
        record = issue_records[number]
        if "project" in record:
            matched.append(record)
        elif record.get("reason"):
            if record["reason"] in {
                "multiple_project_labels",
                "project_signals_disagree",
                "pr_projects_disagree",
            }:
                ambiguous.append(record)
            else:
                unmatched.append(record)
        else:
            unmatched.append(record)

    anchor_issues: dict[str, list[int]] = {}
    ambiguous_candidates: dict[str, list[int]] = {}
    for number in sorted(issue_records):
        record = issue_records[number]
        if not record.get("unit"):
            continue
        wp_id = record.get("work_package")
        if wp_id:
            anchor_issues.setdefault(wp_id, []).append(number)
        elif record.get("work_package_status") == "ambiguous":
            for candidate in record.get("work_package_candidates") or []:
                ambiguous_candidates.setdefault(candidate, []).append(number)

    work_packages: list[dict] = []
    anchored_ids: list[str] = []
    needs_ids: list[str] = []
    by_project: dict[str, dict[str, int]] = {}
    by_tranche: dict[str, dict[str, int]] = {}
    for wp in sorted(
        index.wps_by_id.values(), key=lambda w: (w.project_key, w.title, w.id)
    ):
        anchors = anchor_issues.get(wp.id, [])
        status = "anchored" if anchors else "needs_anchor"
        (anchored_ids if anchors else needs_ids).append(wp.id)
        project = index.projects.get(wp.project_key)
        tranche = str(project.tranche) if project and project.tranche is not None else "none"
        entry: dict[str, Any] = {
            "id": wp.id,
            "project_key": wp.project_key,
            "tranche": project.tranche if project else None,
            "title": wp.title,
            "status": wp.status,
            "anchor_status": status,
            "anchor_issues": anchors,
            "ambiguous_candidate_issues": sorted(ambiguous_candidates.get(wp.id, [])),
            "needs_count": wp.needs_count,
        }
        work_packages.append(entry)
        for bucket, key in ((by_project, wp.project_key), (by_tranche, tranche)):
            row = bucket.setdefault(key, {"total": 0, "anchored": 0, "needs_anchor": 0})
            row["total"] += 1
            row["anchored" if anchors else "needs_anchor"] += 1

    pr_matched: list[dict] = []
    pr_ambiguous: list[dict] = []
    pr_unmatched: list[dict] = []
    for number in sorted(pr_records):
        record = pr_records[number]
        if record.get("status") == "matched":
            pr_matched.append(record)
        elif record.get("status") == "ambiguous":
            pr_ambiguous.append(record)
        else:
            pr_unmatched.append(record)

    unit_matched = [r for r in matched if r.get("unit")]
    unit_ambiguous = [r for r in ambiguous if r.get("unit")]
    unit_unmatched = [r for r in unmatched if r.get("unit")]
    unit_wp_matched = [r for r in unit_matched if r.get("work_package")]
    unit_wp_ambiguous = [
        r for r in unit_matched if r.get("work_package_status") == "ambiguous"
    ]
    unit_wp_unmatched = [
        r for r in unit_matched if r.get("work_package_status") == "unmatched"
    ]

    stale_issues = [
        number
        for number, record in sorted(issue_records.items())
        if record.get("work_package_reason") == "stale_wp_label"
    ]

    protected_issues = []
    for number in sorted(issues_by_number):
        reason = protection_reason(issues_by_number[number]) if protection_aware else None
        if reason:
            protected_issues.append({"number": number, "reason": reason})

    apply_section = _apply_section(
        issue_records,
        issues_by_number,
        protected={p["number"]: p["reason"] for p in protected_issues},
    )

    summary: dict[str, Any] = {
        "projects": len(index.projects),
        "work_packages": len(index.wps_by_id),
        "typed_needs_edges": index.typed_needs_edges,
        "work_packages_anchored": len(anchored_ids),
        "work_packages_needing_anchor_issue": len(needs_ids),
        "work_packages_with_ambiguous_candidates": sum(
            1 for wp in work_packages if wp["ambiguous_candidate_issues"]
        ),
        "issues_total": len(issue_records),
        "unit_issues": sum(1 for r in issue_records.values() if r.get("unit")),
        "unit_issues_matched_to_project": len(unit_matched),
        "unit_issues_ambiguous": len(unit_ambiguous),
        "unit_issues_unmatched": len(unit_unmatched),
        "unit_issues_matched_to_work_package": len(unit_wp_matched),
        "unit_issues_ambiguous_work_package": len(unit_wp_ambiguous),
        "unit_issues_unmatched_work_package": len(unit_wp_unmatched),
        "unit_issue_project_signals": _count_by(unit_matched, "project_signal"),
        "unit_issue_ambiguous_reasons": _count_by(unit_ambiguous, "reason"),
        "unit_issue_unmatched_reasons": _count_by(unit_unmatched, "reason"),
        "unit_issue_work_package_reasons": _count_by(unit_wp_unmatched, "work_package_reason"),
        "stale_wp_label_issues": len(stale_issues),
        "prs": len(pr_records),
        "prs_matched_to_project": len(pr_matched),
        "prs_ambiguous": len(pr_ambiguous),
        "prs_unmatched": len(pr_unmatched),
        "prs_matched_to_work_package": sum(
            1 for r in pr_matched if r.get("work_package")
        ),
        "protected_issues": len(protected_issues),
        "apply_planned": len(apply_section["planned"]),
    }

    inputs = dict(data["inputs"])
    inputs["plan"]["projects"] = len(index.projects)
    inputs["plan"]["work_packages"] = len(index.wps_by_id)
    inputs["plan"]["typed_needs_edges"] = index.typed_needs_edges
    inputs["plan"]["measured_at"] = plan.get("measured_at")
    inputs["issues"]["issues"] = len(issue_records)

    return {
        "schema": SCHEMA,
        "inputs": inputs,
        "summary": summary,
        "work_package_coverage": {
            "total": len(work_packages),
            "anchored_count": len(anchored_ids),
            "needs_anchor_count": len(needs_ids),
            "anchored": sorted(anchored_ids),
            "needs_anchor": sorted(needs_ids),
            "by_project": dict(sorted(by_project.items())),
            "by_tranche": dict(sorted(by_tranche.items())),
        },
        "work_packages": work_packages,
        "issues": {"matched": matched, "ambiguous": ambiguous, "unmatched": unmatched},
        "prs": {"matched": pr_matched, "ambiguous": pr_ambiguous, "unmatched": pr_unmatched},
        "apply": apply_section,
    }


def protection_reason(issue: dict) -> str | None:
    """Why an issue must never be mutated (closed superseded / decision / record items)."""
    labels = {label.lower() for label in _issue_labels(issue)}
    title = str(issue.get("title") or "")
    body = str(issue.get("body") or "")
    state_reason = _state_reason(issue)
    lowered_title = title.lower()
    lowered_body = body.lower()
    if state_reason == "not_planned":
        return "not_planned"
    if "superseded" in title.lower() or "superseded by" in lowered_body:
        return "superseded"
    if "decision" in labels or PROTECTED_TITLE_RE.match(title) or "<!-- decision -->" in body:
        if "record" in labels or title.lower().startswith("record"):
            return "record"
        return "decision"
    if "record" in labels or lowered_title.startswith("record:"):
        return "record"
    if "superseded" in labels:
        return "superseded"
    return None


def _apply_section(
    issue_records: dict[int, dict],
    issues_by_number: dict[int, dict],
    protected: dict[int, str],
) -> dict[str, Any]:
    planned: list[dict] = []
    skipped_protected: list[dict] = []
    skipped_closed: list[dict] = []
    skipped_other: list[dict] = []
    for number in sorted(issue_records):
        record = issue_records[number]
        if not record.get("unit"):
            continue
        raw = issues_by_number.get(number) or {}
        labels = _issue_labels(raw)
        project = record.get("project")
        wp_id = record.get("work_package")
        needs_project_label = bool(project) and not any(
            (label.startswith("project:") and label[len("project:"):] in {project})
            or label == project
            for label in labels
        )
        existing_wp_labels = [label for label in labels if label.startswith("wp:")]
        wp_conflict = bool(
            wp_id
            and existing_wp_labels
            and f"wp:{wp_id}" not in existing_wp_labels
        )
        needs_wp_label = bool(
            wp_id
            and f"wp:{wp_id}" not in labels
            and not existing_wp_labels
        )
        if not needs_project_label and not needs_wp_label and not wp_conflict:
            continue
        if number in protected:
            skipped_protected.append({"number": number, "reason": protected[number]})
            continue
        state = _state(raw)
        if state == "CLOSED":
            skipped_closed.append({"number": number, "reason": "closed_issue"})
            continue
        if state != "OPEN":
            skipped_other.append(
                {
                    "number": number,
                    "reason": "state_not_open",
                    "state": state or "missing",
                }
            )
            continue
        if wp_conflict:
            skipped_other.append(
                {
                    "number": number,
                    "reason": "existing_wp_label",
                    "labels": existing_wp_labels,
                }
            )
            continue
        add_labels: list[str] = []
        if needs_project_label and project:
            add_labels.append(project)
        if needs_wp_label and wp_id:
            add_labels.append(f"wp:{wp_id}")
        if not add_labels:
            continue
        planned.append(
            {
                "number": number,
                "add_labels": add_labels,
                "project": project,
                "work_package": wp_id,
                "project_signal": record.get("project_signal"),
                "work_package_signal": record.get("work_package_signal"),
            }
        )
    return {
        "dry_run": True,
        "policy": "only unit issues with an explicit OPEN state; protected (superseded/decision/record), closed and missing/unknown-state issues never touched; conflicting wp labels skip the candidate; bodies never rewritten",
        "planned": planned,
        "applied": [],
        "skipped_protected": skipped_protected,
        "skipped_closed_count": len(skipped_closed),
        "skipped_closed": skipped_closed,
        "skipped_other": skipped_other,
    }


# --------------------------------------------------------------------------- report check


CORE_SECTIONS = ("summary", "work_package_coverage", "work_packages", "issues", "prs")


def check_report(report: dict, fresh: dict, plan_path: str, issues_path: str) -> list[str]:
    problems: list[str] = []
    declared = report.get("inputs") or {}
    if (declared.get("plan") or {}).get("sha256") != sha256_file(plan_path):
        problems.append("plan digest differs from the committed report")
    if (declared.get("issues") or {}).get("sha256") != sha256_file(issues_path):
        problems.append("issues digest differs from the committed report")
    for section in CORE_SECTIONS:
        if report.get(section) != fresh.get(section):
            problems.append(f"section {section} differs from a fresh dry-run")
    return problems


# --------------------------------------------------------------------------- apply


def apply_labels(
    report: dict,
    repo: str,
    runner: Callable[[list[str]], str] | None = None,
) -> dict[str, Any]:
    call = runner or _default_runner
    applied: list[dict] = []
    for item in report.get("apply", {}).get("planned", []):
        args = ["issue", "edit", str(item["number"]), "--repo", repo]
        for label in item["add_labels"]:
            args.extend(["--add-label", label])
        call(args)
        applied.append(
            {
                "number": item["number"],
                "added": list(item["add_labels"]),
            }
        )
    report["apply"]["dry_run"] = False
    report["apply"]["applied"] = applied
    return report


# --------------------------------------------------------------------------- output


def summary_lines(report: dict) -> list[str]:
    s = report["summary"]
    lines = [
        f"wp_backfill: {s['projects']} projects, {s['work_packages']} work packages, "
        f"{s['typed_needs_edges']} typed needs edges",
        f"  work packages: {s['work_packages_anchored']} anchored, "
        f"{s['work_packages_needing_anchor_issue']} need a new anchor issue "
        f"({s['work_packages_with_ambiguous_candidates']} with ambiguous candidates)",
        f"  unit issues: {s['unit_issues']} total; "
        f"{s['unit_issues_matched_to_project']} matched to a project, "
        f"{s['unit_issues_ambiguous']} ambiguous, {s['unit_issues_unmatched']} unmatched; "
        f"{s['unit_issues_matched_to_work_package']} matched to a work package",
        f"  unit issue project signals: {s['unit_issue_project_signals']}",
        f"  unit issue ambiguous reasons: {s['unit_issue_ambiguous_reasons']}",
        f"  unit issue unmatched reasons: {s['unit_issue_unmatched_reasons']}",
        f"  unit issue work-package reasons: {s['unit_issue_work_package_reasons']}",
        f"  PRs: {s['prs']} total; {s['prs_matched_to_project']} matched, "
        f"{s['prs_ambiguous']} ambiguous, {s['prs_unmatched']} unmatched; "
        f"{s['prs_matched_to_work_package']} matched to a work package",
        f"  stale wp labels: {s['stale_wp_label_issues']} issue(s); "
        f"protected issues: {s['protected_issues']}",
        f"  apply: dry_run={report['apply']['dry_run']} planned={len(report['apply']['planned'])} "
        f"applied={len(report['apply']['applied'])} "
        f"protected={len(report['apply']['skipped_protected'])} "
        f"closed={report['apply']['skipped_closed_count']}",
    ]
    return lines


def write_report(report: dict, path: str) -> None:
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=2, sort_keys=True)
        handle.write("\n")


# --------------------------------------------------------------------------- CLI


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Deterministic work-package lineage backfill mapping and guarded label apply"
    )
    parser.add_argument("--plan", default=DEFAULT_PLAN, help="A3 remediation plan JSON")
    parser.add_argument("--issues", default=DEFAULT_ISSUES, help="issue-registry/v1 JSON")
    parser.add_argument("--repo", default=DEFAULT_REPO, help="GitHub owner/name for gh calls")
    parser.add_argument("--gh-issues", help="json from `gh issue list --json number,title,body,labels,state,stateReason,createdAt`")
    parser.add_argument("--gh-prs", help="json from `gh pr list --json number,title,body,headRefName,state,mergedAt,closingIssuesReferences,labels,createdAt,url`")
    parser.add_argument("--gh-live", action="store_true", help="read all issues and PRs from gh at run time")
    parser.add_argument("--apply", action="store_true", help="apply the planned labels through gh (default is dry-run)")
    parser.add_argument("--report", help="write the JSON report to this path")
    parser.add_argument("--report-check", help="compare a committed report with a fresh dry-run")
    parser.add_argument("--json", action="store_true", help="print the full JSON report")
    parser.add_argument("--summary", action="store_true", help="print the human summary (default)")
    args = parser.parse_args(argv)

    if args.apply and args.report_check:
        print("wp_backfill: --apply cannot be combined with --report-check", file=sys.stderr)
        return 2

    try:
        data = load_inputs(
            args.plan,
            args.issues,
            args.gh_issues,
            args.gh_prs,
            gh_live=args.gh_live,
            repo=args.repo,
        )
        report = map_all(data)
    except (OSError, ValueError, json.JSONDecodeError, RuntimeError) as error:
        print(f"wp_backfill: {error}", file=sys.stderr)
        return 2

    if args.report_check:
        try:
            committed = _load_json(args.report_check)
        except (OSError, json.JSONDecodeError) as error:
            print(f"wp_backfill: {error}", file=sys.stderr)
            return 2
        problems = check_report(committed, report, args.plan, args.issues)
        if problems:
            for problem in problems:
                print(f"FAIL: {problem}", file=sys.stderr)
            return 1
        print(f"wp_backfill: report matches ({args.report_check})")
        return 0

    if args.apply:
        try:
            report = apply_labels(report, args.repo)
        except RuntimeError as error:
            print(f"wp_backfill: {error}", file=sys.stderr)
            return 2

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
