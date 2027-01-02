#!/usr/bin/env python3
"""Hierarchical branch/merge model (ADR 0044) — the pure resolver and contract.

WHY THIS FILE EXISTS
--------------------
The owner direction 2026-12-27 makes the delivery lineage a branch hierarchy:

    main  <-  tranche/<n>-<slug>  <-  project/<KEY>  <-  commits of its work packages

A tranche and a project are long-living branches. A project has ONE pull request, into its tranche
(owner decision 2026-12-31). A work package is commits on `project/<KEY>`, or on a
`wp/<project-key>-<wp8>-<slug>` branch merged into it without a PR; a task is a commit.
`main` receives only completed tranches. This module makes the hierarchy checkable offline.

PURE BY CONSTRUCTION: no network, git, clock or filesystem access outside the CLI loaders. The
shared rules are imported from `scripts/ci/work_package_lineage.py` so the two contracts cannot
drift: branch shapes (`wp/`, legacy `issue/`), the unique active tranche, the accepted scope
baseline, WBS `needs` edges and the task/duplicate-PR refusals.

THE RULES
---------
- Branch shapes: `main`; `tranche/<n>-<slug>`; `project/<KEY>`; `wp/<project-key>-<wp8>-<slug>`
  (ADR 0043); legacy `issue/<n>-<slug>` (grandfathered, targets main). A `task/...` branch is
  refused `task_branch_forbidden` — a task is a commit on the work-package branch.
- PR target: a work package has no PR (`package_pr_retired`), except one opened before
  `PACKAGE_PR_UNTIL`, which targets `project/<KEY>` (`wrong_base` otherwise); a project branch
  PR targets the tranche branch of the project's tranche (`project_tranche_mismatch`); a tranche
  branch PR targets `main`; a legacy issue PR targets `main`.
- Roll-up ladder: `project/<KEY>` merges into its tranche branch only when its PR body lists every
  work package of the project (its accepted scope baseline when present, else all its WBS work
  packages) by full id, each with its own `@verify` scenarios (`package_list_gaps`). Those run and
  pass at the PR head (`rollup_scenarios.py`). The packages are accepted after that merge, on its one
  merge commit. `tranche/<n>-<slug>` merges into `main` only when every work package is `accepted`
  (`project_incomplete`), every project of the tranche is complete and every `depends_on_tranches` prerequisite is complete
  (`tranche_incomplete`, `tranche_dependency_open`). A roll-up PR body carries
  `Rolls-up: project <KEY>` or `Rolls-up: tranche <n>` (`rollup_marker_missing`).
- Order of execution: the A3 `needs` edges fix the order. Within a project a work package is
  ready only when every `needs` prerequisite is accepted; the topological order is deterministic
  (position, then id). A project is admitted only when it is in the unique active tranche (when
  one is in force) and its project-level `needs` prerequisites are complete; a tranche's
  `depends_on_tranches` prerequisites must be complete.
- CI per level (`ci_plan`, `merge_policy`): task commits push to `wp/**` run only the free
  `preflight.yml` compile loop; a work-package PR against its project branch runs one
  `ci-public` pull_request suite with the eight required contexts, no merge queue, strict
  up-to-date and a squash merge; a project roll-up PR runs one pull_request suite plus the
  `branch-model` check; a tranche->main PR runs one pull_request suite plus the main merge queue
  (HEADGREEN/build-1) and one push-to-main validation; `project/**` and `tranche/**` get no
  push CI (they move only by merged roll-up PRs).
- PR-as-commit prevention: a task never owns a branch or PR (`task_branch_forbidden`,
  `task_pr_forbidden`); a second PR naming the same `wp:<uuid>` is refused
  `duplicate_work_package_pr` (work_package_lineage.lineage_verdict).

`scripts/ci/tests/branch_model.sh` is the offline matrix (BM.1-BM.8).
"""

from __future__ import annotations

import argparse
import functools
import json
import re
import sys
import unicodedata
from collections import Counter
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import work_package_lineage as lineage  # noqa: E402  (single source of the lineage rules)

SCHEMA = "branch-model/v1"

MAIN = "main"
TRANCHE_BRANCH_RE = re.compile(r"^tranche/(?P<number>\d+)-(?P<slug>[a-z0-9][a-z0-9-]*)$")
PROJECT_BRANCH_RE = re.compile(r"^project/(?P<key>[A-Za-z0-9][A-Za-z0-9._-]*)$")
# Brings main into its tranche; `sync_main.py` proves that it carries nothing else.
SYNC_BRANCH_RE = re.compile(r"^sync/(?P<number>\d+)-main$")
TASK_BRANCH_RE = re.compile(r"^tasks?/(?P<rest>.+)$")
ROLLUP_RE = re.compile(
    r"(?im)^\s*rolls-up:\s*(?P<kind>project|tranche)\s+(?P<value>[A-Za-z0-9._-]+)\s*$"
)

# The nine live required contexts of `main` (classic protection, 2026-12-27). A ruleset for
# `project/**` and `tranche/**` requires the same names. `checks` holds
# the `branch-model` result of a roll-up PR (`pr_checks_verdict.py`).
REQUIRED_CONTEXTS = (
    "no-private-refs",
    "image",
    "secret-scan",
    "service-image",
    "walk-gate",
    "web-gate",
    "design-pack",
    "checks-fast",
    "checks",
)
# A package PR that was already open when the owner chose one PR per project may still finish: on
# 2026-12-31 those were #4682, #4690 and #4693. One opened from this moment is refused.
PACKAGE_PR_UNTIL = "2026-12-31T11:00:00Z"
# Where neither a comment nor code counts as the text of a PR body.
INERT_RE = re.compile(r"<!--.*?-->|^ {0,3}(`{3,}|~{3,}).*?^ {0,3}\1[^\n]*$|`[^`\n]+`", re.S | re.M)
# The plan the live packages were made from. They got new ids; many branches and issues have the old.
A3_PLAN = Path(__file__).resolve().parents[2] / "docs/plans/architecture/a3-remediation-plan.json"
ROLLUP_CONTEXTS = REQUIRED_CONTEXTS + ("branch-model",)
COMPLETE_TRANCHE_STATES = frozenset({"closed", "complete", "completed", "done"})

Gap = lineage.Gap


def _dedupe(gaps: list[Gap]) -> list[Gap]:
    return lineage._dedupe(gaps)


def _gap_dicts(gaps: list[Gap]) -> list[dict[str, str]]:
    return [gap.as_dict() for gap in gaps]


def _strip_ref(ref: str) -> str:
    text = (ref or "").strip()
    for prefix in ("refs/heads/", "origin/"):
        if text.startswith(prefix):
            text = text[len(prefix) :]
    return text


