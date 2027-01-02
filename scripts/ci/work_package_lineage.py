#!/usr/bin/env python3
"""Work-package PR lineage (ADR 0043) — the pure resolver and contract over the target model.

WHY THIS FILE EXISTS
--------------------
The 2026-12-26 owner direction records the delivery lineage as programme -> tranche -> project
(GitHub Project) -> work package (PR) -> task (issue/commit). The existing gates are issue-first:
`board.py --contract` / `block-unready-claim.py` bind claims to `issue/<n>-*` branches,
`pr_contract.py` compares one PR body with one issue body, `wbs.update` accepts any non-empty
evidence, and no GitHub Project object exists. This module makes the target rules executable and
offline-testable without editing the files the in-flight R2 sequencing unit (#3788) owns.

PURE BY CONSTRUCTION: no network, git, clock or filesystem access outside the CLI loader.
`scripts/ci/tests/work_package_lineage.sh` is the matrix; `scripts/ci/issue_contract.py` supplies
the story, INVEST, DoD and verify-route rules so the two contracts cannot drift.

THE RULES
---------
- One PR per WBS `work_package` node: a second PR naming the same `wp:<uuid>` is refused
  `duplicate_work_package_pr`; a task issue (label `task`) with its own branch/PR is refused
  `task_pr_forbidden` / `task_branch_forbidden`.
- Branch `wp/<project-key>-<wp8>-<slug>` (wp8 = `short_id`, the last 8 hex of the node id); a legacy
  `issue/<n>-<slug>` resolves only through an anchor issue carrying `wp:<uuid>`.
- The PR body carries the four delivery artefacts (story, Gherkin with unique `@verify` ids,
  INVEST DoR, per-scenario DoD with filled evidence and the declared `Verify:` command).
- Sequencing: with exactly one active tranche (`authorised` | `in_review`) the work package's
  project must be in that tranche, listed in the project's accepted frozen scope baseline, and
  every typed `needs` prerequisite work package must be `accepted`; zero or several active
  tranches leave the gate not in force (same rule as R2, #3788).
- Acceptance (`work_package_acceptance/v1`) requires a merged work-package PR, its merge SHA and
  a passing receipt at that merge SHA for exactly the scenarios on the work package's card or,
  when the card carries none, for every `@verify` scenario of the PR. `scenario_rule` in the
  verdict says which of the two applied.
- Project board: one GitHub Project projection per conveyor project — its work packages, delivery
  PRs, anchor and nested task issues only.
- Forward-only: a PR created before the UTC boundary `2026-12-27T00:00:00Z` (`EFFECTIVE_SINCE`)
  or flagged `legacy` is reported `status: legacy` with no target-model gap.

CLI:
    work_package_lineage.py --record PATH --pr FILE [--issues FILE] [--prs FILE]
        [--branches FILE] [--receipts FILE] [--head-sha SHA] [--legacy] [--json]
    work_package_lineage.py --record PATH --acceptance FILE [--prs FILE] [--receipts FILE] [--json]
    work_package_lineage.py --record PATH --board PROJECT_KEY [--issues FILE] [--prs FILE] [--json]
    work_package_lineage.py --self-test
Exit codes: 0 ready/accepted/board, 1 gaps, 2 unreadable input or usage error.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
import issue_contract as contract  # noqa: E402  (single source of the BDD parsers)

SCHEMA = "work-package-lineage/v1"
BOARD_SCHEMA = "work-package-board/v1"
ACCEPTANCE_SCHEMA = "work-package-acceptance/v1"
EFFECTIVE_SINCE = "2026-12-27"
EFFECTIVE_SINCE_TS = "2026-12-27T00:00:00Z"
EFFECTIVE_SINCE_DT = datetime(2026, 12, 27, tzinfo=timezone.utc)
WP_LABEL_PREFIX = "wp:"
PROJECT_LABEL_PREFIX = "project:"
ACTIVE_TRANCHE_STATES = frozenset({"authorised", "in_review"})
PASS_RESULTS = frozenset({"pass", "passed", "success", "ok"})
BOARD_FIELDS = (
    "Project",
    "Tranche",
    "Work package",
    "State",
    "Status",
    "Delivery PR",
    "Merge SHA",
    "Scenarios",
    "Tasks",
)

WP_BRANCH_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
# ADR 0044 hierarchy heads (mirrors scripts/ci/branch_model.py): the project's roll-up branch
# and its tranche roll-up branch.
PROJECT_BRANCH_RE = re.compile(r"^project/(?P<key>[A-Za-z0-9][A-Za-z0-9._-]*)$")
TRANCHE_BRANCH_RE = re.compile(r"^tranche/(?P<number>\d+)-(?P<slug>[a-z0-9][a-z0-9-]*)$")
LEGACY_BRANCH_RE = re.compile(r"^issue/(?P<issue>\d+)-(?P<slug>.+)$")
UUID_RE = re.compile(r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$")
UUID_IN_RE = re.compile(r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}")
CLOSES_RE = re.compile(r"(?i)\b(?:closes|fixes|resolves)\s*:?\s*#(\d+)\b")
HEADING_RE = re.compile(r"^(#{2,3})\s+(.*?)\s*$")
# One entry of a project PR's package list: `### `wp:<full uuid>` <title>`.
PACKAGE_HEADING_RE = re.compile(r"^###\s+(?:work\s+package\s+)?`?wp:(?P<id>[^\s`]*)`?", re.IGNORECASE)
COMMENT_RE = re.compile(r"<!--.*?(?:-->|\Z)", re.S)
TABLE_ROW_RE = re.compile(r"^\s*\|(.+)\|\s*$")


@dataclass(frozen=True)
class Gap:
    """One named refusal or gap: a stable code and a human sentence."""

    code: str
    message: str

    def as_dict(self) -> dict[str, str]:
        return {"code": self.code, "message": self.message}


def _gap_dicts(gaps: list[Gap]) -> list[dict[str, str]]:
    return [gap.as_dict() for gap in gaps]


def _dedupe(gaps: list[Gap]) -> list[Gap]:
    seen: set[tuple[str, str]] = set()
    out: list[Gap] = []
    for gap in gaps:
        key = (gap.code, gap.message)
        if key not in seen:
            seen.add(key)
            out.append(gap)
    return out


def _labels(item: Any) -> list[str]:
    names: list[str] = []
    for label in (item or {}).get("labels", []) if isinstance(item, dict) else []:
        if isinstance(label, str):
            name = label.strip()
        elif isinstance(label, dict) and isinstance(label.get("name"), str):
            name = label["name"].strip()
        else:
            continue
        if name and name not in names:
            names.append(name)
    return names


def _wp_ids_from_labels(labels: list[str]) -> list[str]:
    ids: list[str] = []
    for name in labels:
        if not name.startswith(WP_LABEL_PREFIX):
            continue
        value = name[len(WP_LABEL_PREFIX) :].strip()
        if value and value not in ids:
            ids.append(value)
    return ids


def _string(value: Any) -> str:
    return value if isinstance(value, str) else ("" if value is None else str(value))


def _int_value(value: Any) -> int | None:
    if isinstance(value, bool):
        return None
    if isinstance(value, int):
        return value
    if isinstance(value, str):
        text = value.strip().strip("`").strip()
        if re.fullmatch(r"-?\d+", text):
            return int(text)
    return None


def _uuid_in(raw: str | None) -> str | None:
    if raw is None:
        return None
    match = UUID_IN_RE.search(str(raw))
    if match:
        return match.group(0)
    text = str(raw).strip().strip("`* ").strip()
    if text.startswith(WP_LABEL_PREFIX):
        text = text[len(WP_LABEL_PREFIX) :].strip()
    return text if UUID_RE.match(text) else None


def short_id(wp_id: str) -> str:
    """The 8 characters that a branch name shows of a package id: its last 8.

    The first 8 are the time of creation, so packages that were made together share them. This is the
    one definition of `<wp8>`; scripts, hooks and documents refer to it.
    """
    return wp_id.strip().lower()[-8:]


def branch_fits(branch: dict[str, Any] | None, wp_id: str) -> bool:
    """Whether a parsed `wp/` branch may be the branch of this package: a lookup, never a proof."""
    if not branch or branch.get("kind") != "wp":
        return False
    if branch.get("wp_id"):
        return branch["wp_id"].lower() == wp_id.strip().lower()
    return branch["wp8"].lower() == short_id(wp_id)


def branch_contradicts(branch: dict[str, Any], wp_id: str) -> bool:
    """Whether a `wp/` branch cannot belong to the package that its record names by full id.

    Branches from before 2026-12-31 show the first 8 characters. The record already decided which
    package it is, so that older form is no contradiction. It never finds a package by itself.
    """
    return not branch_fits(branch, wp_id) and (
        bool(branch.get("wp_id")) or branch["wp8"].lower() != wp_id.strip().lower()[:8])


def parse_branch(ref: str) -> dict[str, Any] | None:
    """Parse a work-package, project/tranche roll-up or legacy unit branch ref; None otherwise."""
    text = (ref or "").strip()
    match = WP_BRANCH_RE.match(text)
    if match:
        # `wp8` is a hint for people (`short_id`). Only a branch that carries the full id, `wp/<project-key>-<uuid>-<slug>`, names its package by itself.
        full = UUID_IN_RE.match(f"{match.group('wp8')}-{match.group('slug')}")
        return {
            "kind": "wp",
            "project_key": match.group("project"),
            "wp8": match.group("wp8"),
            "wp_id": full.group(0) if full else None,
            "slug": match.group("slug"),
        }
    match = PROJECT_BRANCH_RE.match(text)
    if match:
        return {"kind": "project", "project_key": match.group("key")}
    match = TRANCHE_BRANCH_RE.match(text)
    if match:
        return {
            "kind": "tranche",
            "number": int(match.group("number")),
            "slug": match.group("slug"),
        }
    match = LEGACY_BRANCH_RE.match(text)
    if match:
        return {"kind": "legacy_issue", "issue": int(match.group("issue")), "slug": match.group("slug")}
    return None


def programme_rows(body: str) -> dict[str, str]:
    """The `## Programme` table rows of a PR or issue body, keyed lowercase."""
    rows: dict[str, str] = {}
    in_section = False
    level = 0
    for line in (body or "").splitlines():
        heading = HEADING_RE.match(line)
        if heading:
            hashes = len(heading.group(1))
            title = heading.group(2).strip().lower().rstrip("#").strip()
            if in_section and hashes <= level:
                in_section = False
            if not in_section and title == "programme":
                in_section = True
                level = hashes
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
        if not key or key.lower() == "field" or set(key) <= set("-: "):
            continue
        rows[key.lower()] = value
    return rows


WP_ROW_KEYS = ("work package", "work packages", "work_package", "wp")
# The headings of an id column. The second group counts only when the first is absent, because a
# `Work package` column beside a `Node` column holds the title.
ID_COLUMNS = (
    ("node", "node id", "wbs node", "wbs node id", "work package id", "work package node id"),
    (*WP_ROW_KEYS, "id", "uuid"),
)
LISTED_ID_RE = re.compile(rf"(?:[\s`*,;+&]|<br(?: ?/)?>|and\b)*(?:wp:)?({UUID_IN_RE.pattern})(?![\w-])", re.IGNORECASE)


def _leading_ids(value: str) -> tuple[list[str], bool]:
    """The full ids a cell starts with, and whether it holds nothing else."""
    ids: list[str] = []
    position = 0
    while match := LISTED_ID_RE.match(value, position):
        ids.append(match.group(1).lower())
        position = match.end()
    return ids, not value[position:].strip("`*,;. ")


def named_work_packages(body: str) -> list[str]:
    """The work packages a PR body names as its own, by their full ids.

    Two fixed places count, each under a heading of the second level:

    - `## Programme`: a `Work package` row that holds only ids, in the table directly under the
      heading;
    - `## Work packages`: the id column of its tables, when the section holds nothing but tables.
      Text there, before or after, can say that the packages are not delivered, so it voids the
      section.

    An id anywhere else is a mention. The engine applies the same rule
    (`conveyor_domain::work_package_identity`); `tests/fixtures/work_package_identity.json` is
    checked against both.
    """
    return read_work_packages(body)[0]


def unclear_work_packages(body: str) -> list[str]:
    """The work packages a PR body lists in such a place without meeting the rule.

    They are not named, but the PR may well deliver them: a voided section, a cell with more text,
    two id columns, a longer heading or one of another level. An open PR keeps blocking them.
    """
    return read_work_packages(body)[1]


def read_work_packages(body: str) -> tuple[list[str], list[str]]:
    """The named and the unclear work packages of a PR body."""
    ids: list[str] = []
    unclear: list[str] = []
    listed: list[str] = []
    section = ""
    # The table that counts is over, or the section is void.
    closed = False
    rows = 0
    fence = ""
    comment = False
    # The id columns of the table being read; None before its heading row.
    columns: list[int] | None = None
    lines = (body or "").split("\n")
    for index, raw in enumerate(lines):
        line = raw.strip()
        text = bool(line)
        cells: list[str] | None = None
        if comment or line.startswith("<!--") and not fence and not raw.startswith(("    ", "\t")):
            # What follows a comment on its last line is text, never a row.
            end = line.find("-->")
            comment = end < 0
            text = False
            if not comment:
                line, comment = _without_comments(line[end + 3 :], lines[index + 1 :])
                text = bool(line)
        elif fence:
            if line.startswith(fence) and not line.strip(fence[0]):
                fence = ""
        elif raw.startswith(("    ", "\t")):
            pass
        elif line.startswith("~~~") or (line.startswith("```") and "`" not in line.lstrip("`")):
            fence = line[: len(line) - len(line.lstrip(line[0]))]
        else:
            line, comment = _without_comments(line, lines[index + 1 :])
            text = bool(line)
            title = line.lstrip("#")
            level = len(line) - len(title)
            if 1 <= level <= 6 and title.startswith(" "):
                ids.extend(listed)
                listed = []
                title = title.strip("# ").lower()
                section = title.split(" (")[0]
                closed, rows, columns = level != 2 or section != title, 0, None
                continue
            if len(line) >= 2 and line.startswith("|") and line.endswith("|"):
                cells = [cell.strip() for cell in line[1:-1].replace("\\|", " ").split("|")]
        if section == "programme":
            if cells is None:
                closed = closed or text or rows > 0
                continue
            rows += 1
            if len(cells) == 2 and cells[0].strip("*` ").lower() in WP_ROW_KEYS:
                found, alone = _leading_ids(cells[1])
                (listed if alone and not closed else unclear).extend(found)
        elif section in ("work package", "work packages"):
            if cells is None:
                columns = None
                if text:
                    closed = True
                    unclear.extend(listed)
                    listed = []
            elif columns is None:
                columns = _id_columns(cells)
            else:
                for column in columns:
                    bare = cells[column] if column < len(cells) else ""
                    bare = bare.strip("*` ").lower().removeprefix("wp:")
                    if UUID_RE.match(bare):
                        (listed if len(columns) == 1 and not closed else unclear).append(bare)
    named = list(dict.fromkeys(ids + listed))
    return named, [wp_id for wp_id in dict.fromkeys(unclear) if wp_id not in named]


def _without_comments(line: str, later: list[str]) -> tuple[str, bool]:
    """The line without its comments, and whether the last one continues on the next line.

    `<!--` inside a code span, or never closed, is text.
    """
    start = line.find("<!--")
    while start >= 0:
        if line.count("`", 0, start) % 2:
            start = line.find("<!--", start + 4)
            continue
        end = line.find("-->", start + 4)
        if end < 0:
            if any("-->" in row for row in later):
                return line[:start].strip(), True
            break
        line = line[:start] + line[end + 3 :]
        start = line.find("<!--", start)
    return line.strip(), False


def _id_columns(cells: list[str]) -> list[int]:
    """The columns of a heading row that say they hold ids. Only a single one is clear."""
    names = [cell.strip("*` ").lower() for cell in cells]
    for headings in ID_COLUMNS:
        found = [index for index, name in enumerate(names) if name in headings]
        if found:
            return found
    return []


def _row_value(rows: dict[str, str], *names: str) -> str | None:
    for name in names:
        if name.lower() in rows:
            return rows[name.lower()]
    return None


def _parse_tranche(value: str | None) -> int | None:
    text = _string(value).strip().strip("`").strip()
    if not text:
        return None
    if text.lower().startswith(("none", "pending", "n/a", "—", "-", "–")):
        return None
    text = re.sub(r"#\s*\d+", "", text)
    match = re.search(r"(?i)\b(?:t|tranche)?\s*([0-9]+)\b", text)
    return int(match.group(1)) if match else None


def _milestone_tranche(milestone: Any) -> int | None:
    if isinstance(milestone, dict):
        name = _string(milestone.get("title") or milestone.get("name") or milestone.get("number"))
    else:
        name = _string(milestone)
    if not name.strip():
        return None
    match = re.match(r"(?i)^T\s*(\d+)\b", name.strip())
    if match:
        return int(match.group(1))
    return _int_value(name)


def _find_issue(issues: Any, number: int) -> dict[str, Any] | None:
    for issue in issues or []:
        if isinstance(issue, dict) and _int_value(issue.get("number")) == number:
            return issue
    return None


def normalize_record(record: Any) -> dict[str, Any]:
    """Normalise the programme record (combined fixture or msp + programme documents)."""
    if not isinstance(record, dict):
        raise ValueError("record must be a JSON object")
    msp = record.get("msp") if isinstance(record.get("msp"), dict) else {}
    programme = record.get("programme") if isinstance(record.get("programme"), dict) else {}
    work = record.get("work") if isinstance(record.get("work"), dict) else {}

    def pick(key: str) -> list:
        value = record.get(key)
        if value is None:
            value = msp.get(key)
        if value is None and key == "projects":
            value = programme.get("projects")
        if value is None and key == "cards":
            value = work.get("cards")
        return [row for row in value or [] if isinstance(row, dict)] if isinstance(value, list) else []

    return {
        "tranches": pick("tranches"),
        "projects": pick("projects"),
        "wbs_nodes": pick("wbs_nodes"),
        "project_baselines": pick("project_baselines"),
        "wbs_dependencies": pick("wbs_dependencies"),
        "cards": pick("cards"),
    }


def load_record_source(source: str | Path) -> dict[str, Any]:
    """Read the record from a snapshot directory or one JSON file.

    The directory holds msp.json and, when present, programme.json and work.json (the cards).
    """
    path = Path(source).expanduser()
    if path.is_dir():
        msp_path = path / "msp.json"
        programme_path = path / "programme.json"
        if not msp_path.is_file():
            raise ValueError(f"{msp_path}: no msp.json in the record directory")
        data: dict[str, Any] = {"msp": json.loads(msp_path.read_text(encoding="utf-8"))}
        if programme_path.is_file():
            data["programme"] = json.loads(programme_path.read_text(encoding="utf-8"))
        work_path = path / "work.json"
        if work_path.is_file():
            data["work"] = json.loads(work_path.read_text(encoding="utf-8"))
        return normalize_record(data)
    return normalize_record(json.loads(path.read_text(encoding="utf-8")))


def _nodes_by_id(record: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {
        str(node.get("id")): node
        for node in record["wbs_nodes"]
        if isinstance(node, dict) and node.get("id") is not None
    }


def _projects_by_id(record: dict[str, Any]) -> dict[str, dict[str, Any]]:
    return {
        str(project.get("id")): project
        for project in record["projects"]
        if isinstance(project, dict) and project.get("id") is not None
    }


def tranche_row(record: dict[str, Any], number: int | None, programme: Any = None) -> dict[str, Any] | None:
    """The tranche with this number, of this programme when one is given and the record names it."""
    for row in record["tranches"]:
        if _int_value(row.get("number")) == number and (not programme or row.get("programme_id") in (None, programme)):
            return row
    return None


def project_tranche(record: dict[str, Any], project: dict[str, Any]) -> dict[str, Any] | None:
    """The one way from a project to its tranche: by the programme and the number the record gives the project."""
    number = project_tranche_number(record, project)
    return None if number is None else tranche_row(record, number, project.get("programme_id"))


def _tranche_number_by_id(record: dict[str, Any]) -> dict[str, int]:
    numbers: dict[str, int] = {}
    for row in record["tranches"]:
        if not isinstance(row, dict) or row.get("id") is None:
            continue
        number = _int_value(row.get("number"))
        if number is not None:
            numbers[str(row.get("id"))] = number
    return numbers


def project_tranche_number(record: dict[str, Any], project: dict[str, Any]) -> int | None:
    meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
    number = _int_value(meta.get("tranche"))
    if number is None:
        number = _int_value(project.get("tranche_number"))
    if number is None:
        number = _int_value(project.get("tranche"))
    if number is None and project.get("tranche_id") is not None:
        number = _tranche_number_by_id(record).get(str(project.get("tranche_id")))
    return number


def work_tranches(record: dict[str, Any]) -> list[int]:
    """The work-authorised tranche numbers: planned/authorised/in_review/closed (#4677).

    Paused, stopped and retired tranches are excluded, matching the engine predicate.
    """
    live: list[int] = []
    for row in record["tranches"]:
        state = _string(row.get("state")).strip().lower()
        if state not in {"planned", "authorised", "in_review", "closed"}:
            continue
        number = _int_value(row.get("number"))
        if number is not None and number not in live:
            live.append(number)
    live.sort()
    return live


def active_tranche(record: dict[str, Any]) -> tuple[int | None, str]:
    """The unique live tranche number, or (None, reason)."""
    live = work_tranches(record)
    if len(live) == 1:
        return live[0], ""
    if not live:
        return None, "no work-authorised tranche is declared"
    listed = ", ".join(str(number) for number in live)
    return None, f"{len(live)} work-authorised tranches are live ({listed})"


def sequencing_state(record: dict[str, Any]) -> dict[str, Any]:
    live = work_tranches(record)
    return {
        "in_force": bool(live),
        "active_tranche": live[0] if len(live) == 1 else None,
        "work_tranches": live,
        "reason": "" if live else "no work-authorised tranche is declared",
    }


def wp_needs_edges(record: dict[str, Any]) -> dict[str, list[str]]:
    """Typed `needs` prerequisite edges between work packages: dependent -> prerequisites."""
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

    for edge in record["wbs_dependencies"]:
        if not isinstance(edge, dict):
            continue
        kind = _string(edge.get("kind") or "needs").strip().lower()
        if kind != "needs":
            continue
        add(
            edge.get("from") or edge.get("source") or edge.get("node") or edge.get("dependent"),
            edge.get("to") or edge.get("target") or edge.get("prerequisite") or edge.get("needs"),
        )
    for node in record["wbs_nodes"]:
        if not isinstance(node, dict) or node.get("id") is None:
            continue
        meta = node.get("meta") if isinstance(node.get("meta"), dict) else {}
        for container in (node, meta):
            for field in ("needs", "depends_on"):
                items = container.get(field)
                if not isinstance(items, list):
                    continue
                for item in items:
                    if isinstance(item, str):
                        kind = field if field == "needs" else None
                        target = item
                    elif isinstance(item, dict):
                        kind = _string(item.get("kind") or field or "").strip().lower()
                        target = (
                            item.get("to")
                            or item.get("project")
                            or item.get("prerequisite")
                            or item.get("id")
                        )
                    else:
                        continue
                    if kind == "needs":
                        add(node.get("id"), target)
    return edges


def accepted_scope_baseline(record: dict[str, Any], project_id: Any) -> dict[str, Any] | None:
    """The project's latest accepted scope baseline: kind scope, approved, frozen, distinct taker."""
    candidates: list[dict[str, Any]] = []
    for row in record["project_baselines"]:
        if not isinstance(row, dict):
            continue
        if str(row.get("project_id")) != str(project_id):
            continue
        if _string(row.get("kind")).strip().lower() != "scope":
            continue
        approved = row.get("approved_by")
        if not (isinstance(approved, str) and approved.strip()):
            continue
        taken_by = row.get("taken_by")
        if isinstance(taken_by, str) and taken_by.strip() and approved.strip() == taken_by.strip():
            continue
        snapshot = row.get("snapshot")
        if not isinstance(snapshot, dict) or snapshot.get("frozen") is not True:
            continue
        candidates.append(row)
    if not candidates:
        return None
    return max(
        candidates,
        key=lambda row: (
            str(row.get("taken_at") or row.get("created_at") or ""),
            str(row.get("id") or ""),
        ),
    )


def baseline_wbs_ids(baseline: dict[str, Any] | None) -> set[str]:
    snapshot = baseline.get("snapshot") if isinstance(baseline, dict) else None
    rows = snapshot.get("wbs") if isinstance(snapshot, dict) else None
    ids: set[str] = set()
    for row in rows or []:
        if isinstance(row, dict):
            value = row.get("id") or row.get("wbs_id") or row.get("node_id")
            if value is not None:
                ids.add(str(value))
        elif isinstance(row, str):
            ids.add(row)
    return ids


def _extract_wp_identity(pr: dict[str, Any]) -> tuple[str | None, list[Gap]]:
    """The PR's work-package UUID from its `wp:` label and/or Programme table row."""
    gaps: list[Gap] = []
    label_ids = _wp_ids_from_labels(_labels(pr))
    body = _string(pr.get("body"))
    body_ids = named_work_packages(body)
    body_id = next(iter(body_ids), None)
    if body_id is None:
        body_raw = _row_value(programme_rows(body), *WP_ROW_KEYS)
        if body_raw is not None:
            gaps.append(
                Gap(
                    "malformed_work_package",
                    f"the Programme `Work package` row {body_raw!r} names no work package: the "
                    "table directly under `## Programme` holds only the full id there",
                )
            )
    if len(label_ids) > 1:
        gaps.append(
            Gap(
                "multiple_work_packages",
                f"the PR carries more than one wp:<uuid> label: {', '.join(label_ids)}",
            )
        )
    if label_ids and body_ids and label_ids[0].lower() not in body_ids:
        gaps.append(
            Gap(
                "work_package_conflict",
                f"the PR label wp:{label_ids[0]} disagrees with the Programme Work package row {body_id}",
            )
        )
    wp_id: str | None = None
    if label_ids:
        wp_id = label_ids[0]
    elif body_id:
        wp_id = body_id
    if wp_id is None and not gaps:
        gaps.append(
            Gap(
                "no_work_package_identity",
                "no `wp:<uuid>` label or Programme `Work package` row names the work package",
            )
        )
    return wp_id, gaps


def resolve_work_package(
    record: dict[str, Any], pr: dict[str, Any], issues: Any = ()
) -> dict[str, Any]:
    """Resolve a work-package PR to its WBS node, project, tranche and branch identity."""
    gaps: list[Gap] = []
    body = pr.get("body") or ""
    labels = _labels(pr)
    rows = programme_rows(body)
    nodes = _nodes_by_id(record)
    projects = _projects_by_id(record)
    projects_by_key = {
        str(project.get("key") or project.get("id")): project for project in projects.values()
    }
    wp_id, identity_gaps = _extract_wp_identity(pr)
    gaps.extend(identity_gaps)

    branch = parse_branch(_string(pr.get("head_ref") or pr.get("head")))
    anchor_issue: dict[str, Any] | None = None
    rollup_head = branch is not None and branch["kind"] in ("project", "tranche")
    if rollup_head:
        # A project/<KEY> PR is the project's roll-up (ADR 0044) and a
        # tranche/<n>-<slug> PR its parent roll-up: both carry their identity through the
        # branch, not through a wp:<uuid> work package.
        wp_id = None
        gaps = [gap for gap in gaps if gap.code != "no_work_package_identity"]
    if branch is None:
        gaps.append(
            Gap(
                "branch_shape",
                f"branch {pr.get('head_ref')!r} is neither wp/<project-key>-<wp8>-<slug> "
                "nor issue/<n>-<slug>",
            )
        )
    elif branch["kind"] == "tranche":
        pass  # a tranche roll-up PR carries no work-package identity; its base rule lives in branch_model
    elif branch["kind"] == "wp" and wp_id and branch_contradicts(branch, wp_id):
        gaps.append(
            Gap(
                "branch_identity_mismatch",
                f"branch {pr.get('head_ref')} carries wp8 {branch['wp8']} but the work package "
                f"id is {wp_id}",
            )
        )
    elif branch["kind"] == "legacy_issue":
        anchor_issue = _find_issue(issues, branch["issue"])
        if anchor_issue is None:
            gaps.append(
                Gap(
                    "legacy_branch_without_anchor",
                    f"legacy branch {pr.get('head_ref')} names issue #{branch['issue']} which is "
                    "not among the supplied issues",
                )
            )
        else:
            anchor_labels = _labels(anchor_issue)
            anchor_wps = _wp_ids_from_labels(anchor_labels)
            if "task" in anchor_labels:
                gaps.append(
                    Gap(
                        "task_pr_forbidden",
                        f"issue #{branch['issue']} is a task; it may not own a PR/branch — commit "
                        f"it on the project PR for {wp_id or 'its work package'}",
                    )
                )
            if wp_id and wp_id not in anchor_wps:
                gaps.append(
                    Gap(
                        "legacy_branch_without_anchor",
                        f"anchor issue #{branch['issue']} carries no wp:{wp_id} label",
                    )
                )
            elif not wp_id and anchor_wps:
                wp_id = anchor_wps[0]

    node: dict[str, Any] | None = None
    project: dict[str, Any] | None = None
    project_key = ""
    tranche_number: int | None = None
    if wp_id:
        # A legacy branch resolved through its anchor issue supplies the work-package identity.
        gaps = [gap for gap in gaps if gap.code != "no_work_package_identity"]
        node = nodes.get(wp_id)
        if node is None:
            gaps.append(
                Gap("unknown_work_package", f"work package {wp_id} is not a WBS node in the record")
            )
        else:
            kind = _string(node.get("kind")).strip().lower()
            if kind != "work_package":
                gaps.append(
                    Gap(
                        "not_work_package",
                        f"WBS node {wp_id} is kind {kind or 'unknown'}, not work_package",
                    )
                )
                node = None
        if node is not None:
            project = projects.get(str(node.get("project_id")))
            if project is None:
                gaps.append(
                    Gap(
                        "unknown_project",
                        f"work package {wp_id} belongs to project {node.get('project_id')!r}, "
                        "which is not in the record",
                    )
                )
            else:
                project_key = _string(project.get("key") or project.get("id"))
                tranche_number = project_tranche_number(record, project)
    elif branch is not None and branch["kind"] == "project":
        project = projects_by_key.get(branch["project_key"])
        project_key = branch["project_key"]
        if project is None:
            gaps.append(
                Gap(
                    "unknown_project",
                    f"project branch {pr.get('head_ref')} names project {branch['project_key']} "
                    "which is not in the programme record",
                )
            )
        else:
            project_key = _string(project.get("key") or project.get("id"))
            tranche_number = project_tranche_number(record, project)

    label_projects: list[str] = []
    for label in labels:
        if label.startswith(PROJECT_LABEL_PREFIX):
            label_projects.append(label[len(PROJECT_LABEL_PREFIX) :])
        elif label in projects_by_key:
            label_projects.append(label)
    label_projects = list(dict.fromkeys(label_projects))
    if len(label_projects) > 1:
        gaps.append(
            Gap("multiple_projects", f"more than one project-key label: {', '.join(label_projects)}")
        )
    body_project = _row_value(rows, "project")
    named_projects = [
        str(value).strip().strip("`").strip()
        for value in ([body_project] if body_project else []) + label_projects
        if value
    ]
    if project is not None:
        for named in named_projects:
            if named not in (project_key, str(project.get("id"))):
                gaps.append(
                    Gap(
                        "project_mismatch",
                        f"the PR names project {named!r} but work package {wp_id} belongs to "
                        f"project {project_key}",
                    )
                )
                break
        if branch and branch["kind"] == "wp" and branch["project_key"] != project_key:
            gaps.append(
                Gap(
                    "branch_identity_mismatch",
                    f"branch {pr.get('head_ref')} names project {branch['project_key']} but work "
                    f"package {wp_id} belongs to {project_key}",
                )
            )

    tranche_raw = _row_value(rows, "tranche")
    named_tranche = _parse_tranche(tranche_raw) if tranche_raw is not None else None
    if named_tranche is not None and tranche_number is not None and named_tranche != tranche_number:
        gaps.append(
            Gap(
                "tranche_mismatch",
                f"Programme Tranche says {named_tranche} but work package {wp_id} is in project "
                f"{project_key} tranche {tranche_number}",
            )
        )
    milestone_tranche = _milestone_tranche(pr.get("milestone"))
    if (
        milestone_tranche is not None
        and tranche_number is not None
        and milestone_tranche != tranche_number
    ):
        gaps.append(
            Gap(
                "tranche_mismatch",
                f"milestone {pr.get('milestone')!r} does not match project {project_key} "
                f"tranche {tranche_number}",
            )
        )

    return {
        "wp_id": wp_id,
        "node": node,
        "project": project,
        "project_key": project_key,
        "tranche_number": tranche_number,
        "branch": branch,
        "anchor_issue": anchor_issue,
        "gaps": gaps,
    }


def scenario_section(body: str) -> str | None:
    """The Gherkin section of a work-package PR (`Acceptance criteria` or the issue heading)."""
    for name in ("Acceptance criteria", "Parts and acceptance criteria"):
        lines = contract.section_lines(body, name, suffix=True)
        if lines is not None:
            return "\n".join(lines)
    return None


def scenario_specs(body: str) -> list[dict[str, Any]]:
    """The PR's Gherkin scenarios: id (nearest @verify above), name, Given/When/Then presence."""
    section = scenario_section(body)
    if section is None:
        return []
    scenarios = list(contract.SCENARIO_RE.finditer(section))
    tags = list(contract.VERIFY_TAG_RE.finditer(section))
    specs: list[dict[str, Any]] = []
    for index, match in enumerate(scenarios):
        end = scenarios[index + 1].start() if index + 1 < len(scenarios) else len(section)
        key = ""
        for tag in tags:
            if tag.start() > match.start():
                break
            key = tag.group(1)
        segment = section[match.end() : end]
        steps = {
            keyword: bool(
                re.search(rf"^\s*{keyword}\b", segment, re.IGNORECASE | re.MULTILINE)
            )
            for keyword in ("Given", "When", "Then")
        }
        specs.append({"id": key, "name": match.group(1).strip(), "steps": steps})
    return specs


def scenario_cell_id(cell: str) -> str:
    """The @verify id a DoD scenario cell names (`@verify=X`, a backticked id, or bare X)."""
    match = contract.VERIFY_TAG_RE.search(cell or "")
    if match:
        return match.group(1)
    return _string(cell).strip().strip("`* ").split()[0] if _string(cell).strip() else ""


def _normalise_command(command: str) -> str:
    return " ".join(command.replace("`", "").replace("*", "").split())


def dod_table(body: str) -> tuple[list[str], list[dict[str, Any]]] | None:
    """The Definition-of-done table: (header, rows), or None when the section is absent."""
    lines = contract.section_lines(body, "Definition of done", suffix=True)
    if lines is None:
        return None
    header: list[str] = []
    rows: list[dict[str, Any]] = []
    in_table = False
    for line in lines:
        stripped = line.strip()
        if not stripped.startswith("|"):
            in_table = False
            continue
        cells = [cell.strip() for cell in stripped.strip("|").split("|")]
        if cells and all(re.fullmatch(r":?-{3,}:?", cell) for cell in cells):
            continue
        if not in_table:
            header = cells
            in_table = True
            continue
        evidence_index = next(
            (i for i, cell in enumerate(header) if "evidence" in cell.lower()), 1
        )
        verify_index = next(
            (i for i, cell in enumerate(header) if "verify" in cell.lower()), None
        )
        evidence = cells[evidence_index] if evidence_index < len(cells) else ""
        normalised = contract._normalise_evidence(evidence)
        rows.append(
            {
                "scenario": scenario_cell_id(cells[0] if cells else ""),
                "cells": cells,
                "evidence": evidence,
                "evidenced": bool(normalised) and normalised not in contract.UNDONE_DOD_CELLS,
                "verify": (
                    contract._command_of(cells[verify_index])
                    if verify_index is not None and verify_index < len(cells)
                    else ""
                ),
                "has_verify_column": verify_index is not None,
            }
        )
    return header, rows


def bdd_gaps(pr_body: str) -> list[Gap]:
    """The four delivery artefacts a work-package PR body must carry (empty = pass)."""
    gaps: list[Gap] = []
    for message in contract.story_gaps(pr_body):
        gaps.append(Gap("bdd_story", message))
    section = scenario_section(pr_body)
    specs = scenario_specs(pr_body)
    if section is None:
        gaps.append(
            Gap("bdd_scenarios", "`Acceptance criteria` section with the work package's Gherkin")
        )
    elif not specs:
        gaps.append(Gap("bdd_scenarios", "no Gherkin `Scenario:` in the acceptance criteria"))
    else:
        seen: set[str] = set()
        for spec in specs:
            if not spec["id"]:
                gaps.append(
                    Gap("bdd_verify_missing", f"scenario {spec['name']!r} has no @verify tag")
                )
                continue
            if spec["id"] in seen:
                gaps.append(
                    Gap(
                        "bdd_verify_duplicate",
                        f"@verify id {spec['id']} is shared by more than one scenario",
                    )
                )
            seen.add(spec["id"])
            missing = [key for key, present in spec["steps"].items() if not present]
            if missing:
                gaps.append(
                    Gap(
                        "bdd_scenario_steps",
                        f"scenario {spec['name']!r} has no {'/'.join(missing)} step",
                    )
                )
    commands = contract.scenario_verify_commands(pr_body)
    for spec in specs:
        verify_id = spec["id"]
        if not verify_id:
            continue
        command = commands.get(verify_id, "")
        if not command:
            gaps.append(Gap("bdd_verify_missing", f"no `Verify:` command for `{verify_id}`"))
            continue
        route, detail = contract.verify_route(command)
        if route == "refused":
            gaps.append(
                Gap(
                    "bdd_verify_route",
                    f"scenario `{verify_id}` has no provable acceptance: {detail}",
                )
            )
    if contract.section_lines(pr_body, "Definition of ready", suffix=True) is None:
        gaps.append(
            Gap("bdd_invest", "`Definition of ready` section with the six INVEST rows")
        )
    else:
        for message in contract.invest_gaps(pr_body, suffix=True, table=True):
            gaps.append(Gap("bdd_invest", message))
    table = dod_table(pr_body)
    if table is None:
        gaps.append(
            Gap("bdd_dod", "`Definition of done` section with one evidence row per scenario")
        )
    else:
        header, rows = table
        has_verify = any(row["has_verify_column"] for row in rows) or any(
            "verify" in cell.lower() for cell in header
        )
        if not has_verify:
            gaps.append(
                Gap(
                    "bdd_dod_verify_column",
                    "the Definition-of-done table names no `Verify:` column",
                )
            )
        by_id: dict[str, dict[str, Any]] = {}
        for row in rows:
            if row["scenario"] and row["scenario"] not in by_id:
                by_id[row["scenario"]] = row
        for spec in specs:
            verify_id = spec["id"]
            if not verify_id:
                continue
            row = by_id.get(verify_id)
            if row is None:
                row = next(
                    (
                        candidate
                        for candidate in rows
                        if any(
                            contract._cell_names(cell, verify_id)
                            for cell in candidate["cells"][:1]
                        )
                    ),
                    None,
                )
            if row is None:
                gaps.append(
                    Gap(
                        "bdd_dod_row_missing",
                        f"a Definition-of-done row for `{verify_id}`",
                    )
                )
                continue
            if not row["evidenced"]:
                gaps.append(
                    Gap(
                        "bdd_dod_evidence_unfilled",
                        f"the Definition-of-done row for `{verify_id}` has no evidence",
                    )
                )
            declared = commands.get(verify_id, "")
            if row["has_verify_column"] and declared and row["verify"]:
                if _normalise_command(row["verify"]) != _normalise_command(declared):
                    gaps.append(
                        Gap(
                            "bdd_dod_verify_mismatch",
                            f"the Definition-of-done row for `{verify_id}` verifies "
                            f"`{row['verify']}` but the scenario declares `{declared}`",
                        )
                    )
    return gaps


def sequencing_gaps(record: dict[str, Any], resolved: dict[str, Any]) -> list[Gap]:
    """Tranche, accepted-baseline and `needs`-prerequisite gaps for a resolved work package."""
    state = sequencing_state(record)
    if not state["in_force"]:
        return [
            Gap(
                "sequencing_tranche",
                "the programme sequencing state is unprovable: no work-authorised tranche "
                "(planned, authorised, in_review or closed) is declared; the sequencing gate "
                "fails closed",
            )
        ]
    node = resolved.get("node")
    project = resolved.get("project")
    wp_id = resolved.get("wp_id")
    if not node or not project or not wp_id:
        return []
    live = state.get("work_tranches") or []
    gaps: list[Gap] = []
    project_key = resolved.get("project_key") or ""
    tranche_number = resolved.get("tranche_number")
    if tranche_number not in live:
        listed = ", ".join(str(number) for number in live)
        gaps.append(
            Gap(
                "sequencing_tranche",
                f"work package {wp_id} belongs to project {project_key} in tranche "
                f"{tranche_number}, not a work-authorised tranche ({listed})",
            )
        )
        return gaps
    baseline = accepted_scope_baseline(record, project.get("id"))
    if baseline is None:
        gaps.append(
            Gap(
                "sequencing_baseline_missing",
                f"project {project_key} has no accepted scope baseline (kind=scope, approved, "
                f"frozen) for work package {wp_id}",
            )
        )
        return gaps
    if str(wp_id) not in baseline_wbs_ids(baseline):
        baseline_id = baseline.get("id") or "accepted scope baseline"
        gaps.append(
            Gap(
                "sequencing_baseline_absent",
                f"work package {wp_id} is not in project {project_key}'s accepted scope "
                f"baseline ({baseline_id})",
            )
        )
        return gaps
    edges = wp_needs_edges(record)
    nodes = _nodes_by_id(record)
    for prerequisite in edges.get(str(wp_id), []):
        pre_node = nodes.get(prerequisite)
        if pre_node is None:
            gaps.append(
                Gap(
                    "sequencing_prerequisite_missing",
                    f"`needs` prerequisite work package {prerequisite} for {wp_id} is absent "
                    "from the WBS record",
                )
            )
            continue
        status = _string(pre_node.get("status")).strip().lower()
        if status != "accepted":
            title = pre_node.get("title") or prerequisite
            gaps.append(
                Gap(
                    "sequencing_prerequisite_not_accepted",
                    f"`needs` prerequisite work package {prerequisite} ({title}) for {wp_id} "
                    f"is {pre_node.get('status') or 'unknown'}, not accepted",
                )
            )
    return gaps


def _issue_wp_index(issues: Any) -> dict[int, list[str]]:
    """Index issues by number to their `wp:<uuid>` label ids, once per projection."""
    index: dict[int, list[str]] = {}
    for issue in issues or []:
        if not isinstance(issue, dict):
            continue
        number = _int_value(issue.get("number"))
        if number is None:
            continue
        ids: list[str] = []
        for raw in _wp_ids_from_labels(_labels(issue)):
            value = _uuid_in(raw) or raw.strip()
            if value and value not in ids:
                ids.append(value)
        if ids:
            index[number] = ids
    return index


def _wp_ids_of_pr(
    pr: dict[str, Any], issue_index: dict[int, list[str]] | None = None
) -> list[str]:
    """Every work-package UUID a PR names.

    Sources, in order: `wp:<uuid>` labels on the PR, the ids its body names
    (`named_work_packages`), and — when an issue index is supplied — the anchor issue each `Closes #<n>` line
    names that carries a `wp:<uuid>` label (the transitional `issue/<anchor>-<slug>` lane).
    The lineage identity contract (`_extract_wp_identity`) still requires the PR's own label
    or Programme row; this best-effort set is for multiplicity and board projection only.
    """
    ids: list[str] = []
    for raw in _wp_ids_from_labels(_labels(pr)):
        value = _uuid_in(raw) or raw.strip()
        if value and value not in ids:
            ids.append(value)
    for value in named_work_packages(_string(pr.get("body"))):
        if value not in ids:
            ids.append(value)
    if issue_index:
        for number in CLOSES_RE.findall(_string(pr.get("body"))):
            for value in issue_index.get(int(number), ()):
                if value not in ids:
                    ids.append(value)
    return ids


def package_list(body: str | None) -> tuple[list[dict[str, Any]], list[Gap]]:
    """The packages a project PR lists, with the text and the `@verify` ids of each, and what is wrong.

    The list is the `## Parts and acceptance criteria` section, with one `### `wp:<full uuid>` <title>`
    entry per package. A comment and a code block hold no entry.
    """
    lines = contract.section_lines(COMMENT_RE.sub(" ", _string(body)), "Parts and acceptance criteria")
    entries: list[dict[str, Any]] = []
    gaps: list[Gap] = []
    before: list[str] = []
    into, fence = before, ""
    for line in lines or []:
        mark = re.match(r"^ {0,3}(`{3,}|~{3,})", line)
        if mark and not fence:
            fence = mark.group(1)
        elif mark and mark.group(1).startswith(fence):
            fence = ""
        elif not fence and line.startswith("### "):
            named = PACKAGE_HEADING_RE.match(line)
            if named:
                into = []
                entries.append({"id": named.group("id").lower(), "lines": into})
                continue
            into = before
        into.append(line)
    if contract.scenario_verify_ids("## Parts and acceptance criteria\n" + "\n".join(before)):
        gaps.append(Gap("scenario_without_package", "a scenario of the list stands under no package heading"))
    owners: dict[str, set[str]] = {}
    seen: set[str] = set()
    for entry in entries:
        name = entry["id"]
        entry["text"] = "## Parts and acceptance criteria\n\n" + "\n".join(entry.pop("lines")) + "\n"
        entry["scenarios"] = contract.scenario_verify_ids(entry["text"])
        if not UUID_RE.match(name):
            gaps.append(Gap("package_id_not_full", f"the list names {name!r}; write the full id of the package"))
        if name in seen:
            gaps.append(Gap("package_listed_twice", f"the list names work package {name} twice"))
        seen.add(name)
        if not entry["scenarios"]:
            gaps.append(Gap("package_without_scenario", f"work package {name} is listed without a `@verify` scenario"))
        for said in contract.scenario_gaps(entry["text"]) if entry["scenarios"] else ():
            gaps.append(Gap("package_scenario_incomplete", f"work package {name}: {said}"))
        for verify_id in entry["scenarios"]:
            owners.setdefault(verify_id, set()).add(name)
    # A shared scenario may support a package, but it proves no package on its own.
    for entry in entries:
        if entry["scenarios"] and all(len(owners[verify_id]) > 1 for verify_id in entry["scenarios"]):
            gaps.append(Gap("package_scenario_shared",
                            f"work package {entry['id']} has only scenarios of other packages "
                            f"({', '.join(sorted(entry['scenarios']))}); it needs at least one of its own"))
    return entries, _dedupe(gaps)


def _branch_fits(pr: dict[str, Any], wp_id: str, project_key: str | None) -> bool:
    """Whether the PR branch may mean wp_id (it fits, or it carries the older first-8 form).

    The branch is still only a hint: a full id elsewhere on the PR decides. The project-key
    label on the branch must match when it is known.
    """
    branch = parse_branch(_string(pr.get("head_ref") or pr.get("head")))
    return bool(
        branch
        and branch["kind"] == "wp"
        and not branch_contradicts(branch, wp_id)
        and (not project_key or branch["project_key"].lower() == project_key.lower())
    )


def _pr_matches_wp(
    pr: dict[str, Any], wp_id: str, issue_index: dict[int, list[str]] | None = None
) -> bool:
    """Whether a full id on the PR names wp_id: a label, its Programme row, an anchor, or a project's list."""
    target = str(wp_id).strip().lower()
    if any(identity.strip().lower() == target for identity in _wp_ids_of_pr(pr, issue_index)):
        return True
    branch = parse_branch(_string(pr.get("head_ref") or pr.get("head")))
    return bool(branch and branch["kind"] == "project") and any(
        entry["id"] == target for entry in package_list(pr.get("body"))[0]
    )


def _pr_lacks_id(
    pr: dict[str, Any], wp_id: str, project_key: str | None = None, record: Any = None
) -> bool:
    """Whether the PR may deliver wp_id without saying so clearly.

    Its branch fits wp_id while no full id says which work package it is, or its body lists wp_id
    where it does not count (`unclear_work_packages`).

    An id that the record does not hold says nothing, as in the engine.
    """
    named = {identity.strip().lower() for identity in _wp_ids_of_pr(pr)}
    target = str(wp_id).strip().lower()
    if target not in named and target in unclear_work_packages(_string(pr.get("body"))):
        return True
    nodes = record.get("wbs_nodes") if isinstance(record, dict) else None
    if nodes:
        named &= {_string(node.get("id")).lower() for node in nodes if isinstance(node, dict)}
    return _branch_fits(pr, wp_id, project_key) and not named


def project_key_of_wp(wp_id: Any, record: Any) -> str | None:
    """The project key a WBS work-package id belongs to, from the programme record/table."""
    if not isinstance(record, dict) or not wp_id:
        return None
    nodes = record.get("wbs_nodes") if isinstance(record.get("wbs_nodes"), list) else []
    projects = record.get("projects") if isinstance(record.get("projects"), list) else []
    target = _string(wp_id).strip().lower()
    project_id: Any = None
    for node in nodes:
        if not isinstance(node, dict):
            continue
        if _string(node.get("id")).strip().lower() == target:
            project_id = node.get("project_id")
            break
    if project_id is None:
        return None
    for project in projects:
        if not isinstance(project, dict):
            continue
        if _string(project.get("id")) == _string(project_id):
            return _string(project.get("key") or project.get("id")) or None
    return None


def _is_tranche_label(name: str) -> bool:
    """Whether a label looks like a tranche label `T<n>` (also a possible project key)."""
    return bool(re.fullmatch(r"T\d+", name, re.IGNORECASE))


def project_keys_of_labels(labels: Any, record: Any = None) -> list[str]:
    """Project keys a label list names (`project:<KEY>` or a bare key of the record).

    A work-package anchor carries its project-key label (`<KEY>`, possibly `T0`); a unit issue
    may carry a tranche label `T<n>` that is also the name of a project key, so a bare `T<n>`
    counts as a project key only on an anchor or when the same label set carries no other
    project label (`T0` on a unit issue is the tranche-0 label, never the project key).
    """
    names = [name for name in (labels or []) if isinstance(name, str)]
    known: list[str] = []
    if isinstance(record, dict):
        for project in record.get("projects") or []:
            if isinstance(project, dict):
                key = _string(project.get("key") or project.get("id"))
                if key and key not in known:
                    known.append(key)
    anchor = "work-package" in names
    keys: list[str] = []
    for name in names:
        if name.startswith(PROJECT_LABEL_PREFIX):
            value = name[len(PROJECT_LABEL_PREFIX) :].strip()
            if value and value not in keys:
                keys.append(value)
        elif name in known and name not in keys:
            if not anchor and _is_tranche_label(name):
                continue  # T<n> on a unit issue is the tranche label, not the project key
            keys.append(name)
    return keys


def _project_key_from_row(value: str | None, record: Any) -> str | None:
    """The project key named by a Programme `Project` row value (`T1`, `REMED — …`)."""
    if not value:
        return None
    text = str(value).strip()
    known: list[str] = []
    if isinstance(record, dict):
        for project in record.get("projects") or []:
            if isinstance(project, dict):
                key = _string(project.get("key") or project.get("id"))
                if key and key not in known:
                    known.append(key)
    for key in known:
        if re.search(rf"(?<![A-Za-z0-9._-]){re.escape(key)}(?![A-Za-z0-9._-])", text):
            return key
    token = re.split(r"[\s—–]+", text.strip("`* "))[0].strip("`* ").strip()
    return token or None


def pr_project_keys(
    pr: Any,
    record: Any = None,
    issues: Any = (),
    issue_index: dict[int, list[str]] | None = None,
) -> list[str]:
    """Every project key a PR names: branch (`project/<KEY>`, `wp/<KEY>-…`), labels, the
    Programme `Project` row, its `wp:<uuid>` work packages and its closing anchor issues."""
    if not isinstance(pr, dict):
        return []
    keys: list[str] = []

    def add(value: str | None) -> None:
        key = _string(value).strip()
        if key and key not in keys:
            keys.append(key)

    branch = parse_branch(_string(pr.get("head_ref") or pr.get("head")))
    if branch and branch["kind"] in ("project", "wp"):
        add(branch["project_key"])
    for key in project_keys_of_labels(_labels(pr), record):
        add(key)
    add(_project_key_from_row(_row_value(programme_rows(_string(pr.get("body"))), "project"), record))
    index = issue_index if issue_index is not None else _issue_wp_index(issues)
    for wp_id in _wp_ids_of_pr(pr, index):
        add(project_key_of_wp(wp_id, record))
    return keys


def is_transitional_anchor_lane(pr: Any, issues: Any = ()) -> bool:
    """Whether a PR is a transitional work-package anchor lane (`issue/<anchor>-<slug>`).

    The documented transitional branch form (03-DELIVERY § hierarchy; CLAUDE.md): while the
    project-PR path and the `wp/**` enforcement are not wired, a work-package anchor opens its
    one PR from `issue/<anchor>-<slug>`. Two such anchor lanes of the same project are both
    accepted during the transition; the one-PR-per-project refusal binds every other pair (a
    `project/<KEY>` head, a `wp/<KEY>-…` head, or a PR carrying a wp of the project).
    """
    if not isinstance(pr, dict):
        return False
    branch = parse_branch(_string(pr.get("head_ref") or pr.get("head")))
    if not branch or branch["kind"] != "legacy_issue":
        return False
    issue = _find_issue(issues, branch["issue"])
    if issue is not None:
        labels = _labels(issue)
        return "work-package" in labels and bool(_wp_ids_from_labels(labels))
    # In the PR contract the open-PR list is enriched with the linked anchor's wp:<uuid> label.
    return bool(_wp_ids_of_pr(pr))


def _is_merged(pr: dict[str, Any]) -> bool:
    return bool(pr.get("merged_at")) or pr.get("merged") is True


def brings_new_work(pr: dict[str, Any], merged: dict[str, Any]) -> bool:
    """Whether a PR closes only open issues that the merged PR of its work package did not close.

    `closes` and `closes_open` come from the live facts (`pr_contract._pr_row`). Without them, or
    without an issue, nothing shows that the work is new.
    """
    closes = {int(number) for number in pr.get("closes") or ()}
    still_open = {int(number) for number in pr.get("closes_open") or ()}
    delivered = {int(number) for number in CLOSES_RE.findall(_string(merged.get("body")))}
    return bool(closes) and closes <= still_open and not closes & delivered


def _repair_beside_project(pr: dict[str, Any], other: dict[str, Any]) -> bool:
    """An urgent repair or listed work next to a project PR, which names every package of the project."""
    return any(
        (one.get("urgent") or one.get("listed")) and _string(two.get("head_ref")).startswith("project/")
        for one, two in ((pr, other), (other, pr))
    )


def _plain_issue_lane(pr: dict[str, Any], issues: Any = (), resolve_issues: bool = False) -> bool:
    """Whether a PR is an ordinary `issue/<n>-*` lane, not a work-package delivery PR.

    Sibling issue/task PRs often share a `wp:<uuid>` label (their unit issues belong to the same
    work package), but they do not deliver the work package itself. One-PR-per-work-package binds
    `wp/...` heads and explicit work-package anchors (`work-package` label), never plain issue
    lanes (#4833).
    """
    branch = parse_branch(_string(pr.get("head_ref") or pr.get("head")))
    if not branch or branch["kind"] != "legacy_issue":
        return False
    if "work-package" in {name.lower() for name in _labels(pr)}:
        return False
    if resolve_issues:
        if is_transitional_anchor_lane(pr, issues):
            return False
        issue = _find_issue(issues, branch["issue"])
        if issue is not None and "work-package" in {name.lower() for name in _labels(issue)}:
            return False
    return True


def multiplicity_gaps(
    resolved: dict[str, Any],
    pr: dict[str, Any],
    issues: Any = (),
    pull_requests: Any = (),
    record: Any = None,
    project_keys: Any = None,
) -> list[Gap]:
    """A second PR for the same work package or the same project, or a task owning a PR."""
    gaps: list[Gap] = []
    wp_id = resolved.get("wp_id")
    current = _int_value(pr.get("number"))
    reported: set[int] = set()
    if wp_id and not _plain_issue_lane(pr, issues, resolve_issues=True):
        for other in pull_requests or []:
            if not isinstance(other, dict):
                continue
            number = _int_value(other.get("number"))
            if current is not None and number == current:
                continue
            if _plain_issue_lane(other):
                continue
            state = _string(other.get("state")).upper()
            merged = _is_merged(other)
            if state == "CLOSED" and not merged:
                continue
            if not merged and _repair_beside_project(pr, other):
                continue
            if _pr_matches_wp(other, wp_id):
                if number is not None:
                    reported.add(number)
                if merged and brings_new_work(pr, other):
                    continue
                if merged:
                    gaps.append(
                        Gap(
                            "duplicate_work_package_pr",
                            f"PR #{other.get('number')} ({other.get('head_ref')}) was merged for "
                            f"work package {wp_id}; more work on it needs an open issue that PR "
                            "did not close",
                        )
                    )
                    continue
                gaps.append(
                    Gap(
                        "duplicate_work_package_pr",
                        f"PR #{other.get('number')} ({other.get('head_ref')}) already delivers "
                        f"work package {wp_id}; combine the two: put this work on that PR's branch",
                    )
                )
            elif state != "CLOSED" and not merged and _pr_lacks_id(
                other,
                wp_id,
                project_key_of_wp(wp_id, record) or resolved.get("project_key"),
                record,
            ):
                gaps.append(
                    Gap(
                        "work_package_pr_id_missing",
                        f"open PR #{other.get('number')} ({other.get('head_ref')}) names no work "
                        f"package by its full id, or lists {wp_id} where it does not count, so it "
                        "may already deliver it",
                    )
                )
    # A project has one PR (ADR 0044, amended 2026-12-31): project/<KEY> -> its tranche. A second OPEN
    # PR naming the same project — another project/<KEY> head, a wp/<KEY>-… head from before the change,
    # or any PR carrying a wp of the project — is refused duplicate_work_package_pr. The transitional
    # anchor lanes
    # (`issue/<anchor>-<slug>`) are accepted side by side until the project PR path is wired.
    keys: list[str] = []
    raw_keys = list(project_keys or [])
    if resolved.get("project_key"):
        raw_keys.append(resolved["project_key"])
    raw_keys.extend(pr_project_keys(pr, record, issues))
    for key in raw_keys:
        value = _string(key).strip()
        if value and value not in keys:
            keys.append(value)
    # Keys read from the linked issue only: they count against the project's own open pull request
    # (`project/<KEY>`), not against a sibling lane or a pull request that is already merged.
    # A T<n> beside another key is the tranche label, and a tranche roll-up is no project's lane.
    named = {_string(key).strip() for key in resolved.get("project_keys") or []} - {""}
    if any(not _is_tranche_label(key) for key in named):
        named = {key for key in named if not _is_tranche_label(key)}
    head = parse_branch(_string(pr.get("head_ref") or pr.get("head"))) or {}
    issue_keys = set() if head.get("kind") == "tranche" else named - set(keys)
    if keys or issue_keys:
        issue_index = _issue_wp_index(issues)
        current_anchor_lane = is_transitional_anchor_lane(pr, issues)
        for other in pull_requests or []:
            if not isinstance(other, dict):
                continue
            number = _int_value(other.get("number"))
            if current is not None and number == current:
                continue
            if number is not None and number in reported:
                continue
            state = _string(other.get("state")).upper()
            merged = _is_merged(other)
            if merged or state == "CLOSED":
                continue
            if any(one.get(mark) for one in (pr, other) for mark in ("urgent", "listed")):
                continue  # an urgent repair or listed work is not the project's PR (pr_route.py)
            if current_anchor_lane and is_transitional_anchor_lane(other, issues):
                continue
            other_keys = pr_project_keys(other, record, issues, issue_index)
            shared = [key for key in keys if key in other_keys]
            other_branch = parse_branch(_string(other.get("head_ref") or other.get("head"))) or {}
            if not merged and other_branch.get("kind") == "project":
                shared += [key for key in (other_branch["project_key"],) if key in issue_keys]
            if not shared:
                continue
            if number is not None:
                reported.add(number)
            gaps.append(
                Gap(
                    "duplicate_work_package_pr",
                    f"PR #{other.get('number')} "
                    f"({other.get('head_ref') or other.get('head')}) already delivers project "
                    f"{shared[0]}; a project has one PR, so put this work on its branch or finish that one first",
                )
            )
    branch = parse_branch(_string(pr.get("head_ref")))
    if branch and branch["kind"] == "legacy_issue":
        issue = _find_issue(issues, branch["issue"])
        if issue is not None and "task" in _labels(issue):
            issue_wps = _wp_ids_from_labels(_labels(issue))
            if not wp_id or not issue_wps or wp_id in issue_wps:
                gaps.append(
                    Gap(
                        "task_pr_forbidden",
                        f"issue #{branch['issue']} is a task; it may not own a PR/branch — "
                        f"commit it on the project PR for {wp_id or (issue_wps[0] if issue_wps else 'its work package')}",
                    )
                )
    return gaps


def task_gaps(
    resolved: dict[str, Any], pr: dict[str, Any], issues: Any = (), require_anchor: bool = True
) -> list[Gap]:
    """The anchor and task issues a work-package PR closes through its `Closes #N` lines."""
    gaps: list[Gap] = []
    wp_id = resolved.get("wp_id")
    if not wp_id:
        return gaps
    closed = {int(number) for number in CLOSES_RE.findall(_string(pr.get("body")))}
    anchors = [
        issue
        for issue in issues or []
        if isinstance(issue, dict)
        and "work-package" in _labels(issue)
        and wp_id in _wp_ids_from_labels(_labels(issue))
    ]
    tasks = [
        issue
        for issue in issues or []
        if isinstance(issue, dict)
        and "task" in _labels(issue)
        and wp_id in _wp_ids_from_labels(_labels(issue))
    ]
    if require_anchor and not anchors:
        gaps.append(
            Gap(
                "no_anchor_issue",
                f"no work-package anchor issue (label work-package + wp:{wp_id}) supplied for {wp_id}",
            )
        )
    for anchor in anchors:
        number = _int_value(anchor.get("number"))
        if number is not None and number not in closed:
            gaps.append(
                Gap(
                    "anchor_not_closed",
                    f"the project PR body does not close anchor issue #{number}",
                )
            )
    for task in tasks:
        number = _int_value(task.get("number"))
        if (
            number is not None
            and _string(task.get("state")).upper() != "CLOSED"
            and number not in closed
        ):
            gaps.append(
                Gap(
                    "task_not_closed",
                    f"the project PR body does not close task issue #{number}",
                )
            )
    return gaps


def _normalise_receipts(receipts: Any) -> dict[str, dict[str, str]]:
    out: dict[str, dict[str, str]] = {}
    if isinstance(receipts, dict):
        for key, value in receipts.items():
            if isinstance(value, dict):
                out[str(key)] = {
                    "result": _string(
                        value.get("result") or value.get("status") or value.get("conclusion")
                    ),
                    "sha": _string(
                        value.get("sha")
                        or value.get("head_sha")
                        or value.get("merge_sha")
                        or value.get("commit")
                    ),
                }
            else:
                out[str(key)] = {"result": _string(value), "sha": ""}
    elif isinstance(receipts, list):
        for item in receipts:
            if not isinstance(item, dict):
                continue
            verify_id = item.get("verify_id") or item.get("id") or item.get("scenario")
            if verify_id is None:
                continue
            out[str(verify_id)] = {
                "result": _string(item.get("result") or item.get("status")),
                "sha": _string(item.get("sha") or item.get("head_sha") or item.get("merge_sha")),
            }
    return out


def receipt_gaps(
    scenario_ids: list[str], receipts: Any, expected_shas: list[str] | set[str]
) -> list[Gap]:
    """Every scenario id needs a passing receipt at one of the expected SHAs."""
    gaps: list[Gap] = []
    normalised = _normalise_receipts(receipts)
    expected = {str(sha) for sha in (expected_shas or []) if sha}
    if scenario_ids and not expected:
        return [
            Gap(
                "scenario_receipt_sha_required",
                "no head or merge SHA was supplied to bind the scenario receipts; "
                "refusing an unbound receipt",
            )
        ]
    for verify_id in scenario_ids:
        receipt = normalised.get(verify_id)
        if receipt is None:
            gaps.append(
                Gap(
                    "scenario_receipt_missing",
                    f"no acceptance receipt for scenario `{verify_id}`",
                )
            )
            continue
        result = receipt["result"].strip().lower()
        if result not in PASS_RESULTS:
            gaps.append(
                Gap(
                    "scenario_receipt_failed",
                    f"the receipt for scenario `{verify_id}` records "
                    f"{receipt['result'] or 'no result'!r}, not pass",
                )
            )
            continue
        if expected and receipt["sha"] not in expected:
            gaps.append(
                Gap(
                    "scenario_receipt_sha_mismatch",
                    f"the receipt for scenario `{verify_id}` names sha "
                    f"{receipt['sha'] or 'none'}, not {', '.join(sorted(expected))}",
                )
            )
    return gaps


def _parse_utc(value: Any) -> datetime | None:
    text = _string(value).strip()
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


def _enforced(pr: dict[str, Any]) -> bool:
    if pr.get("legacy") is True:
        return False
    created = _parse_utc(pr.get("created_at") or pr.get("createdAt"))
    if created is not None and created < EFFECTIVE_SINCE_DT:
        return False
    return True


def lineage_verdict(
    record: dict[str, Any],
    pr: dict[str, Any],
    issues: Any = (),
    pull_requests: Any = (),
    branches: Any = (),
    receipts: Any = None,
    head_sha: str | None = None,
    enforce: bool | None = None,
    require_anchor: bool = True,
) -> dict[str, Any]:
    """The full work-package PR verdict: ready, legacy, or refused with named gaps."""
    record = normalize_record(record)
    pr = dict(pr) if isinstance(pr, dict) else {}
    state = sequencing_state(record)
    enforced = _enforced(pr) if enforce is None else bool(enforce)
    if not enforced:
        return {
            "schema": SCHEMA,
            "status": "legacy",
            "ready": True,
            "gaps": [],
            "gap_codes": [],
            "note": "grandfathered: created before the work-package lineage effective date",
            "work_package": None,
            "project": None,
            "tranche": None,
            "branch": parse_branch(_string(pr.get("head_ref"))),
            "scenarios": [],
            "sequencing": state,
        }
    resolved = resolve_work_package(record, pr, issues)
    gaps: list[Gap] = list(resolved["gaps"])
    wp_id = resolved.get("wp_id")
    if wp_id and resolved.get("node") and resolved.get("project"):
        gaps.extend(sequencing_gaps(record, resolved))
        gaps.extend(multiplicity_gaps(resolved, pr, issues, pull_requests, record=record))
        gaps.extend(task_gaps(resolved, pr, issues, require_anchor))
    elif resolved.get("project") is not None:
        # A project/<KEY> PR is the project's roll-up (ADR 0044): its identity
        # is the branch, not a wp:<uuid>, so sequencing and anchor-task rules do not apply.
        gaps.extend(multiplicity_gaps(resolved, pr, issues, pull_requests, record=record))
    body = _string(pr.get("body"))
    gaps.extend(bdd_gaps(body))
    specs = scenario_specs(body)
    scenario_ids = [spec["id"] for spec in specs if spec["id"]]
    if receipts is not None:
        expected = [sha for sha in (head_sha, pr.get("head_sha")) if sha]
        gaps.extend(receipt_gaps(scenario_ids, receipts, expected))
    for ref in branches or []:
        parsed = parse_branch(_string(ref))
        if parsed and parsed["kind"] == "legacy_issue":
            issue = _find_issue(issues, parsed["issue"])
            if (
                issue is not None
                and "task" in _labels(issue)
                and wp_id in _wp_ids_from_labels(_labels(issue))
            ):
                gaps.append(
                    Gap(
                        "task_branch_forbidden",
                        f"task issue #{parsed['issue']} has its own branch {ref}; commit it on "
                        "the project PR",
                    )
                )
    gaps = _dedupe(gaps)
    node = resolved.get("node") or {}
    project = resolved.get("project") or {}
    return {
        "schema": SCHEMA,
        "status": "ready" if not gaps else "refused",
        "ready": not gaps,
        "gaps": _gap_dicts(gaps),
        "gap_codes": sorted({gap.code for gap in gaps}),
        "work_package": (
            {"id": wp_id, "title": node.get("title"), "status": node.get("status")}
            if wp_id
            else None
        ),
        "project": (
            {"key": resolved.get("project_key"), "id": project.get("id")}
            if resolved.get("project")
            else None
        ),
        "tranche": resolved.get("tranche_number"),
        "branch": resolved.get("branch"),
        "scenarios": scenario_ids,
        "sequencing": state,
    }


def acceptance_gaps(
    record: dict[str, Any],
    acceptance: dict[str, Any],
    pull_requests: Any = (),
    receipts: Any = None,
) -> list[Gap]:
    """Why a `wbs.update status=accepted` record lacks its merged-PR merge-SHA receipt."""
    record = normalize_record(record)
    acc = acceptance if isinstance(acceptance, dict) else {}
    status = _string(acc.get("status") or "accepted").strip().lower()
    if status != "accepted":
        return []
    gaps: list[Gap] = []
    wp_id = acc.get("work_package_id") or acc.get("wp_id") or acc.get("id")
    nodes = _nodes_by_id(record)
    node = nodes.get(str(wp_id)) if wp_id is not None else None
    if node is None or _string(node.get("kind")).strip().lower() != "work_package":
        gaps.append(
            Gap(
                "unknown_work_package",
                f"acceptance names work package {wp_id!r}, which is not a WBS work_package node",
            )
        )
    if node is not None and _string(node.get("status")).strip().lower() == "accepted":
        gaps.append(
            Gap(
                "work_package_already_accepted",
                f"work package {wp_id} is already accepted; an accepted status may not be "
                "re-applied",
            )
        )
    # The engine knows a PR by its body and branch, not by its labels; so does this check.
    target = str(wp_id).strip().lower()
    known = {
        node_id.lower()
        for node_id, item in nodes.items()
        if _string(item.get("kind")).strip().lower() == "work_package"
    }

    def names_it(row: dict[str, Any]) -> bool:
        if target in named_work_packages(_string(row.get("body"))):
            return True
        branch = parse_branch(_string(row.get("head_ref")))
        return bool(branch and branch["kind"] == "project") and any(
            entry["id"] == target for entry in package_list(row.get("body"))[0]
        )

    def lacks_id(row: dict[str, Any]) -> bool:
        named, unclear = read_work_packages(_string(row.get("body")))
        return target in unclear or (
            _branch_fits(row, target, None) and not known.intersection(named)
        )

    if wp_id is not None:
        for candidate in pull_requests or []:
            if not isinstance(candidate, dict):
                continue
            unnamed = lacks_id(candidate)
            if not unnamed and not names_it(candidate):
                continue
            candidate_state = _string(candidate.get("state")).upper()
            candidate_merged = (
                bool(candidate.get("merged_at"))
                or candidate_state == "MERGED"
                or candidate.get("merged") is True
            )
            # Only an OPEN sibling blocks acceptance; a closed-unmerged PR is abandoned.
            # A missing state is treated as open (fail-closed).
            if candidate_merged or candidate_state == "CLOSED":
                continue
            if unnamed:
                gaps.append(
                    Gap(
                        "acceptance_open_pr_id_missing",
                        f"open PR #{candidate.get('number')} names no work package by its full "
                        f"id, or lists {wp_id} where it does not count, so it may deliver it",
                    )
                )
                continue
            gaps.append(
                Gap(
                    "acceptance_open_work_package_pr",
                    f"open PR #{candidate.get('number')} still delivers work package "
                    f"{wp_id}; close or land it before acceptance",
                )
            )
    evidence = acc.get("evidence")
    if not isinstance(evidence, dict) or not evidence:
        gaps.append(
            Gap(
                "acceptance_evidence_missing",
                "acceptance requires typed evidence {pr_number, merge_sha, scenarios} naming "
                "the merged project PR and its merge SHA",
            )
        )
        return gaps
    pr_number = evidence.get("pr_number") or evidence.get("pull_request") or evidence.get("pr")
    merge_sha = _string(
        evidence.get("merge_sha") or evidence.get("merge_commit_sha") or evidence.get("sha")
    )
    if pr_number is None:
        gaps.append(
            Gap("acceptance_pr_missing", "acceptance evidence names no merged project PR")
        )
    if not merge_sha:
        gaps.append(
            Gap("acceptance_merge_sha_missing", "acceptance evidence names no merge SHA")
        )
    pr: dict[str, Any] | None = None
    if pr_number is not None:
        wanted = _int_value(pr_number)
        if wanted is None:
            gaps.append(
                Gap("acceptance_pr_missing", f"acceptance evidence PR {pr_number!r} is not a number")
            )
        else:
            for candidate in pull_requests or []:
                if isinstance(candidate, dict) and _int_value(candidate.get("number")) == wanted:
                    pr = candidate
                    break
            if pr is None:
                gaps.append(
                    Gap(
                        "acceptance_pr_not_found",
                        f"PR #{wanted} is not in the supplied pull requests",
                    )
                )
    scenario_ids: list[str] = []
    if pr is not None:
        merged = (
            bool(pr.get("merged_at"))
            or _string(pr.get("state")).upper() == "MERGED"
            or pr.get("merged") is True
        )
        actual_merge = _string(
            pr.get("merge_commit_sha") or pr.get("merge_sha") or pr.get("merge_commit")
        )
        if not merged or not actual_merge:
            gaps.append(
                Gap(
                    "acceptance_pr_not_merged",
                    f"PR #{pr_number} is not merged with a merge commit SHA",
                )
            )
        elif merge_sha and actual_merge != merge_sha:
            gaps.append(
                Gap(
                    "acceptance_merge_sha_mismatch",
                    f"acceptance names merge SHA {merge_sha}, but PR #{pr_number} merged at "
                    f"{actual_merge}",
                )
            )
        if wp_id is not None and lacks_id(pr):
            gaps.append(
                Gap(
                    "acceptance_pr_id_missing",
                    f"PR #{pr_number} does not name {wp_id} clearly: only its branch fits, or the "
                    "id stands beside other text. It counts alone in the `Work package` row "
                    "directly under `## Programme`, or in a `## Work packages` section that "
                    "holds nothing but tables",
                )
            )
        elif wp_id is not None and not names_it(pr):
            named = ", ".join(_wp_ids_of_pr(pr)) or "none"
            gaps.append(
                Gap(
                    "acceptance_pr_wrong_wp",
                    f"PR #{pr_number} delivers work package {named}, not {wp_id}",
                )
            )
        scenario_ids = [
            spec["id"] for spec in scenario_specs(_string(pr.get("body"))) if spec["id"]
        ]
        if not scenario_ids:
            gaps.append(
                Gap(
                    "acceptance_scenarios_absent",
                    f"PR #{pr_number} carries no @verify scenarios to receipt",
                )
            )
    scenario_receipts: Any = receipts
    if scenario_receipts is None:
        scenario_receipts = evidence.get("scenarios") or evidence.get("receipts") or {}
    rule, own = acceptance_scenario_rule(record, node)
    if rule == "unreadable":
        gaps.append(
            Gap(
                "acceptance_card_unreadable",
                f"the scenarios on the card of work package {wp_id} cannot be read from this "
                "record; use one that holds the cards (work.json)",
            )
        )
    elif rule == "card" and scenario_ids:
        for verify_id in own:
            if verify_id not in scenario_ids:
                gaps.append(
                    Gap(
                        "acceptance_scenario_not_in_pr",
                        f"PR #{pr_number} does not carry scenario `{verify_id}` of work package "
                        f"{wp_id}",
                    )
                )
        for verify_id in _normalise_receipts(scenario_receipts):
            if verify_id not in own:
                gaps.append(
                    Gap(
                        "acceptance_scenario_not_own",
                        f"scenario `{verify_id}` is not on the card of work package {wp_id}",
                    )
                )
        scenario_ids = own
    if scenario_ids:
        gaps.extend(receipt_gaps(scenario_ids, scenario_receipts, [merge_sha] if merge_sha else []))
    return _dedupe(gaps)


def acceptance_scenario_rule(
    record: dict[str, Any], node: dict[str, Any] | None
) -> tuple[str, list[str]]:
    """Which scenarios an acceptance needs receipts for, and the card's own ones.

    `card`: the work package's card carries scenarios; exactly those count. `pull_request`: it
    carries none, or there is no card; every scenario of the PR counts. `unreadable`: the record
    does not say, because it lacks the card or marks its scenarios as unreadable. That never
    passes for "none".
    """
    if node is None or "card_id" not in node:
        return "unreadable", []
    if node["card_id"] is None:
        return "pull_request", []
    card = next((row for row in record["cards"] if row.get("id") == node["card_id"]), None)
    if card is None or card.get("spec_unreadable"):
        return "unreadable", []
    spec = card.get("spec")
    if spec is None:
        return "pull_request", []
    scenarios = spec.get("scenarios") if isinstance(spec, dict) else None
    if not isinstance(scenarios, list):
        return "unreadable", []
    own = [_string(row.get("verify")).strip() if isinstance(row, dict) else "" for row in scenarios]
    if not all(own):
        return "unreadable", []
    return ("card", list(dict.fromkeys(own))) if own else ("pull_request", [])


def acceptance_verdict(
    record: dict[str, Any],
    acceptance: dict[str, Any],
    pull_requests: Any = (),
    receipts: Any = None,
) -> dict[str, Any]:
    gaps = acceptance_gaps(record, acceptance, pull_requests, receipts)
    acc = acceptance if isinstance(acceptance, dict) else {}
    wp_id = acc.get("work_package_id") or acc.get("wp_id") or acc.get("id")
    record = normalize_record(record)
    node = _nodes_by_id(record).get(str(wp_id))
    return {
        "schema": ACCEPTANCE_SCHEMA,
        "ready": not gaps,
        "scenario_rule": acceptance_scenario_rule(record, node)[0],
        "gaps": _gap_dicts(gaps),
        "gap_codes": sorted({gap.code for gap in gaps}),
    }


def _work_package_blocked(record: dict[str, Any], wp_id: str) -> bool:
    """Whether a `needs` prerequisite work package is not accepted (or absent)."""
    edges = wp_needs_edges(record)
    nodes = _nodes_by_id(record)
    return any(
        _string((nodes.get(prerequisite) or {}).get("status")).strip().lower() != "accepted"
        for prerequisite in edges.get(str(wp_id), [])
    )


def _board_state(
    node: dict[str, Any],
    pr: dict[str, Any] | None,
    merged: bool,
    blocked: bool = False,
) -> str:
    """Board state: Ready | In delivery | Accepted | Blocked (+ Cancelled).

    A merged PR whose WBS row is still unaccepted leaves the acceptance gate outstanding, so
    the board reports Blocked until `wbs.update status=accepted` records the receipt; an
    unaccepted `needs` prerequisite also reports Blocked.
    """
    status = _string(node.get("status")).strip().lower()
    if status == "accepted":
        return "Accepted"
    if status == "cancelled":
        return "Cancelled"
    if blocked:
        return "Blocked"
    if pr is None:
        return "Ready"
    if merged:
        return "Blocked"
    return "In delivery"


def _project_board_name(key: str, name: Any) -> str:
    """The board title `<project key> — <project name>` without repeating the key.

    Some project names already carry the key prefix (for example `ARCH-BIZ — Phase B …`); the
    convention names the board `<key> — <name>`, so a name that already starts with the key
    (case-insensitively, followed by a separator) keeps the key once.
    """
    clean = _string(name).strip()
    if not clean:
        return key
    for separator in (" — ", " - ", ": "):
        prefix = f"{key}{separator}"
        if clean[: len(prefix)].lower() == prefix.lower():
            clean = clean[len(prefix) :].strip()
            break
    return f"{key} — {clean}".strip() if clean else key


def _board_status(state: str, merged: bool) -> str:
    """The native GitHub Projects `Status` lane derived from the lineage `State`.

    One derivation, no second source: Ready -> Ready (ready to start); In delivery ->
    In Progress (an open delivery PR); Blocked with a merged delivery PR (delivered, WBS row
    not yet accepted) -> QA; Accepted -> Done; Blocked by an unaccepted prerequisite and
    Cancelled -> Todo. `State` keeps its vocabulary so existing consumers do not change.
    """
    if state == "Accepted":
        return "Done"
    if state == "Ready":
        return "Ready"
    if state == "In delivery":
        return "In Progress"
    if state == "Blocked" and merged:
        return "QA"
    return "Todo"


def project_board(
    record: dict[str, Any], project_key: str, issues: Any = (), pull_requests: Any = ()
) -> dict[str, Any]:
    """Project one conveyor project to its GitHub Project board (items, fields, scenario counts).

    Scenario counts follow the WBS node's declared `scenarios` list when the node declares one:
    the total is that list's length and only evidence for those ids counts (a delivery PR that
    also carries another unit's scenarios cannot inflate the work package's evidence). When the
    node declares no scenario list the PR's own Gherkin `@verify` ids are the scenario set.
    """
    record = normalize_record(record)
    projects = _projects_by_id(record)
    project = next(
        (
            row
            for row in projects.values()
            if str(row.get("key")) == str(project_key) or str(row.get("id")) == str(project_key)
        ),
        None,
    )
    if project is None:
        raise ValueError(f"unknown project {project_key!r}")
    key = _string(project.get("key") or project_key)
    tranche = project_tranche_number(record, project)
    node_list = sorted(
        (
            node
            for node in record["wbs_nodes"]
            if _string(node.get("kind")).strip().lower() == "work_package"
            and str(node.get("project_id")) == str(project.get("id"))
        ),
        key=lambda node: str(node.get("id")),
    )
    wp_ids = {str(node.get("id")) for node in node_list}

    def issue_wp(issue: dict[str, Any]) -> str | None:
        for candidate in _wp_ids_from_labels(_labels(issue)):
            if candidate in wp_ids:
                return candidate
        return None

    def issue_is_project(issue: dict[str, Any]) -> bool:
        labels = _labels(issue)
        if key in labels or f"{PROJECT_LABEL_PREFIX}{key}" in labels:
            return True
        return issue_wp(issue) is not None

    project_issues = [
        issue for issue in issues or [] if isinstance(issue, dict) and issue_is_project(issue)
    ]
    best_pr: dict[str, dict[str, Any]] = {}
    issue_wp_index = _issue_wp_index(issues)

    def rank(pr: dict[str, Any]) -> tuple[int, int]:
        merged = (
            bool(pr.get("merged_at"))
            or _string(pr.get("state")).upper() == "MERGED"
            or pr.get("merged") is True
        )
        return (1 if merged else 0, _int_value(pr.get("number")) or 0)

    for pr in pull_requests or []:
        if not isinstance(pr, dict):
            continue
        # A PR names its work package(s) through its `wp:` labels, its Programme `Work package`
        # row and — through the issue index — its closing anchor. One PR may
        # name more than one work package (the owner's one-PR direction for a whole project):
        # every work package it names takes it as its delivery PR, so the board never shows a
        # delivered work package as having no PR. A PR that names none is shown on the one work
        # package of this project its branch wp8 fits; when several share that wp8, on none.
        delivered = [wp_id for wp_id in wp_ids if _pr_matches_wp(pr, wp_id, issue_wp_index)]
        branch = parse_branch(_string(pr.get("head_ref") or pr.get("head")))
        if (
            branch
            and branch.get("project_key") == key
            and not _wp_ids_of_pr(pr, issue_wp_index)
        ):
            fitting = [wp_id for wp_id in wp_ids if _pr_lacks_id(pr, wp_id, key)]
            delivered = fitting if len(fitting) == 1 else []
        for wp_id in sorted(delivered):
            current = best_pr.get(wp_id)
            if current is None or rank(pr) > rank(current):
                best_pr[wp_id] = pr

    items: list[dict[str, Any]] = []
    for node in node_list:
        wp_id = str(node.get("id"))
        pr = best_pr.get(wp_id)
        pr_body = _string((pr or {}).get("body"))
        node_scenario_ids = [
            str(scenario).strip() for scenario in node.get("scenarios") or [] if str(scenario).strip()
        ]
        specs = scenario_specs(pr_body) if pr else []
        pr_scenario_ids = [spec["id"] for spec in specs if spec["id"]]
        # A WBS node that declares its scenario list fixes both the total and the ids evidence
        # is counted over; a PR body carrying extra scenarios (another unit's folded ids) must
        # not inflate the work package's count. Without a declared list, the PR's ids are used.
        scenario_ids = node_scenario_ids or pr_scenario_ids
        evidenced_ids: list[str] = []
        if pr and scenario_ids:
            table = dod_table(pr_body)
            if table is not None:
                _header, rows = table
                for verify_id in scenario_ids:
                    if any(
                        row["evidenced"]
                        and any(contract._cell_names(cell, verify_id) for cell in row["cells"][:1])
                        for row in rows
                    ):
                        evidenced_ids.append(verify_id)
        evidenced = len(evidenced_ids)
        merged = bool(
            pr
            and (
                pr.get("merged_at")
                or _string(pr.get("state")).upper() == "MERGED"
                or pr.get("merged") is True
            )
        )
        merge_sha = (
            _string(pr.get("merge_commit_sha") or pr.get("merge_sha")) if merged and pr else ""
        )
        anchors = [
            issue
            for issue in project_issues
            if "work-package" in _labels(issue)
            and wp_id in _wp_ids_from_labels(_labels(issue))
        ]
        anchor = anchors[0] if anchors else None
        anchor_number = _int_value(anchor.get("number")) if anchor else None
        tasks = sorted(
            (
                issue
                for issue in project_issues
                if "task" in _labels(issue) and wp_id in _wp_ids_from_labels(_labels(issue))
            ),
            key=lambda issue: _int_value(issue.get("number")) or 0,
        )
        state = _board_state(
            node, pr, merged, blocked=_work_package_blocked(record, wp_id)
        )
        fields = {
            "Project": key,
            "Tranche": tranche,
            "Work package": wp_id,
            "State": state,
            "Status": _board_status(state, merged),
            "Delivery PR": _int_value((pr or {}).get("number")),
            "Merge SHA": merge_sha or None,
            "Scenarios": f"{evidenced}/{len(scenario_ids)}",
            "Tasks": len(tasks),
        }
        items.append(
            {
                "kind": "work_package",
                "id": wp_id,
                "title": _string(node.get("title")),
                "state": _string(node.get("status") or "open"),
                "fields": fields,
                "delivery": {
                    "pr_number": _int_value((pr or {}).get("number")),
                    "state": (pr or {}).get("state"),
                    "merged": merged,
                    "merge_sha": merge_sha or None,
                    "head_ref": (pr or {}).get("head_ref"),
                },
                "anchor_issue": anchor_number,
                "tasks": [
                    {
                        "number": _int_value(task.get("number")),
                        "title": _string(task.get("title")),
                        "state": task.get("state"),
                        "parent": anchor_number,
                        "wp_id": wp_id,
                    }
                    for task in tasks
                ],
                "scenarios": {
                    "total": len(scenario_ids),
                    "evidenced": evidenced,
                    "ids": scenario_ids,
                    "evidenced_ids": evidenced_ids,
                },
            }
        )
    return {
        "schema": BOARD_SCHEMA,
        "name": _project_board_name(key, project.get("name")),
        "project_key": key,
        "project_id": project.get("id"),
        "tranche": tranche,
        "state": _string(project.get("status")),
        "fields": list(BOARD_FIELDS),
        "items": items,
        "counts": {
            "work_packages": len(items),
            "delivery_prs": sum(1 for item in items if item["delivery"]["pr_number"] is not None),
            "tasks": sum(len(item["tasks"]) for item in items),
            "issues": len(project_issues),
        },
    }


def _read_json(path: str | Path) -> Any:
    return json.loads(Path(path).read_text(encoding="utf-8"))


def _read_list(path: str | Path) -> list:
    text = Path(path).read_text(encoding="utf-8")
    try:
        data = json.loads(text)
        if isinstance(data, list):
            return data
    except json.JSONDecodeError:
        pass
    return [line.strip() for line in text.splitlines() if line.strip()]


def _print(payload: Any, as_json: bool) -> None:
    if as_json:
        print(json.dumps(payload, indent=2, sort_keys=True))
        return
    if isinstance(payload, dict) and "gaps" in payload:
        print(f"{payload.get('status', 'verdict')}: {len(payload['gaps'])} gap(s)")
        for gap in payload["gaps"]:
            print(f"  {gap['code']}: {gap['message']}")
        return
    print(json.dumps(payload, indent=2, sort_keys=True))


def _self_test() -> int:
    """A minimal in-module smoke check; the full matrix is work_package_lineage.sh."""
    wp_id = "01a20255-b2e2-70b9-89e9-e0ad09906d65"
    record = normalize_record(
        {
            "tranches": [{"id": "t2", "number": 2, "state": "authorised"}],
            "projects": [{"id": "p1", "key": "T1", "status": "active", "meta": {"tranche": 2}}],
            "wbs_nodes": [
                {
                    "id": wp_id,
                    "project_id": "p1",
                    "kind": "work_package",
                    "title": "smoke",
                    "status": "open",
                }
            ],
            "project_baselines": [
                {
                    "id": "b1",
                    "project_id": "p1",
                    "kind": "scope",
                    "approved_by": "approver",
                    "taken_by": "taker",
                    "taken_at": "2026-12-21T00:00:00+00:00",
                    "snapshot": {"frozen": True, "wbs": [{"id": wp_id}]},
                }
            ],
            "wbs_dependencies": [],
        }
    )
    body = f"""## Programme

| Field | Value |
|---|---|
| Project | T1 |
| Tranche | 2 |
| Work package | `wp:{wp_id}` |

## User story
As a reviewer, I want the lineage rules, so that work stays observable.

## Acceptance criteria
```gherkin
@verify=SMOKE.1
Scenario: smoke
  Given a work package
  When the contract runs
  Then it is ready
```
Verify: `bash scripts/ci/tests/work_package_lineage.sh SMOKE.1`

## Definition of ready
| Criterion | Evidence |
|---|---|
| Independent | no blocked-by; one fixture |
| Negotiable | outcome fixed |
| Valuable | removes the lineage gap |
| Estimable | baseline named |
| Small | one work package |
| Testable | SMOKE.1 runs the harness |

## Definition of done
| Scenario | Command / test | Result | SHA | Verify |
|---|---|---|---|---|
| `@verify=SMOKE.1` | `bash scripts/ci/tests/work_package_lineage.sh SMOKE.1` | pass | `abc1234` | `bash scripts/ci/tests/work_package_lineage.sh SMOKE.1` |
"""
    issues = [
        {"number": 1, "labels": ["work-package", f"wp:{wp_id}"], "state": "OPEN", "body": ""},
    ]
    pr = {
        "number": 10,
        "head_ref": f"wp/T1-{wp_id[:8]}-smoke",
        "body": body.replace("Scenario: smoke", "Scenario: smoke\n\nCloses #1"),
        "labels": ["wp:" + wp_id],
        "created_at": "2026-12-27",
        "head_sha": "abc1234",
    }
    verdict = lineage_verdict(record, pr, issues=issues, head_sha="abc1234")
    if not verdict["ready"]:
        for gap in verdict["gaps"]:
            print(f"FAIL: self-test expected ready, got {gap['code']}: {gap['message']}")
        return 1
    pr_bad = dict(pr, head_ref="wp/T1-deadbeef-smoke")
    if lineage_verdict(record, pr_bad, issues=issues)["ready"]:
        print("FAIL: self-test expected a mismatched branch to be refused")
        return 1
    print("work_package_lineage: self-test passed")
    return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__.splitlines()[0], formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--record", metavar="PATH", help="snapshot directory or record JSON")
    parser.add_argument("--pr", metavar="PATH", help="work-package PR JSON")
    parser.add_argument("--issues", metavar="PATH", help="issues JSON array")
    parser.add_argument("--prs", metavar="PATH", help="pull requests JSON array")
    parser.add_argument("--branches", metavar="PATH", help="branches JSON array or one per line")
    parser.add_argument("--receipts", metavar="PATH", help="scenario receipts JSON")
    parser.add_argument("--head-sha", metavar="SHA", help="the PR head SHA")
    parser.add_argument("--legacy", action="store_true", help="force the legacy grandfather path")
    parser.add_argument("--no-enforce", action="store_true", help="alias for --legacy")
    parser.add_argument("--no-anchor", action="store_true", help="do not require an anchor issue")
    parser.add_argument("--acceptance", metavar="PATH", help="acceptance record JSON")
    parser.add_argument("--board", metavar="PROJECT_KEY", help="project the GitHub Project board")
    parser.add_argument("--json", action="store_true", help="machine-readable JSON output")
    parser.add_argument("--self-test", action="store_true", help="run the minimal self-test")
    args = parser.parse_args(argv)
    if args.self_test:
        return _self_test()
    if not args.record:
        parser.print_usage(sys.stderr)
        print("work_package_lineage: --record is required", file=sys.stderr)
        return 2
    try:
        record = load_record_source(args.record)
        issues = _read_json(args.issues) if args.issues else []
        pull_requests = _read_json(args.prs) if args.prs else []
        branches = _read_list(args.branches) if args.branches else []
        receipts = _read_json(args.receipts) if args.receipts else None
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"work_package_lineage: {error}", file=sys.stderr)
        return 2
    if args.board:
        try:
            board = project_board(record, args.board, issues, pull_requests)
        except ValueError as error:
            print(f"work_package_lineage: {error}", file=sys.stderr)
            return 2
        _print(board, args.json)
        return 0
    if args.acceptance:
        try:
            acceptance = _read_json(args.acceptance)
        except (OSError, json.JSONDecodeError) as error:
            print(f"work_package_lineage: {error}", file=sys.stderr)
            return 2
        payload = acceptance_verdict(record, acceptance, pull_requests, receipts)
        _print(payload, args.json)
        return 0 if payload["ready"] else 1
    if not args.pr:
        parser.print_usage(sys.stderr)
        print("work_package_lineage: --pr or --board or --acceptance is required", file=sys.stderr)
        return 2
    try:
        pr = _read_json(args.pr)
    except (OSError, json.JSONDecodeError) as error:
        print(f"work_package_lineage: {error}", file=sys.stderr)
        return 2
    enforce = False if (args.legacy or args.no_enforce) else None
    payload = lineage_verdict(
        record,
        pr,
        issues=issues,
        pull_requests=pull_requests,
        branches=branches,
        receipts=receipts,
        head_sha=args.head_sha,
        enforce=enforce,
        require_anchor=not args.no_anchor,
    )
    _print(payload, args.json)
    return 0 if payload["ready"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
