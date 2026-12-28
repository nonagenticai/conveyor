#!/usr/bin/env python3
"""Create the A3 work-package anchor issues under ADR 0043 (issue #3850).

ADR 0043 (`docs/decisions/0043-work-package-pr-lineage.md`) makes the work-package anchor issue
the GitHub object for a WBS `work_package` node: label `work-package`, label `wp:<uuid>`, the
project-key label, milestone `T<tranche>`; tasks nest under it as native sub-issues and delivery
is one PR on branch `wp/<project-key>-<wp8>-<slug>`.

This tool reads the A3 re-derived plan (`docs/plans/architecture/a3-remediation-plan.json`:
85 projects, 310 `work_package` nodes) and, for every active
work-package node, renders a deterministic anchor issue (title, labels, milestone, body). It
discovers existing issues carrying a node's `wp:<uuid>` label, skips them (idempotent), plans
creates for the rest, and only writes with `--apply`:

  - create the missing labels (`work-package`, `task`, missing project-key labels, `wp:<uuid>`);
  - create one anchor issue per unanchored active work package, with throttle and retry on
    rate-limit / transient failures;
  - add the issue to a matching Projects v2 board when one exists (no board exists today; the
    App token sees zero organisation Projects v2 boards — ADR 0043 owner decision 4 / #3830);
  - write the wp uuid <-> issue number lineage report.

A project is retired when the A3 project status or the seed programme status is `archived` /
`retired` or its plan status is `superseded` (S06a: archived, plan superseded by S06b, "nothing
here is built or to be built"). Its work packages are excluded from creation and surfaced in the
report, never silently dropped. A plan with a dangling `needs` edge, a duplicate work-package
uuid/title, an unknown project or an unknown scenario id is refused (exit 2) naming the defect.

CLI:
    python3 -I scripts/ci/wp_anchor_issues.py --plan <A3 plan json>
    python3 -I scripts/ci/wp_anchor_issues.py --plan <A3 plan json> --apply --report <report json>
    python3 -I scripts/ci/wp_anchor_issues.py --plan <A3 plan json> --render-json
    python3 -I scripts/ci/wp_anchor_issues.py --plan <A3 plan json> --check-report <report json>

Exit codes: 0 success / check passed, 1 report check failed or a create failed, 2 unreadable or
invalid input or usage.
"""

from __future__ import annotations

import argparse
import collections
import datetime as dt
import hashlib
import json
import re
import subprocess
import sys
import time
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_SEED = "seed/programme.json"
DEFAULT_REPORT = "docs/evidence/lineage/wp-anchor-issues-2026-12-27.json"
DEFAULT_REPO = "nonagenticai/conveyor"
SCHEMA = "work-package-anchor-issues/v1"
PLAN_SCHEMA = "conveyor-remediation-plan/v1"
WORK_PACKAGE_LABEL = "work-package"
TASK_LABEL = "task"
WP_LABEL_PREFIX = "wp:"
PROJECT_LABEL_PREFIX = "project:"
PROJECT_LABEL_MAX = 50
SLUG_MAX = 48
UUID_RE = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$")
WP_BRANCH_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-"
    r"(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
RETIRED_PROJECT_STATES = frozenset({"archived", "retired"})
RETIRED_PLAN_STATES = frozenset({"superseded", "retired", "archived"})
RETRY_RE = re.compile(r"retry[- ]after[: ]+(\d+)", re.IGNORECASE)
TRANSIENT_RE = re.compile(
    r"rate limit|secondary rate|abuse detection|HTTP 403|HTTP 429|HTTP 500|HTTP 502|"
    r"HTTP 503|HTTP 504|timed out|connection reset",
    re.IGNORECASE,
)

def project_label(project_key: str) -> str:
    """The GitHub project-key label for a project key.

    GitHub caps label names at 50 characters; a longer key (the 51-character
    BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING) is truncated deterministically with a
    short digest so the label is stable and distinct.
    """
    if len(project_key) <= PROJECT_LABEL_MAX:
        return project_key
    digest = hashlib.sha256(project_key.encode("utf-8")).hexdigest()[:8]
    return f"{project_key[: PROJECT_LABEL_MAX - 9].rstrip('-')}-{digest}"


LABEL_STYLE = {
    WORK_PACKAGE_LABEL: (
        "5319E7",
        "ADR 0043 work-package anchor issue — one PR per work package; tasks nest under it",
    ),
    TASK_LABEL: (
        "0E8A22",
        "ADR 0043 task issue — nested under its work-package anchor; no branch or PR of its own",
    ),
}
PROJECT_LABEL_COLOR = "1D76DB"
WP_LABEL_COLOR = "5319E7"


class InputError(Exception):
    """A plan or seed defect that makes the anchors unresolvable (exit 2)."""


# --------------------------------------------------------------------------- pure plan model


def _slugify(text: str) -> str:
    folded = unicodedata.normalize("NFKD", text).encode("ascii", "ignore").decode("ascii")
    lowered = folded.lower()
    slug = re.sub(r"[^a-z0-9]+", "-", lowered).strip("-")
    slug = slug[:SLUG_MAX].rstrip("-")
    return slug or "work-package"


def _wp_name(project_key: str, title: str) -> str:
    name = (title or "").strip()
    for sep in (" — ", " - "):
        prefix = f"{project_key}{sep}"
        if name.startswith(prefix):
            name = name[len(prefix):].strip()
            break
    return name


def load_plan(path: Path) -> dict:
    try:
        plan = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise InputError(f"cannot read plan {path}: {error}") from error
    if not isinstance(plan, dict) or plan.get("schema") != PLAN_SCHEMA:
        raise InputError(f"plan {path} is not schema {PLAN_SCHEMA}")
    return plan


def load_seed(path: Path) -> dict[str, dict]:
    try:
        seed = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}
    projects = seed.get("projects") if isinstance(seed, dict) else None
    if not isinstance(projects, list):
        return {}
    return {
        str(project.get("key")): project
        for project in projects
        if isinstance(project, dict) and project.get("key")
    }


