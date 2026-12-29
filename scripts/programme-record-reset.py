#!/usr/bin/env python3
"""Programme record reset (2026-12-25 remediation, unit U2) — plan, preflight, apply.

The 2026-12-25 remediation decision (R5) resets the programme record to what is proven:
the 16 closed tranches and the 2 authorised tranches return to `planned`; the closed
projects reopen except the one that clears the nine gates; the weak-evidence accepted WBS
nodes return to `open`; the orphan WBS phase nodes cancel; the BLOG-PROGRAMME/CODING-DRILL
tranche membership swap is fixed; the two probe rows are archived as non-programme; the
claims/closure/progress ledgers are regenerated and the freeze is recorded.

This runner does the first part of that reset through governed actions only:

  * PLAN (default, `--dry-run`): read the snapshot directory (`msp.json` required,
    `programme.json` for the project rows) and print the deterministic plan. No write.
  * PREFLIGHT: `--apply` refuses before the first write when the deployed registry does
    not register `tranches.reopen` (today it is not — PR #3780 lands it), when
    `--decision-ref` is not a published active `decision` document, or when any required
    `tranche.reopen` or approved `change` gate is missing.
  * REQUEST GATES (`--request-gates`): open the pending `tranche.reopen` gates and the
    `changes.request` gates a distinct approver decides. It never decides a gate.
  * APPLY (`--apply`): resumable; every act reads the live row first, skips what is already
    done, performs the write through `scripts/programme-record.py` (the deployed engine's
    action layer), reads the row back, and reports. Nothing here writes SQL.

Every write goes through `scripts/programme-record.py`; reads use its `--check` path for
read-only actions. `PROGRAMME_RECORD_CMD` (the harness's stub hook) is inherited by every
call, so the offline harness exercises the whole flow against a fake transport.

Usage:
    python3 scripts/programme-record-reset.py --snapshot DIR --dry-run
    python3 scripts/programme-record-reset.py --snapshot DIR --dry-run --json OUT
    python3 scripts/programme-record-reset.py --snapshot DIR --apply \
        --decision-ref UUID --evidence PATH [--json OUT]
    python3 scripts/programme-record-reset.py --snapshot DIR --request-gates \
        --decision-ref UUID --evidence PATH

Environment: the programme-record.py transport (CONVEYOR_SSH_KEY, CONVEYOR_HOST, or
PROGRAMME_RECORD_CMD for the harness stub), TENANT (default nonagentic).
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import uuid
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import tranche_reviews  # noqa: E402  (one R4 void predicate: shared with the conformance audit)

HARNESS = ROOT / "scripts" / "programme-record.py"
DEFAULT_PROGRAMME = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
REOPEN_ACTION = "tranches.reopen"
KEEP_DEFAULT = ("T15",)
UUID_RE = re.compile(
    r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", re.IGNORECASE
)
BARE_UUID_RE = re.compile(
    r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", re.IGNORECASE
)
APPROVE_CHANGE_RE = re.compile(
    r"^Approve change ([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\s*$"
)
REASON = (
    "2026-12-25 remediation reset (R5): the record returns to what is proven and the "
    "remediation sequence restarts at tranche 0"
)
SCOPE_WBS = "the weak-evidence accepted WBS nodes return to open (R5)"
SCOPE_PROJECT = "the closed project reopens for the remediation sequence (R5)"
COST_PROJECT = "the reopen cost is measured by the remediation baseline (R5)"
REASON_PROJECT = (
    "the 2026-12-25 remediation decision reopens the closed project unless it clears the "
    "nine gates"
)
WBS_OPEN_REASON = {
    "platform-narrative-evidence": "the accepted evidence is narrative, not a verifiable artefact",
    "tmp-evidence": "the accepted evidence is an ephemeral /tmp transcript",
    "p0-bare-uuid": "the accepted evidence carries a bare UUID, not an artefact",
}
PROBE_BLOCK = (
    "projects.archive accepts only closed projects; an active non-programme probe row cannot "
    "pass the closure gate, so no archive is attempted (engine surface gap, route to A4)"
)


class Stop(Exception):
    """A refusal that ends the run with a message (never a partial write)."""


def fail(message: str, code: int = 1) -> "NoReturn":  # noqa: F821
    print(f"FAILED: {message}", file=sys.stderr)
    raise SystemExit(code)


def quiet(message: str) -> None:
    print(f"  {message}")


# ── harness transport ────────────────────────────────────────────────────────────────────


def harness_read(action: str, payload: dict) -> Any:
    """One read-only action through `programme-record.py --check --quiet`."""
    command = [
        sys.executable, "-I", str(HARNESS), "--check", "--quiet",
        "--action", action, "--input", json.dumps(payload, separators=(",", ":")),
    ]
    completed = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if completed.returncode != 0:
        detail = (completed.stderr or completed.stdout).strip()[:500]
        raise Stop(f"read {action} failed: {detail}")
    try:
        return json.loads(completed.stdout)
    except ValueError as error:
        raise Stop(f"read {action} returned non-JSON: {error}") from error


def harness_write(
    action: str,
    payload: dict,
    evidence: str,
    *,
    read_action: str | None = None,
    read_input: dict | None = None,
    if_match: int | None = None,
    approval_id: str | None = None,
    read_match: list[str] | None = None,
    read_id_from_output: str | None = None,
) -> Any:
    """One write through `programme-record.py`, with its read-back; returns the write output."""
    command = [
        sys.executable, "-I", str(HARNESS),
        "--action", action,
        "--input", json.dumps(payload, separators=(",", ":")),
        "--evidence", evidence,
        "--quiet",
    ]
    if read_action:
        command += ["--read-action", read_action]
    if read_input is not None:
        command += ["--read-input", json.dumps(read_input, separators=(",", ":"))]
    if read_id_from_output:
        command += ["--read-id-from-output", read_id_from_output]
    for item in read_match or []:
        command += ["--read-match", item]
    if if_match is not None:
        command += ["--if-match", str(if_match)]
    if approval_id:
        command += ["--approval-id", approval_id]
    completed = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if completed.returncode != 0:
        detail = (completed.stderr or completed.stdout).strip()[:600]
        raise Stop(f"{action} refused: {detail}")
    try:
        return json.loads(completed.stdout)
    except ValueError as error:
        raise Stop(f"{action} returned non-JSON: {error}") from error


# ── snapshot loading ─────────────────────────────────────────────────────────────────────


def load_snapshot(directory: Path) -> dict[str, Any]:
    msp_path = directory / "msp.json"
    programme_path = directory / "programme.json"
    try:
        msp = json.loads(msp_path.read_text(encoding="utf-8"))
    except OSError as error:
        fail(f"--snapshot: cannot read {msp_path}: {error}")
    except ValueError as error:
        fail(f"--snapshot: {msp_path} is not JSON: {error}")
    if not isinstance(msp, dict) or not isinstance(msp.get("tranches"), list):
        fail(f"--snapshot: {msp_path} is not the design snapshot (no tranches list)")
    programme = None
    if programme_path.is_file():
        try:
            programme = json.loads(programme_path.read_text(encoding="utf-8"))
        except (OSError, ValueError) as error:
            fail(f"--snapshot: cannot read {programme_path}: {error}")
        if not isinstance(programme, dict) or not isinstance(programme.get("projects"), list):
            fail(f"--snapshot: {programme_path} carries no projects list")
    return {
        "msp": msp,
        "programme": programme,
        "source": {
            "msp_generated_at": msp.get("generated_at"),
            "msp_schema": msp.get("schema"),
            "programme_generated_at": (
                programme.get("generated_at") if isinstance(programme, dict) else None
            ),
        },
    }


def snapshot_projects(snap: dict[str, Any]) -> list[dict[str, Any]]:
    """Project rows: `programme.json` when present, else the msp hierarchy summary."""
    msp = snap["msp"]
    programme = snap["programme"]
    if isinstance(programme, dict):
        rows = []
        for project in programme.get("projects") or []:
            if not isinstance(project, dict):
                continue
            meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
            rows.append(
                {
                    "id": project.get("id"),
                    "key": project.get("key"),
                    "name": project.get("name"),
                    "status": project.get("status"),
                    "tranche_id": project.get("tranche_id"),
                    "programme_id": project.get("programme_id"),
                    "project_type_code": project.get("project_type_code"),
                    "meta": meta,
                }
            )
        return rows
    hierarchy = (msp.get("hierarchy") or {}).get("projects") or {}
    rows = []
    for ident, project in hierarchy.items():
        if not isinstance(project, dict):
            continue
        rows.append(
            {
                "id": project.get("id") or ident,
                "key": project.get("key"),
                "name": project.get("name"),
                "status": project.get("status"),
                "tranche_id": project.get("tranche_id"),
                "programme_id": project.get("programme_id"),
                "project_type_code": None,
                "meta": {},
            }
        )
    return rows


# ── plan ─────────────────────────────────────────────────────────────────────────────────


def _evidence_strings(node: dict) -> list[str]:
    """Every string an evidence entry carries, including dict entries' path/ref values."""
    evidence = node.get("evidence")
    items = [evidence] if isinstance(evidence, (str, dict)) else evidence
    if not isinstance(items, list):
        return []
    texts: list[str] = []
    for item in items:
        if isinstance(item, str):
            texts.append(item)
        elif isinstance(item, dict):
            texts.extend(value for value in item.values() if isinstance(value, str))
    return texts


