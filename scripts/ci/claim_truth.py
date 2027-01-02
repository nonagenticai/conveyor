#!/usr/bin/env python3
"""claim_truth.py — the pure rule for a truthful project claim.

A project claim is `PROVEN` / `built` only when ALL of the following hold:

1. **acceptance receipt green** — the project's `project-acceptance/v1` receipt
   (`docs/evidence/rework/<KEY>.json`, written by `scripts/verify-project.py`) passes the
   ledger's receipt rule. The rule lives here as `receipt_problem`, so `verify-claims.py`'s
   `project_receipt_problem` is a thin delegate and both scripts share one implementation.
2. **acceptance manifest declares no open acceptance** — `acceptance/programme/<KEY>.toml`
   carries a structured `[project].acceptance_open` declaration:
     * `acceptance_open = true`            -> open;
     * `acceptance_open = [<item>, ...]`   -> open when the list is non-empty; the items are
       the recorded open acceptance items;
     * `acceptance_open = false` / `[]` / a none-statement string -> no open acceptance.
   When the structured field is absent, legacy manifest gate text that records open acceptance
   items (for example `remains open on four recorded items` or `does not claim the acceptance
   met`) is treated as open, naming the recorded clause.
3. **published closure review lists no open items** — the project's most recently published
   `closure-review` output (indexed by `docs/design/docs/outputs.js`) carries an `Open items`
   section whose body is empty or exactly `None.`, `None recorded` or `no open items`
   (case-insensitive, optional trailing period). Any other non-empty item list is open. A draft
   review (`status: draft` / draft provenance) or a review whose `Decision` is pending is not a
   closure. Section extraction is imported from `scripts/closure-open-items.py`, never copied.
4. **closure gate decided by a distinct approver** — the project has an approved `closure`
   gate whose latest approved row carries an `approve` decision by an approver other than the
   gate's requester (or taker), targeting this project when the gate records a target.
5. **behavioural receipt at the snapshot commit** (2026-12-25 remediation U3.3) — the receipt
   carries at least one behavioural check: a manifest-declared command receipt whose command
   resolves to an existing in-repo target and runs real tests (not `true`, shell-masked,
   vacuous-selected, self-test, record-read or static mapping gate), a scenario run keyed by
   `@verify` id with `scenario_keys`, a hashed live-probe receipt carrying its commit and
   URL/action, a manifest-declared `scope_coverage` snapshot check that passed, or CI at the
   snapshot `git_sha`; snapshot/file-shape checks alone prove only the record's shape. A receipt is fresh only at the installed snapshot `git_sha`; an older
   receipt is stale, not green. The project tie (manifest `gate_checks` id / command naming
   the project key or a declared scenario) is lexical: semantic relevance of a declared
   harness remains self-reported.
6. **scenario runs** — every scenario declared by the project's work package specs has a
   succeeded run in the snapshot's `work.json` whose `scenario_keys` carry its `@verify` id (or
   scenario key).

A manifest `[[check]]` with `check = "project"` and `status = "closed"` proves the row status
only: it is never a substitute for conditions 2–4. A closed row whose `meta.measured_status`
is `planned` or `proposed` is a status contradiction and is refused as well.

Pure rules plus small stdlib readers; no network, no mutation. stdlib only.
"""

from __future__ import annotations

import datetime as dt
import hashlib
import importlib.util
import json
import pathlib
import re
import shlex
import tomllib
from typing import Any, Callable, NamedTuple


# --------------------------------------------------------------------------- closure-open-items


