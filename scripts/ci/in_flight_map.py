#!/usr/bin/env python3
"""In-flight work lineage map (ADR 0043) — deterministic inventory, resolution, dispositions, gaps.

WHY THIS FILE EXISTS
--------------------
ADR 0043 (`docs/decisions/0043-work-package-pr-lineage.md`) adopts the delivery lineage
programme -> tranche -> project (GitHub Project) -> work package (anchor issue + one PR) ->
task (issue/commit), effective `2026-12-27T00:00:00Z`. Before the adoption wave can execute the
migration (anchor issues, issue rework, backfill, CI budget), the owner needs ONE measured
inventory of what is actually in flight: the open PRs, the open claimed and recently created
unit issues, the remote branches pushed in the last 48 h, the active local worktrees/lanes and
the A3 plan's 294 work packages — each resolved onto project, tranche and work package, with a
disposition, its compliance verdict and its gaps, plus the explicit lists the follow-up units
execute against:

    (a) reterm_as_wp_pr            open programme PRs that should become work-package PRs
    (b) need_anchor_or_rework      open issues needing an anchor or rework
    (c) duplicate_wp_or_lane       branches/PRs duplicating the same WP or lane
    (d) stale_superseded_lanes     stale/superseded branches, local-only lanes and stale claims
    (e) unmatched_needs_owner      items whose project/WP is unmatched or owner-blocked

This unit is REPORT-ONLY: it never mutates a GitHub object, never writes a label, title, body,
comment, issue or PR. `--collect` reads GitHub (`gh pr list`, `gh issue list`, read-only GraphQL
queries) and the local git mirror (`for-each-ref`, `rev-parse`, `rev-list`, `merge-base`,
`worktree list`) and writes a committed snapshot; every mutating gh/git argv is refused by
`argv_is_read_only` before a subprocess runs. Run `git fetch origin --prune` first so the local
mirror is current.

THE RULES (pure, deterministic; never invent a link or an id)
-------------------------------------------------------------
Plan inputs: `docs/plans/architecture/a3-remediation-plan.json` — 80 projects, 14 tranches, 294
`work_package` nodes (id, project_key, title, outputs, topic), 203 typed project `needs` edges,
3,155 WBS `needs` edges and 27 `pending-owner` decisions (blocks.projects / blocks.skeleton).

Work-package anchors (snapshot `work_package_anchors`, collected with
`gh issue list --state all --label work-package`): an anchor issue is attached to the A3 work
package its `wp:<uuid>` label names (`a3_work_packages[].anchor_issue`). An anchor is compliant
when it carries the `work-package` label, exactly one valid `wp:<uuid>` label, its project's key
label and milestone `T<tranche>`; anchor gaps are `anchor_missing_work_package_label`,
`anchor_missing_wp_label`, `anchor_multiple_wp_labels`, `anchor_missing_project_label`,
`anchor_missing_milestone`, `anchor_milestone_mismatch`, `anchor_duplicate_for_work_package`.
An anchor naming no A3 work package is reported in `anchor_issues_unlinked` and never
re-pointed. An item whose matched work package has an anchor issue does NOT carry the
`no_anchor_issue` gap (the 5 work packages without an anchor still do); each item row carries
`anchor_issue` (number or null).

Project for an item (item = PR, issue or branch):
- project-key labels (`<KEY>` or `project:<KEY>`) that name an A3 project; more than one known
  key resolves to the single non-`T<n>` key (`project_label_specific`), else ambiguous
  `multiple_project_labels`;
- else the title prefix `<KEY> —`/`<KEY>:` (`title_prefix`);
- else the `<KEY>:<output>` references whose output class the project declares
  (`wbs_output_ref`);
- else the projects of the linked issues (PR `Closes #N` / a branch's issue number)
  (`linked_issue_project`);
- signals that disagree are `project_signals_disagree` (ambiguous); none is
  `no_project_signal` (unmatched). Ambiguity is reported with candidates, never guessed.

Tranche: the A3 project's `meta.tranche`; the milestone `T<n>`, the `## Programme` Tranche row
and the A3 tranche are compared and a missing/mismatched milestone is a gap.

Work package for an item (within its resolved project):
- a `wp:<uuid>` label naming an A3 work package of the project (`wp_label`); an unknown uuid is
  `stale_wp_label` and is never re-pointed; one from another project is `foreign_wp_label`;
- a full A3 work-package UUID in the title/body (`wp_uuid`);
- a linked issue's work package (`linked_issue_work_package`);
- a `<KEY>:<output>` token naming a work package's output (`wp_output_ref:<output>`);
- a work-package topic phrase (title after the em dash, trailing `(RQ-xx)`/`(CON-xx)` stripped,
  >= 14 chars) in the item TITLE (`wp_topic_phrase`) — titles only: a body mention is often a
  scope note or open question (measured #2944, whose body quotes `video/render deferred`);
- one candidate matches; several are `multiple_work_packages` (ambiguous); none is unmatched
  with the reason (`stale_wp_label`/`invalid_wp_label`/`foreign_wp_label`/
  `no_work_package_signal`) and the project's work packages are listed as owner candidates.

Dispositions (one of five):
- `in_flight_wp_pr` — an open programme PR, or an open issue with an active lane (an open
  single-issue PR or a claimed issue with a non-stale branch). Under ADR 0043 these become (or
  are) the work-package PR.
- `task_issue` — an issue delivered by a batch PR that closes more than one issue, or an
  unclaimed/open queue issue with no active branch or PR (a task/queue issue, not its own PR).
- `superseded` — a branch whose linked issue is closed (by a merged PR or otherwise), a
  branch/lane with no open PR and no active issue past `stale_hours`, or a claimed issue with no
  branch and no PR (a stale claim).
- `non_programme` — automation/generated branches and PRs (`automation/*`, `dependabot/*`,
  `design-pack*`, `record-live`, registry-refresh PRs).
- `needs_owner` — project ambiguous/unmatched, a PR closing issues across more than one project
  (`multi_project_batch`), a lane with no linked issue, or a project/work package blocked by a
  pending A3 owner decision (`owner_decision_pending`).

Compliance: an item created before the effective date `2026-12-27T00:00:00Z` is `grandfathered`
(ADR 0043 §5: in-flight work merges under its claimed protocol) with its `gaps` reported as
target-model gaps; one created at/after the date with gaps is `non_compliant`; one with no gaps
is `compliant`. A PR created before the date is grandfathered; an issue uses `created_at`.

Gaps (stable codes): `no_anchor_issue`, `work_package_unassigned`, `no_wp_label`,
`legacy_branch_name`, `project_ambiguous`, `project_unmatched`, `missing_milestone`,
`milestone_mismatch`, `programme_tranche_mismatch`, `issue_not_ready`, `claimed_without_branch`,
`stale_claim_without_branch`, `owner_decision_pending`, `multi_project_batch`,
`pr_closes_already_closed_issue`, `pr_closes_issue_closed_by_merged_pr`, `branch_prefix_reused`,
`task_pr_forbidden`, `duplicate_work_package_pr`, `stale_branch_after_merge`,
`stale_lane_no_open_pr`, `branch_no_linked_issue`, `worktree_after_merge`.

CLI:
    in_flight_map.py --collect --plan PLAN [--repo OWNER/NAME] [--window-hours 48]
                     [--stale-hours 24] [--out-snapshot PATH]
    in_flight_map.py --plan PLAN --snapshot SNAP --out REPORT.json --md REPORT.md
    in_flight_map.py --plan PLAN --snapshot SNAP --check REPORT.json [--md REPORT.md]
    in_flight_map.py --print-collect-plan
Exit codes: 0 ok/check clean; 1 check mismatch; 2 unreadable input or usage error.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path
from typing import Any, Callable, Iterable

SCHEMA = "in-flight-lineage-map/v1"
SNAPSHOT_SCHEMA = "in-flight-snapshot/v1"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_SNAPSHOT = "docs/evidence/lineage/in-flight-snapshot-2026-12-27.json"
DEFAULT_REPORT = "docs/evidence/lineage/in-flight-map-2026-12-27.json"
DEFAULT_MD = "docs/evidence/lineage/in-flight-map-2026-12-27.md"
DEFAULT_REPO = "nonagenticai/conveyor"
EFFECTIVE_SINCE_TS = "2026-12-27T00:00:00Z"
EFFECTIVE_SINCE_DATE = "2026-12-27"
DISPOSITIONS = ("in_flight_wp_pr", "task_issue", "superseded", "non_programme", "needs_owner")
DEFAULT_WINDOW_HOURS = 48
DEFAULT_STALE_HOURS = 24
MIN_TOPIC_LEN = 14

UUID_RE = re.compile(
    r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}"
)
UUID_FULL_RE = re.compile(
    r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$"
)
OUTPUT_TOKEN_RE = re.compile(r"(?<![A-Za-z0-9_-])([A-Za-z][A-Za-z0-9-]{0,24}):([a-z][a-z0-9-]{1,40})")
CLOSES_RE = re.compile(r"(?i)\b(?:closes|fixes|resolves)\s*:?\s*#(\d+)\b")
WP_BRANCH_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
LEGACY_BRANCH_RE = re.compile(r"^issue/(?P<issue>\d+)-(?P<slug>.+)$")
SLICE_BRANCH_RE = re.compile(r"^slice/(?:spec-v2-wave2/)?(?P<issue>\d+)-")
TITLE_SEP_RE = re.compile(r"\s*(?:—|–|-|:)\s+")
TOPIC_TAIL_RE = re.compile(r"\s*\((?:RQ|CON)-[0-9A-Za-z-]+\s*\)\s*$")
MILESTONE_RE = re.compile(r"^T(\d+)$")
TRANCHE_ROW_RE = re.compile(r"^\s*\|\s*Tranche\s*\|\s*(.+?)\s*\|\s*$", re.IGNORECASE | re.MULTILINE)
TRANCHE_NUM_RE = re.compile(r"^`?(\d+)`?(?=$|[\s(\[,;:—–-])")

NON_PROGRAMME_BRANCH_PREFIXES = (
    "automation/",
    "dependabot/",
    "design-pack",
    "record-live",
)
NON_PROGRAMME_TITLE_RE = re.compile(r"^(?:registry:\s*refresh the published issue registry|chore\(deps\))", re.I)

# Read-only policy: the collector never mutates GitHub or a working tree.
READ_ONLY_GH_SUBCOMMANDS = {
    ("pr", "list"),
    ("pr", "view"),
    ("issue", "list"),
    ("issue", "view"),
    ("api", "graphql"),
    ("repo", "view"),
}
READ_ONLY_GIT_SUBCOMMANDS = {
    "for-each-ref",
    "rev-parse",
    "rev-list",
    "merge-base",
    "worktree",
    "log",
    "show-ref",
}
GIT_WRITE_SUBCOMMANDS = {
    "push",
    "commit",
    "add",
    "reset",
    "checkout",
    "switch",
    "branch",
    "tag",
    "fetch",
    "pull",
    "merge",
    "rebase",
    "cherry-pick",
    "stash",
    "clean",
    "rm",
    "mv",
    "update-ref",
    "gc",
}


# --------------------------------------------------------------------------- small helpers


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: str | Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def parse_ts(value: Any) -> dt.datetime | None:
    if not isinstance(value, str) or not value.strip():
        return None
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        stamp = dt.datetime.fromisoformat(text)
    except ValueError:
        return None
    if stamp.tzinfo is None:
        stamp = stamp.replace(tzinfo=dt.timezone.utc)
    return stamp.astimezone(dt.timezone.utc)


def iso_utc(stamp: dt.datetime | None) -> str | None:
    if stamp is None:
        return None
    return stamp.astimezone(dt.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


# Worktree paths are published evidence: a host home directory must never enter the report.
WORKTREE_MARKER = "/.worktrees/"
HOME_PATH_RE = re.compile(r"(?:/Users/[A-Za-z0-9._-]+|/home/[A-Za-z0-9._-]+)")
HOME_PREFIX_RE = re.compile(r"^(?:/Users/[^/]+|/home/[^/]+)(?=/|$)")


def _redact_home_paths(text: str) -> str:
    """Replace any absolute home-directory prefix in free text with `~`."""
    return HOME_PATH_RE.sub("~", text)


def _display_worktree_path(path: str, repo_root: str | None = None) -> str:
    """A host-independent worktree path for the report.

    A worktree under `<root>/.worktrees/<name>` becomes `.worktrees/<name>`; the repository
    root itself becomes `.`; any other path keeps its shape with a home-directory prefix
    replaced by `~`. The result never carries `/Users/<name>` or `/home/<name>`.
    """
    text = str(path or "")
    if not text:
        return text
    if WORKTREE_MARKER in text:
        return ".worktrees/" + text.split(WORKTREE_MARKER, 1)[1]
    if text.startswith(".worktrees/"):
        return text
    if repo_root:
        if text == repo_root:
            return "."
        if text.startswith(repo_root + "/"):
            return text[len(repo_root) + 1 :]
    return HOME_PREFIX_RE.sub("~", text)


def _worktree_repo_root(paths: Iterable[str]) -> str | None:
    """The shared repository root inferred from the snapshot's own worktree paths."""
    roots = {
        text.split(WORKTREE_MARKER, 1)[0]
        for text in paths
        if isinstance(text, str) and WORKTREE_MARKER in text
    }
    return next(iter(roots)) if len(roots) == 1 else None


def _normalise_snapshot_worktrees(
    worktrees: list[dict[str, Any]], branches: list[dict[str, Any]]
) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    """Rewrite snapshot worktree paths to their repo-relative display form.

    The snapshot is evidence captured on one host; its absolute worktree paths (and the
    branch `worktree` fields copied from them) must not leak the capturing home directory
    into the committed report. The root is derived from the snapshot itself, so the result is
    identical on any checkout.
    """
    paths = [str(w.get("path") or "") for w in worktrees]
    paths += [str(b.get("worktree") or "") for b in branches if b.get("worktree")]
    root = _worktree_repo_root(paths)
    normalised_worktrees = []
    for worktree in worktrees:
        copy = dict(worktree)
        copy["path"] = _display_worktree_path(str(worktree.get("path") or ""), root)
        normalised_worktrees.append(copy)
    normalised_branches = []
    for branch in branches:
        copy = dict(branch)
        if copy.get("worktree"):
            copy["worktree"] = _display_worktree_path(str(copy["worktree"]), root)
        normalised_branches.append(copy)
    return normalised_worktrees, normalised_branches


def _labels(item: dict) -> list[str]:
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


def _milestone_name(item: dict) -> str | None:
    milestone = item.get("milestone")
    if isinstance(milestone, str):
        return milestone.strip() or None
    if isinstance(milestone, dict):
        title = milestone.get("title")
        if isinstance(title, str) and title.strip():
            return title.strip()
    return None


def _topic(title: str) -> str:
    text = title.split("—", 1)[1].strip() if "—" in title else title.strip()
    text = TOPIC_TAIL_RE.sub("", text).strip()
    return text.lower()


def parse_branch_name(name: str | None) -> dict[str, Any]:
    """Branch convention: wp_branch | legacy_issue_branch | other, plus the linked issue number."""
    text = name or ""
    match = WP_BRANCH_RE.match(text)
    if match:
        return {
            "convention": "wp_branch",
            "project_key": match.group("project"),
            "wp8": match.group("wp8"),
            "slug": match.group("slug"),
            "issue": None,
        }
    match = LEGACY_BRANCH_RE.match(text)
    if match:
        return {
            "convention": "legacy_issue_branch",
            "project_key": None,
            "wp8": None,
            "slug": match.group("slug"),
            "issue": int(match.group("issue")),
        }
    match = SLICE_BRANCH_RE.match(text)
    if match:
        return {
            "convention": "other",
            "project_key": None,
            "wp8": None,
            "slug": None,
            "issue": int(match.group("issue")),
        }
    return {"convention": "other", "project_key": None, "wp8": None, "slug": None, "issue": None}