def parse_branch(ref: str) -> dict[str, Any] | None:
    """Parse a branch ref to its hierarchy level; None for any other shape.

    Kinds: `main`, `tranche` (number, slug), `project` (project_key), `wp` (project_key, wp8,
    slug — ADR 0043), `sync` (number — main into its tranche), `legacy_issue` (issue, slug — grandfathered), `task` (a refused shape).
    """
    text = _strip_ref(ref)
    if not text:
        return None
    if text == MAIN:
        return {"kind": "main", "ref": MAIN}
    match = TRANCHE_BRANCH_RE.match(text)
    if match:
        return {
            "kind": "tranche",
            "number": int(match.group("number")),
            "slug": match.group("slug"),
            "ref": text,
        }
    match = PROJECT_BRANCH_RE.match(text)
    if match:
        return {"kind": "project", "project_key": match.group("key"), "ref": text}
    match = SYNC_BRANCH_RE.match(text)
    if match:
        return {"kind": "sync", "number": int(match.group("number")), "ref": text}
    match = TASK_BRANCH_RE.match(text)
    if match:
        return {"kind": "task", "rest": match.group("rest"), "ref": text}
    parsed = lineage.parse_branch(text)
    if parsed and parsed["kind"] == "wp":
        return {**parsed, "ref": text}
    if parsed and parsed["kind"] == "legacy_issue":
        return {**parsed, "ref": text}
    return None


def is_sync(head_ref: str, base_ref: str) -> bool:
    """Whether this PR brings main into the tranche that its head names."""
    head, base = parse_branch(head_ref), parse_branch(base_ref)
    return bool(head and base) and head["kind"] == "sync" and base["kind"] == "tranche" and head["number"] == base["number"]


def _normalise(record: Any) -> dict[str, Any]:
    """The lineage record plus the project-level `dependencies` object the lineage drops."""
    raw = record if isinstance(record, dict) else {}
    norm = lineage.normalize_record(record)
    deps = raw.get("dependencies")
    if deps is None and isinstance(raw.get("msp"), dict):
        deps = raw["msp"].get("dependencies")
    norm["dependencies"] = deps if isinstance(deps, dict) else {}
    return norm


def _project_for_key(record: dict[str, Any], key: str) -> dict[str, Any] | None:
    for project in record["projects"]:
        if str(project.get("key")) == str(key):
            return project
    return None


def tranche_branch(row: dict[str, Any]) -> str | None:
    """The one branch of a tranche: its number and its name in the record. None without a name."""
    name = unicodedata.normalize("NFKD", str(row.get("name") or "")).encode("ascii", "ignore").decode("ascii")
    slug = re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")
    return f"tranche/{lineage._int_value(row.get('number'))}-{slug}" if slug else None


def tranche_name_gaps(record: dict[str, Any], branch: dict[str, Any], row: dict[str, Any] | None = None) -> list[Gap]:
    """Why a tranche branch is not the branch of a tranche in the record: of `row`, when a project says which."""
    row = row or lineage.tranche_row(record, branch["number"])
    if row is None:
        return [Gap("unknown_tranche", f"{branch['ref']}: tranche {branch['number']} is not in the programme record")]
    want = tranche_branch(row)
    if want == branch["ref"]:
        return []
    if want is None:
        return [Gap("tranche_name_missing", f"tranche {branch['number']} has no name in the record, so its branch cannot be known; give it one")]
    return [Gap("tranche_name_wrong", f"tranche {branch['number']} is {row['name']!r} in the record, so its one branch is {want}, not {branch['ref']}")]


def tranche_projects(record: dict[str, Any], number: int) -> list[dict[str, Any]]:
    """The projects of a tranche: record membership union the tranche row's `projects` keys."""
    record = _normalise(record)
    seen: dict[str, dict[str, Any]] = {}
    for project in record["projects"]:
        if lineage.project_tranche_number(record, project) == number:
            seen[str(project.get("key"))] = project
    row = lineage.tranche_row(record, number)
    if row is not None and isinstance(row.get("projects"), list):
        for key in row["projects"]:
            project = _project_for_key(record, str(key))
            if project is not None:
                seen[str(project.get("key"))] = project
    return [seen[key] for key in sorted(seen)]


def expected_base(head_ref: str, record: Any = None) -> dict[str, Any] | None:
    """The base branch a PR from `head_ref` must target (None when the head cannot PR)."""
    head = parse_branch(head_ref)
    if head is None or head["kind"] in ("main", "task"):
        return None
    if head["kind"] == "wp":
        return {"kind": "project", "project_key": head["project_key"], "ref": f"project/{head['project_key']}"}
    if head["kind"] == "project":
        number = None
        if record is not None:
            norm = _normalise(record)
            project = _project_for_key(norm, head["project_key"])
            if project is not None:
                number = lineage.project_tranche_number(norm, project)
        return {"kind": "tranche", "number": number, "ref": "tranche/<n>-<slug>"}
    if head["kind"] == "sync":
        return {"kind": "tranche", "number": head["number"], "ref": f"tranche/{head['number']}-<slug>"}
    if head["kind"] == "tranche":
        return {"kind": "main", "ref": MAIN}
    if head["kind"] == "legacy_issue":
        return {"kind": "main", "ref": MAIN}
    return None