def _has_narrative_evidence(node: dict) -> bool:
    """At least one evidence item is prose, not an artefact path (no `/`, not a dict)."""
    for item in node.get("evidence") or []:
        if isinstance(item, str) and "/" not in item:
            return True
    return False


def build_plan(snap: dict[str, Any], keep_keys: tuple[str, ...]) -> dict[str, Any]:
    msp = snap["msp"]
    projects = snapshot_projects(snap)
    by_id = {p["id"]: p for p in projects if p.get("id")}
    by_key = {p["key"]: p for p in projects if p.get("key")}
    key_by_id = {p["id"]: p.get("key") for p in projects if p.get("id")}

    tranches = sorted(
        (t for t in msp.get("tranches") or [] if isinstance(t, dict)),
        key=lambda t: (int(t.get("number") or 0), str(t.get("id"))),
    )
    tranche_number = {t.get("id"): t.get("number") for t in tranches}

    tranche_targets = [
        {
            "id": t.get("id"),
            "number": t.get("number"),
            "state": t.get("state"),
            "to_state": "planned",
            "action": REOPEN_ACTION,
        }
        for t in tranches
        if t.get("state") in ("closed", "authorised")
    ]

    projects_reopen = []
    for project in sorted(projects, key=lambda p: str(p.get("key"))):
        if project.get("status") != "closed" or project.get("key") in keep_keys:
            continue
        viability = (project.get("meta") or {}).get("viability")
        projects_reopen.append(
            {
                "id": project.get("id"),
                "key": project.get("key"),
                "status": "closed",
                "viability": viability,
                "needs_viability_meta": viability != "rework",
                "action": "projects.reopen",
            }
        )

    wbs_nodes = [n for n in msp.get("wbs_nodes") or [] if isinstance(n, dict)]
    known_project_ids = set(by_id)
    wbs_readjudicate = []
    wbs_orphan = []
    for node in sorted(wbs_nodes, key=lambda n: (str(n.get("project_id")), str(n.get("id")))):
        if node.get("status") == "accepted":
            key = key_by_id.get(node.get("project_id"))
            evidence = _evidence_strings(node)
            reason = None
            if node.get("kind") == "work_package" and key == "PLATFORM" and _has_narrative_evidence(node):
                reason = "platform-narrative-evidence"
            elif any(text.startswith("/tmp/") for text in evidence):
                reason = "tmp-evidence"
            elif (
                key == "P0"
                and node.get("kind") == "deliverable"
                and any(BARE_UUID_RE.match(text) for text in evidence)
            ):
                reason = "p0-bare-uuid"
            if reason:
                wbs_readjudicate.append(
                    {
                        "id": node.get("id"),
                        "project_key": key,
                        "project_id": node.get("project_id"),
                        "kind": node.get("kind"),
                        "title": node.get("title"),
                        "reason": reason,
                        "status": "accepted",
                        "target_status": "open",
                    }
                )
        if node.get("kind") == "phase" and node.get("project_id") not in known_project_ids:
            wbs_orphan.append(
                {
                    "id": node.get("id"),
                    "project_id": node.get("project_id"),
                    "title": node.get("title"),
                    "status": node.get("status"),
                    "target_status": "cancelled",
                    "action": "wbs.update",
                }
            )

    # membership: the stream_matrix cell each project is placed in vs the project row tranche
    membership: dict[str, tuple[str | None, str | None]] = {}
    matrix = msp.get("stream_matrix") or {}
    for cell in matrix.get("cells") or []:
        if not isinstance(cell, dict):
            continue
        for entry in cell.get("projects") or []:
            if isinstance(entry, dict) and entry.get("id"):
                membership[entry["id"]] = (cell.get("tranche_id"), cell.get("stream_id"))
    tranche_id_by_number = {
        int(t.get("number")): t.get("id")
        for t in tranches
        if t.get("number") is not None
    }
    membership_fix = []
    for project in sorted(projects, key=lambda p: str(p.get("key"))):
        ident = project.get("id")
        if ident not in membership:
            continue
        cell_tranche, stream_id = membership[ident]
        desired = project.get("tranche_id")
        if not desired:
            meta_tranche = (project.get("meta") or {}).get("tranche")
            if isinstance(meta_tranche, int):
                desired = tranche_id_by_number.get(meta_tranche)
        if desired and cell_tranche and desired != cell_tranche:
            membership_fix.append(
                {
                    "project_id": ident,
                    "key": project.get("key"),
                    "from_tranche_id": cell_tranche,
                    "from_tranche_number": tranche_number.get(cell_tranche),
                    "to_tranche_id": desired,
                    "to_tranche_number": tranche_number.get(desired),
                    "stream_id": stream_id,
                    "action": "programmes.project_assign",
                }
            )

    # non-programme rows: untranched rows; the probe rows are the ad-hoc start-card rows
    non_programme = []
    for project in sorted(projects, key=lambda p: str(p.get("key"))):
        if project.get("programme_id") is not None:
            continue
        meta = project.get("meta") or {}
        is_probe = bool(meta.get("start_card_id")) or str(project.get("key")).startswith(
            "PROCESS-FLOW-PROBE"
        )
        entry = {
            "id": project.get("id"),
            "key": project.get("key"),
            "status": project.get("status"),
            "project_type_code": project.get("project_type_code"),
            "probe": is_probe,
        }
        if is_probe:
            entry.update(
                {
                    "action": "projects.archive",
                    "blocked": PROBE_BLOCK,
                    "blocked_kind": "engine_surface",
                }
            )
        non_programme.append(entry)
    probe_rows = [row for row in non_programme if row["probe"]]

    # the reconstructed reviews (R4): tranches 0–13 recorded 2026-12-21, kept as history
    # (the predicate is shared with the conformance audit through scripts/ci/tranche_reviews.py)
    reviews_void = []
    for review in msp.get("tranche_reviews") or []:
        if not isinstance(review, dict):
            continue
        number = tranche_number.get(review.get("tranche_id"))
        recorded = str(review.get("reviewed_at") or "")
        if tranche_reviews.voided_by_reset_r4(number, recorded):
            reviews_void.append(
                {
                    "id": review.get("id"),
                    "tranche_id": review.get("tranche_id"),
                    "tranche_number": number,
                    "decision": review.get("decision"),
                    "reviewed_at": recorded,
                    "void_by": "2026-12-25 remediation decision R4 (kept as history)",
                }
            )

    plan = {
        "schema": "programme-record-reset-plan/v1",
        "source": snap["source"],
        "counts": {
            "tranches": len(tranche_targets),
            "projects_reopen": len(projects_reopen),
            "wbs_readjudicate": len(wbs_readjudicate),
            "wbs_orphan_cancel": len(wbs_orphan),
            "membership_fix": len(membership_fix),
            "probe_rows": len(probe_rows),
            "reviews_void": len(reviews_void),
        },
        "tranches": tranche_targets,
        "projects_reopen": projects_reopen,
        "wbs_readjudicate": wbs_readjudicate,
        "wbs_orphan_cancel": wbs_orphan,
        "membership_fix": membership_fix,
        "non_programme_rows": non_programme,
        "probe_rows_blocked": probe_rows,
        "reviews_void": reviews_void,
    }
    return plan


