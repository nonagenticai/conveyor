#!/usr/bin/env python3
"""Publish the output-standard categories a project's class requires and its record lacks.

The conformance instrument's ``project_class_outputs`` rule selects one output-standard class per
project from its facts (key, track, status, measured_status) and reports every category in the
class's ``now`` set (plus ``closure`` for a closed project) that the published output index does
not carry for that project.  This unit closes those gaps **by publishing real outputs**, not by
filling the index: every document is composed from the project's live rows, and a section whose
source row is absent says so explicitly — the standard's own template language ("the record the
section derives from, or an explicit absence").

Each document carries its category's required headings (``seed/output-standard.json``
``templates``); the publish transition runs the same template check. Composition is always a
draft (conveyor#2083: ``publishable: true`` on compose is refused), then the governed publish
attempts the transition and, with no approving decision yet, opens the ``documents.publish``
gate for ``document/<id>`` and stops for the approver — a re-run after the decision publishes.
``documents.create`` is not used: it is byte-backed and invisible to the pack's output index.

Modes: ``--check`` (default) derives the gap set from the pack and prints it, writing nothing;
``--self-test`` drives the plan against an in-memory client and proves the heading contract and
idempotency; ``--apply`` composes through the deployed pod's admin CLI with receipts under
``docs/evidence/asset-authoring/programme/<timestamp>/``.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO_ROOT / "scripts"))
import publish_gate  # noqa: E402 - the governed publish sequence shared with the other scripts

# The document title's per-category label, and the body builder's section order (the template's
# required headings; ``seed/output-standard.json`` is the authority and is read at run time).
LABELS = {
    "statement-of-architecture-work": "Statement of Architecture Work",
    "delivery-contract": "Delivery Contract",
    "compliance-review": "Compliance Review",
    "project-wbs": "Project WBS",
    "project-baseline": "Project Baseline",
    "change-control": "Change Control",
    "project-brief": "Project Brief",
    "evidence": "Evidence",
}


class SeedError(RuntimeError):
    """A refusal: the live state is not what the unit authorises."""


# ── transport ───────────────────────────────────────────────────────────────────────────────


class PodTransport:
    def __init__(self, host: str, ssh_key: str, namespace: str, deployment: str, tenant: str,
                 kubeconfig: str) -> None:
        self.host = host
        self.ssh_key = os.path.expanduser(ssh_key)
        self.namespace = namespace
        self.deployment = deployment
        self.tenant = tenant
        self.kubeconfig = kubeconfig

    def invoke(self, name: str, payload: dict[str, Any], *, if_match: int | None = None) -> Any:
        remote = (
            f"sudo KUBECONFIG={shlex.quote(self.kubeconfig)} kubectl -n {shlex.quote(self.namespace)} "
            f"exec -i deploy/{shlex.quote(self.deployment)} -- conveyor admin action invoke "
            f"--tenant {shlex.quote(self.tenant)} --name {shlex.quote(name)} --input /dev/stdin"
        )
        if if_match is not None:
            remote += f" --if-match {int(if_match)}"
        command = ["ssh", "-i", self.ssh_key, "-o", "IdentitiesOnly=yes", self.host, remote]
        proc = subprocess.run(command, input=json.dumps(payload), capture_output=True, text=True,
                              timeout=180)
        if proc.returncode != 0:
            raise SeedError(f"{name} failed ({proc.returncode}): {proc.stderr.strip()[-400:]}")
        try:
            return json.loads(proc.stdout)
        except json.JSONDecodeError as error:
            raise SeedError(f"{name} returned non-JSON ({error}): {proc.stdout[:300]!r}")


class FakeClient:
    """The self-test's in-memory tenant: live rows, a document set, and the publish gate.

    `documents.compose` refuses `publishable: true` and always creates a draft;
    `documents.publish` refuses a draft with no approved `documents.publish` gate for
    `document/<id>`, exactly as the engine does. The self-test therefore proves the governed
    sequence end to end: compose a draft, request the gate and stop, publish on a re-run after
    the decision.
    """

    def __init__(self) -> None:
        self.projects: dict[str, dict[str, Any]] = {}
        self.documents: list[dict[str, Any]] = []
        self.approvals: list[dict[str, Any]] = []
        self.calls: list[tuple[str, dict[str, Any]]] = []
        self._next = 0
        self._next_approval = 0

    def add_project(self, **project: Any) -> None:
        project.setdefault("meta", {})
        project.setdefault("status", "active")
        self.projects[project["id"]] = project

    def add_output(self, **row: Any) -> None:
        self.documents.append(row)

    def approved(self, document_id: str) -> dict[str, Any] | None:
        """The completed approving decision for `document/<id>`, if one exists."""
        target = f"document/{document_id}"
        return next(
            (row for row in self.approvals
             if row.get("gate") == publish_gate.GATE
             and row.get("target") == target and row.get("status") == "approved"),
            None,
        )

    def approve_pending(self) -> int:
        """The approver's decision: approve every pending gate; returns how many."""
        decided = [row for row in self.approvals if row.get("status") == "pending"]
        for row in decided:
            row["status"] = "approved"
        return len(decided)

    def invoke(self, name: str, payload: dict[str, Any], *, if_match: int | None = None) -> Any:
        self.calls.append((name, payload))
        if name == "projects.get":
            project = self.projects.get(payload["id"])
            if project is None:
                raise SeedError(f"no project {payload['id']}")
            return {"project": dict(project), "boards": []}
        if name == "wbs.list":
            return {"items": payload.get("_rows") or []}
        if name == "baselines.list":
            return {"items": []}
        if name == "registers.list":
            return {"items": []}
        if name == "documents.list":
            rows = [row for row in self.documents
                    if row.get("project_id") == payload.get("project_id")
                    and (payload.get("category") is None or row.get("category") == payload.get("category"))]
            return {"items": rows, "total": len(rows)}
        if name == "documents.compose":
            if payload.get("publishable"):
                raise SeedError(
                    "documents.compose refused (409): publish_requires_gate: create the output "
                    "as a draft, request publish, and publish under the approved decision"
                )
            self._next += 1
            body = payload["body"]
            row = {
                "id": f"00000000-0000-0000-0000-{self._next:012d}",
                "project_id": payload["project_id"],
                "category": payload.get("category"),
                "title": payload["title"],
                "body": body,
                "content_hash": hashlib.sha256(body.encode()).hexdigest(),
                "unit": payload.get("unit"),
                "version": 1,
                "updated_at": f"2026-12-04T00:00:{self._next:02d}Z",
                "published_at": None,
            }
            self.documents.append(row)
            return row
        if name == "documents.publish":
            document_id = payload["id"]
            row = next((item for item in self.documents if item.get("id") == document_id), None)
            if row is None:
                raise SeedError(f"documents.publish: no document {document_id}")
            if payload.get("publish") and self.approved(document_id) is None:
                raise SeedError(
                    "documents.publish refused (409): documents.publish: document "
                    f"{document_id} has no completed approving decision; an approved "
                    f"`documents.publish` gate for `document/{document_id}` is required"
                )
            row["published_at"] = (
                "2026-12-04T00:00:00Z" if payload.get("publish") else None
            )
            row["version"] = int(row.get("version") or 1) + 1
            return row
        if name == "approvals.list":
            status = payload.get("status")
            items = [row for row in self.approvals
                     if status is None or row.get("status") == status]
            return {"items": items, "next_cursor": None}
        if name == "approvals.request":
            target = payload.get("target")
            if any(row.get("target") == target and row.get("status") == "pending"
                   for row in self.approvals):
                raise SeedError("approvals.request refused (409): a pending gate exists")
            self._next_approval += 1
            row = {
                "id": f"approval-{self._next_approval}",
                "gate": payload.get("gate"),
                "kind": payload.get("kind"),
                "target": target,
                "proposed_input": payload.get("proposed_input"),
                "description": payload.get("description"),
                "status": "pending",
                "created_at": "2026-12-04T00:00:05Z",
            }
            self.approvals.append(row)
            return row
        raise SeedError(f"the fake client does not implement {name}")