def pr_target_gaps(head_ref: str, base_ref: str, record: Any = None) -> list[Gap]:
    """Why a PR head/base pair breaks the hierarchy (empty when it is a valid target)."""
    head = parse_branch(head_ref)
    base = parse_branch(base_ref)
    gaps: list[Gap] = []
    if head is None:
        gaps.append(
            Gap(
                "unknown_branch_shape",
                f"branch {head_ref!r} is not tranche/<n>-<slug>, project/<KEY>, "
                "wp/<project-key>-<wp8>-<slug>, sync/<n>-main, main or legacy issue/<n>-<slug>",
            )
        )
    if base is None:
        gaps.append(
            Gap(
                "unknown_base_shape",
                f"base {base_ref!r} is not tranche/<n>-<slug>, project/<KEY> or main",
            )
        )
    if gaps:
        return _dedupe(gaps)
    if head["kind"] == "task":
        return [
            Gap(
                "task_branch_forbidden",
                f"branch {head['ref']} is a task branch; a task is a commit on the work-package "
                "branch and never its own branch or PR",
            )
        ]
    if head["kind"] == "main":
        return [Gap("head_is_main", "a PR head cannot be main")]
    norm = _normalise(record) if record is not None else None
    own = None  # the tranche of the project that this PR rolls up
    if head["kind"] == "wp":
        if base["kind"] != "project" or base["project_key"] != head["project_key"]:
            gaps.append(
                Gap(
                    "wrong_base",
                    f"work-package branch {head['ref']} must target "
                    f"project/{head['project_key']}, not {base['ref']}",
                )
            )
        if norm is not None and _project_for_key(norm, head["project_key"]) is None:
            gaps.append(
                Gap(
                    "unknown_project",
                    f"work-package branch {head['ref']} names project "
                    f"{head['project_key']} which is not in the programme record",
                )
            )
    elif head["kind"] == "project":
        if base["kind"] != "tranche":
            gaps.append(
                Gap(
                    "wrong_base",
                    f"project branch {head['ref']} must target its tranche branch "
                    f"tranche/<n>-<slug>, not {base['ref']}",
                )
            )
        if norm is not None:
            project = _project_for_key(norm, head["project_key"])
            if project is None:
                gaps += _behind_plan(head["project_key"]) or [
                    Gap(
                        "unknown_project",
                        f"project branch {head['ref']} names project {head['project_key']} "
                        "which is not in the programme record",
                    )
                ]
            else:
                number = lineage.project_tranche_number(norm, project)
                own = lineage.project_tranche(norm, project)
                if number is None:
                    gaps.append(
                        Gap(
                            "project_tranche_unknown",
                            f"project {head['project_key']} has no tranche in the programme record",
                        )
                    )
                elif base["kind"] == "tranche" and base["number"] != number:
                    gaps.append(
                        Gap(
                            "project_tranche_mismatch",
                            f"project {head['project_key']} is in tranche {number} but base "
                            f"{base['ref']} is tranche {base['number']}",
                        )
                    )
    elif head["kind"] == "sync":
        if base["kind"] != "tranche":
            gaps.append(Gap("wrong_base", f"sync branch {head['ref']} must target tranche/{head['number']}-<slug>, not {base['ref']}"))
        elif base["number"] != head["number"]:
            gaps.append(Gap("sync_tranche_mismatch", f"sync branch {head['ref']} is for tranche {head['number']}, not {base['ref']}"))
    elif head["kind"] == "tranche":
        if base["kind"] != "main":
            gaps.append(
                Gap(
                    "wrong_base",
                    f"tranche branch {head['ref']} must target main, not {base['ref']}",
                )
            )
    elif head["kind"] == "legacy_issue":
        if base["kind"] != "main":
            gaps.append(
                Gap(
                    "wrong_base",
                    f"legacy issue branch {head['ref']} targets main, not {base['ref']}",
                )
            )
    if norm is not None:
        for side in (head, base):
            if side["kind"] == "tranche":
                gaps += tranche_name_gaps(norm, side, own if own and lineage._int_value(own.get("number")) == side["number"] else None)
    return _dedupe(gaps)


def target_verdict(head_ref: str, base_ref: str, record: Any = None) -> dict[str, Any]:
    """The PR-target verdict: ready or refused with named gaps."""
    gaps = pr_target_gaps(head_ref, base_ref, record)
    head = parse_branch(head_ref)
    base = parse_branch(base_ref)
    return {
        "schema": SCHEMA,
        "ready": not gaps,
        "gaps": _gap_dicts(gaps),
        "gap_codes": sorted({gap.code for gap in gaps}),
        "head": head,
        "base": base,
        "expected_base": expected_base(head_ref, record),
    }


def package_pr_gaps(head_ref: str, created_at: str | None) -> list[Gap]:
    """A `wp/` branch has no PR of its own, unless GitHub opened that PR before the change."""
    head = parse_branch(head_ref)
    if head is None or head["kind"] != "wp":
        return []
    if re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ", created_at or "") and created_at < PACKAGE_PR_UNTIL:
        return []
    key = head["project_key"]
    return [
        Gap(
            "package_pr_retired",
            f"a work package has no PR of its own since {PACKAGE_PR_UNTIL} (this one: "
            f"{created_at or 'no date'}); merge {head['ref']} into project/{key} and push that, then list "
            f"the package in the one PR of the project, project/{key} -> its tranche",
        )
    ]


def rollup_marker(body: str) -> dict[str, Any] | None:
    """The `Rolls-up: project <KEY>` / `Rolls-up: tranche <n>` marker of a roll-up PR body."""
    match = ROLLUP_RE.search(body or "")
    if not match:
        return None
    kind = match.group("kind").lower()
    value: Any = match.group("value")
    if kind == "tranche":
        try:
            value = int(value)
        except ValueError:
            return None
    return {"kind": kind, "value": value}


def rollup_marker_gaps(body: str, head: dict[str, Any]) -> list[Gap]:
    """The marker a project or tranche roll-up PR body must carry for this head branch."""
    marker = rollup_marker(body)
    if head["kind"] == "project":
        if marker is None or marker["kind"] != "project" or str(marker["value"]) != head["project_key"]:
            return [
                Gap(
                    "rollup_marker_missing",
                    f"project roll-up PR body must carry `Rolls-up: project {head['project_key']}`",
                )
            ]
    elif head["kind"] == "tranche":
        if marker is None or marker["kind"] != "tranche" or marker["value"] != head["number"]:
            return [
                Gap(
                    "rollup_marker_missing",
                    f"tranche roll-up PR body must carry `Rolls-up: tranche {head['number']}`",
                )
            ]
    return []


def _accepted_ids(record: dict[str, Any], accepted: Any = None) -> set[str]:
    if accepted is not None:
        return {str(item) for item in accepted}
    return {
        str(node.get("id"))
        for node in record["wbs_nodes"]
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("status") or "").strip().lower() == "accepted"
    }


def project_work_packages(record: Any, project_key: str) -> list[dict[str, Any]]:
    """The WBS work packages of a project: its accepted scope baseline when present, else all."""
    norm = _normalise(record)
    project = _project_for_key(norm, project_key)
    if project is None:
        return []
    nodes = [
        node
        for node in norm["wbs_nodes"]
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("project_id")) == str(project.get("id"))
    ]
    baseline = lineage.accepted_scope_baseline(norm, project.get("id"))
    scoped = lineage.baseline_wbs_ids(baseline) if baseline else set()
    if scoped:
        nodes = [node for node in nodes if str(node.get("id")) in scoped]
    return sorted(nodes, key=lambda node: (int(node.get("position") or 0), str(node.get("id"))))


@functools.lru_cache(maxsize=1)
def plan_packages() -> dict[str, tuple[str, str]]:
    """The plan's work packages: old id -> (project key, title)."""
    plan = lineage.normalize_record(json.loads(A3_PLAN.read_text(encoding="utf-8")))
    keys = {str(row.get("id")): str(row.get("key")) for row in plan["projects"]}
    return {
        str(node.get("id")).lower(): (keys.get(str(node.get("project_id")), ""), str(node.get("title") or ""))
        for node in plan["wbs_nodes"]
        if node.get("kind") == "work_package"
    }


