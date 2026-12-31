#!/usr/bin/env python3
"""board_repair — dry-run repair planner for the board contract (#3376 / #3377).

The board (`scripts/ci/board.py`) reports gaps and applies only its two mechanical rules. This
instrument answers the next question for every report the live board leaves to a person: what is
the exact repair — the label edit, the `Blocker: #N` line, the duplicate-branch decision, the
`Programme` table, the idle-lane handoff/re-confirmation, the issue body / PR body and labels?

It is deliberately READ-ONLY, like `ready_repair.py`: it never writes to GitHub, never deletes a
branch and never edits a file. Running it prints the repair plan (and, with `--json`, one machine
record); a person or session applies the exact commands it prints. Idempotent: a board without
gaps produces no repair and no decision, exit 0.

Two input modes:
  * `--fixture PATH` — an offline fixture (tests and previews; no network, no git);
  * `--repo OWNER/NAME` — read the live board through the same `board.py` loaders (read-only).

A repair whose choice is a human decision (which of two branches is the lane; reap or reconfirm
an idle lane; the Programme values a unit does not carry; the contract-shaped prose for an issue
body) is never invented: it is emitted under `decisions` with the exact options/commands. Supply
a `--decisions PATH` JSON (or the fixture's `decisions` key) to turn an explicit decision into a
concrete repair.

    python3 scripts/ci/board_repair.py --repo nonagenticai/conveyor
    python3 scripts/ci/board_repair.py --fixture fixture.json --json
    python3 scripts/ci/board_repair.py --fixture fixture.json --decisions decisions.json

Exit codes: 0 no repair or decision pending; 1 repairs or decisions pending; 2 unreadable input.
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import shlex
import subprocess
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import board  # noqa: E402 — the one source for the report rules and parsers
import issue_contract as contract  # noqa: E402
import pr_contract  # noqa: E402

SCHEMA = "board-repair/v1"
DOCS_PATH_RE = re.compile(r"`(docs/[A-Za-z0-9_./-]+\.md)`")
SECTION_RE = re.compile(r"^(#{1,3})[ \t]+(.+?)[ \t]*#*[ \t]*$")
PROGRAMME_SECTION = "Programme"


def _q(text: str) -> str:
    return shlex.quote(text)


def _ts(value: Any, default: dt.datetime) -> dt.datetime:
    if value is None or value == "":
        return default
    if isinstance(value, dt.datetime):
        return value if value.tzinfo else value.replace(tzinfo=dt.timezone.utc)
    return board.parse_ts(str(value))


def _fixture_issue(raw: dict[str, Any], now: dt.datetime) -> dict[str, Any]:
    state = raw.get("state")
    if state is None:
        state = "CLOSED" if raw.get("closed") else "OPEN"
    milestone = raw.get("milestone")
    if isinstance(milestone, dict):
        milestone = milestone.get("title")
    parent = raw.get("parent")
    if isinstance(parent, dict):
        parent = parent.get("number")
    issue = {
        "number": int(raw["number"]),
        "title": str(raw.get("title") or f"#{raw['number']}"),
        "labels": list(raw.get("labels") or []),
        "created": _ts(raw.get("created_at", raw.get("createdAt")), now),
        "updated": _ts(raw.get("updated_at", raw.get("updatedAt")), now),
        "body": str(raw.get("body") or ""),
        "state": str(state).upper(),
        "milestone": milestone,
        "parent": int(parent) if parent not in (None, "") else None,
        "rollup": bool(raw.get("rollup")),
    }
    if isinstance(raw.get("children"), list):
        issue["children"] = [int(n) for n in raw["children"]]
    if raw.get("child_count") is not None:
        issue["child_count"] = raw.get("child_count")
    return issue


def _fixture_pr(raw: dict[str, Any], now: dt.datetime) -> dict[str, Any]:
    closes = raw.get("closes")
    if closes is None:
        closes = []
    state = raw.get("state")
    if state is None:
        state = "MERGED" if raw.get("merged") else "OPEN"
    return {
        "number": int(raw["number"]),
        "head": str(raw.get("head") or raw.get("headRefName") or ""),
        "closes": [int(n) for n in closes],
        "updatedAt": _ts(raw.get("updated_at", raw.get("updatedAt")), now),
        "body": str(raw.get("body") or ""),
        "head_sha": str(raw.get("head_sha") or raw.get("headRefOid") or ""),
        "state": str(state).upper(),
    }


def _merge_decisions(base: dict[str, Any], extra: dict[str, Any]) -> dict[str, Any]:
    merged = dict(base or {})
    for key, value in (extra or {}).items():
        if isinstance(value, dict) and isinstance(merged.get(key), dict):
            inner = dict(merged[key])
            inner.update(value)
            merged[key] = inner
        else:
            merged[key] = value
    return merged


def _tranche_context(tranche_table: str | None) -> dict[str, Any]:
    """Resolve the tranche table the same way `board.py`'s online modes do.

    An explicit `--tranche-table` wins; otherwise the rendered programme snapshot at
    `board.DEFAULT_TRANCHE_SOURCE` is read. A missing or unreadable source is returned as a
    fail-closed context (`tranche_table` None plus the source and error), so the contract and
    Programme checks report the unreadable source and never silently skip tranche resolution.
    """
    source = tranche_table if tranche_table else board.DEFAULT_TRANCHE_SOURCE
    context = board.tranche_context(source)
    return context or {"tranche_table": None, "tranche_source": source, "tranche_error": None}


def load_fixture(path: str, tranche_table: str | None = None) -> dict[str, Any]:
    data = json.loads(Path(path).read_text(encoding="utf-8"))
    if not isinstance(data, dict):
        raise ValueError("fixture must be a JSON object")
    now = _ts(data.get("now"), dt.datetime.now(dt.timezone.utc))
    issues = [_fixture_issue(raw, now) for raw in data.get("issues", [])]
    prs = [_fixture_pr(raw, now) for raw in data.get("prs", [])]
    branches = [str(ref) for ref in data.get("branches", [])]
    states = {str(k): str(v) for k, v in (data.get("blocker_states") or {}).items()}

    def blocker_state(number: int) -> str:
        return states.get(str(number), "missing")

    unique_commits = {
        str(k): v for k, v in (data.get("branch_unique_commits") or {}).items()
    }
    snapshot = data.get("snapshot")
    if isinstance(snapshot, str):
        snapshot = board.load_snapshot_file(snapshot)
    elif isinstance(snapshot, dict):
        snapshot = board.normalize_programme_snapshot(snapshot, source="fixture")
    return {
        "repo": str(data.get("repo") or "nonagenticai/conveyor"),
        "now": now,
        "issues": issues,
        "prs": prs,
        "branches": branches,
        "blocker_state": blocker_state,
        "branch_unique_commits": unique_commits,
        "tranche": _tranche_context(tranche_table),
        "decisions": data.get("decisions") or {},
        "snapshot": snapshot,
        "governance": bool(data.get("governance") or snapshot is not None),
        "live": False,
    }


def _live_pr(repo: str, number: int) -> tuple[str, str]:
    """One PR's body and head SHA in one read-only gh call (the pr-contract rows need the head)."""
    try:
        proc = subprocess.run(
            ["gh", "pr", "view", str(number), "--repo", repo, "--json", "body,headRefOid"],
            capture_output=True, text=True, timeout=30, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return "", ""
    if proc.returncode != 0:
        return "", ""
    try:
        payload = json.loads(proc.stdout)
    except (ValueError, TypeError):
        return "", ""
    if not isinstance(payload, dict):
        return "", ""
    body = payload.get("body") or ""
    head = payload.get("headRefOid") or ""
    return (body if isinstance(body, str) else "", head if isinstance(head, str) else "")


def load_live(repo: str, tranche_table: str | None = None, snapshot_path: str | None = None) -> dict[str, Any]:
    now = dt.datetime.now(dt.timezone.utc)
    issues = board.load_all_issues(repo)
    prs = board.load_all_prs(repo)
    branches = board.load_branches()
    decisions: dict[str, Any] = {}
    unique_commits: dict[str, Any] = {}
    for pr in prs:
        if str(pr.get("state") or "OPEN").upper() != "OPEN":
            continue
        body, head = _live_pr(repo, pr["number"])
        pr["body"] = body
        pr["head_sha"] = head or pr.get("head_sha", "")
    if snapshot_path:
        snapshot = board.load_snapshot_file(snapshot_path)
    else:
        snapshot = board.load_programme_snapshot()
    return {
        "repo": repo,
        "now": now,
        "issues": issues,
        "prs": prs,
        "branches": branches,
        "blocker_state": board.blocker_states(repo),
        "branch_unique_commits": unique_commits,
        "tranche": _tranche_context(tranche_table),
        "decisions": decisions,
        "snapshot": snapshot,
        "governance": True,
        "live": True,
    }


# --------------------------------------------------------------------------- body helpers


def _section_bounds(lines: list[str], name: str) -> tuple[int, int] | None:
    wanted = name.strip().lower()
    for index, line in enumerate(lines):
        match = SECTION_RE.match(line)
        if not match or match.group(2).strip().lower() != wanted:
            continue
        level = len(match.group(1))
        end = len(lines)
        for cursor in range(index + 1, len(lines)):
            nxt = SECTION_RE.match(lines[cursor])
            if nxt and len(nxt.group(1)) <= level:
                end = cursor
                break
        return index, end
    return None


def insert_blocker_line(body: str, line: str) -> str:
    """Insert `Blocker: #N` as the last non-empty line inside `## Dependencies` (or at end).

    Presence is judged by `board.blockers_of`, the same parser `board.py` uses, so a
    non-conforming placeholder (`Blocker: none yet.`) does not count as a blocker line; it is
    replaced in place by the conforming one so `board.blockers_of(body_after)` is non-empty.
    """
    if board.blockers_of(body):
        return body
    lines = body.splitlines()
    if any(existing.strip().startswith("Blocker:") for existing in lines):
        rebuilt: list[str] = []
        inserted = False
        for existing in lines:
            if existing.strip().startswith("Blocker:"):
                if not inserted:
                    rebuilt.append(line)
                    inserted = True
                continue
            rebuilt.append(existing)
        return "\n".join(rebuilt).rstrip() + "\n"
    bounds = _section_bounds(lines, "Dependencies")
    if bounds is not None:
        start, end = bounds
        last = end - 1
        while last > start and not lines[last].strip():
            last -= 1
        patch = ["", line]
        if end < len(lines):
            patch.append("")
        return "\n".join(lines[: last + 1] + patch + lines[last + 1 :]).rstrip() + "\n"
    base = body.rstrip()
    return (base + "\n\n" + line + "\n") if base else (line + "\n")


def _programme_table(values: dict[str, str]) -> list[str]:
    return [
        "## Programme",
        "",
        "| Field | Value |",
        "|---|---|",
        f"| Tranche | {values['Tranche']} |",
        f"| Brief | {values['Brief']} |",
        f"| ADM phase/plateau | {values['ADM phase/plateau']} |",
        f"| Benefits | {values['Benefits']} |",
    ]


def add_programme_section(body: str, values: dict[str, str]) -> str:
    lines = body.splitlines()
    table = _programme_table(values)
    bounds = _section_bounds(lines, PROGRAMME_SECTION)
    if bounds is not None:
        start, end = bounds
        tail = lines[end:]
        return "\n".join(lines[:start] + table + ([""] + tail if tail else [])).rstrip() + "\n"
    for heading in ("References", "Baseline", "Definition of ready", "Parts and acceptance criteria"):
        bound = _section_bounds(lines, heading)
        if bound is not None:
            index = bound[0]
            return "\n".join(lines[:index] + table + [""] + lines[index:]).rstrip() + "\n"
    return body.rstrip() + "\n\n" + "\n".join(table) + "\n"


def _backticked_doc_path(body: str) -> str | None:
    for match in DOCS_PATH_RE.finditer(body):
        path = match.group(1)
        if path.startswith("docs/plans/") or path.startswith("docs/evidence/"):
            return path
    return None


def _compose_pr_body(pr_body: str, linked: int, issue_body: str) -> str:
    lines = [f"Closes #{linked}", ""]
    for heading in (
        "User story",
        "Parts and acceptance criteria",
        "Definition of ready",
        "Definition of done",
    ):
        content = contract.section_lines(issue_body, heading)
        if content is None and heading == "Parts and acceptance criteria":
            content = contract.section_lines(issue_body, "Acceptance criteria")
        if content is None:
            continue
        lines.extend([f"## {heading}", "", *content, ""])
    return "\n".join(lines).rstrip() + "\n"


def _pr_structural_gaps(
    pr_body: str, issue_body: str, ref_shas: tuple[str, ...] = ()
) -> list[str]:
    issue_ids = contract.scenario_verify_ids(issue_body)
    gaps: list[str] = []
    if not issue_ids:
        gaps.append("Gherkin `@verify` ids on the linked issue to evidence")
    gaps.extend(pr_contract.story_gaps(pr_body, issue_body))
    gaps.extend(pr_contract.scenario_gaps(pr_body, issue_ids))
    gaps.extend(pr_contract.invest_gaps(pr_body))
    gaps.extend(pr_contract.dod_gaps(pr_body, issue_ids, ref_shas))
    return list(dict.fromkeys(gaps))


def _programme_gaps_for(
    body: str, strict: bool, tranche: dict[str, Any] | None
) -> list[str]:
    kwargs = tranche or {}
    return board.programme_gaps(
        body,
        strict_values=strict,
        tranche_table=kwargs.get("tranche_table"),
        tranche_source=kwargs.get("tranche_source"),
        tranche_error=kwargs.get("tranche_error"),
    )


def _contract_gaps_for(
    issue: dict[str, Any],
    body: str | None = None,
    tranche: dict[str, Any] | None = None,
    issue_state: Any = None,
) -> list[str]:
    candidate = dict(issue)
    if body is not None:
        candidate["body"] = body
    return board.pr_contract_issue_gaps(
        candidate, tranche=tranche or {}, issue_state=issue_state
    )


# --------------------------------------------------------------------------- planners


def plan_repairs(data: dict[str, Any]) -> dict[str, Any]:
    repo = data["repo"]
    issues = data["issues"]
    all_prs = data["prs"]
    prs = [
        pr
        for pr in all_prs
        if str(pr.get("state") or "OPEN").strip().upper() not in ("CLOSED", "MERGED")
    ]
    branches = data["branches"]
    blocker_state = data["blocker_state"]
    tranche_ctx = data.get("tranche")
    projects = board.project_tranches(data.get("snapshot"))
    now: dt.datetime = data["now"]
    decisions: dict[str, Any] = data.get("decisions") or {}
    unique_commits: dict[str, Any] = data.get("branch_unique_commits") or {}
    today = now.date().isoformat()

    issues_by_number = {issue["number"]: issue for issue in issues}
    repairs: list[dict[str, Any]] = []
    decision_items: list[dict[str, Any]] = []
    planned_bodies: dict[int, str] = {}
    supplied_bodies: dict[int, str] = {}
    supplied = decisions.get("issues", {}) if isinstance(decisions.get("issues"), dict) else {}
    for key, entry in supplied.items():
        if (
            isinstance(entry, dict)
            and isinstance(entry.get("body"), str)
            and entry["body"].strip()
        ):
            try:
                supplied_bodies[int(key)] = entry["body"]
            except (TypeError, ValueError):
                pass

    def current_body(issue: dict[str, Any]) -> str:
        """The issue body as accumulated by earlier repairs (a supplied decision body wins)."""
        number = issue["number"]
        return planned_bodies.get(
            number, supplied_bodies.get(number, issue["body"])
        )

    def decision(kind: str, number: int, question: str, **extra: Any) -> None:
        item = {"kind": kind, "issue": number, "question": question}
        item.update(extra)
        decision_items.append(item)

    def ref_decision(kind: str, ref: str, question: str, **extra: Any) -> None:
        item = {"kind": kind, "issue": None, "ref": ref, "question": question}
        item.update(extra)
        decision_items.append(item)

    def issue_decision(number: int, group: str) -> dict[str, Any]:
        top = decisions.get(group, {})
        if isinstance(top, dict):
            entry = top.get(str(number))
            if isinstance(entry, dict):
                return entry
        if group != "issues":
            top = decisions.get("issues", {})
            if isinstance(top, dict):
                entry = top.get(str(number))
                if isinstance(entry, dict):
                    return entry
        return {}

    # ── labels (#3376 QLBL.4 / QLBL.5) ────────────────────────────────────────────────────
    for issue in issues:
        if board.issue_state(issue) != "OPEN":
            continue
        number = issue["number"]
        labels = set(issue["labels"])
        statuses = board.status_labels(issue["labels"])
        branch = board.branch_for(number, branches)
        pr = board.pr_for(number, prs)
        choice = issue_decision(number, "labels")

        if board.UNIT in labels and not statuses:
            if choice.get("close"):
                note = str(choice.get("note") or "").strip()
                if not note:
                    decision(
                        "label",
                        number,
                        f"closing #{number} needs a note explaining why the unit is superseded",
                        options=["provide decisions.labels[%d].note" % number],
                    )
                    continue
                repairs.append(
                    {
                        "kind": "label",
                        "action": "close-issue",
                        "issue": number,
                        "title": issue["title"],
                        "why": "unit issue carries no status:* label and the delivery decision closes it as stale",
                        "commands": [
                            f"gh issue close {number} --repo {repo} --comment {_q(note)}"
                        ],
                    }
                )
                continue
            status = str(choice.get("status") or "").strip()
            derived_from = "decision"
            if not status:
                derived_from = "evidence"
                if pr is not None or branch is not None:
                    status = board.CLAIMED
                    evidence = (
                        f"open PR #{pr['number']}" if pr is not None else f"live branch {branch}"
                    )
                    why = f"`unit` issue has no `status:*` label; {evidence} proves the work is live"
                elif board.BLOCKED in labels or board.blockers_of(issue["body"]) or any(
                    blocker_state(b) == "open"
                    for b in board.dependency_blockers(issue["body"])
                ):
                    status = board.BLOCKED
                    why = "`unit` issue has no `status:*` label; an open blocker proves it is blocked"
                else:
                    status = board.NEEDS_HUMAN
                    why = (
                        "`unit` issue has no `status:*` label and carries no live branch, open "
                        "PR or open blocker; needs-human until a session confirms ready or closes it"
                    )
            else:
                why = f"`unit` issue has no `status:*` label; delivery decision sets `{status}`"
            if not status.startswith("status:") or status == "status:":
                decision(
                    "label",
                    number,
                    f"decisions.labels[{number}].status must be a status:* label, got {status!r}",
                )
                continue
            repairs.append(
                {
                    "kind": "label",
                    "action": "add-label",
                    "issue": number,
                    "title": issue["title"],
                    "labels_add": [status],
                    "labels_remove": [],
                    "why": why,
                    "derived_from": derived_from,
                    "commands": [
                        f"gh issue edit {number} --repo {repo} --add-label {_q(status)}"
                    ],
                }
            )
        elif board.UNIT not in labels and statuses:
            if choice.get("remove_status"):
                repairs.append(
                    {
                        "kind": "label",
                        "action": "remove-label",
                        "issue": number,
                        "title": issue["title"],
                        "labels_add": [],
                        "labels_remove": list(statuses),
                        "why": "non-unit issue carries status:* label(s); remove them",
                        "commands": [
                            arg
                            for status in statuses
                            for arg in [f"gh issue edit {number} --repo {repo} --remove-label {_q(status)}"]
                        ],
                    }
                )
            else:
                repairs.append(
                    {
                        "kind": "label",
                        "action": "add-label",
                        "issue": number,
                        "title": issue["title"],
                        "labels_add": [board.UNIT],
                        "labels_remove": [],
                        "why": (
                            f"status label(s) {', '.join(statuses)} on an issue without `unit`; "
                            "add `unit` so the delivery state label is valid"
                        ),
                        "commands": [
                            f"gh issue edit {number} --repo {repo} --add-label {board.UNIT}"
                        ],
                    }
                )
        elif board.UNIT not in labels and not statuses and (pr is not None or branch is not None):
            status = str(choice.get("status") or board.CLAIMED)
            labels_add = [board.UNIT, status] if status.startswith("status:") else [board.UNIT]
            cmd = [f"gh issue edit {number} --repo {repo} --add-label {board.UNIT}"]
            if len(labels_add) == 2:
                cmd[0] = (
                    f"gh issue edit {number} --repo {repo} --add-label {board.UNIT}"
                    f" --add-label {_q(status)}"
                )
            repairs.append(
                {
                    "kind": "label",
                    "action": "add-label",
                    "issue": number,
                    "title": issue["title"],
                    "labels_add": labels_add,
                    "labels_remove": [],
                    "why": (
                        "open issue has a live branch/open PR (deliverable) but neither the "
                        "`unit` label nor a status:* label"
                    ),
                    "commands": cmd,
                }
            )

    # ── blockers (#3377 QBRD.1) ───────────────────────────────────────────────────────────
    for issue in issues:
        if board.issue_state(issue) != "OPEN":
            continue
        labels = set(issue["labels"])
        number = issue["number"]
        body = current_body(issue)
        if board.BLOCKED not in labels or board.blockers_of(body):
            continue
        deps = board.dependency_blockers(body)
        open_deps = [dep for dep in deps if blocker_state(dep) == "open"]
        if open_deps:
            line = "Blocker: " + ", ".join(f"#{dep}" for dep in open_deps)
            body_after = insert_blocker_line(body, line)
            planned_bodies[number] = body_after
            repairs.append(
                {
                    "kind": "blocker",
                    "action": "insert-blocker",
                    "issue": number,
                    "title": issue["title"],
                    "add_line": line,
                    "blockers": open_deps,
                    "body_after": body_after,
                    "why": (
                        f"`{board.BLOCKED}` with no line starting `Blocker: #N`; the "
                        f"Dependencies table names open blocked-by "
                        + ", ".join(f"#{dep}" for dep in open_deps)
                    ),
                    "commands": [
                        f"gh issue edit {number} --repo {repo} --body-file -"
                    ],
                }
            )
            planned_bodies[number] = body_after
            continue
        states = {dep: blocker_state(dep) for dep in deps}
        if deps and all(state == "closed" for state in states.values()):
            if board.CLAIMED in labels:
                decision(
                    "blocker",
                    number,
                    (
                        f"#{number} is blocked with every named blocker closed "
                        f"({', '.join(f'#{d}' for d in deps)}) but is status:claimed; "
                        "releasing a claim is a human decision"
                    ),
                )
                continue
            cleared, _changed = board.claim_block_cleared(body)
            named = ", ".join(f"#{d} closed" for d in deps)
            comment = (
                f"Board contract check: `{board.BLOCKED}` -> `{board.READY}`.\n\n"
                f"Every issue named on this issue's `Blocker:` line is closed: {named}.\n"
            )
            planned_bodies[number] = cleared
            repairs.append(
                {
                    "kind": "blocker",
                    "action": "release-block",
                    "issue": number,
                    "title": issue["title"],
                    "labels_remove": [board.BLOCKED],
                    "labels_add": [board.READY],
                    "body_after": cleared,
                    "why": f"every named blocker is closed ({named})",
                    "commands": [
                        f"gh issue edit {number} --repo {repo} --body-file -",
                        (
                            f"gh issue edit {number} --repo {repo} "
                            f"--remove-label {_q(board.BLOCKED)} --add-label {_q(board.READY)}"
                        ),
                        f"gh issue comment {number} --repo {repo} --body {_q(comment)}",
                    ],
                }
            )
            continue
        named = ", ".join(f"#{dep} {states[dep]}" for dep in deps) or "no Dependencies blocked-by row"
        options = [
            "add a plain `Blocker: #N` line naming the actual open blocker",
            "release status:blocked -> status:ready with a comment when no open blocker exists",
        ]
        decision(
            "blocker",
            number,
            (
                f"`{board.BLOCKED}` with no `Blocker: #N` line and no open Dependencies "
                f"blocked-by (dependencies: {named}); decide the blocker or release"
            ),
            options=options,
        )

    # ── duplicate live branches (#3377 QBRD.2) ────────────────────────────────────────────
    branch_numbers = {issue["number"] for issue in issues}
    branch_numbers.update(
        number
        for number in (board.lane_issue(ref) for ref in branches)
        if number is not None
    )
    for number in sorted(branch_numbers):
        matches = board.branches_for(number, branches)
        if len(matches) < 2:
            continue
        issue = issues_by_number.get(number, {"number": number, "title": f"#{number}"})
        pr = board.pr_for(number, prs)
        choice = decisions.get("branches", {}).get(str(number), {}) if isinstance(
            decisions.get("branches", {}), dict
        ) else {}
        keep = str(choice.get("keep") or "").strip() or None
        keep_why = "delivery decision"
        if keep and keep not in matches:
            decision(
                "branch",
                number,
                f"decisions.branches[{number}].keep={keep!r} is not one of the live branches: {', '.join(matches)}",
                options=matches,
            )
            continue
        if not keep and pr is not None and pr["head"] in matches:
            keep = pr["head"]
            keep_why = f"open PR #{pr['number']} head"
        if not keep:
            decision(
                "branch",
                number,
                f"duplicate live branches for #{number}: choose the lane branch and delete the other after confirming no unique commits",
                options=matches,
            )
            continue
        for other in matches:
            if other == keep:
                continue
            unique = unique_commits.get(other)
            if isinstance(unique, bool):
                unique = int(unique)
            if unique == 0:
                repairs.append(
                    {
                        "kind": "branch",
                        "action": "delete-branch",
                        "issue": number,
                        "title": issue.get("title", f"#{number}"),
                        "branch": other,
                        "keep": keep,
                        "why": (
                            f"duplicate live branch for #{number}; keeping `{keep}` "
                            f"({keep_why}) and `{other}` has 0 unique commits"
                        ),
                        "commands": [f"git push origin --delete {_q(other)}"],
                    }
                )
            else:
                detail = (
                    "unique-commit count unknown"
                    if unique is None
                    else f"{unique} unique commit(s) not on `{keep}`"
                )
                decision(
                    "branch",
                    number,
                    (
                        f"duplicate live branch `{other}` for #{number} cannot be deleted yet: "
                        f"{detail}; keep `{keep}` and cherry-pick/merge or confirm the deletion"
                    ),
                    options=[f"merge or cherry-pick `{other}` into `{keep}` then delete `{other}`"],
                )

    # ── Programme fields (#3377 QBRD.3) ───────────────────────────────────────────────────
    for issue in issues:
        if board.issue_state(issue) != "OPEN":
            continue
        number = issue["number"]
        labels = set(issue["labels"])
        if board.UNIT not in labels:
            continue
        if issue["created"].date() < board.PROGRAMME_SINCE:
            continue
        strict = issue["created"].date() >= contract.PROGRAMME_VALUES_SINCE
        body = current_body(issue)
        gaps = _programme_gaps_for(body, strict, tranche_ctx)
        if not gaps:
            continue
        choice = decisions.get("programme", {}).get(str(number), {}) if isinstance(
            decisions.get("programme", {}), dict
        ) else {}
        values: dict[str, str] = {}
        tranche = str(choice.get("tranche") or "").strip()
        if not tranche:
            from_label = board.label_tranche_number(
                issue["labels"], board.issue_milestone_title(issue), projects
            )
            tranche = "" if from_label is None else str(from_label)
        if tranche:
            values["Tranche"] = tranche
        brief = str(choice.get("brief") or "").strip() or _backticked_doc_path(body) or ""
        if brief:
            values["Brief"] = brief
        adm = str(choice.get("adm") or choice.get("phase") or "").strip()
        if adm:
            values["ADM phase/plateau"] = adm
        benefits = str(choice.get("benefits") or "").strip()
        if benefits:
            values["Benefits"] = benefits
        missing = [field for field in contract.PROGRAMME_FIELDS if field not in values]
        if missing:
            decision(
                "programme",
                number,
                f"#{number} lacks Programme fields: {', '.join(missing)} (gaps: {', '.join(gaps)})",
                options=[f"provide decisions.programme[{number}].{field.lower()}" for field in missing],
            )
            continue
        body_after = add_programme_section(body, values)
        remaining = _programme_gaps_for(body_after, strict, tranche_ctx)
        if remaining:
            decision(
                "programme",
                number,
                f"supplied Programme values still leave gaps for #{number}: {', '.join(remaining)}",
            )
            continue
        planned_bodies[number] = body_after
        repairs.append(
            {
                "kind": "programme",
                "action": "add-programme",
                "issue": number,
                "title": issue["title"],
                "values": values,
                "body_after": body_after,
                "why": f"no `## Programme` section or empty field(s): {', '.join(gaps)}",
                "commands": [f"gh issue edit {number} --repo {repo} --body-file -"],
            }
        )

    # ── issue-content contract for open PRs (#3377 QBRD.5 / #3376 QLBL.5) ────────────────
    for issue in issues:
        if board.issue_state(issue) != "OPEN":
            continue
        number = issue["number"]
        pr = board.pr_for(number, prs)
        if pr is None:
            continue
        choice = decisions.get("issues", {}).get(str(number), {}) if isinstance(
            decisions.get("issues", {}), dict
        ) else {}
        supplied = choice.get("body")
        if isinstance(supplied, str) and supplied.strip():
            gaps = _contract_gaps_for(issue, issue["body"], tranche_ctx, blocker_state)
            if not gaps:
                continue
            candidate = planned_bodies.get(number, supplied)
            remaining = _contract_gaps_for(issue, candidate, tranche_ctx, blocker_state)
            if remaining:
                decision(
                    "issue-contract",
                    number,
                    f"supplied body for #{number} still fails the issue-content contract: {'; '.join(remaining)}",
                )
                continue
            planned_bodies[number] = candidate
            repairs.append(
                {
                    "kind": "issue-contract",
                    "action": "replace-issue-body",
                    "issue": number,
                    "title": issue["title"],
                    "pr": pr["number"],
                    "body_after": candidate,
                    "why": (
                        f"open PR #{pr['number']} cannot pass `pr-contract`; the issue-content "
                        f"contract has gaps: {'; '.join(gaps)}"
                    ),
                    "commands": [f"gh issue edit {number} --repo {repo} --body-file -"],
                }
            )
        else:
            gaps = _contract_gaps_for(issue, current_body(issue), tranche_ctx, blocker_state)
            if not gaps:
                continue
            decision(
                "issue-contract",
                number,
                (
                    f"#{number} fails the issue-content contract for open PR #{pr['number']} "
                    f"(gaps: {'; '.join(gaps)}); supply a contract-shaped body "
                    f"(Goal, Programme, References, Baseline, User story, Parts and acceptance "
                    f"criteria with Gherkin @verify, Definition of ready, Definition of done)"
                ),
                options=[f"provide decisions.issues[{number}].body"],
            )

    # ── PR body / labels (#3377 QBRD.5) ──────────────────────────────────────────────────
    for pr in prs:
        number = pr["number"]
        linked = pr_contract.linked_issue(pr.get("body") or "")
        if linked is None and pr.get("closes"):
            linked = pr["closes"][0]
        if linked is None:
            continue
        issue = issues_by_number.get(linked)
        if issue is None:
            continue
        choice = decisions.get("prs", {}).get(str(number), {}) if isinstance(
            decisions.get("prs", {}), dict
        ) else {}
        if str(choice.get("action") or "").lower() == "close":
            note = str(choice.get("note") or "").strip()
            if not note:
                decision(
                    "pr-contract",
                    number,
                    f"closing PR #{number} needs a note documenting the single remaining branch/PR path",
                    options=[f"provide decisions.prs[{number}].note"],
                )
                continue
            repairs.append(
                {
                    "kind": "pr-contract",
                    "action": "close-pr",
                    "issue": linked,
                    "pr": number,
                    "why": (
                        f"PR #{number} closes #{linked}; the single contract-valid path is "
                        "documented and this PR is retired"
                    ),
                    "commands": [
                        f"gh pr close {number} --repo {repo} --comment {_q(note)}"
                    ],
                }
            )
            continue
        issue_body = planned_bodies.get(
            linked, supplied_bodies.get(linked, issue["body"])
        )
        pr_body = pr.get("body") or ""
        head_sha = str(choice.get("head_sha") or pr.get("head_sha") or "")
        refs = (head_sha,) if head_sha else ()
        gaps = _pr_structural_gaps(pr_body, issue_body, refs)
        if not gaps:
            continue
        supplied = choice.get("body")
        if isinstance(supplied, str) and supplied.strip():
            remaining = _pr_structural_gaps(supplied, issue_body, refs)
            if remaining:
                decision(
                    "pr-contract",
                    number,
                    f"supplied PR body for #{number} still has pr-contract gaps: {'; '.join(remaining)}",
                )
                continue
            candidate, remaining = supplied, []
        else:
            candidate = _compose_pr_body(pr_body, linked, issue_body)
            remaining = _pr_structural_gaps(candidate, issue_body, refs)
        repair = {
            "kind": "pr-contract",
            "action": "replace-pr-body",
            "issue": linked,
            "pr": number,
            "body_after": candidate,
            "why": (
                f"PR #{number} body fails `pr-contract`: {'; '.join(gaps)}"
            ),
            "commands": [f"gh pr edit {number} --repo {repo} --body-file -"],
        }
        if remaining:
            repair["requires_decision"] = True
            repair["remaining_gaps"] = remaining
            decision(
                "pr-contract",
                number,
                (
                    f"the composed PR body for #{number} still needs: {'; '.join(remaining)}; "
                    "supply decisions.prs[%d].body" % number
                ),
                options=[f"provide decisions.prs[{number}].body"],
            )
        repairs.append(repair)

    # ── idle lanes (#3377 QBRD.4) ─────────────────────────────────────────────────────────
    active = board.active_lanes(branches, prs)
    idles = board.lane_idles(active, issues, prs, now)
    for idle in idles:
        number = idle["number"]
        branch = board.branch_for(number, branches)
        choice = decisions.get("idle", {}).get(str(number), {}) if isinstance(
            decisions.get("idle", {}), dict
        ) else {}
        action = str(choice.get("action") or "").strip().lower()
        note = str(choice.get("note") or "").strip()
        reconfirm_text = f"Lane reconfirmed active on {today}: {note}" if note else (
            f"Lane reconfirmed active on {today}."
        )
        handoff_text = (
            f"<!-- handoff -->\nLane reaped by board repair on {today}: {note}"
            if note
            else f"<!-- handoff -->\nLane reaped by board repair on {today}."
        )
        reconfirm_cmd = (
            f"gh issue comment {number} --repo {repo} --body {_q(reconfirm_text)}"
        )
        reap_cmds = [
            f"gh issue comment {number} --repo {repo} --body {_q(handoff_text)}"
        ]
        if branch:
            reap_cmds.append(f"git push origin --delete {_q(branch)}")
        options = [
            {"action": "reconfirm", "commands": [reconfirm_cmd]},
            {"action": "reap", "commands": reap_cmds},
        ]
        if action not in ("reconfirm", "reap"):
            decision(
                "idle-lane",
                number,
                (
                    f"lane #{number} is idle {idle['hours']} h ({idle['state']}); "
                    "and re-confirm it active with a dated update or reap it with a handoff note"
                ),
                options=options,
                hours=idle["hours"],
                ladder=idle["state"],
                branch=branch,
            )
            continue
        if not note:
            decision(
                "idle-lane",
                number,
                f"lane #{number} decision '{action}' needs a dated note (decisions.idle[{number}].note)",
                options=options,
                hours=idle["hours"],
                ladder=idle["state"],
            )
            continue
        if action == "reconfirm":
            repairs.append(
                {
                    "kind": "idle-lane",
                    "action": "reconfirm-lane",
                    "issue": number,
                    "hours": idle["hours"],
                    "ladder": idle["state"],
                    "note": note,
                    "why": f"lane idle {idle['hours']} h ({idle['state']}); delivery decision re-confirms it",
                    "commands": [reconfirm_cmd],
                }
            )
        else:
            repairs.append(
                {
                    "kind": "idle-lane",
                    "action": "reap-lane",
                    "issue": number,
                    "hours": idle["hours"],
                    "ladder": idle["state"],
                    "note": note,
                    "branch": branch,
                    "why": f"lane idle {idle['hours']} h ({idle['state']}); delivery decision reaps it with a handoff note",
                    "commands": reap_cmds,
                }
            )

    # ── programme structure governance (issue #3398, session 5) ──────────────────────────
    # Dry-run only: mechanical repairs carry exact `gh` commands; anything that needs executed
    # evidence, an owner decision or a live-app act is a decision and never fabricated.
    if data.get("governance"):
        snapshot = data.get("snapshot")
        rollups_by_tranche: dict[int, int] = {}
        for issue in issues:
            if board.is_rollup_issue(issue) and board.issue_state(issue) == "OPEN":
                tranche = board.rollup_tranche_number(issue)
                if tranche is not None and tranche not in rollups_by_tranche:
                    rollups_by_tranche[tranche] = int(issue["number"])
        for report in board.governance_reports(
            issues, all_prs, tranche=tranche_ctx, snapshot=snapshot
        ):
            rule = report["rule"]
            number = report.get("number")
            title = report.get("title") or ""
            why = report["why"]
            info = report.get("data") or {}
            if rule == "G2":
                repairs.append(
                    {
                        "kind": "governance-status",
                        "action": "remove-stale-claim",
                        "issue": number,
                        "title": title,
                        "labels_remove": [board.CLAIMED],
                        "why": why,
                        "commands": [
                            f"gh issue edit {number} --repo {repo} "
                            f"--remove-label {_q(board.CLAIMED)}"
                        ],
                    }
                )
            elif rule == "G1":
                decision(
                    "governance-dod",
                    number,
                    (
                        f"closed unit #{number} has unfilled/missing DoD evidence ({why}); "
                        "reopen it to fill the executed evidence or record the evidence"
                    ),
                    options=[
                        {
                            "action": "reopen-closed-unit",
                            "commands": [
                                f"gh issue reopen {number} --repo {repo}",
                                f"gh issue edit {number} --repo {repo} "
                                f"--add-label {_q(board.NEEDS_HUMAN)}",
                                f"gh issue comment {number} --repo {repo} --body "
                                + _q(
                                    f"Reopened: closed unit has unfilled/missing DoD "
                                    f"evidence ({why})."
                                ),
                            ],
                        },
                        "record the executed DoD evidence in the issue's Definition of done table (never fabricated)",
                    ],
                )
            elif rule == "G3":
                decision(
                    "governance-closure",
                    number,
                    (
                        f"closed issue #{number} has no linked PR; reopen it or record the "
                        "closing delivery evidence"
                    ),
                    options=[
                        {
                            "action": "reopen-closed-unit",
                            "commands": [
                                f"gh issue reopen {number} --repo {repo}",
                                f"gh issue edit {number} --repo {repo} "
                                f"--add-label {_q(board.NEEDS_HUMAN)}",
                                f"gh issue comment {number} --repo {repo} --body "
                                + _q(
                                    f"Reopened: closed issue has no linked closing PR."
                                ),
                            ],
                        },
                        "link the closing PR in the issue (or record the adoption) before closing",
                    ],
                )
            elif rule == "G4":
                tranche = info.get("tranche")
                if tranche is not None:
                    repairs.append(
                        {
                            "kind": "governance-milestone",
                            "action": "set-tranche-milestone",
                            "issue": number,
                            "title": title,
                            "milestone": f"T{tranche}",
                            "why": why,
                            "commands": [
                                f"gh issue edit {number} --repo {repo} "
                                f"--milestone {_q(f'T{tranche}')}"
                            ],
                        }
                    )
                else:
                    decision(
                        "governance-milestone",
                        number,
                        (
                            f"open unit #{number} has no milestone and no tranche is derivable "
                            "from the body, labels or milestone; set the T<n> milestone"
                        ),
                        options=[
                            f"gh issue edit {number} --repo {repo} --milestone {_q('T<n>')}"
                        ],
                    )
            elif rule == "G5":
                tranche = info.get("tranche")
                if tranche is not None:
                    repairs.append(
                        {
                            "kind": "governance-label",
                            "action": "add-tranche-label",
                            "issue": number,
                            "title": title,
                            "labels_add": [f"T{tranche}"],
                            "labels_remove": [],
                            "why": why,
                            "commands": [
                                f"gh issue edit {number} --repo {repo} "
                                f"--add-label {_q(f'T{tranche}')}"
                            ],
                        }
                    )
                else:
                    decision(
                        "governance-label",
                        number,
                        (
                            f"open unit #{number} has no T<n> tranche label and no tranche is "
                            "derivable; add the tranche label"
                        ),
                        options=[
                            f"gh issue edit {number} --repo {repo} --add-label {_q('T<n>')}"
                        ],
                    )
            elif rule == "G6":
                tranche = info.get("tranche")
                rollup = rollups_by_tranche.get(tranche) if tranche is not None else None
                if rollup is not None:
                    repairs.append(
                        {
                            "kind": "governance-parent",
                            "action": "link-rollup-parent",
                            "issue": number,
                            "title": title,
                            "parent": rollup,
                            "why": why,
                            "commands": [
                                f"gh api -X POST repos/{repo}/issues/{rollup}/sub_issues "
                                f"-F sub_issue_id=$(gh api repos/{repo}/issues/{number} "
                                "--jq .id)"
                            ],
                        }
                    )
                else:
                    decision(
                        "governance-parent",
                        number,
                        (
                            f"open unit #{number} has no rollup parent and its tranche has no "
                            "known rollup; create the tranche rollup then link the unit"
                        ),
                        options=[
                            "create the tranche rollup under #784, then link the unit with "
                            "the sub_issues endpoint",
                        ],
                    )
            elif rule == "G7":
                body_tranche = info.get("body_tranche")
                wrong_labels = info.get("wrong_labels") or []
                label_tranches = info.get("label_tranches") or []
                milestone_tranche = info.get("milestone_tranche")
                argv = ["gh", "issue", "edit", str(number), "--repo", repo]
                for wrong in wrong_labels:
                    argv += ["--remove-label", f"T{wrong}"]
                if body_tranche not in label_tranches and not info.get("project_labels"):
                    argv += ["--add-label", f"T{body_tranche}"]
                if milestone_tranche != body_tranche:
                    argv += ["--milestone", f"T{body_tranche}"]
                align_command = shlex.join(argv)
                # T18 and T20 are project keys (owner decision D4, #3398): an extension tranche
                # and/or branch rescope settles them; the planner never mechanically remaps them
                # to T4/T10, so the alignment command is an explicit option instead.
                project_keys = *wrong_labels, milestone_tranche
                if any(key in (18, 20) for key in project_keys):
                    decision(
                        "governance-tranche-label",
                        number,
                        (
                            f"{why}; T18/T20 are project keys (owner decision D4: extension "
                            "tranches and/or branch rescope, not a remap to T4/T10)"
                        ),
                        options=[
                            {
                                "action": "align-label-milestone",
                                "commands": [align_command],
                            },
                            "add an extension tranche / rescope the branch to settle the T18/T20 scope",
                        ],
                    )
                elif not info.get("project_record") and any(
                    wrong != milestone_tranche for wrong in wrong_labels
                ):
                    # Only the programme record tells a project key from a tranche label.
                    decision(
                        "governance-tranche-label",
                        number,
                        f"{why}; the programme record was not read, so the label can be the "
                        "unit's project key",
                        options=[
                            {"action": "align-label-milestone", "commands": [align_command]},
                            "read the programme record and plan again",
                        ],
                    )
                else:
                    repairs.append(
                        {
                            "kind": "governance-tranche-label",
                            "action": "align-label-milestone",
                            "issue": number,
                            "title": title,
                            "tranche": body_tranche,
                            "why": why,
                            "commands": [align_command],
                        }
                    )
            elif rule == "G8":
                rollup = info.get("rollup")
                tranche = info.get("tranche")
                overflow = list(info.get("overflow") or [])
                suffix = f" (T{tranche})" if tranche is not None else ""
                create_argv = [
                    "gh", "api", "-X", "POST", f"repos/{repo}/issues",
                    "-f", f"title=Rollup overflow from #{rollup}{suffix}",
                    "-f", "labels[]=rollup",
                ]
                if tranche is not None:
                    create_argv += ["-f", f"labels[]=T{tranche}"]
                create_argv += ["--jq", ".number"]
                commands = [f"NEW=$({shlex.join(create_argv)})"]
                for child in overflow:
                    commands.append(
                        f'gh api -X POST "repos/{repo}/issues/$NEW/sub_issues" '
                        f'-F sub_issue_id=$(gh api "repos/{repo}/issues/{child}" --jq .id)'
                    )
                decision(
                    "governance-rollup",
                    number,
                    (
                        f"rollup #{number} carries {info.get('count')} direct sub-issues "
                        f"(threshold {info.get('threshold')}); split {len(overflow)} overflow "
                        "child(ren) into a new rollup"
                    ),
                    options=[{"action": "split-rollup", "commands": commands}],
                    overflow=overflow,
                )
            elif rule == "G9":
                if info.get("kind") == "unit":
                    tranche = info.get("tranche")
                    target = info.get("target_rollup") or (
                        rollups_by_tranche.get(tranche) if tranche is not None else None
                    )
                    if target is not None and target != number:
                        commands = [
                            f"gh api -X POST repos/{repo}/issues/{target}/sub_issues "
                            f"-F sub_issue_id=$(gh api repos/{repo}/issues/{number} --jq .id)",
                            f"gh api -X DELETE repos/{repo}/issues/"
                            f"{board.PROGRAMME_ISSUE}/sub_issue "
                            f"-F sub_issue_id=$(gh api repos/{repo}/issues/{number} "
                            "--jq .id)",
                        ]
                        repairs.append(
                            {
                                "kind": "governance-hierarchy",
                                "action": "move-unit-to-rollup",
                                "issue": number,
                                "title": title,
                                "rollup": target,
                                "why": why,
                                "commands": commands,
                            }
                        )
                    else:
                        decision(
                            "governance-hierarchy",
                            number,
                            (
                                f"unit #{number} is a direct child of #{board.PROGRAMME_ISSUE} "
                                "and no tranche rollup is known; link it to its rollup and "
                                f"unlink it from #{board.PROGRAMME_ISSUE}"
                            ),
                            options=[
                                "create/locate the tranche rollup, then move the unit under it",
                            ],
                        )
                else:
                    repairs.append(
                        {
                            "kind": "governance-hierarchy",
                            "action": "unlink-closed-rollup",
                            "issue": number,
                            "title": title,
                            "why": why,
                            "commands": [
                                f"gh api -X DELETE repos/{repo}/issues/"
                                f"{board.PROGRAMME_ISSUE}/sub_issue "
                                f"-F sub_issue_id=$(gh api repos/{repo}/issues/{number} "
                                "--jq .id)"
                            ],
                        }
                    )
            elif rule == "G10":
                tranche = info.get("tranche")
                create_argv = [
                    "gh", "api", "-X", "POST", f"repos/{repo}/issues",
                    "-f", f"title=T{tranche} - tranche rollup",
                    "-f", "labels[]=rollup",
                    "-f", f"labels[]=T{tranche}",
                    "--jq", ".number",
                ]
                commands = [
                    f"NEW=$({shlex.join(create_argv)})",
                    f'gh api -X POST "repos/{repo}/issues/{board.PROGRAMME_ISSUE}/sub_issues" '
                    f'-F sub_issue_id=$(gh api "repos/{repo}/issues/$NEW" --jq .id)',
                ]
                ref_decision(
                    "governance-rollup-less",
                    report.get("ref") or f"T{tranche}",
                    (
                        f"{why}; create a rollup and link it under "
                        f"#{board.PROGRAMME_ISSUE}"
                    ),
                    options=[{"action": "create-tranche-rollup", "commands": commands}],
                    tranche=tranche,
                )
            elif rule == "G11":
                tranche = info.get("tranche")
                ref_decision(
                    "governance-tranche",
                    report.get("ref") or f"T{tranche}",
                    (
                        f"{why}; report-only: record the owner decision and reopen/rescope the "
                        "tranche through the live governance act (no live tranches.reopen: "
                        "tranches.update cannot change state and tranches.review refuses a "
                        "closed tranche with tranche_not_reviewable)"
                    ),
                    options=[
                        "operator act: projects.programme_meta (meta.tranche) for each active project to an authorised tranche, or a new governed tranche-reopen action",
                        {
                            "action": "refresh-snapshot-after-recording",
                            "commands": [
                                f"gh workflow run publish-pack.yml --repo {repo} "
                                "--ref main -f data_ref=refs/heads/design-pack-data"
                            ],
                        },
                    ],
                    tranche=tranche,
                    active=info.get("active"),
                )
            elif rule == "G12":
                tranche = info.get("tranche")
                ref_decision(
                    "governance-reconciliation",
                    report.get("ref") or f"T{tranche}",
                    (
                        f"{why}; report-only: correct the reconciliation counts at source and "
                        "refresh the design-pack snapshot (never fabricated; no mechanical gh repair)"
                    ),
                    options=[
                        {
                            "action": "refresh-design-pack-snapshot",
                            "commands": [
                                f"gh workflow run publish-pack.yml --repo {repo} "
                                "--ref main -f data_ref=refs/heads/design-pack-data"
                            ],
                        }
                    ],
                    tranche=tranche,
                    count_sum=info.get("sum"),
                    total=info.get("total"),
                )

    # Every body-replacing repair for one issue carries the final accumulated body, so the
    # repairs can be applied in any order (or only the last one) without dropping an edit.
    for repair in repairs:
        if repair["kind"] not in ("blocker", "programme", "issue-contract"):
            continue
        final = planned_bodies.get(repair["issue"])
        if final is not None and repair.get("body_after") is not None:
            repair["body_after"] = final

    return {
        "schema": SCHEMA,
        "repo": repo,
        "dry_run": True,
        "repairs": repairs,
        "decisions": decision_items,
        "counts": {"repairs": len(repairs), "decisions": len(decision_items)},
    }


def render_text(plan: dict[str, Any]) -> str:
    lines = [
        f"# Board repair plan — {plan['repo']} (dry-run; no writes)",
        "",
        f"repairs: {plan['counts']['repairs']} · decisions required: {plan['counts']['decisions']}",
    ]
    grouped: dict[str, list[dict[str, Any]]] = {}
    for repair in plan["repairs"]:
        grouped.setdefault(repair["kind"], []).append(repair)
    titles = {
        "label": "Labels",
        "blocker": "Blockers",
        "branch": "Duplicate branches",
        "programme": "Programme fields",
        "issue-contract": "Issue content contract",
        "pr-contract": "PR body / labels",
        "idle-lane": "Idle lanes",
        "governance-status": "Closed issues still status:claimed",
        "governance-milestone": "Tranche milestone gaps",
        "governance-label": "Tranche label gaps",
        "governance-parent": "Rollup parent gaps",
        "governance-tranche-label": "Tranche label/milestone contradictions",
        "governance-hierarchy": "#784 direct-child violations",
        "governance-dod": "Closed-unit DoD evidence decisions",
        "governance-closure": "Closed-issue linked-PR decisions",
        "governance-rollup": "Rollup split decisions",
        "governance-rollup-less": "Rollup-less tranches",
        "governance-tranche": "Closed tranche with active projects",
        "governance-reconciliation": "Reconciliation count contradictions",
    }
    for kind in titles:
        items = grouped.get(kind)
        if not items:
            continue
        lines.extend(["", f"## {titles[kind]} ({len(items)})"])
        for repair in items:
            ref = f"#{repair['issue']}"
            if repair.get("pr") and repair["kind"] == "pr-contract":
                ref = f"PR #{repair['pr']} (closes #{repair['issue']})"
            lines.append(f"- {ref}: {repair['action']} — {repair['why']}")
            if repair.get("body_after") is not None:
                evidence = repair.get("add_line") or "; ".join(repair.get("values", {}).items())
                if evidence:
                    lines.append(f"  body: {evidence}")
                if any(
                    "--body-file -" in command for command in repair.get("commands", [])
                ):
                    lines.extend(
                        [
                            "  body_after (pipe the lines between the markers):",
                            "----- BEGIN body_after -----",
                            repair["body_after"],
                            "----- END body_after -----",
                        ]
                    )
            for command in repair.get("commands", []):
                lines.append(f"  $ {command}")
    if plan["decisions"]:
        lines.extend(["", f"## Decisions required ({len(plan['decisions'])})"])
        for item in plan["decisions"]:
            ref = item.get("ref") or f"#{item['issue']}"
            lines.append(f"- [{item['kind']}] {ref}: {item['question']}")
            for option in item.get("options", []):
                if isinstance(option, dict):
                    commands = "; ".join(option.get("commands", []))
                    lines.append(f"  - {option['action']}: {commands}")
                else:
                    lines.append(f"  - {option}")
    if not plan["repairs"] and not plan["decisions"]:
        lines.extend(["", "## Clean — no repair and no decision pending"])
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--repo", help="owner/name: read the live board read-only")
    source.add_argument("--fixture", help="offline board fixture JSON")
    parser.add_argument("--decisions", metavar="PATH", help="explicit decisions JSON")
    parser.add_argument(
        "--tranche-table",
        metavar="PATH",
        help=(
            "the programme tranche table (rendered msp.json snapshot or a fixture) used to "
            "resolve a numeric Programme Tranche; defaults to board.DEFAULT_TRANCHE_SOURCE and "
            "fails closed naming the source when unreadable"
        ),
    )
    parser.add_argument(
        "--snapshot",
        metavar="PATH",
        help=(
            "design-pack snapshot (msp.json or PROGRAMME-PROGRESS.md) for the G11/G12 "
            "reconciliation rules; live defaults to docs/design/data/msp.json then the dossier"
        ),
    )
    parser.add_argument("--json", action="store_true", help="emit the board-repair/v1 record")
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="with the default read-only behaviour; accepted for explicit callers",
    )
    parser.add_argument(
        "--apply",
        action="store_true",
        help="refused: board_repair never writes to GitHub or a branch; apply the printed commands",
    )
    args = parser.parse_args(argv)
    if args.apply:
        print(
            "board_repair: --apply is refused — this instrument is read-only; "
            "apply the printed commands yourself",
            file=sys.stderr,
        )
        return 2
    try:
        data = (
            load_fixture(args.fixture, args.tranche_table)
            if args.fixture
            else load_live(args.repo, args.tranche_table, args.snapshot)
        )
        if args.fixture and args.snapshot:
            data["snapshot"] = board.load_snapshot_file(args.snapshot)
            data["governance"] = True
        if args.decisions:
            extra = json.loads(Path(args.decisions).read_text(encoding="utf-8"))
            if not isinstance(extra, dict):
                raise ValueError("decisions must be a JSON object")
            data["decisions"] = _merge_decisions(data.get("decisions") or {}, extra)
            if isinstance(extra.get("branch_unique_commits"), dict):
                data.setdefault("branch_unique_commits", {}).update(
                    extra["branch_unique_commits"]
                )
    except (OSError, ValueError, json.JSONDecodeError, RuntimeError) as error:
        print(f"board_repair: {error}", file=sys.stderr)
        return 2
    plan = plan_repairs(data)
    if args.json:
        print(json.dumps(plan, indent=2, sort_keys=True))
    else:
        sys.stdout.write(render_text(plan))
    return 1 if plan["repairs"] or plan["decisions"] else 0


if __name__ == "__main__":
    sys.exit(main())