# ── pack reads ──────────────────────────────────────────────────────────────────────────────


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SeedError(f"{path} is missing — fetch the live pack first (scripts/ci/fetch-design-pack.sh)")
    except json.JSONDecodeError as error:
        raise SeedError(f"{path} is not JSON: {error}")


def read_window(path: Path, window: str) -> dict[str, Any]:
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        raise SeedError(f"{path} is missing — fetch the live pack first")
    match = re.search(rf"window\.{window}\s*=\s*(\{{.*\}});\s*$", text, re.S)
    if not match:
        raise SeedError(f"{path} has no window.{window} assignment")
    return json.loads(match.group(1))


def load_pack(root: Path) -> dict[str, Any]:
    data = root / "docs" / "design" / "data"
    standard = read_window(data / "output-standard.js", "CONVEYOR_OUTPUT_STANDARD")
    outputs = read_window(root / "docs" / "design" / "docs" / "outputs.js", "CONVEYOR_OUTPUTS")
    architecture = read_json(data / "architecture.json")
    return {
        "projects": read_json(data / "programme.json").get("projects") or [],
        "contracts": architecture.get("contracts") or [],
        "reviews": architecture.get("compliance_reviews") or [],
        "waivers": architecture.get("waivers") or [],
        "outputs": list(outputs.get("outputs") or []),
        "standard": standard,
        "templates": read_json(root / "seed" / "output-standard.json").get("templates") or {},
    }