def validate_plan(plan: dict) -> dict:
    """Resolve the plan into projects, work packages, needs edges and scenario sources.

    Raises InputError naming the defect on any ambiguity: duplicate project key or work-package
    uuid/title within a project, a work package of an unknown/foreign project, a dangling `needs`
    edge, or a scenario id absent from the plan's scenario inventory.
    """
    projects_raw = plan.get("projects")
    nodes_raw = plan.get("wbs_nodes")
    edges_raw = plan.get("wbs_dependencies") or []
    inventory_raw = plan.get("scenario_inventory") or []
    if not isinstance(projects_raw, list) or not isinstance(nodes_raw, list):
        raise InputError("plan lacks projects or wbs_nodes lists")

    projects: dict[str, dict] = {}
    project_keys: set[str] = set()
    for project in projects_raw:
        if not isinstance(project, dict) or not project.get("id") or not project.get("key"):
            raise InputError("plan project row lacks id or key")
        if project["id"] in projects:
            raise InputError(f"duplicate project id {project['id']}")
        if project["key"] in project_keys:
            raise InputError(f"duplicate project key {project['key']}")
        projects[project["id"]] = project
        project_keys.add(project["key"])

    inventory: dict[str, dict] = {}
    for row in inventory_raw:
        if isinstance(row, dict) and row.get("id"):
            inventory[str(row["id"])] = row

    all_nodes: dict[str, dict] = {}
    for node in nodes_raw:
        if not isinstance(node, dict) or not node.get("id"):
            raise InputError("plan wbs node lacks id")
        if node["id"] in all_nodes:
            raise InputError(f"duplicate wbs node id {node['id']}")
        all_nodes[node["id"]] = node

    work_packages: list[dict] = []
    seen_titles: set[tuple[str, str]] = set()
    for node in nodes_raw:
        if node.get("kind") != "work_package":
            continue
        uuid = str(node.get("id") or "")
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
        for scenario in node.get("scenarios") or []:
            if str(scenario) not in inventory:
                raise InputError(
                    f"work_package {uuid} names scenario {scenario!r} absent from "
                    "scenario_inventory"
                )
        work_packages.append(node)

    wp_ids = {str(node["id"]) for node in work_packages}
    needs: dict[str, list[str]] = collections.defaultdict(list)
    for edge in edges_raw:
        if not isinstance(edge, dict):
            raise InputError("wbs_dependencies carries a non-object edge")
        if str(edge.get("kind") or "").strip().lower() != "needs":
            continue
        source, target = str(edge.get("from") or ""), str(edge.get("to") or "")
        if source not in wp_ids or target not in wp_ids:
            raise InputError(
                f"dangling needs edge {source!r} -> {target!r} "
                "(both ends must be work_package nodes)"
            )
        if target not in needs[source]:
            needs[source].append(target)

    return {
        "projects": projects,
        "project_keys": project_keys,
        "work_packages": work_packages,
        "needs": needs,
        "inventory": inventory,
        "all_nodes": all_nodes,
    }


def retired_reason(project: dict, seed_project: dict | None) -> str | None:
    """Why a project's work packages are excluded, or None when the project is active."""
    status = str(project.get("status") or "").strip().lower()
    if status in RETIRED_PROJECT_STATES:
        return f"A3 project status {status}"
    seed = seed_project or {}
    seed_status = str(seed.get("status") or "").strip().lower()
    if seed_status in RETIRED_PROJECT_STATES:
        return f"seed programme status {seed_status}"
    plan_status = str(seed.get("plan_status") or "").strip().lower()
    if plan_status in RETIRED_PLAN_STATES:
        return f"seed plan_status {plan_status}"
    return None


def _scenario_sources(wp: dict, inventory: dict[str, dict]) -> list[tuple[str, list[str]]]:
    grouped: dict[str, list[str]] = collections.defaultdict(list)
    order: list[str] = []
    for scenario in wp.get("scenarios") or []:
        sid = str(scenario)
        source = str(inventory.get(sid, {}).get("source") or "unknown")
        if source not in grouped:
            order.append(source)
        if sid not in grouped[source]:
            grouped[source].append(sid)
    return [(source, grouped[source]) for source in order]


def render_anchor(wp: dict, model: dict, seed: dict[str, dict]) -> dict:
    """The deterministic anchor object for one work_package node."""
    project = model["projects"][wp["project_id"]]
    project_key = project["key"]
    uuid = str(wp["id"])
    wp8 = uuid[:8]
    name = _wp_name(project_key, str(wp.get("title") or ""))
    title = f"WP {wp8} {project_key} — {name}"
    slug = _slugify(name)
    branch = f"wp/{project_key}-{wp8}-{slug}"
    if not WP_BRANCH_RE.match(branch):
        raise InputError(f"work_package {uuid} yields invalid branch {branch!r}")
    tranche = project.get("meta", {}).get("tranche")
    if tranche is None:
        tranche = project.get("tranche")
    if tranche is None:
        raise InputError(f"project {project_key} has no tranche")
    needs = []
    for target in model["needs"].get(uuid, []):
        target_node = model["all_nodes"][target]
        target_key = model["projects"][target_node["project_id"]]["key"]
        needs.append(
            {
                "wp_uuid": target,
                "wp8": target[:8],
                "project_key": target_key,
                "title": _wp_name(target_key, str(target_node.get("title") or target)),
            }
        )
    needs.sort(key=lambda row: (row["project_key"], row["wp8"]))
    geometry = {
        "wp_uuid": uuid,
        "wp8": wp8,
        "project_key": project_key,
        "project_name": project.get("name") or project_key,
        "name": name,
        "slug": slug,
        "title": title,
        "branch": branch,
        "tranche": int(tranche),
        "labels": [WORK_PACKAGE_LABEL, f"{WP_LABEL_PREFIX}{uuid}", project_label(project_key)],
        "milestone": f"T{int(tranche)}",
        "needs": needs,
    }
    geometry["body"] = render_body(wp, project, geometry, model)
    return geometry