def parse_programme_tranche(body: str | None) -> int | None:
    match = TRANCHE_ROW_RE.search(body or "")
    if not match:
        return None
    cell = match.group(1).strip().strip("`").strip()
    num = TRANCHE_NUM_RE.match(cell)
    return int(num.group(1)) if num else None


def closes_from_body(body: str | None) -> list[int]:
    return sorted({int(number) for number in CLOSES_RE.findall(body or "")})


# --------------------------------------------------------------------------- read-only guard


def argv_is_read_only(argv: list[str]) -> bool:
    """True iff argv is a read-only gh or git invocation the collector is allowed to run."""
    if not isinstance(argv, (list, tuple)) or not argv:
        return False
    program = str(argv[0])
    if program == "gh":
        if len(argv) < 3:
            return False
        return (str(argv[1]), str(argv[2])) in READ_ONLY_GH_SUBCOMMANDS
    if program == "git":
        # `git [-C dir] <subcommand> ...` — skip a leading `-C <dir>` pair.
        rest = list(argv[1:])
        if len(rest) >= 2 and rest[0] == "-C":
            rest = rest[2:]
        if not rest:
            return False
        sub = str(rest[0])
        if sub == "worktree":
            return len(rest) >= 2 and str(rest[1]) == "list"
        return sub in READ_ONLY_GIT_SUBCOMMANDS and sub not in GIT_WRITE_SUBCOMMANDS
    return False


class GuardError(RuntimeError):
    pass


def guarded_run(argv: list[str], runner: Callable[[list[str]], str] | None = None) -> str:
    if not argv_is_read_only(argv):
        raise GuardError(f"refused non-read-only command: {' '.join(argv)}")
    if runner is not None:
        return runner(argv)
    try:
        completed = subprocess.run(argv, capture_output=True, text=True, check=False)
    except OSError as error:  # pragma: no cover — missing binary
        raise GuardError(f"cannot run {' '.join(argv)}: {error}") from error
    if completed.returncode != 0:
        raise RuntimeError(
            f"command failed ({completed.returncode}): {' '.join(argv)}: "
            f"{(completed.stderr or '').strip()[:300]}"
        )
    return completed.stdout


# --------------------------------------------------------------------------- plan index


def build_plan_index(plan: dict) -> dict[str, Any]:
    projects: dict[str, dict[str, Any]] = {}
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
        classes: set[str] = set()
        for item in row.get("declared_outputs") or []:
            if isinstance(item, str) and ":" in item:
                classes.add(item.split(":", 1)[1])
        projects[key] = {
            "key": key,
            "id": str(row.get("id") or ""),
            "name": str(row.get("name") or key),
            "tranche": tranche,
            "status": row.get("status"),
            "disposition": row.get("disposition"),
            "output_classes": classes,
        }

    tranches: dict[int, dict[str, Any]] = {}
    for row in plan.get("tranches") or []:
        if not isinstance(row, dict) or row.get("number") is None:
            continue
        try:
            number = int(row["number"])
        except (TypeError, ValueError):
            continue
        tranches[number] = {
            "number": number,
            "name": str(row.get("name") or f"Tranche {number}"),
            "state": str(row.get("state") or ""),
            "projects": [str(p) for p in (row.get("projects") or [])],
        }

    wps: dict[str, dict[str, Any]] = {}
    wps_by_project: dict[str, list[dict[str, Any]]] = {}
    wps_order: list[str] = []
    for node in plan.get("wbs_nodes") or []:
        if not isinstance(node, dict) or node.get("kind") != "work_package":
            continue
        node_id = str(node.get("id") or "")
        if not node_id:
            continue
        key = str(node.get("project_key") or "")
        if not key and node.get("project_id"):
            for project in projects.values():
                if project["id"] == str(node["project_id"]):
                    key = project["key"]
                    break
        title = str(node.get("title") or node_id)
        outputs = tuple(str(o) for o in (node.get("outputs") or []) if isinstance(o, str))
        wp = {
            "id": node_id,
            "project_key": key,
            "project_id": str(node.get("project_id") or ""),
            "title": title,
            "topic": _topic(title),
            "outputs": outputs,
            "requirements": [str(r) for r in (node.get("requirements") or []) if isinstance(r, str)],
            "scenarios": [str(s) for s in (node.get("scenarios") or []) if isinstance(s, str)],
            "status": str(node.get("status") or "open"),
        }
        wps[node_id] = wp
        wps_by_project.setdefault(key, []).append(wp)
        wps_order.append(node_id)
        project = projects.get(key)
        if project is not None:
            for output in outputs:
                if ":" in output:
                    project["output_classes"].add(output.split(":", 1)[1])

    owner_decisions: list[dict[str, Any]] = []
    pending_projects: dict[str, list[str]] = {}
    pending_wps: dict[str, list[str]] = {}
    for raw in plan.get("owner_decisions") or []:
        if not isinstance(raw, dict):
            continue
        blocks = raw.get("blocks") if isinstance(raw.get("blocks"), dict) else {}
        blocked_projects = sorted({str(p) for p in (blocks.get("projects") or [])})
        skeleton = [str(s) for s in (blocks.get("skeleton") or [])]
        row = {
            "id": str(raw.get("id") or ""),
            "topic": str(raw.get("topic") or ""),
            "status": str(raw.get("status") or ""),
            "summary": str(blocks.get("summary") or ""),
            "blocks_projects": blocked_projects,
            "blocks_work_packages": sorted({wid for wid in skeleton if wid in wps}),
            "blocks_work_package_count": len(skeleton),
            "blocks_tranches": list(blocks.get("tranches") or []),
        }
        owner_decisions.append(row)
        if row["status"] == "pending-owner":
            for key in blocked_projects:
                pending_projects.setdefault(key, []).append(row["id"])
            for wid in row["blocks_work_packages"]:
                pending_wps.setdefault(wid, []).append(row["id"])

    dependencies = plan.get("dependencies") if isinstance(plan.get("dependencies"), dict) else {}
    project_edges = dependencies.get("edges") if isinstance(dependencies.get("edges"), list) else []
    typed_project_needs = sum(
        1 for edge in project_edges if isinstance(edge, dict) and str(edge.get("kind") or "") == "needs"
    )
    wbs_edges = plan.get("wbs_dependencies") or []
    typed_wbs_needs = sum(
        1 for edge in wbs_edges if isinstance(edge, dict) and str(edge.get("kind") or "") == "needs"
    )

    return {
        "projects": projects,
        "tranches": tranches,
        "wps": wps,
        "wps_by_project": wps_by_project,
        "wps_order": wps_order,
        "owner_decisions": owner_decisions,
        "pending_projects": pending_projects,
        "pending_wps": pending_wps,
        "typed_project_needs_edges": typed_project_needs,
        "typed_wbs_needs_edges": typed_wbs_needs,
    }


# --------------------------------------------------------------------------- resolution


def _project_signal_resolution(
    title: str,
    body: str,
    index: dict[str, Any],
    linked_projects: Iterable[str] = (),
) -> dict[str, Any]:
    projects = index["projects"]
    signals: list[tuple[str, set[str]]] = []

    prefix = None
    for key in sorted(projects, key=lambda k: (-len(k), k)):
        if re.match(re.escape(key) + r"\s*(?:—|–|-|:)\s+", title or ""):
            prefix = key
            break
    if prefix:
        signals.append(("title_prefix", {prefix}))

    text = f"{title or ''}\n{body or ''}"
    output_keys: set[str] = set()
    for match in OUTPUT_TOKEN_RE.finditer(text):
        key, output = match.group(1), match.group(2)
        project = projects.get(key)
        if project is not None and output in project["output_classes"]:
            output_keys.add(key)
    if output_keys:
        signals.append(("wbs_output_ref", output_keys))

    linked = {p for p in linked_projects if p in projects}
    if linked:
        signals.append(("linked_issue_project", linked))

    union: set[str] = set()
    for _, candidates in signals:
        union |= candidates
    if len(union) == 1:
        key = next(iter(union))
        names = [name for name, candidates in signals if key in candidates]
        return {
            "project": key,
            "status": "matched",
            "signal": names[0],
            "signals": names,
            "candidates": [key],
            "reason": None,
        }
    if len(union) > 1:
        return {
            "project": None,
            "status": "ambiguous",
            "signal": None,
            "signals": [name for name, _ in signals],
            "candidates": sorted(union),
            "reason": "project_signals_disagree",
        }
    return {
        "project": None,
        "status": "unmatched",
        "signal": None,
        "signals": [],
        "candidates": [],
        "reason": "no_project_signal",
    }


def resolve_project(
    labels: Iterable[str],
    title: str,
    body: str,
    index: dict[str, Any],
    linked_projects: Iterable[str] = (),
) -> dict[str, Any]:
    projects = index["projects"]
    known: list[str] = []
    unknown_labels: list[str] = []
    for label in labels:
        if label.startswith("project:"):
            key = label[len("project:"):]
            if key in projects:
                if key not in known:
                    known.append(key)
            else:
                unknown_labels.append(label)
        elif label in projects and label not in known:
            known.append(label)
    if len(known) > 1:
        specific = [key for key in known if not re.fullmatch(r"T\d+", key)]
        if len(specific) == 1:
            return {
                "project": specific[0],
                "status": "matched",
                "signal": "project_label_specific",
                "signals": ["project_label_specific"],
                "candidates": known,
                "reason": None,
            }
        return {
            "project": None,
            "status": "ambiguous",
            "signal": None,
            "signals": [],
            "candidates": known,
            "reason": "multiple_project_labels",
        }
    if len(known) == 1:
        return {
            "project": known[0],
            "status": "matched",
            "signal": "project_label",
            "signals": ["project_label"],
            "candidates": known,
            "reason": None,
        }
    if unknown_labels:
        return {
            "project": None,
            "status": "unmatched",
            "signal": None,
            "signals": [],
            "candidates": unknown_labels,
            "reason": "unknown_project_label",
        }
    return _project_signal_resolution(title, body, index, linked_projects)


def resolve_work_package(
    labels: Iterable[str],
    title: str,
    body: str,
    project: str | None,
    index: dict[str, Any],
    linked_wps: Iterable[str] = (),
) -> dict[str, Any]:
    wps = index["wps"]
    candidates: dict[str, list[str]] = {}
    stale: list[str] = []
    invalid: list[str] = []
    foreign: list[str] = []

    def add(wp_id: str, signal: str) -> None:
        candidates.setdefault(wp_id, []).append(signal)

    for label in labels:
        if not label.startswith("wp:"):
            continue
        suffix = label[len("wp:"):]
        if not UUID_FULL_RE.fullmatch(suffix):
            invalid.append(label)
            continue
        node = wps.get(suffix)
        if node is None:
            stale.append(label)
            continue
        if project and node["project_key"] != project:
            foreign.append(label)
            continue
        add(node["id"], "wp_label")

    text = f"{title or ''}\n{body or ''}"
    for match in UUID_RE.finditer(text):
        node = wps.get(match.group(0))
        if node is None:
            continue
        if project and node["project_key"] != project:
            foreign.append(match.group(0))
            continue
        add(node["id"], "wp_uuid")

    for wp_id in linked_wps:
        node = wps.get(wp_id)
        if node and (project is None or node["project_key"] == project):
            add(node["id"], "linked_issue_work_package")

    if project:
        for node in index["wps_by_project"].get(project, []):
            for output in node["outputs"]:
                if output and output in text:
                    add(node["id"], f"wp_output_ref:{output}")
            topic = node["topic"]
            if len(topic) >= MIN_TOPIC_LEN and topic in (title or "").lower():
                add(node["id"], "wp_topic_phrase")

    if len(candidates) == 1:
        wp_id = next(iter(candidates))
        return {
            "work_package": wp_id,
            "status": "matched",
            "signal": candidates[wp_id][0],
            "signals": sorted(set(candidates[wp_id])),
            "candidates": [wp_id],
            "reason": None,
            "detail": [],
        }
    if len(candidates) > 1:
        return {
            "work_package": None,
            "status": "ambiguous",
            "signal": None,
            "signals": [],
            "candidates": sorted(candidates),
            "reason": "multiple_work_packages",
            "detail": [],
        }
    reason = "no_work_package_signal"
    detail: list[str] = []
    if stale:
        reason = "stale_wp_label"
        detail = stale
    elif invalid:
        reason = "invalid_wp_label"
        detail = invalid
    elif foreign:
        reason = "foreign_wp_label"
        detail = foreign
    return {
        "work_package": None,
        "status": "unmatched",
        "signal": None,
        "signals": [],
        "candidates": [],
        "reason": reason,
        "detail": detail,
    }


def pending_decisions_for(index: dict[str, Any], project: str | None, wp_id: str | None) -> list[str]:
    ids: list[str] = []
    if project:
        ids.extend(index["pending_projects"].get(project, []))
    if wp_id:
        ids.extend(index["pending_wps"].get(wp_id, []))
    return sorted(set(ids))


def _tranche_fields(
    issue: dict[str, Any], project_res: dict[str, Any], index: dict[str, Any]
) -> tuple[int | None, list[str], dict[str, Any]]:
    project = project_res.get("project")
    tranche = index["projects"][project]["tranche"] if project in index["projects"] else None
    milestone = _milestone_name(issue)
    milestone_tranche = None
    if milestone:
        match = MILESTONE_RE.match(milestone)
        if match:
            milestone_tranche = int(match.group(1))
    programme_tranche = parse_programme_tranche(issue.get("body") or "")
    gaps: list[str] = []
    if project and tranche is not None:
        if milestone_tranche is None:
            gaps.append("missing_milestone")
        elif milestone_tranche != tranche:
            gaps.append("milestone_mismatch")
        if programme_tranche is not None and programme_tranche != tranche:
            gaps.append("programme_tranche_mismatch")
    return tranche, gaps, {
        "milestone": milestone,
        "milestone_tranche": milestone_tranche,
        "programme_tranche": programme_tranche,
        "a3_tranche": tranche,
    }


# --------------------------------------------------------------------------- item building


def _is_non_programme_branch(name: str) -> bool:
    return name.startswith(NON_PROGRAMME_BRANCH_PREFIXES)


def _is_non_programme_pr(pr: dict[str, Any]) -> bool:
    head = str(pr.get("head_ref") or "")
    title = str(pr.get("title") or "")
    return _is_non_programme_branch(head) or bool(NON_PROGRAMME_TITLE_RE.match(title))


def _issue_status(labels: list[str]) -> str:
    if "status:claimed" in labels:
        return "claimed"
    for state in ("status:blocked", "status:needs-human", "status:not-ready", "status:ready"):
        if state in labels:
            return state.split(":", 1)[1]
    return "open"


def _compliance(created: str | None, gaps: Iterable[str]) -> tuple[str, bool]:
    gap_list = list(gaps)
    before = False
    stamp = parse_ts(created)
    if stamp is not None:
        before = stamp < parse_ts(EFFECTIVE_SINCE_TS)
    if not gap_list:
        return "compliant", before
    return ("grandfathered" if before else "non_compliant"), before