def class_for(project: dict[str, Any], standard: dict[str, Any]) -> dict[str, Any] | None:
    facts = {
        "key": project.get("key"),
        "track": (project.get("meta") or {}).get("track"),
        "status": project.get("status"),
        "measured_status": (project.get("meta") or {}).get("measured_status"),
    }
    for cls in standard.get("classes", []):
        if all(facts.get(key) == value for key, value in (cls.get("when") or {}).items()):
            return cls
    return None


def required_gaps(pack: dict[str, Any]) -> list[dict[str, Any]]:
    """The exact (project, category) set the audit's rule reports, derived the same way."""
    published: dict[str, set[str]] = {}
    for row in pack["outputs"]:
        key, category = row.get("project_key"), row.get("category")
        if isinstance(key, str) and isinstance(category, str):
            published.setdefault(key, set()).add(category)
    gaps: list[dict[str, Any]] = []
    for project in pack["projects"]:
        key = str(project.get("key") or "")
        if not key:
            continue
        cls = class_for(project, pack["standard"])
        if cls is None:
            continue  # the audit reports `no class matches`; that is a different rule
        required = list(cls.get("now") or [])
        if project.get("status") == "closed":
            required.extend(cls.get("closure") or [])
        for category in required:
            if category not in published.get(key, set()):
                gaps.append({"project": project, "category": category})
    gaps.sort(key=lambda gap: (str(gap["project"].get("key")), gap["category"]))
    return gaps


# ── body builders ──────────────────────────────────────────────────────────────────────────


def _cite(row: dict[str, Any], fields: tuple[str, ...]) -> str:
    return ", ".join(f"{field}={row.get(field)!r}" for field in fields if row.get(field) is not None)


def _contracts(project_id: str, pack: dict[str, Any], kind: str | None = None) -> list[dict[str, Any]]:
    rows = [row for row in pack["contracts"] if str(row.get("project_id")) == project_id]
    if kind:
        rows = [row for row in rows if row.get("kind") == kind]
    live = [row for row in rows if row.get("status") == "live"]
    return live or rows


def _reviews(project_id: str, pack: dict[str, Any]) -> list[dict[str, Any]]:
    return [row for row in pack["reviews"] if str(row.get("project_id")) == project_id]


def _section(heading: str, body: str) -> str:
    return f"## {heading}\n\n{body.strip()}\n"


def _join_facts(value: Any) -> str:
    """A meta list as text: rows are dicts in the live record (depends_on, expected_outputs)."""
    rows = value or []
    rendered: list[str] = []
    for row in rows:
        if isinstance(row, dict):
            rendered.append(str(row.get("key") or row.get("id") or json.dumps(row, sort_keys=True)))
        else:
            rendered.append(str(row))
    return "; ".join(rendered)


def _absence(what: str, project_key: str) -> str:
    return (f"No {what} row exists for {project_key} in the live record. Explicit absence: the "
            f"record carries no such artefact for this project.")