# ── live reads ───────────────────────────────────────────────────────────────────────────


def live_action_names() -> set[str]:
    payload = harness_read("actions.list", {})
    actions = payload.get("actions") if isinstance(payload, dict) else None
    if not isinstance(actions, list):
        raise Stop("actions.list returned no actions list")
    return {a.get("name") for a in actions if isinstance(a, dict) and a.get("name")}


def live_document(document_id: str) -> dict:
    payload = harness_read("documents.get", {"id": document_id})
    row = payload.get("document") if isinstance(payload, dict) and "document" in payload else payload
    if not isinstance(row, dict):
        raise Stop(f"documents.get {document_id} returned no document")
    return row


def live_approvals(status: str | None = None, project_id: str | None = None) -> list[dict]:
    """Every approval row for the filter, paging the cursor."""
    rows: list[dict] = []
    cursor: str | None = None
    for _ in range(200):  # bounded paging guard
        payload: dict[str, Any] = {"limit": 200}
        if status:
            payload["status"] = status
        if project_id:
            payload["project_id"] = project_id
        if cursor:
            payload["cursor"] = cursor
        page = harness_read("approvals.list", payload)
        if not isinstance(page, dict):
            raise Stop("approvals.list returned an unexpected payload")
        rows.extend(item for item in page.get("items") or [] if isinstance(item, dict))
        cursor = page.get("next_cursor")
        if not cursor:
            break
    return rows