def _load_closure_open_items():
    """Import `scripts/closure-open-items.py` by path (the file name carries a hyphen)."""
    path = pathlib.Path(__file__).resolve().parents[1] / "closure-open-items.py"
    spec = importlib.util.spec_from_file_location("closure_open_items_claim_truth", path)
    if spec is None or spec.loader is None:  # pragma: no cover - defensive
        raise RuntimeError(f"cannot import {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


_CLOSURE = _load_closure_open_items()

NONE_STATEMENT_RE = re.compile(r"^(?:none(?:\s+recorded)?|no open items)\.?$", re.IGNORECASE)


# --------------------------------------------------------------------------- manifest rules


# Legacy gate text that records open acceptance items when no structured field exists. Only
# statements of an open acceptance match: "does not close" (a standing row) is not one.
LEGACY_OPEN_PATTERNS = (
    re.compile(r"[^.\n]*\bremains?\s+open\b[^.\n]*\.?", re.IGNORECASE),
    re.compile(
        r"[^.\n]*\bacceptance\b[^.\n]{0,90}\b(?:remains?|is|stays?)\s+open\b[^.\n]*\.?",
        re.IGNORECASE,
    ),
    re.compile(r"[^.\n]*\bopen\s+on\s+[^.\n]*\brecorded\s+items?\b[^.\n]*\.?", re.IGNORECASE),
    re.compile(
        r"[^.\n]*\bdoes\s+not\s+claim\s+(?:the\s+)?acceptance\s+met\b[^.\n]*\.?",
        re.IGNORECASE,
    ),
    re.compile(
        r"[^.\n]*\bacceptance\s+(?:is\s+|remains?\s+)?(?:not\s+met|open)\b[^.\n]*\.?",
        re.IGNORECASE,
    ),
    re.compile(r"[^.\n]*\bopen\s+acceptance\b[^.\n]*\.?", re.IGNORECASE),
)


def _normalise_item(value: Any) -> str:
    if isinstance(value, str):
        return value.strip()
    if isinstance(value, dict):
        for field in ("item", "text", "reason", "description"):
            if isinstance(value.get(field), str) and value[field].strip():
                return value[field].strip()
        return json.dumps(value, sort_keys=True)
    return str(value).strip()


def _structured_open(value: Any) -> list[str]:
    """Interpret the structured `[project].acceptance_open` value."""
    if value is None:
        return []
    if isinstance(value, bool):
        return ["the acceptance manifest declares acceptance_open = true"] if value else []
    if isinstance(value, (int, float)):
        return [f"the acceptance manifest declares acceptance_open = {value}"] if value else []
    if isinstance(value, str):
        text = value.strip()
        if not text or NONE_STATEMENT_RE.match(_plain(text)):
            return []
        if text.lower() in ("false", "no", "closed"):
            return []
        return [text]
    if isinstance(value, (list, tuple)):
        items = [_normalise_item(item) for item in value]
        return [item for item in items if item]
    if isinstance(value, dict):
        items: list[str] = []
        for item in value.values():
            if isinstance(item, (list, tuple)):
                items.extend(_normalise_item(entry) for entry in item)
            else:
                items.append(_normalise_item(item))
        return [item for item in items if item]
    return [_normalise_item(value)]


def legacy_open_acceptance(gate_text: str) -> list[str]:
    """Open-acceptance statements in legacy manifest gate text, deduplicated in order."""
    if not gate_text:
        return []
    items: list[str] = []
    for pattern in LEGACY_OPEN_PATTERNS:
        for match in pattern.finditer(gate_text):
            snippet = re.sub(r"\s+", " ", match.group(0)).strip(" .;")
            if snippet and snippet not in items:
                items.append(snippet)
    return items


def manifest_open_acceptance(manifest: dict | None) -> list[str]:
    """The open acceptance items the manifest declares, or [] when it declares none.

    A structured `[project].acceptance_open` field is authoritative when present (and not
    null); when absent, legacy gate text recording open acceptance is read.
    """
    declared = (manifest or {}).get("project") or {}
    if "acceptance_open" in declared and declared.get("acceptance_open") is not None:
        return _structured_open(declared.get("acceptance_open"))
    return legacy_open_acceptance(str(declared.get("gate") or ""))


def manifest_status_pin(manifest: dict | None) -> str | None:
    """The status pinned by the manifest's `check = "project"` row, if any."""
    for check in (manifest or {}).get("check", []) or []:
        if str((check or {}).get("check") or "") == "project":
            status = (check or {}).get("status")
            if status:
                return str(status)
    return None


# --------------------------------------------------------------------------- closure review


def _plain(text: str) -> str:
    cleaned = _CLOSURE.normalise(text)
    cleaned = re.sub(r"[*_`]+", "", cleaned)
    return re.sub(r"\s+", " ", cleaned).strip()


_EMPTY_OPEN_ITEMS_ITEM = "the 'Open items' section is empty"


def _is_none_text(text: str) -> bool:
    cleaned = _plain(text)
    return bool(cleaned) and bool(NONE_STATEMENT_RE.match(cleaned))


def _markdown_section(source: str, heading: str) -> str | None:
    match = re.search(
        r"(?im)^##\s+" + re.escape(heading) + r"\s*$",
        source,
    )
    if not match:
        return None
    rest = source[match.end() :]
    following = re.search(r"(?m)^##\s+", rest)
    return rest[: following.start()] if following else rest


_RESOLVED_WORDS = ("discharged", "resolved", "closed", "done", "complete", "completed")
_UNSETTLED_WORDS = {
    "not", "never", "open", "pending", "still", "unresolved", "undischarged",
    "partly", "partially", "remains", "remaining", "reopened",
}
_NOT_PROOF = {"-", "—", "–", "n/a", "na", "none", "null", "tbd", "todo", "pending"}


def _words(text: str) -> list[str]:
    return [word.lower() for word in re.findall(r"[A-Za-z0-9]+", text)]


def _open_items_heading(heading: str) -> str | None:
    """`plain`, `discharge` or None for a level-two heading.

    A heading that begins `Open items`, with or without a number before it, opens a section,
    whatever it adds. One that also names a
    discharge record (`Open items of the 2026-12-21 review — discharged`) lists earlier items;
    `unresolved`, `not resolved` or `to be resolved` does not name one.
    """
    words = _words(heading)
    while words and re.fullmatch(r"[0-9].*|[a-z]|[ivx]+", words[0]):
        words.pop(0)
    if words[:2] != ["open", "items"]:
        return None
    rest = words[2:]
    if {"discharged", "resolved"} & set(rest) and not ({"be"} | _UNSETTLED_WORDS) & set(rest):
        return "discharge"
    return "plain"


def _is_list_item(line: str) -> bool:
    return bool(re.match(r"(?:[-*+]|\d+[.)])\s", line))


def _is_table_line(line: str) -> bool:
    """A line that starts with a pipe, or no heading or list item with one outside a code span."""
    return line.startswith("|") or (
        not re.match(r"#{1,6}\s", line)
        and not _is_list_item(line)
        and any("|" in part for part in line.split("`")[::2])
    )


def _is_block_line(line: str) -> bool:
    """A heading, table row, comment, quotation, code fence or rule: it neither continues a text
    nor is continued by one."""
    return bool(
        re.match(r"#{1,6}\s|<!--|>|```|~~~", line)
        or re.fullmatch(r"[-*_=]{3,}", line)
        or _is_table_line(line)
    )


def _logical_lines(lines: list[str]) -> list[str]:
    """The trimmed lines with each wrapped text joined into one and blank lines dropped."""
    joined: list[str] = []
    open_text = False
    for line in lines:
        if not line:
            open_text = False
            continue
        text = not _is_block_line(line)
        if open_text and text and not _is_list_item(line):
            joined[-1] += " " + line
        else:
            joined.append(line)
        open_text = text
    return joined


def _is_proof(cell: str) -> bool:
    text = cell.strip()
    return text.lower() not in _NOT_PROOF and bool(re.search(r"[A-Za-z0-9]", text))


def _status_is_resolved(cell: str) -> bool:
    words = _words(cell)
    return bool(words) and words[0] in _RESOLVED_WORDS and not _UNSETTLED_WORDS & set(words)


def _states_a_proved_outcome(line: str) -> bool:
    """Whether a listed entry ends in a settled outcome with its evidence (code span, URL, #n)."""
    for match in re.finditer(r"(?<![A-Za-z0-9])(?:" + "|".join(_RESOLVED_WORDS) + r")\b", line, re.I):
        tail = line[match.start() :]
        spoken = set(_words(" ".join(tail.split("`")[::2])))
        proof = re.search(r"`[^`]*[A-Za-z0-9][^`]*`|https?://\S+|#\d+", tail)
        if proof and not _UNSETTLED_WORDS & spoken:
            return True
    return False


def _discharge_entries(lines: list[str]) -> list[str]:
    """The list lines of a discharge record, the prose under an unsettled subheading unless it
    states that none remains, and each unsettled subheading with nothing under it."""
    entries: list[str] = []
    unsettled: int | None = None
    levels = [len(m.group(1)) if (m := re.match(r"(#{1,6})\s", line)) else 0 for line in lines]
    for at, (line, level) in enumerate(zip(lines, levels)):
        if level:
            words = set(_words(line))
            if {"discharged", "resolved"} & words and not (
                ({"be"} | _UNSETTLED_WORDS) - {"open"}
            ) & words:
                unsettled = None
            elif unsettled is None or level <= unsettled:
                unsettled = level if _UNSETTLED_WORDS & words else None
            nothing_under = at + 1 == len(lines) or 0 < levels[at + 1] <= level
            if unsettled is not None and nothing_under:
                entries.append(line)
        elif _is_list_item(line) or (
            unsettled is not None and not _is_table_line(line) and not _is_none_text(line)
        ):
            entries.append(line)
    return entries


def _discharge_unresolved(lines: list[str]) -> list[str]:
    """The entries of a discharge record that it does not prove discharged. Prose is an entry only
    under an unsettled subheading; a record with no entry at all is read line by line."""
    open_entries: list[str] = []
    rows = 0
    columns: tuple[int, int, int] | None = None
    prose: list[str] = []
    for line in lines:
        if not _is_table_line(line):
            columns = None
            prose.append(line)
            continue
        cells = [cell.strip() for cell in line.strip("|").split("|")]
        if all(re.fullmatch(r"[-: ]+", cell) for cell in cells):
            continue
        if columns is None:
            names = [cell.lower() for cell in cells]

            def find(*wanted: str) -> int:
                return next((i for i, n in enumerate(names) if any(w in n for w in wanted)), -1)

            item, status = find("item"), find("status", "state")
            proof = find("evidence", "proof")
            if item >= 0 and status >= 0:
                columns = (item, status, proof if proof >= 0 else find("carrier"))
            continue
        item, status, proof = columns
        if item >= len(cells) or not cells[item]:
            continue
        rows += 1
        resolved = status < len(cells) and _status_is_resolved(cells[status])
        if not (resolved and 0 <= proof < len(cells) and _is_proof(cells[proof])):
            open_entries.append(_plain(cells[item]) or cells[item])
    listed = any(_is_list_item(line) for line in prose)
    entries = _discharge_entries(lines) if rows or listed else prose
    if not rows and not entries:
        return [_EMPTY_OPEN_ITEMS_ITEM]
    open_entries.extend(
        _plain(line) or line for line in entries if not _states_a_proved_outcome(line)
    )
    return open_entries


def _markdown_open_items_sections(source: str) -> list[tuple[str, list[str]]]:
    """Every level-two open-items section as (kind, its texts), in document order. A text wrapped
    over several lines is one.

    A section ends at the next level-one or level-two heading; a level-three subheading inside it
    is content.
    """
    sections: list[tuple[str, list[str]]] = []
    current: list[str] | None = None
    for line in source.splitlines():
        trimmed = line.strip()
        heading = re.match(r"(#{1,2})\s+(.*)", trimmed)
        if heading:
            kind = _open_items_heading(heading.group(2)) if heading.group(1) == "##" else None
            current = [] if kind else None
            if kind and current is not None:
                sections.append((kind, current))
        elif current is not None:
            current.append(trimmed)
    return [(kind, _logical_lines(lines)) for kind, lines in sections]


def markdown_open_items_state(source: str) -> tuple[list[str], list[str]] | None:
    """(open items, statements that none remains) of a markdown review; None with no section."""
    sections = _markdown_open_items_sections(source)
    if not sections:
        return None
    items: list[str] = []
    statements: list[str] = []
    for kind, lines in sections:
        if not lines:
            items.append(_EMPTY_OPEN_ITEMS_ITEM)
        elif len(lines) == 1 and _is_none_text(lines[0]):
            statements.append(lines[0])
        elif kind == "discharge":
            items.extend(_discharge_unresolved(lines))
        else:
            items.extend(_plain(line) or line for line in lines)
    return items, statements


def _html_open_items_sections(source: str) -> list[tuple[str, str]]:
    """Every `<h2>` open-items section of a page as (kind, body), in document order."""
    sections = []
    for match in re.finditer(
        r"<h2[^>]*>(.*?)</h2>(.*?)(?=<h2|</main>|</body>|\Z)", source, re.IGNORECASE | re.S
    ):
        kind = _open_items_heading(_CLOSURE.normalise(match.group(1)))
        if kind:
            sections.append((kind, match.group(2)))
    return sections


def _html_lines(body: str) -> list[str]:
    """A page section's subheadings, table rows, list items and paragraphs as markdown lines."""
    lines = []
    for match in re.finditer(
        r"<(tr|li|p|h[3-6])\b[^>]*>(.*?)</\1>", body, re.IGNORECASE | re.S
    ):
        tag, inner = match.group(1).lower(), match.group(2)
        if tag == "tr":
            cells = re.findall(r"<t[hd]\b[^>]*>(.*?)</t[hd]>", inner, re.IGNORECASE | re.S)
            lines.append("| " + " | ".join(_CLOSURE.normalise(cell) for cell in cells) + " |")
        else:
            text = _CLOSURE.normalise(inner)
            if text and tag.startswith("h"):
                lines.append("#" * int(tag[1]) + " " + text)
            elif text:
                lines.append(f"- {text}" if tag == "li" else text)
    return lines


def _section(source: str, heading: str) -> str | None:
    body = _CLOSURE.extract_section(source, heading)
    if body is not None:
        return body
    return _markdown_section(source, heading)


def closure_review_open_items(source: str | None) -> list[str] | None:
    """The `Open items` items of a closure review page, or None when no section is present.

    Strict parser (Part 3 ruling 2026-12-31): an explicit no-open-items statement (`None.`,
    `None recorded`, `no open items`) is zero items; an empty section is not a statement of
    none and is reported as one open item; every level-two section whose heading begins
    `Open items` is read; inside a markdown section every non-empty line is content, including an
    HTML comment line; a discharge record adds only the entries it does not prove discharged.
    """
    if source is None:
        return None
    html_sections = _html_open_items_sections(source)
    if html_sections:
        items: list[str] = []
        for kind, section in html_sections:
            if _CLOSURE.is_none_section(section):
                continue
            if kind == "discharge":
                items.extend(_discharge_unresolved(_html_lines(section)))
                continue
            parsed = _CLOSURE.extract_items(section)
            if parsed:
                items.extend(parsed)
            elif not _plain(section):
                items.append(_EMPTY_OPEN_ITEMS_ITEM)
            # else: a prefix-style explicit statement ("None owned by T3. ...") dropped by
            # extract_items contributes no item.
        return items
    state = markdown_open_items_state(source)
    return None if state is None else state[0]


def _decision_pending(source: str) -> bool:
    decision = _section(source, "Decision")
    if decision is None:
        return False
    text = _plain(decision)
    lowered = text.lower()
    if re.match(r"^(?:pending\b|decision\s+pending\b)", text, re.IGNORECASE):
        return True
    if "no approval is recorded here" in lowered:
        return True
    if re.search(r"\bdecision is pending\b", lowered):
        return True
    return False


def _review_is_draft(source: str) -> bool:
    if re.search(r"\bstatus\s*:\s*draft\b", source, re.IGNORECASE):
        return True
    if re.search(r'data-provenance-status\s*=\s*["\']draft["\']', source, re.IGNORECASE):
        return True
    return False


def closure_review_problem(reviews: list[dict] | None) -> str | None:
    """Why the project's published closure review does not attest closure, or None.

    Each review record is a dict with `published` (bool), `published_at`, `status`, `html`
    (page source or None) and optional `title`/`id`. The most recently published review is
    the project's published closure review.
    """
    if not reviews:
        return "no published closure review for the project"
    published = [review for review in reviews if review.get("published")]
    if not published:
        return "the project has no published closure review (a closure review exists but is not published)"
    latest = max(
        published,
        key=lambda review: (
            str(review.get("published_at") or ""),
            str(review.get("id") or ""),
        ),
    )
    status = str(latest.get("status") or "").strip().lower()
    if status == "draft":
        return "the published closure review is a draft (status: draft)"
    source = latest.get("html")
    if source is None:
        return "the published closure review page is missing"
    if _review_is_draft(source):
        return "the published closure review is a draft (status: draft)"
    if _decision_pending(source):
        return "the published closure review's decision is pending"
    items = closure_review_open_items(source)
    if items is None:
        return "the published closure review has no 'Open items' section"
    if items:
        return f"the published closure review lists an open item: {items[0]}"
    return None


def collect_closure_reviews(
    outputs: list[dict] | None,
    key: str,
    project_id: str | None,
    load_page: Callable[[str], str | None],
) -> list[dict]:
    """The closure-review output records for a project, with pages loaded when present."""
    reviews: list[dict] = []
    for entry in outputs or []:
        if not isinstance(entry, dict):
            continue
        if str(entry.get("category") or "") != "closure-review":
            continue
        matches = entry.get("project_key") == key or (
            project_id is not None and entry.get("project_id") == project_id
        )
        if not matches:
            continue
        path = entry.get("path")
        provenance = entry.get("provenance") or {}
        reviews.append(
            {
                "id": entry.get("id"),
                "title": entry.get("title"),
                "published": bool(entry.get("published_at")),
                "published_at": entry.get("published_at") or "",
                "status": provenance.get("status") or entry.get("status"),
                "html": load_page(str(path)) if path else None,
            }
        )
    return reviews


# --------------------------------------------------------------------------- closure gate


class ClosureGateResult(NamedTuple):
    ok: bool
    problem: str | None = None
    gate_id: str | None = None
    detail: str = ""
    approver_id: str | None = None


def _time_key(value: Any) -> tuple[int, float, str]:
    text = str(value or "").strip()
    if not text:
        return (0, 0.0, "")
    try:
        parsed = dt.datetime.fromisoformat(text.replace("Z", "+00:00"))
    except ValueError:
        return (0, 0.0, text)
    if parsed.tzinfo is None:
        parsed = parsed.replace(tzinfo=dt.timezone.utc)
    return (1, parsed.timestamp(), text)


def closure_gate_result(
    project_id: str | None,
    approvals: list[dict] | None,
    decisions: list[dict] | None,
) -> ClosureGateResult:
    """The latest approved closure gate must be approved by a distinct approver."""
    gates = [
        gate
        for gate in (approvals or [])
        if str((gate or {}).get("gate") or "") == "closure"
        and gate.get("status") == "approved"
        and project_id is not None
        and str(gate.get("project_id") or "") == str(project_id)
    ]
    if not gates:
        return ClosureGateResult(
            ok=False, problem="no approved closure gate for the project"
        )
    gate = max(gates, key=lambda row: _time_key(row.get("created_at")))
    gate_id = str(gate.get("id") or "")
    requester = (
        gate.get("requested_by")
        or gate.get("requester")
        or gate.get("taken_by")
        or (gate.get("meta") or {}).get("taken_by")
    )
    distinct: list[dict] = []
    for decision in decisions or []:
        if str(decision.get("approval_id") or "") != gate_id:
            continue
        if str(decision.get("decision") or "").lower() != "approve":
            continue
        approver = (
            decision.get("approver_id")
            or decision.get("approver_user_id")
            or decision.get("approver")
        )
        if approver and approver != requester:
            distinct.append(decision)
    if not distinct:
        return ClosureGateResult(
            ok=False,
            problem=(
                f"the latest approved closure gate {gate_id} carries no approve decision by a "
                "distinct approver other than its requester"
            ),
            gate_id=gate_id,
        )
    target = (gate.get("meta") or {}).get("target")
    if target and str(target) != f"project/{project_id}/close":
        return ClosureGateResult(
            ok=False,
            problem=(
                f"the latest approved closure gate {gate_id} targets {target}, not this project"
            ),
            gate_id=gate_id,
        )
    approver_id = (
        distinct[-1].get("approver_id")
        or distinct[-1].get("approver_user_id")
        or distinct[-1].get("approver")
    )
    return ClosureGateResult(
        ok=True,
        gate_id=gate_id,
        detail=f"latest closure gate {gate_id} decided by a distinct approver",
        approver_id=str(approver_id) if approver_id else None,
    )


# --------------------------------------------------------------------------- row / composition


def project_row_problem(project_row: dict | None, label: str = "the project row") -> str | None:
    """A closed row may not carry a planned/proposed measured status."""
    if not isinstance(project_row, dict):
        return None
    status = str(project_row.get("status") or "").strip().lower()
    meta = project_row.get("meta") or {}
    measured = str(meta.get("measured_status") or "").strip().lower()
    if status == "closed" and measured in ("planned", "proposed"):
        return (
            f"{label} is closed while its measured_status is {measured!r} "
            "(status contradiction)"
        )
    return None


def closure_truth_problems(
    *,
    project_row: dict | None,
    closure_reviews: list[dict] | None,
    approvals: list[dict] | None,
    decisions: list[dict] | None,
    project_id: str | None,
) -> list[str]:
    """The row, review and gate reasons a project has not truthfully closed."""
    problems: list[str] = []
    row_problem = project_row_problem(project_row)
    if row_problem:
        problems.append(row_problem)
    review_problem = closure_review_problem(closure_reviews)
    if review_problem:
        problems.append(review_problem)
    gate = closure_gate_result(project_id, approvals, decisions)
    if not gate.ok and gate.problem:
        problems.append(gate.problem)
    return problems


def project_claim_problems(
    *,
    manifest: dict | None,
    receipt_problem: str | None = None,
    closure_reviews: list[dict] | None = None,
    approvals: list[dict] | None = None,
    decisions: list[dict] | None = None,
    project_id: str | None = None,
    project_row: dict | None = None,
    seed_row: dict | None = None,
    require_manifest: bool = False,
    include_closure: bool = True,
) -> list[str]:
    """Every reason the project claim is not PROVEN/built, in reporting order."""
    problems: list[str] = []
    if receipt_problem:
        problems.append(receipt_problem)
    if manifest is None:
        if require_manifest:
            problems.append("the project has no acceptance manifest")
    else:
        open_items = manifest_open_acceptance(manifest)
        if open_items:
            problems.append(
                f"the acceptance manifest declares open acceptance: {open_items[0]}"
            )
        if isinstance(project_row, dict):
            pin = manifest_status_pin(manifest)
            actual = project_row.get("status")
            if pin and actual and str(pin).lower() != str(actual).lower():
                problems.append(
                    f"the manifest pins status {pin!r} while the project row is {actual!r}"
                )
    # The frozen seed is a repo-side record too: a seed row closed over a planned/proposed
    # measured status is a contradiction even when the built snapshot has moved on.
    if isinstance(seed_row, dict):
        seed_problem = project_row_problem(seed_row, label="the seed project row")
        if seed_problem:
            problems.append(seed_problem)
    if include_closure:
        problems.extend(
            closure_truth_problems(
                project_row=project_row,
                closure_reviews=closure_reviews,
                approvals=approvals,
                decisions=decisions,
                project_id=project_id,
            )
        )
    return problems


# --------------------------------------------------------------------------- receipt rule


def parse_time(value: object) -> dt.datetime | None:
    """An ISO timestamp from a receipt or a flag, or None when absent or malformed."""
    if not isinstance(value, str) or not value.strip():
        return None
    try:
        at = dt.datetime.fromisoformat(value.strip().replace("Z", "+00:00"))
    except ValueError:
        return None
    return at if at.tzinfo is not None else at.replace(tzinfo=dt.timezone.utc)


def receipt_problem(
    receipt: object, key: str, now: dt.datetime, window: int
) -> str | None:
    """Why a project's acceptance receipt does not prove the project, or None when it does.

    The existing receipt rules shared by `verify-claims.py` (`project_receipt_problem`):
    verdict green, no recorded failures, checks present and all passed, P0 clean with command
    exit 0, a snapshot git_sha, a valid generated_at inside the window, and the named project.
    """
    if not isinstance(receipt, dict):
        return "the acceptance receipt is not a JSON object"
    named = receipt.get("project")
    if named and named != key:
        return f"the receipt names project {named!r}, not {key!r}"
    verdict = receipt.get("verdict")
    if verdict != "green":
        failures = receipt.get("failures") or []
        first = str(failures[0]) if failures else "no failure text recorded"
        return f"the acceptance receipt is {verdict or 'without a verdict'}: {first}"
    failures = receipt.get("failures") or []
    if failures:
        return f"the receipt is green but records a failure: {failures[0]}"
    checks = receipt.get("checks") or []
    if not checks:
        return "the receipt records no check; a green verdict with no check is not a probe"
    not_passed = [
        str((check or {}).get("id") or "?")
        for check in checks
        if str((check or {}).get("result")) != "pass"
    ]
    if not_passed:
        return (
            f"the receipt is green but {len(not_passed)} check(s) did not pass: "
            + ", ".join(not_passed[:3])
        )
    p0_not_clean = []
    for check in checks:
        check = check or {}
        severity = str(check.get("severity") or "P0").upper()
        if severity != "P0":
            continue
        identifier = str(check.get("id") or "?")
        if str(check.get("result")) != "pass":
            p0_not_clean.append(identifier)
        elif check.get("kind") == "command" and check.get("exit") != 0:
            p0_not_clean.append(f"{identifier} (exit {check.get('exit')})")
    if p0_not_clean:
        return (
            f"the receipt is green but {len(p0_not_clean)} P0 check(s) did not exit 0: "
            + ", ".join(p0_not_clean[:3])
        )
    snapshot = receipt.get("snapshot")
    if not isinstance(snapshot, dict) or not snapshot.get("git_sha"):
        return "the receipt names no snapshot git_sha; the revision is unproven"
    generated = parse_time(receipt.get("generated_at"))
    if generated is None:
        return "the receipt carries no valid generated_at; the probe time is unknown"
    age = (now - generated).days
    if age > window:
        return f"the acceptance receipt is {age} days old (window {window}); re-probe"
    return None


# --------------------------------------------------------- behavioural proof (remediation U3.3)

# Accepted behavioural evidence for a project claim (2026-12-25 remediation U3.3, audit-tightened):
#   * a scenario run keyed by `@verify` id carrying `scenario_keys` for the project's declared
#     scenarios (validated against the snapshot's `work.json` runs/run_steps);
#   * a live-probe receipt (a receipt file under the repository with a matching sha256 and a
#     successful read-back);
#   * a command receipt for a command declared in the manifest's `gate_checks` that actually
#     executes behaviour (a test runner or repository harness — never `true`, a self-test, a
#     static `scripts/check-*-gate.py` mapping script, or a `programme-record.py` record read);
#   * CI evidence at the merge SHA (run id + 40-hex commit + success conclusion).
# Snapshot/file-shape checks and the legacy record checks never count.
BEHAVIOURAL_CHECK_KINDS = (
    "command",
    "scenario",
    "scenario_run",
    "live_probe",
    "probe",
    "ci_evidence_pin",
    "ci",
    # The acceptance verifier's scope_coverage gate (verify-project.py
    # BEHAVIOURAL_SNAPSHOT_CHECKS): every baseline item maps to a @verify scenario and every
    # scenario has a passing keyed run. One classification in both doors (#4290).
    "scope_coverage",
)
# The one explicit scope_coverage exception recorded in verify-project.py
# (SCOPE_COVERAGE_EXCEPTIONS): T15 is the 2026-12-25 audit's FULLY DONE reference that
# predates the [[scope]]/[[scenario]] tables; no other key is exempt.
SCOPE_COVERAGE_EXCEPTIONS = frozenset({"T15"})
# File-existence / file-shape checks prove a file, never the behaviour a claim asserts.
FILE_SHAPE_CHECK_KINDS = (
    "file",
    "files",
    "file_exists",
    "file_existence",
    "file_shape",
    "shape",
    "exists",
)
HEX40 = re.compile(r"^[0-9a-f]{40}$")
HEX64 = re.compile(r"^[0-9a-f]{64}$")
TRIVIAL_COMMANDS = frozenset({"", "true", "false", ":", "exit 0", "echo ok", "echo ok!"})
TRIVIAL_FIRST_TOKENS = frozenset(
    {"true", "false", ":", "echo", "printf", "sleep", "exit", "test", "[", "[["}
)
BEHAVIOURAL_COMMAND_PATTERNS = (
    re.compile(r"\bcargo\s+(?:test|nextest)\b"),
    re.compile(r"(?:\bpython[0-9.]*\s+-m\s+)?\bpytest\b"),
    re.compile(r"\bplaywright\s+test\b"),
    re.compile(r"\bnode\s+--test\b"),
    re.compile(r"\b(?:vitest|jest|bun\s+test|go\s+test|rspec|mix\s+test)\b"),
    re.compile(
        r"\b(?:bash|sh)\s+(?:[A-Za-z0-9_./=-]*/)?scripts/ci/tests/[A-Za-z0-9._/-]+\.sh\b"
    ),
    re.compile(r"\bpython3?\s+-I\s+scripts/ci/tests/[A-Za-z0-9._/-]+\.py\b"),
    re.compile(r"\b(?:curl|wget)\b[^\n]*https?://"),
)
SELF_TEST_RE = re.compile(r"(?i)(--self-test\b|\bself[-_ ]?test\b)")
RECORD_READ_RE = re.compile(r"\bprogramme-record\.py\b")
STATIC_GATE_RE = re.compile(r"(?:^|[\s/])scripts/check-[A-Za-z0-9._-]+\.py\b")
# Shell syntax that can hide a failing exit status (a chain to `true`, a pipeline, a subshell).
SHELL_CONTROL_RE = re.compile(r"\|\||&&|;|\||&|\$\(|`|[\r\n]|(?:^|[\s])\(")
SHELL_CONTROL_CHARS = frozenset(";&|()<>`")
# Prefix forms stripped before resolving the actual command word; unsafe wrappers are refused.
VAR_ASSIGN_RE = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*=")
UNSAFE_PREFIXES = frozenset(
    {
        "eval", "sudo", "xargs", "exec", "nohup", "setsid", "stdbuf", "chroot",
        "su", "doas", "watch", "parallel",
    }
)
# Selectors/flags that run or select no test even when the command exits 0.
VACUOUS_FLAG_TOKENS = frozenset(
    {"--collect-only", "--co", "--no-run", "--list", "--list-tests"}
)
VACUOUS_SELECTORS = frozenset(
    {"", "^$", "^", "$", "(?!)", "(?!.*)", "[^\\s\\S]", "[^\\S\\s]", "^\\s*$"}
)
OPTIONS_WITH_VALUE = frozenset(
    {
        "-k", "-m", "-n", "-c", "-o", "-W", "--rootdir", "--ignore", "--deselect",
        "--junitxml", "--maxfail", "--tb", "--capture", "--basetemp", "--override-ini",
        "--confcutdir", "--import-mode", "--log-level", "--dist", "--timeout",
        "--ignore-glob", "--durations", "--color",
    }
)
# The snapshot's halves a project claim's proof rests on: freshness (manifest), the live row
# and closure record (programme.json), scenario runs (work.json) and the published outputs
# index (outputs.js). A project claim is never PROVEN without all of them.
SNAPSHOT_FILES = (
    "docs/design/data/manifest.json",
    "docs/design/data/programme.json",
    "docs/design/data/work.json",
    "docs/design/docs/outputs.js",
)


def _check_kind(check: dict) -> str:
    kind = str(check.get("kind") or check.get("check") or "").strip().lower()
    # verify-project.py writes every snapshot check with kind="snapshot" and the check name in
    # `check`; a scope_coverage check is the behavioural scope-coverage gate, not a file-shape
    # snapshot, so it is named by its check (aligned with verify-project.py's
    # BEHAVIOURAL_SNAPSHOT_CHECKS, #4290).
    if kind == "snapshot" and str(check.get("check") or "").strip().lower() == "scope_coverage":
        return "scope_coverage"
    return kind


def _check_field(check: dict, name: str) -> object:
    if name in check:
        return check.get(name)
    detail = check.get("detail")
    if isinstance(detail, dict):
        return detail.get(name)
    return None


def _normalise_command(value: object) -> str:
    return re.sub(r"\s+", " ", str(value or "").strip())


def _inside(root: pathlib.Path, path: pathlib.Path) -> bool:
    try:
        path.resolve().relative_to(root.resolve())
        return True
    except ValueError:
        return False


def _selector_selects_nothing(value: object) -> bool:
    text = str(value or "").strip().strip("'\"").strip()
    if text in VACUOUS_SELECTORS:
        return True
    compact = text.replace("\\s", "").replace("*", "").replace(" ", "")
    return compact in {"^$", "(?!)", "(?!.*)"}


def _vacuous_selector_problem(tokens: list[str]) -> str | None:
    """Why a selector or flag runs/selects no test, or None when it is a real selection."""
    for index, token in enumerate(tokens):
        if token in VACUOUS_FLAG_TOKENS or token.startswith("--collect-only=") or token.startswith("--co="):
            return f"selector {token!r} only collects/lists tests and runs none"
        if token == "-k":
            value = tokens[index + 1] if index + 1 < len(tokens) else ""
            if _selector_selects_nothing(value):
                return f"the -k selector {value!r} matches no test"
        elif token.startswith("-k") and len(token) > 2:
            value = token[2:].lstrip("=")
            if _selector_selects_nothing(value):
                return f"the -k selector {value!r} matches no test"
        if token == "-n" and index + 1 < len(tokens) and tokens[index + 1].strip() == "0":
            return "the -n 0 selector runs no test"
        if token in ("-n0", "-n=0"):
            return f"the {token!r} selector runs no test"
    return None


def _command_path_problem(target: object, root: pathlib.Path | None, label: str) -> str | None:
    """Why a named in-repo file target cannot be resolved, or None when it exists."""
    text = str(target or "").strip()
    if not text or text.startswith("-"):
        return f"the {label} target {text or None!r} is not a file path"
    if not isinstance(root, pathlib.Path):
        return f"the {label} target {text!r} cannot be resolved without the repository root"
    if text.startswith(("/", "~")):
        return f"the {label} target {text!r} is not an in-repo relative path"
    path = root / text
    if not _inside(root, path):
        return f"the {label} target {text!r} escapes the repository root"
    if not path.is_file():
        return f"the {label} target {text!r} does not exist in the repository"
    return None


def _pytest_target_problem(args: list[str], root: pathlib.Path | None) -> str | None:
    targets: list[str] = []
    skip = False
    for token in args:
        if skip:
            skip = False
            continue
        if token in OPTIONS_WITH_VALUE:
            skip = True
            continue
        if token.startswith("-"):
            continue
        targets.append(token)
    if not targets:
        if isinstance(root, pathlib.Path) and any(
            (root / name).is_file()
            for name in ("pyproject.toml", "pytest.ini", "setup.cfg", "tox.ini")
        ):
            return None
        return "pytest names no test target file and the repository root has no pytest configuration"
    for target in targets:
        path_part = target.split("::", 1)[0]
        if not path_part:
            continue
        problem = _command_path_problem(path_part, root, "test")
        if problem:
            return problem
    return None


def _require_project_file(
    root: pathlib.Path | None, names: tuple[str, ...], label: str
) -> str | None:
    if not isinstance(root, pathlib.Path):
        return f"{label} cannot resolve its project file without the repository root"
    if not any((root / name).is_file() for name in names):
        return (
            f"{label} names no project file at the repository root "
            f"({', '.join(names)} absent)"
        )
    return None


def _runner_target_problem(tokens: list[str], root: pathlib.Path | None) -> str | None:
    """Why a behavioural command names no existing in-repo target, or None when it does."""
    first = pathlib.PurePosixPath(tokens[0]).name
    rest = tokens[1:]
    if first in ("bash", "sh", "zsh"):
        if any(
            token == "-c"
            or (token.startswith("-") and not token.startswith("--") and "c" in token[1:])
            for token in rest
        ):
            return f"{first} -c command strings are not a resolvable behaviour target"
        index = 0
        while index < len(rest):
            token = rest[index]
            if token in ("-o", "+o"):
                index += 2
                continue
            if token.startswith("-") or token.startswith("+"):
                index += 1
                continue
            break
        if index >= len(rest):
            return f"{first} names no script file"
        return _command_path_problem(rest[index], root, "script")
    if re.fullmatch(r"python(?:3(?:\.\d+)?)?", first):
        if any(token == "-c" or token.startswith("-c") and len(token) > 2 for token in rest):
            return "python -c command strings are not a resolvable behaviour target"
        if "-m" in rest:
            module_index = rest.index("-m")
            module = rest[module_index + 1] if module_index + 1 < len(rest) else ""
            if module == "pytest":
                return _pytest_target_problem(rest[module_index + 2 :], root)
            return f"python module {module or None!r} is not a behavioural test runner"
        index = 0
        while index < len(rest):
            token = rest[index]
            if token in ("-X", "-W"):
                index += 2
                continue
            if token.startswith("-"):
                index += 1
                continue
            break
        if index >= len(rest):
            return "python names no script file"
        return _command_path_problem(rest[index], root, "script")
    if first == "pytest":
        return _pytest_target_problem(rest, root)
    if first == "cargo":
        if "test" not in rest:
            return "cargo only counts with a test/nextest subcommand"
        if not isinstance(root, pathlib.Path) or not (root / "Cargo.toml").is_file():
            return "cargo names no workspace: Cargo.toml is absent at the repository root"
        return None
    if first == "go":
        if not rest or rest[0] != "test":
            return "go only counts with a test subcommand"
        return _require_project_file(root, ("go.mod",), "go test")
    if first == "bun":
        if "test" not in rest:
            return "bun only counts with a test subcommand"
        return _require_project_file(root, ("package.json",), "bun test")
    if first == "vitest":
        return _require_project_file(root, ("package.json",), "vitest")
    if first == "jest":
        return _require_project_file(root, ("package.json",), "jest")
    if first == "rspec":
        return _require_project_file(
            root, ("Gemfile", ".rspec", "spec/spec_helper.rb"), "rspec"
        )
    if first == "mix":
        if not rest or rest[0] != "test":
            return "mix only counts with a test subcommand"
        return _require_project_file(root, ("mix.exs",), "mix test")
    if first == "node":
        if "--test" not in tokens:
            return "node only counts with --test"
        project = _require_project_file(root, ("package.json",), "node --test")
        if project:
            return project
        args = tokens[tokens.index("--test") + 1 :]
        targets = [token for token in args if not token.startswith("-")]
        for target in targets:
            problem = _command_path_problem(target, root, "test")
            if problem:
                return problem
        return None
    if first == "playwright":
        if "test" not in rest:
            return "playwright only counts with a test subcommand"
        project = _require_project_file(root, ("package.json",), "playwright test")
        if project:
            return project
        args = tokens[tokens.index("test") + 1 :]
        targets = [token for token in args if not token.startswith("-")]
        for target in targets:
            problem = _command_path_problem(target, root, "test")
            if problem:
                return problem
        return None
    if first == "npx":
        if len(tokens) > 1 and tokens[1] in ("playwright", "vitest", "jest"):
            return _runner_target_problem(tokens[1:], root)
        return "npx only counts with a known runner (playwright/vitest/jest) and a test subcommand"
    if first in ("curl", "wget"):
        return None
    return (
        f"the command word {first!r} is not a recognised behavioural runner "
        "(bash/sh/python/pytest/cargo/go/bun/vitest/jest/rspec/mix/node/playwright/curl/wget)"
    )


def _strip_command_prefixes(
    tokens: list[str],
) -> tuple[list[str] | None, str | None]:
    """Strip safe command prefixes and return the actual command tokens, or why not.

    Accepted prefixes: leading `VAR=value` assignments, `env [VAR=value ...]`,
    `timeout [options] N`, `nice [-n N]` and `command`. Unsafe wrappers (`eval`, `sudo`,
    `xargs`, ...) and unrecognised options/prefixes are refused. The actual command's
    `-c`, subshell and control operators are checked by the caller on the returned tokens.
    """
    index = 0
    while index < len(tokens):
        token = tokens[index]
        if VAR_ASSIGN_RE.match(token):
            index += 1
            continue
        base = pathlib.PurePosixPath(token).name
        if base in UNSAFE_PREFIXES:
            return None, f"shell wrapper {base!r} is not an accepted command prefix"
        if base == "env":
            index += 1
            if index < len(tokens) and tokens[index] == "--":
                index += 1
            while index < len(tokens) and VAR_ASSIGN_RE.match(tokens[index]):
                index += 1
            if index < len(tokens) and tokens[index].startswith("-"):
                return None, f"env option {tokens[index]!r} is not an accepted command prefix"
            continue
        if base == "timeout":
            index += 1
            while index < len(tokens) and tokens[index].startswith("-"):
                option = tokens[index]
                if option in ("--preserve-status", "--foreground", "-v", "--verbose"):
                    index += 1
                elif option in ("-s", "--signal", "-k", "--kill-after"):
                    index += 2
                elif option.startswith("--signal=") or option.startswith("--kill-after="):
                    index += 1
                else:
                    return None, f"timeout option {option!r} is not an accepted command prefix"
            if index >= len(tokens):
                return None, "timeout names no duration"
            duration = tokens[index]
            if not re.fullmatch(r"\d+(?:\.\d+)?[smhd]?", duration):
                return None, f"timeout duration {duration!r} is not accepted"
            index += 1
            continue
        if base == "nice":
            index += 1
            if index < len(tokens) and tokens[index] in ("-n", "--adjustment"):
                index += 1
                if index >= len(tokens) or not re.fullmatch(r"-?\d+", tokens[index]):
                    return None, "nice names no adjustment"
                index += 1
            elif index < len(tokens) and tokens[index].startswith("--adjustment="):
                if not re.fullmatch(r"--adjustment=-?\d+", tokens[index]):
                    return None, f"nice adjustment {tokens[index]!r} is not accepted"
                index += 1
            elif index < len(tokens) and re.fullmatch(r"-\d+", tokens[index]):
                index += 1
            elif index < len(tokens) and tokens[index].startswith("-"):
                return None, f"nice option {tokens[index]!r} is not an accepted command prefix"
            continue
        if base == "command":
            index += 1
            if index < len(tokens) and tokens[index] == "--":
                index += 1
            if index < len(tokens) and tokens[index].startswith("-"):
                return None, (
                    f"command option {tokens[index]!r} is not accepted (command -v only looks up)"
                )
            continue
        break
    if index >= len(tokens):
        return None, "the command names no executable after its prefixes"
    return tokens[index:], None


def _shell_control_problem(tokens: list[str]) -> str | None:
    for token in tokens:
        if "$(" in token:
            return (
                "the command carries the shell control operator '$(' (command substitution), "
                "which can mask a failing exit status"
            )
        if token and all(character in SHELL_CONTROL_CHARS for character in token):
            return (
                f"the command carries the shell control operator {token!r}, which can "
                "mask a failing exit status"
            )
    return None


def _command_tokens(text: str) -> tuple[list[str] | None, str | None]:
    try:
        lexer = shlex.shlex(text, posix=True, punctuation_chars=";&|()<>`")
        lexer.whitespace_split = True
        lexer.commenters = ""
        return list(lexer), None
    except ValueError as error:
        return None, f"the command is not a valid shell command line: {error}"


def _project_tie_problem(
    check_id: str, command: str, project_key: str, root: pathlib.Path | None
) -> str | None:
    """Why a project command check is not tied to the project's claim, or None when it is.

    The tie is lexical: the manifest's gate check id, the command line, or a declared
    scenario id of the project must name the project key. A manifest-declared harness that
    names none of them is refused; semantic relevance of a tied harness remains self-reported.
    """
    key = project_key.strip().lower()
    if not key:
        return None
    identifier = check_id.strip().lower()
    text = command.lower()
    if key in identifier or key in text:
        return None
    if isinstance(root, pathlib.Path):
        for scenario in project_scenario_plan(root, project_key):
            for value in (scenario.get("verify"), scenario.get("key")):
                name = str(value or "").strip().lower()
                if name and (name in identifier or name in text):
                    return None
    return (
        f"command check {check_id} is not tied to project {project_key}: its id, its command "
        "and the project's declared scenario ids name no project/scenario binding"
    )


def behavioural_command_problem(
    command: object,
    *,
    root: pathlib.Path | None = None,
    project_key: str | None = None,
    check_id: str | None = None,
) -> str | None:
    """Why a command does not execute resolvable behaviour, or None when it does.

    Prefix-aware: safe prefixes are stripped first (`VAR=value`, `env [assignments]`,
    `timeout N`, `nice [-n N]`, `command`) and unsafe ones (`eval`, `sudo`, `xargs`, any
    unrecognised wrapper) refused. The actual command word must be a recognised behavioural
    runner with an existing in-repo target (a project file for cargo/go/bun/vitest/jest/rspec/
    mix/node/playwright/pytest-without-target, an existing script/test file for bash/python/
    pytest target), running real tests: not `true`, not shell-masked (`||`, `&&`, `;`, a
    pipeline, a subshell, `-c`), not a vacuous selector (`-k ^$`, `--collect-only`, `-n 0`,
    `--no-run`), not a self-test, record read or static mapping gate. A project check must
    also name the project key (or a declared scenario id) in its id or command. The tie is
    lexical: it checks declaration and naming, not semantic relevance of the harness.
    """
    text = str(command or "").strip()
    if not text:
        return "the command is empty"
    tokens, token_error = _command_tokens(text)
    if token_error:
        return token_error
    assert tokens is not None
    actual, prefix_error = _strip_command_prefixes(tokens)
    if prefix_error:
        return prefix_error
    assert actual is not None
    actual_text = " ".join(actual)
    collapsed = _normalise_command(actual_text)
    first = pathlib.PurePosixPath(actual[0]).name if actual else ""
    if collapsed in TRIVIAL_COMMANDS or first in TRIVIAL_FIRST_TOKENS:
        return f"command {collapsed!r} is a trivial no-op, not a behavioural execution"
    if SELF_TEST_RE.search(actual_text):
        return "a self-test/static assertion script is not behavioural evidence"
    if RECORD_READ_RE.search(actual_text):
        return "a programme-record read is a record read, not behavioural evidence"
    if STATIC_GATE_RE.search(actual_text):
        return (
            "a static scripts/check-*-gate.py mapping gate binds clause names to test names "
            "and does not execute behaviour"
        )
    if "\n" in text or "\r" in text:
        return "the command carries a newline that can chain a second command"
    control_problem = _shell_control_problem(actual)
    if control_problem:
        return control_problem
    if not any(pattern.search(actual_text) for pattern in BEHAVIOURAL_COMMAND_PATTERNS):
        return (
            "the command names no behavioural test runner, scripts/ci/tests harness or live "
            "HTTP probe (cargo test/nextest, pytest, playwright test, node --test, "
            "bash scripts/ci/tests/*.sh)"
        )
    vacuous = _vacuous_selector_problem(actual)
    if vacuous:
        return vacuous
    if project_key and check_id is not None:
        tie = _project_tie_problem(str(check_id), " ".join(tokens), str(project_key), root)
        if tie:
            return tie
    target_problem = _runner_target_problem(actual, root)
    if target_problem:
        return target_problem
    return None


def _manifest_check(manifest: object, check: dict) -> tuple[dict | None, str | None]:
    """The manifest [[check]] declaration for a receipt check, or why it is not declared."""
    if not isinstance(manifest, dict):
        return None, "no acceptance manifest is available to declare the behavioural check"
    identifier = str(check.get("id") or "").strip()
    if not identifier:
        return None, "the receipt check names no id"
    gate_checks = [
        str(item)
        for item in ((manifest.get("project") or {}).get("gate_checks") or [])
    ]
    if identifier not in gate_checks:
        return None, f"check {identifier} is not declared in the manifest's gate_checks"
    for entry in manifest.get("check", []) or []:
        if isinstance(entry, dict) and str(entry.get("id") or "") == identifier:
            return entry, None
    return (
        None,
        f"check {identifier} is named in gate_checks but has no manifest [[check]] declaration",
    )


def _merge_sha_from_command(command: str) -> str:
    """The value a manifest check command passes to `--merge-sha`, or '' when it passes none."""
    try:
        tokens = shlex.split(str(command or ""), posix=True)
    except ValueError:
        tokens = str(command or "").split()
    for index, token in enumerate(tokens):
        if token == "--merge-sha" and index + 1 < len(tokens):
            return tokens[index + 1].strip()
        if token.startswith("--merge-sha="):
            return token.split("=", 1)[1].strip()
    return ""


def _ci_check_expected_commit(
    check: dict, entry: dict | None, root: pathlib.Path | None
) -> tuple[str, str]:
    """(commit, label) a CI evidence check must be bound to.

    A check row or its manifest [[check]] declaration that names `merge_sha`, or a manifest
    command that passes `--merge-sha <sha>`, binds the check to the implementation merge SHA;
    otherwise the check keeps the design-pack snapshot `git_sha` comparison.
    """
    for source in (check, entry if isinstance(entry, dict) else {}):
        if not isinstance(source, dict):
            continue
        for name in ("merge_sha", "merge-sha"):
            value = source.get(name)
            if isinstance(value, str) and value.strip():
                return value.strip(), "merge SHA"
    command = ""
    if isinstance(entry, dict):
        command = str(entry.get("command") or "")
    if not command and isinstance(check, dict):
        command = str(check.get("command") or "")
    named = _merge_sha_from_command(command)
    if named:
        return named, "merge SHA"
    snapshot = snapshot_git_sha(root) if isinstance(root, pathlib.Path) else None
    return (snapshot or ""), "snapshot git_sha"


def _live_probe_receipt_problem(root: pathlib.Path | None, check: dict) -> str | None:
    """Why a live-probe receipt check is not proof, or None when the hashed receipt proves it."""
    identifier = str(check.get("id") or "?")
    if not isinstance(root, pathlib.Path):
        return f"live probe check {identifier} cannot be verified without the repository root"
    relative = check.get("receipt") or check.get("file")
    if not isinstance(relative, str) or not relative.strip():
        return f"live probe check {identifier} names no receipt file"
    path = root / relative
    if not _inside(root, path):
        return f"live probe receipt {relative!r} escapes the repository root"
    if not path.is_file():
        return f"live probe receipt {relative!r} does not exist"
    sha = str(check.get("sha256") or "")
    if not HEX64.match(sha):
        return f"live probe check {identifier} records no sha256 receipt hash"
    if hashlib.sha256(path.read_bytes()).hexdigest() != sha:
        return f"live probe receipt {relative!r} does not hash to its recorded sha256"
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as error:
        return f"live probe receipt {relative!r} is unreadable: {error}"
    if not isinstance(document, dict):
        return f"live probe receipt {relative!r} is not a JSON object"
    commit = str(
        document.get("commit")
        or document.get("head_sha")
        or document.get("revision")
        or ""
    )
    if not HEX40.match(commit):
        return (
            f"live probe receipt {relative!r} carries no 40-hex commit it was taken at"
        )
    nested = document.get("probe") if isinstance(document.get("probe"), dict) else {}
    endpoint = (
        document.get("url")
        or document.get("endpoint")
        or document.get("action")
        or document.get("path")
        or document.get("route")
        or nested.get("url")
        or nested.get("endpoint")
        or nested.get("action")
        or nested.get("path")
    )
    if not isinstance(endpoint, str) or not endpoint.strip():
        return f"live probe receipt {relative!r} names no probe URL/action"
    status = document.get("status", document.get("http_status"))
    exit_code = document.get("exit")
    ok = (
        document.get("proven") is True
        or (isinstance(status, int) and 200 <= status < 300)
        or exit_code == 0
    )
    if not ok:
        return f"live probe receipt {relative!r} records no successful probe (status/exit)"
    if document.get("read_back") is None and document.get("output") is None:
        return f"live probe receipt {relative!r} records no read-back"
    tenant = document.get("tenant")
    if isinstance(tenant, str) and tenant and tenant == "nonagentic":
        return f"live probe receipt {relative!r} ran on the programme tenant, not a scratch tenant"
    return None


def _scenario_run_evidence_problem(
    root: pathlib.Path | None,
    project_key: str | None,
    run_id: object,
    keys: object,
    target: object,
) -> str | None:
    """Why a scenario-run reference does not prove its scenario, or None when it does."""
    if not isinstance(root, pathlib.Path):
        return "no repository root: the scenario run cannot be verified against work.json"
    work_path = root / "docs" / "design" / "data" / "work.json"
    if not work_path.is_file():
        return "the design-pack snapshot work.json is absent; the scenario run cannot be verified"
    identifier = str(run_id or "").strip()
    if not identifier:
        return "the scenario run names no run_id"
    if not isinstance(keys, list) or not keys or not all(str(k).strip() for k in keys):
        return "the scenario run carries no scenario_keys"
    key_list = [str(k).strip() for k in keys]
    target_text = str(target or "").strip()
    if not target_text:
        target_text = key_list[0]
    if target_text not in key_list:
        return f"the scenario run scenario_keys do not carry {target_text!r}"
    work = _load_snapshot_work(root)
    runs_by_id = {
        str(run.get("id")): run
        for run in (work.get("runs") or [])
        if isinstance(run, dict) and run.get("id")
    }
    steps_by_id = {
        str(step.get("id")): step
        for step in (work.get("run_steps") or [])
        if isinstance(step, dict) and step.get("id")
    }
    project_id = None
    if project_key:
        row = load_project_row(root, project_key)
        if isinstance(row, dict) and row.get("id"):
            project_id = str(row["id"])
    run = runs_by_id.get(identifier)
    if run is not None:
        recorded_keys = [str(item) for item in (run.get("scenario_keys") or [])]
        status = str(run.get("status") or "")
        owner = str(run.get("project_id") or "")
    else:
        step = steps_by_id.get(identifier)
        if step is None:
            return f"scenario run {identifier!r} is not recorded in the snapshot work.json"
        recorded_keys = [str(item) for item in (step.get("scenario_keys") or [])]
        status = str(step.get("status") or "")
        parent = runs_by_id.get(str(step.get("run_id") or ""))
        owner = str((parent or {}).get("project_id") or "")
    if project_id and owner and owner != project_id:
        return f"scenario run {identifier!r} belongs to project {owner}, not {project_key}"
    if status != "succeeded":
        return f"scenario run {identifier!r} status is {status or 'unknown'}, not succeeded"
    missing = [key for key in key_list if key not in recorded_keys]
    if missing:
        return f"scenario run {identifier!r} scenario_keys do not carry {missing[0]!r}"
    return None


def behavioural_check_problem(
    check: object,
    *,
    manifest: object = None,
    root: pathlib.Path | None = None,
    project_key: str | None = None,
) -> str | None:
    """Why one receipt check does not prove behaviour, or None when it does.

    Only real behavioural evidence is accepted: a scenario run keyed by `@verify` id carrying
    `scenario_keys`, a hashed live-probe receipt carrying its commit and URL/action, a
    manifest-declared `gate_checks` command receipt whose command resolves to an existing
    in-repo target and executes behaviour, a manifest-declared `scope_coverage` check that
    passed, or CI whose commit is the snapshot `git_sha`. `true`, shell-masked/vacuous
    commands, self-tests, static mapping gates and record reads are refused by name. A
    manifest-declared tied harness is lexical evidence: its semantic relevance to the claim is
    self-reported, not independently proven.
    """
    if not isinstance(check, dict):
        return "a check is not an object"
    identifier = str(check.get("id") or "?")
    kind = _check_kind(check)
    if kind in FILE_SHAPE_CHECK_KINDS:
        return (
            f"check {identifier} is a file-shape/file-existence check; file existence proves "
            "a file, not the behaviour the claim asserts"
        )
    if kind not in BEHAVIOURAL_CHECK_KINDS:
        return f"check {identifier} is {kind or 'untyped'}, not a behavioural check"
    if str(check.get("result")) != "pass":
        return f"behavioural check {identifier} did not pass (result {check.get('result')!r})"
    if kind == "scope_coverage":
        entry, problem = _manifest_check(manifest, check)
        if problem:
            return problem
        declared = str((entry or {}).get("check") or "").strip().lower()
        if declared != "scope_coverage":
            return (
                f"manifest check {identifier} declares check {declared or None!r}, not "
                "scope_coverage"
            )
        return None
    if kind == "command":
        entry, problem = _manifest_check(manifest, check)
        if problem:
            return problem
        manifest_command = entry.get("command") if isinstance(entry, dict) else None
        if not isinstance(manifest_command, str) or not manifest_command.strip():
            return f"manifest check {identifier} declares no command"
        if _normalise_command(manifest_command) != _normalise_command(check.get("command")):
            return f"command check {identifier} does not match the manifest's declared command"
        if check.get("exit") != 0:
            return f"command check {identifier} exited {check.get('exit')!r}, not 0"
        command_problem = behavioural_command_problem(
            manifest_command,
            root=root,
            project_key=project_key,
            check_id=identifier,
        )
        if command_problem:
            return f"command check {identifier}: {command_problem}"
        return None
    if kind in ("scenario", "scenario_run"):
        entry, problem = _manifest_check(manifest, check)
        if problem:
            return problem
        keys = check.get("scenario_keys")
        if not isinstance(keys, list) or not keys or not all(str(k).strip() for k in keys):
            return f"scenario check {identifier} carries no scenario_keys"
        key_list = [str(k).strip() for k in keys]
        run_id = check.get("run_id")
        target = check.get("verify") or check.get("scenario_key") or key_list[0]
        if target not in key_list:
            return f"scenario check {identifier} scenario_keys do not carry {target!r}"
        if project_key:
            plan = project_scenario_plan(root, project_key) if isinstance(root, pathlib.Path) else []
            declared = {
                value
                for scenario in plan
                for value in (scenario.get("verify"), scenario.get("key"))
                if value
            }
            if declared:
                undeclared = [k for k in key_list if k not in declared]
                if undeclared:
                    return (
                        f"scenario check {identifier} names {undeclared[0]!r}, which no "
                        "declared scenario of the project carries"
                    )
            else:
                return (
                    f"scenario check {identifier} names no declared work-package scenario of "
                    f"project {project_key}"
                )
        run_problem = _scenario_run_evidence_problem(
            root, project_key, run_id, key_list, target
        )
        if run_problem:
            return f"scenario check {identifier}: {run_problem}"
        return None
    if kind in ("live_probe", "probe"):
        entry, problem = _manifest_check(manifest, check)
        if problem:
            return problem
        return _live_probe_receipt_problem(root, check)
    if kind in ("ci", "ci_evidence_pin"):
        entry, problem = _manifest_check(manifest, check)
        if problem:
            return problem
        run_id = str(_check_field(check, "run_id") or "").strip()
        if not run_id:
            return f"CI check {identifier} names no run id"
        commit = str(_check_field(check, "head_sha") or _check_field(check, "commit") or "")
        if not HEX40.match(commit):
            return f"CI check {identifier} names no 40-hex merge SHA"
        expected_commit, label = _ci_check_expected_commit(check, entry, root)
        if not expected_commit:
            return (
                f"CI check {identifier} cannot bind its commit: the design-pack snapshot "
                "git_sha is absent"
            )
        if commit != expected_commit:
            if label == "merge SHA":
                return (
                    f"CI check {identifier} commit {commit} is not the merge SHA "
                    f"{expected_commit}; CI proves only at the merge commit"
                )
            return (
                f"CI check {identifier} commit {commit} is not the snapshot git_sha "
                f"{expected_commit}; CI proves only at the snapshot/merge commit"
            )
        conclusion = str(
            _check_field(check, "conclusion") or _check_field(check, "verdict") or ""
        ).lower()
        if conclusion not in ("success", "passed", "pass"):
            return f"CI check {identifier} conclusion is {conclusion or None!r}, not success"
        exit_code = check.get("exit")
        if exit_code is not None and exit_code != 0:
            return f"CI check {identifier} exited {exit_code!r}, not 0"
        relative = check.get("pin") or check.get("file")
        if isinstance(relative, str) and relative.strip():
            if not isinstance(root, pathlib.Path):
                return f"CI check {identifier} cannot verify its pin without the repository root"
            path = root / relative
            if not _inside(root, path) or not path.is_file():
                return f"CI check {identifier} pin {relative!r} does not exist"
            sha = str(check.get("sha256") or "")
            if not HEX64.match(sha):
                return f"CI check {identifier} pin records no sha256 hash"
            if hashlib.sha256(path.read_bytes()).hexdigest() != sha:
                return f"CI check {identifier} pin {relative!r} does not hash to its recorded sha256"
        return None
    return f"check {identifier} ({kind}) is not qualifying behavioural evidence"


def receipt_behaviour_problems(
    receipt: object,
    snapshot_sha: str | None = None,
    *,
    manifest: object = None,
    root: pathlib.Path | None = None,
    project_key: str | None = None,
    require_snapshot: bool = True,
) -> list[str]:
    """Why a receipt proves no behaviour or is stale, or [] when it is behavioural proof.

    Reads the checks and the manifest only: a receipt must name the installed snapshot's
    `git_sha` (an absent or older snapshot is refused), carry no file-shape check, and carry at
    least one qualifying behavioural check (a scenario run keyed by `@verify`, a hashed live
    probe receipt, a manifest-declared behavioural command receipt, or CI at the merge SHA).
    """
    if not isinstance(receipt, dict):
        return ["the acceptance receipt is not a JSON object"]
    problems: list[str] = []
    if snapshot_sha is None:
        if require_snapshot:
            problems.append(
                "the design-pack snapshot is absent (docs/design/data/manifest.json); the "
                "acceptance receipt cannot be bound to a snapshot commit"
            )
    else:
        snapshot = receipt.get("snapshot")
        recorded = snapshot.get("git_sha") if isinstance(snapshot, dict) else None
        if recorded != snapshot_sha:
            problems.append(
                f"the acceptance receipt is stale: it names snapshot {recorded or 'none'}, the "
                f"installed snapshot is {snapshot_sha}; a receipt proves only at the snapshot "
                "git_sha"
            )
    checks = [check for check in (receipt.get("checks") or []) if isinstance(check, dict)]
    for check in checks:
        if _check_kind(check) in FILE_SHAPE_CHECK_KINDS:
            first = str(check.get("id") or check.get("check") or "?")
            problems.append(
                f"the receipt check {first} is a file-shape/file-existence check; a file's "
                "existence proves a file, not the behaviour a claim asserts"
            )
    accepted: list[dict] = []
    rejected: list[str] = []
    for check in checks:
        kind = _check_kind(check)
        if kind not in BEHAVIOURAL_CHECK_KINDS:
            continue
        if kind in FILE_SHAPE_CHECK_KINDS:
            continue
        problem = behavioural_check_problem(
            check, manifest=manifest, root=root, project_key=project_key
        )
        if problem is None:
            accepted.append(check)
        else:
            rejected.append(problem)
    if not accepted:
        if rejected:
            problems.append(
                "the acceptance receipt carries no qualifying behavioural evidence: "
                + "; ".join(rejected[:2])
            )
        else:
            problems.append(
                "the acceptance receipt carries no qualifying behavioural evidence (a scenario "
                "run keyed by @verify, a hashed live-probe receipt, a manifest gate_checks "
                "behavioural command receipt, or CI at the merge SHA); snapshot/file-shape "
                "checks prove only the record's shape"
            )
    return problems


def snapshot_git_sha(root: pathlib.Path) -> str | None:
    """The installed design-pack snapshot's git_sha, or None when no snapshot is installed."""
    path = root / "docs" / "design" / "data" / "manifest.json"
    if not path.is_file():
        return None
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError):
        return None
    sha = document.get("git_sha") if isinstance(document, dict) else None
    return str(sha) if isinstance(sha, str) and sha else None


