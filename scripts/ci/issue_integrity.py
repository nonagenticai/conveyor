#!/usr/bin/env python3
"""GitHub issue integrity gate — closure evidence and programme hierarchy binding.

WHY THIS FILE EXISTS
--------------------
Owner decisions 2026-12-22: an issue's GitHub state is a record the programme reads, so a unit
issue may not be closed without protocol evidence and a new unit issue may not be opened
outside the programme hierarchy (tranche -> project -> work package).

THE RULES
---------
A. Closure (`classify_closure`, the `closed` event and `--reopen-premature`)
   - Only `unit` issues are commented or reopened; rollups, programme issues and every other
     issue are left alone (`class not_unit`). The live proof below also covers `work-package`.
   - `state_reason=COMPLETED` is valid with a merged closing PR (`Closes`/`Fixes`/`Resolves #N`
     in a merged PR body, a merged `closedByPullRequestsReferences` entry, or an adoption entry
     in `scripts/proof/adopted.json`) OR with a recorded completion evidence class from the
     delivery-link classifier (`record`, `already`, `covered by`, `supersede`, explicit
     `duplicate`, a recorded decision, or an owner-approved `scripts/proof/superseded.json`
     entry). No evidence -> premature (`class unknown`).
   - Under the forward-only issue content contract (the same date switches as
     `board.readiness_verdict`), a completed unit created on/after `PROGRAMME_SINCE` whose
     `issue_contract.contract_gaps(...)` are non-empty is premature (`class contract_incomplete`)
     even when a merged PR exists. Early pre-contract issues are exempt.
   - Live proof (`live_proof_refusal`, owner decision 2026-12-28): a `unit` or `work-package`
     issue closed on/after `LIVE_PROOF_SINCE` is not done until its merge commit is contained in a
     live version on which the complete live corpus passed (`walk_live.py proof`). Work merged into
     a project branch is judged by the roll-up that brought it to main, and evidence other than a
     closing PR by the PR it names; only a duplicate, a decision and an issue closed as not planned
     have nothing to prove.
     `Closes #N` closes the issue at the merge, before the deploy, so this never reopens or
     comments: the check answers `NOT DONE` with the reason and exits 1, also with `--apply`.
     `--unproven-closures` (merge-flow.yml, every 15 minutes) puts every such issue on one list.
   - `state_reason=NOT_PLANNED` is valid ONLY with an explicit recorded disposition in the
     title, body or comments. The accepted patterns are, case-insensitive:
         duplicate of #N
         superseded by #N  |  replaced by #N
         owner decision
         decision #N
         not planned because ... #N   (within 240 characters on one line)
         the ``<!-- decision -->`` marker
     A bare NOT_PLANNED state reason is not evidence -> premature (`class
     not_planned_unexplained`).

B. Hierarchy (`hierarchy_gaps`, the opened/edited/reopened events)
   Forward-only for unit issues created on/after `HIERARCHY_SINCE` (2026-12-22); older issues
   are informational only and never gated. A new unit issue must carry:
   - exactly one known project-key label (the `key` of a project in the programme record);
   - a `## Programme` Tranche value that resolves to a number and equals the project's tranche;
   - every `wp:<uuid>` label resolvable to a `work_package` WBS node of that project, and at
     least one `wp:` label when the project has `work_package` nodes in its WBS;
   - a milestone named `T<tranche>`.
   The record is generic (projects, tranches and WBS nodes), so another programme or repository
   can reuse the same convention. `scripts/ci/programme_hierarchy.py` is used when present;
   this module also has a pure-Python fallback reader for `docs/design/data/programme.json` and
   `docs/design/data/msp.json` so the gate can run offline and in tests.

C. Idempotent marker comments
   `<!-- issue-integrity:closure -->` and `<!-- issue-integrity:hierarchy -->` carry a body hash;
   an identical comment is posted at most once. In `--apply` mode a premature closure is
   commented and reopened with `gh issue comment` / `gh issue reopen`.

CLI
---
  issue_integrity.py --repo OWNER/NAME --issue N --event closed|opened|edited|reopened [--apply]
                     [--record PATH] [--fixtures DIR] [--json OUT] [--markdown OUT]
  issue_integrity.py --reopen-premature [--repo OWNER/NAME] [--record PATH] [--issues FILE]
                     [--prs FILE] [--comments-dir DIR | --live] [--json OUT] [--markdown OUT]
                     [--apply] [--since-closure ISO]
  issue_integrity.py --unproven-closures [--repo OWNER/NAME] [--apply]
  issue_integrity.py --self-test

Default is dry-run. Exit 0 = valid / applied, 1 = NOT DONE, or violations or pending actions in dry-run,
2 = instrument error (unreadable input, failed gh call). `--unproven-closures` exits 0 when it could
make the list, whatever is on it: the list is its answer.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import re
import subprocess
import sys
import uuid
from pathlib import Path
from typing import Any, Callable

# Imports are explicit so `python3 -I` (isolated mode) still resolves the shared parsers.
sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import issue_contract  # noqa: E402
import reconcile_delivery_links as rdl  # noqa: E402
import walk_live  # noqa: E402

REPO_ROOT = Path(__file__).resolve().parents[2]


class InstrumentFailure(Exception):
    """A GitHub read or instrument precondition failed; the gate must exit 2, never a verdict."""


def _gh_json(args: list[str]) -> Any:
    """`rdl.gh_json` raises SystemExit on failure; convert it so the workflow reads exit 2."""
    try:
        return rdl.gh_json(args)
    except SystemExit as error:
        raise InstrumentFailure(str(error)) from error

# Forward-only dates (docs/plans/03-DELIVERY.md "Closure rule" and "Hierarchy binding").
CLOSURE_SINCE = dt.date(2026, 12, 22)
HIERARCHY_SINCE = dt.date(2026, 12, 22)
LIVE_PROOF_SINCE = dt.date(2026, 12, 28)
# Measured 2026-12-29: from merge to proof 65 to 85 minutes, about 150 when a deploy ends the corpus.
PROOF_GRACE = dt.timedelta(hours=3)
UNPROVEN_LABEL = "closed-not-proven-live"
UNPROVEN_TITLE = "Closed, but not proven live"
UNPROVEN_MARKER = "<!-- closed-not-proven-live -->"
MAX_UNPROVEN_BODY = 60_000  # GitHub takes 65,536 characters
# What delivers something: a legacy unit, and a work package's anchor (ADR 0043).
DELIVERY_LABELS = {"unit", "work-package"}
PULL_FIELDS = "number,title,body,state,mergedAt,mergeCommit,headRefName,baseRefName,isCrossRepository"
# A duplicate and a decision deliver nothing; every other class says that something was delivered.
NOTHING_TO_PROVE = {"duplicate", "decision"}

CLOSURE_MARKER = "<!-- issue-integrity:closure -->"
HIERARCHY_MARKER = "<!-- issue-integrity:hierarchy -->"
HASH_MARKER_RE = re.compile(r"<!-- issue-integrity:hash:([0-9a-f]{12,64}) -->")

# GitHub closing keywords: Closes/Fixes/Resolves #N (all inflections, optional colon).
CLOSING_REF_RE = re.compile(
    r"\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?)\b\s*:?\s*#(\d+)\b", re.IGNORECASE
)

# Recorded completion/disposition patterns. Documented verbatim in the module docstring.
DUPLICATE_OF_RE = re.compile(r"\bduplicate\s+of\s+#(\d+)\b", re.IGNORECASE)
SUPERSEDE_BY_RE = re.compile(r"\b(?:superseded|replaced)\s+by\s+#(\d+)\b", re.IGNORECASE)
NOT_PLANNED_BECAUSE_RE = re.compile(
    r"\bnot\s+planned\s+because\b[^\n]{0,240}?#(\d+)\b", re.IGNORECASE
)
DECISION_MARKER = "<!-- decision -->"
# A line-leading decision with a reference is accepted as a completion decision; a passing
# mention of "owner decision" in a brief's prose is not completion evidence on its own.
DECISION_LINE_RE = re.compile(
    r"^\s*(?:[-*]\s*)?(?:\*\*)?(?:owner\s+)?decision(?:\*\*)?\s*(?:[:—–-]\s*)?[^\n]*#\d+",
    re.IGNORECASE | re.MULTILINE,
)

ACCEPTED_COMPLETION = {
    "record": "record",
    "already": "already",
    "covered by": "covered_by",
    "supersede": "supersede",
    "duplicate": "duplicate",
    "adopted": "adopted",
}


# --------------------------------------------------------------------------- normalisers


def parse_date(value: Any) -> dt.date | None:
    """The date part of an ISO timestamp, or None when absent/unreadable."""
    if isinstance(value, dt.date) and not isinstance(value, dt.datetime):
        return value
    if isinstance(value, dt.datetime):
        return value.date()
    if not value:
        return None
    text = str(value).strip()
    try:
        return dt.date.fromisoformat(text[:10])
    except ValueError:
        return None


def parse_datetime(value: Any) -> dt.datetime | None:
    if not value:
        return None
    if isinstance(value, dt.datetime):
        return value if value.tzinfo else value.replace(tzinfo=dt.timezone.utc)
    text = str(value).strip().replace("Z", "+00:00")
    try:
        parsed = dt.datetime.fromisoformat(text)
    except ValueError:
        return None
    return parsed if parsed.tzinfo else parsed.replace(tzinfo=dt.timezone.utc)


def label_names(issue: dict) -> list[str]:
    labels = issue.get("labels") or []
    if isinstance(labels, dict):
        labels = labels.get("nodes") or []
    names: list[str] = []
    for label in labels:
        if isinstance(label, str):
            names.append(label)
        elif isinstance(label, dict) and label.get("name"):
            names.append(str(label["name"]))
    return names


def normalise_comments(raw: Any) -> list[dict]:
    """Comments from a list, a GraphQL connection, or the separate `comments` argument."""
    if raw is None:
        return []
    if isinstance(raw, dict):
        raw = raw.get("nodes") or raw.get("comments") or []
    comments: list[dict] = []
    for comment in raw:
        if isinstance(comment, str):
            comments.append({"body": comment, "created_at": ""})
        elif isinstance(comment, dict):
            body = comment.get("body")
            if body is None and isinstance(comment.get("node"), dict):
                body = comment["node"].get("body")
            comments.append(
                {
                    "body": str(body or ""),
                    "created_at": comment.get("createdAt")
                    or comment.get("created_at")
                    or "",
                }
            )
    return comments


def normalise_issue(node: dict) -> dict:
    """A stable issue dict from REST, GraphQL or a fixture payload."""
    closing = (
        node.get("closedByPullRequestsReferences")
        or node.get("closed_by_pull_requests_references")
        or node.get("closing_refs")
        or []
    )
    if isinstance(closing, dict):
        closing = closing.get("nodes") or []
    state_reason = node.get("stateReason") or node.get("state_reason") or ""
    reason = str(state_reason).strip().upper().replace(" ", "_")
    milestone = node.get("milestone")
    if isinstance(milestone, dict):
        milestone_title = str(milestone.get("title") or "")
    else:
        milestone_title = str(milestone or "")
    labels = label_names(node)
    return {
        "number": int(node["number"]) if node.get("number") is not None else 0,
        "title": str(node.get("title") or ""),
        "body": str(node.get("body") or ""),
        "state": str(node.get("state") or "").upper(),
        "state_reason": reason,
        "created": node.get("createdAt") or node.get("created_at") or node.get("created") or "",
        "closed_at": node.get("closedAt") or node.get("closed_at") or "",
        "labels": labels,
        "milestone": milestone_title,
        "closing_refs": [
            ref for ref in closing if isinstance(ref, (dict, int, str))
        ],
        "comments": normalise_comments(node.get("comments")),
    }


def normalise_pull(node: dict) -> dict:
    merge_commit = node.get("mergeCommit") or node.get("merge_commit")
    if isinstance(merge_commit, dict):
        merge_commit = merge_commit.get("oid")
    return {
        "number": int(node["number"]) if node.get("number") is not None else 0,
        "title": str(node.get("title") or ""),
        "body": str(node.get("body") or ""),
        "state": str(node.get("state") or "").upper(),
        "merged": node.get("merged"),
        "merged_at": node.get("mergedAt") or node.get("merged_at") or "",
        "merge_commit": merge_commit or "",
        "head_ref": node.get("headRefName") or node.get("head_ref") or "",
        "base_ref": node.get("baseRefName") or node.get("base_ref") or "",
        # None when the source did not say.
        "from_fork": node.get("isCrossRepository", node.get("from_fork")),
    }


def _is_merged_pr(pr: Any) -> bool:
    if isinstance(pr, int):
        return True
    if not isinstance(pr, dict):
        return False
    if pr.get("merged") is False:
        return False
    state = str(pr.get("state") or "").upper()
    if state in {"OPEN", "CLOSED"}:
        return False
    if pr.get("merged") is True or state == "MERGED":
        return True
    if pr.get("merged_at") or pr.get("mergedAt"):
        return True
    # A list supplied as `merged_prs` may omit merge metadata; assume merged unless contradicted.
    return True


def normalise_adopted(adopted: Any) -> dict[int, dict]:
    """`{issue number: {pr, merged}}` from the adopted.json shape or a by-issue mapping."""
    if adopted is None:
        return {}
    if isinstance(adopted, dict) and isinstance(adopted.get("adopted"), dict):
        source = adopted["adopted"]
        by_issue: dict[int, dict] = {}
        for pr, entry in source.items():
            if not isinstance(entry, dict) or entry.get("issue") is None:
                continue
            try:
                by_issue[int(entry["issue"])] = {
                    "pr": int(pr),
                    "merged": str(entry.get("merged") or ""),
                }
            except (TypeError, ValueError):
                continue
        return by_issue
    if isinstance(adopted, dict):
        by_issue = {}
        for key, value in adopted.items():
            try:
                number = int(key)
            except (TypeError, ValueError):
                continue
            if isinstance(value, dict):
                pr = value.get("pr") or value.get("PR") or value.get("pull")
                try:
                    pr = int(pr) if pr is not None else 0
                except (TypeError, ValueError):
                    pr = 0
                by_issue[number] = {"pr": pr, "merged": str(value.get("merged") or "")}
            elif value is not None:
                try:
                    by_issue[number] = {"pr": int(value), "merged": ""}
                except (TypeError, ValueError):
                    by_issue[number] = {"pr": 0, "merged": ""}
        return by_issue
    if isinstance(adopted, (list, set, tuple)):
        return {int(number): {"pr": 0, "merged": ""} for number in adopted}
    return {}


def load_adopted_file(path: Path) -> dict[int, dict]:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}
    return normalise_adopted(data)


def normalise_superseded(superseded: Any) -> dict[int, dict]:
    """`{issue number: {by, date, reason}}` from superseded.json, a by-issue map, or a list."""
    if superseded is None:
        return {}
    if isinstance(superseded, dict) and isinstance(superseded.get("superseded"), dict):
        superseded = superseded["superseded"]
    by_issue: dict[int, dict] = {}
    if isinstance(superseded, dict):
        for key, entry in superseded.items():
            number: int | None = None
            try:
                number = int(key)
            except (TypeError, ValueError):
                match = re.search(r"#(\d+)\s*$", str(key))
                if match:
                    number = int(match.group(1))
            if number is None:
                continue
            if isinstance(entry, dict):
                by_issue[number] = {
                    "by": str(entry.get("by") or ""),
                    "date": str(entry.get("date") or ""),
                    "reason": str(entry.get("reason") or ""),
                }
            else:
                by_issue[number] = {}
    elif isinstance(superseded, (list, set, tuple)):
        for item in superseded:
            try:
                by_issue[int(item)] = {}
            except (TypeError, ValueError):
                continue
    return by_issue


def load_superseded_file(path: Path) -> dict[int, dict]:
    """`{issue number: {by, date, reason}}` from `scripts/proof/superseded.json`."""
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}
    return normalise_superseded(data)


def _normalise_merged_prs(merged_prs: Any) -> tuple[list[dict], dict[int, list]]:
    """Return `(pull list, by-issue links mapping)` from the accepted input shapes."""
    pulls: list[dict] = []
    links: dict[int, list] = {}
    if merged_prs is None:
        return pulls, links
    if isinstance(merged_prs, dict):
        # Either {"pulls": [...]} or {issue_number: [pr, ...]}
        if isinstance(merged_prs.get("pulls"), list):
            return _normalise_merged_prs(merged_prs["pulls"])
        if isinstance(merged_prs.get("pull_requests"), list):
            return _normalise_merged_prs(merged_prs["pull_requests"])
        for key, value in merged_prs.items():
            try:
                issue_number = int(key)
            except (TypeError, ValueError):
                continue
            values = value if isinstance(value, list) else [value]
            links[issue_number] = values
        return pulls, links
    if isinstance(merged_prs, list):
        for node in merged_prs:
            if isinstance(node, dict) and {"merged_at", "head_ref", "state"} <= set(node):
                pulls.append(node)
            elif isinstance(node, dict):
                pulls.append(normalise_pull(node))
            elif isinstance(node, int):
                pulls.append(normalise_pull({"number": node, "_assume_merged": True}))
        return pulls, links
    return pulls, links


def _quote(text: str, match: re.Match[str], width: int = 120) -> str:
    start = max(0, match.start() - width // 2)
    end = min(len(text), match.end() + width // 2)
    return re.sub(r"\s+", " ", text[start:end]).strip()


# --------------------------------------------------------------------------- closure gate


def _closing_reason_from_ref(ref: Any, issue_number: int, pulls: list[dict]) -> str | None:
    if isinstance(ref, int):
        ref = {"number": ref}
    if isinstance(ref, str):
        match = re.search(r"(\d+)", ref)
        ref = {"number": int(match.group(1))} if match else {}
    if not isinstance(ref, dict):
        return None
    number = ref.get("number")
    merged = _is_merged_pr(ref)
    if number is not None and not merged:
        # The ref may lack state metadata; a matching merged PR in the list proves it merged.
        for pull in pulls:
            if pull["number"] == int(number) and _is_merged_pr(pull):
                merged = True
                break
    if not merged:
        return None
    if number is not None:
        return f"GitHub closedByPullRequestsReferences names merged PR #{number}"
    return "GitHub closedByPullRequestsReferences names a merged pull request"


def _index_pulls(pulls: list[dict]) -> dict[int, list[str]]:
    """`{issue number: [reason]}` from merged PR bodies, parsed once for a batch."""
    index: dict[int, list[str]] = {}
    for pull in pulls:
        if not _is_merged_pr(pull):
            continue
        body = pull.get("body") or ""
        seen: set[int] = set()
        for match in CLOSING_REF_RE.finditer(body):
            target = int(match.group(1))
            if target in seen:
                continue
            seen.add(target)
            index.setdefault(target, []).append(
                f"merged PR #{pull['number']} closes this issue in its body: "
                f"{_quote(body, match)}"
            )
    return index


def _merged_closing_reasons(
    issue: dict,
    pulls: list[dict],
    links: dict[int, list],
    number: int,
    pull_index: dict[int, list[str]] | None = None,
) -> list[str]:
    reasons: list[str] = []
    for ref in issue.get("closing_refs", []):
        reason = _closing_reason_from_ref(ref, number, pulls)
        if reason and reason not in reasons:
            reasons.append(reason)
    for link in links.get(number, []):
        if _is_merged_pr(link):
            label = (
                f"PR #{link['number']}"
                if isinstance(link, dict) and link.get("number")
                else str(link)
            )
            reasons.append(f"merged pull request link {label} closes this issue")
    for reason in (pull_index or {}).get(number, []):
        if reason not in reasons:
            reasons.append(reason)
    return reasons


def _decision_reason(texts: list[str]) -> str | None:
    for label, text in texts:
        if DECISION_MARKER in text:
            return f"the {label} carries the decision marker {DECISION_MARKER}"
        match = DECISION_LINE_RE.search(text)
        if match:
            return f"the {label} records a decision with a reference: {_quote(text, match)}"
    return None


OWNER_DECISION_LINE_RE = re.compile(
    r"^\s*(?:[-*]\s*)?(?:closed\s+(?:by|as|with)\s+)?(?:an?\s+)?owner[\s-]+decision\b",
    re.IGNORECASE | re.MULTILINE,
)


def _disposition_match(texts: list[tuple[str, str]]) -> tuple[str, str] | None:
    """The first explicit NOT_PLANNED disposition pattern and its reason, or None.

    A passing mention of "owner decision" or "decision" in requirement prose is not a
    disposition: the decision must be line-leading with a reference (`decision: #N`) or an
    explicit owner-decision disposition line, or carry the `<!-- decision -->` marker.
    """
    patterns = (
        ("duplicate", DUPLICATE_OF_RE),
        ("supersede", SUPERSEDE_BY_RE),
        ("decision", NOT_PLANNED_BECAUSE_RE),
        ("decision", OWNER_DECISION_LINE_RE),
    )
    for label, text in texts:
        if DECISION_MARKER in text:
            return "decision", f"the {label} carries the decision marker {DECISION_MARKER}"
        match = DECISION_LINE_RE.search(text)
        if match:
            return "decision", f"the {label} records a disposition: {_quote(text, match)}"
        for cls, pattern in patterns:
            match = pattern.search(text)
            if match:
                return cls, f"the {label} records a disposition: {_quote(text, match)}"
    return None


def contract_gaps_for_closure(issue: dict, config: dict | None = None) -> list[str]:
    """`issue_contract.contract_gaps` under the same forward-only switches as board.py."""
    config = config or {}
    created = parse_date(issue.get("created"))
    # The acceptance-based contract baseline is 2026-11-28 (INVEST_SINCE/STORY_SINCE): a unit
    # created earlier is never reopened just for missing DoD/scenario evidence. From that date
    # the same forward-only switches as `board.readiness_verdict` apply.
    if created is None or created < issue_contract.INVEST_SINCE:
        return []
    number = int(issue.get("number") or 0)
    body = issue.get("body") or ""
    issue_state = config.get("issue_state")
    return issue_contract.contract_gaps(
        body,
        require_invest=created >= issue_contract.INVEST_SINCE,
        require_story=issue_contract.story_required(created, number),
        require_evidence=created >= issue_contract.DOD_EVIDENCE_SINCE,
        require_routes=created >= issue_contract.ROUTE_SINCE,
        require_produced_gates=created >= issue_contract.PRODUCED_GATE_SINCE,
        strict_programme_values=created >= issue_contract.PROGRAMME_VALUES_SINCE,
        issue_state=issue_state,
    )


def classify_closure(
    issue: dict,
    merged_prs: Any = None,
    comments: Any = None,
    adopted: Any = None,
    config: dict | None = None,
    *,
    superseded: Any = None,
) -> dict[str, Any]:
    """Classify one closed issue: `{valid, kind, class, reasons}`.

    `issue` is a REST/GraphQL payload or normalised issue. `merged_prs` is a list of pull
    payloads (or `{issue_number: [pr, ...]}` links); `comments` may be supplied separately;
    `adopted` is the adopted.json document or a by-issue mapping; `config` may carry
    `issue_state` and `contract_check` (default True).
    """
    config = config or {}
    issue = normalise_issue(issue)
    number = issue["number"]
    labels = set(issue["labels"])

    if "unit" not in labels:
        return {
            "valid": True,
            "kind": "not_unit",
            "class": "not_unit",
            "reasons": ["not a `unit` issue; the closure gate does not touch it"],
        }
    if "rollup" in labels:
        return {
            "valid": True,
            "kind": "rollup",
            "class": "not_unit",
            "reasons": ["a `rollup` issue; the closure gate does not touch it"],
        }

    all_comments = list(issue.get("comments", [])) + normalise_comments(comments)
    issue = {**issue, "comments": all_comments}
    texts: list[tuple[str, str]] = [("title", issue["title"]), ("body", issue["body"])] + [
        (f"comment {index + 1}", comment["body"])
        for index, comment in enumerate(all_comments)
        if comment["body"]
    ]

    state_reason = issue["state_reason"]
    kind = "not_planned" if state_reason == "NOT_PLANNED" else "completed"

    if kind == "not_planned":
        match = _disposition_match(texts)
        if match:
            cls, reason = match
            return {"valid": True, "kind": kind, "class": cls, "reasons": [reason]}
        return {
            "valid": False,
            "kind": kind,
            "class": "not_planned_unexplained",
            "reasons": [
                "closed as NOT_PLANNED with no recorded disposition: name `duplicate of #N`, "
                "`superseded by #N`, `replaced by #N`, `owner decision`, `decision #N`, "
                "`not planned because ... #N`, or carry the `<!-- decision -->` marker"
            ],
        }

    # COMPLETED evidence: merged closing PR, adoption record, owner-approved supersede record,
    # explicit decision, or the delivery-link classifier's recorded evidence classes.
    if config.get("_prepared_pulls"):
        pulls, links = list(merged_prs or []), {}
    else:
        pulls, links = _normalise_merged_prs(merged_prs)
    pull_index = config.get("merged_pr_index")
    if pull_index is None:
        pull_index = _index_pulls(pulls)
    merged_reasons = _merged_closing_reasons(issue, pulls, links, number, pull_index)
    evidence_class: str | None = None
    reasons: list[str] = []
    if merged_reasons:
        evidence_class = "merged_pr"
        reasons = merged_reasons

    adopted_by_issue = normalise_adopted(adopted)
    if evidence_class is None and number in adopted_by_issue:
        entry = adopted_by_issue[number]
        merged = f" (merged {entry['merged']})" if entry.get("merged") else ""
        evidence_class = "adopted"
        reasons = [
            f"scripts/proof/adopted.json pairs this unit with PR #{entry.get('pr')}{merged}"
        ]

    superseded_by_issue = normalise_superseded(superseded)
    if evidence_class is None and number in superseded_by_issue:
        entry = superseded_by_issue[number] or {}
        detail = entry.get("by") or ""
        if entry.get("reason"):
            detail = f"{detail}: {entry['reason']}" if detail else entry["reason"]
        evidence_class = "supersede"
        reasons = ["scripts/proof/superseded.json records this unit as superseded" + (
            f" ({detail})" if detail else ""
        )]

    if evidence_class is None:
        decision = _decision_reason(texts)
        if decision:
            evidence_class = "decision"
            reasons = [decision]

    if evidence_class is None:
        # Delegate the recorded-text classes to the delivery-link classifier (read-only import).
        normalized_for_classifier = {
            "number": number,
            "title": issue["title"],
            "body": issue["body"],
            "state_reason": "COMPLETED",
            "closed_at": issue["closed_at"],
            "closing_refs": [],
            "comments": all_comments,
        }
        raw_class, evidence = rdl.classify_unlinked_issue(
            normalized_for_classifier, adopted_by_issue
        )
        mapped = ACCEPTED_COMPLETION.get(raw_class)
        if mapped is not None:
            evidence_class = mapped
            reasons = list(evidence) or [
                f"recorded completion evidence class `{raw_class}`"
            ]
        else:
            return {
                "valid": False,
                "kind": kind,
                "class": "unknown",
                "reasons": [
                    "closed as completed with no merged closing PR, adoption record, or "
                    f"recorded completion evidence (classifier class: {raw_class})"
                ],
            }

    contract_enabled = config.get("contract_check", True)
    if contract_enabled:
        gaps = contract_gaps_for_closure(issue, config)
        if gaps:
            return {
                "valid": False,
                "kind": kind,
                "class": "contract_incomplete",
                "evidence_class": evidence_class,
                "reasons": gaps,
            }

    return {
        "valid": True,
        "kind": kind,
        "class": evidence_class,
        "reasons": reasons,
    }


# --------------------------------------------------------------------------- hierarchy gate


def _read_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def _normalise_record(record: Any) -> dict:
    """A flexible normalised view: projects by key/id, wbs_nodes by id, tranches."""
    if not isinstance(record, dict):
        return {"projects": {}, "projects_by_id": {}, "wbs_nodes": {}, "tranches": {}}
    raw = record
    if isinstance(raw.get("record"), dict):
        raw = raw["record"]
    projects_source = raw.get("projects")
    if projects_source is None and isinstance(raw.get("programme"), dict):
        projects_source = raw["programme"].get("projects")
    if isinstance(projects_source, dict):
        projects_list = list(projects_source.values())
    elif isinstance(projects_source, list):
        projects_list = projects_source
    else:
        projects_list = []
    wbs_source = raw.get("wbs_nodes")
    if wbs_source is None and isinstance(raw.get("work_packages"), list):
        wbs_source = raw.get("work_packages")
    if wbs_source is None and isinstance(raw.get("msp"), dict):
        wbs_source = raw["msp"].get("wbs_nodes")
    if isinstance(wbs_source, dict):
        wbs_list = list(wbs_source.values())
    elif isinstance(wbs_source, list):
        wbs_list = wbs_source
    else:
        wbs_list = []
    projects: dict[str, dict] = {}
    projects_by_id: dict[str, dict] = {}
    for project in projects_list:
        if not isinstance(project, dict):
            continue
        key = project.get("key")
        pid = project.get("id")
        meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
        tranche = project.get("tranche_number")
        if tranche is None:
            tranche = meta.get("tranche", project.get("tranche"))
        if tranche is None:
            tranche = project.get("declared_meta_tranche")
        entry = {
            "key": str(key) if key is not None else "",
            "id": str(pid) if pid is not None else "",
            "name": str(project.get("name") or ""),
            "tranche": tranche,
        }
        if entry["key"]:
            projects[entry["key"]] = entry
        if entry["id"]:
            projects_by_id[entry["id"]] = entry
    wbs_nodes: dict[str, dict] = {}
    for node in wbs_list:
        if not isinstance(node, dict) or node.get("id") is None:
            continue
        node_id = str(node["id"])
        wbs_nodes[node_id] = {
            "id": node_id,
            "kind": str(node.get("kind") or "work_package"),
            "project_id": str(node.get("project_id") or ""),
            "parent_id": str(node["parent_id"]) if node.get("parent_id") is not None else "",
            "title": str(node.get("title") or ""),
            "status": str(node.get("status") or ""),
        }
    tranches_source = raw.get("tranches") or []
    if isinstance(tranches_source, dict):
        tranches_source = list(tranches_source.values())
    tranches = {}
    for tranche in tranches_source if isinstance(tranches_source, list) else []:
        if isinstance(tranche, dict) and tranche.get("number") is not None:
            tranches[int(tranche["number"])] = tranche
    return {
        "projects": projects,
        "projects_by_id": projects_by_id,
        "wbs_nodes": wbs_nodes,
        "tranches": tranches,
        "raw": raw,
    }


def _programme_hierarchy_module():
    try:
        import programme_hierarchy  # type: ignore

        return programme_hierarchy
    except Exception:
        return None


def load_record(paths: Any = None, config: Any = None) -> dict:
    """Load and normalise the programme hierarchy record.

    `paths` may be None (the repository's docs/design/data records), a directory, a JSON file,
    a list of files, or an already-loaded mapping. When `scripts/ci/programme_hierarchy.py` is
    present its `load_record(paths, config=None)` is used; the pure-Python reader below is the
    offline fallback for compact fixtures and for environments without that module.
    """
    module = _programme_hierarchy_module()
    if isinstance(paths, dict):
        if "project_by_key" in paths and "work_packages" in paths:
            return paths
        return _normalise_record(paths)
    if module is not None and hasattr(module, "load_record"):
        module_config = config if isinstance(config, getattr(module, "LinkConfig", ())) else None
        if module_config is None:
            try:
                module_config = module.LinkConfig()
            except Exception:
                module_config = None
        if paths is None:
            paths_arg: Any = [str(REPO_ROOT / "docs" / "design" / "data")]
        elif isinstance(paths, (str, Path)):
            paths_arg = [str(paths)]
        elif isinstance(paths, (list, tuple)):
            paths_arg = [str(item) for item in paths]
        else:
            paths_arg = None
        if paths_arg is not None:
            try:
                loaded = module.load_record(paths_arg, module_config)
                if isinstance(loaded, dict) and (
                    loaded.get("projects") or loaded.get("work_packages")
                ):
                    return loaded
            except Exception:
                pass
    data_parts: list[Any] = []
    candidates: list[Path] = []
    if paths is None:
        candidates = [
            REPO_ROOT / "docs" / "design" / "data" / "programme.json",
            REPO_ROOT / "docs" / "design" / "data" / "msp.json",
        ]
    elif isinstance(paths, (str, Path)):
        path = Path(paths)
        if path.is_dir():
            for name in ("record.json", "programme.json", "msp.json"):
                candidate = path / name
                if candidate.exists():
                    candidates.append(candidate)
        else:
            candidates = [path]
    elif isinstance(paths, (list, tuple)):
        for item in paths:
            path = Path(item)
            if path.is_dir():
                for name in ("record.json", "programme.json", "msp.json"):
                    candidate = path / name
                    if candidate.exists():
                        candidates.append(candidate)
            else:
                candidates.append(path)
    for candidate in candidates:
        try:
            data_parts.append(_read_json(candidate))
        except (OSError, json.JSONDecodeError):
            continue
    combined: dict[str, Any] = {}
    for part in data_parts:
        if isinstance(part, dict):
            for key, value in part.items():
                if key in ("projects", "wbs_nodes", "work_packages", "tranches") and key in combined:
                    if isinstance(combined[key], list) and isinstance(value, list):
                        combined[key] = combined[key] + value
                    continue
                combined[key] = value
    return _normalise_record(combined)


def _to_module_record(record: Any, module) -> dict:
    """A record shaped for programme_hierarchy.resolve_issue (project_by_key/work_packages)."""
    if isinstance(record, dict) and "project_by_key" in record and "work_packages" in record:
        return record
    normalised = _normalise_record(record)
    projects = list(normalised["projects"].values())
    for project in projects:
        project["tranche_number"] = project.get("tranche")
        project.setdefault("declared_meta_tranche", project.get("tranche"))
    work_packages = [
        {
            "id": node["id"],
            "project_id": node.get("project_id") or "",
            "title": node.get("title") or "",
            "status": node.get("status") or "open",
            "kind": node.get("kind") or "work_package",
            "card_id": None,
            "position": None,
        }
        for node in normalised["wbs_nodes"].values()
        if node.get("kind") == "work_package"
    ]
    return {
        "projects": projects,
        "project_by_id": {project["id"]: project for project in projects if project.get("id")},
        "project_by_key": {project["key"]: project for project in projects if project.get("key")},
        "work_packages": work_packages,
        "wbs_nodes": list(normalised["wbs_nodes"].values()),
        "tranches": list(normalised["tranches"].values()),
        "tranche_by_number": {number: row for number, row in normalised["tranches"].items()},
        "issues": [],
        "progress": {},
    }


def _parse_tranche_number(value: str | None) -> int | None:
    if value is None:
        return None
    text = value.strip().strip("`*").strip()
    if not text or text in {"—", "-"}:
        return None
    match = re.match(r"^(?:tranche\s*)?T?(\d+)\b", text, re.IGNORECASE)
    if not match:
        match = re.search(r"\bT(\d+)\b", text)
    return int(match.group(1)) if match else None


def programme_tranche_value(body: str) -> str | None:
    content = issue_contract.section_lines(body, "Programme")
    if content is None:
        return None
    for line in content:
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) == 2 and cells[0].strip().lower() == "tranche":
            return cells[1].strip()
    return None


def _project_has_work_packages(record: dict, project_id: str) -> int:
    return sum(
        1
        for node in record["wbs_nodes"].values()
        if node.get("kind") == "work_package" and node.get("project_id") == project_id
    )


def _record_has_projects(record: Any) -> bool:
    """Whether a normalised or module-shaped programme record names at least one project."""
    if not isinstance(record, dict):
        return False
    for key in ("project_by_key", "projects", "projects_by_id"):
        value = record.get(key)
        if isinstance(value, dict) and value:
            return True
        if isinstance(value, list) and value:
            return True
    return False


def hierarchy_gaps(
    issue: dict,
    record: Any,
    config: dict | None = None,
    since: dt.date = HIERARCHY_SINCE,
) -> list[str]:
    """The hierarchy gaps for one unit issue created on/after `since` (older: []).

    Uses `programme_hierarchy.resolve_issue` and its `LinkConfig` when present (require the
    milestone and the work-package link when the project has work packages), plus the
    `issue_contract` Programme parser for the forward-only Tranche presence/resolution rule.
    Checks: exactly one known project key label; Programme Tranche resolves and equals the
    project's tranche; every `wp:<uuid>` resolves to a `work_package` node of that project and
    a project with WBS work packages names at least one; milestone is `T<tranche>`.
    """
    config = config or {}
    issue = normalise_issue(issue)
    labels = set(issue["labels"])
    if "unit" not in labels or "rollup" in labels:
        return []
    created = parse_date(issue.get("created"))
    if created is None or created < since:
        return []

    module = _programme_hierarchy_module()
    if module is not None and hasattr(module, "resolve_issue") and hasattr(module, "LinkConfig"):
        if isinstance(record, dict):
            module_record = (
                record
                if "project_by_key" in record and "work_packages" in record
                else _to_module_record(record, module)
            )
        else:
            loaded = load_record(record, config)
            module_record = _to_module_record(loaded, module)
        if not _record_has_projects(module_record):
            raise InstrumentFailure(
                "issue_integrity: the programme record carries no projects; "
                "cannot evaluate hierarchy binding"
            )
        ph_config = module.LinkConfig(
            require_work_package=bool(config.get("require_work_package", True)),
            require_milestone=bool(config.get("require_milestone", True)),
            issue_label="unit",
        )
        module_issue = {
            "number": issue["number"],
            "title": issue["title"],
            "state": issue["state"] or "OPEN",
            "stateReason": issue["state_reason"],
            "createdAt": issue["created"],
            "body": issue["body"],
            "labels": issue["labels"],
            "milestone": issue["milestone"],
        }
        resolution = module.resolve_issue(module_issue, module_record, ph_config)
        gaps: list[str] = []
        codes: set[str] = set()
        for gap in resolution.get("gaps") or []:
            message = gap.get("message") if isinstance(gap, dict) else str(gap)
            code = gap.get("code") if isinstance(gap, dict) else ""
            if code:
                codes.add(code)
            if message and message not in gaps:
                gaps.append(message)

        tranche_value = programme_tranche_value(issue["body"])
        parsed_tranche = (
            module.parse_tranche_field(tranche_value)
            if hasattr(module, "parse_tranche_field")
            else _parse_tranche_number(tranche_value)
        )
        if parsed_tranche is None and "no_programme_field" not in codes:
            if tranche_value is None:
                gaps.append("`Programme` Tranche row is missing")
            elif tranche_value.strip() not in {"", "—", "-"}:
                gaps.append(
                    f"`Programme` Tranche value {tranche_value!r} does not resolve to a "
                    "tranche number"
                )
            else:
                gaps.append("`Programme` Tranche value is empty")

        # When the project could not be resolved, programme_hierarchy has no project tranche to
        # compare the milestone with; still report the milestone expected from the issue's
        # resolved Programme Tranche.
        if "missing_milestone" not in codes and "milestone_mismatch" not in codes:
            if resolution.get("project") is None and parsed_tranche is not None:
                expected_milestone = f"T{parsed_tranche}"
                milestone = issue.get("milestone") or ""
                if not milestone:
                    gaps.append(f"no milestone {expected_milestone}")
                elif milestone != expected_milestone:
                    gaps.append(
                        f"milestone {milestone} does not match expected "
                        f"{expected_milestone}"
                    )
        return gaps

    # Pure-Python fallback when programme_hierarchy.py is absent.
    normalised = (
        record
        if isinstance(record, dict) and {"projects", "wbs_nodes"} <= set(record.keys())
        else load_record(record, config)
    )
    if not isinstance(normalised, dict) or "projects" not in normalised:
        normalised = _normalise_record(normalised)
    if not _record_has_projects(normalised):
        raise InstrumentFailure(
            "issue_integrity: the programme record carries no projects; "
            "cannot evaluate hierarchy binding"
        )
    projects = normalised["projects"]
    wbs_nodes = normalised["wbs_nodes"]

    gaps = []
    project_matches = [name for name in sorted(labels) if name in projects]
    project = None
    if not project_matches:
        gaps.append("no project-key label")
    elif len(project_matches) > 1:
        gaps.append(f"more than one project-key label: {', '.join(project_matches)}")
    else:
        project = projects[project_matches[0]]

    tranche_value = programme_tranche_value(issue["body"])
    issue_tranche = _parse_tranche_number(tranche_value)
    if tranche_value is None:
        gaps.append("`Programme` Tranche row is missing")
    elif issue_tranche is None:
        gaps.append(
            f"`Programme` Tranche value {tranche_value!r} does not resolve to a tranche number"
        )
    expected_tranche: int | None = issue_tranche
    if project is not None:
        project_tranche_raw = project.get("tranche")
        try:
            project_tranche = int(project_tranche_raw) if project_tranche_raw is not None else None
        except (TypeError, ValueError):
            project_tranche = None
        if project_tranche is None:
            gaps.append(f"project {project['key']} has no tranche in the record")
        else:
            expected_tranche = project_tranche
            if issue_tranche is not None and issue_tranche != project_tranche:
                gaps.append(
                    f"Programme Tranche says {issue_tranche}, project {project['key']} is in "
                    f"tranche {project_tranche}"
                )

    wp_labels = sorted(label for label in labels if label.startswith("wp:"))
    if project is not None:
        for label in wp_labels:
            node_id = label[3:]
            try:
                uuid.UUID(node_id)
                valid_uuid = True
            except (ValueError, AttributeError):
                valid_uuid = False
            if not valid_uuid:
                gaps.append(f"label {label} is not a WBS node UUID")
                continue
            node = wbs_nodes.get(node_id)
            if node is None:
                gaps.append(f"label {label} names no work_package node")
            elif node.get("kind") != "work_package":
                gaps.append(f"label {label} names a {node.get('kind') or 'unknown'} node, not a work_package")
            elif node.get("project_id") != project["id"]:
                owner = normalised["projects_by_id"].get(node.get("project_id") or "", {})
                owner_name = owner.get("key") or node.get("project_id") or "another project"
                gaps.append(
                    f"label {label} belongs to project {owner_name}, not {project['key']}"
                )
        wp_count = _project_has_work_packages(normalised, project["id"])
        if wp_count and not wp_labels:
            gaps.append(
                f"project {project['key']} has work packages but the issue carries no "
                "wp:<uuid> label"
            )

    if expected_tranche is not None:
        expected_milestone = f"T{expected_tranche}"
        milestone = issue.get("milestone") or ""
        if not milestone:
            gaps.append(f"no milestone {expected_milestone}")
        elif milestone != expected_milestone:
            gaps.append(
                f"milestone {milestone} does not match expected {expected_milestone}"
            )
    return gaps


# --------------------------------------------------------------------------- comments / actions


def body_hash(text: str) -> str:
    normalised = "\n".join(line.rstrip() for line in text.replace("\r\n", "\n").split("\n"))
    return hashlib.sha256(normalised.encode("utf-8")).hexdigest()


def closure_comment(issue_number: int, result: dict) -> str:
    reasons = "\n".join(f"- {reason}" for reason in result["reasons"]) or "- (no detail)"
    core = (
        f"**Issue integrity gate — closure reopened**\n\n"
        f"#{issue_number} was closed as `{result.get('kind')}` without protocol evidence "
        f"(class `{result.get('class')}`). The issue is reopened so the recorded evidence can be "
        "completed before it closes.\n\n"
        f"{reasons}\n\n"
        "A `unit` issue closes only with a merged closing PR (`Closes/Fixes/Resolves #N`), an "
        "adoption record, or a recorded completion class; `NOT_PLANNED` requires an explicit "
        "recorded disposition (`duplicate of #N`, `superseded by #N`, `owner decision`, ...). "
        "See `docs/plans/03-DELIVERY.md` § Closure rule."
    )
    digest = body_hash(core)
    return (
        f"{CLOSURE_MARKER}\n"
        f"<!-- issue-integrity:hash:{digest} -->\n"
        f"{core}\n"
    )


def hierarchy_comment(issue_number: int, gaps: list[str]) -> str:
    reasons = "\n".join(f"- {gap}" for gap in gaps) or "- (no detail)"
    core = (
        f"**Issue integrity gate — programme hierarchy gaps**\n\n"
        f"#{issue_number} must bind to the programme hierarchy (tranche -> project -> work "
        "package) before it is claimed:\n\n"
        f"{reasons}\n\n"
        "See `docs/plans/03-DELIVERY.md` § Hierarchy binding."
    )
    digest = body_hash(core)
    return (
        f"{HIERARCHY_MARKER}\n"
        f"<!-- issue-integrity:hash:{digest} -->\n"
        f"{core}\n"
    )


def marker_present(comments: Any, marker: str) -> bool:
    return any(
        marker in (comment.get("body") or "") for comment in normalise_comments(comments)
    )


def comment_already_posted(comments: Any, marker: str, digest: str) -> bool:
    for comment in normalise_comments(comments):
        body = comment.get("body") or ""
        if marker not in body:
            continue
        match = HASH_MARKER_RE.search(body)
        if match is None or match.group(1) == digest:
            return True
    return False


def _marker_hash(body: str) -> str:
    match = HASH_MARKER_RE.search(body)
    return match.group(1) if match else ""


def default_gh_runner(args: list[str]) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["gh", *args], capture_output=True, text=True, check=False, timeout=120
    )


def _gh_ok(runner: Callable[[list[str]], subprocess.CompletedProcess], args: list[str]) -> str:
    result = runner(args)
    if result.returncode != 0:
        raise RuntimeError(f"gh {' '.join(args)}: {(result.stderr or '').strip()}")
    return result.stdout or ""


def post_marker_comment(
    repo: str,
    issue_number: int,
    body: str,
    existing_comments: Any,
    marker: str,
    *,
    apply: bool,
    gh_runner: Callable[[list[str]], subprocess.CompletedProcess] | None = None,
) -> bool:
    """Post `body` once (marker + body hash). Returns True when a comment would be posted."""
    digest = _marker_hash(body)
    if comment_already_posted(existing_comments, marker, digest):
        return False
    if not apply:
        return True
    runner = gh_runner or default_gh_runner
    _gh_ok(runner, ["issue", "comment", str(issue_number), "--repo", repo, "--body", body])
    return True


def reopen_issue(
    repo: str,
    issue_number: int,
    *,
    apply: bool,
    gh_runner: Callable[[list[str]], subprocess.CompletedProcess] | None = None,
) -> bool:
    if not apply:
        return True
    runner = gh_runner or default_gh_runner
    _gh_ok(runner, ["issue", "reopen", str(issue_number), "--repo", repo])
    return True


def apply_closure_gate(
    repo: str,
    issue: dict,
    result: dict,
    *,
    apply: bool,
    gh_runner: Callable[[list[str]], subprocess.CompletedProcess] | None = None,
) -> dict:
    """Comment and reopen a premature closure; returns what was done (or would be done)."""
    commented = False
    reopened = False
    body = closure_comment(issue["number"], result)
    if not result["valid"]:
        commented = post_marker_comment(
            repo,
            issue["number"],
            body,
            issue.get("comments"),
            CLOSURE_MARKER,
            apply=apply,
            gh_runner=gh_runner,
        )
        reopened = True
        reopen_issue(repo, issue["number"], apply=apply, gh_runner=gh_runner)
        if apply and commented:
            issue.setdefault("comments", []).append(
                {"body": body, "created_at": "applied"}
            )
    return {"commented": commented, "reopened": reopened}


def apply_hierarchy_gate(
    repo: str,
    issue: dict,
    gaps: list[str],
    *,
    apply: bool,
    gh_runner: Callable[[list[str]], subprocess.CompletedProcess] | None = None,
) -> dict:
    commented = False
    if gaps:
        body = hierarchy_comment(issue["number"], gaps)
        commented = post_marker_comment(
            repo,
            issue["number"],
            body,
            issue.get("comments"),
            HIERARCHY_MARKER,
            apply=apply,
            gh_runner=gh_runner,
        )
        if apply and commented:
            issue.setdefault("comments", []).append(
                {"body": body, "created_at": "applied"}
            )
    return {"commented": commented}


# --------------------------------------------------------------------------- live / fixtures


def _paginate_graphql(
    repo: str, query: str, root_key: str, last: Callable[[dict], bool] = lambda _node: False
) -> list[dict]:
    """Every node, or with `last` those up to the page on which it says that the rest is not needed."""
    owner, _, name = repo.partition("/")
    nodes: list[dict] = []
    after: str | None = None
    for _ in range(100):
        args = [
            "api",
            "graphql",
            "-f",
            f"query={query}",
            "-F",
            f"owner={owner}",
            "-F",
            f"name={name}",
        ]
        if after:
            args.extend(["-F", f"after={after}"])
        data = _gh_json(args)
        try:
            connection = data["data"]["repository"][root_key]
        except (KeyError, TypeError):
            raise InstrumentFailure(f"issue_integrity: unexpected graphql answer for {root_key}")
        nodes.extend(node for node in connection.get("nodes") or [] if isinstance(node, dict))
        page = connection.get("pageInfo") or {}
        if not page.get("hasNextPage") or (nodes and last(nodes[-1])):
            return nodes
        after = page.get("endCursor")
        if not after:
            return nodes
    raise InstrumentFailure(f"issue_integrity: pagination runaway on {root_key}")


CLOSED_UNITS_QUERY = """
query($owner:String!,$name:String!,$after:String){
  repository(owner:$owner,name:$name){
    issues(labels:["unit"],states:[CLOSED],first:100,after:$after){
      pageInfo{hasNextPage endCursor}
      nodes{
        number title stateReason createdAt closedAt body
        labels(first:50){nodes{name}}
        milestone{title}
        closedByPullRequestsReferences(first:10){nodes{number state merged mergedAt mergeCommit{oid} baseRefName}}
        comments(last:100){nodes{body createdAt}}
      }
    }
  }
}
"""

RECENTLY_CLOSED_QUERY = CLOSED_UNITS_QUERY.replace(
    'labels:["unit"],states:[CLOSED]', 'labels:["%s"],states:[CLOSED],filterBy:{since:"%s"}')

RECENTLY_MERGED_QUERY = """
query($owner:String!,$name:String!,$after:String){
  repository(owner:$owner,name:$name){
    pullRequests(states:[MERGED],first:100,after:$after,orderBy:{field:UPDATED_AT,direction:DESC}){
      pageInfo{hasNextPage endCursor}
      nodes{number title mergedAt updatedAt mergeCommit{oid} body headRefName baseRefName isCrossRepository state}
    }
  }
}
"""

MERGED_PULLS_QUERY = """
query($owner:String!,$name:String!,$after:String){
  repository(owner:$owner,name:$name){
    pullRequests(baseRefName:"main",states:[MERGED],first:100,after:$after){
      pageInfo{hasNextPage endCursor}
      nodes{number title mergedAt mergeCommit{oid} body headRefName baseRefName state}
    }
  }
}
"""

SINGLE_ISSUE_QUERY = """
query($owner:String!,$name:String!,$number:Int!){
  repository(owner:$owner,name:$name){
    issue(number:$number){
      number title state stateReason createdAt closedAt body
      labels(first:50){nodes{name}}
      milestone{title}
      closedByPullRequestsReferences(first:10){nodes{number state merged mergedAt mergeCommit{oid} baseRefName}}
      comments(last:100){nodes{body createdAt}}
    }
  }
}
"""


def fetch_single_issue_live(repo: str, number: int) -> dict:
    owner, _, name = repo.partition("/")
    data = _gh_json(
        [
            "api",
            "graphql",
            "-f",
            f"query={SINGLE_ISSUE_QUERY}",
            "-F",
            f"owner={owner}",
            "-F",
            f"name={name}",
            "-F",
            f"number={number}",
        ]
    )
    try:
        node = data["data"]["repository"]["issue"]
    except (KeyError, TypeError):
        raise InstrumentFailure(f"issue_integrity: issue #{number} not found in {repo}")
    if not isinstance(node, dict):
        raise InstrumentFailure(f"issue_integrity: issue #{number} not found in {repo}")
    return normalise_issue(node)


def fetch_merged_prs_live(repo: str) -> list[dict]:
    return [
        normalise_pull(node)
        for node in _paginate_graphql(repo, MERGED_PULLS_QUERY, "pullRequests")
    ]


def fetch_closed_unit_issues_live(repo: str) -> list[dict]:
    return [
        normalise_issue(node)
        for node in _paginate_graphql(repo, CLOSED_UNITS_QUERY, "issues")
    ]


def fetch_closing_prs_for_issue_live(repo: str, issue: dict) -> list[dict]:
    """Merged PRs whose body names `#N` (bounded), for a single-issue closure check."""
    number = issue["number"]
    if not issue.get("closing_refs"):
        # Only needed when GitHub shows no linked PR; still check the latest merged search.
        pass
    raw = _gh_json(
        [
            "pr",
            "list",
            "--repo",
            repo,
            "--state",
            "merged",
            "--search",
            f"#{number}",
            "--limit",
            "30",
            "--json",
            PULL_FIELDS,
        ]
    )
    return [normalise_pull(node) for node in raw if isinstance(node, dict)]


def load_comments_dir(directory: Path, issues: list[dict]) -> None:
    for issue in issues:
        number = issue["number"]
        for suffix in ("json", "md"):
            path = directory / f"{number}.{suffix}"
            if not path.exists():
                continue
            if suffix == "md":
                issue.setdefault("comments", []).append(
                    {"body": path.read_text(encoding="utf-8"), "created_at": ""}
                )
            else:
                try:
                    data = json.loads(path.read_text(encoding="utf-8"))
                except (OSError, json.JSONDecodeError):
                    continue
                issue.setdefault("comments", []).extend(normalise_comments(data))
            break


def load_fixture_issues(path: Path) -> list[dict]:
    data = _read_json(path)
    if isinstance(data, dict):
        data = data.get("issues") or data.get("nodes") or []
    return [normalise_issue(node) for node in data if isinstance(node, dict)]


def load_fixture_pulls(path: Path) -> list[dict]:
    data = _read_json(path)
    if isinstance(data, dict):
        data = data.get("pulls") or data.get("pull_requests") or data.get("nodes") or []
    return [normalise_pull(node) for node in data if isinstance(node, dict)]


def records_for_repo(repo_root: Path = REPO_ROOT) -> dict[str, Any]:
    return {
        "adopted": load_adopted_file(repo_root / "scripts" / "proof" / "adopted.json"),
        "superseded": load_superseded_file(repo_root / "scripts" / "proof" / "superseded.json"),
        "record": None,
    }


# --------------------------------------------------------------------------- live proof


def closing_pulls(issue: dict, pulls: list[dict]) -> list[dict]:
    """The merged PRs that close this issue, each once, with every field one of the sources knows."""
    found: dict[int, dict] = {}
    refs = [normalise_pull(ref) for ref in issue["closing_refs"] if isinstance(ref, dict)]
    closers = [
        pull for pull in pulls
        if any(int(match.group(1)) == issue["number"] for match in CLOSING_REF_RE.finditer(pull["body"]))
    ]
    for pull in refs + closers:
        if _is_merged_pr(pull):
            known = {key: value for key, value in found.get(pull["number"], {}).items() if value}
            found[pull["number"]] = {**pull, **known}
    return [found[number] for number in sorted(found)]


def fetch_rollups_live(repo: str, head: str) -> list[dict]:
    """The merged PRs that carried the branch `head` further up."""
    raw = _gh_json(["pr", "list", "--repo", repo, "--state", "merged", "--head", head,
                    "--limit", "50", "--json", PULL_FIELDS])
    return [normalise_pull(node) for node in raw if isinstance(node, dict)]


def on_main(
    repo: str, pull: dict, rollups: Callable[[str, str], list[dict]]
) -> tuple[dict | None, str]:
    """(the PR that brought this one to main, "") or (None, why there is none).

    ADR 0044: a work package is squashed into `project/<KEY>`, that into `tranche/<n>-<slug>`, that
    into main. Its own merge commit never reaches main, so the roll-up's commit is what is deployed.
    """
    seen: set[str] = set()
    current = pull
    while current["base_ref"] != "main":
        base = current["base_ref"]
        if not base:
            return None, f"the base branch of PR #{current['number']} could not be read"
        later = [
            row for row in ([] if base in seen else rollups(repo, base))
            # A fork can name its branch `project/<KEY>` too, and carries nothing of ours.
            if row["from_fork"] is False and row["merged_at"] and row["merged_at"] >= current["merged_at"]
        ]
        if not later:
            return None, f"not on main yet: PR #{current['number']} was merged into {base}"
        seen.add(base)
        # The first roll-up after this merge is the one that carried it.
        current = min(later, key=lambda row: row["merged_at"])
    return current, ""


def named_pulls(issue: dict, reasons: list[str]) -> list[int]:
    """Every other number the evidence names, in order. Which of them are PRs, GitHub says."""
    numbers = [int(found) for reason in reasons for found in re.findall(r"#(\d+)", reason)]
    return [number for number in dict.fromkeys(numbers) if number != issue["number"]]


def fetch_pull_live(repo: str, number: int) -> dict | None:
    """One pull request, or None when GitHub has none by that number (an issue) or does not answer."""
    done = subprocess.run(
        ["gh", "pr", "view", str(number), "--repo", repo, "--json",
         PULL_FIELDS],
        capture_output=True, text=True, check=False,
    )
    if done.returncode != 0:
        return None
    return normalise_pull(json.loads(done.stdout))


def live_proof_refusal(
    repo: str,
    issue: dict,
    pulls: list[dict],
    adopted: Any = None,
    superseded: Any = None,
    prove: Callable[[str, str], tuple[bool, str]] = walk_live.live_proof,
    read_pull: Callable[[str, int], dict | None] = fetch_pull_live,
    rollups: Callable[[str, str], list[dict]] = fetch_rollups_live,
) -> str | None:
    """Why a closed `unit` or `work-package` issue is not done yet, or None. Unknown is not proven.

    The closure gate leaves a `work-package` anchor alone (`not_unit`), so its evidence is read
    here, by the same rule as a unit's and without the content contract, which says nothing about
    what is live.
    """
    labels = set(issue["labels"])
    if not labels & DELIVERY_LABELS or "rollup" in labels:
        return None
    if issue["state_reason"] == "NOT_PLANNED":
        # Nothing was delivered. Whether that was explained is the closure gate's question.
        return None
    closed = parse_date(issue["closed_at"])
    if closed is not None and closed < LIVE_PROOF_SINCE:
        return None
    result = classify_closure(
        {**issue, "labels": [*labels, "unit"]}, pulls, None, adopted, {"contract_check": False},
        superseded=superseded,
    )
    if not result["valid"]:
        return f"not proven live: {result['reasons'][0]}"
    if result["class"] in NOTHING_TO_PROVE:
        return None
    if result["class"] == "merged_pr":
        delivered = closing_pulls(issue, pulls)
    else:
        # The work was done elsewhere: then that is what has to be live.
        named = [read_pull(repo, number) for number in named_pulls(issue, result["reasons"])]
        delivered = [pull for pull in named if pull and pull["state"] == "MERGED"]
        if not delivered:
            return (f"not proven live: the closure is recorded as `{result['class']}`, but names no merged "
                    f"PR that could be read: {result['reasons'][0]}")
    if not delivered:
        return "not proven live: its closing PR could not be read"
    # A PR that also reached main on its own needs no roll-up: only what is on main can be deployed.
    direct = [pull for pull in delivered if pull["base_ref"] == "main"]
    for pull in direct or delivered:
        carrier, why = on_main(repo, pull, rollups)
        if carrier is None:
            return f"not proven live: {why}"
        name = f"PR #{pull['number']}"
        if carrier is not pull:
            name += f" (on main with PR #{carrier['number']})"
        if not carrier["merge_commit"]:
            return f"not proven live: the merge commit of {name} could not be read"
        proven, reason = prove(repo, carrier["merge_commit"])
        if not proven:
            return f"not proven live: {name}: {reason}"
    return None


# --------------------------------------------------------------------------- unproven closures


def fetch_recent_closures_live(repo: str) -> list[dict]:
    """The delivery issues closed since the live proof is asked for, each once."""
    found: dict[int, dict] = {}
    for label in sorted(DELIVERY_LABELS):
        query = RECENTLY_CLOSED_QUERY % (label, f"{LIVE_PROOF_SINCE}T00:00:00Z")
        for node in _paginate_graphql(repo, query, "issues"):
            found[node["number"]] = normalise_issue(node)
    return [found[number] for number in sorted(found)]


def fetch_recent_merges_live(repo: str) -> list[dict]:
    """The merged PRs of that period, on every base. One bulk read: a search per issue every quarter
    of an hour would use up the token's hourly limit."""
    nodes = _paginate_graphql(repo, RECENTLY_MERGED_QUERY, "pullRequests",
                              lambda node: node["updatedAt"] < f"{LIVE_PROOF_SINCE}")
    return [normalise_pull(node) for node in nodes]


def local_prover(repo: str) -> tuple[Callable[[str, str], tuple[bool, str]], str]:
    """(`walk_live.live_proof` for many commits: one read of the record, then the full checkout; what it proves).

    No record at all is an answer: nothing is proven. A failed read is not, and stops the check.
    """
    try:
        version, why = walk_live.published_version(repo, walk_live.published_record(repo))
    except walk_live.GitHubError as error:
        if "HTTP 404" not in str(error):
            raise InstrumentFailure(f"the live proof could not be read: {error}") from error
        version, why = None, "no complete green live run has been published yet"
    if version and walk_live.git("cat-file", "-e", f"{version}^{{commit}}").returncode != 0:
        walk_live.git("fetch", "-q", "origin", "+refs/heads/main:refs/remotes/origin/main")

    def prove(_repo: str, sha: str) -> tuple[bool, str]:
        if version is None:
            return False, why
        return walk_live.is_ancestor(sha, version), "the last version with a complete green live run does not contain it"

    return prove, f"Last version proven live: `{version}`." if version else f"No version is proven live: {why}."


def unproven_closures(
    repo: str,
    issues: list[dict],
    merges: list[dict],
    now: dt.datetime,
    prove: Callable[[str, str], tuple[bool, str]],
    adopted: Any = None,
    superseded: Any = None,
    search: Callable[[str, dict], list[dict]] = fetch_closing_prs_for_issue_live,
    read_pull: Callable[[str, int], dict | None] = fetch_pull_live,
    rollups: Callable[[str, str], list[dict]] = fetch_rollups_live,
) -> tuple[list[tuple[dict, str]], int]:
    """([(issue, why it is not done)], how many are too fresh to judge)."""
    known = {pull["number"]: pull for pull in merges}
    carried: dict[str, list[dict]] = {}

    def pull_of(_repo: str, number: int) -> dict | None:
        if number not in known:
            known[number] = read_pull(repo, number)
        return known[number]

    def rollups_of(_repo: str, head: str) -> list[dict]:
        if head not in carried:
            carried[head] = [row for row in merges if row["head_ref"] == head] or rollups(repo, head)
        return carried[head]

    rows, fresh = [], 0
    for issue in issues:
        closed = parse_datetime(issue["closed_at"])
        if closed is not None and closed.date() < LIVE_PROOF_SINCE:
            continue
        if closed is not None and now - closed < PROOF_GRACE:
            fresh += 1
            continue
        pulls = closing_pulls(issue, merges)
        refusal = live_proof_refusal(repo, issue, pulls, adopted, superseded, prove, pull_of, rollups_of)
        if refusal and not pulls:
            # Its PR may have been merged before that period.
            pulls = search(repo, issue)
            refusal = live_proof_refusal(repo, issue, pulls, adopted, superseded, prove, pull_of, rollups_of)
        if refusal:
            rows.append((issue, refusal.removeprefix("not proven live: ")))
    return rows, fresh


def unproven_body(rows: list[tuple[dict, str]], proven: str) -> str:
    """The list as inert text: a real reference would leave a mark on every issue it names."""
    lines = [
        UNPROVEN_MARKER, "",
        "These issues are closed, but their work is not proven live, so it does not count as done "
        "(docs/plans/03-DELIVERY.md, Closure rule). The list is kept by `merge-flow.yml`: an issue leaves it "
        "when its merge is in a live version on which the complete live corpus passed. Nothing here is "
        "reopened, and this issue closes itself when the list is empty.", "", proven, "",
    ]
    size = sum(map(len, lines))
    for place, (issue, why) in enumerate(rows):
        name = f"issue {issue['number']}: {issue['title']}"
        row = f"- {walk_live.code(name)} {walk_live.code(why)}"
        size += len(row) + 1
        if size > MAX_UNPROVEN_BODY:
            lines.append(f"- and {len(rows) - place} more")
            break
        lines.append(row)
    return "\n".join(lines) + "\n"


def keep_unproven_list(repo: str, rows: list[tuple[dict, str]], proven: str, apply: bool,
                       gh: Callable[[list[str]], str] = walk_live.gh) -> str:
    """Bring the one tracking issue in line with the list; write only what changed."""
    listed = json.loads(gh(["issue", "list", "--repo", repo, "--label", UNPROVEN_LABEL, "--state", "all",
                            "--limit", "100", "--json", "number,state,body"]))
    ours = [row for row in listed if UNPROVEN_MARKER in (row.get("body") or "")]
    issue = min(ours, key=lambda row: row["number"]) if ours else None
    is_open = issue is not None and issue["state"] == "OPEN"
    body = unproven_body(rows, proven)
    if not rows:
        act = "close" if is_open else ""
    elif issue is None:
        act = "create"
    elif not is_open:
        act = "reopen"
    else:
        act = "" if issue["body"].replace("\r\n", "\n").strip() == body.strip() else "edit"
    if not act:
        return "nothing to change"
    if not apply:
        return f"dry run, would {act} the tracking issue and wrote nothing"
    if act == "create":
        gh(["label", "create", UNPROVEN_LABEL, "--repo", repo, "--force", "--color", "D93F0B",
            "--description", "Closed work that is not proven live"])
        return gh(["issue", "create", "--repo", repo, "--title", UNPROVEN_TITLE, "--label", UNPROVEN_LABEL,
                   "--body", body]).strip()
    number = str(issue["number"])
    gh(["issue", "edit", number, "--repo", repo, "--body", body])
    if act != "edit":
        gh(["issue", act, number, "--repo", repo])
    return f"tracking issue {number}: {act}"


# --------------------------------------------------------------------------- reopen-premature


def reopen_premature(
    issues: list[dict],
    merged_prs: list[dict] | None = None,
    *,
    adopted: Any = None,
    superseded: Any = None,
    config: dict | None = None,
    repo: str = "nonagenticai/conveyor",
    apply: bool = False,
    since_closure: str | None = None,
    gh_runner: Callable[[list[str]], subprocess.CompletedProcess] | None = None,
) -> dict:
    """Audit/apply historical premature closures. Returns the machine-readable report."""
    config = config or {}
    since_dt = parse_datetime(since_closure) if since_closure else None
    pulls = [normalise_pull(pr) if isinstance(pr, dict) else pr for pr in (merged_prs or [])]
    pulls = [pull for pull in pulls if isinstance(pull, dict)]
    adopted_map = normalise_adopted(adopted)
    call_config = {
        **config,
        "_prepared_pulls": True,
        "merged_pr_index": _index_pulls(pulls),
    }
    superseded_map = normalise_superseded(superseded)

    premature: list[dict] = []
    skipped: dict[str, int] = {}
    actions: list[dict] = []
    valid_classes: dict[str, int] = {}
    contract_gaps_not_reopened: list[dict] = []

    for raw_issue in sorted(issues, key=lambda item: int(item.get("number") or 0)):
        issue = normalise_issue(raw_issue)
        number = issue["number"]
        if issue.get("state") and issue["state"] != "CLOSED":
            skipped["already_open"] = skipped.get("already_open", 0) + 1
            continue
        if since_dt is not None:
            closed_dt = parse_datetime(issue.get("closed_at"))
            if closed_dt is None or closed_dt < since_dt:
                skipped["before_since_closure"] = skipped.get("before_since_closure", 0) + 1
                continue
        labels = set(issue["labels"])
        if "unit" not in labels or "rollup" in labels:
            skipped["not_unit"] = skipped.get("not_unit", 0) + 1
            continue
        # Idempotency: a closure marker comment proves a previous run already handled it.
        if marker_present(issue.get("comments"), CLOSURE_MARKER):
            skipped["already_marked"] = skipped.get("already_marked", 0) + 1
            continue

        result = classify_closure(
            issue,
            pulls,
            None,
            adopted_map,
            call_config,
            superseded=superseded_map,
        )
        if result["valid"]:
            valid_classes[result["class"]] = valid_classes.get(result["class"], 0) + 1
            continue
        if result["class"] == "contract_incomplete" and not config.get(
            "include_contract_gaps", False
        ):
            # Historical remediation reopens closures without delivery evidence (the owner's
            # "lacks a linked merged PR" set). A contract_incomplete closure already carries a
            # merged PR / adoption / recorded delivery class; reopening it would re-queue
            # delivered work for a documentation-format gap. It stays in the report so the
            # gap is visible; --include-contract-gaps opts into reopening it as well.
            skipped["contract_incomplete_delivered"] = (
                skipped.get("contract_incomplete_delivered", 0) + 1
            )
            contract_gaps_not_reopened.append(
                {
                    "issue": number,
                    "title": issue["title"],
                    "evidence_class": result.get("evidence_class"),
                    "reasons": result["reasons"],
                }
            )
            continue
        entry = {
            "issue": number,
            "title": issue["title"],
            "state_reason": issue["state_reason"],
            "closed_at": issue["closed_at"],
            "class": result["class"],
            "kind": result["kind"],
            "reasons": result["reasons"],
        }
        premature.append(entry)
        if apply:
            done = apply_closure_gate(
                repo, issue, result, apply=True, gh_runner=gh_runner
            )
            actions.append({"issue": number, **done})
            # Refresh the source node too, so a second in-process run is idempotent.
            if isinstance(raw_issue, dict):
                raw_issue["comments"] = issue.get("comments", [])

    # Include the action list in dry-run too (what would happen), so callers/tests can assert.
    planned = [
        {"issue": entry["issue"], "commented": True, "reopened": True}
        for entry in premature
    ]
    return {
        "schema": "issue-integrity-premature/v1",
        "repo": repo,
        "since_closure": since_closure or "",
        "applied": bool(apply),
        "summary": {
            "considered": len(issues),
            "premature": len(premature),
            "valid": sum(valid_classes.values()),
            "valid_classes": valid_classes,
            "skipped": skipped,
            "applied_actions": len(actions) if apply else 0,
        },
        "premature": premature,
        "contract_incomplete_not_reopened": contract_gaps_not_reopened,
        "actions": actions if apply else planned,
    }


def reopen_premature_markdown(report: dict) -> str:
    summary = report["summary"]
    lines = [
        "# Issue integrity — premature closures",
        "",
        f"- repo: `{report['repo']}`",
        f"- mode: {'apply' if report['applied'] else 'dry-run'}",
        f"- considered: {summary['considered']}",
        f"- premature: {summary['premature']}",
        f"- valid: {summary['valid']}",
        f"- skipped: {json.dumps(summary['skipped'], sort_keys=True)}",
        (
            f"- contract-incomplete delivered closures not reopened: "
            f"{len(report.get('contract_incomplete_not_reopened', []))} "
            f"(use --include-contract-gaps to reopen them)"
            if report.get("contract_incomplete_not_reopened")
            else "- contract-incomplete delivered closures not reopened: 0"
        ),
        "",
    ]
    if not report["premature"]:
        lines.append("No premature closures found.")
        return "\n".join(lines) + "\n"
    lines.extend(
        [
            "| Issue | State reason | Class | Closed | Reasons |",
            "|---|---|---|---|---|",
        ]
    )
    for entry in report["premature"]:
        reasons = "; ".join(entry["reasons"]).replace("|", "\\|").replace("\n", " ")
        lines.append(
            f"| #{entry['issue']} | {entry['state_reason']} | {entry['class']} | "
            f"{entry['closed_at']} | {reasons} |"
        )
    return "\n".join(lines) + "\n"


# --------------------------------------------------------------------------- self-test


def _self_test() -> int:
    created = "2026-12-10T00:00:00Z"
    issue = {
        "number": 1,
        "title": "unit: thing",
        "body": "## Goal\nx",
        "state": "CLOSED",
        "stateReason": "COMPLETED",
        "createdAt": created,
        "closedAt": "2026-12-21T00:00:00Z",
        "labels": ["unit"],
        "comments": [],
    }
    # Non-unit is never touched.
    rollup = classify_closure({**issue, "labels": ["rollup"]})
    assert rollup["class"] == "not_unit" and rollup["valid"], rollup
    # Merged PR valid (contract exempt for a pre-2026-12-10 date with a minimal body only when
    # contract_check is disabled; here exercise the evidence rule with the contract switch off).
    merged = classify_closure(
        issue,
        [{"number": 9, "body": "Closes #1", "merged": True, "state": "MERGED"}],
        config={"contract_check": False},
    )
    assert merged["valid"] and merged["class"] == "merged_pr", merged
    # Completed without evidence is premature.
    unknown = classify_closure({**issue, "createdAt": "2026-11-01T00:00:00Z"})
    assert not unknown["valid"] and unknown["class"] == "unknown", unknown
    # NOT_PLANNED bare is premature; recorded supersede is valid.
    bare = classify_closure({**issue, "stateReason": "NOT_PLANNED"})
    assert not bare["valid"] and bare["class"] == "not_planned_unexplained", bare
    superseded = classify_closure(
        {**issue, "stateReason": "NOT_PLANNED", "comments": [{"body": "Superseded by #42."}]}
    )
    assert superseded["valid"] and superseded["class"] == "supersede", superseded
    # Hierarchy fixture.
    record = _normalise_record(
        {
            "projects": [{"key": "P1", "id": "proj-1", "meta": {"tranche": 1}}],
            "wbs_nodes": [
                {
                    "id": "11111111-1111-1111-1111-111111111111",
                    "kind": "work_package",
                    "project_id": "proj-1",
                }
            ],
        }
    )
    good = {
        "number": 2,
        "title": "unit: new",
        "body": "## Programme\n\n| Field | Value |\n|---|---|\n| Tranche | 1 |\n",
        "createdAt": "2026-12-22T10:00:00Z",
        "labels": ["unit", "P1", "wp:11111111-1111-1111-1111-111111111111"],
        "milestone": {"title": "T1"},
    }
    assert hierarchy_gaps(good, {**record, "_normalised_record": True}) == [], hierarchy_gaps(
        good, {**record, "_normalised_record": True}
    )
    bad = hierarchy_gaps(
        {**good, "labels": ["unit"], "milestone": {"title": None}, "createdAt": "2026-12-22"},
        {**record, "_normalised_record": True},
    )
    assert any("project-key" in gap for gap in bad), bad
    # Idempotent comment.
    body = closure_comment(1, unknown)
    assert comment_already_posted([{"body": body}], CLOSURE_MARKER, _marker_hash(body))
    # Reopen-premature: dry-run vs apply with an injected gh runner.
    calls: list[list[str]] = []

    def fake_gh(args: list[str]):
        calls.append(args)
        return subprocess.CompletedProcess(args, 0, "", "")

    fixture_issues = [
        {
            **issue,
            "number": 10,
            "createdAt": "2026-12-10T00:00:00Z",
            "labels": ["unit"],
            "stateReason": "COMPLETED",
            "comments": [],
        },
        {
            **issue,
            "number": 11,
            "createdAt": "2026-12-10T00:00:00Z",
            "labels": ["unit"],
            "stateReason": "COMPLETED",
            "closedByPullRequestsReferences": [{"number": 70, "state": "MERGED", "merged": True}],
            "comments": [],
        },
    ]
    dry = reopen_premature(
        fixture_issues,
        [],
        adopted={},
        superseded={},
        config={"contract_check": False},
        apply=False,
        gh_runner=fake_gh,
    )
    assert dry["summary"]["premature"] == 1 and dry["premature"][0]["issue"] == 10, dry
    assert calls == [], calls
    applied = reopen_premature(
        fixture_issues,
        [],
        adopted={},
        superseded={},
        config={"contract_check": False},
        apply=True,
        gh_runner=fake_gh,
    )
    assert applied["summary"]["premature"] == 1, applied
    assert any(call[:2] == ["issue", "comment"] for call in calls), calls
    assert any(call[:2] == ["issue", "reopen"] for call in calls), calls
    calls.clear()
    second = reopen_premature(
        fixture_issues,
        [],
        adopted={},
        superseded={},
        config={"contract_check": False},
        apply=True,
        gh_runner=fake_gh,
    )
    assert second["summary"]["premature"] == 0, second
    assert calls == [], calls
    print("issue_integrity: self-test passed")
    return 0


# --------------------------------------------------------------------------- CLI


def _write_if(path: str | None, text: str) -> None:
    if path:
        target = Path(path)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text, encoding="utf-8")