def live_tranches(programme_id: str) -> dict[str, dict]:
    payload = harness_read("tranches.list", {"programme_id": programme_id})
    rows = payload.get("items") if isinstance(payload, dict) else None
    if not isinstance(rows, list):
        raise Stop("tranches.list returned no items")
    return {str(row.get("id")): row for row in rows if isinstance(row, dict)}


def live_project(project_id: str) -> dict:
    payload = harness_read("projects.get", {"id": project_id})
    row = payload.get("project") if isinstance(payload, dict) and "project" in payload else payload
    if not isinstance(row, dict):
        raise Stop(f"projects.get {project_id} returned no project")
    return row


def live_wbs(node_id: str) -> dict:
    payload = harness_read("wbs.get", {"id": node_id})
    row = payload.get("node") if isinstance(payload, dict) and "node" in payload else payload
    if not isinstance(row, dict) or not row.get("id"):
        row = payload if isinstance(payload, dict) else {}
    if not row.get("id"):
        raise Stop(f"wbs.get {node_id} returned no node")
    return row


def live_baseline(project_id: str, kind: str = "scope") -> dict | None:
    payload = harness_read("baselines.list", {"project_id": project_id})
    rows = payload.get("items") if isinstance(payload, dict) else []
    approved = [
        row
        for row in rows or []
        if isinstance(row, dict)
        and str(row.get("kind") or "scope") == kind
        and row.get("approved_by")
    ]
    if not approved:
        return None
    approved.sort(key=lambda row: str(row.get("taken_at") or row.get("created_at") or ""))
    return approved[-1]