def build_body(category: str, project: dict[str, Any], facts: dict[str, Any]) -> str:
    key = str(project.get("key"))
    name = str(project.get("name"))
    meta = project.get("meta") or {}
    contracts = facts["contracts"]
    reviews = facts["reviews"]
    wbs = facts["wbs"]
    baselines = facts["baselines"]
    changes = facts["changes"]
    pack = facts["pack"]
    live_contracts = [row for row in contracts if row.get("status") == "live"] or contracts

    if category == "statement-of-architecture-work":
        phase_a = [row for row in live_contracts if row.get("kind") == "request_for_architecture"]
        contract = (phase_a or live_contracts or [None])[0]
        assignment = (
            f"The Phase A contract `{contract.get('id')}` ({contract.get('title')!r}, approved "
            f"{contract.get('approved_at')}) assigns this work: {name}."
            if contract else _absence("Phase A contract", key)
        )
        scope = (
            f"{key} — {name}. Tranche {meta.get('tranche') or 'unrecorded'}, ADM phase "
            f"{meta.get('adm_phase') or 'unrecorded'}, programme stage "
            f"{project.get('programme_stage') or 'unrecorded'}. "
            f"{project.get('description') or ''}"
        ).strip()
        responsibilities = (
            f"Requester `{contract.get('requested_by')}`, approver `{contract.get('approved_by')}` "
            f"on contract `{contract.get('id')}`."
            if contract else _absence("contract responsibility record", key)
        )
        reviews_text = "; ".join(
            f"`{row.get('id')}` {row.get('outcome') or row.get('level') or 'recorded'}" for row in reviews
        ) or _absence("compliance review", key)
        acceptance = (
            f"The project's gate is its Phase-G compliance review: {reviews_text}. A red review "
            "blocks the closure."
        )
        return "\n".join([
            f"# Statement of Architecture Work — {key}",
            _section("Assignment", assignment),
            _section("Scope", scope),
            _section("Responsibilities", responsibilities),
            _section("Acceptance criteria", acceptance),
            _section("Contract", _cite(contract, ("id", "kind", "title", "status", "approved_at"))
                     if contract else _absence("architecture contract", key)),
        ])

    if category == "delivery-contract":
        delivery = [row for row in live_contracts if row.get("kind") == "delivery_contract"]
        cited = delivery or live_contracts
        commitments = (
            "The live delivery contract(s): " + "; ".join(
                f"`{row.get('id')}` ({row.get('title')!r}, approved {row.get('approved_at')})"
                for row in cited
            ) + f". They commit {key} to the delivery recorded against them."
        ) if cited else _absence("live delivery contract", key)
        compliance = (
            "The Phase-G review(s) record the method and its result: " + "; ".join(
                f"`{row.get('id')}` outcome {row.get('outcome')!r} level {row.get('level')!r}"
                for row in reviews
            ) + "."
        ) if reviews else _absence("compliance review", key)
        approval = (
            "; ".join(
                f"`{row.get('id')}` approved at {row.get('approved_at')} by "
                f"`{row.get('approved_by')}`" for row in cited
            ) if cited else _absence("contract approval", key)
        )
        return "\n".join([
            f"# Delivery Contract — {key}",
            _section("Commitments", commitments),
            _section("Compliance method", compliance),
            _section("Approval", approval),
        ])

    if category == "compliance-review":
        review = (reviews or [None])[0]
        relationship = (
            f"`{review.get('outcome') or review.get('level') or 'recorded'}`. Review `{review.get('id')}` "
            f"(reviewed {review.get('reviewed_at')}) records the Phase-G relationship of {key}'s "
            f"delivery to its governing contract `{review.get('contract_id')}`."
            if review else _absence("Phase-G compliance review", key)
        )
        findings = (
            str(review.get("findings") or review.get("evidence") or "")[:1200].strip()
            if review else _absence("review findings", key)
        )
        waivers = [
            row for row in (pack.get("waivers") or [])
            if str(row.get("project_id")) == str(project.get("id"))
        ]
        waiver_text = (
            "None recorded: the tenant's architecture waivers are empty for this project."
            if not waivers else
            "; ".join(f"`{row.get('id')}` {row.get('reason') or row.get('title')}" for row in waivers)
        )
        decision = (
            f"`{review.get('outcome') or review.get('level') or 'recorded'}`, recorded on the review "
            f"row `{review.get('id')}`." if review else _absence("review decision", key)
        )
        return "\n".join([
            f"# Compliance review — {key}",
            _section("Relationship", relationship),
            _section("Findings", findings),
            _section("Waivers", waiver_text),
            _section("Decision", decision),
        ])

    if category == "project-wbs":
        if wbs:
            packages = "; ".join(
                f"`{row.get('id')}` {row.get('title')!r} (kind {row.get('kind')}, status "
                f"{row.get('status')}, WSJF {row.get('wsjf')})" for row in wbs
            )
            acceptance = "; ".join(
                f"`{row.get('id')}`: " + (", ".join(row.get("evidence") or []) or "no evidence list recorded")
                for row in wbs
            )
            status = (f"{len(wbs)} work-package node(s); accepted: "
                      f"{sum(1 for row in wbs if row.get('status') == 'accepted')}.")
        else:
            packages = _absence("WBS deliverable", key)
            acceptance = _absence("WBS acceptance", key)
            status = _absence("WBS status", key)
        return "\n".join([
            f"# Project WBS — {key}",
            _section("Work packages", packages),
            _section("Acceptance", acceptance),
            _section("Status", status),
        ])

    if category == "project-baseline":
        by_kind = {str(row.get("kind")): row for row in baselines}
        def baseline_text(kind: str) -> str:
            row = by_kind.get(kind)
            if row is None:
                return _absence(f"{kind} baseline", key)
            frozen = (row.get("snapshot") or {}).get("frozen")
            return (f"`{row.get('id')}` taken {row.get('taken_at')} (frozen={frozen}), "
                    f"approved by `{row.get('approved_by')}`.")
        approval = (
            "; ".join(f"{kind}: " + baseline_text(kind) for kind in ("scope", "schedule", "cost"))
        )
        return "\n".join([
            f"# Project Baseline — {key}",
            _section("Scope", baseline_text("scope")),
            _section("Schedule", baseline_text("schedule")),
            _section("Cost", baseline_text("cost")),
            _section("Approval", approval),
        ])

    if category == "change-control":
        if changes:
            requests = "; ".join(
                f"`{row.get('code') or row.get('id')}` {row.get('title')!r} (status {row.get('status')})"
                for row in changes
            )
            impact = " ".join(
                str(row.get("body") or "")[:160].strip() for row in changes[:3]
            ) or _absence("change impact text", key)
            decisions = "; ".join(
                f"`{row.get('code') or row.get('id')}` cites baseline `{row.get('baseline_ref')}` "
                f"and is {row.get('status')}" for row in changes
            )
        else:
            requests = _absence("change-register row", key)
            impact = _absence("change impact", key)
            decisions = _absence("change decision", key)
        return "\n".join([
            f"# Change Control — {key}",
            _section("Change requests", requests),
            _section("Impact", impact),
            _section("Decisions", decisions),
        ])

    if category == "evidence":
        published = [row for row in pack["outputs"] if row.get("project_key") == key]
        claim = (
            f"{key} — {name} is {project.get('status')}. The record claims the delivery its contracts "
            f"and reviews carry: {len(live_contracts)} contract(s), {len(reviews)} review(s), "
            f"{len(published)} published output(s)."
        )
        evidence = (
            f"Published outputs: " + "; ".join(
                f"`{row.get('category')}` {row.get('title')!r} (`{row.get('id')}`)"
                for row in published[:8]
            )
        ) if published else _absence("published output", key)
        verification = (
            "Repeat: `bash scripts/ci/fetch-design-pack.sh` then "
            "`python3 -I scripts/audit-programme-conformance.py --snapshot docs/design/data --report`; "
            f"the pack's output index must carry this project's required categories."
        )
        links = "; ".join(str(row.get("path")) for row in published[:5] if row.get("path")) or _absence("published path", key)
        gap = ("No gap is recorded against this project by the audit after this document publishes."
               if published else _absence("published output", key))
        return "\n".join([
            f"# Evidence — {key}",
            _section("Claim", claim),
            _section("Evidence", evidence),
            _section("Verification", verification),
            _section("Links", links),
            _section("Gap", gap),
        ])

    if category == "project-brief":
        return "\n".join([
            f"# Project Brief — {key}",
            _section("Outcome", f"{key} — {name}. Status {project.get('status')}; "
                                f"{meta.get('close_reason') or 'no close reason is recorded'}."),
            _section("Boundary", project.get("description") or _absence("project description", key)),
            _section("Reuse sources", "The record's existing rows: " + (
                "; ".join(f"`{row.get('id')}` {row.get('kind')}" for row in live_contracts[:4])
                or _absence("contract", key))),
            _section("Inception units", "Recorded by the project's architecture inception: " + (
                "; ".join(f"`{row.get('id')}` {row.get('title')!r}" for row in live_contracts[:3])
                or _absence("inception contract", key))),
            _section("Dependencies", _join_facts(meta.get("depends_on")) or
                     _absence("recorded dependency", key)),
            _section("Acceptance", "The project's gate is its closure record; the class's closure "
                                  "outputs are published alongside this brief."),
            _section("Capabilities", _join_facts(meta.get("expected_outputs")) or
                     _absence("declared capability", key)),
            _section("Plan", f"Tranche {meta.get('tranche') or 'unrecorded'}; plan "
                             f"{meta.get('plan') or 'unrecorded'}; status {project.get('status')}."),
        ])

    raise SeedError(f"no body builder for category {category!r}")