def build_map(plan: dict, snapshot: dict, plan_path: str = "", snapshot_path: str = "") -> dict[str, Any]:
    """Pure map builder: no clock, no network, no filesystem — plan + snapshot in, report out."""
    index = build_plan_index(plan)
    window_hours = int(snapshot.get("window_hours") or DEFAULT_WINDOW_HOURS)
    stale_hours = int(snapshot.get("stale_hours") or DEFAULT_STALE_HOURS)
    collected_at = snapshot.get("collected_at")
    collected_dt = parse_ts(collected_at) or dt.datetime(1970, 1, 1, tzinfo=dt.timezone.utc)

    open_prs = [p for p in (snapshot.get("open_prs") or []) if isinstance(p, dict)]
    open_issues = [i for i in (snapshot.get("open_issues") or []) if isinstance(i, dict)]
    issue_facts: dict[str, dict[str, Any]] = {
        str(k): v for k, v in (snapshot.get("issue_facts") or {}).items() if isinstance(v, dict)
    }
    raw_branches = [b for b in (snapshot.get("branches") or []) if isinstance(b, dict)]
    raw_worktrees = [w for w in (snapshot.get("worktrees") or []) if isinstance(w, dict)]
    worktrees, branches = _normalise_snapshot_worktrees(raw_worktrees, raw_branches)

    # ---- work-package anchors (ADR 0043: work-package + wp:<uuid> + project key + milestone T<n>)
    raw_anchors = [a for a in (snapshot.get("work_package_anchors") or []) if isinstance(a, dict)]
    anchor_by_wp: dict[str, dict[str, Any]] = {}
    unlinked_anchors: list[dict[str, Any]] = []
    for anchor in sorted(raw_anchors, key=lambda a: int(a.get("number") or 0)):
        anchor_number = int(anchor.get("number") or 0)
        anchor_labels = _labels(anchor)
        wp_labels = [name[3:] for name in anchor_labels if name.startswith("wp:")]
        anchor_gaps: list[str] = []
        if "work-package" not in anchor_labels:
            anchor_gaps.append("anchor_missing_work_package_label")
        if not wp_labels:
            anchor_gaps.append("anchor_missing_wp_label")
        elif len(wp_labels) > 1:
            anchor_gaps.append("anchor_multiple_wp_labels")
        wp_id = next((wid for wid in wp_labels if wid in index["wps"]), None)
        if wp_id is None:
            reason = (
                "anchor_multiple_wp_labels"
                if len(wp_labels) > 1
                else ("stale_wp_label" if wp_labels else "anchor_missing_wp_label")
            )
            unlinked_anchors.append(
                {
                    "number": anchor_number,
                    "title": str(anchor.get("title") or ""),
                    "state": str(anchor.get("state") or "").upper() or None,
                    "reason": reason,
                    "wp_labels": wp_labels,
                    "gaps": sorted(set(anchor_gaps)),
                }
            )
            continue
        wp = index["wps"][wp_id]
        project = index["projects"].get(wp["project_key"])
        tranche = project["tranche"] if project is not None else None
        if wp["project_key"] not in anchor_labels:
            anchor_gaps.append("anchor_missing_project_label")
        milestone = anchor.get("milestone")
        milestone_name = milestone.get("title") if isinstance(milestone, dict) else milestone
        if milestone_name is None:
            anchor_gaps.append("anchor_missing_milestone")
        elif tranche is not None and str(milestone_name) != f"T{tranche}":
            anchor_gaps.append("anchor_milestone_mismatch")
        if wp_id in anchor_by_wp:
            anchor_gaps.append("anchor_duplicate_for_work_package")
            unlinked_anchors.append(
                {
                    "number": anchor_number,
                    "title": str(anchor.get("title") or ""),
                    "state": str(anchor.get("state") or "").upper() or None,
                    "reason": "anchor_duplicate_for_work_package",
                    "wp_labels": wp_labels,
                    "gaps": sorted(set(anchor_gaps)),
                }
            )
            continue
        anchor_by_wp[wp_id] = {
            "number": anchor_number,
            "title": str(anchor.get("title") or ""),
            "state": str(anchor.get("state") or "").upper() or None,
            "milestone": milestone_name,
            "gaps": sorted(set(anchor_gaps)),
        }
    total_wps = len(index["wps"])
    anchored_wp_count = len(anchor_by_wp)
    compliant_anchor_count = sum(1 for anchor in anchor_by_wp.values() if not anchor["gaps"])

    def anchor_of(wp_res: dict[str, Any]) -> dict[str, Any] | None:
        if wp_res.get("status") != "matched":
            return None
        return anchor_by_wp.get(str(wp_res.get("work_package") or ""))

    open_issue_by_number = {int(i["number"]): i for i in open_issues if i.get("number") is not None}
    open_pr_by_branch = {}
    for pr in open_prs:
        head = str(pr.get("head_ref") or "")
        if head:
            open_pr_by_branch[head] = pr
    worktrees_by_branch: dict[str, list[str]] = {}
    for worktree in worktrees:
        branch = worktree.get("branch")
        if isinstance(branch, str) and branch:
            worktrees_by_branch.setdefault(branch, []).append(str(worktree.get("path") or ""))
    branch_by_name = {str(b.get("name")): b for b in branches if b.get("name")}

    # Resolve the referenced issue facts' projects once (closed issues of PRs/branches).
    fact_project_cache: dict[int, dict[str, Any]] = {}

    def fact_project(number: int) -> dict[str, Any]:
        if number in fact_project_cache:
            return fact_project_cache[number]
        if number in open_issue_by_number:
            issue = open_issue_by_number[number]
            res = resolve_project(_labels(issue), str(issue.get("title") or ""), str(issue.get("body") or ""), index)
        else:
            fact = issue_facts.get(str(number))
            if fact is None:
                res = {
                    "project": None,
                    "status": "unmatched",
                    "signal": None,
                    "signals": [],
                    "candidates": [],
                    "reason": "unknown_issue",
                }
            else:
                res = resolve_project(
                    _labels(fact), str(fact.get("title") or ""), "", index
                )
        fact_project_cache[number] = res
        return res

    def fact_state(number: int) -> dict[str, Any]:
        if number in open_issue_by_number:
            issue = open_issue_by_number[number]
            return {
                "number": number,
                "state": "OPEN",
                "state_reason": None,
                "closed_at": None,
                "title": issue.get("title"),
                "closing_prs": [],
            }
        fact = issue_facts.get(str(number))
        if fact is None:
            return {"number": number, "state": None, "state_reason": None, "closed_at": None, "title": None, "closing_prs": []}
        return {
            "number": number,
            "state": str(fact.get("state") or "").upper() or None,
            "state_reason": fact.get("state_reason"),
            "closed_at": fact.get("closed_at"),
            "title": fact.get("title"),
            "closing_prs": list(fact.get("closing_prs") or []),
        }

    def merged_closing_prs(number: int) -> list[int]:
        state = fact_state(number)
        return sorted(
            int(pr["number"])
            for pr in state["closing_prs"]
            if isinstance(pr, dict) and pr.get("number") is not None and pr.get("state") == "MERGED"
        )

    # ---- resolve open issues first (needed by PR and branch rows)
    issue_resolution: dict[int, dict[str, Any]] = {}
    for issue in open_issues:
        number = int(issue["number"])
        labels = _labels(issue)
        project_res = resolve_project(labels, str(issue.get("title") or ""), str(issue.get("body") or ""), index)
        wp_res = resolve_work_package(
            labels,
            str(issue.get("title") or ""),
            str(issue.get("body") or ""),
            project_res.get("project"),
            index,
        )
        tranche, tranche_gaps, tranche_info = _tranche_fields(issue, project_res, index)
        issue_resolution[number] = {
            "labels": labels,
            "project": project_res,
            "work_package": wp_res,
            "tranche": tranche,
            "tranche_gaps": tranche_gaps,
            "tranche_info": tranche_info,
            "blocking": pending_decisions_for(index, project_res.get("project"), wp_res.get("work_package")),
        }

    # ---- PR items
    items: list[dict[str, Any]] = []
    pr_items: dict[int, dict[str, Any]] = {}
    for pr in sorted(open_prs, key=lambda p: int(p.get("number") or 0)):
        number = int(pr["number"])
        labels = _labels(pr)
        body = str(pr.get("body") or "")
        head = str(pr.get("head_ref") or "")
        closes = sorted(set(int(n) for n in (pr.get("closing_issue_numbers") or [])) | set(closes_from_body(body)))
        closed_states = [fact_state(n) for n in closes]
        closed_projects = sorted(
            {fact_project(n).get("project") for n in closes if fact_project(n).get("project")}
        )
        project_res = resolve_project(
            labels,
            str(pr.get("title") or ""),
            body,
            index,
            linked_projects=closed_projects,
        )
        linked_wps = (
            sorted(
                {
                    issue_resolution[n]["work_package"]["work_package"]
                    for n in closes
                    if n in issue_resolution and issue_resolution[n]["work_package"]["work_package"]
                }
            )
            if project_res.get("project")
            else []
        )
        wp_res = resolve_work_package(
            labels,
            str(pr.get("title") or ""),
            body,
            project_res.get("project"),
            index,
            linked_wps=linked_wps,
        )
        project = project_res.get("project")
        tranche = index["projects"][project]["tranche"] if project in index["projects"] else None
        blocking = pending_decisions_for(index, project, wp_res.get("work_package"))
        branch_info = parse_branch_name(head)
        non_programme = _is_non_programme_pr(pr)

        already_closed = [s["number"] for s in closed_states if s.get("state") == "CLOSED"]
        closed_by_merged = [s["number"] for s in closed_states if s.get("state") == "CLOSED" and merged_closing_prs(s["number"])]
        closed_by_other_pr = [
            {
                "issue": s["number"],
                "merged_prs": merged_closing_prs(s["number"]),
            }
            for s in closed_states
            if s.get("state") == "CLOSED" and merged_closing_prs(s["number"])
        ]
        branch_record = branch_by_name.get(head) or {}
        prior_prs = [
            p for p in (branch_record.get("linked_prs") or []) if isinstance(p, dict) and int(p.get("number") or 0) != number
        ]
        gaps: list[str] = []
        multi_project = len(closed_projects) > 1
        if non_programme:
            disposition = "non_programme"
            reason = "automation_or_generated"
        elif multi_project:
            disposition = "needs_owner"
            reason = "multi_project_batch"
            gaps.append("multi_project_batch")
        elif any(n in issue_resolution and "task" in issue_resolution[n]["labels"] for n in closes):
            disposition = "needs_owner"
            reason = "task_pr_forbidden"
            gaps.append("task_pr_forbidden")
        elif project_res["status"] != "matched":
            disposition = "needs_owner"
            reason = f"project_{project_res['reason'] or project_res['status']}"
            gaps.append("project_ambiguous" if project_res["status"] == "ambiguous" else "project_unmatched")
        elif blocking:
            disposition = "needs_owner"
            reason = "owner_decision_pending"
            gaps.append("owner_decision_pending")
        elif closes and len(already_closed) == len(closes) and len(closed_by_merged) == len(closes):
            disposition = "superseded"
            reason = "closes_issues_already_closed_by_merged_pr"
            gaps.append("pr_closes_issue_closed_by_merged_pr")
        else:
            disposition = "in_flight_wp_pr"
            reason = "single_project_delivery"

        anchor = anchor_of(wp_res)
        if not non_programme:
            if wp_res["status"] == "matched":
                if anchor is None:
                    gaps.append("no_anchor_issue")
            else:
                gaps.append("work_package_unassigned")
                if wp_res["status"] == "ambiguous":
                    gaps.append("work_package_ambiguous")
            if branch_info["convention"] != "wp_branch":
                gaps.append("legacy_branch_name")
            if "wp:" not in " ".join(labels) and not UUID_RE.search(body):
                gaps.append("no_wp_label")
            if already_closed:
                gaps.append("pr_closes_already_closed_issue")
            if closed_by_merged:
                gaps.append("pr_closes_issue_closed_by_merged_pr")
            if prior_prs and any(p.get("state") == "OPEN" for p in prior_prs):
                gaps.append("branch_prefix_reused")
            if multi_project:
                gaps.append("multi_project_batch")
            # a task issue (label task) owning a PR is refused as task_pr_forbidden
            if any(n in issue_resolution and "task" in issue_resolution[n]["labels"] for n in closes):
                gaps.append("task_pr_forbidden")
        gaps = sorted(set(gaps))
        compliance, before_effective = _compliance(str(pr.get("created_at") or ""), gaps)
        row = {
            "key": f"pr:{number}",
            "kind": "pr",
            "number": number,
            "title": str(pr.get("title") or ""),
            "branch": head or None,
            "state": "OPEN",
            "draft": bool(pr.get("is_draft")),
            "created_at": pr.get("created_at"),
            "updated_at": pr.get("updated_at"),
            "project": project,
            "project_status": project_res["status"],
            "project_signal": project_res["signal"],
            "project_candidates": project_res["candidates"],
            "tranche": tranche,
            "work_package": wp_res["work_package"],
            "work_package_status": wp_res["status"],
            "work_package_signal": wp_res["signal"],
            "work_package_signals": sorted(wp_res.get("signals") or []),
            "work_package_reason": wp_res["reason"],
            "work_package_candidates": wp_res["candidates"]
            if wp_res["candidates"]
            else [wp["id"] for wp in index["wps_by_project"].get(project or "", [])],
            "anchor_issue": anchor["number"] if anchor else None,
            "disposition": disposition,
            "disposition_reason": reason,
            "blocking_owner_decisions": blocking,
            "compliance": compliance,
            "created_before_effective": before_effective,
            "gaps": gaps,
            "linked": {
                "issues": closes,
                "branches": [head] if head else [],
                "worktrees": worktrees_by_branch.get(head, []),
            },
            "closes": closes,
            "closes_summary": [
                {
                    "issue": s["number"],
                    "state": s["state"],
                    "closed_by_merged_prs": merged_closing_prs(s["number"]),
                }
                for s in closed_states
            ],
            "closed_issue_projects": closed_projects,
            "branch_convention": branch_info["convention"],
            "branch_prefix_reused": bool(prior_prs and any(p.get("state") == "OPEN" for p in prior_prs)),
            "prior_branch_prs": [
                {"number": p.get("number"), "state": p.get("state")} for p in prior_prs
            ],
        }
        pr_items[number] = row
        items.append(row)

    # ---- Issue items
    for issue in sorted(open_issues, key=lambda i: int(i.get("number") or 0)):
        number = int(issue["number"])
        res = issue_resolution[number]
        labels = res["labels"]
        project_res = res["project"]
        wp_res = res["work_package"]
        project = project_res.get("project")
        status = _issue_status(labels)
        linked_prs = sorted(
            pr_number for pr_number, row in pr_items.items() if number in (row.get("closes") or [])
        )
        batch_prs = [pr_number for pr_number in linked_prs if len(pr_items[pr_number].get("closes") or []) > 1]
        linked_branches = sorted(
            str(b.get("name"))
            for b in branches
            if parse_branch_name(str(b.get("name"))).get("issue") == number
        )
        # local-only worktree branches for this issue
        for wt in worktrees:
            branch = wt.get("branch")
            if isinstance(branch, str) and branch and branch not in branch_by_name:
                if parse_branch_name(branch).get("issue") == number:
                    linked_branches.append(branch)
        linked_branches = sorted(set(linked_branches))
        active_branches: list[str] = []
        for branch_name in linked_branches:
            if branch_name in open_pr_by_branch:
                active_branches.append(branch_name)
                continue
            record = branch_by_name.get(branch_name)
            if record is not None:
                committed = parse_ts(record.get("committed_at"))
                if record.get("worktree") or (
                    committed is not None and (collected_dt - committed) <= dt.timedelta(hours=stale_hours)
                ):
                    active_branches.append(branch_name)
            else:
                # local-only worktree branch: active if a worktree holds it
                active_branches.append(branch_name)

        gaps: list[str] = []
        if project_res["status"] == "ambiguous":
            gaps.append("project_ambiguous")
        elif project_res["status"] == "unmatched":
            gaps.append("project_unmatched")
        elif project_res.get("signal") == "project_label_specific" and len(project_res.get("candidates") or []) > 1:
            gaps.append("project_labels_conflict")
        gaps.extend(res["tranche_gaps"])
        anchor = anchor_of(wp_res)
        if wp_res["status"] == "matched":
            if anchor is None:
                gaps.append("no_anchor_issue")
        else:
            gaps.append("work_package_unassigned")
            if wp_res["status"] == "ambiguous":
                gaps.append("work_package_ambiguous")
        if "status:not-ready" in labels:
            gaps.append("issue_not_ready")
        if res["blocking"]:
            gaps.append("owner_decision_pending")

        if project_res["status"] != "matched":
            disposition = "needs_owner"
            reason = f"project_{project_res['reason'] or project_res['status']}"
        elif res["blocking"]:
            disposition = "needs_owner"
            reason = "owner_decision_pending"
        elif "task" in labels and (active_branches or linked_prs):
            disposition = "task_issue"
            reason = "task_has_own_branch_or_pr"
            gaps.append("task_pr_forbidden")
        elif batch_prs:
            disposition = "task_issue"
            reason = f"closed_by_batch_pr (PR #{batch_prs[0]})"
        elif active_branches or linked_prs:
            disposition = "in_flight_wp_pr"
            reason = "open_single_issue_pr" if linked_prs else "claimed_issue_branch"
        elif status == "claimed":
            disposition = "superseded"
            reason = "stale_claim_without_branch"
            gaps.append("claimed_without_branch")
            gaps.append("stale_claim_without_branch")
        else:
            disposition = "task_issue"
            reason = "queued_issue_no_active_lane"

        if disposition == "superseded" and status == "claimed" and not active_branches and not linked_prs:
            gaps.extend(g for g in ("claimed_without_branch", "stale_claim_without_branch") if g not in gaps)
        if disposition == "in_flight_wp_pr" and any(
            parse_branch_name(b)["convention"] != "wp_branch" for b in active_branches
        ):
            gaps.append("legacy_branch_name")
        if "wp:" not in " ".join(labels):
            gaps.append("no_wp_label")
        if status == "claimed" and not active_branches and not linked_prs and "claimed_without_branch" not in gaps:
            gaps.append("claimed_without_branch")
        gaps = sorted(set(gaps))
        compliance, before_effective = _compliance(str(issue.get("created_at") or ""), gaps)
        row = {
            "key": f"issue:{number}",
            "kind": "issue",
            "number": number,
            "title": str(issue.get("title") or ""),
            "branch": (active_branches[0] if active_branches else (linked_branches[0] if linked_branches else None)),
            "state": status,
            "labels": labels,
            "created_at": issue.get("created_at"),
            "updated_at": issue.get("updated_at"),
            "milestone": res["tranche_info"]["milestone"],
            "project": project,
            "project_status": project_res["status"],
            "project_signal": project_res["signal"],
            "project_candidates": project_res["candidates"],
            "tranche": res["tranche"],
            "work_package": wp_res["work_package"],
            "work_package_status": wp_res["status"],
            "work_package_signal": wp_res["signal"],
            "work_package_signals": sorted(wp_res.get("signals") or []),
            "work_package_reason": wp_res["reason"],
            "work_package_candidates": wp_res["candidates"]
            if wp_res["candidates"]
            else [wp["id"] for wp in index["wps_by_project"].get(project or "", [])],
            "anchor_issue": anchor["number"] if anchor else None,
            "disposition": disposition,
            "disposition_reason": reason,
            "blocking_owner_decisions": res["blocking"],
            "compliance": compliance,
            "created_before_effective": before_effective,
            "gaps": gaps,
            "linked": {
                "prs": linked_prs,
                "branches": linked_branches,
                "worktrees": sorted(
                    p for b in linked_branches for p in worktrees_by_branch.get(b, [])
                ),
            },
        }
        items.append(row)

    # ---- Branch items (remote non-PR-head branches + local-only worktree branches)
    branch_rows: dict[str, dict[str, Any]] = {}
    for record in sorted(branches, key=lambda b: str(b.get("name") or "")):
        name = str(record.get("name") or "")
        if not name or name in open_pr_by_branch:
            continue
        branch_info = parse_branch_name(name)
        linked_issue = branch_info.get("issue")
        if linked_issue is None:
            linked_issue = record.get("linked_issue") if isinstance(record.get("linked_issue"), int) else None
        linked_state = fact_state(linked_issue) if linked_issue is not None else None
        linked_resolution = issue_resolution.get(linked_issue) if linked_issue is not None else None
        if linked_resolution is not None:
            project_res = linked_resolution["project"]
            wp_res = linked_resolution["work_package"]
            tranche = linked_resolution["tranche"]
            blocking = linked_resolution["blocking"]
        elif linked_issue is not None:
            project_res = fact_project(linked_issue)
            wp_res = resolve_work_package([], str((linked_state or {}).get("title") or ""), "", project_res.get("project"), index)
            project = project_res.get("project")
            tranche = index["projects"][project]["tranche"] if project in index["projects"] else None
            blocking = pending_decisions_for(index, project, wp_res.get("work_package"))
        else:
            project_res = {
                "project": None,
                "status": "unmatched",
                "signal": None,
                "signals": [],
                "candidates": [],
                "reason": "branch_no_linked_issue",
            }
            wp_res = {
                "work_package": None,
                "status": "unmatched",
                "signal": None,
                "signals": [],
                "candidates": [],
                "reason": "no_work_package_signal",
                "detail": [],
            }
            tranche = None
            blocking = []

        committed = parse_ts(record.get("committed_at"))
        age_hours = None
        if committed is not None:
            age_hours = round((collected_dt - committed).total_seconds() / 3600.0, 2)
        is_window = bool(record.get("in_window"))
        worktree_paths = list(worktrees_by_branch.get(name, []))
        if isinstance(record.get("worktree"), str) and record["worktree"]:
            if record["worktree"] not in worktree_paths:
                worktree_paths.append(record["worktree"])
        merged_into_main = bool(record.get("merged_into_main"))
        non_programme = _is_non_programme_branch(name)
        state = linked_state.get("state") if linked_state else None
        merged_prs = merged_closing_prs(linked_issue) if linked_issue is not None else []
        open_prs_on_branch = [
            p for p in (record.get("linked_prs") or []) if isinstance(p, dict) and p.get("state") == "OPEN"
        ]

        gaps: list[str] = []
        if non_programme:
            disposition = "non_programme"
            reason = "automation_or_generated_branch"
        elif linked_issue is not None and state == "CLOSED":
            disposition = "superseded"
            if merged_prs:
                reason = "issue_closed_by_merged_pr"
                gaps.append("stale_branch_after_merge")
                if worktree_paths:
                    gaps.append("worktree_after_merge")
            else:
                reason = "issue_closed_no_merged_pr"
        elif linked_issue is not None and state == "OPEN":
            if project_res["status"] != "matched":
                disposition = "needs_owner"
                reason = f"project_{project_res['reason'] or project_res['status']}"
                gaps.append("project_ambiguous" if project_res["status"] == "ambiguous" else "project_unmatched")
            elif blocking:
                disposition = "needs_owner"
                reason = "owner_decision_pending"
                gaps.append("owner_decision_pending")
            elif linked_resolution is not None and _issue_status(linked_resolution["labels"]) == "claimed":
                disposition = "in_flight_wp_pr"
                reason = "claimed_issue_branch"
            elif is_window or worktree_paths:
                disposition = "in_flight_wp_pr"
                reason = "recent_issue_branch"
            else:
                disposition = "superseded"
                reason = "stale_lane_no_open_pr"
                gaps.append("stale_lane_no_open_pr")
        elif linked_issue is None:
            if is_window or worktree_paths:
                disposition = "needs_owner"
                reason = "branch_no_linked_issue"
                gaps.append("branch_no_linked_issue")
            else:
                disposition = "superseded"
                reason = "stale_lane_no_open_pr"
                gaps.append("stale_lane_no_open_pr")
        else:
            # linked issue number has no live facts (unknown issue)
            if is_window:
                disposition = "needs_owner"
                reason = "linked_issue_unknown"
            else:
                disposition = "superseded"
                reason = "stale_lane_no_open_pr"
                gaps.append("stale_lane_no_open_pr")

        anchor = anchor_of(wp_res)
        if not non_programme and disposition != "superseded":
            if wp_res["status"] == "matched":
                if anchor is None:
                    gaps.append("no_anchor_issue")
            else:
                gaps.append("work_package_unassigned")
                if wp_res["status"] == "ambiguous":
                    gaps.append("work_package_ambiguous")
            if branch_info["convention"] != "wp_branch":
                gaps.append("legacy_branch_name")
        if open_prs_on_branch:
            gaps.append("branch_has_open_pr")
        gaps = sorted(set(gaps))
        created_ref = record.get("committed_at") or ""
        compliance, before_effective = _compliance(created_ref, gaps)
        row = {
            "key": f"branch:{name}",
            "kind": "branch",
            "number": linked_issue,
            "title": (linked_state or {}).get("title") or name,
            "branch": name,
            "state": (f"remote:{'in_window' if is_window else 'older'}" if record is not None else "local_only"),
            "committed_at": record.get("committed_at"),
            "age_hours": age_hours,
            "in_window": is_window,
            "ahead_of_main": record.get("ahead_of_main"),
            "merged_into_main": merged_into_main,
            "remote": True,
            "worktree": worktree_paths[0] if worktree_paths else None,
            "worktrees": worktree_paths,
            "project": project_res.get("project"),
            "project_status": project_res["status"],
            "project_signal": project_res.get("signal"),
            "project_candidates": project_res.get("candidates", []),
            "tranche": tranche,
            "work_package": wp_res.get("work_package"),
            "work_package_status": wp_res["status"],
            "work_package_signal": wp_res["signal"],
            "work_package_reason": wp_res.get("reason"),
            "work_package_candidates": wp_res.get("candidates")
            if wp_res.get("candidates")
            else [
                wp["id"]
                for wp in index["wps_by_project"].get(project_res.get("project") or "", [])
            ],
            "anchor_issue": anchor["number"] if anchor else None,
            "disposition": disposition,
            "disposition_reason": reason,
            "blocking_owner_decisions": blocking,
            "compliance": compliance,
            "created_before_effective": before_effective,
            "gaps": gaps,
            "linked": {
                "issue": linked_issue,
                "issue_state": state,
                "issue_closing_merged_prs": merged_prs,
                "open_pr": open_pr_by_branch[name]["number"] if name in open_pr_by_branch else None,
                "worktrees": worktree_paths,
                "contains": list(record.get("contains") or []),
            },
            "branch_convention": branch_info["convention"],
        }
        branch_rows[name] = row
        items.append(row)

    # local-only worktree branches (not on the remote) as branch items
    for worktree in sorted(worktrees, key=lambda w: str(w.get("path") or "")):
        branch = worktree.get("branch")
        if not isinstance(branch, str) or not branch or branch == "main":
            continue
        if branch in branch_rows or branch in open_pr_by_branch or branch in branch_by_name:
            continue
        branch_info = parse_branch_name(branch)
        linked_issue = branch_info.get("issue")
        linked_resolution = issue_resolution.get(linked_issue) if linked_issue is not None else None
        linked_state = fact_state(linked_issue) if linked_issue is not None else None
        linked_fact = issue_facts.get(str(linked_issue)) if linked_issue is not None else None
        if linked_resolution is not None:
            project_res = linked_resolution["project"]
            wp_res = linked_resolution["work_package"]
            tranche = linked_resolution["tranche"]
            blocking = linked_resolution["blocking"]
            linked_status = _issue_status(linked_resolution["labels"])
        elif linked_fact is not None:
            project_res = fact_project(linked_issue)
            wp_res = resolve_work_package(
                _labels(linked_fact), str(linked_fact.get("title") or ""), "", project_res.get("project"), index
            )
            project = project_res.get("project")
            tranche = index["projects"][project]["tranche"] if project in index["projects"] else None
            blocking = pending_decisions_for(index, project, wp_res.get("work_package"))
            linked_status = _issue_status(_labels(linked_fact))
        else:
            project_res = {
                "project": None,
                "status": "unmatched",
                "signal": None,
                "signals": [],
                "candidates": [],
                "reason": "branch_no_linked_issue" if linked_issue is None else "no_live_issue_fact",
            }
            wp_res = {
                "work_package": None,
                "status": "unmatched",
                "signal": None,
                "signals": [],
                "candidates": [],
                "reason": "no_work_package_signal",
                "detail": [],
            }
            tranche = None
            blocking = []
            linked_status = None
        state = linked_state.get("state") if linked_state else None
        merged_prs = merged_closing_prs(linked_issue) if linked_issue is not None else []
        committed = parse_ts(worktree.get("committed_at"))
        age_hours = round((collected_dt - committed).total_seconds() / 3600.0, 2) if committed else None
        is_stale = age_hours is not None and age_hours > stale_hours
        gaps: list[str] = ["local_only_branch"]
        if non_programme_branch(branch):
            disposition = "non_programme"
            reason = "automation_or_generated_branch"
            gaps = []
        elif linked_issue is not None and state == "CLOSED":
            disposition = "superseded"
            reason = "local_worktree_issue_closed"
            gaps.extend(["stale_branch_after_merge", "worktree_after_merge"])
        elif linked_issue is not None and state == "OPEN":
            if linked_status == "claimed":
                disposition = "in_flight_wp_pr"
                reason = "local_worktree_claimed_issue_branch"
            elif is_stale:
                disposition = "superseded"
                reason = "stale_lane_no_open_pr"
                gaps.append("stale_lane_no_open_pr")
            else:
                disposition = "needs_owner"
                reason = "local_worktree_unclaimed_issue"
        elif is_stale:
            disposition = "superseded"
            reason = "stale_lane_no_open_pr"
            gaps.append("stale_lane_no_open_pr")
        else:
            disposition = "needs_owner"
            reason = "branch_no_linked_issue"
            gaps.append("branch_no_linked_issue")
            if blocking:
                gaps.append("owner_decision_pending")
        anchor = anchor_of(wp_res)
        if not non_programme_branch(branch):
            if wp_res["status"] == "matched":
                if anchor is None:
                    gaps.append("no_anchor_issue")
            else:
                gaps.append("work_package_unassigned")
            if branch_info["convention"] != "wp_branch":
                gaps.append("legacy_branch_name")
        if project_res.get("signal") == "project_label_specific" and len(project_res.get("candidates") or []) > 1:
            gaps.append("project_labels_conflict")
        gaps = sorted(set(gaps))
        compliance, before_effective = _compliance(worktree.get("committed_at"), gaps)
        row = {
            "key": f"branch:{branch}",
            "kind": "branch",
            "number": linked_issue,
            "title": (linked_state or {}).get("title") or branch,
            "branch": branch,
            "state": "local_only",
            "committed_at": worktree.get("committed_at"),
            "age_hours": age_hours,
            "in_window": False,
            "ahead_of_main": None,
            "merged_into_main": False,
            "remote": False,
            "worktree": str(worktree.get("path") or ""),
            "worktrees": [str(worktree.get("path") or "")],
            "project": project_res.get("project"),
            "project_status": project_res["status"],
            "project_signal": project_res.get("signal"),
            "project_candidates": project_res.get("candidates", []),
            "tranche": tranche,
            "work_package": wp_res.get("work_package"),
            "work_package_status": wp_res["status"],
            "work_package_signal": wp_res["signal"],
            "work_package_reason": wp_res.get("reason"),
            "work_package_candidates": wp_res.get("candidates")
            if wp_res.get("candidates")
            else [
                wp["id"]
                for wp in index["wps_by_project"].get(project_res.get("project") or "", [])
            ],
            "anchor_issue": anchor["number"] if anchor else None,
            "disposition": disposition,
            "disposition_reason": reason,
            "blocking_owner_decisions": blocking,
            "compliance": compliance,
            "created_before_effective": before_effective,
            "gaps": gaps,
            "linked": {
                "issue": linked_issue,
                "issue_state": state,
                "issue_closing_merged_prs": merged_prs,
                "open_pr": None,
                "worktrees": [str(worktree.get("path") or "")],
                "contains": [],
            },
            "branch_convention": branch_info["convention"],
        }
        branch_rows[branch] = row
        items.append(row)

    # ---- duplicate / overlap groups (list c)
    duplicate_groups: list[dict[str, Any]] = []
    active_items = [row for row in items if row["disposition"] != "superseded" and row["disposition"] != "non_programme"]
    # exact work-package duplicates among active PRs (one PR per work package)
    by_wp: dict[str, list[dict[str, Any]]] = {}
    for row in active_items:
        if row["kind"] == "pr" and row.get("work_package"):
            by_wp.setdefault(row["work_package"], []).append(row)
    for wp_id, rows in sorted(by_wp.items()):
        if len(rows) > 1:
            duplicate_groups.append(
                {
                    "kind": "duplicate_work_package_pr",
                    "work_package": wp_id,
                    "summary": f"{len(rows)} active PRs name work package {wp_id} (one PR per work package is refused as duplicate_work_package_pr)",
                    "members": [
                        {"key": r["key"], "kind": r["kind"], "number": r["number"], "branch": r["branch"], "disposition": r["disposition"]}
                        for r in sorted(rows, key=lambda r: r["key"])
                    ],
                }
            )
    # ancestry: a branch contains another active branch's tip
    active_branch_key: dict[str, str] = {}
    for row in items:
        if row["kind"] == "pr" and row.get("branch"):
            active_branch_key[row["branch"]] = row["key"]
        elif row["kind"] == "branch":
            active_branch_key[row["branch"]] = row["key"]
    parent: dict[str, str] = {}

    def find(x: str) -> str:
        while parent.get(x, x) != x:
            parent[x] = parent.get(parent[x], parent[x])
            x = parent[x]
        return x

    def union(a: str, b: str) -> None:
        ra, rb = find(a), find(b)
        if ra != rb:
            parent[rb] = ra

    for record in branches:
        name = str(record.get("name") or "")
        for other in record.get("contains") or []:
            if not isinstance(other, str):
                continue
            a = active_branch_key.get(name)
            b = active_branch_key.get(other)
            if not a or not b or a == b:
                continue
            # both ends must be active items (not superseded / non_programme)
            roles = {row["key"]: row for row in items}
            if roles[a]["disposition"] in ("superseded", "non_programme") or roles[b]["disposition"] in ("superseded", "non_programme"):
                continue
            union(a, b)
    components: dict[str, list[str]] = {}
    for key in sorted(set(parent) | set(parent.values())):
        components.setdefault(find(key), []).append(key)
    for root, keys in sorted(components.items(), key=lambda kv: sorted(kv[1])):
        if len(keys) > 1:
            members = sorted(set(keys))
            by_key = {row["key"]: row for row in items}
            duplicate_groups.append(
                {
                    "kind": "branch_contains_open_lane",
                    "work_package": None,
                    "summary": f"{len(members)} active branches/PRs carry the same commits (one branch tip is an ancestor of the other)",
                    "members": [
                        {
                            "key": key,
                            "kind": by_key[key]["kind"],
                            "number": by_key[key]["number"],
                            "branch": by_key[key]["branch"],
                            "disposition": by_key[key]["disposition"],
                        }
                        for key in members
                    ],
                }
            )
    # branch reused by multiple PRs and PR overlapping merged closures
    for pr_number, row in sorted(pr_items.items()):
        prior = row.get("prior_branch_prs") or []
        if prior:
            prior_numbers = [p["number"] for p in prior if p.get("number") is not None]
            duplicate_groups.append(
                {
                    "kind": "branch_reused_by_multiple_prs",
                    "work_package": row.get("work_package"),
                    "summary": f"PR #{pr_number} reuses branch {row.get('branch')} that already carried PR(s) {prior_numbers}",
                    "members": [
                        {"key": f"pr:{pr_number}", "kind": "pr", "number": pr_number, "branch": row.get("branch"), "disposition": row["disposition"]}
                    ],
                    "prior_prs": prior_numbers,
                }
            )
        merged_closed = [c for c in row.get("closes_summary") or [] if c.get("closed_by_merged_prs")]
        if merged_closed:
            duplicate_groups.append(
                {
                    "kind": "pr_overlaps_closed_issue_delivery",
                    "work_package": row.get("work_package"),
                    "summary": f"PR #{pr_number} closes {len(merged_closed)} issue(s) already closed by a merged PR: "
                    + ", ".join(f"#{c['issue']} (PR {', '.join(str(x) for x in c['closed_by_merged_prs'])})" for c in merged_closed),
                    "members": [
                        {"key": f"pr:{pr_number}", "kind": "pr", "number": pr_number, "branch": row.get("branch"), "disposition": row["disposition"]}
                    ],
                }
            )

    # ---- list (a): PRs to reterm/relabel as WP PRs
    reterm: list[dict[str, Any]] = []
    for row in sorted([r for r in items if r["kind"] == "pr"], key=lambda r: r["number"]):
        if row["disposition"] == "non_programme":
            continue
        changes: list[str] = []
        anchor = anchor_by_wp.get(row["work_package"]) if row["work_package"] else None
        if row["work_package"]:
            changes.append("label work-package and carry wp:<uuid> for the assigned work package")
            if anchor is not None:
                changes.append(
                    f"make the PR close the work-package anchor issue #{anchor['number']} (Closes #{anchor['number']})"
                )
            else:
                changes.append(
                    f"no anchor issue exists for this work package yet ({anchored_wp_count} of {total_wps} anchored) — create the anchor issue and close it"
                )
        else:
            changes.append("assign the work package from the A3 project candidates (or record a new WP) before reterming")
        if row["branch_convention"] != "wp_branch":
            changes.append("rename the legacy issue/<n>-slug branch to wp/<project-key>-<wp8>-<slug> once the anchor migrates")
        changes.append(
            "reterm the PR title to the readable work-package convention "
            "(T<tranche> - <TrancheName> - <KEY> - <ProjectName> - WP<n> - <WPName> - <deliverable> - <wp8>)"
        )
        if len(row.get("closes") or []) > 1:
            changes.append("keep the work-package PR closing the anchor plus the nested task issues")
        reterm.append(
            {
                "pr": row["number"],
                "key": row["key"],
                "branch": row["branch"],
                "title": row["title"],
                "project": row["project"],
                "tranche": row["tranche"],
                "work_package": row["work_package"],
                "disposition": row["disposition"],
                "closes": row.get("closes") or [],
                "gaps": row["gaps"],
                "recommended_changes": changes,
            }
        )

    # ---- list (b): issues needing an anchor or rework
    need_anchor: list[dict[str, Any]] = []
    for row in sorted([r for r in items if r["kind"] == "issue"], key=lambda r: r["number"]):
        if not row["gaps"]:
            continue
        actions: list[str] = []
        gap = set(row["gaps"])
        if "project_ambiguous" in gap:
            actions.append(f"resolve conflicting project labels with the owner (candidates: {', '.join(row['project_candidates'])})")
        if "project_labels_conflict" in gap:
            actions.append(f"drop the legacy tranche-style project label (candidates: {', '.join(row['project_candidates'])}; resolved {row['project']})")
        if "project_unmatched" in gap:
            actions.append("assign a project-key label from the A3 plan")
        if "work_package_unassigned" in gap:
            actions.append(
                f"assign an A3 work package of project {row['project']} from candidates "
                f"({len(row['work_package_candidates'])} listed) or record a new WP"
            )
        if "no_anchor_issue" in gap:
            anchor = anchor_by_wp.get(row.get("work_package") or "")
            if anchor is not None:
                actions.append(f"attach to the work package's anchor issue #{anchor['number']}")
            else:
                actions.append(
                    f"no anchor issue exists for this work package yet ({anchored_wp_count} of {total_wps} anchored) — create the anchor issue"
                )
        if "no_wp_label" in gap:
            actions.append("add the wp:<uuid> label once the WP is assigned")
        if "missing_milestone" in gap:
            actions.append(f"set milestone T{row['tranche']}")
        if "milestone_mismatch" in gap:
            actions.append(f"set milestone T{row['tranche']} (was {row.get('milestone')})")
        if "programme_tranche_mismatch" in gap:
            actions.append(f"fix the Programme Tranche to {row['tranche']}")
        if "issue_not_ready" in gap:
            actions.append("rework the body to the DoR contract (status:not-ready)")
        if "claimed_without_branch" in gap:
            actions.append("resume the claim with a branch or release the claim")
        if "owner_decision_pending" in gap:
            actions.append(f"owner decides {', '.join(row['blocking_owner_decisions'])}")
        issue_anchor = anchor_by_wp.get(row.get("work_package") or "") if row.get("work_package") else None
        need_anchor.append(
            {
                "issue": row["number"],
                "key": row["key"],
                "title": row["title"],
                "branch": row["branch"],
                "state": row["state"],
                "project": row["project"],
                "tranche": row["tranche"],
                "work_package": row["work_package"],
                "anchor": issue_anchor["number"] if issue_anchor is not None else "missing",
                "disposition": row["disposition"],
                "gaps": row["gaps"],
                "recommended_actions": actions,
            }
        )

    # ---- list (d): stale/superseded lanes + stale claims
    stale: list[dict[str, Any]] = []
    for row in items:
        if row["kind"] == "branch" and row["disposition"] == "superseded":
            stale.append(
                {
                    "key": row["key"],
                    "kind": "branch",
                    "branch": row["branch"],
                    "remote": row["remote"],
                    "reason": row["disposition_reason"],
                    "committed_at": row.get("committed_at"),
                    "age_hours": row.get("age_hours"),
                    "ahead_of_main": row.get("ahead_of_main"),
                    "merged_into_main": row.get("merged_into_main"),
                    "linked_issue": (row.get("linked") or {}).get("issue"),
                    "linked_issue_state": (row.get("linked") or {}).get("issue_state"),
                    "worktree": row.get("worktree"),
                    "gaps": row["gaps"],
                }
            )
        elif row["kind"] == "issue" and row["disposition"] == "superseded":
            stale.append(
                {
                    "key": row["key"],
                    "kind": "issue",
                    "issue": row["number"],
                    "title": row["title"],
                    "reason": row["disposition_reason"],
                    "state": row["state"],
                    "project": row["project"],
                    "tranche": row["tranche"],
                    "gaps": row["gaps"],
                }
            )
    stale.sort(key=lambda r: (0 if r["kind"] == "issue" else 1, str(r.get("branch") or r.get("issue") or "")))

    # ---- list (e): unmatched items needing owner decision
    unmatched: list[dict[str, Any]] = []
    for row in items:
        category = None
        if row["disposition"] == "needs_owner":
            if row.get("disposition_reason") == "multi_project_batch":
                category = "multi_project_batch"
            elif row.get("disposition_reason") == "owner_decision_pending":
                category = "owner_decision_pending"
            elif row.get("project_status") in ("ambiguous", "unmatched"):
                category = "project_ambiguous" if row["project_status"] == "ambiguous" else "project_unmatched"
            elif row.get("disposition_reason") == "branch_no_linked_issue":
                category = "branch_without_issue"
            else:
                category = row.get("disposition_reason") or "needs_owner"
        elif row["kind"] in ("pr", "issue", "branch") and row.get("work_package_status") != "matched":
            if row["disposition"] in ("superseded", "non_programme"):
                continue
            if row.get("project"):
                category = "work_package_unassigned"
        if category is None:
            continue
        entry: dict[str, Any] = {
            "key": row["key"],
            "kind": row["kind"],
            "number": row.get("number"),
            "branch": row.get("branch"),
            "title": row.get("title"),
            "category": category,
            "disposition": row["disposition"],
            "project": row.get("project"),
            "tranche": row.get("tranche"),
            "work_package": row.get("work_package"),
            "work_package_candidates": row.get("work_package_candidates") or [],
            "blocking_owner_decisions": row.get("blocking_owner_decisions") or [],
            "gaps": row["gaps"],
        }
        if category == "project_ambiguous":
            entry["project_candidates"] = row.get("project_candidates") or []
        if category == "multi_project_batch":
            entry["closed_issue_projects"] = row.get("closed_issue_projects") or []
        if category == "work_package_unassigned":
            entry["question"] = (
                f"which A3 work package of {row.get('project')} (tranche {row.get('tranche')}) does this deliver, "
                "or is a new work package recorded?"
            )
        elif category == "owner_decision_pending":
            entry["question"] = f"owner decision(s) {', '.join(row.get('blocking_owner_decisions') or [])} block this item"
        elif category == "multi_project_batch":
            entry["question"] = "this PR closes issues across several projects — split into one work-package PR per project or record the batch as one work package with an owner"
        elif category == "project_ambiguous":
            entry["question"] = "which project key governs this item? (candidates listed)"
        elif category == "project_unmatched":
            entry["question"] = "which A3 project does this item belong to?"
        elif category == "branch_without_issue":
            entry["question"] = "which issue/work package does this lane deliver? link an issue or retire the lane"
        unmatched.append(entry)
    unmatched.sort(key=lambda r: r["key"])

    # ---- summary
    def count_by(rows: Iterable[dict[str, Any]], field: str) -> dict[str, int]:
        counts: dict[str, int] = {}
        for row in rows:
            value = row.get(field)
            key = str(value) if value is not None else "null"
            counts[key] = counts.get(key, 0) + 1
        return {k: counts[k] for k in sorted(counts)}

    gap_counts: dict[str, int] = {}
    for row in items:
        for code in row.get("gaps") or []:
            gap_counts[code] = gap_counts.get(code, 0) + 1
    gap_counts = {k: gap_counts[k] for k in sorted(gap_counts)}

    dispositions = {name: 0 for name in DISPOSITIONS}
    for row in items:
        if row["disposition"] in dispositions:
            dispositions[row["disposition"]] += 1
    compliance_counts = {"compliant": 0, "grandfathered": 0, "non_compliant": 0}
    for row in items:
        compliance_counts[row["compliance"]] = compliance_counts.get(row["compliance"], 0) + 1
    project_resolution = {"matched": 0, "ambiguous": 0, "unmatched": 0}
    wp_resolution = {"matched": 0, "ambiguous": 0, "unmatched": 0}
    for row in items:
        if row.get("project_status") in project_resolution:
            project_resolution[row["project_status"]] += 1
        if row.get("work_package_status") in wp_resolution:
            wp_resolution[row["work_package_status"]] += 1

    # anchored work packages: any item whose wp label/identity names an A3 WP id
    anchored_wps: dict[str, list[str]] = {}
    for row in items:
        if row.get("work_package") and row["work_package_status"] == "matched":
            anchored_wps.setdefault(row["work_package"], []).append(row["key"])
    a3_work_packages: list[dict[str, Any]] = []
    for wid in index["wps_order"]:
        wp = index["wps"][wid]
        proj = index["projects"].get(wp["project_key"], {})
        anchor = anchor_by_wp.get(wid)
        a3_work_packages.append(
            {
                "id": wid,
                "project_key": wp["project_key"],
                "tranche": proj.get("tranche"),
                "title": wp["title"],
                "outputs": list(wp["outputs"]),
                "status": wp["status"],
                "anchor_issue": anchor["number"] if anchor else None,
                "anchor_state": anchor["state"] if anchor else None,
                "anchor_gaps": anchor["gaps"] if anchor else [],
                "delivery_prs": [],
                "in_flight_items": sorted(anchored_wps.get(wid, [])),
            }
        )
    a3_work_packages.sort(key=lambda w: (w["project_key"], w["tranche"] if w["tranche"] is not None else 99, w["title"], w["id"]))
    anchored = sum(1 for wp in a3_work_packages if wp["anchor_issue"] or wp["delivery_prs"])
    a3_tranches = []
    for number in sorted(index["tranches"]):
        tranche = index["tranches"][number]
        a3_tranches.append(
            {
                "number": number,
                "name": tranche["name"],
                "state": tranche["state"],
                "projects": sorted(
                    key for key, project in index["projects"].items() if project["tranche"] == number
                ),
                "work_packages": sum(
                    1 for wp in a3_work_packages if wp["tranche"] == number
                ),
            }
        )

    live_record = snapshot.get("live_record") if isinstance(snapshot.get("live_record"), dict) else {}
    live_projects = live_record.get("project_tranches") if isinstance(live_record.get("project_tranches"), dict) else {}
    live_diff = sorted(
        key
        for key, project in index["projects"].items()
        if key in live_projects and live_projects[key] is not None and live_projects[key] != project["tranche"]
    )
    live_only_projects = sorted(set(live_projects) - set(index["projects"])) if live_projects else []
    live_record_drift = {
        "live_projects": live_record.get("projects"),
        "a3_projects": len(index["projects"]),
        "live_tranches": live_record.get("tranches"),
        "a3_tranches": len(index["tranches"]),
        "live_work_packages": live_record.get("work_packages"),
        "a3_work_packages": len(a3_work_packages),
        "projects_with_tranche_difference": live_diff,
        "projects_with_tranche_difference_count": len(live_diff),
        "projects_only_in_live": live_only_projects,
        "live_record_snapshot": live_record.get("source") or "docs/design/data/programme.json + msp.json",
        "note": "the committed programme record the live hierarchy gate reads still carries the pre-A3 83 projects / 18 tranches / 54 work packages; the A3 re-baseline (80 projects / 14 tranches / 294 work packages) is not yet recorded (A4 owner acceptance unsigned)",
    }

    lists = {
        "a_reterm_as_wp_pr": reterm,
        "b_need_anchor_or_rework": need_anchor,
        "c_duplicate_wp_or_lane": duplicate_groups,
        "d_stale_superseded_lanes": stale,
        "e_unmatched_needs_owner": unmatched,
    }

    summary = {
        "inventory": {
            "open_prs": len(open_prs),
            "open_unit_issues_total": snapshot.get("open_unit_total"),
            "open_issues_total": snapshot.get("open_issue_total"),
            "issues_in_scope": len(open_issues),
            "claimed_issues": sum(1 for r in items if r["kind"] == "issue" and r["state"] == "claimed"),
            "recent_created_unit_issues": snapshot.get("recent_created_unit_issues"),
            "remote_branches_total": len(branches),
            "remote_branches_in_window": sum(1 for b in branches if b.get("in_window")),
            "branch_items": sum(1 for r in items if r["kind"] == "branch" and r.get("remote")),
            "local_only_worktree_branches": sum(1 for r in items if r["kind"] == "branch" and not r.get("remote")),
            "worktrees": len(worktrees),
            "worktrees_in_repo": sum(1 for w in worktrees if w.get("in_repo")),
            "rescue_archive_branches": (snapshot.get("excluded_branches") or {}).get("rescue_archive", 0),
            "gh_readonly_queue_branches": (snapshot.get("excluded_branches") or {}).get("gh_readonly_queue", 0),
        },
        "a3": {
            "projects": len(index["projects"]),
            "tranches": len(index["tranches"]),
            "work_packages": len(a3_work_packages),
            "work_packages_anchored": anchored,
            "work_packages_without_anchor": len(a3_work_packages) - anchored,
            "anchor_issues_total": len(raw_anchors),
            "anchor_issues_compliant": compliant_anchor_count,
            "anchor_issues_unlinked": len(unlinked_anchors),
            "anchor_gap_counts": count_by(
                [{"gap": gap} for anchor in anchor_by_wp.values() for gap in anchor["gaps"]], "gap"
            ),
            "typed_project_needs_edges": index["typed_project_needs_edges"],
            "typed_wbs_needs_edges": index["typed_wbs_needs_edges"],
            "owner_decisions_pending": sum(
                1 for od in index["owner_decisions"] if od["status"] == "pending-owner"
            ),
        },
        "items_total": len(items),
        "items_by_kind": count_by(items, "kind"),
        "dispositions": dispositions,
        "compliance": compliance_counts,
        "project_resolution": project_resolution,
        "work_package_resolution": wp_resolution,
        "gap_counts": gap_counts,
        "list_counts": {
            "a_reterm_as_wp_pr": len(reterm),
            "b_need_anchor_or_rework": len(need_anchor),
            "c_duplicate_wp_or_lane": len(duplicate_groups),
            "d_stale_superseded_lanes": len(stale),
            "e_unmatched_needs_owner": len(unmatched),
        },
        "live_record_drift": live_record_drift,
    }

    report = {
        "schema": SCHEMA,
        "generated_at": collected_at,
        "generated_from": "snapshot only (deterministic; no clock, network or filesystem)",
        "repository": snapshot.get("repository") or DEFAULT_REPO,
        "effective_since": snapshot.get("effective_since") or EFFECTIVE_SINCE_TS,
        "window_hours": window_hours,
        "stale_hours": stale_hours,
        "inputs": {
            "plan": {
                "path": plan_path,
                "sha256": sha256_file(plan_path) if plan_path and Path(plan_path).exists() else None,
                "projects": len(index["projects"]),
                "tranches": len(index["tranches"]),
                "work_packages": len(a3_work_packages),
                "typed_project_needs_edges": index["typed_project_needs_edges"],
                "typed_wbs_needs_edges": index["typed_wbs_needs_edges"],
                "owner_decisions_pending": summary["a3"]["owner_decisions_pending"],
            },
            "snapshot": {
                "path": snapshot_path,
                "sha256": sha256_file(snapshot_path) if snapshot_path and Path(snapshot_path).exists() else None,
                "schema": snapshot.get("schema"),
                "collected_at": collected_at,
                "main_sha": snapshot.get("main_sha"),
            },
        },
        "scope": {
            "open_issues": "open unit issues with status:claimed, or created inside the window, or closed by an open PR",
            "branches": "remote branches in the window, or head of an open PR, or tied to an open claimed issue, or checked out in a worktree; all other non-rescue remote branches are listed and classified",
            "worktrees": "local worktrees; branches only present locally are branch items with remote=false",
            "item_rows": "pr, issue and branch; a branch with an open PR is represented by its PR row",
            "a3_plan": "docs/plans/architecture/a3-remediation-plan.json is the target lineage; the committed record drift is reported separately",
        },
        "summary": summary,
        "items": sorted(
            items,
            key=lambda r: (
                0 if r["kind"] == "pr" else 1 if r["kind"] == "issue" else 2,
                int(r["number"]) if isinstance(r.get("number"), int) else 0,
                str(r.get("branch") or ""),
            ),
        ),
        "lists": lists,
        "a3_work_packages": a3_work_packages,
        "a3_tranches": a3_tranches,
        "anchor_issues_unlinked": unlinked_anchors,
        "owner_decisions": index["owner_decisions"],
    }
    return report