# ── preflight ────────────────────────────────────────────────────────────────────────────


def preflight(
    plan: dict[str, Any],
    *,
    decision_ref: str | None,
    require_gates: bool,
) -> dict[str, Any]:
    """Check the surface and the gates BEFORE any write; return what was discovered."""
    names = live_action_names()
    reopen_live = REOPEN_ACTION in names
    report: dict[str, Any] = {
        "registry": {"actions": len(names), REOPEN_ACTION: reopen_live},
        "decision": None,
        "tranche_gates": {},
        "change_gates": {},
        "missing": [],
    }
    if decision_ref:
        if not UUID_RE.match(decision_ref):
            report["missing"].append(f"decision_ref {decision_ref!r} is not a UUID")
        else:
            try:
                document = live_document(decision_ref)
            except Stop as error:
                report["missing"].append(
                    f"decision_ref {decision_ref} does not resolve to a published decision "
                    f"document: {error}"
                )
            else:
                ok = (
                    str(document.get("id")) == decision_ref
                    and document.get("status") == "active"
                    and document.get("category") == "decision"
                    and bool(document.get("published_at"))
                )
                report["decision"] = {
                    "id": document.get("id"),
                    "title": document.get("title"),
                    "status": document.get("status"),
                    "category": document.get("category"),
                    "published_at": document.get("published_at"),
                    "valid": ok,
                }
                if not ok:
                    report["missing"].append(
                        "decision_ref is not an active published `decision` document"
                    )
    if require_gates and not reopen_live:
        report["missing"].append(
            f"{REOPEN_ACTION} is not registered in the deployed action registry — PR #3780 "
            "(branch issue/3330-rework-pin-refresh) lands it; no reset write was attempted"
        )

    if require_gates:
        approved = live_approvals(status="approved")
        by_tranche: dict[str, dict] = {}
        for row in approved:
            if row.get("gate") == "tranche.reopen" and row.get("status") == "approved":
                target = str(row.get("target") or "")
                if target:
                    by_tranche[target] = row
        missing_tranches = []
        for tranche in plan["tranches"]:
            row = by_tranche.get(tranche["id"])
            if row is None:
                missing_tranches.append(tranche["id"])
            else:
                report["tranche_gates"][tranche["id"]] = row.get("id")
        if missing_tranches:
            report["missing"].append(
                "no approved `tranche.reopen` gate naming tranche(s): "
                + ", ".join(missing_tranches)
            )

        # the WBS re-adjudication needs an approved `change` for a project with a baseline
        for project_id in sorted({n["project_id"] for n in plan["wbs_readjudicate"]}):
            baseline = live_baseline(project_id)
            if baseline is None:
                report["change_gates"][project_id] = None
                continue
            rows = live_approvals(project_id=project_id)
            change_id = None
            baseline_id = str(baseline.get("id"))
            for row in rows:
                if row.get("gate") != "change" or row.get("status") != "approved":
                    continue
                matches = APPROVE_CHANGE_RE.match(str(row.get("description") or ""))
                if not matches:
                    continue
                candidate = matches.group(1)
                try:
                    change_row = harness_read("registers.get", {"id": candidate})
                except Stop:
                    continue
                row_value = (
                    change_row.get("item") if isinstance(change_row, dict) and "item" in change_row else change_row
                )
                if not isinstance(row_value, dict):
                    continue
                if str(row_value.get("baseline_ref")) != baseline_id:
                    continue
                if str(row_value.get("kind")) != "change":
                    continue
                change_id = candidate
                break
            if change_id is None:
                report["missing"].append(
                    f"project {project_id} holds an approved scope baseline {baseline_id} but no "
                    "approved `change` gate authorises the WBS re-adjudication (run --request-gates)"
                )
            else:
                report["change_gates"][project_id] = change_id
    return report


# ── apply ────────────────────────────────────────────────────────────────────────────────