def render_body(wp: dict, project: dict, geometry: dict, model: dict) -> str:
    key = project["key"]
    uuid = geometry["wp_uuid"]
    tranche = geometry["tranche"]
    ac = project.get("architecture_contract") or {}
    adm_phase = ac.get("adm_phase") or "unknown"
    plateau = ac.get("plateau") or "unknown"
    capability = project.get("capability") or ""
    capability_name = project.get("capability_name") or ""
    capability_text = f"{capability} {capability_name}".strip() or "none"
    requirements = list(wp.get("requirements") or [])
    project_requirements = list(project.get("requirements") or [])
    benefits = list(project.get("benefits") or [])
    schedule = [
        row
        for row in model.get("benefit_schedule") or []
        if isinstance(row, dict) and key in (row.get("projects") or [])
    ]
    outputs = list(wp.get("outputs") or [])
    parent = model["all_nodes"].get(wp.get("parent_id")) or {}
    phase_title = parent.get("title") or "unnamed phase"
    phase_id = parent.get("id") or "unknown"

    lines: list[str] = []
    lines.append(f"<!-- work-package-anchor: wp:{uuid} -->")
    lines.append("")
    lines.append("## Work-package anchor (ADR 0043)")
    lines.append("")
    lines.append(
        "This issue is the **work-package anchor** for WBS work package "
        f"`wp:{uuid}` (ADR 0043, `docs/decisions/0043-work-package-pr-lineage.md`). "
        "It is an anchor object, not a `unit` delivery issue: the four delivery artefacts "
        "(User story, Acceptance criteria Gherkin, Definition of ready, Definition of done) "
        "live on the work-package PR body."
    )
    lines.append("")
    lines.append(
        f"- **Tasks** are issues labelled `{TASK_LABEL}` and `wp:{uuid}` and nest under this "
        "anchor as native sub-issues; a task never gets its own branch or PR."
    )
    lines.append(
        f"- **Delivery is one PR** for this whole work package: branch `{geometry['branch']}` "
        "(many commits, one per task), one non-draft PR whose body carries `Closes #<this>`, "
        "one `Closes #<task>` per task, and the four delivery artefacts."
    )
    lines.append(
        "- The PR is admitted only when this work package's project is in the authorised active "
        "tranche with an accepted scope baseline and every `needs` prerequisite below is "
        "`accepted`; a second PR naming the same work package is refused."
    )
    lines.append(
        "- WBS acceptance (`wbs.update status=accepted`) requires the merged work-package PR, "
        "its merge SHA and a passing receipt for every `@verify` scenario at that SHA "
        "(`work_package_acceptance/v1`)."
    )
    lines.append(
        "- Source of record: `docs/plans/architecture/a3-remediation-plan.json` "
        f"(schema `{PLAN_SCHEMA}`, measured {model.get('measured_at') or 'unknown'})."
    )
    lines.append("")
    lines.append("## Programme")
    lines.append("")
    lines.append("| Field | Value |")
    lines.append("|---|---|")
    lines.append(f"| Project | `{key}` — {project.get('name') or key} |")
    lines.append(f"| Tranche | `{tranche}` |")
    lines.append(f"| Work package | `wp:{uuid}` |")
    lines.append(f"| ADM phase/plateau | `{adm_phase}` / `{plateau}` |")
    lines.append(f"| Benefits | {', '.join(f'`{b}`' for b in benefits) if benefits else 'none'} |")
    lines.append("")
    lines.append("## Work package")
    lines.append("")
    lines.append("| Field | Value |")
    lines.append("|---|---|")
    lines.append(f"| Work package id | `{uuid}` |")
    lines.append(f"| Short id (wp8) | `{geometry['wp8']}` |")
    lines.append(f"| Project | `{key}` — {project.get('name') or key} (`{project.get('id')}`) |")
    lines.append(f"| Tranche (A3 re-baseline) | `T{tranche}` (tranche {tranche}) |")
    lines.append(f"| A3 status | `{wp.get('status') or 'open'}` |")
    lines.append(f"| Parent phase | {phase_title} (`{phase_id}`) |")
    lines.append(f"| Capability | {capability_text} |")
    lines.append(f"| ADM phase/plateau | `{adm_phase}` / `{plateau}` |")
    lines.append(f"| Project outcome | {project.get('outcome') or 'none recorded'} |")
    lines.append(f"| Branch | `{geometry['branch']}` |")
    lines.append("")
    lines.append("## Deliverables and outputs")
    lines.append("")
    if outputs:
        lines.append("Declared outputs of this work package in the A3 plan:")
        lines.append("")
        for output in outputs:
            lines.append(f"- `{output}`")
    else:
        lines.append(
            "None recorded in A3: the project declares `output_class: "
            f"{project.get('output_class') or 'none'}` (no standard outputs)."
        )
    lines.append("")
    lines.append("## Requirements and benefit trace")
    lines.append("")
    lines.append(
        "- **Work-package requirements:** "
        + (", ".join(f"`{r}`" for r in requirements) if requirements else "none recorded")
    )
    lines.append(
        "- **Project requirements:** "
        + (
            ", ".join(f"`{r}`" for r in project_requirements)
            if project_requirements
            else "none recorded"
        )
    )
    lines.append(
        "- **Project benefits:** "
        + (", ".join(f"`{b}`" for b in benefits) if benefits else "none recorded")
    )
    if schedule:
        lines.append("")
        lines.append("| Benefit | Tranche | Transition |")
        lines.append("|---|---|---|")
        for row in schedule:
            lines.append(
                f"| `{row.get('benefit')}` | {row.get('tranche')} | "
                f"{row.get('transition') or 'none recorded'} |"
            )
    lines.append("")
    lines.append("## Needs prerequisites")
    lines.append("")
    if geometry["needs"]:
        lines.append(
            "Every work package below must be `accepted` before this work package's PR can be "
            f"admitted (A3 typed `needs` edges: {len(geometry['needs'])})."
        )
        lines.append("")
        for prerequisite in geometry["needs"]:
            lines.append(
                f"- `wp:{prerequisite['wp_uuid']}` — WP {prerequisite['wp8']} "
                f"{prerequisite['project_key']} — {prerequisite['title']}"
            )
    else:
        lines.append("None — this work package has no `needs` prerequisite in the A3 plan.")
    lines.append("")
    lines.append("## Acceptance references (A3)")
    lines.append("")
    lines.append(
        "The A3 plan records these scenario ids for this work package with their source paths. "
        "The work-package PR carries the Gherkin scenarios and the unique `@verify=<id>` tags "
        "that bind to tagged tests at the PR head."
    )
    lines.append("")
    lines.append("| Source | Scenario ids |")
    lines.append("|---|---|")
    for source, scenario_ids in _scenario_sources(wp, model["inventory"]):
        cells = ", ".join(f"`{sid}`" for sid in scenario_ids)
        lines.append(f"| `{source}` | {cells} |")
    lines.append("")
    return "\n".join(lines)