def _load_snapshot_work(root: pathlib.Path) -> dict:
    path = root / "docs" / "design" / "data" / "work.json"
    if not path.is_file():
        return {}
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError):
        return {}
    return document if isinstance(document, dict) else {}


def project_scenario_plan(root: pathlib.Path, key: str) -> list[dict]:
    """Every scenario the project's work package specs declare: {card_id, key, verify}.

    A card belongs to the project through its board (`boards[].project_id`). The spec is the
    card's `spec` (or `work_package_spec`): parsed `scenarios` carry `key` (the scenario-name
    slug) and `verify` (the `@verify` id); when only the `feature` text is published, each
    `@verify=<id>` tag names a scenario. Cards with no spec declare no scenario.
    """
    work = _load_snapshot_work(root)
    project_row = load_project_row(root, key)
    project_id = (
        str(project_row.get("id"))
        if isinstance(project_row, dict) and project_row.get("id")
        else None
    )
    if not project_id:
        return []
    boards = {
        str(board.get("id"))
        for board in work.get("boards", [])
        if isinstance(board, dict) and str(board.get("project_id") or "") == project_id
    }
    if not boards:
        return []
    plan: list[dict] = []
    seen: set[tuple[str, str]] = set()
    for card in work.get("cards", []):
        if not isinstance(card, dict) or str(card.get("board_id") or "") not in boards:
            continue
        spec = card.get("spec") or card.get("work_package_spec")
        if not isinstance(spec, dict):
            continue
        card_id = str(card.get("id") or "")
        scenarios = spec.get("scenarios")
        if isinstance(scenarios, list) and scenarios:
            for scenario in scenarios:
                if not isinstance(scenario, dict):
                    continue
                scenario_key = str(scenario.get("key") or "").strip()
                verify = str(scenario.get("verify") or "").strip()
                if not scenario_key and not verify:
                    continue
                marker = (card_id, verify or scenario_key)
                if marker in seen:
                    continue
                seen.add(marker)
                plan.append({"card_id": card_id, "key": scenario_key, "verify": verify})
            continue
        feature = str(spec.get("feature") or "")
        for verify in re.findall(r"@verify=([A-Za-z0-9._:/-]+)", feature):
            marker = (card_id, verify)
            if marker in seen:
                continue
            seen.add(marker)
            plan.append({"card_id": card_id, "key": dry_slug(verify), "verify": verify})
    return plan