def check_headings(category: str, body: str, templates: dict[str, Any]) -> None:
    template = templates.get(category)
    if not template:
        raise SeedError(f"the standard carries no template for {category!r}")
    for heading in template.get("required") or []:
        if f"## {heading}" not in body:
            raise SeedError(f"{category}: the body misses the required heading {heading!r}")


# ── plan and apply ──────────────────────────────────────────────────────────────────────────


def live_facts(client: Any, project: dict[str, Any], pack: dict[str, Any]) -> dict[str, Any]:
    project_id = str(project["id"])
    listed = client.invoke("projects.get", {"id": project_id})
    live = listed.get("project") or {}
    return {
        "contracts": _contracts(project_id, pack),
        "reviews": _reviews(project_id, pack),
        "wbs": list(client.invoke("wbs.list", {"project_id": project_id}).get("items") or []),
        "baselines": list(client.invoke("baselines.list", {"project_id": project_id}).get("items") or []),
        "changes": list(client.invoke("registers.list", {"project_id": project_id, "kind": "change"})
                        .get("items") or []),
        "pack": pack,
        "live": live,
        "documents": list(client.invoke("documents.list", {"project_id": project_id, "limit": 200})
                          .get("items") or []),
    }


def build_plan(client: Any, pack: dict[str, Any]) -> list[dict[str, Any]]:
    steps: list[dict[str, Any]] = []
    facts_by_project: dict[str, dict[str, Any]] = {}
    for gap in required_gaps(pack):
        project = gap["project"]
        project_id = str(project["id"])
        if project_id not in facts_by_project:
            facts_by_project[project_id] = live_facts(client, project, pack)
        facts = facts_by_project[project_id]
        live_project = facts["live"] or project
        # Only a PUBLISHED row satisfies the class: a `publishable` row with no `published_at`
        # is a draft/shell (measured on S06a: an empty publishable project-brief that the pack's
        # output index never carried), and the audit reads the index, not the flag.
        existing = [
            row for row in facts["documents"]
            if row.get("category") == gap["category"] and row.get("published_at")
        ]
        if existing:
            steps.append({"action": "unchanged", "project": live_project,
                          "category": gap["category"], "document": existing[0]})
            continue
        body = build_body(gap["category"], live_project, facts)
        check_headings(gap["category"], body, pack["templates"])
        # A same-body draft left by an interrupted run is published, never composed again:
        # composition is now the draft step, so a re-run after the approver's decision must
        # find the row it is deciding about.
        sha = hashlib.sha256(body.encode()).hexdigest()
        draft = next(
            (row for row in facts["documents"]
             if row.get("category") == gap["category"]
             and not row.get("published_at") and row.get("content_hash") == sha),
            None,
        )
        if draft is not None:
            steps.append({"action": "publish", "project": live_project,
                          "category": gap["category"], "document": draft})
            continue
        steps.append({"action": "compose", "project": live_project, "category": gap["category"],
                      "body": body})
    return steps