def build_anchors(plan: dict, seed: dict[str, dict]) -> dict:
    """Render every work package and partition active vs retired-excluded."""
    model = validate_plan(plan)
    model["benefit_schedule"] = plan.get("benefit_schedule") or []
    model["measured_at"] = plan.get("measured_at")
    active: list[dict] = []
    retired: dict[str, dict] = {}
    for wp in model["work_packages"]:
        project = model["projects"][wp["project_id"]]
        seed_project = seed.get(project["key"])
        reason = retired_reason(project, seed_project)
        rendered = render_anchor(wp, model, seed)
        if reason is not None:
            bucket = retired.setdefault(
                project["key"],
                {
                    "project_key": project["key"],
                    "project_name": project.get("name") or project["key"],
                    "status": project.get("status"),
                    "reason": reason,
                    "work_packages": [],
                },
            )
            bucket["work_packages"].append(
                {"wp_uuid": rendered["wp_uuid"], "wp8": rendered["wp8"], "title": rendered["title"]}
            )
            continue
        active.append(rendered)
    return {"model": model, "active": active, "retired": list(retired.values())}


def label_plan(active: list[dict], existing_labels: set[str]) -> list[dict]:
    """The labels that must exist for the active anchors, minus the existing ones."""
    wanted: list[dict] = []
    for name in (WORK_PACKAGE_LABEL, TASK_LABEL):
        if name not in existing_labels:
            color, description = LABEL_STYLE[name]
            wanted.append(
                {"name": name, "color": color, "description": description, "kind": "anchor"}
            )
    project_labels: dict[str, dict] = {}
    for anchor in active:
        key = project_label(anchor["project_key"])
        if key not in existing_labels and key not in project_labels:
            description = f"Programme project {anchor['project_key']}"
            project_labels[key] = {
                "name": key,
                "color": PROJECT_LABEL_COLOR,
                "description": description[:100],
                "kind": "project",
            }
    wanted.extend(sorted(project_labels.values(), key=lambda row: row["name"]))
    for anchor in active:
        name = f"{WP_LABEL_PREFIX}{anchor['wp_uuid']}"
        if name not in existing_labels:
            wanted.append(
                {
                    "name": name,
                    "color": WP_LABEL_COLOR,
                    "description": (
                        f"WP {anchor['wp8']} {anchor['project_key']} — {anchor['name']}"[:100]
                    ),
                    "kind": "work_package",
                }
            )
    return wanted


# --------------------------------------------------------------------------- GitHub transport


class Gh:
    """Thin `gh api` wrapper: retries transient/rate-limit failures, logs nothing secret."""

    def __init__(self, throttle: float, max_retries: int, sleep=time.sleep, runner=None):
        self.throttle = throttle
        self.max_retries = max_retries
        self._sleep = sleep
        self._runner = runner or self._run_subprocess
        self._writes_since_throttle = 0

    @staticmethod
    def _run_subprocess(args: list[str], stdin: str | None) -> tuple[int, str, str]:
        proc = subprocess.run(
            args, input=stdin, capture_output=True, text=True, check=False
        )
        return proc.returncode, proc.stdout, proc.stderr

    def call(self, args: list[str], stdin: str | None = None) -> tuple[int, str, str]:
        last_err = ""
        for attempt in range(self.max_retries + 1):
            rc, out, err = self._runner(args, stdin)
            if rc == 0:
                return rc, out, err
            last_err = err or out
            if not TRANSIENT_RE.search(last_err) or attempt == self.max_retries:
                return rc, out, err
            wait = min(60.0, 2.0 ** (attempt + 1))
            match = RETRY_RE.search(last_err)
            if match:
                wait = max(wait, min(300.0, float(match.group(1))))
            self._sleep(wait)
        return 1, "", last_err

    def api(
        self,
        method: str,
        path: str,
        payload: dict | None = None,
        paginate: bool = False,
    ) -> tuple[int, object, str]:
        args = ["gh", "api", path]
        if method.upper() != "GET":
            args = ["gh", "api", path, "--method", method.upper(), "--input", "-"]
        elif paginate:
            args = ["gh", "api", "--paginate", "--slurp", path]
        stdin = json.dumps(payload) if payload is not None else None
        rc, out, err = self.call(args, stdin)
        if rc != 0:
            return rc, None, (err or out).strip()
        try:
            if paginate:
                pages = json.loads(out)
                merged: list = []
                for page in pages if isinstance(pages, list) else [pages]:
                    if isinstance(page, list):
                        merged.extend(page)
                    else:
                        merged.append(page)
                return 0, merged, ""
            return 0, json.loads(out), ""
        except json.JSONDecodeError as error:
            return 1, None, f"unparseable JSON from {path}: {error}"

    def graphql(self, query: str) -> tuple[int, object, str]:
        rc, out, err = self.call(["gh", "api", "graphql", "-f", f"query={query}"], None)
        if rc != 0:
            return rc, None, (err or out).strip()
        try:
            return 0, json.loads(out), ""
        except json.JSONDecodeError as error:
            return 1, None, f"unparseable GraphQL response: {error}"

    def throttle_tick(self) -> None:
        if self.throttle > 0 and self._writes_since_throttle > 0:
            self._sleep(self.throttle)
        self._writes_since_throttle += 1