def project_withheld_scenarios(root: pathlib.Path, key: str) -> list[tuple[str, int]]:
    """The project's cards whose scenarios the snapshot withholds, with the number of them."""
    work = _load_snapshot_work(root)
    project_row = load_project_row(root, key)
    project_id = str((project_row or {}).get("id") or "")
    boards = {
        str(board.get("id"))
        for board in work.get("boards", [])
        if isinstance(board, dict) and project_id and str(board.get("project_id")) == project_id
    }
    return [
        (str(card.get("id")), card["scenarios_withheld"])
        for card in work.get("cards", [])
        if isinstance(card, dict)
        and str(card.get("board_id")) in boards
        and card.get("scenarios_withheld")
    ]


def dry_slug(text: str) -> str:
    """The lower-case hyphen slug style scenario keys use, for a tag-only feature."""
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def project_scenario_runs(root: pathlib.Path, key: str) -> dict[str, list[dict]]:
    """The project's runs/steps carrying a scenario key, keyed by each declared key/id.

    A succeeded run (or succeeded run_step of a run of this project) whose `scenario_keys`
    carry the scenario key or its `@verify` id proves that scenario ran. Cancelled and failed
    attempts are returned with their status so the reason can name them, never counted.
    """
    work = _load_snapshot_work(root)
    project_row = load_project_row(root, key)
    project_id = (
        str(project_row.get("id"))
        if isinstance(project_row, dict) and project_row.get("id")
        else None
    )
    if not project_id:
        return {}
    runs_by_id = {
        str(run.get("id")): run
        for run in work.get("runs", [])
        if isinstance(run, dict) and run.get("id")
    }
    outcomes: dict[str, list[dict]] = {}
    for run in runs_by_id.values():
        if str(run.get("project_id") or "") != project_id:
            continue
        keys = [str(item) for item in (run.get("scenario_keys") or []) if str(item).strip()]
        if not keys:
            continue
        record = {
            "run_id": str(run.get("id")),
            "status": str(run.get("status") or ""),
            "source": "run",
        }
        for scenario_key in keys:
            outcomes.setdefault(scenario_key, []).append(record)
    for step in work.get("run_steps", []):
        if not isinstance(step, dict):
            continue
        run = runs_by_id.get(str(step.get("run_id") or ""))
        if not run or str(run.get("project_id") or "") != project_id:
            continue
        keys = [str(item) for item in (step.get("scenario_keys") or []) if str(item).strip()]
        if not keys:
            continue
        record = {
            "run_id": str(step.get("run_id")),
            "step_id": str(step.get("id") or ""),
            "status": str(step.get("status") or ""),
            "source": "run_step",
        }
        for scenario_key in keys:
            outcomes.setdefault(scenario_key, []).append(record)
    return outcomes


