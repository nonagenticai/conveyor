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
   carries at least one behavioural check (a command receipt with exit 0 at the receipt's
   snapshot commit, a scenario run keyed by `@verify` id, a live probe receipt, or CI at the
   merge SHA); snapshot/file-shape checks alone prove only the record's shape. A receipt is
   fresh only at the installed snapshot `git_sha`; an older receipt is stale, not green.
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
import importlib.util
import json
import pathlib
import re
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


def _is_none_text(text: str) -> bool:
    cleaned = _plain(text)
    return not cleaned or bool(NONE_STATEMENT_RE.match(cleaned))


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


def _section(source: str, heading: str) -> str | None:
    body = _CLOSURE.extract_section(source, heading)
    if body is not None:
        return body
    return _markdown_section(source, heading)


def closure_review_open_items(source: str | None) -> list[str] | None:
    """The `Open items` items of a closure review page, or None when the section is absent.

    An empty section or an explicit no-open-items statement (`None.`, `None recorded`,
    `no open items`, case-insensitive, optional trailing period) is zero items. The HTML
    section extraction is `scripts/closure-open-items.py`'s.
    """
    if source is None:
        return None
    html_body = _CLOSURE.extract_section(source, "Open items")
    if html_body is not None:
        if _is_none_text(html_body):
            return []
        items = [item for item in _CLOSURE.extract_items(html_body) if item]
        if items and all(_is_none_text(item) for item in items):
            return []
        return items
    markdown = _markdown_section(source, "Open items")
    if markdown is None:
        return None
    if _is_none_text(markdown):
        return []
    items: list[str] = []
    for line in markdown.splitlines():
        line = line.strip()
        if not line or line.startswith("<!--"):
            continue
        line = re.sub(r"^(?:[-*+]|\d+[.)])\s+", "", line).strip()
        if line:
            items.append(_plain(line))
    items = [item for item in items if item]
    if items and all(_is_none_text(item) for item in items):
        return []
    return items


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

# A check that proves behaviour rather than the shape of the record. A `command` check is a
# command receipt at the receipt's snapshot commit; the others name a scenario run keyed by
# `@verify` id, a live probe receipt, or CI at the merge SHA.
BEHAVIOURAL_CHECK_KINDS = (
    "command",
    "scenario",
    "scenario_run",
    "live_probe",
    "probe",
    "ci_evidence_pin",
    "ci",
    "scope_coverage",
)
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


def _check_kind(check: dict) -> str:
    return str(check.get("kind") or check.get("check") or "").strip().lower()


def _check_field(check: dict, name: str) -> object:
    if name in check:
        return check.get(name)
    detail = check.get("detail")
    if isinstance(detail, dict):
        return detail.get(name)
    return None


def behavioural_check_problem(check: object) -> str | None:
    """Why one receipt check proves no behaviour, or None when it does.

    A `command` check is behavioural only with `result == pass` and `exit == 0` — a command
    receipt at the commit. A `scenario`/`scenario_run`, `live_probe`/`probe`, `ci_evidence_pin`
    or `ci` check is behavioural with `result == pass`; a `ci` check, when it names a head/commit
    or run id, must carry its 40-hex commit and a passing conclusion.
    """
    if not isinstance(check, dict):
        return "a check is not an object"
    kind = _check_kind(check)
    identifier = str(check.get("id") or "?")
    if kind in FILE_SHAPE_CHECK_KINDS:
        return (
            f"check {identifier} is a file-shape/file-existence check; file existence proves "
            "a file, not the behaviour the claim asserts"
        )
    if kind not in BEHAVIOURAL_CHECK_KINDS:
        return f"check {identifier} is {kind or 'untyped'}, not a behavioural check"
    if str(check.get("result")) != "pass":
        return f"behavioural check {identifier} did not pass (result {check.get('result')!r})"
    if kind == "command":
        if not str(check.get("command") or "").strip():
            return f"command check {identifier} names no command"
        exit_code = check.get("exit")
        if exit_code != 0:
            return f"command check {identifier} exited {exit_code!r}, not 0"
        return None
    if kind in ("ci", "ci_evidence_pin"):
        commit = str(_check_field(check, "head_sha") or _check_field(check, "commit") or "")
        run_id = str(_check_field(check, "run_id") or "")
        if commit or run_id:
            if not HEX40.match(commit):
                return (
                    f"CI check {identifier} names no 40-hex merge SHA "
                    f"(got {commit or None!r})"
                )
            if not run_id:
                return f"CI check {identifier} names no run id"
            conclusion = str(
                _check_field(check, "conclusion") or _check_field(check, "verdict") or "success"
            ).lower()
            if conclusion not in ("success", "passed", "pass"):
                return f"CI check {identifier} conclusion is {conclusion!r}, not success"
        exit_code = check.get("exit")
        if exit_code is not None and exit_code != 0:
            return f"CI check {identifier} exited {exit_code!r}, not 0"
        return None
    return None