def _behind_plan(project_key: str) -> list[Gap]:
    """The refusal when the record lacks what the plan has of a project."""
    planned = sum(1 for key, _ in plan_packages().values() if key == project_key)
    if not planned:
        return []
    return [
        Gap(
            "record_out_of_date",
            f"the record has no work package of project {project_key}, and the plan has {planned}; the record "
            "is out of date, so refresh its data and let publish-pack.yml publish it from main",
        )
    ]


def _outside_scope(project_key: str, name: str, scope: dict[str, Any]) -> Gap:
    """Why a listed id is no package of the project, with the live id of an old one."""
    if name not in plan_packages():
        return Gap(
            "package_unknown",
            f"work package {name} is not in the scope of project {project_key} in this record; "
            "take the id from the live record, or refresh the record when the package is newer",
        )
    key, title = plan_packages()[name]
    live = [one for one, node in scope.items() if key == project_key and node.get("title") == title]
    said = f"its live id is {live[0]}" if len(live) == 1 else "no single live package has its title, so look the id up"
    return Gap("package_id_replaced", f"{name} ({title}) is an old id from the plan; {said}")


def project_scope_gaps(record: Any, project_key: str) -> list[Gap]:
    """Why the scope of a project cannot be read, or holds a cancelled package."""
    norm = _normalise(record)
    project = _project_for_key(norm, project_key)
    if project is None:
        return _behind_plan(project_key) or [
            Gap("unknown_project", f"project {project_key} is not in the programme record")
        ]
    nodes = project_work_packages(norm, project_key)
    if not nodes:
        outside = [
            node
            for node in norm["wbs_nodes"]
            if isinstance(node, dict)
            and node.get("kind") == "work_package"
            and str(node.get("project_id")) == str(project.get("id"))
        ]
        if outside:
            return [
                Gap(
                    "project_no_work_packages",
                    f"project {project_key} has {len(outside)} work package(s) and none is in its "
                    "approved scope baseline; completeness cannot be proven",
                )
            ]
        rows = [node for node in norm["wbs_nodes"] if isinstance(node, dict)]
        kinds = Counter(str(node.get("kind")) for node in rows if str(node.get("project_id")) == str(project.get("id")))
        if kinds:
            return _behind_plan(project_key) or [
                Gap(
                    "project_no_work_packages",
                    f"the record of project {project_key} (id {project.get('id')}) is wrong: its work breakdown has "
                    f"{', '.join(f'{count} {kind}' for kind, count in sorted(kinds.items()))} and no work package, so "
                    "nothing in it can be delivered or accepted. Add its work packages to the record, take and approve "
                    "a scope baseline, and let publish-pack.yml publish the record",
                )
            ]
        # The plan and the live record give some projects different ids (REMED, PROMPT-PARTS). A
        # project is found by its key and its packages by the id beside that key, in one record.
        known = {str(row.get("id")) for row in norm["projects"]}
        strays = {str(node.get("project_id")): node for node in rows
                  if node.get("kind") == "work_package" and str(node.get("project_id")) not in known}
        if strays:
            named = ", ".join(f"{name} ({strays[name].get('title') or 'untitled'})" for name in sorted(strays)[:3])
            return [
                Gap(
                    "project_ids_disagree",
                    f"project {project_key} has id {project.get('id')} in the record, and nothing in the work breakdown "
                    f"names that id. {len(strays)} other project id(s) in the work breakdown belong to no project: {named}. "
                    "Either this file mixes the plan with the live record, so read one snapshot, or the record has the "
                    "packages under a wrong project id or has none for this project, so correct it there",
                )
            ]
        return _behind_plan(project_key) or [
            Gap(
                "project_no_work_packages",
                f"project {project_key} has no WBS work_package node in its scope; "
                "completeness cannot be proven",
            )
        ]
    return [
        Gap(
            "project_incomplete",
            f"work package {node.get('id')} ({node.get('title') or 'untitled'}) is cancelled, not accepted; "
            "take a cancelled package out of the scope with a change request and a new approved "
            "scope baseline",
        )
        for node in nodes
        if node.get("status") == "cancelled"
    ]


def project_rollup_gaps(record: Any, project_key: str, accepted: Any = None) -> list[Gap]:
    """Why a project is not complete (empty when every work package is accepted)."""
    norm = _normalise(record)
    gaps = project_scope_gaps(norm, project_key)
    accepted_ids = _accepted_ids(norm, accepted)
    for node in project_work_packages(norm, project_key):
        if str(node.get("id")) not in accepted_ids and node.get("status") != "cancelled":
            gaps.append(
                Gap(
                    "project_incomplete",
                    f"work package {node.get('id')} ({node.get('title') or 'untitled'}) is "
                    f"{node.get('status') or 'open'}, not accepted",
                )
            )
    return gaps


def package_list_gaps(record: Any, project_key: str, body: str | None) -> list[Gap]:
    """Why the package list of a project PR is not the scope of the project, package by package."""
    entries, gaps = lineage.package_list(body)
    if not entries:
        return [
            Gap(
                "package_list_empty",
                f"the PR of project {project_key} lists no work package; under `## Parts and acceptance "
                "criteria` write one ``### `wp:<full id>` <title>`` per package, with its scenarios",
            )
        ]
    scope = {str(node.get("id")).lower(): node for node in project_work_packages(record, project_key)}
    listed = {entry["id"]: entry for entry in entries}
    for name, node in scope.items():
        if name not in listed:
            gaps.append(
                Gap("package_missing", f"work package {name} ({node.get('title') or 'untitled'}) is not in the list")
            )
            continue
        left = [str(item) for item in node.get("scenarios") or [] if str(item) not in listed[name]["scenarios"]]
        if left:
            gaps.append(
                Gap("package_scenario_missing", f"the record gives work package {name} also {', '.join(left)}")
            )
    for name in listed:
        if name not in scope and lineage.UUID_RE.match(name):
            gaps.append(_outside_scope(project_key, name, scope))
    return _dedupe(gaps)


def _tranche_dependencies(row: dict[str, Any]) -> list[int]:
    values = row.get("depends_on_tranches")
    if not isinstance(values, list):
        values = row.get("depends_on")
    out: list[int] = []
    for value in values or []:
        number = lineage._int_value(value)
        if number is not None and number not in out:
            out.append(number)
    return sorted(out)


def tranche_dependency_gaps(
    record: Any, number: int, complete_tranches: Any = None
) -> list[Gap]:
    """Why a tranche's `depends_on_tranches` prerequisites are not complete."""
    norm = _normalise(record)
    row = lineage.tranche_row(norm, number)
    if row is None:
        return [Gap("unknown_tranche", f"tranche {number} is not in the programme record")]
    complete = {int(item) for item in (complete_tranches or [])}
    gaps: list[Gap] = []
    for dep in _tranche_dependencies(row):
        dep_row = lineage.tranche_row(norm, dep, row.get("programme_id"))
        if dep_row is None:
            gaps.append(
                Gap(
                    "tranche_dependency_missing",
                    f"tranche {number} depends on tranche {dep} which is not in the record",
                )
            )
            continue
        state = str(dep_row.get("state") or "").strip().lower()
        if dep in complete or state in COMPLETE_TRANCHE_STATES:
            continue
        gaps.append(
            Gap(
                "tranche_dependency_open",
                f"tranche {number} depends on tranche {dep} which is {state or 'unknown'}, "
                "not complete",
            )
        )
    return gaps