def fetch_existing_wp_issues(gh: Gh, repo: str) -> tuple[dict[str, dict], list[str]]:
    """Map wp uuid -> existing issue from every issue (open or closed) carrying a `wp:` label."""
    existing: dict[str, dict] = {}
    errors: list[str] = []
    page = 1
    while True:
        rc, payload, err = gh.api(
            "GET",
            f"repos/{repo}/issues?state=all&per_page=100&page={page}",
            paginate=False,
        )
        if rc != 0 or not isinstance(payload, list):
            errors.append(f"issue list page {page} failed: {err}")
            break
        if not payload:
            break
        for issue in payload:
            if not isinstance(issue, dict) or "pull_request" in issue:
                continue
            names = [
                label.get("name") if isinstance(label, dict) else str(label)
                for label in (issue.get("labels") or [])
            ]
            for name in names:
                if isinstance(name, str) and name.startswith(WP_LABEL_PREFIX):
                    uuid = name[len(WP_LABEL_PREFIX):]
                    if uuid not in existing:
                        existing[uuid] = {
                            "number": issue.get("number"),
                            "title": issue.get("title"),
                            "state": issue.get("state"),
                            "html_url": issue.get("html_url"),
                        }
        if len(payload) < 100:
            break
        page += 1
    return existing, errors


def fetch_labels(gh: Gh, repo: str) -> tuple[set[str], list[str]]:
    rc, payload, err = gh.api("GET", f"repos/{repo}/labels?per_page=100", paginate=True)
    if rc != 0 or not isinstance(payload, list):
        return set(), [f"label list failed: {err}"]
    return {
        str(label.get("name"))
        for label in payload
        if isinstance(label, dict) and label.get("name")
    }, []


def fetch_milestones(gh: Gh, repo: str) -> tuple[dict[str, int], list[str]]:
    rc, payload, err = gh.api(
        "GET", f"repos/{repo}/milestones?state=all&per_page=100", paginate=True
    )
    if rc != 0 or not isinstance(payload, list):
        return {}, [f"milestone list failed: {err}"]
    return {
        str(row.get("title")): int(row["number"])
        for row in payload
        if isinstance(row, dict) and row.get("title") and row.get("number") is not None
    }, []


def fetch_boards(gh: Gh, owner: str) -> tuple[list[dict], str | None]:
    query = (
        f'{{ organization(login: "{owner}") {{ projectsV2(first: 50) {{'
        " nodes { id number title closed url } } } }"
    )
    rc, payload, err = gh.graphql(query)
    if rc != 0:
        return [], err
    try:
        nodes = payload["data"]["organization"]["projectsV2"]["nodes"] or []
    except (KeyError, TypeError):
        errors = payload.get("errors") if isinstance(payload, dict) else None
        return [], json.dumps(errors or payload)[:400]
    boards = [
        {
            "id": node.get("id"),
            "number": node.get("number"),
            "title": node.get("title"),
            "closed": bool(node.get("closed")),
            "url": node.get("url"),
        }
        for node in nodes
        if isinstance(node, dict)
    ]
    return boards, None


def match_board(boards: list[dict], anchor: dict, project_name: str) -> dict | None:
    titles = {
        f"{anchor['project_key']} — {project_name}",
        f"{anchor['project_key']} - {project_name}",
    }
    prefix = f"{anchor['project_key']} — "
    for board in boards:
        if board.get("closed") or not board.get("id"):
            continue
        title = str(board.get("title") or "")
        if title in titles or title.startswith(prefix):
            return board
    return None


def add_to_board(gh: Gh, board_id: str, content_id: str) -> tuple[bool, str]:
    mutation = (
        "mutation($project: ID!, $content: ID!) { "
        "addProjectV2ItemById(input: {projectId: $project, contentId: $content}) { item { id } } }"
    )
    args = [
        "gh", "api", "graphql", "-f", f"query={mutation}",
        "-f", f"project={board_id}", "-f", f"content={content_id}",
    ]
    rc, out, err = gh.call(args, None)
    if rc != 0:
        return False, (err or out).strip()
    return True, ""


# --------------------------------------------------------------------------- plan / apply


def plan_work(plan: dict, seed: dict[str, dict], existing: dict[str, dict], labels: set[str],
              milestones: dict[str, int], boards: list[dict]) -> dict:
    built = build_anchors(plan, seed)
    active, retired = built["active"], built["retired"]
    creates: list[dict] = []
    already: list[dict] = []
    for anchor in active:
        hit = existing.get(anchor["wp_uuid"])
        if hit:
            already.append({**anchor, "issue_number": hit["number"], "issue_title": hit["title"],
                            "issue_state": hit["state"], "html_url": hit["html_url"]})
        else:
            creates.append(anchor)
    wanted_labels = label_plan(active, labels)
    warnings: list[str] = []
    for anchor in creates:
        if anchor["milestone"] not in milestones:
            warnings.append(
                f"milestone {anchor['milestone']} not found in {DEFAULT_REPO}; "
                f"WP {anchor['wp8']} would be created without a milestone"
            )
    matched_boards = {
        anchor["project_key"]: match_board(boards, anchor, anchor.get("project_name") or "")
        for anchor in creates
    }
    return {
        "built": built,
        "active": active,
        "retired": retired,
        "creates": creates,
        "existing": already,
        "wanted_labels": wanted_labels,
        "warnings": warnings,
        "matched_boards": {
            key: board for key, board in matched_boards.items() if board is not None
        },
    }