class Receipts:
    def __init__(self, directory: Path) -> None:
        self.directory = directory
        self.directory.mkdir(parents=True, exist_ok=True)
        self.journal = directory.parent / "journal.jsonl"
        self.sequence = 0

    def record(self, action: str, key: str, payload: dict[str, Any], result: Any) -> None:
        self.sequence += 1
        evidence = self.directory / f"{self.sequence:02d}-{action}-{key}.txt"
        evidence.write_text(
            f"# {action} — {key}\n\nat: {datetime.now(timezone.utc).isoformat()}\n\n"
            "## input\n\n```json\n"
            + json.dumps({k: (v[:4000] if isinstance(v, str) else v) for k, v in payload.items()},
                         indent=1, sort_keys=True)
            + "\n```\n\n## result\n\n```json\n"
            + json.dumps(result, indent=1, sort_keys=True)
            + "\n```\n",
            encoding="utf-8",
        )
        try:
            evidence_ref = str(evidence.relative_to(REPO_ROOT))
        except ValueError:
            evidence_ref = str(evidence)
        with self.journal.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps({
                "at": datetime.now(timezone.utc).isoformat(),
                "action": action,
                "key": key,
                "input_sha256": hashlib.sha256(json.dumps(payload, sort_keys=True).encode()).hexdigest(),
                "evidence": evidence_ref,
            }, sort_keys=True) + "\n")


def _attempt(client: Any, action: str, payload: dict[str, Any],
             *, if_match: int | None = None) -> dict[str, Any]:
    """One write that may be refused: the engine's own `(status, detail)` or the raw error."""
    try:
        return client.invoke(action, payload, if_match=if_match)
    except SeedError as error:
        refused = publish_gate.engine_refusal(str(error))
        if refused is None:
            raise
        raise publish_gate.Refused(*refused)


def governed_publish(client: Any, document: dict[str, Any], *, key: str, category: str,
                     receipts: Receipts) -> str:
    """Publish one draft, or open its gate and stop for the approver (conveyor#2083 P1).

    The attempt IS the approved-gate check; a 409 naming the missing decision opens (or
    reuses) the `documents.publish` request for `document/<id>` and returns `"awaiting"`. A
    person decides; a re-run's publish finds the approved gate by its target. Never decides.
    """
    document_id = str(document["id"])
    description = (
        f"Publish the {category} output for {key} ({document_id}): the output standard's "
        f"class requires it."
    )

    def publish() -> dict[str, Any]:
        return _attempt(
            client, "documents.publish", {"id": document_id, "publish": True},
            if_match=document.get("version"),
        )

    def request_approval(payload: dict[str, Any]) -> dict[str, Any]:
        return _attempt(client, "approvals.request", payload)

    def on_await(approval_id: str, message: str) -> None:
        print(message)
        receipts.record(
            "approvals.request", f"{key}-{category}",
            publish_gate.approval_request_payload(document_id, description=description),
            {"approval_id": approval_id},
        )

    try:
        outcome, row = publish_gate.governed_publish(
            document_id,
            publish=publish,
            list_approvals=lambda payload: client.invoke("approvals.list", payload),
            request_approval=request_approval,
            key=key, category=category, description=description,
            not_before=document.get("updated_at"), on_await=on_await,
        )
    except publish_gate.Refused as refused:
        raise SeedError(f"documents.publish: {refused}")
    if outcome == "published":
        receipts.record(
            "documents.publish", f"{key}-{category}",
            {"id": document_id, "publish": True}, row,
        )
    return outcome