def non_programme_branch(name: str) -> bool:
    return _is_non_programme_branch(name or "")


# --------------------------------------------------------------------------- collector


def collect_command_plan(repo: str = DEFAULT_REPO) -> list[list[str]]:
    """The exact command templates `--collect` uses (every one read-only)."""
    return [
        ["gh", "pr", "list", "--state", "open", "--limit", "500", "--json",
         "number,title,headRefName,baseRefName,isDraft,createdAt,updatedAt,labels,body,closingIssuesReferences"],
        ["gh", "pr", "list", "--state", "all", "--limit", "3000", "--json",
         "number,state,headRefName,mergedAt,createdAt"],
        ["gh", "issue", "list", "--state", "open", "--limit", "500", "--json",
         "number,title,state,labels,milestone,createdAt,updatedAt,body"],
        ["gh", "issue", "list", "--state", "all", "--label", "work-package", "--limit", "500", "--json",
         "number,title,state,labels,milestone,createdAt,updatedAt"],
        ["gh", "api", "graphql", "-f", "query=<issue facts for referenced issue numbers>"],
        ["git", "rev-parse", "origin/main"],
        ["git", "for-each-ref", "--format=...", "refs/remotes/origin"],
        ["git", "rev-list", "--count", "origin/main..origin/<branch>"],
        ["git", "merge-base", "--is-ancestor", "origin/<branch>", "origin/main"],
        ["git", "worktree", "list", "--porcelain"],
    ]