def project_scenario_run_problems(root: pathlib.Path, key: str) -> list[str]:
    """Every declared work-package scenario of the project without a succeeded scenario run."""
    # A card the public snapshot does not describe keeps the number of its scenarios only. They
    # cannot be matched with a run, so they count as not proven, never as not declared.
    problems = [
        f"the work package card {card_id} has {count} scenario(s) the snapshot withholds, so "
        "their runs cannot be checked"
        for card_id, count in project_withheld_scenarios(root, key)
    ]
    plan = project_scenario_plan(root, key)
    if not plan:
        return problems
    outcomes = project_scenario_runs(root, key)
    for scenario in plan:
        names = [name for name in (scenario.get("verify"), scenario.get("key")) if name]
        records = [record for name in names for record in outcomes.get(name, [])]
        if any(record.get("status") == "succeeded" for record in records):
            continue
        label = scenario.get("verify") or scenario.get("key")
        card_id = scenario.get("card_id") or "?"
        if records:
            statuses = sorted({record.get("status") or "unknown" for record in records})
            problems.append(
                f"the work package scenario {label!r} (card {card_id}) has no succeeded scenario "
                f"run keyed by its @verify id; recorded attempts are {', '.join(statuses)}"
            )
        else:
            problems.append(
                f"the work package scenario {label!r} (card {card_id}) has no succeeded scenario "
                "run keyed by its @verify id"
            )
    return problems


