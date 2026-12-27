#!/usr/bin/env python3
"""Programme re-baseline recorder (remediation A4) — plan, preflight, request gates, apply.

The A4 unit of the 2026-12-25 remediation plan accepts and records the re-baseline derived in
A1-A3.  This runner prepares and applies the governed recording of the A3 remediation plan
(`docs/plans/architecture/a3-remediation-plan.json`, schema `conveyor-remediation-plan/v1`)
through the deployed engine's action layer (`scripts/programme-record.py`), and only after the
owner's acceptance is recorded as a published `decision` document.  It NEVER invents an owner
acceptance, a gate decision or an approval row.

Modes:

  * PLAN (default, `--dry-run`): read the A3 plan JSON (and the committed 2026-12-25 snapshot
    extract / A2 trace matrix when present) and print the deterministic A4 recording plan —
    projects re-baselined (tranche, ADM phase, output class, typed `needs` depends_on), tranches
    0-13 re-baselined in place and old rows beyond the plan recorded as superseded history, the
    80 architecture contract requests, the WBS skeleton (phases / work packages / deliverables
    and typed needs edges), the 80 scope baselines, the benefit profile updates and links, the
    archive-routed untranched rows, and the tranche-0 authorisation — plus every precise gap
    (missing action or unmet prerequisite).  No transport call.
  * PREFLIGHT (`--preflight --decision-ref UUID`): read the live registry, the decision
    document, the tranches, approvals and programme baselines; exit non-zero naming every
    missing item BEFORE any write.  `--apply` refuses to start while any item is missing.
  * REQUEST GATES (`--request-gates --decision-ref UUID --evidence PATH`): open the pending
    `tranche.reopen` gates a distinct approver decides; never decides a gate.
  * APPLY (`--apply --decision-ref UUID --evidence PATH`): resumable; every act reads the live
    row first, skips what is already done, writes only through `scripts/programme-record.py`
    with its read-back, and reports blocked acts with no doomed write.

The action surface gaps measured against `origin/main@b8db0b8b0d` and PR #3780 are reported
precisely (see `--dry-run` `gaps` and `docs/plans/procedures/programme-rebaseline-record.md`):

  * `tranches.reopen` is not registered on main (PR #3780 / issue #3728);
  * after the U2 reset a `planned` genesis tranche cannot be authorised — `reopen_tranche_tx`
    accepts only `closed`/`authorised` and `tranches.authorise` needs a `continue` review of
    tranche -1;
  * `projects.archive` accepts only `closed`, so an active untranched row cannot be archived;
  * no governed action creates WBS-to-WBS `needs` edges (the 3,155 skeleton edges);
  * no governed action records the 4 programme-definition `jobs` (seed-only);
  * `projects.baseline` needs an approved `charter` gate per project and a `card_id` on every
    work_package (294 nodes carry none in the A3 skeleton);
  * a baseline / architecture contract gate is approved only by a distinct approver;
  * the programme management/governance/boundary baselines are an external precondition
    (`programmes.baseline` / `programmes.baseline_approve` by a distinct approver); the recorder
    never calls those actions, it only reads the approved baseline in preflight.

The owner acceptance document must be published, active, category `decision`, and its
title/body/meta must name CR-A4-01 or (2026-12-26 and re-baseline/rebaseline); any other
published decision is refused.

Usage:
    python3 -I scripts/programme-rebaseline-record.py --plan PLAN --dry-run [--json OUT]
    python3 -I scripts/programme-rebaseline-record.py --plan PLAN --preflight \\
        --decision-ref UUID [--json OUT]
    python3 -I scripts/programme-rebaseline-record.py --plan PLAN --request-gates \\
        --decision-ref UUID --evidence PATH [--json OUT]
    python3 -I scripts/programme-rebaseline-record.py --plan PLAN --apply \\
        --decision-ref UUID --evidence PATH [--change-ref UUID] [--cards FILE] [--json OUT]

Environment: the programme-record.py transport (CONVEYOR_SSH_KEY, CONVEYOR_HOST, or
PROGRAMME_RECORD_CMD for the harness stub), TENANT (default nonagentic).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import uuid
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
HARNESS = ROOT / "scripts" / "programme-record.py"
DEFAULT_PLAN = "docs/plans/architecture/a3-remediation-plan.json"
DEFAULT_PROGRAMME = "01a1d039-0d24-7d16-ae52-4841e96ccfac"
PLAN_SCHEMA = "conveyor-remediation-plan/v1"
PLAN_OUT_SCHEMA = "conveyor-rebaseline-record-plan/v1"
PREFLIGHT_SCHEMA = "conveyor-rebaseline-record-preflight/v1"
APPLY_SCHEMA = "conveyor-rebaseline-record-apply/v1"
GATES_SCHEMA = "conveyor-rebaseline-record-request-gates/v1"
REVIEW_DATE = "2027-01-15"
UUID_RE = re.compile(
    r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", re.IGNORECASE
)
CONTRACT_KINDS = {
    "preliminary": "statement_of_architecture_work",
    "a": "statement_of_architecture_work",
    "b": "statement_of_architecture_work",
    "c": "statement_of_architecture_work",
    "d": "statement_of_architecture_work",
    "e": "statement_of_architecture_work",
    "f": "delivery_contract",
    "g": "statement_of_intent",
    "h": "request_for_architecture",
}
REQUIRED_ACTIONS = [
    "tranches.update",
    "tranches.retire",
    "tranches.reopen",
    "projects.programme_meta",
    "project_dependencies.create",
    "benefits.update",
    "benefits.link",
    "benefits.unlink",
    "architecture.contracts_request",
    "projects.baseline",
    "approvals.request",
]
AUTHORISE_REASON = (
    "2026-12-26 re-baseline accepted by the owner: authorise the re-baselined tranche 0 on the "
    "accepted baseline (A4)"
)
REOPEN_REASON = (
    "the A4 re-baseline records tranches 0-13 from planned on the owner-accepted 2026-12-26 "
    "baseline"
)
RETIRE_REASON = (
    "superseded by the 2026-12-26 re-baselined tranche plan (14 tranches 0-13 from the A3 "
    "remediation plan); the row and its recorded reviews are kept as history"
)
ARCHIVE_BLOCKED = (
    "projects.archive accepts only closed projects; this non-programme row is active and has no "
    "closure gate, so no governed action archives an active untranched row (engine surface gap)"
)


class Stop(Exception):
    """A refusal that ends the run with a message (never a silent partial write)."""


QUIET = False


def fail(message: str, code: int = 1) -> "NoReturn":  # noqa: F821
    print(f"FAILED: {message}", file=sys.stderr)
    raise SystemExit(code)


def quiet(message: str) -> None:
    if not QUIET:
        print(f"  {message}")


def is_uuid(value: Any) -> bool:
    return isinstance(value, str) and bool(UUID_RE.match(value))


def sha256_file(path: Path) -> str | None:
    try:
        return hashlib.sha256(path.read_bytes()).hexdigest()
    except OSError:
        return None


def load_json(path: Path, label: str) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise Stop(f"cannot read {label} {path}: {error}") from error


# ── harness transport (scripts/programme-record.py) ────────────────────────────────────────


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


def harness_read_optional(action: str, payload: dict) -> Any | None:
    """A read that returns None when the action refuses (a 404 the caller reports as absent)."""
    command = [
        sys.executable, "-I", str(HARNESS), "--check", "--quiet",
        "--action", action, "--input", json.dumps(payload, separators=(",", ":")),
    ]
    completed = subprocess.run(command, cwd=ROOT, capture_output=True, text=True)
    if completed.returncode != 0:
        return None
    try:
        return json.loads(completed.stdout)
    except ValueError:
        return None


def harness_write(
    action: str,
    payload: dict,
    evidence: str,
    *,
    read_action: str | None = None,
    read_input: dict | None = None,
    read_match: list[str] | None = None,
    read_id_from_output: str | None = None,
    if_match: int | None = None,
    approval_id: str | None = None,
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


# ── plan computation (offline, deterministic) ──────────────────────────────────────────────


def display_path(path: Path, root: Path) -> str:
    """A path relative to the repository root when it lives there, else the path as given."""
    try:
        return str(path.resolve().relative_to(root.resolve()))
    except (OSError, ValueError):
        return str(path)


def resolve_sources(plan: dict, root: Path, trace_matrix_arg: str | None) -> dict[str, Any]:
    sources = plan.get("sources") if isinstance(plan.get("sources"), dict) else {}
    snapshot_rel = sources.get("snapshot_extract") or plan.get("baseline", {}).get(
        "snapshot_extract"
    )
    trace_rel = trace_matrix_arg or sources.get("trace_matrix")
    snapshot = None
    trace = None
    snapshot_path = None
    trace_path = None
    if snapshot_rel:
        candidate = Path(snapshot_rel)
        snapshot_path = candidate if candidate.is_absolute() else root / candidate
        if snapshot_path.is_file():
            snapshot = load_json(snapshot_path, "snapshot extract")
    if trace_rel:
        candidate = Path(trace_rel)
        trace_path = candidate if candidate.is_absolute() else root / candidate
        if trace_path.is_file():
            trace = load_json(trace_path, "trace matrix")
    return {
        "snapshot": snapshot or {},
        "trace": trace or {},
        "snapshot_path": display_path(snapshot_path, root) if snapshot_path else None,
        "snapshot_sha256": sha256_file(snapshot_path) if snapshot_path else None,
        "trace_path": display_path(trace_path, root) if trace_path else None,
        "trace_sha256": sha256_file(trace_path) if trace_path else None,
    }


def _pick_link_fields(trace_benefit: dict, output_ref: str, project_key: str | None) -> dict:
    """The capability/outcome/objective levels for one benefit link from the A2 trace matrix."""
    links = trace_benefit.get("links") or []
    # Prefer a link whose outputs name this output; else one whose projects name the project.
    for link in links:
        outputs = {str(o).removeprefix("wbs:") for o in (link.get("outputs") or [])}
        if output_ref in outputs:
            return link
    if project_key:
        for link in links:
            if project_key in (link.get("projects") or []):
                return link
    return links[0] if links else {}


def build_plan(
    plan_path: Path,
    *,
    root: Path,
    trace_matrix_arg: str | None = None,
) -> dict[str, Any]:
    plan = load_json(plan_path, "A3 remediation plan")
    if not isinstance(plan, dict) or plan.get("schema") != PLAN_SCHEMA:
        raise Stop(
            f"{plan_path} is not a {PLAN_SCHEMA} document "
            f"(schema={plan.get('schema') if isinstance(plan, dict) else None!r})"
        )
    src = resolve_sources(plan, root, trace_matrix_arg)
    snapshot = src["snapshot"]
    trace = src["trace"]
    projects = [p for p in plan.get("projects") or [] if isinstance(p, dict)]
    by_key = {str(p.get("key")): p for p in projects if p.get("key")}
    by_id = {str(p.get("id")): p for p in projects if p.get("id")}
    plan_tranches = sorted(
        (t for t in plan.get("tranches") or [] if isinstance(t, dict)),
        key=lambda t: int(t.get("number") or 0),
    )
    plan_numbers = {int(t.get("number") or 0) for t in plan_tranches}
    old_tranches = sorted(
        (t for t in snapshot.get("tranches") or [] if isinstance(t, dict)),
        key=lambda t: int(t.get("number") or 0),
    )
    old_by_number = {int(t.get("number") or 0): t for t in old_tranches}

    # Dependency edges: every edge must be a typed `needs` edge; a record is from -> to (from
    # needs to).
    edges = [
        e for e in (plan.get("dependencies") or {}).get("edges") or [] if isinstance(e, dict)
    ]
    untyped = [e for e in edges if e.get("kind") != "needs"]
    needs_edges = [e for e in edges if e.get("kind") == "needs"]
    depends_on: dict[str, list[str]] = {}
    for edge in needs_edges:
        from_key = str(edge.get("from"))
        to_key = str(edge.get("to"))
        depends_on.setdefault(from_key, [])
        if to_key not in depends_on[from_key]:
            depends_on[from_key].append(to_key)
    for key in depends_on:
        depends_on[key].sort()

    # Projects: programme-owned meta and typed needs edges.
    project_updates = []
    for project in sorted(projects, key=lambda p: str(p.get("key"))):
        contract = project.get("architecture_contract") or {}
        meta: dict[str, Any] = {
            "tranche": project.get("tranche"),
            "adm_phase": contract.get("adm_phase"),
            # The typed form the seed carries ({"kind": "needs", "to": <key>}); the engine's
            # projects.programme_meta derives the `blocks` edges the start gate reads from it.
            "depends_on": [
                {"kind": "needs", "to": key}
                for key in depends_on.get(str(project.get("key")), [])
            ],
        }
        if project.get("output_class"):
            meta["output_class"] = project["output_class"]
        project_updates.append(
            {
                "key": project.get("key"),
                "id": project.get("id"),
                "action": "projects.programme_meta",
                "tranche": project.get("tranche"),
                "meta": meta,
                "name": project.get("name"),
                "outcome": project.get("outcome"),
            }
        )
    project_dependencies = [
        {
            "action": "project_dependencies.create",
            "kind": "needs",
            "from_key": edge.get("from"),
            "to_key": edge.get("to"),
            "from_id": (by_key.get(str(edge.get("from"))) or {}).get("id"),
            "to_id": (by_key.get(str(edge.get("to"))) or {}).get("id"),
        }
        for edge in needs_edges
    ]

    # Tranches: update the plan's rows in place; retire the old rows beyond the plan.
    tranche_update = []
    for tranche in plan_tranches:
        number = int(tranche.get("number") or 0)
        old = old_by_number.get(number)
        tranche_update.append(
            {
                "action": "tranches.update",
                "number": number,
                "id": old.get("id") if old else None,
                "name": tranche.get("name"),
                "entry_criteria": tranche.get("entry_criteria"),
                "exit_criteria": tranche.get("exit_criteria"),
                "projects": tranche.get("projects") or [],
                "capabilities_delivered": tranche.get("capabilities_delivered") or [],
                "benefits_realised": tranche.get("benefits_realised") or [],
            }
        )
    tranche_retire = [
        {
            "action": "tranches.retire",
            "number": number,
            "id": old.get("id"),
            "name": old.get("name"),
            "state": old.get("state"),
            "reason": RETIRE_REASON,
        }
        for number, old in sorted(old_by_number.items())
        if number not in plan_numbers
    ]

    # Architecture contracts (one per traced project).
    contracts = []
    for project in sorted(projects, key=lambda p: str(p.get("key"))):
        contract = project.get("architecture_contract") or {}
        phase = str(contract.get("adm_phase") or "").lower()
        kind = CONTRACT_KINDS.get(phase, "statement_of_architecture_work")
        contracts.append(
            {
                "action": "architecture.contracts_request",
                "project_key": project.get("key"),
                "project_id": project.get("id"),
                "kind": kind,
                "phase_code": phase,
                "title": f"Architecture contract — {project.get('key')} {project.get('name')}",
                "purpose": project.get("outcome")
                or f"govern the architecture of {project.get('key')}",
                "scope": project.get("boundary") or f"the {project.get('key')} architecture",
                "review_date": REVIEW_DATE,
                "body": {
                    "adm_phase": contract.get("adm_phase"),
                    "adm_phase_source": contract.get("adm_phase_source"),
                    "plateau": contract.get("plateau"),
                    "mandatory_artefacts": contract.get("mandatory_artefacts") or [],
                    "compliance_gate": contract.get("compliance_gate"),
                    "capability": project.get("capability"),
                    "requirements": project.get("requirements") or [],
                    "benefits": project.get("benefits") or [],
                    "canonical_components": project.get("canonical_components") or [],
                    "canonical_interfaces": project.get("canonical_interfaces") or [],
                    "declared_outputs": project.get("declared_outputs") or [],
                    "boundary": project.get("boundary"),
                    "source": "A3 remediation plan (conveyor-remediation-plan/v1)",
                },
            }
        )

    # WBS skeleton and scope baselines.
    nodes = [n for n in plan.get("wbs_nodes") or [] if isinstance(n, dict)]
    wbs_by_project: dict[str, dict[str, list[str]]] = {}
    for node in nodes:
        project_id = str(node.get("project_id"))
        bucket = wbs_by_project.setdefault(
            project_id, {"phases": [], "work_packages": [], "deliverables": []}
        )
        kind = node.get("kind")
        if kind == "phase":
            bucket["phases"].append(node["id"])
        elif kind == "work_package":
            bucket["work_packages"].append(node["id"])
        elif kind == "deliverable":
            bucket["deliverables"].append(node["id"])
    wbs_dependencies = [
        d for d in plan.get("wbs_dependencies") or [] if isinstance(d, dict)
    ]
    scope_baselines = []
    for project in sorted(projects, key=lambda p: str(p.get("key"))):
        bucket = wbs_by_project.get(str(project.get("id")), {})
        scope_baselines.append(
            {
                "action": "projects.baseline",
                "project_key": project.get("key"),
                "project_id": project.get("id"),
                "baseline_kind": "scope",
                "phases": bucket.get("phases", []),
                "work_packages": bucket.get("work_packages", []),
                "deliverables": bucket.get("deliverables", []),
                "work_packages_without_card": len(bucket.get("work_packages", [])),
                "charter_gate_required": True,
            }
        )
    wbs_nodes_out = [
        {
            "id": node.get("id"),
            "kind": node.get("kind"),
            "parent_id": node.get("parent_id"),
            "position": node.get("position"),
            "title": node.get("title"),
            "project_id": node.get("project_id"),
            "project_key": node.get("project_key"),
            "status": node.get("status"),
        }
        for node in nodes
    ]
    wbs_skeleton = {
        "phases": sum(len(b.get("phases", [])) for b in wbs_by_project.values()),
        "work_packages": sum(len(b.get("work_packages", [])) for b in wbs_by_project.values()),
        "deliverables": sum(len(b.get("deliverables", [])) for b in wbs_by_project.values()),
        "dependency_edges": len(wbs_dependencies),
        "dependency_kinds": sorted({str(d.get("kind")) for d in wbs_dependencies}),
    }

    # Benefits: profile relabels and link delta from the A3 benefit schedule + trace matrix.
    trace_benefits = trace.get("benefits") if isinstance(trace, dict) else {}
    trace_benefits = trace_benefits if isinstance(trace_benefits, dict) else {}
    snapshot_profiles = {
        str(row.get("id")): row
        for row in snapshot.get("benefit_profiles") or []
        if isinstance(row, dict)
    }
    snapshot_links = [row for row in snapshot.get("benefit_links") or [] if isinstance(row, dict)]
    benefit_updates = []
    unresolved_benefit_projects = []
    for ref, entry in sorted(trace_benefits.items()):
        if not isinstance(entry, dict):
            continue
        profile_id = entry.get("live_profile_id")
        if not profile_id:
            continue
        profile = snapshot_profiles.get(str(profile_id))
        if profile is None:
            continue
        changes: dict[str, Any] = {}
        if profile.get("reference") != ref:
            changes["reference"] = ref
        if profile.get("project_id") is None:
            candidates = sorted(
                {
                    str(project)
                    for link in entry.get("links") or []
                    for project in link.get("projects") or []
                }
            )
            if len(candidates) == 1 and candidates[0] in by_key:
                changes["project_id"] = by_key[candidates[0]].get("id")
            elif len(candidates) > 1:
                unresolved_benefit_projects.append(
                    {
                        "benefit": ref,
                        "profile_id": profile_id,
                        "candidates": candidates,
                        "reason": (
                            "the live profile carries no project_id and the trace matrix names "
                            "more than one project; the owner/BCM chooses the single project"
                        ),
                    }
                )
        if changes:
            benefit_updates.append(
                {"action": "benefits.update", "benefit": ref, "id": profile_id, "set": changes}
            )
    links_create: list[dict[str, Any]] = []
    links_unlink: list[dict[str, Any]] = []
    links_incomplete: list[dict[str, Any]] = []
    links_blocked: list[dict[str, Any]] = []
    links_note: list[dict[str, Any]] = []
    for schedule in plan.get("benefit_schedule") or []:
        if not isinstance(schedule, dict):
            continue
        ref = str(schedule.get("benefit"))
        entry = trace_benefits.get(ref) if isinstance(trace_benefits.get(ref), dict) else {}
        profile_id = entry.get("live_profile_id")
        if not profile_id:
            links_blocked.append(
                {
                    "benefit": ref,
                    "projects": schedule.get("projects") or [],
                    "reason": (
                        "no live benefit profile for this reference (A2-F-04: the live record's "
                        "profile is the GEMBA-WALK one, relabelled B8-LIVE-GEMBA); "
                        "benefits.create needs baseline/target/method and owner job UUIDs from "
                        "the owner/BCM before the link can be recorded"
                    ),
                }
            )
            continue
        outputs = [str(o) for o in schedule.get("outputs") or []]
        wbs_outputs = [o.removeprefix("wbs:") for o in outputs if o.startswith("wbs:")]
        if wbs_outputs:
            desired = wbs_outputs
            source = "benefit_schedule"
        else:
            desired = []
            for key in schedule.get("projects") or []:
                desired.extend((by_key.get(str(key), {}).get("wbs") or {}).get("deliverables") or [])
            source = "a3_wbs_deliverable"
            links_note.append(
                {
                    "benefit": ref,
                    "declared_outputs": len(outputs),
                    "reason": (
                        "the schedule names <KEY>:<category> declared outputs, not WBS node ids; "
                        "benefits.link requires a WBS node id, so the link uses the project's A3 "
                        "WBS deliverable once the skeleton is recorded"
                    ),
                }
            )
        live_links = [row for row in snapshot_links if str(row.get("benefit_id")) == str(profile_id)]
        live_outputs = {str(row.get("output_ref")) for row in live_links}
        for output_ref in desired:
            if output_ref in live_outputs:
                continue
            project_key = None
            for key, project in by_key.items():
                if output_ref in (
                    (project.get("wbs") or {}).get("deliverables") or []
                ) or output_ref in (
                    (project.get("wbs") or {}).get("work_packages") or []
                ) or output_ref in ((project.get("wbs") or {}).get("phases") or []):
                    project_key = key
                    break
            fields = _pick_link_fields(entry, output_ref, project_key)
            values = {
                "capability_ref": str(fields.get("capability_ref") or ""),
                "operational_outcome": str(fields.get("operational_outcome") or ""),
                "strategic_objective": str(fields.get("strategic_objective") or ""),
            }
            missing = [k for k, v in values.items() if not v.strip()]
            if missing:
                links_incomplete.append(
                    {
                        "benefit": ref,
                        "benefit_id": profile_id,
                        "output_ref": output_ref,
                        "missing": missing,
                        "source": source,
                    }
                )
                continue
            links_create.append(
                {
                    "action": "benefits.link",
                    "benefit": ref,
                    "benefit_id": profile_id,
                    "output_ref": output_ref,
                    "kind": "benefit",
                    "source": source,
                    **values,
                }
            )
        desired_set = set(desired)
        for row in live_links:
            output_ref = str(row.get("output_ref") or "")
            if not is_uuid(output_ref):
                links_unlink.append(
                    {
                        "action": "benefits.unlink",
                        "id": row.get("id"),
                        "benefit": ref,
                        "benefit_id": profile_id,
                        "output_ref": output_ref,
                        "reason": (
                            "A2-F-18: the legacy link names a prose output_ref, not a WBS node; "
                            "replaced by the WBS-node link of the A3 benefit schedule"
                        ),
                    }
                )
            elif output_ref not in desired_set:
                links_unlink.append(
                    {
                        "action": "benefits.unlink",
                        "id": row.get("id"),
                        "benefit": ref,
                        "benefit_id": profile_id,
                        "output_ref": output_ref,
                        "reason": (
                            "not an output of this benefit in the A3 benefit schedule "
                            "(A2-F-04/A2-F-05)"
                        ),
                    }
                )

    # Untranched rows routed to archive.
    untranched = (plan.get("dispositions") or {}).get("untranched_rows") or []
    archive_rows = [
        {
            "action": "projects.archive",
            "id": row.get("id"),
            "key": row.get("key"),
            "status": row.get("status"),
            "disposition": row.get("disposition"),
            "blocked": ARCHIVE_BLOCKED,
            "blocked_kind": "engine_surface",
        }
        for row in untranched
        if isinstance(row, dict)
    ]

    # Tranche 0 authorisation on the accepted baseline.
    tranche_zero = next((t for t in tranche_update if t["number"] == 0), None)
    authorise_zero = {
        "tranche_number": 0,
        "tranche_id": tranche_zero.get("id") if tranche_zero else None,
        "action": "tranches.reopen",
        "to_state": "authorised",
        "reason": AUTHORISE_REASON,
        "requires": [
            "the owner's recorded acceptance (a published active decision document; --decision-ref)",
            "an approved tranche.reopen gate naming tranche 0, decided by a distinct approver",
            "a tranche 0 row in state closed or authorised (after the U2 reset it is planned)",
        ],
        "blocked_by": ["registry-tranches-reopen", "surface-authorise-planned-genesis"],
    }

    work_packages = wbs_skeleton["work_packages"]
    gaps = [
        {
            "id": "registry-tranches-reopen",
            "kind": "registry",
            "acts": ["tranche-reopen", "authorise-tranche-0"],
            "detail": (
                "tranches.reopen is not registered on origin/main (PR #3780 / issue #3728); "
                "preflight reads actions.list and refuses when it is absent"
            ),
        },
        {
            "id": "surface-authorise-planned-genesis",
            "kind": "engine_surface",
            "acts": ["authorise-tranche-0"],
            "detail": (
                "tranches.reopen (reopen_tranche_tx on PR #3780) accepts only a closed or "
                "authorised tranche; after the Phase R U2 reset leaves tranche 0 planned, no "
                "governed action moves a planned genesis tranche to authorised "
                "(tranches.authorise needs a continue review of tranche -1). The engine needs "
                "a planned-genesis authorisation path under an approved tranche.reopen gate"
            ),
        },
        {
            "id": "surface-archive-active-row",
            "kind": "engine_surface",
            "acts": [row["key"] for row in archive_rows] or ["untranched-rows"],
            "detail": ARCHIVE_BLOCKED,
        },
        {
            "id": "surface-needs-blocks-inverse",
            "kind": "engine_surface",
            "acts": ["project-dependencies"],
            "detail": (
                "project_dependencies.create refuses a kind `needs` edge (from needs to) when "
                "the inverse `blocks` edge (to blocks from) exists: insert_dependency_tx's "
                "cycle check treats every kind as a directed from -> to edge, while "
                "projects.programme_meta maintains the `blocks` edges from meta.depends_on "
                "(the form the start gate reads). The 203 plan `needs` edges are recorded as "
                "those inverse `blocks` edges (and their typed meta.depends_on entries); no "
                "parallel `needs` row can be written"
            ),
        },
        {
            "id": "surface-wbs-dependency",
            "kind": "engine_surface",
            "acts": ["wbs-skeleton-dependencies"],
            "detail": (
                f"no governed action creates WBS-to-WBS needs edges (project_dependencies.create "
                f"is project-level only; wbs.create/wbs.update/projects.baseline take nodes "
                f"only); the {wbs_skeleton['dependency_edges']} WBS dependency edges cannot be "
                f"recorded through the action surface"
            ),
        },
        {
            "id": "prerequisite-charter-gate",
            "kind": "prerequisite",
            "acts": ["scope-baselines"],
            "detail": (
                "projects.baseline requires an approved charter gate per project (409 "
                "charter_not_approved); the apply step reads pm.get per project and reports a "
                "blocked project with no write"
            ),
        },
        {
            "id": "prerequisite-work-package-card",
            "kind": "prerequisite",
            "acts": ["scope-baselines"],
            "detail": (
                f"{work_packages} work_package nodes of the WBS skeleton carry no card_id; "
                "wbs.create and projects.baseline require a card_id on every work_package "
                "(v1-p5-5); pass --cards FILE mapping node id to card id once cards exist"
            ),
        },
        {
            "id": "prerequisite-approval-distinct",
            "kind": "prerequisite",
            "acts": ["architecture-contracts", "scope-baselines"],
            "detail": (
                "architecture.contracts_approve (board decision + delegation_ref) and the "
                "baseline gate opened by projects.baseline are decided only by a distinct "
                "approver; the recorder requests contracts and opens baselines, never approves"
            ),
        },
        {
            "id": "prerequisite-tranche-change-ref",
            "kind": "prerequisite",
            "acts": ["tranches.update baseline_ref"],
            "detail": (
                "tranches.update setting baseline_ref requires an approved change register "
                "item (change_ref) in a project of the same programme; pass --change-ref UUID "
                "once the change control CR is approved and the programme baseline is approved"
            ),
        },
        {
            "id": "surface-programme-definition-jobs",
            "kind": "engine_surface",
            "acts": ["programme-definition.jobs"],
            "detail": (
                "no governed action records the 4 programme-definition jobs of "
                "seed/programme-definition.json (jobs.create is an organisation catalogue "
                "position, not a programme-definition job)"
            ),
        },
        {
            "id": "prerequisite-owner-acceptance",
            "kind": "gate",
            "acts": ["apply"],
            "detail": (
                "the owner has not accepted the re-baseline; --apply and --request-gates "
                "require --decision-ref naming an active published decision document signed "
                "by the owner and refuse with zero writes when it is missing"
            ),
        },
    ]
    for entry in unresolved_benefit_projects:
        gaps.append(
            {
                "id": f"benefit-project-unresolved-{entry['benefit']}",
                "kind": "prerequisite",
                "acts": [f"benefits.update {entry['benefit']} project_id"],
                "detail": f"{entry['reason']}: candidates {', '.join(entry['candidates'])}",
            }
        )
    for entry in links_blocked:
        gaps.append(
            {
                "id": f"benefit-profile-missing-{entry['benefit']}",
                "kind": "prerequisite",
                "acts": [f"benefits.link {entry['benefit']}"],
                "detail": entry["reason"],
            }
        )
    for entry in links_incomplete:
        gaps.append(
            {
                "id": f"benefit-link-incomplete-{entry['benefit']}-{entry['output_ref'][:8]}",
                "kind": "prerequisite",
                "acts": [f"benefits.link {entry['benefit']} {entry['output_ref']}"],
                "detail": (
                    "the A2 trace matrix names no "
                    + ", ".join(entry["missing"])
                    + " for this link; benefits.link requires all five levels non-empty"
                ),
            }
        )
    if untyped:
        gaps.append(
            {
                "id": "untyped-dependency-edge",
                "kind": "invalid",
                "acts": ["project-dependencies"],
                "detail": f"{len(untyped)} dependency edge(s) are not kind 'needs'",
            }
        )

    return {
        "schema": PLAN_OUT_SCHEMA,
        "source": {
            "plan": display_path(plan_path, root),
            "plan_sha256": sha256_file(plan_path),
            "plan_schema": plan.get("schema"),
            "measured_at": plan.get("measured_at"),
            "baseline": plan.get("baseline"),
            "snapshot_extract": src["snapshot_path"],
            "snapshot_sha256": src["snapshot_sha256"],
            "trace_matrix": src["trace_path"],
            "trace_matrix_sha256": src["trace_sha256"],
        },
        "counts": {
            "projects": len(projects),
            "projects_meta": len(project_updates),
            "project_dependencies": len(project_dependencies),
            "tranche_updates": len(tranche_update),
            "tranche_retires": len(tranche_retire),
            "architecture_contracts": len(contracts),
            "wbs_phases": wbs_skeleton["phases"],
            "wbs_work_packages": wbs_skeleton["work_packages"],
            "wbs_deliverables": wbs_skeleton["deliverables"],
            "wbs_dependency_edges": wbs_skeleton["dependency_edges"],
            "scope_baselines": len(scope_baselines),
            "benefit_updates": len(benefit_updates),
            "benefit_links_create": len(links_create),
            "benefit_links_unlink": len(links_unlink),
            "benefit_links_incomplete": len(links_incomplete),
            "benefit_links_blocked": len(links_blocked),
            "archive_rows": len(archive_rows),
            "owner_decisions_pending": len(plan.get("owner_decisions") or []),
            "authorise_tranche_0": 1,
            "gaps": len(gaps),
        },
        "acts": {
            "programme_definition": {
                "benefits_update": benefit_updates,
                "benefit_links_create": links_create,
                "benefit_links_unlink": links_unlink,
                "benefit_links_incomplete": links_incomplete,
                "benefit_links_blocked": links_blocked,
                "benefit_links_note": links_note,
                "benefit_projects_unresolved": unresolved_benefit_projects,
                "jobs": {
                    "gap": "surface-programme-definition-jobs",
                    "reason": "no governed action records programme-definition jobs",
                },
            },
            "projects": project_updates,
            "project_dependencies": project_dependencies,
            "tranches": {"update": tranche_update, "retire": tranche_retire},
            "architecture_contracts": contracts,
            "wbs_skeleton": wbs_skeleton,
            "wbs_nodes": wbs_nodes_out,
            "scope_baselines": scope_baselines,
            "archive_rows": archive_rows,
            "authorise_tranche_0": authorise_zero,
        },
        "gaps": gaps,
        "owner_decisions": [
            {
                "id": d.get("id"),
                "topic": d.get("topic"),
                "status": d.get("status"),
                "question": d.get("question"),
                "source": d.get("source"),
                "blocks": d.get("blocks"),
            }
            for d in plan.get("owner_decisions") or []
            if isinstance(d, dict)
        ],
        "requires_owner_acceptance": True,
    }


# ── live reads ────────────────────────────────────────────────────────────────────────────


def live_action_names() -> set[str]:
    payload = harness_read("actions.list", {})
    actions = payload.get("actions") if isinstance(payload, dict) else None
    if not isinstance(actions, list):
        raise Stop("actions.list returned no actions list")
    return {a.get("name") for a in actions if isinstance(a, dict) and a.get("name")}


def live_document(document_id: str) -> dict | None:
    payload = harness_read("documents.get", {"id": document_id})
    row = payload.get("document") if isinstance(payload, dict) and "document" in payload else payload
    return row if isinstance(row, dict) else None


def live_approvals(status: str | None = None) -> list[dict]:
    rows: list[dict] = []
    cursor: str | None = None
    for _ in range(200):
        payload: dict[str, Any] = {"limit": 200}
        if status:
            payload["status"] = status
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


def live_tranches(programme_id: str) -> list[dict]:
    # Include retired rows: the plan view hides them, so a resumed apply would not see a
    # tranche it already retired and a read-back of a retire could never match the row.
    payload = harness_read(
        "tranches.list", {"programme_id": programme_id, "include_retired": True}
    )
    rows = payload.get("items") if isinstance(payload, dict) else None
    if not isinstance(rows, list):
        raise Stop("tranches.list returned no items")
    return [row for row in rows if isinstance(row, dict)]


def live_project(project_id: str) -> dict:
    payload = harness_read("projects.get", {"id": project_id})
    row = payload.get("project") if isinstance(payload, dict) and "project" in payload else payload
    if not isinstance(row, dict):
        raise Stop(f"projects.get {project_id} returned no project")
    return row


def live_benefit(benefit_id: str) -> dict:
    payload = harness_read("benefits.get", {"id": benefit_id})
    row = payload.get("benefit") if isinstance(payload, dict) and "benefit" in payload else payload
    if not isinstance(row, dict):
        raise Stop(f"benefits.get {benefit_id} returned no benefit")
    return row


def live_programme_baselines(programme_id: str) -> list[dict]:
    payload = harness_read("programmes.baselines_list", {"programme_id": programme_id})
    rows = payload.get("items") if isinstance(payload, dict) else None
    if not isinstance(rows, list):
        raise Stop("programmes.baselines_list returned no items")
    return [row for row in rows if isinstance(row, dict)]


def parse_timestamp(value: Any) -> datetime | None:
    """Parse an ISO-8601 timestamp from an action payload, as UTC."""
    if not isinstance(value, str) or not value.strip():
        return None
    text = value.strip()
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    try:
        stamp = datetime.fromisoformat(text)
    except ValueError:
        return None
    if stamp.tzinfo is None:
        stamp = stamp.replace(tzinfo=timezone.utc)
    return stamp.astimezone(timezone.utc)


def tranche_gates(
    approvals: list[dict],
    tranche_id: str,
    status: str,
    *,
    not_before: Any = None,
) -> list[dict]:
    """`tranche.reopen` gates for this tranche in `status`.

    A gate counts only when it was opened at or after the owner's acceptance decision was
    published (`not_before`): a gate approved before the acceptance — such as the U2 reset's
    gate that returned the tranche to `planned` — cannot authorise the re-baseline's action,
    and must not be reported as the gate for it.
    """
    threshold = parse_timestamp(not_before)
    rows = [
        row
        for row in approvals
        if row.get("gate") == "tranche.reopen"
        and row.get("status") == status
        and str(row.get("target")) == str(tranche_id)
    ]
    if threshold is None:
        return rows
    fresh = []
    for row in rows:
        opened = parse_timestamp(row.get("created_at"))
        if opened is not None and opened >= threshold:
            fresh.append(row)
    return fresh


def approved_tranche_gates(
    approvals: list[dict], tranche_id: str, *, not_before: Any = None
) -> list[dict]:
    return tranche_gates(approvals, tranche_id, "approved", not_before=not_before)


def benefit_unlink_target(link_id: str) -> str:
    """The approval target `benefits.unlink` computes from its input (`benefit/<id>/unlink`)."""
    return f"benefit/{link_id}/unlink"


def benefit_unlink_gates(
    approvals: list[dict], link_id: str, status: str
) -> list[dict]:
    target = benefit_unlink_target(link_id)
    return [
        row
        for row in approvals
        if row.get("gate") == "benefits.unlink"
        and row.get("status") == status
        and str(row.get("target")) == target
    ]


# ── preflight ─────────────────────────────────────────────────────────────────────────────


def acceptance_document_gaps(document: dict | None, decision_ref: str) -> list[str]:
    """The owner acceptance document must be a published active `decision` naming the
    re-baseline: its title, body, external_ref or meta must name CR-A4-01 or the accepted
    2026-12-26 re-baseline. Any published decision elsewhere in the tenant is not this
    acceptance and is refused."""
    if document is None:
        return [
            f"owner-acceptance: decision document {decision_ref} does not exist; the owner's "
            "recorded acceptance is required before any write"
        ]
    details = []
    if document.get("status") != "active":
        details.append(f"status is {document.get('status')!r}, not 'active'")
    if not document.get("published_at"):
        details.append("it is not published (published_at is empty)")
    if document.get("category") != "decision":
        details.append(f"category is {document.get('category')!r}, not 'decision'")
    searchable = " ".join(
        str(part or "")
        for part in (
            document.get("title"),
            document.get("external_ref"),
            document.get("unit"),
            document.get("body"),
            json.dumps(document.get("meta") or {}, sort_keys=True),
        )
    ).lower()
    bound = "cr-a4-01" in searchable or (
        "2026-12-26" in searchable
        and ("re-baseline" in searchable or "rebaseline" in searchable)
    )
    if not bound:
        details.append(
            "it does not name CR-A4-01 or the 2026-12-26 re-baseline in its title, body or "
            "meta; another published decision is not this acceptance"
        )
    if details:
        return [
            f"owner-acceptance: decision {decision_ref} is not a valid re-baseline acceptance "
            "(" + "; ".join(details) + ")"
        ]
    return []


def preflight(plan_doc: dict, *, decision_ref: str, programme_id: str) -> dict[str, Any]:
    """Check the surface, the owner acceptance and the gates BEFORE any write."""
    missing: list[str] = []
    warnings: list[str] = []
    if not is_uuid(decision_ref):
        raise Stop(f"--decision-ref {decision_ref!r} is not a UUID")
    names = live_action_names()
    registry_missing = [action for action in REQUIRED_ACTIONS if action not in names]
    for action in registry_missing:
        if action == "tranches.reopen":
            missing.append(
                "tranches.reopen is not registered in the live action registry (PR #3780 / "
                "issue #3728 carries it)"
            )
        else:
            missing.append(f"action {action} is not registered in the live action registry")

    document = live_document(decision_ref)
    acceptance_gaps = acceptance_document_gaps(document, decision_ref)
    missing.extend(acceptance_gaps)
    decision_status = (
        "missing"
        if document is None
        else ("invalid" if acceptance_gaps else "published")
    )
    decision_title = document.get("title") if isinstance(document, dict) else None
    decision_published_at = (
        document.get("published_at") if isinstance(document, dict) else None
    )

    tranches = live_tranches(programme_id)
    by_number = {int(t.get("number") or 0): t for t in tranches}
    tranche_states: dict[str, dict[str, Any]] = {}
    for update in plan_doc["acts"]["tranches"]["update"]:
        number = int(update["number"])
        row = by_number.get(number)
        entry: dict[str, Any] = {"present": row is not None}
        if row is None:
            missing.append(
                f"tranche {number}: no live tranche row; create it with tranches.create before "
                "the re-baseline update"
            )
        else:
            entry.update(
                {"id": row.get("id"), "state": row.get("state"), "version": row.get("version")}
            )
            if row.get("state") != "planned":
                missing.append(
                    f"tranche {number} is {row.get('state')!r}, not 'planned'; A4 records the "
                    "re-baselined tranche plan from planned (the U2 reset must return it to "
                    "planned first)"
                )
        tranche_states[str(number)] = entry

    baselines = live_programme_baselines(programme_id)
    approved_programme = [
        row
        for row in baselines
        if row.get("approved_by") and row.get("kind") in ("management", "governance", "boundary")
    ]
    approved_programme.sort(key=lambda row: str(row.get("taken_at") or row.get("created_at") or ""))
    if not approved_programme:
        missing.append(
            "programme-baseline: no approved management, governance or boundary programme "
            "baseline exists; take one with programmes.baseline and approve it by a distinct "
            "approver so tranches.update can cite it"
        )
    approvals = live_approvals()
    zero_row = by_number.get(0) or {}
    zero_id = str(zero_row.get("id") or "")
    gates_zero = (
        approved_tranche_gates(approvals, zero_id, not_before=decision_published_at)
        if zero_id
        else []
    )
    pending: list[str] = []
    if not gates_zero:
        pending.append(
            f"tranche-reopen-gate: no approved tranche.reopen gate names tranche 0 ({zero_id or 'unknown id'}); "
            "--request-gates opens the pending gate and a distinct approver decides it"
        )
    if zero_row and zero_row.get("state") == "planned":
        pending.append(
            "tranche-authorise-0: tranche 0 is planned; tranches.reopen accepts only closed or "
            "authorised, so no governed action can authorise a planned genesis tranche "
            "(surface gap: planned-genesis authorisation)"
        )
    warnings.append(
        f"{plan_doc['counts']['wbs_work_packages']} WBS work_package nodes carry no card_id; "
        "projects.baseline blocks each project until --cards maps every work_package to a card"
    )
    warnings.append(
        f"{len(plan_doc['acts']['archive_rows'])} active untranched rows cannot be archived "
        "(projects.archive accepts only closed)"
    )
    return {
        "schema": PREFLIGHT_SCHEMA,
        "decision_ref": decision_ref,
        "decision_status": decision_status,
        "decision_title": decision_title,
        "registry": {
            "actions": len(names),
            "required": REQUIRED_ACTIONS,
            "missing": registry_missing,
        },
        "tranches": tranche_states,
        "programme_baseline": (
            {
                "id": approved_programme[-1].get("id"),
                "kind": approved_programme[-1].get("kind"),
                "approved_by": approved_programme[-1].get("approved_by"),
            }
            if approved_programme
            else None
        ),
        "tranche_reopen_gate": gates_zero[-1].get("id") if gates_zero else None,
        "missing": missing,
        "pending": pending,
        "warnings": warnings,
    }


# ── request gates ─────────────────────────────────────────────────────────────────────────


def request_gates(
    plan_doc: dict, *, evidence: str, decision_ref: str, programme_id: str
) -> dict[str, Any]:
    """Open the pending tranche.reopen gates; never decides one."""
    if not is_uuid(decision_ref):
        raise Stop(f"--decision-ref {decision_ref!r} is not a UUID")
    document = live_document(decision_ref)
    gaps = acceptance_document_gaps(document, decision_ref)
    if gaps:
        raise Stop(
            "; ".join(gaps)
            + "; no gate is requested before the owner's acceptance is recorded"
        )
    decision_published_at = (
        document.get("published_at") if isinstance(document, dict) else None
    )
    names = live_action_names()
    if "approvals.request" not in names:
        raise Stop("approvals.request is not registered in the live action registry")
    tranches = live_tranches(programme_id)
    by_number = {int(t.get("number") or 0): t for t in tranches}
    approvals = live_approvals()
    requested: list[dict[str, Any]] = []
    targets: list[tuple[dict, str, str]] = []
    zero = by_number.get(0)
    if zero:
        targets.append(
            (
                zero,
                "authorised",
                AUTHORISE_REASON,
            )
        )
    for update in plan_doc["acts"]["tranches"]["update"]:
        number = int(update["number"])
        row = by_number.get(number)
        if row and row.get("state") in ("closed", "authorised") and number != 0:
            targets.append((row, "planned", REOPEN_REASON))
        elif row and row.get("state") in ("closed", "authorised") and number == 0:
            # tranche 0 is requested once, above, for the authorised state
            continue
    for row, to_state, reason in targets:
        ident = str(row.get("id"))
        if to_state == "authorised":
            approved = approved_tranche_gates(
                approvals, ident, not_before=decision_published_at
            )
            pending = tranche_gates(
                approvals, ident, "pending", not_before=decision_published_at
            )
            if approved:
                requested.append(
                    {
                        "tranche": ident,
                        "number": row.get("number"),
                        "to_state": to_state,
                        "status": "already-approved",
                        "approval_id": approved[-1].get("id"),
                    }
                )
                continue
            if pending:
                requested.append(
                    {
                        "tranche": ident,
                        "number": row.get("number"),
                        "to_state": to_state,
                        "status": "already-pending",
                        "approval_id": pending[-1].get("id"),
                    }
                )
                continue
        # The gate carries a literal target only: `tranches.reopen` declares no
        # `approval_target`, and `approvals.request` refuses a gate opened `for an action` when
        # the action names no approval target (crates/actions/src/control/approvals.rs
        # `resolve_request_target`) or when `action != gate` (same file, `approvals_request`).
        payload = {
            "gate": "tranche.reopen",
            "kind": "gate",
            "target": ident,
            "description": (
                f"Request the tranche.reopen gate for tranche {row.get('number')} to "
                f"{to_state} under the owner-accepted 2026-12-26 re-baseline (A4); "
                f"reason: {reason}; decision {decision_ref}"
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
                "number": row.get("number"),
                "to_state": to_state,
                "status": "requested",
                "approval_id": output.get("id") if isinstance(output, dict) else None,
            }
        )
    # `benefits.unlink` is a destructive action gated by its computed target
    # (`benefit/<link id>/unlink`): the apply step names the approved gate in `approval_id`.
    # Open one gate per planned unlink that has neither an approved nor a pending gate.
    for unlink in plan_doc["acts"]["programme_definition"]["benefit_links_unlink"]:
        link_id = str(unlink.get("id") or "")
        if not link_id:
            continue
        target = benefit_unlink_target(link_id)
        approved = benefit_unlink_gates(approvals, link_id, "approved")
        pending_gates = benefit_unlink_gates(approvals, link_id, "pending")
        if approved:
            requested.append(
                {
                    "action": "benefits.unlink",
                    "link": link_id,
                    "target": target,
                    "status": "already-approved",
                    "approval_id": approved[-1].get("id"),
                }
            )
            continue
        if pending_gates:
            requested.append(
                {
                    "action": "benefits.unlink",
                    "link": link_id,
                    "target": target,
                    "status": "already-pending",
                    "approval_id": pending_gates[-1].get("id"),
                }
            )
            continue
        payload = {
            "gate": "benefits.unlink",
            "kind": "gate",
            "action": "benefits.unlink",
            "input": {"id": link_id},
            # A gate for a destructive action requires evidence; no approved project baseline
            # covers a benefits-map edge, so the recorded waiver names the acceptance decision
            # and the A3 finding (the waiver is stored on the approval's meta.evidence_waiver).
            "evidence_waiver_reason": (
                f"unlink authorised by the owner-accepted 2026-12-26 re-baseline decision "
                f"{decision_ref} (CR-A4-01), recorded in the A3 plan: {unlink.get('reason')}; "
                "no approved project baseline covers a benefits-map edge"
            ),
            "description": (
                f"Unlink benefit {unlink.get('benefit')} from "
                f"{str(unlink.get('output_ref') or '')[:40]} under the owner-accepted 2026-12-26 "
                f"re-baseline (A4); reason: {unlink.get('reason')}; decision {decision_ref}"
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
                "action": "benefits.unlink",
                "link": link_id,
                "target": target,
                "status": "requested",
                "approval_id": output.get("id") if isinstance(output, dict) else None,
            }
        )
    return {
        "schema": GATES_SCHEMA,
        "decision_ref": decision_ref,
        "requested": requested,
    }


# ── apply ─────────────────────────────────────────────────────────────────────────────────


def apply_plan(
    plan_doc: dict,
    gates: dict[str, Any],
    *,
    evidence: str,
    decision_ref: str,
    programme_id: str,
    change_ref: str | None,
    cards: dict[str, str],
) -> dict[str, Any]:
    acts: list[dict[str, Any]] = []

    def record(
        action: str, target: str, status: str, detail: str = ""
    ) -> None:
        entry = {"action": action, "target": target, "status": status}
        if detail:
            entry["detail"] = detail
        acts.append(entry)
        quiet(f"{action} {target}: {status}{(' — ' + detail) if detail else ''}")

    programme_baseline_id = (gates.get("programme_baseline") or {}).get("id")
    if change_ref is not None and not is_uuid(change_ref):
        raise Stop(f"--change-ref {change_ref!r} is not a UUID")

    # 1. benefit profile updates (relabels and single-project resolution)
    for update in plan_doc["acts"]["programme_definition"]["benefits_update"]:
        current = live_benefit(str(update["id"]))
        desired = update["set"]
        unchanged = all(current.get(key) == value for key, value in desired.items())
        if unchanged:
            record("benefits.update", update["benefit"], "skipped", "already at the target values")
            continue
        payload = {"id": update["id"], **desired}
        version = current.get("version")
        output = harness_write(
            "benefits.update",
            payload,
            evidence,
            read_action="benefits.get",
            read_input={"id": update["id"]},
            if_match=version if isinstance(version, int) else None,
        )
        record("benefits.update", update["benefit"], "applied", f"set {sorted(desired)}")
        if isinstance(output, dict) and output.get("reference") and desired.get("reference"):
            if output.get("reference") != desired["reference"]:
                raise Stop(
                    f"benefits.update {update['benefit']} read back reference "
                    f"{output.get('reference')!r}"
                )

    # 2. project programme meta (tranche, adm_phase, output_class, depends_on)
    for project in plan_doc["acts"]["projects"]:
        current = live_project(str(project["id"]))
        live_meta = current.get("meta") if isinstance(current.get("meta"), dict) else {}
        desired = project["meta"]
        changed = {key: value for key, value in desired.items() if live_meta.get(key) != value}
        if not changed:
            record("projects.programme_meta", project["key"], "skipped", "meta already current")
            continue
        payload = {"id": project["id"], "meta": changed}
        version = current.get("version")
        harness_write(
            "projects.programme_meta",
            payload,
            evidence,
            read_action="projects.get",
            read_input={"id": project["id"]},
            if_match=version if isinstance(version, int) else None,
        )
        after = live_project(str(project["id"]))
        after_meta = after.get("meta") if isinstance(after.get("meta"), dict) else {}
        stale = [key for key, value in changed.items() if after_meta.get(key) != value]
        if stale:
            raise Stop(
                f"projects.programme_meta {project['key']} read back without {', '.join(stale)}"
            )
        record(
            "projects.programme_meta",
            project["key"],
            "applied",
            f"tranche {desired.get('tranche')}, {len(desired.get('depends_on') or [])} needs "
            f"prerequisites, adm_phase {desired.get('adm_phase')}",
        )

    # 3. typed project dependency edges (kind needs)
    for edge in plan_doc["acts"]["project_dependencies"]:
        existing = harness_read("project_dependencies.list", {"project_id": edge["from_id"]})
        rows = existing.get("items") if isinstance(existing, dict) else []
        already = any(
            isinstance(row, dict)
            and str(row.get("to_project")) == str(edge["to_id"])
            and row.get("kind") == "needs"
            for row in rows or []
        )
        if already:
            record(
                "project_dependencies.create",
                f"{edge['from_key']} needs {edge['to_key']}",
                "skipped",
                "edge exists",
            )
            continue
        # The plan's `needs` edge (from needs to) is the inverse of the `blocks` edge
        # (to blocks from) that projects.programme_meta maintains from meta.depends_on and the
        # start gate reads. insert_dependency_tx refuses a `needs` row on top of its inverse
        # `blocks` edge as a cycle (it treats every kind as a directed from -> to edge), so
        # the dependency is already recorded and no parallel `needs` row is attempted.
        inverse = any(
            isinstance(row, dict)
            and str(row.get("from_project")) == str(edge["to_id"])
            and str(row.get("to_project")) == str(edge["from_id"])
            and row.get("kind") == "blocks"
            for row in rows or []
        )
        if inverse:
            record(
                "project_dependencies.create",
                f"{edge['from_key']} needs {edge['to_key']}",
                "skipped",
                "recorded as the inverse blocks edge from meta.depends_on (surface gap "
                "surface-needs-blocks-inverse: a needs row over it is refused as a cycle)",
            )
            continue
        payload = {
            "programme_id": programme_id,
            "from_project": edge["from_id"],
            "to_project": edge["to_id"],
            "kind": "needs",
            "meta": {"source": "A3 remediation plan (conveyor-remediation-plan/v1)"},
        }
        harness_write(
            "project_dependencies.create",
            payload,
            evidence,
            read_action="project_dependencies.list",
            read_input={"project_id": edge["from_id"]},
            read_match=[f"to_project={edge['to_id']}", "kind=needs"],
        )
        record(
            "project_dependencies.create",
            f"{edge['from_key']} needs {edge['to_key']}",
            "applied",
            "kind needs",
        )

    # 4. tranches 0-13: re-baseline in place
    tranches = live_tranches(programme_id)
    by_number = {int(t.get("number") or 0): t for t in tranches}
    for update in plan_doc["acts"]["tranches"]["update"]:
        number = int(update["number"])
        row = by_number.get(number)
        if row is None:
            record("tranches.update", f"tranche {number}", "blocked", "no live tranche row")
            continue
        if row.get("state") != "planned":
            record(
                "tranches.update",
                f"tranche {number}",
                "blocked",
                f"state is {row.get('state')!r}, not planned",
            )
            continue
        payload: dict[str, Any] = {
            "id": row.get("id"),
            "name": update["name"],
            "entry_criteria": update["entry_criteria"],
            "exit_criteria": update["exit_criteria"],
        }
        include_baseline = bool(change_ref and programme_baseline_id)
        if include_baseline:
            payload["baseline_ref"] = programme_baseline_id
            payload["change_ref"] = change_ref
        same = (
            row.get("name") == update["name"]
            and row.get("entry_criteria") == update["entry_criteria"]
            and row.get("exit_criteria") == update["exit_criteria"]
            and (
                not include_baseline
                or str(row.get("baseline_ref")) == str(programme_baseline_id)
            )
        )
        if same:
            record("tranches.update", f"tranche {number}", "skipped", "plan fields current")
            continue
        version = row.get("version")
        harness_write(
            "tranches.update",
            payload,
            evidence,
            read_action="tranches.list",
            read_input={"programme_id": programme_id, "include_retired": True},
            read_match=[f"id={row.get('id')}"],
            if_match=version if isinstance(version, int) else None,
        )
        record(
            "tranches.update",
            f"tranche {number}",
            "applied",
            (
                "name, entry/exit criteria, baseline_ref"
                if include_baseline
                else "name, entry/exit criteria (baseline_ref pending approved --change-ref)"
            ),
        )

    # 5. old rows beyond the plan: superseded history
    for retire in plan_doc["acts"]["tranches"]["retire"]:
        number = int(retire["number"])
        row = by_number.get(number)
        if row is None:
            record("tranches.retire", f"tranche {number}", "skipped", "row absent")
            continue
        if row.get("state") == "retired":
            record("tranches.retire", f"tranche {number}", "skipped", "already retired")
            continue
        version = row.get("version")
        harness_write(
            "tranches.retire",
            {"id": row.get("id"), "reason": retire["reason"]},
            evidence,
            read_action="tranches.list",
            read_input={"programme_id": programme_id, "include_retired": True},
            read_match=[f"id={row.get('id')}", "state=retired"],
            if_match=version if isinstance(version, int) else None,
        )
        record("tranches.retire", f"tranche {number}", "applied", "superseded history")

    # 6. architecture contract requests (approval by a distinct approver; never approved here)
    for contract in plan_doc["acts"]["architecture_contracts"]:
        existing = harness_read("architecture.contracts_list", {"project_id": contract["project_id"]})
        rows = existing.get("items") if isinstance(existing, dict) else []
        present = any(
            isinstance(row, dict)
            and row.get("phase_code") == contract["phase_code"]
            and row.get("kind") == contract["kind"]
            and row.get("status") in ("draft", "live")
            for row in rows or []
        )
        if present:
            record(
                "architecture.contracts_request",
                contract["project_key"],
                "skipped",
                "contract present",
            )
            continue
        payload = {
            "project_id": contract["project_id"],
            "kind": contract["kind"],
            "phase_code": contract["phase_code"],
            "title": contract["title"],
            "purpose": contract["purpose"],
            "scope": contract["scope"],
            "review_date": contract["review_date"],
            "body": contract["body"],
        }
        harness_write(
            "architecture.contracts_request",
            payload,
            evidence,
            read_action="architecture.contracts_get",
            read_id_from_output="id",
        )
        record(
            "architecture.contracts_request",
            contract["project_key"],
            "applied",
            f"{contract['kind']} (phase {contract['phase_code']}); approval by a distinct "
            "approver pending",
        )

    # 7. WBS skeleton and scope baselines via projects.baseline (needs charter + cards)
    for baseline in plan_doc["acts"]["scope_baselines"]:
        key = str(baseline["project_key"])
        project_id = str(baseline["project_id"])
        pm = harness_read("pm.get", {"project_id": project_id})
        gates_list = pm.get("gates") if isinstance(pm, dict) else []
        charter = next(
            (
                g
                for g in gates_list or []
                if isinstance(g, dict) and g.get("gate") == "charter"
            ),
            None,
        )
        if not (charter and charter.get("status") == "approved"):
            record(
                "projects.baseline",
                key,
                "blocked",
                "charter_gate_not_approved (projects.baseline requires an approved charter gate)",
            )
            continue
        missing_cards = [wp for wp in baseline["work_packages"] if not cards.get(str(wp))]
        if missing_cards:
            record(
                "projects.baseline",
                key,
                "blocked",
                f"work_package_card_missing: {len(missing_cards)} work_package node(s) carry "
                "no card_id (projects.baseline requires one per work_package)",
            )
            continue
        existing_baselines = harness_read("baselines.list", {"project_id": project_id})
        baseline_rows = (
            existing_baselines.get("items") if isinstance(existing_baselines, dict) else []
        )
        if any(
            isinstance(row, dict) and str(row.get("kind") or "scope") == "scope"
            for row in baseline_rows or []
        ):
            record("projects.baseline", key, "skipped", "a scope baseline already exists")
            continue
        nodes = plan_doc["acts"].get("wbs_nodes") or []
        project_nodes = [n for n in nodes if str(n.get("project_id")) == project_id]
        phases = sorted(
            (n for n in project_nodes if n.get("kind") == "phase"),
            key=lambda n: (n.get("position") if n.get("position") is not None else 0, str(n.get("title"))),
        )
        children = [n for n in project_nodes if n.get("kind") != "phase"]
        wbs_payload = []
        phase_index = {}
        for phase in phases:
            phase_index[str(phase.get("id"))] = len(wbs_payload)
            wbs_payload.append({"kind": "phase", "title": phase.get("title")})
        for node in sorted(
            children,
            key=lambda n: (
                0 if n.get("kind") == "work_package" else 1,
                n.get("position") if n.get("position") is not None else 0,
                str(n.get("title")),
            ),
        ):
            parent_index = phase_index.get(str(node.get("parent_id")))
            item = {
                "kind": node.get("kind"),
                "title": node.get("title"),
                "parent_index": parent_index,
            }
            if node.get("kind") == "work_package":
                item["card_id"] = cards.get(str(node.get("id")))
            wbs_payload.append(item)
        harness_write(
            "projects.baseline",
            {
                "project_id": project_id,
                "wbs": wbs_payload,
                "baseline_kind": "scope",
            },
            evidence,
            read_action="baselines.get",
            read_id_from_output="baseline_id",
        )
        record(
            "projects.baseline",
            key,
            "applied",
            f"scope baseline from {len(wbs_payload)} WBS nodes; baseline gate opened for a "
            "distinct approver",
        )

    # 8. benefit links: unlink legacy/unmatched rows, create the schedule links
    programme_id_str = str(programme_id)
    links_payload = harness_read("benefits.link_list", {"programme_id": programme_id_str})
    live_links = links_payload.get("items") if isinstance(links_payload, dict) else []
    live_links = [row for row in live_links or [] if isinstance(row, dict)]
    unlink_approvals = live_approvals()
    for unlink in plan_doc["acts"]["programme_definition"]["benefit_links_unlink"]:
        current = next((row for row in live_links if str(row.get("id")) == str(unlink["id"])), None)
        if current is None:
            record("benefits.unlink", unlink["benefit"], "skipped", "link absent")
            continue
        gates_unlink = benefit_unlink_gates(unlink_approvals, str(unlink["id"]), "approved")
        if not gates_unlink:
            record(
                "benefits.unlink",
                f"{unlink['benefit']} {str(unlink.get('output_ref'))[:24]}",
                "blocked",
                f"no approved benefits.unlink gate for {benefit_unlink_target(str(unlink['id']))} "
                "(--request-gates opens it; a distinct approver decides it)",
            )
            continue
        version = current.get("version")
        harness_write(
            "benefits.unlink",
            {"id": unlink["id"]},
            evidence,
            read_action="benefits.get",
            read_input={"id": unlink["benefit_id"]},
            if_match=version if isinstance(version, int) else None,
            approval_id=gates_unlink[-1].get("id"),
        )
        after = harness_read("benefits.link_list", {"programme_id": programme_id_str})
        remaining = after.get("items") if isinstance(after, dict) else []
        if any(isinstance(row, dict) and str(row.get("id")) == str(unlink["id"]) for row in remaining or []):
            raise Stop(f"benefits.unlink {unlink['id']} read back still present")
        record(
            "benefits.unlink",
            f"{unlink['benefit']} {str(unlink.get('output_ref'))[:24]}",
            "applied",
            unlink["reason"][:80],
        )
    for link in plan_doc["acts"]["programme_definition"]["benefit_links_create"]:
        already = any(
            str(row.get("benefit_id")) == str(link["benefit_id"])
            and str(row.get("output_ref")) == str(link["output_ref"])
            for row in live_links
        )
        if already:
            record("benefits.link", f"{link['benefit']} {link['output_ref'][:8]}", "skipped", "link exists")
            continue
        # benefits.link requires output_ref to name a live wbs_node of the programme; the A3
        # skeleton nodes are recorded only through projects.baseline (blocked on approved
        # charter gates and work_package cards), so an unrecorded node is reported blocked
        # with no doomed write.
        if harness_read_optional("wbs.get", {"id": link["output_ref"]}) is None:
            record(
                "benefits.link",
                f"{link['benefit']} {link['output_ref'][:8]}",
                "blocked",
                "output_ref names no wbs_node of this programme: the A3 WBS skeleton is not "
                "recorded (projects.baseline blocked on charter gates and work_package cards; "
                "gaps prerequisite-charter-gate, prerequisite-work-package-card)",
            )
            continue
        payload = {
            "programme_id": programme_id_str,
            "benefit_id": link["benefit_id"],
            "output_ref": link["output_ref"],
            "capability_ref": link["capability_ref"],
            "operational_outcome": link["operational_outcome"],
            "strategic_objective": link["strategic_objective"],
            "kind": link.get("kind") or "benefit",
        }
        harness_write(
            "benefits.link",
            payload,
            evidence,
            read_action="benefits.link_list",
            read_input={"programme_id": programme_id_str},
            read_match=[f"benefit_id={link['benefit_id']}", f"output_ref={link['output_ref']}"],
        )
        record(
            "benefits.link",
            f"{link['benefit']} {link['output_ref'][:8]}",
            "applied",
            f"source {link['source']}",
        )

    # 9. untranched rows: reported blocked, never forced
    for row in plan_doc["acts"]["archive_rows"]:
        record("projects.archive", row["key"], "blocked", row["blocked"])

    # 10. authorise tranche 0 ONLY on the accepted baseline and an approved gate
    zero = by_number.get(0)
    if zero is None:
        record("tranches.reopen", "tranche 0", "blocked", "tranche 0 row absent")
    elif zero.get("state") == "authorised":
        record("tranches.reopen", "tranche 0", "skipped", "already authorised")
    elif zero.get("state") not in ("closed", "authorised"):
        record(
            "tranches.reopen",
            "tranche 0",
            "blocked",
            f"tranche 0 is {zero.get('state')!r}; tranches.reopen accepts only closed or "
            "authorised (surface gap: planned-genesis authorisation)",
        )
    else:
        gate = gates.get("tranche_reopen_gate")
        if not gate:
            record(
                "tranches.reopen",
                "tranche 0",
                "blocked",
                "no approved tranche.reopen gate naming tranche 0 (request-gates; a distinct "
                "approver decides it)",
            )
        else:
            harness_write(
                "tranches.reopen",
                {
                    "tranche_id": zero.get("id"),
                    "approval_id": gate,
                    "to_state": "authorised",
                    "reason": AUTHORISE_REASON,
                    "decision_ref": decision_ref,
                },
                evidence,
                read_action="tranches.list",
                read_input={"programme_id": programme_id, "include_retired": True},
                read_match=[f"id={zero.get('id')}", "state=authorised"],
                approval_id=gate,
            )
            record("tranches.reopen", "tranche 0", "applied", "state authorised")

    return {"schema": APPLY_SCHEMA, "decision_ref": decision_ref, "acts": acts}


# ── CLI ───────────────────────────────────────────────────────────────────────────────────


def load_cards(path: str | None) -> dict[str, str]:
    if not path:
        return {}
    raw = load_json(Path(path), "--cards")
    if not isinstance(raw, dict):
        raise Stop("--cards FILE must be a JSON object mapping work_package node id to card id")
    return {str(k): str(v) for k, v in raw.items()}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Plan, preflight, request gates and apply the A4 re-baseline recording.",
    )
    parser.add_argument("--plan", default=DEFAULT_PLAN, help="A3 remediation plan JSON")
    parser.add_argument("--root", default=str(ROOT), help="repository root for plan-relative sources")
    parser.add_argument("--trace-matrix", help="override the A2 trace matrix path")
    parser.add_argument("--programme-id", default=DEFAULT_PROGRAMME)
    parser.add_argument("--decision-ref", help="owner acceptance decision document UUID")
    parser.add_argument("--change-ref", help="approved change register item UUID for baseline_ref")
    parser.add_argument("--cards", help="JSON mapping work_package node id to card id")
    parser.add_argument("--evidence", help="evidence path for writes (must exist)")
    parser.add_argument("--dry-run", action="store_true", help="print the plan; invoke nothing")
    parser.add_argument("--preflight", action="store_true", help="check live surface and gates")
    parser.add_argument("--request-gates", action="store_true", help="open pending gates")
    parser.add_argument("--apply", action="store_true", help="record the re-baseline")
    parser.add_argument("--json", help="write the result JSON to this path")
    parser.add_argument("--quiet", action="store_true", help="print results without chatter")
    args = parser.parse_args(argv)

    global QUIET
    QUIET = bool(args.quiet)
    modes = [args.preflight, args.request_gates, args.apply]
    if sum(1 for mode in modes if mode) > 1:
        fail("--preflight, --request-gates and --apply are exclusive", 2)
    if args.preflight or args.request_gates or args.apply:
        if not args.decision_ref:
            fail("--decision-ref UUID is required for --preflight/--request-gates/--apply", 2)
    if args.request_gates or args.apply:
        if not args.evidence:
            fail("--evidence PATH is required for --request-gates/--apply", 2)
        if not Path(args.evidence).is_file():
            fail(f"evidence path does not exist: {args.evidence}", 2)

    plan_path = Path(args.plan)
    root = Path(args.root)
    try:
        plan_doc = build_plan(plan_path, root=root, trace_matrix_arg=args.trace_matrix)
    except Stop as error:
        fail(str(error))

    result: dict[str, Any]
    exit_code = 0
    try:
        if args.apply:
            gates = preflight(
                plan_doc, decision_ref=args.decision_ref, programme_id=args.programme_id
            )
            if gates["missing"]:
                raise Stop(
                    "preflight refused (no write invoked): " + "; ".join(gates["missing"])
                )
            applied = apply_plan(
                plan_doc,
                gates,
                evidence=args.evidence,
                decision_ref=args.decision_ref,
                programme_id=args.programme_id,
                change_ref=args.change_ref,
                cards=load_cards(args.cards),
            )
            result = {
                "schema": APPLY_SCHEMA,
                "source": plan_doc["source"],
                "preflight": gates,
                **applied,
            }
            blocked = [act for act in applied["acts"] if act["status"] == "blocked"]
            if blocked:
                result["blocked_count"] = len(blocked)
        elif args.request_gates:
            result = request_gates(
                plan_doc,
                evidence=args.evidence,
                decision_ref=args.decision_ref,
                programme_id=args.programme_id,
            )
        elif args.preflight:
            gates = preflight(
                plan_doc, decision_ref=args.decision_ref, programme_id=args.programme_id
            )
            result = {"schema": PREFLIGHT_SCHEMA, "source": plan_doc["source"], **gates}
            if gates["missing"]:
                exit_code = 1
        else:
            result = plan_doc
    except Stop as error:
        fail(str(error))

    if args.json:
        output = Path(args.json)
        output.parent.mkdir(parents=True, exist_ok=True)
        output.write_text(json.dumps(result, indent=1, sort_keys=True) + "\n", encoding="utf-8")
    elif args.quiet:
        print(json.dumps(result, separators=(",", ":")))
    else:
        print(json.dumps(result, indent=2, sort_keys=True))
    if exit_code and not args.json:
        fail("preflight refused: " + "; ".join(result.get("missing") or []), exit_code)
    return exit_code


if __name__ == "__main__":
    sys.exit(main())