def _normalise_gh_labels(item: dict) -> list[str]:
    return _labels(item)


def _lower_github_issue(fact: dict) -> dict[str, Any]:
    labels = fact.get("labels")
    if isinstance(labels, dict):
        labels = labels.get("nodes") or []
    milestone = fact.get("milestone")
    closing = (fact.get("closedByPullRequestsReferences") or {}).get("nodes") or []
    return {
        "number": fact.get("number"),
        "state": str(fact.get("state") or "").upper(),
        "state_reason": str(fact.get("stateReason") or "").strip().lower().replace("-", "_") or None,
        "closed_at": fact.get("closedAt"),
        "title": fact.get("title"),
        "labels": _normalise_gh_labels({"labels": labels or []}),
        "milestone": milestone.get("title") if isinstance(milestone, dict) else milestone,
        "closing_prs": [
            {
                "number": pr.get("number"),
                "state": str(pr.get("state") or "").upper(),
                "merged_at": pr.get("mergedAt"),
            }
            for pr in closing
            if isinstance(pr, dict)
        ],
    }


MISSING_ISSUE_FACT = {
    "state": None,
    "state_reason": None,
    "closed_at": None,
    "title": None,
    "labels": [],
    "milestone": None,
    "closing_prs": [],
    "missing": True,
}