def project_scope_coverage_problems(
    receipt: object, manifest: object, project_key: str
) -> list[str]:
    """Why a behavioural project claim is not proven by scope coverage.

    Mirrors verify-project.py's U3.1 mandate: every behavioural manifest (`evidence_class` not
    `document`, key not the recorded T15 exception) declares a `scope_coverage` check in its
    `[[check]]` table and its id in `gate_checks`, and the receipt carries that check passing.
    A project claim whose manifest the verifier would red on `scope-coverage-missing` is not
    PROVEN (#4290).
    """
    if not isinstance(manifest, dict):
        return []
    if str(project_key) in SCOPE_COVERAGE_EXCEPTIONS:
        return []
    declared = manifest.get("project") or {}
    if (
        isinstance(declared, dict)
        and str(declared.get("evidence_class") or "").strip().lower() == "document"
    ):
        return []
    manifest_checks = manifest.get("check") or []
    scope_entries = [
        check
        for check in manifest_checks
        if isinstance(check, dict)
        and str(check.get("check") or "").strip().lower() == "scope_coverage"
    ]
    if not scope_entries:
        return [
            f"the acceptance manifest declares no scope_coverage check; every behavioural "
            f"manifest requires one (verify-project scope-coverage-missing) for {project_key}"
        ]
    problems: list[str] = []
    gate_ids = [str(item) for item in (declared.get("gate_checks") or [])]
    scope_ids = [str(entry.get("id") or "") for entry in scope_entries]
    if not any(identifier in gate_ids for identifier in scope_ids if identifier):
        problems.append(
            "the scope_coverage check ("
            + ", ".join(identifier for identifier in scope_ids if identifier)
            + ") is not listed in the manifest's gate_checks, so the gate is not discharged by "
            "scope coverage"
        )
    checks = (
        [check for check in (receipt.get("checks") or []) if isinstance(check, dict)]
        if isinstance(receipt, dict)
        else []
    )
    passing = [
        check
        for check in checks
        if _check_kind(check) == "scope_coverage"
        and str(check.get("result")) == "pass"
        and str(check.get("id") or "") in scope_ids
    ]
    if not passing:
        problems.append(
            "the acceptance receipt carries no passing scope_coverage check for the declared "
            "scope_coverage check ("
            + ", ".join(identifier for identifier in scope_ids if identifier)
            + "); a behavioural project claim requires one"
        )
    return problems