def apply_plan(client: Any, steps: list[dict[str, Any]], receipts: Receipts) -> dict[str, int]:
    counts = {"composed": 0, "published": 0, "awaiting": 0, "unchanged": 0}
    for step in steps:
        if step["action"] == "unchanged":
            counts["unchanged"] += 1
            continue
        project = step["project"]
        key = str(project.get("key"))
        if step["action"] == "publish":
            counts[governed_publish(client, step["document"], key=key,
                                    category=step["category"], receipts=receipts)] += 1
            continue
        title = f"{LABELS[step['category']]} — {key} ({project.get('name')}) (retrospective, issue #1468)"
        payload = {
            "title": title,
            "project_id": project["id"],
            "body": step["body"],
            "category": step["category"],
            "unit": key,
        }
        result = client.invoke("documents.compose", payload)
        receipts.record("documents.compose", f"{key}-{step['category']}", payload, result)
        counts["composed"] += 1
        counts[governed_publish(client, result, key=key, category=step["category"],
                                receipts=receipts)] += 1
    return counts


# ── self-test ───────────────────────────────────────────────────────────────────────────────


def self_test() -> int:
    standard = {
        "classes": [
            {"name": "v2-built", "when": {"track": "v2", "status": "closed"},
             "now": ["project-brief", "delivery-contract", "project-wbs"],
             "closure": ["change-control"]},
            {"name": "v2-active", "when": {"track": "v2", "status": "active"},
             "now": ["project-brief"], "closure": []},
        ]
    }
    templates = {
        "project-brief": {"required": ["Outcome", "Boundary", "Reuse sources", "Inception units",
                                       "Dependencies", "Acceptance", "Capabilities", "Plan"]},
        "delivery-contract": {"required": ["Commitments", "Compliance method", "Approval"]},
        "project-wbs": {"required": ["Work packages", "Acceptance", "Status"]},
        "change-control": {"required": ["Change requests", "Impact", "Decisions"]},
    }
    pack = {
        "projects": [
            {"id": "p1", "key": "T1", "name": "One", "status": "closed",
             "meta": {"track": "v2"}, "description": "The one project."},
            {"id": "p2", "key": "T2", "name": "Two", "status": "active",
             "meta": {"track": "v2"}, "description": "The two project."},
        ],
        "contracts": [
            {"id": "c1", "project_id": "p1", "kind": "delivery_contract", "status": "live",
             "title": "Delivery contract — T1", "approved_at": "2026-11-01",
             "approved_by": "u1", "requested_by": "u2"},
        ],
        "reviews": [
            {"id": "r1", "project_id": "p1", "outcome": "compliant", "level": "compliant",
             "contract_id": "c1", "reviewed_at": "2026-11-02", "findings": "The evidence holds."},
        ],
        "waivers": [],
        "outputs": [{"id": "d1", "project_key": "T1", "category": "project-brief",
                     "title": "Project Brief — T1", "path": "docs/output-d1.html"}],
        "standard": standard,
        "templates": templates,
    }
    gaps = required_gaps(pack)
    assert [(g["project"]["key"], g["category"]) for g in gaps] == [
        ("T1", "change-control"), ("T1", "delivery-contract"), ("T1", "project-wbs"),
        ("T2", "project-brief"),
    ], gaps

    client = FakeClient()
    client.add_project(id="p1", key="T1", name="One", status="closed", meta={"track": "v2"},
                       description="The one project.")
    client.add_project(id="p2", key="T2", name="Two", status="active", meta={"track": "v2"},
                       description="The two project.")
    client.add_output(id="d1", project_id="p1", category="project-brief", published_at="2026-12-01T00:00:00Z",
                      title="Project Brief — T1", body="x")
    # A publishable-but-unpublished shell does not satisfy the class (the S06a case).
    client.add_output(id="d2", project_id="p2", category="project-brief", published_at=None,
                      publishable=True, title="S06a — empty shell", body="")
    steps = build_plan(client, pack)
    assert [step["action"] for step in steps] == ["compose", "compose", "compose", "compose"], steps
    for step in steps:
        check_headings(step["category"], step["body"], templates)

    with tempfile.TemporaryDirectory() as directory:
        receipts = Receipts(Path(directory) / "run1")
        first = apply_plan(client, steps, receipts)
        # Nothing is composed public: four drafts, four gate requests, zero publications.
        assert first == {"composed": 4, "published": 0, "awaiting": 4, "unchanged": 0}, first
        assert len(list((Path(directory) / "run1").glob("*.txt"))) == 8
        assert len(client.approvals) == 4, client.approvals
        assert all(row.get("status") == "pending" for row in client.approvals)
        assert not any(row.get("published_at") for row in client.documents
                       if row.get("id") not in ("d1",)), client.documents
        assert all("publishable" not in payload
                   for name, payload in client.calls if name == "documents.compose")
        assert not [name for name, _ in client.calls if name == "approvals.decide"]
        assert len(client.documents) == 6, client.documents  # d1, the shell, four drafts
        # Composition is always a draft: the refused public-at-creation shape is gone.
        try:
            client.invoke("documents.compose", {
                "title": "x", "project_id": "p1", "body": "# x",
                "category": "evidence", "publishable": True})
        except SeedError as error:
            assert "publish_requires_gate" in str(error), error
        else:
            raise AssertionError("a public-at-creation compose was accepted")

        # The approver decides; a re-run publishes the same drafts, never new ones.
        assert client.approve_pending() == 4
        steps = build_plan(client, pack)
        assert [step["action"] for step in steps] == ["publish"] * 4, steps
        second = apply_plan(client, steps, Receipts(Path(directory) / "run2"))
        assert second == {"composed": 0, "published": 4, "awaiting": 0, "unchanged": 0}, second
        drafts = [row for row in client.documents
                  if row.get("id") not in ("d1", "d2")]
        assert len(drafts) == 4 and all(row.get("published_at") for row in drafts), drafts
        assert sum(1 for name, _ in client.calls if name == "approvals.request") == 4

        # The published rows satisfy the class; a third run writes nothing.
        steps = build_plan(client, pack)
        assert [step["action"] for step in steps] == ["unchanged"] * 4, steps
        third = apply_plan(client, steps, Receipts(Path(directory) / "run3"))
        assert third == {"composed": 0, "published": 0, "awaiting": 0, "unchanged": 4}, third

    # A hand-written body that misses a required heading is refused before any write.
    try:
        check_headings("delivery-contract", "## Commitments\n\nx\n", templates)
    except SeedError as error:
        assert "Compliance method" in str(error), error
    else:
        raise AssertionError("a body missing a required heading was accepted")

    print("self-test: 8 checks pass (the 4-gap derivation, every body's headings, four drafts + "
          "four publish gates and no publication, the approved re-run publishing the same "
          "drafts, 4 no-ops, receipts, the heading refusal, the compose refusal)")
    return 0