def _fetch_issue_facts(
    repo: str,
    numbers: list[int],
    runner: Callable[[list[str]], str] | None,
    batch_size: int = 25,
) -> dict[str, dict[str, Any]]:
    """Read-only GraphQL fetch of referenced issue facts, batched; individual fallback on error."""
    facts: dict[str, dict[str, Any]] = {}
    unique = sorted({int(n) for n in numbers})
    if not unique:
        return facts
    owner, name = repo.split("/", 1)
    selection = (
        "number state stateReason closedAt title labels(first:30){nodes{name}} "
        "milestone{title} closedByPullRequestsReferences(first:10){nodes{number state mergedAt}}"
    )
    query_batch = (
        "query($owner:String!,$name:String!,$n0:Int!,$n1:Int!,$n2:Int!,$n3:Int!,$n4:Int!){"
        "repository(owner:$owner,name:$name){"
        + " ".join(f"i{i}: issue(number:$n{i}){{{selection}}}" for i in range(5))
        + "}}"
    )
    query_one = (
        "query($owner:String!,$name:String!,$n:Int!){repository(owner:$owner,name:$name){"
        + "issue(number:$n){" + selection + "}}}"
    )

    def fetch_one(number: int) -> dict[str, Any]:
        argv = [
            "gh", "api", "graphql",
            "-f", f"query={query_one}",
            "-F", f"owner={owner}",
            "-F", f"name={name}",
            "-F", f"n={number}",
        ]
        try:
            out = guarded_run(argv, runner)
        except GuardError:
            raise
        except RuntimeError:
            return dict(MISSING_ISSUE_FACT, number=number)
        data = json.loads(out)
        issue = (((data or {}).get("data") or {}).get("repository") or {}).get("issue")
        if isinstance(issue, dict):
            return _lower_github_issue(issue)
        return dict(MISSING_ISSUE_FACT, number=number)

    index = 0
    while index < len(unique):
        chunk = unique[index : index + 5]
        if len(chunk) == 5:
            argv = [
                "gh", "api", "graphql",
                "-f", f"query={query_batch}",
                "-F", f"owner={owner}",
                "-F", f"name={name}",
            ] + [arg for i, number in enumerate(chunk) for arg in ("-F", f"n{i}={number}")]
            try:
                out = guarded_run(argv, runner)
                data = json.loads(out)
                repo_data = (((data or {}).get("data") or {}).get("repository") or {})
                ok = True
                for i, number in enumerate(chunk):
                    issue = repo_data.get(f"i{i}")
                    if isinstance(issue, dict) and issue.get("number") is not None:
                        facts[str(number)] = _lower_github_issue(issue)
                    else:
                        ok = False
                if ok:
                    index += 5
                    continue
            except (RuntimeError, GuardError, json.JSONDecodeError):
                pass
        for number in chunk:
            facts[str(number)] = fetch_one(number)
        index += len(chunk)
    return facts


def _git_lines(argv: list[str], runner: Callable[[list[str]], str] | None) -> list[str]:
    return guarded_run(argv, runner).splitlines()