def project_proof_problems(
    root: pathlib.Path,
    key: str,
    receipt: object,
    now: dt.datetime,
    window: int,
    *,
    require_snapshot: bool = True,
) -> list[str]:
    """Every reason a project claim is not PROVEN under the corrected receipt rule.

    Fail closed: a PROVEN project claim requires the installed design-pack snapshot (manifest,
    programme row, work.json and published outputs index) — without it freshness, closure truth
    and scenario runs cannot be checked and the claim is refused naming the missing snapshot.
    The receipt must then be green, behavioural (scenario run keyed by `@verify`, hashed live
    probe receipt, manifest-declared behavioural command receipt, or CI at the merge SHA) and
    fresh at the snapshot `git_sha`; the manifest must declare no open acceptance; closure truth
    must hold; and every declared scenario must have a succeeded scenario run.

    `require_snapshot=False` is the explicit opt-in for a bare checkout with no design pack: it
    skips ONLY the snapshot-absent refusal, and still validates the receipt basics, the manifest's
    open acceptance and the receipt's behavioural evidence. When the snapshot is installed the
    full check runs regardless.
    """
    problems: list[str] = []
    manifest: dict | None = None
    manifest_problem: str | None = None
    manifest_path = root / "acceptance" / "programme" / f"{key}.toml"
    if manifest_path.is_file():
        try:
            manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
        except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
            manifest_problem = f"the acceptance manifest is unreadable: {error}"
    snapshot_sha = snapshot_git_sha(root)
    missing_snapshot = [rel for rel in SNAPSHOT_FILES if not (root / rel).is_file()]
    snapshot_installed = snapshot_sha is not None and not missing_snapshot
    if not snapshot_installed:
        named = ", ".join(missing_snapshot) or "docs/design/data/manifest.json"
        if require_snapshot:
            problems.append(
                f"the design-pack snapshot is absent ({named}); a project claim is not PROVEN "
                "without the snapshot's commit freshness, closure truth and scenario runs"
            )
    basic = receipt_problem(receipt, key, now, window)
    if basic:
        problems.append(basic)
    if snapshot_installed:
        project_row = load_project_row(root, key)
        seed_row = load_seed_row(root, key)
        project_id = (
            str(project_row.get("id"))
            if isinstance(project_row, dict) and project_row.get("id")
            else None
        )
        approvals, decisions = load_work_records(root)
        reviews = load_closure_reviews(root, key, project_id)
    else:
        project_row = None
        seed_row = None
        project_id = None
        approvals, decisions = [], []
        reviews = []
    problems.extend(
        project_claim_problems(
            manifest=manifest,
            receipt_problem=manifest_problem,
            closure_reviews=reviews,
            approvals=approvals,
            decisions=decisions,
            project_id=project_id,
            project_row=project_row,
            seed_row=seed_row,
            require_manifest=manifest is None and manifest_problem is None,
            include_closure=snapshot_installed,
        )
    )
    if snapshot_installed:
        problems.extend(project_scenario_run_problems(root, key))
    problems.extend(
        receipt_behaviour_problems(
            receipt,
            snapshot_sha,
            manifest=manifest,
            root=root,
            project_key=key,
            require_snapshot=False,
        )
    )
    problems.extend(project_scope_coverage_problems(receipt, manifest, key))
    return problems