def write_report(report_path: Path, report: dict) -> None:
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text(
        json.dumps(report, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )


def plan_sha256(plan_path: Path) -> str:
    return hashlib.sha256(plan_path.read_bytes()).hexdigest()


HOME_PREFIX_RE = re.compile(r"^(?:/Users/[^/]+|/home/[^/]+)(?=/|$)")


def plan_display_path(plan_path: Path) -> str:
    """The plan path recorded in the committed report: repo-relative when it can be.

    A report generated from a worktree must not carry the capturing host's absolute home
    path. Resolve against ROOT first, then against the enclosing checkout (a worktree's `.git`
    file or a repository's `.git` directory), then fall back to the path with any home
    directory prefix replaced by `~`.
    """
    resolved = plan_path.resolve()
    try:
        return str(resolved.relative_to(ROOT.resolve()))
    except ValueError:
        pass
    for parent in [resolved, *resolved.parents]:
        if (parent / ".git").exists():
            try:
                return str(resolved.relative_to(parent))
            except ValueError:
                continue
    text = str(plan_path)
    if "/.worktrees/" in text:
        return ".worktrees/" + text.split("/.worktrees/", 1)[1]
    return HOME_PREFIX_RE.sub("~", text)


def apply_plan(repo: str, plan_path: Path, report_path: Path, plan: dict, seed: dict[str, dict],
               gh: Gh, json_out: bool, label_throttle: float) -> int:
    existing, errors = fetch_existing_wp_issues(gh, repo)
    labels, label_errors = fetch_labels(gh, repo)
    milestones, milestone_errors = fetch_milestones(gh, repo)
    boards, board_error = fetch_boards(gh, repo.split("/")[0])
    errors.extend(label_errors + milestone_errors)
    planned = plan_work(plan, seed, existing, labels, milestones, boards)
    failures: list[dict] = []
    created_labels: list[str] = []

    for label in planned["wanted_labels"]:
        rc, payload, err = gh.api(
            "POST",
            f"repos/{repo}/labels",
            {
                "name": label["name"],
                "color": label["color"],
                "description": label["description"],
            },
        )
        if rc != 0:
            failures.append({"kind": "label", "name": label["name"], "error": err})
            continue
        created_labels.append(label["name"])
        if label_throttle > 0:
            gh._sleep(label_throttle)

    by_uuid: dict[str, dict] = {}
    for anchor in planned["existing"]:
        by_uuid[anchor["wp_uuid"]] = {
            "wp_uuid": anchor["wp_uuid"],
            "wp8": anchor["wp8"],
            "project_key": anchor["project_key"],
            "name": anchor["name"],
            "title": anchor["title"],
            "tranche": anchor["tranche"],
            "status": "existing",
            "issue_number": anchor["issue_number"],
            "issue_title": anchor.get("issue_title"),
            "branch": anchor["branch"],
            "labels": anchor["labels"],
            "milestone": anchor["milestone"],
            "needs_count": len(anchor["needs"]),
            "html_url": anchor.get("html_url"),
            "board": None,
        }

    stopped: str | None = None
    for index, anchor in enumerate(planned["creates"]):
        if index > 0:
            gh.throttle_tick()
        payload: dict = {
            "title": anchor["title"],
            "body": anchor["body"],
            "labels": anchor["labels"],
        }
        milestone_number = milestones.get(anchor["milestone"])
        if milestone_number is not None:
            payload["milestone"] = milestone_number
        rc, issue, err = gh.api("POST", f"repos/{repo}/issues", payload)
        if rc != 0 or not isinstance(issue, dict) or issue.get("number") is None:
            failures.append(
                {
                    "kind": "issue",
                    "wp_uuid": anchor["wp_uuid"],
                    "title": anchor["title"],
                    "error": err or "issue create returned no number",
                }
            )
            if TRANSIENT_RE.search(err or "") and "rate limit" in (err or "").lower():
                stopped = f"rate limit after {len(by_uuid)} anchors: {err}"
                break
            continue
        issue_number = int(issue["number"])
        returned_labels = {
            label.get("name") if isinstance(label, dict) else str(label)
            for label in (issue.get("labels") or [])
        }
        board_added = None
        board = planned["matched_boards"].get(anchor["project_key"])
        if board is not None and issue.get("node_id"):
            ok, board_err = add_to_board(gh, board["id"], issue["node_id"])
            board_added = {"board": board.get("title"), "ok": ok, "error": board_err or None}
        by_uuid[anchor["wp_uuid"]] = {
            "wp_uuid": anchor["wp_uuid"],
            "wp8": anchor["wp8"],
            "project_key": anchor["project_key"],
            "name": anchor["name"],
            "title": anchor["title"],
            "tranche": anchor["tranche"],
            "status": "created",
            "issue_number": issue_number,
            "issue_title": issue.get("title") or anchor["title"],
            "branch": anchor["branch"],
            "labels": anchor["labels"],
            "returned_labels": sorted(returned_labels),
            "milestone": anchor["milestone"],
            "needs_count": len(anchor["needs"]),
            "html_url": issue.get("html_url"),
            "board": board_added,
        }

    anchors = [
        by_uuid[anchor["wp_uuid"]]
        for anchor in planned["active"]
        if anchor["wp_uuid"] in by_uuid
    ]
    anchors.sort(key=lambda row: (row["project_key"], row["wp8"]))
    retired_wps = sum(len(entry["work_packages"]) for entry in planned["retired"])
    report = {
        "schema": SCHEMA,
        "generated_at": dt.datetime.now(dt.UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "repo": repo,
        "plan": {
            "path": plan_display_path(plan_path),
            "sha256": plan_sha256(plan_path),
            "schema": plan.get("schema"),
            "measured_at": plan.get("measured_at"),
        },
        "counts": {
            "work_packages_total": len(planned["active"]) + retired_wps,
            "active_work_packages": len(planned["active"]),
            "planned_create": len(planned["creates"]),
            "created": sum(1 for row in anchors if row["status"] == "created"),
            "existing": sum(1 for row in anchors if row["status"] == "existing"),
            "retired_excluded": retired_wps,
            "failed": len(failures),
        },
        "labels": {
            "created": created_labels,
            "preexisting_count": len(labels),
        },
        "boards": {
            "visible": len(boards),
            "visible_titles": [board.get("title") for board in boards],
            "matched": len(planned["matched_boards"]),
            "error": board_error,
        },
        "retired_projects": planned["retired"],
        "warnings": planned["warnings"],
        "failures": failures,
        "stopped_reason": stopped,
        "anchors": anchors,
    }
    write_report(report_path, report)
    if json_out:
        print(json.dumps(report, indent=2, ensure_ascii=False))
    else:
        counts = report["counts"]
        print(
            f"apply: created={counts['created']} existing={counts['existing']} "
            f"retired_excluded={counts['retired_excluded']} failed={counts['failed']} "
            f"labels_created={len(created_labels)} -> {report_path}"
        )
        for entry in planned["retired"]:
            print(
                f"retired project {entry['project_key']} ({entry['reason']}): "
                f"{len(entry['work_packages'])} work packages excluded"
            )
        if stopped:
            print(f"stopped: {stopped}")
    return 0 if not failures and not stopped else 1


def dry_run(plan: dict, seed: dict[str, dict], repo: str, gh: Gh, json_out: bool) -> int:
    existing, errors = fetch_existing_wp_issues(gh, repo)
    labels, label_errors = fetch_labels(gh, repo)
    milestones, milestone_errors = fetch_milestones(gh, repo)
    boards, board_error = fetch_boards(gh, repo.split("/")[0])
    errors.extend(label_errors + milestone_errors)
    if errors:
        for message in errors:
            print(f"wp_anchor_issues: {message}", file=sys.stderr)
        return 2
    planned = plan_work(plan, seed, existing, labels, milestones, boards)
    summary = {
        "schema": SCHEMA,
        "mode": "dry-run",
        "repo": repo,
        "counts": {
            "work_packages_total": len(planned["active"])
            + sum(len(e["work_packages"]) for e in planned["retired"]),
            "active_work_packages": len(planned["active"]),
            "planned_create": len(planned["creates"]),
            "existing": len(planned["existing"]),
            "labels_to_create": len(planned["wanted_labels"]),
            "retired_excluded": sum(len(e["work_packages"]) for e in planned["retired"]),
        },
        "labels_to_create": [label["name"] for label in planned["wanted_labels"]],
        "boards": {
            "visible": len(boards),
            "matched": len(planned["matched_boards"]),
            "error": board_error,
        },
        "retired_projects": [
            {
                "project_key": entry["project_key"],
                "reason": entry["reason"],
                "work_packages": entry["work_packages"],
            }
            for entry in planned["retired"]
        ],
        "warnings": planned["warnings"],
        "create": [
            {
                "wp_uuid": anchor["wp_uuid"],
                "wp8": anchor["wp8"],
                "project_key": anchor["project_key"],
                "title": anchor["title"],
                "branch": anchor["branch"],
                "labels": anchor["labels"],
                "milestone": anchor["milestone"],
            }
            for anchor in planned["creates"]
        ],
        "existing": [
            {
                "wp_uuid": anchor["wp_uuid"],
                "wp8": anchor["wp8"],
                "project_key": anchor["project_key"],
                "issue_number": anchor["issue_number"],
            }
            for anchor in planned["existing"]
        ],
    }
    if json_out:
        print(json.dumps(summary, indent=2, ensure_ascii=False))
    else:
        counts = summary["counts"]
        print(
            f"dry-run: work_packages={counts['work_packages_total']} "
            f"planned_create={counts['planned_create']} existing={counts['existing']} "
            f"retired_excluded={counts['retired_excluded']} "
            f"labels_to_create={counts['labels_to_create']} boards_visible={len(boards)}"
        )
        for entry in planned["retired"]:
            print(
                f"retired project {entry['project_key']} ({entry['reason']}): "
                f"{len(entry['work_packages'])} work packages excluded and surfaced"
            )
        for anchor in planned["creates"]:
            print(
                f"CREATE {anchor['title']}  labels={','.join(anchor['labels'])} "
                f"milestone={anchor['milestone']} branch={anchor['branch']}"
            )
        for anchor in planned["existing"]:
            print(
                f"EXISTING WP {anchor['wp8']} {anchor['project_key']} "
                f"-> issue #{anchor['issue_number']}"
            )
        for warning in planned["warnings"]:
            print(f"WARN {warning}")
    return 0


def render_all(plan: dict, seed: dict[str, dict]) -> list[dict]:
    built = build_anchors(plan, seed)
    return built["active"]


# --------------------------------------------------------------------------- report check


def check_report(plan: dict, seed: dict[str, dict], report: dict, plan_path: Path) -> list[str]:
    """Every invariant the committed lineage report must satisfy (empty = pass)."""
    gaps: list[str] = []
    if not isinstance(report, dict):
        return ["report is not a JSON object"]
    if report.get("schema") != SCHEMA:
        gaps.append(f"report schema is {report.get('schema')!r}, want {SCHEMA!r}")
    report_plan = report.get("plan") or {}
    if report_plan.get("sha256") != plan_sha256(plan_path):
        gaps.append("report plan sha256 does not match the committed A3 plan")
    built = build_anchors(plan, seed)
    active = {anchor["wp_uuid"]: anchor for anchor in built["active"]}
    retired: set[str] = set()
    for entry in built["retired"]:
        for row in entry["work_packages"]:
            retired.add(row["wp_uuid"])
    all_wps = set(active) | retired

    anchors = report.get("anchors")
    if not isinstance(anchors, list):
        return [*gaps, "report anchors is not a list"]
    seen: dict[str, int] = collections.Counter()
    for row in anchors:
        if not isinstance(row, dict):
            gaps.append("anchor row is not an object")
            continue
        uuid = str(row.get("wp_uuid") or "")
        seen[uuid] += 1
        if uuid not in all_wps:
            gaps.append(f"anchor {uuid!r} is not a work_package of the A3 plan")
        if uuid in retired:
            gaps.append(f"anchor {uuid} belongs to a retired project and must not be anchored")
        number = row.get("issue_number")
        if not isinstance(number, int) or number <= 0:
            gaps.append(f"anchor {uuid} has no valid issue_number")
        expected = active.get(uuid)
        if expected is not None:
            if row.get("title") != expected["title"]:
                gaps.append(f"anchor {uuid} title {row.get('title')!r} != {expected['title']!r}")
            if row.get("branch") != expected["branch"]:
                gaps.append(f"anchor {uuid} branch {row.get('branch')!r} != {expected['branch']!r}")
            if not WP_BRANCH_RE.match(str(row.get("branch") or "")):
                gaps.append(f"anchor {uuid} branch does not match the work-package branch pattern")
            labels = set(row.get("labels") or [])
            required_labels = {
                WORK_PACKAGE_LABEL,
                f"{WP_LABEL_PREFIX}{uuid}",
                project_label(expected["project_key"]),
            }
            if not required_labels <= labels:
                gaps.append(f"anchor {uuid} labels lack {sorted(required_labels - labels)}")
            if row.get("status") not in ("created", "existing"):
                gaps.append(f"anchor {uuid} status {row.get('status')!r} is not created/existing")
    for uuid, count in seen.items():
        if count > 1:
            gaps.append(f"anchor {uuid} appears {count} times")
    missing_active = sorted(set(active) - set(seen))
    if missing_active:
        gaps.append(
            f"{len(missing_active)} active work package(s) unaccounted in anchors: "
            + ", ".join(missing_active[:5])
        )
    report_retired = report.get("retired_projects") or []
    reported_retired: list[str] = []
    for entry in report_retired:
        if isinstance(entry, dict):
            for row in entry.get("work_packages") or []:
                if isinstance(row, dict) and row.get("wp_uuid"):
                    reported_retired.append(str(row["wp_uuid"]))
    if sorted(reported_retired) != sorted(retired):
        gaps.append(
            f"retired work packages in report ({len(reported_retired)}) do not equal the plan's "
            f"retired set ({len(retired)})"
        )
    counts = report.get("counts") or {}
    if counts.get("work_packages_total") != len(all_wps):
        gaps.append(
            f"counts.work_packages_total {counts.get('work_packages_total')!r} != {len(all_wps)}"
        )
    if counts.get("active_work_packages") != len(active):
        gaps.append(
            f"counts.active_work_packages {counts.get('active_work_packages')!r} != {len(active)}"
        )
    created = sum(1 for row in anchors if isinstance(row, dict) and row.get("status") == "created")
    existing = sum(
        1 for row in anchors if isinstance(row, dict) and row.get("status") == "existing"
    )
    if counts.get("created") != created:
        gaps.append(f"counts.created {counts.get('created')!r} != {created}")
    if counts.get("existing") != existing:
        gaps.append(f"counts.existing {counts.get('existing')!r} != {existing}")
    if counts.get("retired_excluded") != len(retired):
        gaps.append(f"counts.retired_excluded {counts.get('retired_excluded')!r} != {len(retired)}")
    if counts.get("failed") not in (0, len(report.get("failures") or [])):
        gaps.append("counts.failed disagrees with the failures list")
    if counts.get("created", 0) + counts.get("existing", 0) != len(active):
        gaps.append(
            "counts.created + counts.existing does not equal the active work-package count"
        )
    return gaps


# --------------------------------------------------------------------------- CLI


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Create A3 work-package anchor issues under ADR 0043 (dry-run by default)."
    )
    parser.add_argument("--plan", default=DEFAULT_PLAN, help="A3 plan JSON path")
    parser.add_argument("--seed", default=DEFAULT_SEED, help="seed programme JSON path (statuses)")
    parser.add_argument("--repo", default=DEFAULT_REPO, help="GitHub owner/name")
    parser.add_argument("--apply", action="store_true", help="create labels and anchor issues")
    parser.add_argument(
        "--report", default=DEFAULT_REPORT, help="lineage report path written by --apply"
    )
    parser.add_argument("--check-report", help="validate a committed report against the plan")
    parser.add_argument(
        "--render-json", action="store_true", help="print rendered anchors and exit (no gh)"
    )
    parser.add_argument("--json", action="store_true", help="machine-readable stdout")
    parser.add_argument("--throttle", type=float, default=1.0, help="seconds between issue creates")
    parser.add_argument(
        "--label-throttle", type=float, default=0.1, help="seconds between label creates"
    )
    parser.add_argument(
        "--max-retries", type=int, default=5, help="retries for transient/rate-limit"
    )
    return parser.parse_args(argv)


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    plan_path = Path(args.plan)
    if not plan_path.is_absolute():
        plan_path = ROOT / plan_path
    seed_path = Path(args.seed)
    if not seed_path.is_absolute():
        seed_path = ROOT / seed_path
    try:
        plan = load_plan(plan_path)
        seed = load_seed(seed_path)
    except InputError as error:
        print(f"wp_anchor_issues: {error}", file=sys.stderr)
        return 2

    if args.check_report:
        report_path = Path(args.check_report)
        if not report_path.is_absolute():
            report_path = ROOT / report_path
        try:
            report = json.loads(report_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as error:
            print(f"wp_anchor_issues: cannot read report {report_path}: {error}", file=sys.stderr)
            return 2
        try:
            gaps = check_report(plan, seed, report, plan_path)
        except InputError as error:
            print(f"wp_anchor_issues: {error}", file=sys.stderr)
            return 2
        if gaps:
            for gap in gaps:
                print(f"report gap: {gap}", file=sys.stderr)
            return 1
        counts = report.get("counts", {})
        print(
            f"report ok: {counts.get('work_packages_total')} work packages = "
            f"{counts.get('created')} created + {counts.get('existing')} existing + "
            f"{counts.get('retired_excluded')} retired-excluded"
        )
        return 0

    if args.render_json:
        try:
            rendered = render_all(plan, seed)
        except InputError as error:
            print(f"wp_anchor_issues: {error}", file=sys.stderr)
            return 2
        print(json.dumps(rendered, indent=2, ensure_ascii=False))
        return 0

    gh = Gh(throttle=args.throttle, max_retries=args.max_retries)
    try:
        if not args.apply:
            return dry_run(plan, seed, args.repo, gh, args.json)
        report_path = Path(args.report)
        if not report_path.is_absolute():
            report_path = ROOT / report_path
        return apply_plan(
            args.repo, plan_path, report_path, plan, seed, gh, args.json, args.label_throttle
        )
    except InputError as error:
        print(f"wp_anchor_issues: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