def collect_snapshot(
    plan_path: str | Path = DEFAULT_PLAN,
    repo: str = DEFAULT_REPO,
    repo_root: str = ".",
    window_hours: int = DEFAULT_WINDOW_HOURS,
    stale_hours: int = DEFAULT_STALE_HOURS,
    runner: Callable[[list[str]], str] | None = None,
    now: dt.datetime | None = None,
) -> dict[str, Any]:
    """Collect the in-flight snapshot (read-only). Run `git fetch origin --prune` first."""
    root = str(repo_root)
    current = (now or dt.datetime.now(dt.timezone.utc)).astimezone(dt.timezone.utc)
    collected_at = iso_utc(current)
    cutoff = current - dt.timedelta(hours=window_hours)

    def git(*args: str) -> str:
        return guarded_run(["git", "-C", root, *args], runner)

    main_sha = git("rev-parse", "origin/main").strip()

    # open PRs
    raw_prs = json.loads(
        guarded_run(
            ["gh", "pr", "list", "--state", "open", "--limit", "500", "--json",
             "number,title,headRefName,baseRefName,isDraft,createdAt,updatedAt,labels,body,closingIssuesReferences"],
            runner,
        ) or "[]"
    )
    open_prs: list[dict[str, Any]] = []
    for pr in raw_prs:
        closing = pr.get("closingIssuesReferences") or []
        open_prs.append(
            {
                "number": int(pr["number"]),
                "title": pr.get("title") or "",
                "head_ref": pr.get("headRefName") or "",
                "base_ref": pr.get("baseRefName") or "main",
                "is_draft": bool(pr.get("isDraft")),
                "created_at": pr.get("createdAt"),
                "updated_at": pr.get("updatedAt"),
                "labels": _normalise_gh_labels(pr),
                "body": _redact_home_paths(pr.get("body") or ""),
                "closing_issue_numbers": sorted(
                    {int(r["number"]) for r in closing if isinstance(r, dict) and r.get("number") is not None}
                ),
            }
        )
    open_prs.sort(key=lambda p: p["number"])

    # all PRs by head branch (for branch reuse / superseded detection)
    raw_all_prs = json.loads(
        guarded_run(
            ["gh", "pr", "list", "--state", "all", "--limit", "3000", "--json",
             "number,state,headRefName,mergedAt,createdAt"],
            runner,
        ) or "[]"
    )
    prs_by_head: dict[str, list[dict[str, Any]]] = {}
    for pr in raw_all_prs:
        head = pr.get("headRefName") or ""
        if not head:
            continue
        prs_by_head.setdefault(head, []).append(
            {
                "number": int(pr["number"]) if pr.get("number") is not None else None,
                "state": str(pr.get("state") or "").upper(),
                "merged_at": pr.get("mergedAt"),
                "created_at": pr.get("createdAt"),
            }
        )

    # open issues
    raw_issues = json.loads(
        guarded_run(
            ["gh", "issue", "list", "--state", "open", "--limit", "500", "--json",
             "number,title,state,labels,milestone,createdAt,updatedAt,body"],
            runner,
        ) or "[]"
    )
    open_issue_total = len(raw_issues)
    open_unit_total = sum(1 for item in raw_issues if "unit" in _normalise_gh_labels(item))
    open_pr_closes = {n for pr in open_prs for n in pr["closing_issue_numbers"]}
    recent_created = 0
    open_issues: list[dict[str, Any]] = []
    for item in raw_issues:
        labels = _normalise_gh_labels(item)
        if "unit" not in labels:
            continue
        created = parse_ts(item.get("createdAt"))
        recent = created is not None and created >= cutoff
        claimed = "status:claimed" in labels
        number = int(item.get("number"))
        if recent:
            recent_created += 1
        if not (claimed or recent or number in open_pr_closes):
            continue
        milestone = item.get("milestone")
        open_issues.append(
            {
                "number": number,
                "title": item.get("title") or "",
                "state": str(item.get("state") or "OPEN").upper(),
                "labels": labels,
                "milestone": milestone.get("title") if isinstance(milestone, dict) else milestone,
                "created_at": item.get("createdAt"),
                "updated_at": item.get("updatedAt"),
                "body": _redact_home_paths(item.get("body") or ""),
            }
        )
    open_issues.sort(key=lambda i: i["number"])
    open_issue_by_number = {i["number"]: i for i in open_issues}

    # work-package anchor issues (ADR 0043: label work-package + wp:<uuid> + project key)
    raw_anchors = json.loads(
        guarded_run(
            ["gh", "issue", "list", "--state", "all", "--label", "work-package", "--limit", "500", "--json",
             "number,title,state,labels,milestone,createdAt,updatedAt"],
            runner,
        ) or "[]"
    )
    work_package_anchors: list[dict[str, Any]] = []
    for item in raw_anchors:
        milestone = item.get("milestone")
        work_package_anchors.append(
            {
                "number": int(item.get("number")),
                "title": item.get("title") or "",
                "state": str(item.get("state") or "OPEN").upper(),
                "labels": _normalise_gh_labels(item),
                "milestone": milestone.get("title") if isinstance(milestone, dict) else milestone,
                "created_at": item.get("createdAt"),
                "updated_at": item.get("updatedAt"),
            }
        )
    work_package_anchors.sort(key=lambda a: a["number"])

    # remote branches
    ref_lines = _git_lines(
        ["git", "-C", root, "for-each-ref",
         "--format=%(refname:short)\t%(objectname)\t%(committerdate:unix)\t%(committerdate:iso8601)",
         "refs/remotes/origin"],
        runner,
    )
    worktrees = _collect_worktrees(git, root)
    worktree_by_branch = {w["branch"]: w["path"] for w in worktrees if w.get("branch")}

    branches: list[dict[str, Any]] = []
    excluded_rescue = 0
    excluded_queue = 0
    for line in ref_lines:
        parts = line.split("\t")
        if len(parts) < 4:
            continue
        ref, sha, unix, iso = parts[0], parts[1], parts[2], parts[3]
        name = ref[len("origin/"):] if ref.startswith("origin/") else ref
        if name in ("origin", "HEAD", "") or name == "origin/HEAD":
            continue
        if name == "main":
            continue
        if name.startswith("rescue/"):
            excluded_rescue += 1
            continue
        if name.startswith("gh-readonly-queue/"):
            excluded_queue += 1
            continue
        try:
            stamp = dt.datetime.fromtimestamp(int(unix), tz=dt.timezone.utc)
        except (ValueError, OSError):
            stamp = parse_ts(iso)
        in_window = stamp is not None and stamp >= cutoff
        linked_info = parse_branch_name(name)
        merged_into_main = False
        try:
            git("merge-base", "--is-ancestor", f"origin/{name}", "origin/main")
            merged_into_main = True
        except RuntimeError:
            merged_into_main = False
        branches.append(
            {
                "name": name,
                "sha": sha,
                "committed_at": iso_utc(stamp),
                "committed_unix": int(unix) if unix.isdigit() else None,
                "in_window": in_window,
                "ahead_of_main": None,
                "merged_into_main": merged_into_main,
                "linked_issue": linked_info.get("issue"),
                "linked_prs": sorted(
                    prs_by_head.get(name, []),
                    key=lambda p: (p.get("number") is None, p.get("number") or 0),
                ),
                "worktree": worktree_by_branch.get(name),
            }
        )
    branches.sort(key=lambda b: b["name"])

    # contains relations among selected branches (active candidates: in window, open PR, claimed issue, worktree)
    claimed_numbers = {
        i["number"] for i in open_issues if "status:claimed" in i["labels"]
    }
    open_pr_heads = {pr["head_ref"] for pr in open_prs}
    selected_names = {
        b["name"]
        for b in branches
        if b["in_window"]
        or b["name"] in open_pr_heads
        or (b.get("linked_issue") in claimed_numbers)
        or b.get("worktree")
        or (b.get("linked_issue") and b["linked_issue"] in open_issue_by_number)
    }
    selected_shas = {b["sha"]: b["name"] for b in branches if b["name"] in selected_names}
    contains: dict[str, list[str]] = {name: [] for name in selected_names}
    for branch in branches:
        if branch["name"] not in selected_names:
            continue
        tip = branch["sha"]
        argv = ["git", "-C", root, "rev-list", f"origin/{branch['name']}", "--not", "origin/main"]
        try:
            shas = set(guarded_run(argv, runner).splitlines())
            branch["ahead_of_main"] = len(shas)
            contains[branch["name"]] = sorted(
                other for sha, other in selected_shas.items() if other != branch["name"] and sha in shas
            )
        except (RuntimeError, GuardError):
            branch["ahead_of_main"] = None
            contains[branch["name"]] = []
    for branch in branches:
        branch["contains"] = contains.get(branch["name"], [])
        branch["selected"] = branch["name"] in selected_names

    # referenced issue facts (closed issues named by open PRs or branches)
    referenced: set[int] = set()
    for pr in open_prs:
        referenced.update(pr["closing_issue_numbers"])
        referenced.update(closes_from_body(pr["body"]))
    for branch in branches:
        if branch.get("linked_issue"):
            referenced.add(int(branch["linked_issue"]))
    for worktree in worktrees:
        branch = worktree.get("branch")
        if isinstance(branch, str) and branch:
            linked = parse_branch_name(branch).get("issue")
            if linked:
                referenced.add(int(linked))
    referenced -= set(open_issue_by_number)
    issue_facts = _fetch_issue_facts(repo, sorted(referenced), runner)

    # committed live record drift inputs (read from the repo root; a worktree reads the shared root)
    live_record = _read_live_record(root)
    if live_record.get("projects") is None:
        try:
            common = _git_lines(["git", "-C", root, "rev-parse", "--git-common-dir"], runner)[0].strip()
            common_path = Path(common) if os.path.isabs(common) else Path(root) / common
            shared_root = common_path.resolve().parent
            alternative = _read_live_record(str(shared_root))
            if alternative.get("projects") is not None:
                live_record = alternative
        except (RuntimeError, GuardError, IndexError, OSError):
            pass

    plan = json.loads(Path(plan_path).read_text(encoding="utf-8")) if Path(plan_path).exists() else {}
    return {
        "schema": SNAPSHOT_SCHEMA,
        "repository": repo,
        "collected_at": collected_at,
        "main_sha": main_sha,
        "window_hours": window_hours,
        "stale_hours": stale_hours,
        "effective_since": EFFECTIVE_SINCE_TS,
        "open_unit_total": open_unit_total,
        "open_issue_total": open_issue_total,
        "recent_created_unit_issues": recent_created,
        "excluded_branches": {
            "rescue_archive": excluded_rescue,
            "gh_readonly_queue": excluded_queue,
        },
        "open_prs": open_prs,
        "open_issues": open_issues,
        "work_package_anchors": work_package_anchors,
        "issue_facts": issue_facts,
        "branches": branches,
        "worktrees": worktrees,
        "live_record": live_record,
        "plan_meta": {
            "path": str(plan_path),
        } if plan else {},
    }


def _collect_worktrees(git: Callable[..., str], root: str) -> list[dict[str, Any]]:
    out = git("worktree", "list", "--porcelain")
    worktrees: list[dict[str, Any]] = []
    current: dict[str, Any] = {}
    for line in out.splitlines():
        if not line.strip():
            if current:
                worktrees.append(current)
                current = {}
            continue
        if line.startswith("worktree "):
            current = {"path": line[len("worktree "):].strip(), "branch": None, "sha": None, "detached": False}
        elif line.startswith("HEAD "):
            current["sha"] = line[len("HEAD "):].strip()
        elif line.startswith("branch "):
            ref = line[len("branch "):].strip()
            current["branch"] = ref[len("refs/heads/"):] if ref.startswith("refs/heads/") else ref
        elif line.strip() == "detached":
            current["detached"] = True
    if current:
        worktrees.append(current)
    root_norm = str(Path(root).resolve())
    try:
        common = git("rev-parse", "--git-common-dir").strip()
        common_path = Path(common) if os.path.isabs(common) else Path(root) / common
        shared_root = str(common_path.resolve().parent)
    except (RuntimeError, GuardError):
        shared_root = root_norm
    local_dates: dict[str, str] = {}
    try:
        for line in git(
            "for-each-ref", "--format=%(refname:short)\t%(committerdate:iso8601)", "refs/heads"
        ).splitlines():
            parts = line.split("\t")
            if len(parts) >= 2:
                local_dates[parts[0]] = parts[1]
    except (RuntimeError, GuardError):
        pass
    for worktree in worktrees:
        try:
            path_norm = str(Path(worktree["path"]).resolve())
        except OSError:
            path_norm = worktree["path"]
        worktree["in_repo"] = (
            path_norm == shared_root
            or path_norm.startswith(shared_root + "/.worktrees/")
            or path_norm == root_norm
            or path_norm.startswith(root_norm + "/.worktrees/")
        )
        # Publish a host-independent path: repo-relative for an in-repo worktree, and no
        # absolute home directory for any other (the report is public evidence).
        worktree["path"] = _display_worktree_path(path_norm, shared_root)
        branch = worktree.get("branch")
        worktree["committed_at"] = iso_utc(parse_ts(local_dates.get(branch))) if branch in local_dates else None
    return worktrees