def apply_plan(
    plan: dict[str, Any],
    gates: dict[str, Any],
    *,
    evidence: str,
    decision_ref: str,
    programme_id: str,
) -> dict[str, Any]:
    acts: list[dict[str, Any]] = []

    def record(action: str, target: str, status: str, detail: str = "") -> None:
        acts.append({"action": action, "target": target, "status": status, "detail": detail})
        quiet(f"{action} {target}: {status}{(' — ' + detail) if detail else ''}")

    # 1. membership swap fix
    live_membership: dict[str, str] = {}
    matrix = harness_read("programmes.stream_matrix", {"programme_id": programme_id})
    for cell in (matrix or {}).get("cells") or []:
        if not isinstance(cell, dict):
            continue
        for entry in cell.get("projects") or []:
            if isinstance(entry, dict) and entry.get("id"):
                live_membership[entry["id"]] = str(cell.get("tranche_id"))
    for fix in plan["membership_fix"]:
        if live_membership.get(fix["project_id"]) == fix["to_tranche_id"]:
            record(
                "programmes.project_assign",
                f"{fix['key']} -> tranche {fix['to_tranche_number']}",
                "skipped",
                "membership already matches the project row",
            )
            continue
        payload = {
            "project_id": fix["project_id"],
            "stream_id": fix["stream_id"],
            "tranche_id": fix["to_tranche_id"],
        }
        output = harness_write(
            "programmes.project_assign",
            payload,
            evidence,
            read_action="programmes.stream_matrix",
            read_input={"programme_id": programme_id},
        )
        tranche_echo = (output or {}).get("tranche") if isinstance(output, dict) else None
        echoed = json.dumps(output or {})
        ok = fix["to_tranche_id"] in echoed and fix["project_id"] in echoed
        record(
            "programmes.project_assign",
            f"{fix['key']} -> tranche {fix['to_tranche_number']}",
            "applied" if ok else "applied-unverified",
            "reread matrix" if ok else f"assignment echo did not name the target tranche: {echoed[:200]}",
        )
        if not ok:
            raise Stop(f"membership fix for {fix['key']} did not echo the target tranche")

    # 2. tranches
    programme_id = programme_id or DEFAULT_PROGRAMME
    current = live_tranches(programme_id)
    for tranche in plan["tranches"]:
        ident = tranche["id"]
        row = current.get(ident)
        if row is None:
            raise Stop(f"tranche {ident} is not in tranches.list")
        if row.get("state") == "planned":
            record(REOPEN_ACTION, f"tranche {tranche['number']}", "skipped", "already planned")
            continue
        if row.get("state") not in ("closed", "authorised"):
            raise Stop(
                f"tranche {tranche['number']} is {row.get('state')}; the reset cannot reopen it"
            )
        approval_id = gates["tranche_gates"].get(ident)
        if not approval_id:
            raise Stop(f"tranche {tranche['number']} has no approved tranche.reopen gate")
        payload = {
            "tranche_id": ident,
            "approval_id": approval_id,
            "to_state": "planned",
            "reason": REASON,
            "decision_ref": decision_ref,
        }
        harness_write(
            REOPEN_ACTION,
            payload,
            evidence,
            read_action="tranches.list",
            read_input={"programme_id": programme_id},
            read_match=[f"id={ident}", "state=planned"],
            approval_id=approval_id,
        )
        after = live_tranches(programme_id).get(ident) or {}
        if after.get("state") != "planned":
            raise Stop(f"tranches.reopen {ident} read back {after.get('state')}, not planned")
        record(REOPEN_ACTION, f"tranche {tranche['number']}", "applied", "state planned")
        if int(tranche.get("number") or 0) == 0:
            record(REOPEN_ACTION, "tranche 0", "planned", "not authorised until A4 accepts the baseline")

    # 3. projects reopen
    for project in plan["projects_reopen"]:
        ident = project["id"]
        row = live_project(ident)
        if row.get("status") == "active":
            record("projects.reopen", project["key"], "skipped", "already active")
            continue
        if row.get("status") != "closed":
            record("projects.reopen", project["key"], "skipped", f"status {row.get('status')}")
            continue
        meta = row.get("meta") if isinstance(row.get("meta"), dict) else {}
        version = row.get("version")
        if meta.get("viability") != "rework":
            harness_write(
                "projects.programme_meta",
                {"id": ident, "meta": {"viability": "rework"}},
                evidence,
                read_action="projects.get",
                read_input={"id": ident},
                if_match=version,
            )
            row = live_project(ident)
            version = row.get("version")
            record("projects.programme_meta", project["key"], "applied", "viability rework")
        harness_write(
            "projects.reopen",
            {
                "id": ident,
                "reason": REASON_PROJECT,
                "decision_ref": decision_ref,
                "cost": COST_PROJECT,
                "scope": SCOPE_PROJECT,
            },
            evidence,
            read_action="projects.get",
            read_input={"id": ident},
        )
        after = live_project(ident)
        if after.get("status") != "active":
            raise Stop(f"projects.reopen {project['key']} read back {after.get('status')}")
        record("projects.reopen", project["key"], "applied", "status active")

    # 4. WBS re-adjudication (accepted -> open)
    for node in plan["wbs_readjudicate"]:
        ident = node["id"]
        current_node = live_wbs(ident)
        if current_node.get("status") == "open":
            record("wbs.update", ident, "skipped", "already open")
            continue
        if current_node.get("status") != "accepted":
            record("wbs.update", ident, "skipped", f"status {current_node.get('status')}")
            continue
        payload: dict[str, Any] = {"id": ident, "status": "open"}
        change_id = gates["change_gates"].get(node["project_id"])
        if change_id:
            payload["change_id"] = change_id
        harness_write(
            "wbs.update",
            payload,
            evidence,
            read_action="wbs.get",
            read_input={"id": ident},
            if_match=current_node.get("version"),
        )
        after = live_wbs(ident)
        if after.get("status") != "open":
            raise Stop(f"wbs.update {ident} read back {after.get('status')}, not open")
        record(
            "wbs.update",
            f"{node['project_key']}/{ident[:8]} ({node['reason']})",
            "applied",
            "status open",
        )

    # 5. orphan phase nodes -> cancelled
    for node in plan["wbs_orphan_cancel"]:
        ident = node["id"]
        current_node = live_wbs(ident)
        if current_node.get("status") == "cancelled":
            record("wbs.update", ident, "skipped", "already cancelled")
            continue
        harness_write(
            "wbs.update",
            {"id": ident, "status": "cancelled"},
            evidence,
            read_action="wbs.get",
            read_input={"id": ident},
            if_match=current_node.get("version"),
        )
        after = live_wbs(ident)
        if after.get("status") != "cancelled":
            raise Stop(f"wbs.update {ident} read back {after.get('status')}, not cancelled")
        record("wbs.update", f"orphan phase {ident[:8]}", "applied", "status cancelled")

    # 6. probe rows: reported, never forced
    for row in plan["probe_rows_blocked"]:
        record("projects.archive", row["key"], "blocked", PROBE_BLOCK)

    return {"schema": "programme-record-reset-apply/v1", "acts": acts}