def _load_fixtures_dir(directory: Path) -> dict[str, Any]:
    out: dict[str, Any] = {
        "issues": [],
        "pulls": [],
        "adopted": {},
        "superseded": {},
        "record": None,
    }
    issues_path = directory / "issues.json"
    if issues_path.exists():
        out["issues"] = load_fixture_issues(issues_path)
    for name in ("pulls.json", "prs.json"):
        pulls_path = directory / name
        if pulls_path.exists():
            out["pulls"] = load_fixture_pulls(pulls_path)
            break
    for name in ("adopted.json",):
        path = directory / name
        if path.exists():
            out["adopted"] = normalise_adopted(_read_json(path))
    if (directory / "superseded.json").exists():
        out["superseded"] = load_superseded_file(directory / "superseded.json")
    if (directory / "record.json").exists() or (directory / "programme.json").exists():
        out["record"] = load_record(directory)
    return out


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repo", default="nonagenticai/conveyor")
    parser.add_argument("--issue", type=int, help="issue number for one event")
    parser.add_argument(
        "--event",
        choices=["closed", "opened", "edited", "reopened"],
        help="the event to check for --issue",
    )
    parser.add_argument("--apply", action="store_true", help="write comments/reopen (default dry-run)")
    parser.add_argument("--record", help="programme hierarchy record path")
    parser.add_argument("--fixtures", help="offline fixtures directory")
    parser.add_argument("--reopen-premature", action="store_true")
    parser.add_argument("--issues", help="JSON list of issues (offline reopen-premature)")
    parser.add_argument("--prs", help="JSON list of merged PRs (offline reopen-premature)")
    parser.add_argument("--comments-dir", help="directory of <issue>.json/.md comments")
    parser.add_argument("--live", action="store_true", help="read issues/comments from GitHub")
    parser.add_argument("--json", dest="json_out", help="write report JSON")
    parser.add_argument("--markdown", dest="markdown_out", help="write report Markdown")
    parser.add_argument("--since-closure", help="only consider closures at/after this ISO time")
    parser.add_argument(
        "--include-contract-gaps",
        action="store_true",
        help="historical reopen-premature also reopens delivered issues whose closure contract is incomplete",
    )
    parser.add_argument("--unproven-closures", action="store_true",
                        help="keep the one list of closed issues whose work is not proven live")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)

    if args.self_test:
        return _self_test()

    try:
        if args.unproven_closures:
            records = records_for_repo()
            prove, proven = local_prover(args.repo)
            closures = fetch_recent_closures_live(args.repo)
            rows, fresh = unproven_closures(
                args.repo, closures, fetch_recent_merges_live(args.repo), dt.datetime.now(dt.timezone.utc),
                prove, records["adopted"], records["superseded"],
            )
            for issue, why in rows:
                print(f"  issue {issue['number']}: {why}")
            print(f"issue integrity: {len(rows)} of {len(closures)} closures are not proven live, "
                  f"{fresh} too fresh to judge; {keep_unproven_list(args.repo, rows, proven, args.apply)}")
            if rows:
                print(f"::warning title=closed, but not proven live::{len(rows)} issue(s), "
                      f"listed in the issue labelled {UNPROVEN_LABEL}")
            return 0

        if args.reopen_premature:
            if args.issues:
                issues = load_fixture_issues(Path(args.issues))
            elif args.fixtures:
                issues = _load_fixtures_dir(Path(args.fixtures))["issues"]
            else:
                issues = fetch_closed_unit_issues_live(args.repo)
            if args.prs:
                pulls = load_fixture_pulls(Path(args.prs))
            elif args.fixtures:
                pulls = _load_fixtures_dir(Path(args.fixtures))["pulls"]
            else:
                pulls = fetch_merged_prs_live(args.repo)
            fixture_data = _load_fixtures_dir(Path(args.fixtures)) if args.fixtures else {}
            if args.fixtures:
                adopted = fixture_data.get("adopted") or records_for_repo()["adopted"]
                superseded = fixture_data.get("superseded") or records_for_repo()["superseded"]
            else:
                records = records_for_repo()
                adopted = records["adopted"]
                superseded = records["superseded"]
            if args.comments_dir:
                load_comments_dir(Path(args.comments_dir), issues)
            report = reopen_premature(
                issues,
                pulls,
                adopted=adopted,
                superseded=superseded,
                repo=args.repo,
                apply=args.apply,
                since_closure=args.since_closure,
                config={"include_contract_gaps": args.include_contract_gaps},
            )
            _write_if(args.json_out, json.dumps(report, indent=2) + "\n")
            _write_if(args.markdown_out, reopen_premature_markdown(report))
            summary = report["summary"]
            print(
                f"issue integrity: {summary['premature']} premature of {summary['considered']} "
                f"considered; {summary['valid']} valid; skipped "
                f"{json.dumps(summary['skipped'], sort_keys=True)}"
            )
            for entry in report["premature"]:
                print(f"  #{entry['issue']} [{entry['class']}] {entry['title'][:80]}")
                for reason in entry["reasons"][:3]:
                    print(f"    - {reason}")
            if args.apply:
                print(f"applied: {summary['applied_actions']} reopen(s)/comment(s)")
                return 0
            return 1 if report["premature"] else 0

        if args.issue is None or args.event is None:
            parser.error("--issue and --event are required unless --reopen-premature")
        fixtures = _load_fixtures_dir(Path(args.fixtures)) if args.fixtures else None
        if fixtures:
            issue = next(
                (item for item in fixtures["issues"] if item["number"] == args.issue), None
            )
            if issue is None:
                raise InstrumentFailure(f"issue_integrity: issue #{args.issue} not in fixtures")
            pulls = fixtures["pulls"]
            adopted = fixtures["adopted"]
            superseded = fixtures["superseded"]
        else:
            issue = fetch_single_issue_live(args.repo, args.issue)
            pulls = fetch_closing_prs_for_issue_live(args.repo, issue)
            records = records_for_repo()
            adopted = records["adopted"]
            superseded = records["superseded"]
        report: dict[str, Any] = {
            "schema": "issue-integrity-event/v1",
            "repo": args.repo,
            "issue": args.issue,
            "event": args.event,
            "applied": bool(args.apply),
        }
        if args.event == "closed":
            result = classify_closure(issue, pulls, None, adopted, superseded=superseded)
            action = (
                apply_closure_gate(args.repo, issue, result, apply=args.apply)
                if not result["valid"]
                else {"commented": False, "reopened": False}
            )
            not_live = live_proof_refusal(args.repo, issue, pulls, adopted, superseded)
            report.update({"verdict": result, "action": action, "not_proven_live": not_live})
            _write_if(args.json_out, json.dumps(report, indent=2) + "\n")
            _write_if(
                args.markdown_out,
                f"# Issue #{args.issue} closure: {'valid' if result['valid'] else 'premature'}\n\n"
                f"- class: `{result['class']}`\n- kind: `{result['kind']}`\n\n"
                + "\n".join(f"- {reason}" for reason in result["reasons"])
                + (f"\n- **NOT DONE** — {not_live}" if not_live else "")
                + "\n",
            )
            print(
                f"issue integrity: #{args.issue} {args.event} -> "
                f"{'valid' if result['valid'] else 'PREMATURE'} ({result['class']})"
            )
            for reason in result["reasons"]:
                print(f"  - {reason}")
            if not_live:
                print(f"  - NOT DONE: {not_live}")
                return 1
            return 0 if args.apply or result["valid"] else 1

        # opened / edited / reopened: hierarchy binding.
        if args.record:
            record = load_record(args.record)
        elif fixtures is not None:
            record = fixtures.get("record") or load_record()
        else:
            record = load_record()
        gaps = hierarchy_gaps(issue, record)
        action = apply_hierarchy_gate(args.repo, issue, gaps, apply=args.apply)
        report.update({"gaps": gaps, "action": action})
        _write_if(args.json_out, json.dumps(report, indent=2) + "\n")
        _write_if(
            args.markdown_out,
            f"# Issue #{args.issue} hierarchy: {'bound' if not gaps else 'gaps'}\n\n"
            + "\n".join(f"- {gap}" for gap in gaps)
            + "\n",
        )
        print(
            f"issue integrity: #{args.issue} {args.event} -> "
            f"{'bound' if not gaps else f'{len(gaps)} gap(s)'}"
        )
        for gap in gaps:
            print(f"  - {gap}")
        if args.apply:
            return 0
        return 0 if not gaps else 1
    except InstrumentFailure as error:  # instrument failure must not read as a pass
        print(f"issue_integrity: {error}", file=sys.stderr)
        return 2
    except SystemExit as error:
        # argparse uses integer exits (0 help, 2 usage); any other SystemExit is an instrument
        # failure and must not reach the workflow as "exit 1 = verdict applied".
        if isinstance(error.code, int):
            raise
        print(f"issue_integrity: {error.code}", file=sys.stderr)
        return 2
    except Exception as error:  # instrument failure must not read as a pass
        print(f"issue_integrity: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