def _read_live_record(root: str) -> dict[str, Any]:
    base = Path(root) / "docs" / "design" / "data"
    programme_path = base / "programme.json"
    msp_path = base / "msp.json"
    record: dict[str, Any] = {
        "source": "docs/design/data/programme.json + docs/design/data/msp.json",
        "projects": None,
        "tranches": None,
        "work_packages": None,
        "project_tranches": {},
    }
    try:
        programme = json.loads(programme_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return record
    projects = programme.get("projects") if isinstance(programme, dict) else None
    if isinstance(projects, list):
        record["projects"] = len(projects)
        tranche_map: dict[str, int | None] = {}
        for project in projects:
            if not isinstance(project, dict) or not project.get("key"):
                continue
            meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
            tranche = meta.get("tranche", project.get("tranche_number", project.get("tranche")))
            try:
                tranche = int(tranche) if tranche is not None else None
            except (TypeError, ValueError):
                tranche = None
            tranche_map[str(project["key"])] = tranche
        record["project_tranches"] = tranche_map
    try:
        msp = json.loads(msp_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        msp = {}
    if isinstance(msp, dict):
        tranches = msp.get("tranches")
        if isinstance(tranches, list):
            record["tranches"] = len(tranches)
        wbs = msp.get("wbs_nodes") or []
        if isinstance(wbs, list):
            record["work_packages"] = sum(
                1 for node in wbs if isinstance(node, dict) and node.get("kind") == "work_package"
            )
    return record


# --------------------------------------------------------------------------- markdown


def _cell(value: Any, limit: int = 70) -> str:
    text = "" if value is None else str(value)
    text = text.replace("|", "\\|").replace("\n", " ")
    if len(text) > limit:
        text = text[: limit - 1] + "…"
    return text


def render_markdown(report: dict[str, Any]) -> str:
    s = report["summary"]
    inv = s["inventory"]
    a3 = s["a3"]
    lists = report["lists"]
    lines: list[str] = []
    add = lines.append
    add("# In-flight work lineage map — 2026-12-27 (ADR 0043)")
    add("")
    add(f"Generated from `{report['inputs']['snapshot']['path']}` (collected **{report.get('generated_at')}**, "
        f"`main@{str(report['inputs']['snapshot'].get('main_sha'))[:12]}`) and the A3 plan "
        f"`{report['inputs']['plan']['path']}` (sha256 `{str(report['inputs']['plan'].get('sha256'))[:12]}…`).")
    add("")
    add(f"Effective date of the work-package identity: `{report.get('effective_since')}`; window "
        f"{report.get('window_hours')} h; stale threshold {report.get('stale_hours')} h. The map is "
        "deterministic from the snapshot (`python3 scripts/ci/in_flight_map.py --check`); it mutates no "
        "GitHub object.")
    add("")
    add("## Key numbers")
    add("")
    add("| Measure | Value |")
    add("|---|---:|")
    add(f"| A3 projects / tranches / work packages | {a3['projects']} / {a3['tranches']} / {a3['work_packages']} |")
    add(f"| A3 work packages anchored | **{a3['work_packages_anchored']}** of {a3['work_packages']} "
        f"({a3.get('anchor_issues_total', 0)} anchor issues, {a3.get('anchor_issues_compliant', 0)} compliant, "
        f"{a3.get('anchor_issues_unlinked', 0)} unlinked) |")
    add(f"| A3 typed needs edges (project / WBS) | {a3['typed_project_needs_edges']} / {a3['typed_wbs_needs_edges']} |")
    add(f"| Pending A3 owner decisions | {a3['owner_decisions_pending']} |")
    add(f"| Open PRs | {inv['open_prs']} |")
    add(f"| Open unit issues in scope (claimed: {inv['claimed_issues']}, created in window: {inv['recent_created_unit_issues']}) | {inv['issues_in_scope']} of {inv['open_unit_issues_total']} open units |")
    add(f"| Remote branches (total / in window / branch items) | {inv['remote_branches_total']} / {inv['remote_branches_in_window']} / {inv['branch_items']} |")
    add(f"| Local worktrees (total / in-repo / local-only branches) | {inv['worktrees']} / {inv['worktrees_in_repo']} / {inv['local_only_worktree_branches']} |")
    add(f"| Rescue archive branches excluded | {inv['rescue_archive_branches']} |")
    add(f"| **Items mapped** (PR {s['items_by_kind'].get('pr', 0)} · issue {s['items_by_kind'].get('issue', 0)} · branch {s['items_by_kind'].get('branch', 0)}) | **{s['items_total']}** |")
    add("")
    add("### Dispositions, compliance and resolution")
    add("")
    add("| Disposition | Count | | Compliance | Count | | Resolution | matched / ambiguous / unmatched |")
    add("|---|---:|---|---|---:|---|---|")
    d = s["dispositions"]
    c = s["compliance"]
    pr = s["project_resolution"]
    wr = s["work_package_resolution"]
    add(f"| `in_flight_wp_pr` | {d['in_flight_wp_pr']} | | `compliant` | {c['compliant']} | | project | {pr['matched']} / {pr['ambiguous']} / {pr['unmatched']} |")
    add(f"| `task_issue` | {d['task_issue']} | | `grandfathered` | {c['grandfathered']} | | work package | {wr['matched']} / {wr['ambiguous']} / {wr['unmatched']} |")
    add(f"| `superseded` | {d['superseded']} | | `non_compliant` | {c['non_compliant']} | | | |")
    add(f"| `non_programme` | {d['non_programme']} | | | | | | |")
    add(f"| `needs_owner` | {d['needs_owner']} | | | | | | |")
    add("")
    add("### Explicit lists")
    add("")
    add("| List | Count |")
    add("|---|---:|")
    for label, key in (
        ("(a) PRs to reterm/relabel as work-package PRs", "a_reterm_as_wp_pr"),
        ("(b) issues needing an anchor or rework", "b_need_anchor_or_rework"),
        ("(c) duplicate work-package / lane groups", "c_duplicate_wp_or_lane"),
        ("(d) stale/superseded lanes and claims", "d_stale_superseded_lanes"),
        ("(e) unmatched items needing an owner decision", "e_unmatched_needs_owner"),
    ):
        add(f"| {label} | {s['list_counts'][key]} |")
    add("")
    add("### Gap histogram")
    add("")
    add("| Gap | Items |")
    add("|---|---:|")
    for code, count in sorted(s["gap_counts"].items(), key=lambda kv: (-kv[1], kv[0])):
        add(f"| `{code}` | {count} |")
    add("")

    add("## Work-package anchors (ADR 0043)")
    add("")
    add(f"- Anchor issues in the snapshot: **{a3.get('anchor_issues_total', 0)}**; attached to an A3 work package: "
        f"**{a3['work_packages_anchored']}** of {a3['work_packages']}; compliant (label `work-package` + one valid "
        f"`wp:<uuid>` + project key + milestone `T<tranche>`): **{a3.get('anchor_issues_compliant', 0)}**.")
    unlinked = report.get("anchor_issues_unlinked") or []
    if unlinked:
        add(f"- Unlinked anchor issues ({len(unlinked)}): "
            + "; ".join(f"#{a['number']} ({a['reason']})" for a in unlinked))
    gap_anchors = [wp for wp in report["a3_work_packages"] if wp.get("anchor_gaps")]
    if gap_anchors:
        add(f"- Anchors with gaps ({len(gap_anchors)}): "
            + "; ".join(
                f"{wp['id'][:8]} #{wp['anchor_issue']} ({', '.join(wp['anchor_gaps'])})" for wp in gap_anchors
            ))
    missing_anchor = [wp for wp in report["a3_work_packages"] if wp["anchor_issue"] is None]
    if missing_anchor:
        add(f"- Work packages with no anchor issue ({len(missing_anchor)}): "
            + ", ".join(f"{wp['id'][:8]} {wp['project_key']}" for wp in missing_anchor))
    add("")

    drift = s["live_record_drift"]
    add("## Live record drift")
    add("")
    add(f"- Target: A3 plan — {drift['a3_projects']} projects, {drift['a3_tranches']} tranches, {drift['a3_work_packages']} work packages.")
    add(f"- Committed record (the one the live hierarchy gate reads): {drift['live_projects']} projects, {drift['live_tranches']} tranches, {drift['live_work_packages']} work packages.")
    add(f"- Projects whose live tranche differs from the A3 tranche: **{drift['projects_with_tranche_difference_count']}**; projects only in the live record: {len(drift['projects_only_in_live'])}.")
    add(f"- {drift['note']}.")
    add("")

    add("## (a) PRs that should be retermed / relabelled as work-package PRs")
    add("")
    add("| PR | Branch | Project | Tranche | WP | Disposition | Closes | Gaps |")
    add("|---:|---|---|---:|---|---|---|---|")
    for row in lists["a_reterm_as_wp_pr"]:
        wp = (row["work_package"] or "—")[:8]
        add(f"| #{row['pr']} | `{_cell(row['branch'], 48)}` | {row['project'] or '—'} | {row['tranche'] if row['tranche'] is not None else '—'} | {wp} | `{row['disposition']}` | {','.join(str(x) for x in row['closes']) or '—'} | {', '.join(row['gaps'])} |")
    add("")
    for row in lists["a_reterm_as_wp_pr"]:
        add(f"- **#{row['pr']}** — {'; '.join(row['recommended_changes'])}.")
    add("")

    add("## (b) Issues needing an anchor or rework")
    add("")
    add("| Issue | State | Project | Tranche | Disposition | Gaps | Recommended actions |")
    add("|---:|---|---|---:|---|---|---|")
    for row in lists["b_need_anchor_or_rework"]:
        add(f"| #{row['issue']} | {row['state']} | {row['project'] or '—'} | {row['tranche'] if row['tranche'] is not None else '—'} | `{row['disposition']}` | {', '.join(row['gaps'])} | {_cell('; '.join(row['recommended_actions']), 160)} |")
    add("")

    add("## (c) Duplicate work-package / lane groups")
    add("")
    if not lists["c_duplicate_wp_or_lane"]:
        add("None.")
    for group in lists["c_duplicate_wp_or_lane"]:
        add(f"- **{group['kind']}** — {group['summary']}")
        for member in group["members"]:
            add(f"  - `{member['key']}` ({member['kind']} {member['number'] if member['number'] is not None else ''}, branch `{member['branch']}`, `{member['disposition']}`)")
    add("")

    add("## (d) Stale / superseded lanes and claims")
    add("")
    add("| Key | Kind | Branch / issue | Remote | Reason | Age h | Ahead | Worktree |")
    add("|---|---|---|---:|---|---:|---:|---|")
    for row in lists["d_stale_superseded_lanes"]:
        if row["kind"] == "branch":
            add(f"| `{row['key']}` | branch | `{_cell(row['branch'], 60)}` | {row['remote']} | `{row['reason']}` | {row['age_hours'] if row['age_hours'] is not None else '—'} | {row['ahead_of_main'] if row['ahead_of_main'] is not None else '—'} | {_cell(row['worktree'], 40)} |")
        else:
            add(f"| `{row['key']}` | issue | #{row['issue']} | — | `{row['reason']}` | — | — | — |")
    add("")

    add("## (e) Unmatched items needing an owner decision")
    add("")
    add("| Key | Kind | Category | Project | Tranche | Blocking decisions | Candidates / question |")
    add("|---|---|---|---|---:|---|---|")
    for row in lists["e_unmatched_needs_owner"]:
        detail = row.get("question") or ""
        if row.get("project_candidates"):
            detail = f"projects: {', '.join(row['project_candidates'])} — {detail}"
        if row.get("closed_issue_projects"):
            detail += f" (projects: {', '.join(row['closed_issue_projects'])})"
        add(f"| `{row['key']}` | {row['kind']} | `{row['category']}` | {row['project'] or '—'} | {row['tranche'] if row['tranche'] is not None else '—'} | {', '.join(row['blocking_owner_decisions']) or '—'} | {_cell(detail, 120)} |")
    add("")

    add("## In-flight PRs")
    add("")
    add("| PR | Branch | Project | Tranche | WP | Disposition | Compliance | Gaps |")
    add("|---:|---|---|---:|---|---|---|---|")
    for row in sorted([r for r in report["items"] if r["kind"] == "pr"], key=lambda r: r["number"]):
        add(f"| #{row['number']} | `{_cell(row['branch'], 44)}` | {row['project'] or '—'} | {row['tranche'] if row['tranche'] is not None else '—'} | {(row['work_package'] or '—')[:8]} | `{row['disposition']}` | `{row['compliance']}` | {', '.join(row['gaps'])} |")
    add("")

    add("## Issues in scope")
    add("")
    add("| Issue | State | Project | Tranche | WP | Disposition | Compliance | Gaps |")
    add("|---:|---|---|---:|---|---|---|---|")
    for row in sorted([r for r in report["items"] if r["kind"] == "issue"], key=lambda r: r["number"]):
        add(f"| #{row['number']} | {row['state']} | {row['project'] or '—'} | {row['tranche'] if row['tranche'] is not None else '—'} | {(row['work_package'] or '—')[:8]} | `{row['disposition']}` | `{row['compliance']}` | {', '.join(row['gaps'])} |")
    add("")

    active_branches = [
        r for r in report["items"]
        if r["kind"] == "branch" and r["disposition"] not in ("superseded", "non_programme")
    ]
    add("## Active branches (not superseded / not non-programme)")
    add("")
    add("| Branch | Issue | Project | Tranche | WP | Disposition | Remote | In window | Worktree | Gaps |")
    add("|---|---:|---|---:|---|---|---:|---:|---|---|")
    for row in sorted(active_branches, key=lambda r: str(r["branch"])):
        add(f"| `{_cell(row['branch'], 52)}` | {row['number'] if row['number'] is not None else '—'} | {row['project'] or '—'} | {row['tranche'] if row['tranche'] is not None else '—'} | {(row['work_package'] or '—')[:8]} | `{row['disposition']}` | {row['remote']} | {row['in_window']} | {_cell(row['worktree'], 30)} | {', '.join(row['gaps'])} |")
    add("")

    add("## A3 work-package coverage by project")
    add("")
    add("| Project | Tranche | WPs | Anchored | In-flight items assigned |")
    add("|---|---:|---:|---:|---:|")
    by_project: dict[str, list[dict[str, Any]]] = {}
    for wp in report["a3_work_packages"]:
        by_project.setdefault(wp["project_key"], []).append(wp)
    for key in sorted(by_project, key=lambda k: (by_project[k][0]["tranche"] if by_project[k][0]["tranche"] is not None else 99, k)):
        wps = by_project[key]
        tranche = wps[0]["tranche"]
        anchored = sum(1 for wp in wps if wp["anchor_issue"] or wp["delivery_prs"])
        assigned = sum(len(wp["in_flight_items"]) for wp in wps)
        add(f"| {key} | {tranche if tranche is not None else '—'} | {len(wps)} | {anchored} | {assigned} |")
    add("")

    add("## Pending owner decisions (A3)")
    add("")
    add("| Decision | Status | Topic | Blocks projects | Blocks WPs |")
    add("|---|---|---|---|---:|")
    for od in report["owner_decisions"]:
        add(f"| {od['id']} | {od['status']} | {_cell(od['topic'], 50)} | {', '.join(od['blocks_projects']) or '—'} | {od['blocks_work_package_count']} |")
    add("")
    add("## Reproduce")
    add("")
    add("```bash")
    add(f"python3 scripts/ci/in_flight_map.py --plan {report['inputs']['plan']['path']} \\")
    add(f"  --snapshot {report['inputs']['snapshot']['path']} \\")
    add(f"  --out {DEFAULT_REPORT} --md {DEFAULT_MD}")
    add(f"python3 scripts/ci/in_flight_map.py --plan {report['inputs']['plan']['path']} \\")
    add(f"  --snapshot {report['inputs']['snapshot']['path']} --check {DEFAULT_REPORT} --md {DEFAULT_MD}")
    add("```")
    add("")
    return "\n".join(lines)


# --------------------------------------------------------------------------- check / IO


CORE_SECTIONS = ("summary", "items", "lists", "a3_work_packages", "a3_tranches", "owner_decisions")


def check_report(
    committed: dict[str, Any],
    fresh: dict[str, Any],
    plan_path: str,
    snapshot_path: str,
    markdown: str | None = None,
    committed_markdown: str | None = None,
) -> list[str]:
    problems: list[str] = []
    declared = committed.get("inputs") or {}
    if plan_path and Path(plan_path).exists():
        if (declared.get("plan") or {}).get("sha256") != sha256_file(plan_path):
            problems.append("plan digest differs from the committed report")
    if snapshot_path and Path(snapshot_path).exists():
        if (declared.get("snapshot") or {}).get("sha256") != sha256_file(snapshot_path):
            problems.append("snapshot digest differs from the committed report")
    for section in CORE_SECTIONS:
        if committed.get(section) != fresh.get(section):
            problems.append(f"section {section} differs from a fresh build")
    if markdown is not None and committed_markdown is not None and markdown != committed_markdown:
        problems.append("markdown summary differs from a fresh render")
    return problems


def _load_json(path: str | Path) -> Any:
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def write_report(report: dict[str, Any], path: str | Path) -> None:
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, indent=1, sort_keys=True)
        handle.write("\n")


def write_markdown(report: dict[str, Any], path: str | Path) -> None:
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(render_markdown(report))


def summary_lines(report: dict[str, Any]) -> list[str]:
    s = report["summary"]
    inv = s["inventory"]
    a3 = s["a3"]
    return [
        f"in_flight_map: {a3['work_packages']} A3 work packages ({a3['work_packages_anchored']} anchored); "
        f"{inv['open_prs']} open PRs, {inv['issues_in_scope']} issues in scope, "
        f"{inv['remote_branches_total']} remote branches, {inv['worktrees']} worktrees, "
        f"{s['items_total']} items",
        f"  dispositions: {s['dispositions']}",
        f"  compliance: {s['compliance']}",
        f"  lists: {s['list_counts']}",
        f"  gaps: {s['gap_counts']}",
    ]


# --------------------------------------------------------------------------- CLI


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="In-flight work lineage map (ADR 0043)")
    parser.add_argument("--plan", default=DEFAULT_PLAN, help="A3 remediation plan JSON")
    parser.add_argument("--snapshot", default=DEFAULT_SNAPSHOT, help="committed in-flight snapshot JSON")
    parser.add_argument("--repo", default=DEFAULT_REPO, help="GitHub owner/name for --collect")
    parser.add_argument("--repo-root", default=".", help="local repository root for git reads")
    parser.add_argument("--window-hours", type=int, default=DEFAULT_WINDOW_HOURS)
    parser.add_argument("--stale-hours", type=int, default=DEFAULT_STALE_HOURS)
    parser.add_argument("--collect", action="store_true", help="collect a live snapshot and write it")
    parser.add_argument("--out-snapshot", default=DEFAULT_SNAPSHOT, help="snapshot output for --collect")
    parser.add_argument("--out", default=None, help="write the map JSON report")
    parser.add_argument("--md", default=None, help="write the Markdown summary")
    parser.add_argument("--check", metavar="REPORT", default=None,
                        help="recompute from the snapshot and compare with the committed report")
    parser.add_argument("--print-collect-plan", action="store_true",
                        help="print the read-only gh/git command plan the collector uses")
    parser.add_argument("--json", action="store_true", help="print the report JSON")
    args = parser.parse_args(argv)

    if args.print_collect_plan:
        print(json.dumps(collect_command_plan(args.repo), indent=1))
        return 0

    if args.collect:
        try:
            snapshot = collect_snapshot(
                plan_path=args.plan,
                repo=args.repo,
                repo_root=args.repo_root,
                window_hours=args.window_hours,
                stale_hours=args.stale_hours,
            )
        except (OSError, ValueError, RuntimeError, GuardError, json.JSONDecodeError) as error:
            print(f"in_flight_map: collect failed: {error}", file=sys.stderr)
            return 2
        write_report(snapshot, args.out_snapshot)
        print(f"in_flight_map: snapshot written to {args.out_snapshot} "
              f"({len(snapshot['open_prs'])} open PRs, {len(snapshot['open_issues'])} issues, "
              f"{len(snapshot.get('work_package_anchors') or [])} anchors, "
              f"{len(snapshot['branches'])} branches, {len(snapshot['worktrees'])} worktrees)")
        return 0

    try:
        plan = _load_json(args.plan)
    except (OSError, json.JSONDecodeError) as error:
        print(f"in_flight_map: {error}", file=sys.stderr)
        return 2
    try:
        snapshot = _load_json(args.snapshot)
    except (OSError, json.JSONDecodeError) as error:
        print(f"in_flight_map: {error}", file=sys.stderr)
        return 2

    try:
        report = build_map(plan, snapshot, plan_path=args.plan, snapshot_path=args.snapshot)
    except (TypeError, KeyError, ValueError) as error:
        print(f"in_flight_map: build failed: {error}", file=sys.stderr)
        return 2

    if args.check:
        try:
            committed = _load_json(args.check)
        except (OSError, json.JSONDecodeError) as error:
            print(f"in_flight_map: {error}", file=sys.stderr)
            return 2
        committed_md = None
        rendered_md = None
        if args.md:
            try:
                committed_md = Path(args.md).read_text(encoding="utf-8")
            except OSError as error:
                print(f"in_flight_map: {error}", file=sys.stderr)
                return 2
            rendered_md = render_markdown(report)
        problems = check_report(
            committed, report, args.plan, args.snapshot, markdown=rendered_md, committed_markdown=committed_md
        )
        if problems:
            for problem in problems:
                print(f"FAIL: {problem}", file=sys.stderr)
            return 1
        print(f"in_flight_map: report matches ({args.check})")
        return 0

    if args.out:
        write_report(report, args.out)
    if args.md:
        write_markdown(report, args.md)
    if args.json:
        print(json.dumps(report, indent=1, sort_keys=True))
    elif not args.out and not args.md:
        for line in summary_lines(report):
            print(line)
    else:
        for line in summary_lines(report):
            print(line)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