def tranche_rollup_gaps(
    record: Any, number: int, accepted: Any = None, complete_tranches: Any = None
) -> list[Gap]:
    """Why a tranche branch is not complete (empty when every project is complete)."""
    norm = _normalise(record)
    row = lineage.tranche_row(norm, number)
    if row is None:
        return [Gap("unknown_tranche", f"tranche {number} is not in the programme record")]
    projects = tranche_projects(norm, number)
    gaps: list[Gap] = []
    if not projects:
        gaps.append(
            Gap("tranche_no_projects", f"tranche {number} has no project in the programme record")
        )
    for project in projects:
        key = str(project.get("key"))
        pgaps = project_rollup_gaps(norm, key, accepted)
        if pgaps:
            gaps.append(
                Gap(
                    "tranche_incomplete",
                    f"project {key} in tranche {number} is not complete: "
                    + "; ".join(gap.message for gap in pgaps),
                )
            )
    gaps.extend(tranche_dependency_gaps(norm, number, complete_tranches))
    return _dedupe(gaps)


def rollup_verdict(
    record: Any,
    head_ref: str,
    base_ref: str,
    accepted: Any = None,
    body: str | None = None,
    complete_tranches: Any = None,
) -> dict[str, Any]:
    """The roll-up PR verdict for a project->tranche or tranche->main merge."""
    norm = _normalise(record)
    gaps = list(pr_target_gaps(head_ref, base_ref, norm))
    head = parse_branch(head_ref)
    if not gaps and head is not None:
        if head["kind"] == "project":
            # Its packages are accepted on the commit this merge makes, so none is asked for here.
            gaps.extend(project_scope_gaps(norm, head["project_key"]))
            if not gaps:
                gaps.extend(package_list_gaps(norm, head["project_key"], body))
            gaps.extend(rollup_marker_gaps(INERT_RE.sub(" ", body or ""), head))
        elif head["kind"] == "tranche":
            gaps.extend(tranche_rollup_gaps(norm, head["number"], accepted, complete_tranches))
            if body is not None:
                gaps.extend(rollup_marker_gaps(INERT_RE.sub(" ", body), head))
        else:
            gaps.append(
                Gap(
                    "not_a_rollup",
                    f"branch {head_ref} is not a project or tranche roll-up branch",
                )
            )
    gaps = _dedupe(gaps)
    return {
        "schema": SCHEMA,
        "ready": not gaps,
        "gaps": _gap_dicts(gaps),
        "gap_codes": sorted({gap.code for gap in gaps}),
        "head": head,
        "base": parse_branch(base_ref),
    }


def project_needs(record: Any) -> dict[str, list[str]]:
    """Project-level `needs` edges (dependent -> prerequisites) from dependencies and meta."""
    norm = _normalise(record)
    edges: dict[str, list[str]] = {}

    def add(dependent: Any, prerequisite: Any) -> None:
        if dependent is None or prerequisite is None:
            return
        source = str(dependent)
        target = str(prerequisite)
        if not source or not target or source == target:
            return
        bucket = edges.setdefault(source, [])
        if target not in bucket:
            bucket.append(target)

    deps = norm.get("dependencies") or {}
    for edge in deps.get("edges") or []:
        if not isinstance(edge, dict):
            continue
        kind = str(edge.get("kind") or "needs").strip().lower()
        if kind != "needs":
            continue
        add(edge.get("from") or edge.get("source"), edge.get("to") or edge.get("target"))
    for project in norm["projects"]:
        key = project.get("key")
        if key is None:
            continue
        meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
        for container in (project, meta):
            for field in ("needs", "depends_on"):
                items = container.get(field)
                if not isinstance(items, list):
                    continue
                for item in items:
                    if isinstance(item, str):
                        add(key, item)
                    elif isinstance(item, dict):
                        kind = str(item.get("kind") or "needs").strip().lower()
                        if kind == "needs":
                            add(key, item.get("project") or item.get("to") or item.get("id"))
    return edges


def ready_work_packages(record: Any, project_key: str, accepted: Any = None) -> dict[str, Any]:
    """The project's ready and blocked work packages under the WBS `needs` edges."""
    norm = _normalise(record)
    accepted_ids = _accepted_ids(norm, accepted)
    edges = lineage.wp_needs_edges(norm)
    ready: list[dict[str, Any]] = []
    blocked: list[dict[str, Any]] = []
    for node in project_work_packages(norm, project_key):
        node_id = str(node.get("id"))
        if node_id in accepted_ids:
            continue
        needs = edges.get(node_id, [])
        waiting = [pre for pre in needs if pre not in accepted_ids]
        if waiting:
            blocked.append(
                {
                    "id": node_id,
                    "title": node.get("title"),
                    "waiting_on": waiting,
                }
            )
        else:
            ready.append(
                {
                    "id": node_id,
                    "title": node.get("title"),
                    "position": node.get("position"),
                }
            )
    return {"ready": ready, "blocked": blocked}


def topological_order(record: Any, project_key: str, accepted: Any = None) -> dict[str, Any]:
    """Deterministic topological order of a project's unaccepted work packages (Kahn)."""
    norm = _normalise(record)
    accepted_ids = _accepted_ids(norm, accepted)
    edges = lineage.wp_needs_edges(norm)
    nodes = [
        node
        for node in project_work_packages(norm, project_key)
        if str(node.get("id")) not in accepted_ids
    ]
    by_id = {str(node.get("id")): node for node in nodes}
    remaining = set(by_id)
    prerequisites = {
        node_id: [pre for pre in edges.get(node_id, []) if pre in remaining]
        for node_id in remaining
    }
    order: list[str] = []
    while remaining:
        ready = sorted(
            (
                node_id
                for node_id in remaining
                if all(pre not in remaining for pre in prerequisites[node_id])
            ),
            key=lambda node_id: (
                int(by_id[node_id].get("position") or 0),
                node_id,
            ),
        )
        if not ready:
            break
        for node_id in ready:
            order.append(node_id)
            remaining.discard(node_id)
    return {"order": order, "cycle": bool(remaining), "cycle_nodes": sorted(remaining)}