# ── request gates ────────────────────────────────────────────────────────────────────────


def request_gates(
    plan: dict[str, Any],
    *,
    evidence: str,
    decision_ref: str,
    programme_id: str,
) -> dict[str, Any]:
    """Open the pending gates a distinct approver decides; never decides one."""
    requested: list[dict[str, Any]] = []
    approved = live_approvals(status="approved")
    pending = live_approvals(status="pending")
    approved_tranche = {
        str(row.get("target")) for row in approved if row.get("gate") == "tranche.reopen"
    }
    pending_tranche = {
        str(row.get("target")) for row in pending if row.get("gate") == "tranche.reopen"
    }
    for tranche in plan["tranches"]:
        ident = tranche["id"]
        if ident in approved_tranche:
            requested.append({"tranche": ident, "status": "already-approved"})
            continue
        if ident in pending_tranche:
            requested.append({"tranche": ident, "status": "already-pending"})
            continue
        # The gate carries a literal target only: `tranches.reopen` declares no
        # `approval_target`, and `approvals.request` refuses a gate opened `for an action`
        # when the action names no approval target (crates/actions/src/control/approvals.rs
        # `resolve_request_target`) or when `action != gate`.
        payload = {
            "gate": "tranche.reopen",
            "kind": "gate",
            "target": ident,
            "description": (
                f"Request the tranche.reopen gate for tranche {tranche['number']} under the "
                "2026-12-25 remediation reset (R5); decision {decision_ref}"
            ),
        }
        output = harness_write(
            "approvals.request",
            payload,
            evidence,
            read_action="approvals.list",
            read_input={"status": "pending"},
            read_id_from_output="id",
        )
        requested.append(
            {
                "tranche": ident,
                "number": tranche["number"],
                "status": "requested",
                "approval_id": output.get("id") if isinstance(output, dict) else None,
            }
        )
    # change requests for the WBS projects holding an approved scope baseline
    for project_id in sorted({n["project_id"] for n in plan["wbs_readjudicate"]}):
        baseline = live_baseline(project_id)
        if baseline is None:
            requested.append({"project": project_id, "status": "no-approved-baseline"})
            continue
        baseline_id = str(baseline.get("id"))
        rows = live_approvals(project_id=project_id)
        has_change = False
        for row in rows:
            if row.get("gate") != "change" or row.get("status") not in ("approved", "pending"):
                continue
            matches = APPROVE_CHANGE_RE.match(str(row.get("description") or ""))
            if not matches:
                continue
            try:
                change_row = harness_read("registers.get", {"id": matches.group(1)})
            except Stop:
                continue
            value = (
                change_row.get("item")
                if isinstance(change_row, dict) and "item" in change_row
                else change_row
            )
            if (
                isinstance(value, dict)
                and str(value.get("baseline_ref")) == baseline_id
                and str(value.get("kind")) == "change"
            ):
                has_change = True
                break
        if has_change:
            requested.append({"project": project_id, "status": "change-present"})
            continue
        created = harness_write(
            "changes.request",
            {
                "project_id": project_id,
                "baseline_id": baseline_id,
                "title": "2026-12-25 remediation reset — WBS re-adjudication",
                "body": (
                    "The 2026-12-25 remediation decision R5 returns the weak-evidence accepted "
                    "WBS nodes to open. This change authorises those WBS edits against the "
                    "project's frozen scope baseline."
                ),
                "impact": {"scope": SCOPE_WBS},
            },
            evidence,
            read_action="registers.get",
            read_id_from_output="change_id",
        )
        requested.append(
            {
                "project": project_id,
                "status": "requested",
                "change_id": created.get("change_id") if isinstance(created, dict) else None,
                "approval_id": created.get("approval_id") if isinstance(created, dict) else None,
            }
        )
    return {"schema": "programme-record-reset-request-gates/v1", "requested": requested}