def receipt_behaviour_problems(
    receipt: object, snapshot_sha: str | None = None
) -> list[str]:
    """Why a receipt proves no behaviour or is stale, or [] when it is behavioural proof.

    Reads the checks only: a receipt must carry at least one behavioural check, may not rely on
    a file-shape/file-existence check, and must name the installed snapshot's `git_sha` when a
    snapshot is installed (an older receipt is stale, not green).
    """
    if not isinstance(receipt, dict):
        return ["the acceptance receipt is not a JSON object"]
    problems: list[str] = []
    checks = [check for check in (receipt.get("checks") or []) if isinstance(check, dict)]
    shape_checks = [check for check in checks if _check_kind(check) in FILE_SHAPE_CHECK_KINDS]
    if shape_checks:
        first = str(shape_checks[0].get("id") or shape_checks[0].get("check") or "?")
        problems.append(
            f"the receipt check {first} is a file-shape/file-existence check; a file's "
            "existence proves a file, not the behaviour a claim asserts"
        )
    behavioural = []
    for check in checks:
        if _check_kind(check) not in BEHAVIOURAL_CHECK_KINDS:
            continue
        problem = behavioural_check_problem(check)
        if problem is None:
            behavioural.append(check)
        else:
            problems.append(problem)
    if not behavioural:
        problems.append(
            "the acceptance receipt carries no behavioural check (a scenario run keyed by "
            "@verify, a live probe receipt, a command receipt at the commit, or CI at the merge "
            "SHA); snapshot/file-shape checks prove only the record's shape"
        )
    if snapshot_sha:
        snapshot = receipt.get("snapshot")
        recorded = snapshot.get("git_sha") if isinstance(snapshot, dict) else None
        if recorded != snapshot_sha:
            problems.append(
                f"the acceptance receipt is stale: it names snapshot {recorded or 'none'}, the "
                f"installed snapshot is {snapshot_sha}; a receipt proves only at the snapshot "
                "git_sha"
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
    project_id = str(project_row.get("id")) if isinstance(project_row, dict) and project_row.get("id") else None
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
    project_id = str(project_row.get("id")) if isinstance(project_row, dict) and project_row.get("id") else None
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
    plan = project_scenario_plan(root, key)
    if not plan:
        return []
    outcomes = project_scenario_runs(root, key)
    problems: list[str] = []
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


def project_proof_problems(
    root: pathlib.Path,
    key: str,
    receipt: object,
    now: dt.datetime,
    window: int,
) -> list[str]:
    """Every reason a project claim is not PROVEN under the corrected receipt rule.

    The receipt must be green (`receipt_problem`), behavioural (at least one command receipt,
    scenario run, live probe or CI check at the merge SHA) and fresh at the installed snapshot
    `git_sha`; the manifest must declare no open acceptance; closure truth must hold when the
    snapshot's outputs index is installed; and every declared scenario must have a succeeded
    scenario run keyed by its `@verify` id.
    """
    problems: list[str] = []
    basic = receipt_problem(receipt, key, now, window)
    if basic:
        problems.append(basic)
    problems.extend(receipt_behaviour_problems(receipt, snapshot_git_sha(root)))
    manifest: dict | None = None
    manifest_problem: str | None = None
    manifest_path = root / "acceptance" / "programme" / f"{key}.toml"
    if manifest_path.is_file():
        try:
            manifest = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
        except (OSError, UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
            manifest_problem = f"the acceptance manifest is unreadable: {error}"
    # The live snapshot's project row and closure record are gate inputs only when the pack is
    # installed: a bare checkout carries the frozen seed (older statuses) and no outputs index,
    # so the probe cannot judge status-pin or closure truth there and must not misread them.
    snapshot_installed = (
        root / "docs" / "design" / "data" / "programme.json"
    ).is_file()
    project_row = load_project_row(root, key) if snapshot_installed else None
    seed_row = load_seed_row(root, key) if snapshot_installed else None
    project_id = (
        str(project_row.get("id"))
        if isinstance(project_row, dict) and project_row.get("id")
        else None
    )
    approvals, decisions = load_work_records(root)
    reviews = load_closure_reviews(root, key, project_id)
    closure_available = snapshot_installed and (
        root / "docs" / "design" / "docs" / "outputs.js"
    ).is_file()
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
            include_closure=closure_available,
        )
    )
    problems.extend(project_scenario_run_problems(root, key))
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