def project_order_gaps(record: Any, project_key: str, accepted: Any = None) -> list[Gap]:
    """Why a project is not admitted for execution now (active tranche + project `needs`)."""
    norm = _normalise(record)
    project = _project_for_key(norm, project_key)
    if project is None:
        return [Gap("unknown_project", f"project {project_key} is not in the programme record")]
    gaps: list[Gap] = []
    state = lineage.sequencing_state(norm)
    live = state.get("work_tranches") or []
    if not state["in_force"]:
        gaps.append(
            Gap(
                "sequencing_tranche",
                "the programme sequencing state is unprovable: no work-authorised tranche "
                "(planned, authorised, in_review or closed) is declared; the sequencing gate "
                "fails closed",
            )
        )
    else:
        number = lineage.project_tranche_number(norm, project)
        if number not in live:
            listed = ", ".join(str(item) for item in live)
            gaps.append(
                Gap(
                    "sequencing_tranche",
                    f"project {project_key} is in tranche {number}, not a work-authorised "
                    f"tranche ({listed})",
                )
            )
    for prerequisite in project_needs(norm).get(str(project_key), []):
        if _project_for_key(norm, prerequisite) is None:
            gaps.append(
                Gap(
                    "project_dependency_missing",
                    f"project {project_key} needs project {prerequisite} which is not in the "
                    "programme record",
                )
            )
            continue
        if project_rollup_gaps(norm, prerequisite, accepted):
            gaps.append(
                Gap(
                    "project_dependency_open",
                    f"project {project_key} needs project {prerequisite} which is not complete",
                )
            )
    return _dedupe(gaps)


def tranche_order_gaps(
    record: Any, number: int, complete_tranches: Any = None
) -> list[Gap]:
    """Why a tranche is not admitted for execution now (active tranche + dependencies)."""
    norm = _normalise(record)
    row = lineage.tranche_row(norm, number)
    if row is None:
        return [Gap("unknown_tranche", f"tranche {number} is not in the programme record")]
    gaps: list[Gap] = []
    state = lineage.sequencing_state(norm)
    live = state.get("work_tranches") or []
    if not state["in_force"]:
        gaps.append(
            Gap(
                "sequencing_tranche",
                "the programme sequencing state is unprovable: no work-authorised tranche "
                "(planned, authorised, in_review or closed) is declared; the sequencing gate "
                "fails closed",
            )
        )
    elif number not in live:
        listed = ", ".join(str(item) for item in live)
        gaps.append(
            Gap(
                "tranche_not_active",
                f"tranche {number} is not a work-authorised tranche ({listed})",
            )
        )
    gaps.extend(tranche_dependency_gaps(norm, number, complete_tranches))
    return _dedupe(gaps)


def order_verdict(
    record: Any,
    project_key: str | None = None,
    tranche_number: int | None = None,
    accepted: Any = None,
    complete_tranches: Any = None,
) -> dict[str, Any]:
    """The order-of-execution verdict for a project and/or a tranche."""
    norm = _normalise(record)
    state = lineage.sequencing_state(norm)
    gaps: list[Gap] = []
    payload: dict[str, Any] = {
        "schema": SCHEMA,
        "sequencing": state,
        "project": project_key,
        "tranche": tranche_number,
    }
    if project_key is not None:
        gaps.extend(project_order_gaps(norm, project_key, accepted))
        ready = ready_work_packages(norm, project_key, accepted)
        payload["ready_work_packages"] = ready["ready"]
        payload["blocked_work_packages"] = ready["blocked"]
        payload["topological_order"] = topological_order(norm, project_key, accepted)
    if tranche_number is not None:
        gaps.extend(tranche_order_gaps(norm, tranche_number, complete_tranches))
    gaps = _dedupe(gaps)
    payload.update(
        {
            "ready": not gaps,
            "gaps": _gap_dicts(gaps),
            "gap_codes": sorted({gap.code for gap in gaps}),
        }
    )
    return payload


def merge_policy(head_ref: str) -> dict[str, Any] | None:
    """How a PR from this head branch merges: method, queue, strict up-to-date."""
    head = parse_branch(head_ref)
    if head is None or head["kind"] in ("main", "task"):
        return None
    if head["kind"] in ("wp", "project"):
        return {
            "method": "squash",
            "queue": False,
            "strict_up_to_date": True,
            "note": "no merge queue below main: the PR run validates the merged tree",
        }
    if head["kind"] == "sync":
        return {
            "method": "merge",
            "queue": False,
            "strict_up_to_date": True,
            "note": "a merge commit keeps the commits of main known in the tranche",
        }
    if head["kind"] == "tranche":
        return {
            "method": "squash",
            "queue": True,
            "strict_up_to_date": True,
            "note": "main merge queue (HEADGREEN/build-1); one validation per tranche",
        }
    if head["kind"] == "legacy_issue":
        return {
            "method": "squash",
            "queue": True,
            "strict_up_to_date": False,
            "note": "legacy in-flight lane: unchanged main queue protocol",
        }
    return None