# --------------------------------------------------------------------------- readers


def parse_outputs_index(text: str) -> list[dict]:
    """Parse `window.CONVEYOR_OUTPUTS = {…};` into its outputs array (or [])."""
    code = re.sub(r"^\s*//.*$", "", text, flags=re.M)
    marker = "window.CONVEYOR_OUTPUTS"
    at = code.rfind(marker)
    if at == -1:
        return []
    equals = code.find("=", at)
    if equals == -1:
        return []
    body = code[equals + 1 :]
    end = body.rfind(";")
    if end != -1:
        body = body[:end]
    try:
        document = json.loads(body.strip())
    except json.JSONDecodeError:
        return []
    if isinstance(document, dict) and isinstance(document.get("outputs"), list):
        return document["outputs"]
    if isinstance(document, list):
        return document
    return []


def load_outputs_index(root: pathlib.Path) -> list[dict]:
    path = root / "docs" / "design" / "docs" / "outputs.js"
    if not path.is_file():
        return []
    try:
        return parse_outputs_index(path.read_text(encoding="utf-8"))
    except OSError:
        return []


def root_page_loader(root: pathlib.Path) -> Callable[[str], str | None]:
    """Load a published output page relative to the repo's design pack."""
    base = root / "docs" / "design"

    def load(path: str) -> str | None:
        if not path:
            return None
        candidates = (
            base / path,
            root / path,
            base / "docs" / pathlib.PurePosixPath(path).name,
        )
        for candidate in candidates:
            if candidate.is_file():
                try:
                    return candidate.read_text(encoding="utf-8")
                except OSError:
                    return None
        return None

    return load


def _project_row_in(root: pathlib.Path, relative: pathlib.Path, key: str) -> dict | None:
    path = root / relative
    if not path.is_file():
        return None
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError):
        return None
    for row in document.get("projects", []) if isinstance(document, dict) else []:
        if row.get("key") == key:
            return row
    return None


def load_project_row(root: pathlib.Path, key: str) -> dict | None:
    """The project row from the built snapshot, else the frozen seed."""
    return _project_row_in(
        root, pathlib.Path("docs") / "design" / "data" / "programme.json", key
    ) or _project_row_in(root, pathlib.Path("seed") / "programme.json", key)


def load_seed_row(root: pathlib.Path, key: str) -> dict | None:
    """The project row in the frozen seed (`seed/programme.json`)."""
    return _project_row_in(root, pathlib.Path("seed") / "programme.json", key)


def load_work_records(root: pathlib.Path) -> tuple[list[dict], list[dict]]:
    """The snapshot's approvals and approval decisions, when the pack is materialised."""
    path = root / "docs" / "design" / "data" / "work.json"
    if not path.is_file():
        return [], []
    try:
        document = json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError):
        return [], []
    if not isinstance(document, dict):
        return [], []
    return document.get("approvals") or [], document.get("approval_decisions") or []


def load_closure_reviews(
    root: pathlib.Path, key: str, project_id: str | None
) -> list[dict]:
    """The project's closure-review records from the built design pack."""
    return collect_closure_reviews(
        load_outputs_index(root), key, project_id, root_page_loader(root)
    )