# ── main ─────────────────────────────────────────────────────────────────────────────────


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Plan, preflight and apply the 2026-12-25 programme record reset (U2).",
    )
    parser.add_argument("--snapshot", metavar="DIR", required=True,
                        help="snapshot directory carrying msp.json (and programme.json)")
    parser.add_argument("--programme-id", default=DEFAULT_PROGRAMME)
    parser.add_argument("--keep", action="append", default=None,
                        help="project key not reopened (repeatable; default T15)")
    parser.add_argument("--decision-ref", metavar="UUID",
                        help="the published 2026-12-25 decision document id")
    parser.add_argument("--evidence", metavar="PATH",
                        help="evidence file for the writes (required for --apply/--request-gates)")
    parser.add_argument("--dry-run", action="store_true", help="print the plan; write nothing (default)")
    parser.add_argument("--apply", action="store_true", help="execute the reset acts")
    parser.add_argument("--request-gates", action="store_true",
                        help="open pending tranche.reopen / change gates for an approver")
    parser.add_argument("--json", metavar="PATH", help="write the plan or receipt JSON here")
    args = parser.parse_args(argv)

    if args.apply and args.request_gates:
        fail("--apply and --request-gates are exclusive", 2)
    apply = args.apply and not args.dry_run
    request = args.request_gates and not args.dry_run

    if (apply or request) and not args.evidence:
        fail("--apply/--request-gates requires --evidence PATH", 2)
    if apply and not args.decision_ref:
        fail("--apply requires --decision-ref UUID (the published decision document)", 2)
    if request and not args.decision_ref:
        fail("--request-gates requires --decision-ref UUID", 2)
    if args.evidence and not Path(args.evidence).is_file():
        fail(f"--evidence path does not exist: {args.evidence}", 2)
    if args.decision_ref and not UUID_RE.match(args.decision_ref):
        fail("--decision-ref must be a UUID", 2)

    snap = load_snapshot(Path(args.snapshot))
    keep = tuple(args.keep) if args.keep else KEEP_DEFAULT
    plan = build_plan(snap, keep)

    try:
        if apply:
            gates = preflight(plan, decision_ref=args.decision_ref, require_gates=True)
            if gates["missing"]:
                raise Stop("preflight refused (no write invoked): " + "; ".join(gates["missing"]))
            result = apply_plan(
                plan,
                gates,
                evidence=args.evidence,
                decision_ref=args.decision_ref,
                programme_id=args.programme_id,
            )
            result["preflight"] = gates
        elif request:
            gates = preflight(plan, decision_ref=args.decision_ref, require_gates=False)
            if gates["missing"]:
                raise Stop("preflight refused: " + "; ".join(gates["missing"]))
            result = request_gates(
                plan,
                evidence=args.evidence,
                decision_ref=args.decision_ref,
                programme_id=args.programme_id,
            )
            result["preflight"] = gates
        else:
            gates = preflight(plan, decision_ref=args.decision_ref, require_gates=False)
            result = dict(plan)
            result["mode"] = "dry-run"
            result["preflight"] = gates
            blocked = list(gates["missing"])
            if not gates["registry"].get(REOPEN_ACTION):
                blocked.insert(
                    0,
                    f"{REOPEN_ACTION} is not registered in the deployed action registry — "
                    "PR #3780 lands it; the apply waits on it",
                )
            result["blocked"] = blocked
    except Stop as error:
        fail(str(error))

    text = json.dumps(result, indent=1, sort_keys=True)
    if args.json:
        Path(args.json).write_text(text + "\n", encoding="utf-8")
    print(text)
    if apply or request:
        return 0
    # dry run: a blocked apply is reported, but the plan itself is the deliverable
    return 0


if __name__ == "__main__":
    sys.exit(main())