def ci_plan(head_ref: str, event: str) -> dict[str, Any]:
    """What CI runs at this level for this event (the per-level plan of ADR 0044)."""
    head = parse_branch(head_ref)
    kind = head["kind"] if head else "unknown"
    ev = (event or "").strip().lower()
    plan: dict[str, Any] = {"schema": SCHEMA, "level": kind, "event": ev}
    if head is None:
        plan.update({"ready": False, "gaps": _gap_dicts([Gap("unknown_branch_shape", f"branch {head_ref!r} is not a hierarchy branch")])})
        return plan
    if ev in ("push", "branch_push"):
        if kind == "wp":
            plan.update(
                {
                    "workflow": "preflight.yml",
                    "jobs": ["preflight"],
                    "suites": ["fmt", "lint"],
                    "required_contexts": [],
                    "budget_counted": False,
                    "merge_queue": False,
                    "note": "free compile loop on wp/** branch pushes before the PR opens",
                }
            )
        elif kind == "main":
            plan.update(
                {
                    "workflow": "ci-public.yml",
                    "jobs": ["classify", "checks", "image", "service-image"],
                    "required_contexts": list(REQUIRED_CONTEXTS),
                    "push_main_runs": 1,
                    "proven_push_skip": True,
                    "merge_queue": False,
                    "note": "main receives only completed tranches; proven-push skip applies",
                }
            )
        elif kind in ("project", "tranche"):
            plan.update(
                {
                    "workflow": None,
                    "runs": 0,
                    "required_contexts": [],
                    "merge_queue": False,
                    "note": "project and tranche branches move only by merged roll-up PRs; no push CI",
                }
            )
        else:
            plan.update(
                {
                    "workflow": "preflight.yml",
                    "jobs": ["preflight"],
                    "required_contexts": [],
                    "budget_counted": False,
                    "merge_queue": False,
                    "note": "legacy issue/** push: free preflight compile loop",
                }
            )
        return plan
    if ev in ("pull_request", "pr"):
        if kind == "wp":
            plan.update(
                {
                    "workflow": "ci-public.yml",
                    "base": f"project/{head['project_key']}",
                    "suites": [
                        "classify",
                        "checks-early",
                        "checks-fast",
                        "checks-lint",
                        "checks-shard",
                        "checks-doc",
                        "policy",
                        "design-pack",
                        "secret-scan",
                        "no-private-refs",
                        "pr-contract",
                        "scenario-attest",
                    ],
                    "required_contexts": list(REQUIRED_CONTEXTS),
                    "budget_runs": 1,
                    "fix_runs": 1,
                    "merge_group_runs": 0,
                    "merge_queue": False,
                    "merge_method": "squash",
                    "strict_up_to_date": True,
                }
            )
        elif kind == "project":
            plan.update(
                {
                    "workflow": "ci-public.yml",
                    "base": "tranche/<n>-<slug>",
                    "suites": ["ci-public pull_request suite", "branch-model rollup"],
                    "required_contexts": list(ROLLUP_CONTEXTS),
                    "budget_runs": 1,
                    "fix_runs": 1,
                    "merge_group_runs": 0,
                    "merge_queue": False,
                    "merge_method": "squash",
                    "strict_up_to_date": True,
                }
            )
        elif kind == "sync":
            plan.update(
                {
                    "workflow": "ci-public.yml",
                    "base": f"tranche/{head['number']}-<slug>",
                    "suites": ["ci-public pull_request suite", "branch-model sync proof"],
                    "required_contexts": list(ROLLUP_CONTEXTS),
                    "budget_runs": 1,
                    "fix_runs": 1,
                    "merge_group_runs": 0,
                    "merge_queue": False,
                    "merge_method": "merge",
                    "strict_up_to_date": True,
                }
            )
        elif kind == "tranche":
            plan.update(
                {
                    "workflow": "ci-public.yml",
                    "base": "main",
                    "suites": ["ci-public pull_request suite", "branch-model rollup", "tranche-exit gate"],
                    "required_contexts": list(ROLLUP_CONTEXTS),
                    "budget_runs": 1,
                    "fix_runs": 1,
                    "merge_group_runs": 1,
                    "push_main_runs": 1,
                    "merge_queue": True,
                    "merge_method": "squash",
                    "strict_up_to_date": True,
                }
            )
        elif kind == "legacy_issue":
            plan.update(
                {
                    "workflow": "ci-public.yml",
                    "base": "main",
                    "required_contexts": list(REQUIRED_CONTEXTS),
                    "budget_runs": 1,
                    "fix_runs": 1,
                    "merge_group_runs": 1,
                    "merge_queue": True,
                    "merge_method": "squash",
                    "strict_up_to_date": False,
                    "note": "legacy in-flight lane: unchanged protocol",
                }
            )
        else:
            plan.update({"runs": 0, "merge_queue": False, "note": "no PR is opened from this branch"})
        return plan
    if ev == "merge":
        policy = merge_policy(head_ref)
        plan.update(policy or {})
        if kind == "wp":
            plan.update({"runs": 0, "note": "the PR run validates the merged tree; strict up-to-date; no extra run"})
        elif kind == "project":
            plan.update({"runs": 0, "note": "the roll-up PR run validates the merged tranche tree; no extra run"})
        elif kind == "tranche":
            plan.update({"merge_group_runs": 1, "push_main_runs": 1})
        elif kind == "legacy_issue":
            plan.update({"merge_group_runs": 1})
        return plan
    plan.update({"runs": 0, "merge_queue": False, "note": "no plan for this level/event"})
    return plan


def task_pr_gaps(pr: Any, issues: Any = ()) -> list[Gap]:
    """A task issue never owns a branch or a PR (`task_branch_forbidden`, `task_pr_forbidden`)."""
    pr = pr if isinstance(pr, dict) else {}
    gaps: list[Gap] = []
    head = parse_branch(str(pr.get("head_ref") or pr.get("head") or ""))
    if head is not None and head["kind"] == "task":
        gaps.append(
            Gap(
                "task_branch_forbidden",
                f"branch {head['ref']} is a task branch; a task is a commit on the "
                "work-package branch",
            )
        )
    body = str(pr.get("body") or "")
    for match in re.finditer(r"(?i)\b(?:closes|fixes|resolves)\s*:?\s*#(\d+)\b", body):
        number = int(match.group(1))
        issue = lineage._find_issue(issues, number)
        if issue is None:
            continue
        if "task" in lineage._labels(issue):
            gaps.append(
                Gap(
                    "task_pr_forbidden",
                    f"PR closes task issue #{number}; a task is a commit on the work-package "
                    "branch and never its own PR",
                )
            )
    return _dedupe(gaps)


def load_record(source: str | Path) -> dict[str, Any]:
    """Load the programme record keeping the project-level `dependencies` object.

    Accepts a snapshot directory (`msp.json` + `programme.json`) or one JSON file (combined
    fixture, the A3 plan, or an msp-shaped document with a sibling `programme.json`).
    """
    path = Path(source).expanduser()
    if path.is_dir():
        msp = json.loads((path / "msp.json").read_text(encoding="utf-8"))
        data: dict[str, Any] = {"msp": msp}
        programme_path = path / "programme.json"
        if programme_path.is_file():
            data["programme"] = json.loads(programme_path.read_text(encoding="utf-8"))
        return _normalise(data)
    raw = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(raw, dict) and "tranches" not in raw:
        sibling = path.parent / "programme.json"
        if sibling.is_file():
            return _normalise({"msp": raw, "programme": json.loads(sibling.read_text(encoding="utf-8"))})
    return _normalise(raw)


def _read_json(path: str | Path) -> Any:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def _split_csv(value: str | None) -> list[str]:
    if not value:
        return []
    return [item.strip() for item in value.split(",") if item.strip()]


def _print(payload: Any, as_json: bool) -> None:
    if as_json:
        print(json.dumps(payload, indent=2, sort_keys=True))
    else:
        print(json.dumps(payload, indent=2, sort_keys=True))