# ── main ────────────────────────────────────────────────────────────────────────────────────


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="derive the gap set and print the plan (default)")
    mode.add_argument("--self-test", action="store_true", help="run the offline fixture tests")
    mode.add_argument("--apply", action="store_true", help="compose and publish the missing outputs")
    parser.add_argument("--root", type=Path, default=REPO_ROOT)
    parser.add_argument(
        "--ssh-host", default=os.environ.get("CONVEYOR_SSH_HOST"),
        help="the ssh host that runs kubectl (env CONVEYOR_SSH_HOST)",
    )
    parser.add_argument(
        "--ssh-key", default=os.environ.get("CONVEYOR_SSH_KEY"),
        help="the ssh identity (env CONVEYOR_SSH_KEY)",
    )
    parser.add_argument("--namespace", default="conveyor")
    parser.add_argument("--deployment", default="conveyor")
    parser.add_argument("--tenant", default="nonagentic")
    parser.add_argument("--kubeconfig", default="/etc/rancher/k3s/k3s.yaml")
    parser.add_argument("--evidence-dir", type=Path, default=Path("docs/evidence/asset-authoring/programme"))
    parser.add_argument("--timestamp", default=None)
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if not args.ssh_host or not args.ssh_key:
        parser.error("--ssh-host and --ssh-key (or CONVEYOR_SSH_HOST and CONVEYOR_SSH_KEY) are required")

    transport = PodTransport(args.ssh_host, args.ssh_key, args.namespace, args.deployment,
                             args.tenant, args.kubeconfig)
    pack = load_pack(args.root)
    try:
        steps = build_plan(transport, pack)
    except SeedError as error:
        print(f"REFUSED: {error}", file=sys.stderr)
        return 2

    compose = [step for step in steps if step["action"] == "compose"]
    publish = [step for step in steps if step["action"] == "publish"]
    print(f"plan: {len(compose)} compose, {len(publish)} publish, "
          f"{len(steps) - len(compose) - len(publish)} unchanged")
    for step in compose:
        print(f"  compose  {step['project'].get('key'):14} {step['category']}")
    for step in publish:
        print(f"  publish  {step['project'].get('key'):14} {step['category']}")
    if not args.apply:
        return 0
    if not compose and not publish:
        print("apply: nothing to compose")
        return 0

    stamp = args.timestamp or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    receipts = Receipts(args.root / args.evidence_dir / stamp)
    try:
        counts = apply_plan(transport, steps, receipts)
    except SeedError as error:
        print(f"STOPPED: {error}", file=sys.stderr)
        return 3
    print(f"apply: composed={counts['composed']} published={counts['published']} "
          f"awaiting={counts['awaiting']} unchanged={counts['unchanged']} "
          f"evidence={args.evidence_dir / stamp}")
    if counts["awaiting"]:
        # The batch did its part; these rows wait on a person's decision, not on another run.
        print(f"publish-project-outputs: {counts['awaiting']} output(s) await the approver; "
              f"re-run --apply after each decision")
        return 3
    return 0


if __name__ == "__main__":
    sys.exit(main())
