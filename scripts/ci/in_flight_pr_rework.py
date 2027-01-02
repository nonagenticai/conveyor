#!/usr/bin/env python3
"""In-flight PR rework to the ADR 0043 work-package PR lineage.

WHY THIS FILE EXISTS
--------------------
ADR 0043 (`docs/decisions/0043-work-package-pr-lineage.md`) settles the delivery lineage as
programme -> tranche -> project -> work package (one PR, anchor issue `wp:<uuid>`, branch
`wp/<project-key>-<wp8>-<slug>`) -> task (issue/commit, never its own PR). The owner direction
of 2026-12-27 asks for the in-flight open pull requests to be reworked onto that structure:
enumerate the open PRs and the dangerously overlapping active branches, resolve each PR's
project, tranche and candidate A3 work package (`docs/plans/architecture/a3-remediation-plan.json`,
294 work packages) from deterministic evidence, record the disposition, and apply ONLY the safe
GitHub edits (labels, title, one migration comment). A PR is never closed, merged, force-pushed
or branch-renamed here; a `wp:<uuid>` is never invented.

THE RULES
---------
- Project: one known project-key label (`<KEY>` / `project:<KEY>`), a matching title prefix, a
  `wp/<KEY>-...` branch, or the agreed project of the closed issues (`Closes #N` +
  `closingIssuesReferences`). Two or more distinct answers are `ambiguous`; none is `unmatched`.
- Tranche: the project's tranche in the A3 plan (`meta.tranche`/`tranche_number`/`tranche`).
- Candidate A3 work package (within the resolved project): a `wp:<uuid>` label naming an A3
  `work_package` node; a `wp/<KEY>-<wp8>-<slug>` branch whose `wp8` names one; a closed issue's
  `wp:<uuid>` label; a `<KEY>:<output>` token or the work package's topic phrase (>= 14 chars) in
  the title. A `wp:` label whose UUID is not an A3 node is `stale_wp_label` and is never
  re-pointed. More than one candidate is `ambiguous` (`multiple_work_packages`); none is
  `no_work_package_signal`.
- Forward-only boundary: a PR created before `--effective-since` (default
  `2026-12-27T00:00:00Z`, ADR 0043 `EFFECTIVE_SINCE_TS`) is `legacy_grandfathered`; nothing is
  reopened and no second PR is created for it.
- One PR delivers a work package: two open PRs naming the same A3 work package are both flagged
  `duplicate_work_package_pr` (naming the other). Two open PRs closing the same issue are
  `duplicate_closing_issue`. Neither is closed here.
- Branch convention: `wp/<project-key>-<wp8>-<slug>`; a legacy `issue/<n>-<slug>` or other branch
  is recorded as a convention gap per PR (a branch cannot be renamed on GitHub).
- Dangerous overlaps: two active branches sharing >= 2 changed files, sharing a key gate file, or
  adding different files for the same migration version (`migration_collision`); one active
  branch that is an ancestor of another is `superseded_by_ancestor`.
- Dispositions: `single_wp_pr` (the unique open PR for a matched A3 work package),
  `duplicate_work_package_pr`, `duplicate_closing_issue`, `legacy_in_flight` (a legacy/out-of-
  sequence PR with no A3 work-package match — the live in-flight set), `automation_exempt`
  (automation registry refresh, not a work-package PR).
- Safe edits: `single_wp_pr` gets its project label + `wp:<uuid>` + the readable
  `T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <desc> - <wp8>`;
  `legacy_in_flight` with one matched project gets only its project label and keeps its own
  title (no wp8 exists, so a `WP` title would invent an identity; a LEGACY prefix is not
  applied); an ambiguous PR gets no guessed project/work-package label; `automation_exempt`
  gets no edit. Every open PR gets one marker
  comment (`<!-- wp-lineage-rework 2026-12-27 -->`). The apply is idempotent and never edits a
  body, closes/merges a PR or touches a branch.

CLI:
    in_flight_pr_rework.py --plan PATH (--gh-live | --prs FILE --issues FILE [--branches FILE])
        [--repo OWNER/NAME] [--main-sha SHA] [--effective-since ISO] [--active-since ISO]
        [--as-of ISO] [--report PATH] [--apply] [--json | --summary]
    in_flight_pr_rework.py --plan PATH --report-check PATH [--json | --summary]
Exit codes: 0 ok, 1 report-check gap or apply refusal, 2 unreadable input or usage error.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any, Callable

sys.path.insert(0, str(Path(__file__).resolve().parent))
import work_package_lineage as lineage  # noqa: E402  (the one short-id rule)
import wp_titles  # noqa: E402  (the one readable title model)

SCHEMA = "in-flight-pr-rework/v1"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_REPO = "nonagenticai/conveyor"
EFFECTIVE_SINCE_TS = "2026-12-27T00:00:00Z"
COMMENT_MARKER = "<!-- wp-lineage-rework 2026-12-27 -->"
MIN_TOPIC_LEN = 14

WP_BRANCH_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
LEGACY_BRANCH_RE = re.compile(r"^issue/(?P<issue>\d+)-(?P<slug>.+)$")
UUID_RE = re.compile(r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}")
CLOSES_RE = re.compile(r"(?i)\b(?:closes|fixes|resolves)\s*:?\s*#(\d+)\b")
MIGRATION_RE = re.compile(r"^migrations/(?P<version>\d+)_(?P<rest>.+)\.sql$")
TITLE_ISSUE_PREFIX_RE = re.compile(r"^#\d+\s+")
TITLE_WP_PREFIX_RE = re.compile(
    r"^(?:LEGACY\s+)?(?:WP\s+[0-9a-f]{8}\s+)?[A-Za-z0-9][A-Za-z0-9._-]*\s+—\s+"
)
TOPIC_TAIL_RE = re.compile(r"\s*\((?:RQ|CON)-[0-9A-Za-z-]+\s*\)\s*$")
DISPOSITIONS = (
    "single_wp_pr",
    "duplicate_work_package_pr",
    "duplicate_closing_issue",
    "legacy_in_flight",
    "automation_exempt",
)
KEY_OVERLAP_PATHS = frozenset(
    {
        ".github/workflows/ci-public.yml",
        ".github/workflows/preflight.yml",
        ".github/workflows/web.yml",
        "scripts/ci/early-gate.sh",
        "scripts/ci/board.py",
        "scripts/ci/issue_contract.py",
        "scripts/ci/pr_contract.py",
        "scripts/ci/sequencing.py",
        "scripts/ci/work_package_lineage.py",
        "docs/plans/03-DELIVERY.md",
        "served-spec.lock.json",
        "Cargo.lock",
    }
)


# --------------------------------------------------------------------------- small helpers


def _load_json(path: str | Path) -> Any:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def sha256_file(path: str | Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def _labels(item: dict[str, Any]) -> list[str]:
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


def _parse_utc(value: Any) -> datetime | None:
    text = str(value or "").strip()
    if not text:
        return None
    if text.endswith(("Z", "z")):
        text = text[:-1] + "+00:00"
    try:
        parsed = datetime.fromisoformat(text)
    except ValueError:
        return None
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=timezone.utc)
    return parsed.astimezone(timezone.utc)


def _topic(title: str) -> str:
    text = title.split("—", 1)[1].strip() if "—" in title else title.strip()
    text = TOPIC_TAIL_RE.sub("", text).strip()
    return text.lower()


def _int(value: Any) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, str) and re.fullmatch(r"-?\d+", value.strip()):
        return int(value.strip())
    return None


def parse_branch(ref: str) -> dict[str, Any]:
    text = (ref or "").strip()
    match = WP_BRANCH_RE.match(text)
    if match:
        return {
            "kind": "wp",
            "project_key": match.group("project"),
            "wp8": match.group("wp8"),
            "wp_id": (lineage.parse_branch(text) or {}).get("wp_id"),
            "slug": match.group("slug"),
            "raw": text,
        }
    match = LEGACY_BRANCH_RE.match(text)
    if match:
        return {
            "kind": "legacy_issue",
            "issue": int(match.group("issue")),
            "slug": match.group("slug"),
            "raw": text,
        }
    return {"kind": "other", "raw": text}


# --------------------------------------------------------------------------- plan index


def build_plan_index(plan: dict[str, Any]) -> dict[str, Any]:
    projects: dict[str, dict[str, Any]] = {}
    for row in plan.get("projects") or []:
        if not isinstance(row, dict):
            continue
        key = str(row.get("key") or row.get("id") or "")
        if not key:
            continue
        tranche = row.get("tranche")
        if tranche is None and isinstance(row.get("meta"), dict):
            tranche = row["meta"].get("tranche")
        if tranche is None:
            tranche = row.get("tranche_number")
        try:
            tranche = int(tranche) if tranche is not None else None
        except (TypeError, ValueError):
            tranche = None
        outputs: set[str] = set()
        for item in row.get("declared_outputs") or []:
            if isinstance(item, str):
                outputs.add(item.split(":", 1)[-1])
        projects[key] = {
            "key": key,
            "id": str(row.get("id") or ""),
            "name": str(row.get("name") or key),
            "tranche": tranche,
            "outputs": outputs,
        }
    key_by_project_id = {row["id"]: key for key, row in projects.items() if row["id"]}
    wps: dict[str, dict[str, Any]] = {}
    wps_by_project: dict[str, list[dict[str, Any]]] = {}
    for node in plan.get("wbs_nodes") or []:
        if not isinstance(node, dict) or str(node.get("kind") or "").strip().lower() != "work_package":
            continue
        node_id = str(node.get("id") or "")
        if not node_id or node_id in wps:
            continue
        key = str(node.get("project_key") or "")
        if not key:
            key = key_by_project_id.get(str(node.get("project_id") or ""), "")
        title = str(node.get("title") or node_id)
        outputs = tuple(str(o) for o in (node.get("outputs") or []) if isinstance(o, str))
        wp = {
            "id": node_id,
            "project_key": key,
            "project_id": str(node.get("project_id") or ""),
            "title": title,
            "topic": _topic(title),
            "outputs": outputs,
            "status": str(node.get("status") or "open"),
        }
        wps[node_id] = wp
        wps_by_project.setdefault(key, []).append(wp)
    for wp in wps.values():
        if wp["project_key"] in projects:
            for output in wp["outputs"]:
                projects[wp["project_key"]]["outputs"].add(output.split(":", 1)[-1])
    tranche_keys = frozenset(k for k in projects if re.fullmatch(r"T\d+", k))
    return {
        "projects": projects,
        "project_keys": frozenset(projects),
        "tranche_keys": tranche_keys,
        "wps": wps,
        "wps_by_project": wps_by_project,
        "work_packages_total": len(wps),
        "titles": wp_titles.build_title_model(plan),
    }


def _label_project(labels: list[str], index: dict[str, Any]) -> dict[str, Any]:
    known: list[str] = []
    for label in labels:
        if label.startswith("project:"):
            key = label[len("project:") :]
            if key in index["projects"] and key not in known:
                known.append(key)
        elif label in index["projects"] and label not in known:
            known.append(label)
    if len(known) > 1:
        specific = [k for k in known if k not in index["tranche_keys"]]
        if len(specific) == 1:
            return {"status": "matched", "project": specific[0], "signal": "project_label_specific"}
        return {
            "status": "ambiguous",
            "reason": "multiple_project_labels",
            "candidates": sorted(known),
        }
    if len(known) == 1:
        return {"status": "matched", "project": known[0], "signal": "project_label"}
    return {"status": "unmatched", "reason": "no_project_signal", "candidates": []}


def _title_prefix_project(title: str, index: dict[str, Any]) -> str | None:
    for key in sorted(index["projects"], key=len, reverse=True):
        if re.match(re.escape(key) + r"\s*(?:—|–|-|:)\s+", title or ""):
            return key
    return None


def _issue_project(issue: dict[str, Any], index: dict[str, Any]) -> dict[str, Any]:
    resolved = _label_project(_labels(issue), index)
    if resolved["status"] != "unmatched":
        return resolved
    prefix = _title_prefix_project(str(issue.get("title") or ""), index)
    if prefix:
        return {"status": "matched", "project": prefix, "signal": "title_prefix"}
    return {"status": "unmatched", "reason": "no_project_signal", "candidates": []}


# --------------------------------------------------------------------------- per-PR resolution


def _resolve_project(
    pr: dict[str, Any],
    issues_by_number: dict[int, dict[str, Any]],
    index: dict[str, Any],
    branch: dict[str, Any],
) -> dict[str, Any]:
    signals: list[tuple[str, set[str]]] = []
    labelled = _label_project(_labels(pr), index)
    if labelled["status"] == "ambiguous":
        return {
            "status": "ambiguous",
            "reason": labelled["reason"],
            "candidates": labelled["candidates"],
            "signals": [],
        }
    if labelled["status"] == "matched":
        signals.append((labelled["signal"], {labelled["project"]}))
    prefix = _title_prefix_project(str(pr.get("title") or ""), index)
    if prefix:
        signals.append(("title_prefix", {prefix}))
    if branch["kind"] == "wp" and branch["project_key"] in index["projects"]:
        signals.append(("branch_wp", {branch["project_key"]}))
    closing_projects: set[str] = set()
    for number in pr.get("closing_issues") or []:
        issue_id = _int(number)
        issue = issues_by_number.get(issue_id) if issue_id is not None else None
        if issue is None:
            continue
        resolved = _issue_project(issue, index)
        if resolved["status"] == "matched":
            closing_projects.add(resolved["project"])
    if closing_projects:
        signals.append(("closing_issue_project", closing_projects))
    union: set[str] = set()
    for _, cands in signals:
        union |= cands
    if len(union) > 1:
        only_closing = len(signals) == 1 and signals[0][0] == "closing_issue_project"
        return {
            "status": "ambiguous",
            "reason": "closing_issue_projects_disagree"
            if only_closing
            else "project_signals_disagree",
            "candidates": sorted(union),
            "signals": [name for name, _ in signals],
        }
    if len(union) == 1:
        project = next(iter(union))
        matched_signals = [name for name, cands in signals if project in cands]
        return {
            "status": "matched",
            "project": project,
            "signal": matched_signals[0],
            "signals": matched_signals,
            "candidates": [project],
        }
    return {"status": "unmatched", "reason": "no_project_signal", "candidates": [], "signals": []}


def _resolve_work_package(
    pr: dict[str, Any],
    project: str | None,
    issues_by_number: dict[int, dict[str, Any]],
    index: dict[str, Any],
    branch: dict[str, Any],
) -> dict[str, Any]:
    candidates: dict[str, list[str]] = {}
    stale_labels: list[str] = []
    title = str(pr.get("title") or "")

    def add(wp_id: str, signal: str) -> None:
        bucket = candidates.setdefault(wp_id, [])
        if signal not in bucket:
            bucket.append(signal)

    for label in _labels(pr):
        if not label.startswith("wp:"):
            continue
        suffix = label[len("wp:") :].strip()
        node = index["wps"].get(suffix)
        if node is None:
            stale_labels.append(label)
            continue
        if project and node["project_key"] != project:
            continue
        add(node["id"], "wp_label")

    if branch["kind"] == "wp" and not candidates:
        # The branch shows the last 8 characters: it finds a package, but never outvotes a full id.
        branch_project = project or branch["project_key"]
        hits = [
            wp
            for wp in index["wps_by_project"].get(branch_project, [])
            if lineage.branch_fits(branch, wp["id"])
        ]
        for wp in hits:
            add(wp["id"], "wp_branch")

    if project:
        for number in pr.get("closing_issues") or []:
            issue_id = _int(number)
            issue = issues_by_number.get(issue_id) if issue_id is not None else None
            if issue is None:
                continue
            for label in _labels(issue):
                if not label.startswith("wp:"):
                    continue
                node = index["wps"].get(label[len("wp:") :].strip())
                if node and node["project_key"] == project:
                    add(node["id"], "closed_issue_work_package")

        for match in UUID_RE.finditer(title):
            node = index["wps"].get(match.group(0))
            if node and node["project_key"] == project:
                add(node["id"], "wp_uuid")

    if project:
        for wp in index["wps_by_project"].get(project, []):
            for output in wp["outputs"]:
                if output in title:
                    add(wp["id"], f"wp_output_ref:{output}")
            if len(wp["topic"]) >= MIN_TOPIC_LEN and wp["topic"] in title.lower():
                add(wp["id"], "wp_topic_phrase")

    if len(candidates) == 1:
        wp_id = next(iter(candidates))
        return {
            "status": "matched",
            "work_package": wp_id,
            "signal": candidates[wp_id][0],
            "signals": sorted(candidates[wp_id]),
        }
    if len(candidates) > 1:
        return {
            "status": "ambiguous",
            "reason": "multiple_work_packages",
            "candidates": sorted(candidates),
        }
    return {
        "status": "unmatched",
        "reason": "stale_wp_label" if stale_labels else "no_work_package_signal",
        "candidates": [],
        "stale_wp_labels": stale_labels,
    }


def _branch_gap(branch: dict[str, Any], wp_id: str | None) -> str | None:
    if branch["kind"] == "wp":
        if wp_id and lineage.branch_contradicts(branch, wp_id):
            return (
                f"branch_identity_mismatch: branch {branch['raw']} carries wp8 "
                f"{branch['wp8']} but the work package is {wp_id}"
            )
        return None
    if branch["kind"] == "legacy_issue":
        expected = (
            f"wp/<project-key>-{lineage.short_id(wp_id)}-<slug>"
            if wp_id
            else "wp/<project-key>-<wp8>-<slug>"
        )
        return f"legacy_issue_branch: {branch['raw']} is not {expected}"
    return (
        f"branch_shape: {branch['raw']} is neither wp/<project-key>-<wp8>-<slug> "
        "nor issue/<n>-<slug>"
    )


def _clean_description(title: str) -> str:
    text = (title or "").strip()
    text = TITLE_ISSUE_PREFIX_RE.sub("", text)
    text = TITLE_WP_PREFIX_RE.sub("", text)
    return text.strip()


def propose_edits(row: dict[str, Any], titles: wp_titles.TitleModel | None = None) -> dict[str, Any]:
    """The safe edits for one resolved PR row: labels, title and the marker comment."""
    labels = set(row["labels_before"])
    add_labels: list[str] = []
    title: str | None = None
    desc = _clean_description(row["title_before"])
    project = row.get("project") if row.get("project_status") == "matched" else None
    wp_id = row.get("work_package") if row.get("work_package_status") == "matched" else None
    disposition = row["disposition"]
    if disposition == "automation_exempt":
        return {"add_labels": [], "title": None, "comment": True}
    if project and project not in labels:
        add_labels.append(project)
    if wp_id and project and f"wp:{wp_id}" not in labels:
        add_labels.append(f"wp:{wp_id}")
    if wp_id and project and titles is not None:
        identity = titles.identity(wp_id)
        desc = wp_titles.extract_pr_description(desc, identity, wp_id[:8])
        wanted = titles.pr_title(wp_id, desc)
        if wanted != row["title_before"]:
            title = wanted
    # legacy_in_flight / duplicate_closing_issue PRs keep their own title: there is no wp8,
    # so no WP identity is invented and no LEGACY prefix is applied (owner direction 2026-12-27).
    return {"add_labels": add_labels, "title": title, "comment": True}


def _comment_text(row: dict[str, Any]) -> str:
    lines = [COMMENT_MARKER, "**Work-package PR lineage migration (ADR 0043, 2026-12-27)**", ""]
    disposition = row["disposition"]
    project = row.get("project")
    tranche = row.get("tranche")
    wp_id = row.get("work_package")
    timing = row["timing"]
    if disposition == "automation_exempt":
        lines.append(
            "Automation registry refresh PR — not a work-package PR; exempt from the ADR 0043 "
            "work-package lineage edits. No action required; land via the normal queue."
        )
        return "\n".join(lines) + "\n"
    if disposition == "single_wp_pr":
        lines.append(
            f"This PR is the single work-package PR for `{wp_id}` (project `{project}`, tranche "
            f"`{tranche}`). Labels `{project}` and `wp:{wp_id}` are added and the title follows "
            "`T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <desc> - "
            "<wp8>`. Keep fixes as commits on this branch — a task never owns a PR."
        )
    elif disposition == "duplicate_work_package_pr":
        others = ", ".join(f"#{n}" for n in row["duplicate_of"])
        lines.append(
            f"This PR and {others} both name work package `{wp_id}`: ADR 0043 allows one PR per "
            "work package. Do not open another PR; the owning lane and the owner choose the "
            "surviving PR (this rework closes neither). Push fixes as commits to the survivor."
        )
    elif disposition == "duplicate_closing_issue":
        others = ", ".join(f"#{n}" for n in row["duplicate_of"])
        lines.append(
            f"This PR shares its closing issue with {others}: one PR per unit/work package. Do "
            "not open another PR; the owning lane and the owner choose the surviving PR."
        )
    else:
        lines.append(
            f"Disposition: **legacy in-flight** (created `{row['created_at']}`"
            + (
                ", before the 2026-12-27T00:00:00Z effective date — grandfathered forward-only; "
                "land it under the protocol it was claimed under."
                if timing == "legacy_grandfathered"
                else "; enforced ADR 0043 lineage rules apply."
            )
            + ")"
        )
        if row.get("project_status") == "ambiguous":
            cands = ", ".join(row.get("project_candidates") or [])
            lines.append(
                f"Project is ambiguous across {cands} (legacy `Closes` lines): no project label "
                "was guessed; the owning lane should confirm the project."
            )
        elif project:
            lines.append(
                f"Project `{project}` (tranche `{tranche}`); no A3 work package matches "
                f"(`{row.get('work_package_reason') or 'no_work_package_signal'}`) — no "
                "`wp:<uuid>` label or `WP` title was invented."
            )
        else:
            lines.append("No project signal resolves; no project label was added.")
        gap = row.get("branch_convention_gap")
        lines.append(
            f"Branch: `{row['head_ref']}`"
            + (f" — convention gap: {gap}." if gap else ".")
            + " A branch cannot be renamed on GitHub; do not force-push or open a second PR for "
            "this unit — push follow-up commits to this branch."
        )
    added = row["proposed"]["add_labels"]
    if added:
        lines.append("Labels added: " + ", ".join(f"`{label}`" for label in added) + ".")
    lines.append(
        "Going forward (ADR 0044): one PR per project — each package has an anchor issue labelled `work-package` "
        "+ `wp:<uuid>`, branch `wp/<project-key>-<wp8>-<slug>`; tasks are commits or sub-issues "
        "under the anchor and never own a PR. Report: "
        "`docs/evidence/lineage/in-flight-pr-rework-2026-12-27.json` (unit #3851)."
    )
    return "\n".join(lines) + "\n"


# --------------------------------------------------------------------------- overlaps


def compute_overlaps(branches: list[dict[str, Any]]) -> list[dict[str, Any]]:
    """Dangerous overlaps between active branches (open PR branches included)."""
    nodes = [b for b in branches if isinstance(b, dict) and b.get("name")]
    overlaps: list[dict[str, Any]] = []

    def node_label(branch: dict[str, Any]) -> str:
        if branch.get("open_pr"):
            return f"PR#{branch['open_pr']}"
        return str(branch["name"])

    for i, a in enumerate(nodes):
        for b in nodes[i + 1 :]:
            if a["name"] == b["name"]:
                continue
            files_a = set(a.get("files") or [])
            files_b = set(b.get("files") or [])
            shared = sorted(files_a & files_b)
            mig_a = {
                m.group("version"): m.group(0)
                for m in (MIGRATION_RE.match(f) for f in files_a)
                if m
            }
            mig_b = {
                m.group("version"): m.group(0)
                for m in (MIGRATION_RE.match(f) for f in files_b)
                if m
            }
            collisions = []
            for version in sorted(set(mig_a) & set(mig_b)):
                fa, fb = mig_a[version], mig_b[version]
                collisions.append(
                    {"version": version, "a": fa, "b": fb, "same_file": fa == fb}
                )
            key_shared = [f for f in shared if f in KEY_OVERLAP_PATHS]
            dangerous = bool(collisions) or len(shared) >= 2 or bool(key_shared)
            if dangerous:
                kind = (
                    "file_overlap+migration_collision"
                    if collisions and (len(shared) >= 2 or key_shared)
                    else ("migration_collision" if collisions else "file_overlap")
                )
                overlaps.append(
                    {
                        "kind": kind,
                        "a": node_label(a),
                        "b": node_label(b),
                        "a_branch": a["name"],
                        "b_branch": b["name"],
                        "shared_files": shared,
                        "shared_count": len(shared),
                        "key_files": key_shared,
                        "migration_collisions": collisions,
                    }
                )
    for b in nodes:
        for ancestor_name in b.get("ancestors") or []:
            anc = next((x for x in nodes if x["name"] == ancestor_name), None)
            if anc is None:
                continue
            overlaps.append(
                {
                    "kind": "superseded_by_ancestor",
                    "a": node_label(anc),
                    "b": node_label(b),
                    "a_branch": anc["name"],
                    "b_branch": b["name"],
                    "shared_files": [],
                    "shared_count": 0,
                    "key_files": [],
                    "migration_collisions": [],
                    "detail": f"{anc['name']} is an ancestor of {b['name']}",
                }
            )
    overlaps.sort(key=lambda o: (o["kind"], o["a_branch"], o["b_branch"]))
    return overlaps


# --------------------------------------------------------------------------- report build


def build_report(
    snapshot: dict[str, Any],
    plan: dict[str, Any],
    *,
    plan_path: str,
    plan_sha256: str,
    repo: str,
    main_sha: str,
    as_of: str,
    effective_since: str,
) -> dict[str, Any]:
    """Pure resolution + disposition + report assembly over a recorded snapshot."""
    index = build_plan_index(plan)
    issues_by_number: dict[int, dict[str, Any]] = {}
    for issue in snapshot.get("issues") or []:
        if isinstance(issue, dict) and _int(issue.get("number")) is not None:
            issues_by_number[int(issue["number"])] = issue
    effective_dt = _parse_utc(effective_since) or datetime(2026, 12, 27, tzinfo=timezone.utc)

    prs_raw = sorted(
        (p for p in snapshot.get("open_prs") or [] if isinstance(p, dict)),
        key=lambda p: _int(p.get("number")) or 0,
    )
    rows: list[dict[str, Any]] = []
    for pr in prs_raw:
        number = _int(pr.get("number"))
        branch = parse_branch(str(pr.get("head_ref") or ""))
        project_res = _resolve_project(pr, issues_by_number, index, branch)
        project = project_res["project"] if project_res["status"] == "matched" else None
        tranche = index["projects"][project]["tranche"] if project else None
        wp_res = _resolve_work_package(pr, project, issues_by_number, index, branch)
        wp_id = wp_res["work_package"] if wp_res["status"] == "matched" else None
        created_dt = _parse_utc(pr.get("created_at"))
        timing = (
            "legacy_grandfathered"
            if created_dt is not None and created_dt < effective_dt
            else "enforced"
        )
        closing = sorted(
            {int(n) for n in (pr.get("closing_issues") or []) if _int(n) is not None}
        )
        closing_states = {
            str(n): str((issues_by_number.get(n) or {}).get("state") or "UNKNOWN")
            for n in closing
        }
        flags: list[str] = []
        if str(pr.get("mergeable") or "").upper() == "CONFLICTING" or str(
            pr.get("merge_state_status") or ""
        ).upper() == "DIRTY":
            flags.append("merge_conflict")
        for n in closing:
            issue = issues_by_number.get(n) or {}
            if "status:needs-human" in _labels(issue):
                flags.append("closing_issue_needs_human")
            if str(issue.get("state") or "").upper() == "CLOSED":
                flags.append("closed_closing_issues_present")
        rows.append(
            {
                "number": number,
                "url": pr.get("url") or "",
                "title_before": pr.get("title") or "",
                "labels_before": _labels(pr),
                "head_ref": pr.get("head_ref") or "",
                "created_at": pr.get("created_at") or "",
                "state": pr.get("state") or "OPEN",
                "mergeable": pr.get("mergeable") or "UNKNOWN",
                "merge_state_status": pr.get("merge_state_status") or "UNKNOWN",
                "has_rework_comment": bool(pr.get("has_rework_comment")),
                "closing_issues": closing,
                "closing_issue_states": closing_states,
                "project": project,
                "project_status": project_res["status"],
                "project_signal": project_res.get("signal"),
                "project_signals": project_res.get("signals", []),
                "project_candidates": project_res.get("candidates", []),
                "project_reason": project_res.get("reason"),
                "tranche": tranche,
                "work_package": wp_id,
                "work_package_status": wp_res["status"],
                "work_package_signal": wp_res.get("signal"),
                "work_package_candidates": wp_res.get("candidates", []),
                "work_package_reason": wp_res.get("reason"),
                "timing": timing,
                "branch": branch,
                "branch_convention_gap": _branch_gap(branch, wp_id),
                "title_convention_gap": None,
                "duplicate_of": [],
                "duplicate_reason": None,
                "stale_flags": sorted(set(flags)),
                "disposition": "",
                "disposition_reason": "",
                "proposed": {},
                "applied": {
                    "title": None,
                    "labels_added": [],
                    "comment_posted": False,
                    "no_op": False,
                    "at": None,
                },
                "overlaps_with": [],
                "owner_confirmation_required": None,
            }
        )

    by_number = {row["number"]: row for row in rows if row["number"] is not None}
    wp_groups: dict[str, list[int]] = {}
    for row in rows:
        if row["work_package_status"] == "matched" and row["work_package"]:
            wp_groups.setdefault(row["work_package"], []).append(row["number"])
    for _, numbers in wp_groups.items():
        if len(numbers) < 2:
            continue
        for number in numbers:
            row = by_number[number]
            row["duplicate_of"] = sorted(n for n in numbers if n != number)
            row["duplicate_reason"] = "same_work_package"
    issue_groups: dict[int, list[int]] = {}
    for row in rows:
        for n in row["closing_issues"]:
            if row["number"] not in issue_groups.setdefault(n, []):
                issue_groups[n].append(row["number"])
    for issue_number, numbers in issue_groups.items():
        if len(numbers) < 2:
            continue
        for number in numbers:
            row = by_number[number]
            others = sorted(n for n in numbers if n != number)
            if not row["duplicate_of"]:
                row["duplicate_of"] = others
                row["duplicate_reason"] = f"same_closing_issue:{issue_number}"

    for row in rows:
        branch_raw = row["head_ref"]
        is_automation = branch_raw.startswith("automation/") or (
            not row["closing_issues"]
            and row["project_status"] == "unmatched"
            and row["work_package_status"] != "matched"
        )
        if is_automation:
            row["disposition"] = "automation_exempt"
            row["disposition_reason"] = "automation branch / no linked unit issue"
        elif row["duplicate_of"]:
            if row["duplicate_reason"] == "same_work_package":
                row["disposition"] = "duplicate_work_package_pr"
                row["disposition_reason"] = (
                    "another open PR names work package " + str(row["work_package"])
                )
            else:
                row["disposition"] = "duplicate_closing_issue"
                row["disposition_reason"] = "another open PR closes the same issue"
        elif row["work_package_status"] == "matched" and row["project_status"] == "matched":
            row["disposition"] = "single_wp_pr"
            row["disposition_reason"] = "the unique open PR for the matched A3 work package"
        else:
            row["disposition"] = "legacy_in_flight"
            row["disposition_reason"] = (
                "legacy/out-of-sequence open PR; no A3 work package match "
                f"({row['work_package_reason'] or 'no_work_package_signal'})"
            )
        row["title_convention_gap"] = (
            None
            if row["disposition"] == "automation_exempt"
            else (
                None
                if row["work_package_status"] == "matched"
                else "title is not the readable work-package title convention"
            )
        )
        row["proposed"] = propose_edits(row, index["titles"])
        reasons: list[str] = []
        if "merge_conflict" in row["stale_flags"]:
            reasons.append(
                "PR is conflicting with main — refresh or close requires owner confirmation"
            )
        if "closing_issue_needs_human" in row["stale_flags"]:
            needs = [
                str(n)
                for n in row["closing_issues"]
                if "status:needs-human" in _labels(issues_by_number.get(n) or {})
            ]
            reasons.append(
                "closing issue status:needs-human: " + ", ".join("#" + n for n in needs)
            )
        if row["project_status"] == "ambiguous":
            reasons.append(
                "closing-issue projects disagree (" + ", ".join(row["project_candidates"]) + ")"
            )
        if row["disposition"] in ("duplicate_work_package_pr", "duplicate_closing_issue"):
            reasons.append("duplicate of " + ", ".join(f"#{n}" for n in row["duplicate_of"]))
        row["owner_confirmation_required"] = "; ".join(reasons) if reasons else None

    branches = [b for b in snapshot.get("branches") or [] if isinstance(b, dict)]
    overlaps = compute_overlaps(branches)
    label_to_number = {f"PR#{row['number']}": row["number"] for row in rows}
    for overlap in overlaps:
        for side in ("a", "b"):
            other = "b" if side == "a" else "a"
            node = overlap[side]
            if node in label_to_number:
                partner = overlap[other]
                row = by_number[label_to_number[node]]
                entry = f"{partner}:{overlap['kind']}"
                if entry not in row["overlaps_with"]:
                    row["overlaps_with"].append(entry)
    for row in rows:
        row["overlaps_with"] = sorted(row["overlaps_with"])
        if any(
            ":file_overlap" in e or ":migration_collision" in e for e in row["overlaps_with"]
        ):
            note = "overlaps another active branch on >=2 files or a migration collision"
            row["owner_confirmation_required"] = (
                f"{row['owner_confirmation_required']}; {note}"
                if row["owner_confirmation_required"]
                else note
            )

    matched_wps = sorted(
        {row["work_package"] for row in rows if row["work_package_status"] == "matched"}
    )
    report = {
        "schema": SCHEMA,
        "as_of": as_of,
        "repo": repo,
        "main_sha": main_sha,
        "effective_since": effective_since,
        "plan": {
            "path": plan_path,
            "sha256": plan_sha256,
            "projects": len(index["projects"]),
            "work_packages": index["work_packages_total"],
        },
        "inputs": {"snapshot": snapshot},
        "open_prs": rows,
        "overlaps": overlaps,
        "summary": _build_summary(rows, overlaps, index["work_packages_total"]),
        "notes": [
            "A PR is never closed, merged, force-pushed or branch-renamed by this rework.",
            "A wp:<uuid> or readable work-package title is never invented without an A3 work-package match.",
            (
                f"{len(matched_wps)} of {index['work_packages_total']} A3 work packages are "
                "matched by the live open PRs."
                if matched_wps
                else f"The live open PRs match none of the {index['work_packages_total']} "
                "A3 work packages."
            ),
        ],
    }
    return report


def _build_summary(
    rows: list[dict[str, Any]], overlaps: list[dict[str, Any]], work_packages_total: int
) -> dict[str, Any]:
    applied_run = any((row.get("applied") or {}).get("at") for row in rows)
    dispositions: dict[str, list[int]] = {name: [] for name in DISPOSITIONS}
    for row in rows:
        dispositions[row["disposition"]].append(row["number"])
    if applied_run:
        retitled = [
            {"pr": row["number"], "from": row["title_before"], "to": row["applied"]["title"]}
            for row in rows
            if row["applied"].get("title")
        ]
        labelled = {
            str(row["number"]): row["applied"]["labels_added"]
            for row in rows
            if row["applied"].get("labels_added")
        }
        comments = [row["number"] for row in rows if row["applied"].get("comment_posted")]
    else:
        retitled = [
            {"pr": row["number"], "from": row["title_before"], "to": row["proposed"]["title"]}
            for row in rows
            if row["proposed"].get("title")
        ]
        labelled = {
            str(row["number"]): row["proposed"]["add_labels"]
            for row in rows
            if row["proposed"].get("add_labels")
        }
        comments = [row["number"] for row in rows if row["proposed"].get("comment")]
    matched_wps = sorted(
        {row["work_package"] for row in rows if row["work_package_status"] == "matched"}
    )
    owner = [
        {"pr": row["number"], "reason": row["owner_confirmation_required"]}
        for row in rows
        if row["owner_confirmation_required"]
    ]
    return {
        "edits_applied": applied_run,
        "open_prs": len(rows),
        "dispositions": dispositions,
        "single_wp_prs": dispositions["single_wp_pr"],
        "duplicates": dispositions["duplicate_work_package_pr"]
        + dispositions["duplicate_closing_issue"],
        "legacy": dispositions["legacy_in_flight"],
        "automation_exempt": dispositions["automation_exempt"],
        "ambiguous_project": [
            row["number"] for row in rows if row["project_status"] == "ambiguous"
        ],
        "stale_or_conflicting": {
            str(row["number"]): row["stale_flags"] for row in rows if row["stale_flags"]
        },
        "open_prs_with_project": [row["number"] for row in rows if row["project"]],
        "open_prs_without_project": [row["number"] for row in rows if not row["project"]],
        "retitled": retitled,
        "labelled": labelled,
        "comments_posted": comments,
        "branch_convention_gaps": {
            str(row["number"]): row["branch_convention_gap"]
            for row in rows
            if row["branch_convention_gap"]
        },
        "a3_work_packages_total": work_packages_total,
        "a3_work_packages_matched_by_open_prs": len(matched_wps),
        "open_prs_matched_to_work_package": sum(
            1 for row in rows if row["work_package_status"] == "matched"
        ),
        "matched_work_packages": matched_wps,
        "overlaps": {
            "total": len(overlaps),
            "file_overlaps": [o for o in overlaps if "file_overlap" in o["kind"]],
            "migration_collisions": [o for o in overlaps if "migration_collision" in o["kind"]],
            "superseded_by_ancestor": [
                o for o in overlaps if o["kind"] == "superseded_by_ancestor"
            ],
        },
        "owner_confirmation_required": owner,
    }


# --------------------------------------------------------------------------- report check


def validate_report(
    committed: dict[str, Any],
    plan: dict[str, Any],
    *,
    plan_path: str,
    plan_sha: str,
) -> list[str]:
    """Re-derive the report from its recorded snapshot and refuse any disagreement."""
    gaps: list[str] = []
    if not isinstance(committed, dict) or committed.get("schema") != SCHEMA:
        return [f"schema is not {SCHEMA}"]
    recorded_plan = committed.get("plan") or {}
    if recorded_plan.get("sha256") and recorded_plan.get("sha256") != plan_sha:
        gaps.append(
            f"plan digest {recorded_plan.get('sha256')} does not match {plan_path} ({plan_sha})"
        )
    snapshot = (committed.get("inputs") or {}).get("snapshot")
    if not isinstance(snapshot, dict):
        return gaps + ["inputs.snapshot is missing"]
    try:
        recomputed = build_report(
            snapshot,
            plan,
            plan_path=str(recorded_plan.get("path") or plan_path),
            plan_sha256=str(recorded_plan.get("sha256") or plan_sha),
            repo=str(committed.get("repo") or DEFAULT_REPO),
            main_sha=str(committed.get("main_sha") or ""),
            as_of=str(committed.get("as_of") or ""),
            effective_since=str(committed.get("effective_since") or EFFECTIVE_SINCE_TS),
        )
    except (ValueError, TypeError, KeyError) as error:
        return gaps + [f"snapshot cannot be re-resolved: {error}"]
    rows = committed.get("open_prs") or []
    recomputed_rows = recomputed["open_prs"]
    if len(rows) != len(recomputed_rows):
        gaps.append(f"open_prs has {len(rows)} rows, snapshot resolves {len(recomputed_rows)}")
    recomputed_by_num = {row["number"]: row for row in recomputed_rows}
    compare_keys = (
        "disposition",
        "disposition_reason",
        "project",
        "project_status",
        "project_candidates",
        "tranche",
        "work_package",
        "work_package_status",
        "work_package_reason",
        "timing",
        "branch_convention_gap",
        "duplicate_of",
        "duplicate_reason",
        "stale_flags",
        "proposed",
        "closing_issues",
        "closing_issue_states",
        "labels_before",
        "title_before",
        "head_ref",
        "created_at",
    )
    for row in rows:
        number = row.get("number")
        other = recomputed_by_num.get(number)
        if other is None:
            gaps.append(f"PR #{number} is not in the snapshot")
            continue
        for key in compare_keys:
            if row.get(key) != other.get(key):
                gaps.append(
                    f"PR #{number} {key} is {row.get(key)!r}, snapshot resolves {other.get(key)!r}"
                )
        if row.get("disposition") not in DISPOSITIONS:
            gaps.append(f"PR #{number} has unknown disposition {row.get('disposition')!r}")
        applied = row.get("applied")
        if not isinstance(applied, dict):
            gaps.append(f"PR #{number} has no applied record")
            continue
        for label in applied.get("labels_added") or []:
            if label not in (row.get("proposed") or {}).get("add_labels", []):
                gaps.append(f"PR #{number} applied label {label!r} was not proposed")
        if applied.get("title") and applied.get("title") != (row.get("proposed") or {}).get(
            "title"
        ):
            gaps.append(f"PR #{number} applied title differs from the proposed title")
    # Overlaps must match the snapshot's branch pairs.
    if committed.get("overlaps") != recomputed["overlaps"]:
        gaps.append("overlaps do not match the snapshot's branch pairs")
    # Summary is re-derived from the committed rows (with their applied edits).
    expected_summary = _build_summary(
        rows,
        committed.get("overlaps") or [],
        int((committed.get("plan") or {}).get("work_packages") or 0),
    )
    summary = committed.get("summary") or {}
    for key in expected_summary:
        if summary.get(key) != expected_summary.get(key):
            gaps.append(
                f"summary.{key} is {summary.get(key)!r}, rows resolve {expected_summary.get(key)!r}"
            )
    return gaps


# --------------------------------------------------------------------------- IO: live collect


def _run(argv: list[str], *, input_text: str | None = None) -> str:
    proc = subprocess.run(argv, capture_output=True, text=True, input=input_text)
    if proc.returncode != 0:
        raise RuntimeError(f"{' '.join(argv[:4])} failed: {proc.stderr.strip()[:400]}")
    return proc.stdout


def _gh_json(args: list[str]) -> Any:
    return json.loads(_run(["gh", *args]) or "[]")


def _git(args: list[str]) -> str:
    try:
        proc = subprocess.run(["git", *args], capture_output=True, text=True)
        return proc.stdout if proc.returncode == 0 else ""
    except OSError:
        return ""


def _git_exit(args: list[str]) -> int:
    try:
        return subprocess.run(["git", *args], capture_output=True).returncode
    except OSError:
        return 1


def collect_live(
    repo: str,
    *,
    active_since: datetime,
    as_of: datetime,
    fetch: bool = True,
) -> dict[str, Any]:
    if fetch:
        _git(["fetch", "--prune", "--quiet", "origin"])
    main_sha = _git(["rev-parse", "origin/main"]).strip()
    prs_raw = _gh_json(
        [
            "pr",
            "list",
            "--repo",
            repo,
            "--state",
            "open",
            "--limit",
            "500",
            "--json",
            "number,title,headRefName,createdAt,updatedAt,labels,closingIssuesReferences,"
            "mergeable,mergeStateStatus,isDraft,state,url,body",
        ]
    )
    open_prs: list[dict[str, Any]] = []
    closing_numbers: set[int] = set()
    for pr in prs_raw or []:
        closing = {
            int(ref["number"])
            for ref in (pr.get("closingIssuesReferences") or [])
            if isinstance(ref, dict) and _int(ref.get("number")) is not None
        }
        closing |= {int(n) for n in CLOSES_RE.findall(str(pr.get("body") or ""))}
        closing_numbers |= closing
        comments = _gh_json(
            ["pr", "view", str(pr["number"]), "--repo", repo, "--json", "comments"]
        )
        has_marker = any(
            COMMENT_MARKER in str(item.get("body") or "")
            for item in (comments.get("comments") or [])
        )
        open_prs.append(
            {
                "number": int(pr["number"]),
                "title": pr.get("title") or "",
                "head_ref": pr.get("headRefName") or "",
                "url": pr.get("url") or "",
                "created_at": pr.get("createdAt") or "",
                "updated_at": pr.get("updatedAt") or "",
                "state": str(pr.get("state") or "OPEN").upper(),
                "mergeable": pr.get("mergeable") or "UNKNOWN",
                "merge_state_status": pr.get("mergeStateStatus") or "UNKNOWN",
                "is_draft": bool(pr.get("isDraft")),
                "labels": [l.get("name") for l in (pr.get("labels") or []) if l.get("name")],
                "closing_issues": sorted(closing),
                "has_rework_comment": has_marker,
            }
        )
    issues: list[dict[str, Any]] = []
    for number in sorted(closing_numbers):
        try:
            raw = _gh_json(
                [
                    "issue",
                    "view",
                    str(number),
                    "--repo",
                    repo,
                    "--json",
                    "number,title,state,labels",
                ]
            )
        except RuntimeError:
            raw = {"number": number, "title": "", "state": "UNKNOWN", "labels": []}
        issues.append(
            {
                "number": int(number),
                "title": raw.get("title") or "",
                "state": str(raw.get("state") or "UNKNOWN").upper(),
                "labels": [l.get("name") for l in (raw.get("labels") or []) if l.get("name")],
            }
        )
    open_by_branch = {pr["head_ref"]: pr["number"] for pr in open_prs}
    refs: list[tuple[str, str]] = []
    for line in _run(["git", "ls-remote", "--heads", "origin"]).splitlines():
        parts = line.split()
        if len(parts) != 2:
            continue
        sha, ref = parts[0], parts[1].replace("refs/heads/", "")
        if ref == "main" or ref.startswith(("rescue/", "gh-readonly-queue/")):
            continue
        refs.append((ref, sha))
    branches: list[dict[str, Any]] = []
    for name, sha in sorted(refs):
        if _git_exit(["cat-file", "-e", f"{sha}^{{commit}}"]) != 0:
            _git(["fetch", "--quiet", "origin", name])
        last_commit = _git(["log", "-1", "--format=%cI", sha]).strip()
        if not last_commit:
            continue
        parsed = _parse_utc(last_commit)
        if parsed is None or parsed < active_since:
            continue
        merge_base = _git(["merge-base", sha, "origin/main"]).strip()
        if not merge_base:
            continue
        files = sorted(
            f for f in _git(["diff", "--name-only", merge_base, sha]).splitlines() if f.strip()
        )
        branches.append(
            {
                "name": name,
                "sha": sha,
                "last_commit": last_commit,
                "open_pr": open_by_branch.get(name),
                "files": files,
                "migration_files": [f for f in files if MIGRATION_RE.match(f)],
                "ancestors": [],
            }
        )
    for a in branches:
        for b in branches:
            if a["name"] == b["name"]:
                continue
            if (
                _git_exit(["merge-base", "--is-ancestor", a["sha"], b["sha"]]) == 0
                and a["name"] not in b["ancestors"]
            ):
                b["ancestors"].append(a["name"])
    files_by_branch = {b["name"]: b["files"] for b in branches}
    for pr in open_prs:
        files = files_by_branch.get(pr["head_ref"]) or []
        pr["files"] = files
        pr["migration_files"] = [f for f in files if MIGRATION_RE.match(f)]
    return {
        "repo": repo,
        "main_sha": main_sha,
        "effective_since": EFFECTIVE_SINCE_TS,
        "as_of": as_of.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "active_since": active_since.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "open_prs": open_prs,
        "issues": issues,
        "branches": branches,
    }


# --------------------------------------------------------------------------- IO: apply edits


def _apply_argv(row: dict[str, Any], repo: str) -> list[list[str]]:
    """The exact gh calls for one PR row, given its current snapshotted state."""
    number = row["number"]
    current_labels = set(row["labels_before"])
    desired_labels = [l for l in row["proposed"]["add_labels"] if l not in current_labels]
    desired_title = row["proposed"]["title"]
    if desired_title == row["title_before"]:
        desired_title = None
    need_comment = bool(row["proposed"]["comment"]) and not row.get("has_rework_comment")
    calls: list[list[str]] = []
    if desired_labels or desired_title:
        argv = ["gh", "pr", "edit", str(number), "--repo", repo]
        if desired_title:
            argv += ["--title", desired_title]
        if desired_labels:
            argv += ["--add-label", ",".join(desired_labels)]
        calls.append(argv)
    if need_comment:
        calls.append(
            ["gh", "pr", "comment", str(number), "--repo", repo, "--body", _comment_text(row)]
        )
    return calls


def apply_edits(
    report: dict[str, Any],
    *,
    repo: str,
    runner: Callable[[list[str]], str] | None = None,
) -> dict[str, Any]:
    """Apply only labels, titles and marker comments; never close/merge/edit bodies/branches."""
    run = runner or (lambda argv: _run(argv))
    as_of = report.get("as_of") or ""
    for row in report["open_prs"]:
        calls = _apply_argv(row, repo)
        title_applied: str | None = None
        labels_applied: list[str] = []
        comment_posted = False
        for argv in calls:
            run(argv)
            if argv[:3] == ["gh", "pr", "edit"]:
                if "--title" in argv:
                    title_applied = str(row["proposed"]["title"])
                if "--add-label" in argv:
                    labels_applied = [
                        l
                        for l in row["proposed"]["add_labels"]
                        if l not in set(row["labels_before"])
                    ]
            elif argv[:3] == ["gh", "pr", "comment"]:
                comment_posted = True
        row["applied"] = {
            "title": title_applied,
            "labels_added": labels_applied,
            "comment_posted": comment_posted,
            "no_op": not (title_applied or labels_applied or comment_posted),
            "at": as_of,
        }
    work_packages_total = int((report.get("plan") or {}).get("work_packages") or 0)
    report["summary"] = _build_summary(
        report["open_prs"], report.get("overlaps") or [], work_packages_total
    )
    return report


# --------------------------------------------------------------------------- CLI / output


def _summary_lines(report: dict[str, Any]) -> list[str]:
    s = report["summary"]
    return [
        f"in_flight_pr_rework: {s['open_prs']} open PR(s); dispositions {s['dispositions']}",
        f"  A3 work packages: {s['a3_work_packages_total']}; matched by open PRs: "
        f"{s['a3_work_packages_matched_by_open_prs']}",
        f"  projects: with={s['open_prs_with_project']} without={s['open_prs_without_project']} "
        f"ambiguous={s['ambiguous_project']}",
        f"  stale_or_conflicting: {s['stale_or_conflicting']}",
        f"  edits_applied={s['edits_applied']} retitled={len(s['retitled'])} "
        f"labelled={len(s['labelled'])} comments={len(s['comments_posted'])}",
        f"  branch convention gaps: {len(s['branch_convention_gaps'])}",
        f"  overlaps: total={s['overlaps']['total']} "
        f"file={len(s['overlaps']['file_overlaps'])} "
        f"migration={len(s['overlaps']['migration_collisions'])} "
        f"ancestor={len(s['overlaps']['superseded_by_ancestor'])}",
        f"  owner confirmation required: {len(s['owner_confirmation_required'])}",
    ]


def _read_snapshot(args: argparse.Namespace) -> dict[str, Any]:
    if args.gh_live:
        as_of = _parse_utc(args.as_of) if args.as_of else datetime.now(timezone.utc)
        assert as_of is not None
        active_since = (
            _parse_utc(args.active_since)
            if args.active_since
            else (as_of - timedelta(hours=24))
        )
        assert active_since is not None
        return collect_live(args.repo, active_since=active_since, as_of=as_of)
    if not args.prs:
        raise ValueError("--prs FILE is required unless --gh-live or --report-check is used")
    return {
        "repo": args.repo,
        "main_sha": args.main_sha or "",
        "effective_since": args.effective_since or EFFECTIVE_SINCE_TS,
        "as_of": args.as_of or datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "active_since": args.active_since or "",
        "open_prs": _load_json(args.prs),
        "issues": _load_json(args.issues) if args.issues else [],
        "branches": _load_json(args.branches) if args.branches else [],
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Rework in-flight PRs to the ADR 0043 work-package PR lineage"
    )
    parser.add_argument("--plan", default=DEFAULT_PLAN, help="A3 remediation plan JSON")
    parser.add_argument("--repo", default=DEFAULT_REPO, help="GitHub owner/name")
    parser.add_argument("--gh-live", action="store_true", help="enumerate live PRs/branches")
    parser.add_argument("--prs", help="fixture JSON array of open PR objects")
    parser.add_argument("--issues", help="fixture JSON array of issue objects")
    parser.add_argument("--branches", help="fixture JSON array of branch objects")
    parser.add_argument("--main-sha", help="baseline main sha (snapshot mode)")
    parser.add_argument("--effective-since", default=EFFECTIVE_SINCE_TS)
    parser.add_argument("--active-since", help="ISO UTC window start for active branches")
    parser.add_argument("--as-of", help="ISO UTC as-of timestamp")
    parser.add_argument("--report", help="write the JSON report to this path")
    parser.add_argument("--apply", action="store_true", help="apply the safe edits via gh")
    parser.add_argument("--report-check", help="validate a committed report against its snapshot")
    parser.add_argument("--json", action="store_true", help="print the report JSON")
    parser.add_argument("--summary", action="store_true", help="print the human summary (default)")
    args = parser.parse_args(argv)

    if args.apply and args.report_check:
        print(
            "in_flight_pr_rework: --apply cannot be combined with --report-check",
            file=sys.stderr,
        )
        return 2
    try:
        plan = _load_json(args.plan)
    except (OSError, json.JSONDecodeError) as error:
        print(f"in_flight_pr_rework: {error}", file=sys.stderr)
        return 2
    plan_sha = sha256_file(args.plan)

    if args.report_check:
        try:
            committed = _load_json(args.report_check)
        except (OSError, json.JSONDecodeError) as error:
            print(f"in_flight_pr_rework: {error}", file=sys.stderr)
            return 2
        gaps = validate_report(committed, plan, plan_path=args.plan, plan_sha=plan_sha)
        if args.json:
            print(json.dumps({"ready": not gaps, "gaps": gaps}, indent=2, sort_keys=True))
        elif gaps:
            print(f"in_flight_pr_rework: report check FAILED ({len(gaps)} gap(s))")
            for gap in gaps:
                print(f"  - {gap}")
        else:
            print(f"in_flight_pr_rework: report matches ({args.report_check})")
        return 0 if not gaps else 1

    try:
        snapshot = _read_snapshot(args)
        report = build_report(
            snapshot,
            plan,
            plan_path=args.plan,
            plan_sha256=plan_sha,
            repo=args.repo,
            main_sha=snapshot.get("main_sha") or "",
            as_of=snapshot.get("as_of") or "",
            effective_since=snapshot.get("effective_since") or EFFECTIVE_SINCE_TS,
        )
    except (OSError, ValueError, json.JSONDecodeError, RuntimeError) as error:
        print(f"in_flight_pr_rework: {error}", file=sys.stderr)
        return 2

    if args.apply:
        try:
            report = apply_edits(report, repo=args.repo)
        except RuntimeError as error:
            print(f"in_flight_pr_rework: apply refused: {error}", file=sys.stderr)
            return 1
    if args.report:
        Path(args.report).parent.mkdir(parents=True, exist_ok=True)
        Path(args.report).write_text(
            json.dumps(report, indent=2, sort_keys=True) + "\n", encoding="utf-8"
        )
    if args.json:
        print(json.dumps(report, indent=2, sort_keys=True))
    else:
        for line in _summary_lines(report):
            print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