def _self_test() -> int:
    """Minimal in-process smoke test (the full matrix is scripts/ci/tests/branch_model.sh)."""
    record = {
        "tranches": [
            {"number": 1, "name": "Tranche 1", "state": "closed", "depends_on_tranches": []},
            {"number": 2, "name": "Tranche 2", "state": "authorised", "depends_on_tranches": [1], "projects": ["T1"]},
        ],
        "projects": [
            {"id": "p1", "key": "T1", "status": "active", "tranche": 2},
        ],
        "wbs_nodes": [
            {"id": "11111111-1111-4111-8111-111111111111", "kind": "work_package", "project_id": "p1", "project_key": "T1", "title": "A", "status": "accepted", "position": 0},
            {"id": "22222222-2222-4222-8222-222222222222", "kind": "work_package", "project_id": "p1", "project_key": "T1", "title": "B", "status": "accepted", "position": 1},
        ],
        "project_baselines": [],
        "wbs_dependencies": [],
        "dependencies": {"edges": []},
    }
    if parse_branch("tranche/2-tranche-2")["number"] != 2:
        print("FAIL: self-test tranche parse")
        return 1
    if parse_branch("project/T1")["project_key"] != "T1":
        print("FAIL: self-test project parse")
        return 1
    if parse_branch("wp/T1-11111111-smoke")["kind"] != "wp":
        print("FAIL: self-test wp parse")
        return 1
    if not target_verdict("wp/T1-11111111-smoke", "project/T1", record)["ready"]:
        print("FAIL: self-test wp target")
        return 1
    if target_verdict("wp/T1-11111111-smoke", "main", record)["ready"]:
        print("FAIL: self-test wp->main must be refused")
        return 1
    listed = "Rolls-up: project T1\n## Parts and acceptance criteria\n" + "".join(
        f"### `wp:{node['id']}` x\n@verify=S.{index}\nScenario: x\n  Given a\n  When b\n  Then c\n"
        for index, node in enumerate(record["wbs_nodes"])
    )
    if not rollup_verdict(record, "project/T1", "tranche/2-tranche-2", body=listed)["ready"]:
        print("FAIL: self-test project rollup")
        return 1
    if not rollup_verdict(record, "tranche/2-tranche-2", "main", body="Rolls-up: tranche 2")["ready"]:
        print("FAIL: self-test tranche rollup")
        return 1
    if ci_plan("wp/T1-11111111-smoke", "pull_request")["merge_queue"]:
        print("FAIL: self-test wp PR must not use a merge queue")
        return 1
    print("branch_model: self-test passed")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__.splitlines()[0],
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    sub = parser.add_subparsers(dest="command")

    p_parse = sub.add_parser("parse", help="parse one branch ref")
    p_parse.add_argument("ref")
    p_parse.add_argument("--json", action="store_true")

    p_target = sub.add_parser("target", help="check a PR head/base pair against the hierarchy")
    p_target.add_argument("--head", required=True)
    p_target.add_argument("--base", required=True)
    p_target.add_argument("--record", metavar="PATH")
    p_target.add_argument("--created-at", metavar="TIME", help="when GitHub opened the PR; judges a wp/ head")
    p_target.add_argument("--json", action="store_true")

    p_rollup = sub.add_parser("rollup", help="check a project or tranche roll-up PR")
    p_rollup.add_argument("--record", required=True, metavar="PATH")
    p_rollup.add_argument("--head", required=True)
    p_rollup.add_argument("--base", required=True)
    p_rollup.add_argument("--accepted", metavar="ID,ID")
    p_rollup.add_argument("--complete-tranches", metavar="N,N")
    p_rollup.add_argument("--body", metavar="PATH")
    p_rollup.add_argument("--json", action="store_true")

    p_order = sub.add_parser("order", help="check execution order for a project and/or tranche")
    p_order.add_argument("--record", required=True, metavar="PATH")
    p_order.add_argument("--project", metavar="KEY")
    p_order.add_argument("--tranche", type=int, metavar="N")
    p_order.add_argument("--accepted", metavar="ID,ID")
    p_order.add_argument("--complete-tranches", metavar="N,N")
    p_order.add_argument("--json", action="store_true")

    p_ci = sub.add_parser("ci", help="the CI plan for a branch level and event")
    p_ci.add_argument("--head", required=True)
    p_ci.add_argument("--event", required=True)
    p_ci.add_argument("--json", action="store_true")

    p_task = sub.add_parser("task", help="refuse a task-owned branch or PR")
    p_task.add_argument("--pr", required=True, metavar="PATH")
    p_task.add_argument("--issues", metavar="PATH")
    p_task.add_argument("--json", action="store_true")

    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return _self_test()
    if not args.command:
        parser.print_usage(sys.stderr)
        return 2

    try:
        if args.command == "parse":
            identity = parse_branch(args.ref)
            if identity is None:
                payload = {
                    "schema": SCHEMA,
                    "ready": False,
                    "gaps": _gap_dicts([Gap("unknown_branch_shape", f"branch {args.ref!r} is not a hierarchy branch")]),
                }
                _print(payload, args.json)
                return 1
            _print({"schema": SCHEMA, "ready": True, "gaps": [], "branch": identity}, args.json)
            return 0
        if args.command == "target":
            record = load_record(args.record) if args.record else None
            payload = target_verdict(args.head, args.base, record)
            if args.created_at is not None:
                late = package_pr_gaps(args.head, args.created_at)
                payload["gaps"] += _gap_dicts(late)
                payload["ready"] = not payload["gaps"]
                payload["gap_codes"] = sorted({gap["code"] for gap in payload["gaps"]})
            _print(payload, args.json)
            return 0 if payload["ready"] else 1
        if args.command == "rollup":
            source = Path(args.record).expanduser()
            if source.is_file() and str(_read_json(source).get("schema")).startswith("conveyor-remediation-plan/"):
                # The plan has old ids, and packages it calls accepted are not so in the live record.
                gap = Gap("record_not_published", "this is the A3 plan, not the published record; "
                          "scripts/ci/live_record.py reads that")
                _print({"ready": False, "gaps": _gap_dicts([gap])}, args.json)
                return 1
            record = load_record(args.record)
            body = Path(args.body).read_text(encoding="utf-8") if args.body else None
            payload = rollup_verdict(
                record,
                args.head,
                args.base,
                accepted=_split_csv(args.accepted) or None,
                body=body,
                complete_tranches=[int(x) for x in _split_csv(args.complete_tranches)] or None,
            )
            _print(payload, args.json)
            return 0 if payload["ready"] else 1
        if args.command == "order":
            record = load_record(args.record)
            payload = order_verdict(
                record,
                project_key=args.project,
                tranche_number=args.tranche,
                accepted=_split_csv(args.accepted) or None,
                complete_tranches=[int(x) for x in _split_csv(args.complete_tranches)] or None,
            )
            _print(payload, args.json)
            return 0 if payload["ready"] else 1
        if args.command == "ci":
            payload = ci_plan(args.head, args.event)
            _print(payload, args.json)
            return 0
        if args.command == "task":
            pr = _read_json(args.pr)
            issues = _read_json(args.issues) if args.issues else []
            gaps = task_pr_gaps(pr, issues)
            payload = {
                "schema": SCHEMA,
                "ready": not gaps,
                "gaps": _gap_dicts(gaps),
                "gap_codes": sorted({gap.code for gap in gaps}),
            }
            _print(payload, args.json)
            return 0 if payload["ready"] else 1
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"branch_model: {error}", file=sys.stderr)
        return 2
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
