#!/usr/bin/env python3
"""Publish the choice analysis: a dossier per project and a summary per tranche.

The analysis reads the live record (the snapshot the publish path builds from the primary) and
composes two authored output-standard categories this unit adds:

  * `project-dossier` — one document per project: Why (the decision record and decision rows, or
    an explicit absence), What was delivered (contracts, documents, WBS, architecture artefacts),
    Outcome (the closure review or an explicit active state), Links (the row ids).
  * `tranche-summary` — one document per tranche: Decisions, Reviews, Metrics (each naming the
    rows it counts) and Exceptions (every anomaly with its disposition or its open gap).

Modes
-----
``--check`` (default) prints the plan from the snapshot, writing nothing.  ``--self-test`` drives
the builders and the apply against an in-memory client.  ``--apply`` composes each missing
output as a draft through the deployed pod's admin CLI and attempts the governed publish
(conveyor#2083): a draft with no approving decision opens the document's
``documents.publish`` gate, prints its id and the next step, and the run stops for the approver;
a re-run after the decision publishes the same draft. One receipt per step is written under
``docs/evidence/choice-analysis/<timestamp>/`` and a ``journal.jsonl`` beside it.

The snapshot and its rendered outputs come from the publish path's own snapshot command
(`conveyor snapshot --out <data> --outputs-dir <docs>`); this script writes to the record only
through the product's own actions.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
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

P0_KEY = "P0"


class SeedError(RuntimeError):
    """A refusal: the snapshot is not what the unit expects."""


# ── transport ───────────────────────────────────────────────────────────────────────────────


class PodTransport:
    def __init__(self, host: str, ssh_key: str, namespace: str, deployment: str, tenant: str,
                 kubeconfig: str) -> None:
        if not host or not ssh_key:
            raise SeedError(
                "the pod transport needs a host and a key: set CONVEYOR_LIVE_SSH_HOST and "
                "CONVEYOR_LIVE_SSH_KEY (or --host/--ssh-key)"
            )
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
    """The self-test's in-memory document set and publish gate.

    `documents.compose` refuses `publishable: true` and always creates a draft;
    `documents.publish` refuses a draft with no approved `documents.publish` gate for
    `document/<id>`, exactly as the engine does. The self-test therefore proves the governed
    sequence end to end: compose a draft, request the gate and stop, publish on a re-run after
    the decision.
    """

    def __init__(self) -> None:
        self.documents: list[dict[str, Any]] = []
        self.approvals: list[dict[str, Any]] = []
        self.calls: list[tuple[str, dict[str, Any]]] = []
        self._next = 0
        self._next_approval = 0

    def approved(self, document_id: str) -> dict[str, Any] | None:
        """The completed approving decision for `document/<id>`, if one exists."""
        target = publish_gate.target_for(document_id)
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
        if name == "documents.list":
            rows = [
                row for row in self.documents
                if (payload.get("category") is None or row.get("category") == payload.get("category"))
                and (payload.get("unit") is None or row.get("unit") == payload.get("unit"))
            ]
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
                "unit": payload.get("unit"),
                "title": payload["title"],
                "body": body,
                "content_hash": hashlib.sha256(body.encode()).hexdigest(),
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
            if payload.get("publish") and not row.get("published_at") \
                    and self.approved(document_id) is None:
                raise SeedError(
                    "documents.publish refused (409): documents.publish: document "
                    f"{document_id} has no completed approving decision; an approved "
                    f"`documents.publish` gate for `{publish_gate.target_for(document_id)}` "
                    f"is required"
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


# ── snapshot reads ───────────────────────────────────────────────────────────────────────────


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SeedError(f"{path} is missing — build the snapshot first")
    except json.JSONDecodeError as error:
        raise SeedError(f"{path} is not JSON: {error}")


def load_snapshot(data_dir: Path, gap_register: Path | None = None) -> dict[str, Any]:
    programme = read_json(data_dir / "programme.json")
    msp = read_json(data_dir / "msp.json")
    architecture = read_json(data_dir / "architecture.json")
    artefacts = read_json(data_dir / "artefacts.json")
    gaps, gaps_unknown = [], ""
    if gap_register and gap_register.exists():
        report = read_json(gap_register)
        if isinstance(report.get("gaps"), list):
            gaps = report["gaps"]
        else:  # rules that could not run found nothing, which is not the same as no finding
            gaps_unknown = str(report.get("reason") or "the report has no list of findings")
    return {
        "projects": list(programme.get("projects") or []),
        "tranches": list(msp.get("tranches") or []),
        "tranche_reviews": list(msp.get("tranche_reviews") or []),
        "tranche_reconciliation": list(msp.get("tranche_reconciliation") or []),
        "benefit_links": list(msp.get("benefit_links") or []),
        "benefit_realisation": list(msp.get("benefit_realisation") or []),
        "register_items": list(msp.get("register_items") or []),
        "wbs_nodes": list(msp.get("wbs_nodes") or []),
        "contracts": list(architecture.get("contracts") or []),
        "reviews": list(architecture.get("compliance_reviews") or []),
        "waivers": list(architecture.get("waivers") or []),
        "artifacts": list(architecture.get("artifacts") or []),
        "governed_assets": list(artefacts.get("governed_assets") or []),
        "documents": list(artefacts.get("documents") or []),
        "gaps": gaps,
        "gaps_unknown": gaps_unknown,
    }


def meta_of(row: dict[str, Any]) -> dict[str, Any]:
    value = row.get("meta")
    return value if isinstance(value, dict) else {}


def programme_project(projects: list[dict[str, Any]]) -> dict[str, Any]:
    for project in projects:
        if str(project.get("key") or "") == P0_KEY:
            return project
    raise SeedError(f"the snapshot carries no {P0_KEY} programme project")


# ── body builders ───────────────────────────────────────────────────────────────────────────


def _ids(rows: list[dict[str, Any]], limit: int = 12) -> str:
    return ", ".join(f"`{row.get('id')}`" for row in rows[:limit]) or "none"


def dossier_body(project: dict[str, Any], snapshot: dict[str, Any]) -> str:
    key = str(project.get("key") or "")
    name = str(project.get("name") or "")
    meta = meta_of(project)
    project_id = str(project.get("id") or "")
    status = str(project.get("status") or "")
    mine = lambda rows: [row for row in rows if str(row.get("project_id") or "") == project_id]
    lines: list[str] = [
        f"# Project dossier — {key}",
        "",
        f"{name}. Status: {status}; track: {meta.get('track') or 'unstated'}; "
        f"tranche: {meta.get('tranche') if meta.get('tranche') is not None else 'unstated'}; "
        f"programme: `{project.get('programme_id')}`.",
        "",
        "## Why",
        "",
    ]
    record = meta.get("decision_record") or {}
    if isinstance(record, dict) and record.get("summary"):
        lines.append(f"- Decision: {record.get('summary')}")
        for alternative in record.get("alternatives") or []:
            lines.append(f"- Alternative considered: {alternative}")
        for evidence in record.get("evidence") or []:
            if isinstance(evidence, dict):
                lines.append(
                    f"- Evidence: {evidence.get('kind') or evidence.get('contract_kind') or 'row'} "
                    f"`{evidence.get('id')}` — {evidence.get('title') or evidence.get('status') or ''}"
                )
            else:
                lines.append(f"- Evidence: {evidence}")
        if record.get("source"):
            lines.append(f"- Source: {record.get('source')}")
    else:
        lines.append(
            f"- No decision record is recorded for {key}; this dossier reports the absence rather "
            "than inventing one (the `project_decision_record` rule reads the same row)."
        )
    decisions = [row for row in snapshot["governed_assets"]
                 if str(row.get("kind") or "") == "adr"
                 and str(row.get("project_id") or "") == project_id]
    for row in decisions:
        lines.append(
            f"- Decision row `{row.get('id')}` ({row.get('key')}): {row.get('title')} "
            f"[{row.get('status')}]"
        )
    if meta.get("reopen_reason"):
        lines.append(f"- Reopened: {meta.get('reopen_reason')} (ref `{meta.get('reopen_decision_ref')}`)")
    lines += ["", "## What was delivered", ""]
    contracts = mine(snapshot["contracts"])
    if contracts:
        for row in contracts:
            lines.append(
                f"- Contract `{row.get('id')}` ({row.get('kind')}, {row.get('status')}): "
                f"{row.get('title')}"
            )
    else:
        lines.append("- No architecture contract is recorded for this project.")
    documents = [row for row in mine(snapshot["documents"]) if row.get("published_at")]
    if documents:
        for row in documents:
            lines.append(
                f"- Document `{row.get('id')}` ({row.get('category')}): {row.get('title')} "
                f"published {row.get('published_at')}"
            )
    else:
        lines.append("- No published output document is recorded for this project.")
    wbs = [row for row in snapshot["wbs_nodes"] if str(row.get("project_id") or "") == project_id]
    if wbs:
        lines.append(f"- Work packages: {len(wbs)} ({_ids(wbs)})")
    else:
        lines.append("- No work package is recorded for this project.")
    artifacts = mine(snapshot["artifacts"])
    if artifacts:
        by_status: dict[str, int] = {}
        for row in artifacts:
            by_status[str(row.get("status") or "unknown")] = by_status.get(
                str(row.get("status") or "unknown"), 0) + 1
        lines.append(
            "- Architecture artefacts: "
            + ", ".join(f"{count} {name_}" for name_, count in sorted(by_status.items()))
            + f" ({_ids(artifacts)})"
        )
    else:
        lines.append("- No architecture artefact is recorded for this project.")
    lines += ["", "## Outcome", ""]
    closures = [row for row in documents if str(row.get("category") or "") == "closure-review"]
    if closures:
        for row in closures:
            lines.append(f"- Closure review `{row.get('id')}`: {row.get('title')}")
    else:
        lines.append("- No closure-review document is published for this project.")
    if status == "closed":
        lines.append(
            f"- The project is closed{f' — {meta.get('close_reason')}' if meta.get('close_reason') else ''}."
        )
    elif status == "archived":
        lines.append("- The project is archived; its outcome is the archive, not a realisation.")
    else:
        lines.append(
            "- The project is active: no closure outcome is recorded yet; the dossier reads the "
            "record as it stands."
        )
    declared = meta.get("closure_outputs") or []
    if declared:
        present = {str(row.get("category")) for row in documents}
        lines.append(
            "- Declared closure outputs: "
            + ", ".join(f"{cat} ({'present' if cat in present else 'absent'})" for cat in declared)
        )
    linked = [
        row for row in snapshot["benefit_links"]
        if str(row.get("output_ref") or "") in {str(doc.get("id")) for doc in documents}
        or str(row.get("output_ref") or "") in {str(row.get("id")) for row in contracts}
    ]
    if linked:
        for row in linked:
            lines.append(
                f"- Benefit link `{row.get('benefit_id')}`: {row.get('operational_outcome')} "
                f"(output `{row.get('output_ref')}`)"
            )
    lines += ["", "## Links", ""]
    lines.append(f"- Project row: `{project_id}`")
    if decisions:
        lines.append(f"- Decision rows: {_ids(decisions)}")
    if contracts:
        lines.append(f"- Contracts: {_ids(contracts)}")
    if documents:
        lines.append(f"- Documents: {_ids(documents)}")
    if wbs:
        lines.append(f"- Work packages: {_ids(wbs)}")
    if artifacts:
        lines.append(f"- Architecture artefacts: {_ids(artifacts)}")
    return "\n".join(lines) + "\n"


def tranche_body(tranche: dict[str, Any], snapshot: dict[str, Any]) -> str:
    number = "" if tranche.get("number") is None else str(tranche.get("number"))
    tranche_id = str(tranche.get("id") or "")
    reviews = [row for row in snapshot["tranche_reviews"]
               if str(row.get("tranche_id") or "") == tranche_id]
    projects = [row for row in snapshot["projects"]
                if str(meta_of(row).get("tranche")) == number]
    project_ids = {str(row.get("id") or "") for row in projects}
    reconciliation = None
    for row in snapshot["tranche_reconciliation"]:
        if str(row.get("number")) == number:
            reconciliation = row
            break
    lines: list[str] = [
        f"# Tranche summary — tranche-{number}",
        "",
        f"State: {tranche.get('state') or 'unstated'}; authorised: "
        f"{tranche.get('authorised_at') or 'not recorded'}; review due: "
        f"{tranche.get('review_at') or 'not recorded'}.",
        "",
        "## Decisions",
        "",
    ]
    if not reviews:
        lines.append("- No tranche review row is recorded for this tranche.")
    for row in reviews:
        evidence = row.get("evidence") if isinstance(row.get("evidence"), dict) else {}
        lines.append(
            f"- Decision `{row.get('id')}`: {row.get('decision')} by "
            f"{row.get('reviewer_name') or row.get('reviewed_by')} at {row.get('reviewed_at')}"
            + (f"; evidence keys: {', '.join(sorted(evidence))}" if evidence else "")
        )
    lines += ["", "## Reviews", ""]
    if reviews:
        lines.append(
            f"- Tranche reviews recorded: {len(reviews)} ({_ids(reviews)})."
        )
    else:
        lines.append("- Tranche reviews recorded: 0.")
    project_reviews = [row for row in snapshot["reviews"]
                       if str(row.get("project_id") or "") in project_ids]
    if project_reviews:
        levels: dict[str, int] = {}
        for row in project_reviews:
            levels[str(row.get("level"))] = levels.get(str(row.get("level")), 0) + 1
        lines.append(
            "- Compliance reviews on this tranche's projects: "
            + ", ".join(f"{count} {level}" for level, count in sorted(levels.items()))
            + f" ({_ids(project_reviews)})"
        )
    else:
        lines.append("- Compliance reviews on this tranche's projects: 0.")
    lines += ["", "## Metrics", ""]
    total_reviews = len(snapshot["tranche_reviews"])
    total_tranches = len(snapshot["tranches"])
    lines.append(
        f"- Tranche reviews per tranche: {len(reviews)} for tranche-{number} "
        f"({_ids(reviews)}); programme total {total_reviews} reviews for {total_tranches} tranches."
    )
    compliance = snapshot["reviews"]
    non_conformant = [row for row in compliance if str(row.get("level")) == "non_conformant"]
    lines.append(
        f"- Non-conformant compliance reviews: {len(non_conformant)} of {len(compliance)} "
        f"({_ids(non_conformant)})."
    )
    waivers = snapshot["waivers"]
    lines.append(f"- Active architecture waivers: {len(waivers)} ({_ids(waivers)}).")
    refusals = [row for row in reviews if str(row.get("decision")) not in {"continue", "close"}]
    lines.append(
        f"- Refusals (a decision other than continue or close): {len(refusals)} "
        f"({_ids(refusals)})."
    )
    if reconciliation:
        counts = reconciliation.get("projects") or {}
        lines.append(
            "- Projects in this tranche: "
            + ", ".join(f"{count} {state}" for state, count in sorted(counts.items()))
            + f"; declared state {reconciliation.get('declared_state')}."
        )
    lines += ["", "## Exceptions", ""]
    exceptions = 0
    for row in non_conformant:
        if str(row.get("project_id") or "") in project_ids:
            exceptions += 1
            lines.append(
                f"- A non-conformant review `{row.get('id')}` on project "
                f"`{row.get('project_id')}` with no active waiver; disposition: the review is "
                "the record's verdict and its follow-up is the rework register."
            )
    drafts = [row for row in snapshot["artifacts"]
              if str(row.get("project_id") or "") in project_ids
              and str(row.get("status")) == "draft"]
    for row in drafts:
        exceptions += 1
        lines.append(
            f"- A draft architecture artefact `{row.get('id')}` ({row.get('title')}) on project "
            f"`{row.get('project_id')}`; disposition: draft, not evidence."
        )
    if len(reviews) > 1:
        exceptions += 1
        lines.append(
            f"- Two tranche reviews are recorded for one tranche ({_ids(reviews)}); disposition: "
            "the later review is the tranche's current decision, the earlier is history."
        )
    gaps = [row for row in snapshot["gaps"]
            if str(row.get("subject") or "") in {str(project.get("key")) for project in projects}]
    for row in gaps:
        exceptions += 1
        lines.append(
            f"- Audit finding {row.get('rule')} ({row.get('severity')}) on {row.get('subject')}: "
            f"{row.get('detail')}; disposition: {row.get('disposition')}."
        )
    if snapshot.get("gaps_unknown"):
        exceptions += 1
        lines.append(f"- The audit findings are not calculated: {snapshot['gaps_unknown']}.")
    if exceptions == 0:
        lines.append("- No exception is recorded for this tranche.")
    return "\n".join(lines) + "\n"


# ── plans, receipts and apply ──────────────────────────────────────────────────────────────


def build_plans(snapshot: dict[str, Any]) -> list[dict[str, Any]]:
    p0 = programme_project(snapshot["projects"])
    plans: list[dict[str, Any]] = []
    for project in snapshot["projects"]:
        key = str(project.get("key") or "")
        plans.append({
            "category": "project-dossier",
            "unit": key,
            "project_id": project.get("id"),
            "title": f"Project dossier — {key} ({project.get('name')}) (retrospective, issue #1485)",
            "body": dossier_body(project, snapshot),
        })
    for tranche in snapshot["tranches"]:
        unit = f"tranche-{tranche.get('number')}"
        plans.append({
            "category": "tranche-summary",
            "unit": unit,
            "project_id": p0.get("id"),
            "title": f"Tranche summary — {unit} (retrospective, issue #1485)",
            "body": tranche_body(tranche, snapshot),
        })
    return plans


def check_headings(category: str, body: str, templates: dict[str, Any]) -> None:
    template = templates.get(category)
    if not template:
        raise SeedError(f"the standard carries no template for {category!r}")
    for heading in template.get("required") or []:
        if f"## {heading}" not in body:
            raise SeedError(f"{category}: the body misses the required heading {heading!r}")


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
            + json.dumps({k: (v[:6000] if isinstance(v, str) else v) for k, v in payload.items()},
                         indent=1, sort_keys=True)
            + "\n```\n\n## result\n\n```json\n"
            + json.dumps(result, indent=1, sort_keys=True)
            + "\n```\n",
            encoding="utf-8",
        )
        try:
            reference = str(evidence.relative_to(REPO_ROOT))
        except ValueError:
            reference = str(evidence)
        with self.journal.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps({
                "at": datetime.now(timezone.utc).isoformat(),
                "action": action,
                "key": key,
                "input_sha256": hashlib.sha256(
                    json.dumps(payload, sort_keys=True).encode()
                ).hexdigest(),
                "evidence": reference,
            }, sort_keys=True) + "\n")


def _attempt(client: Any, action: str, payload: dict[str, Any],
             *, if_match: int | None = None) -> Any:
    """One write that may be refused: the engine's own `(status, detail)` or the raw error."""
    try:
        return client.invoke(action, payload, if_match=if_match)
    except SeedError as error:
        refused = publish_gate.engine_refusal(str(error))
        if refused is None:
            raise
        raise publish_gate.Refused(*refused)


def governed_publish(client: Any, document: dict[str, Any], *, key: str, category: str,
                     receipts: Receipts) -> tuple[str, dict[str, Any]]:
    """Publish one draft, or open its gate and stop for the approver (conveyor#2083).

    The attempt IS the approved-gate check: it succeeds only with a completed approving
    decision, and a 409 naming the missing decision opens (or reuses) the
    `documents.publish` request for `document/<id>`. The script never decides; a re-run after
    the decision publishes the same row because the handler finds the approved gate by its
    target. Returns `("published", row)` or `("awaiting", {"approval_id": id})`.
    """
    document_id = str(document["id"])
    description = (
        f"Publish the {category} output {key} ({document_id}): the output standard's "
        f"category is authored and ready for the public window."
    )

    def publish() -> dict[str, Any]:
        payload = {"id": document_id, "publish": True}
        try:
            return _attempt(
                client, "documents.publish", payload, if_match=document.get("version"),
            )
        except publish_gate.Refused as refused:
            # A refusal is evidence too: the receipt carries the engine's own words.
            receipts.record(
                "documents.publish", f"{key}-{category}", payload,
                {"refused": {"status": refused.status, "detail": refused.detail}},
            )
            raise

    def request_approval(payload: dict[str, Any]) -> dict[str, Any]:
        approval = _attempt(client, "approvals.request", payload)
        receipts.record("approvals.request", f"{key}-{category}", payload, approval)
        return approval

    try:
        outcome, row = publish_gate.governed_publish(
            document_id,
            publish=publish,
            list_approvals=lambda payload: client.invoke("approvals.list", payload),
            request_approval=request_approval,
            key=key, category=category, description=description,
            not_before=document.get("updated_at"),
        )
    except publish_gate.Refused as refused:
        raise SeedError(f"documents.publish: {refused}")
    if outcome == "published":
        receipts.record(
            "documents.publish", f"{key}-{category}",
            {"id": document_id, "publish": True}, row,
        )
        return "published", row
    return "awaiting", row


def apply_plan(client: Any, plans: list[dict[str, Any]], templates: dict[str, Any],
               receipts: Receipts) -> dict[str, int]:
    counts = {"composed": 0, "published": 0, "awaiting": 0, "unchanged": 0}
    for plan in plans:
        key = f"{plan['unit']}-{plan['category']}"
        check_headings(plan["category"], plan["body"], templates)
        listed = client.invoke("documents.list",
                               {"unit": plan["unit"], "category": plan["category"]})
        rows = list(listed.get("items") or [])
        if any(row.get("published_at") for row in rows):
            counts["unchanged"] += 1
            continue
        # A draft left by a previous run (composed before the approver decided) is the row the
        # gate authorises: publish it, never compose a second one. The approved gate names
        # this id, and a fresh compose would write the row's `updated_at` past the decision,
        # which the engine then refuses as stale. A draft whose body has since changed is not
        # this plan's body, so it is not reused.
        body_sha = hashlib.sha256(plan["body"].encode()).hexdigest()
        draft = next(
            (row for row in rows if row.get("id")
             and (not row.get("content_hash") or row.get("content_hash") == body_sha)),
            None,
        )
        if draft is None:
            payload = {
                "title": plan["title"],
                "project_id": plan["project_id"],
                "body": plan["body"],
                "category": plan["category"],
                "unit": plan["unit"],
            }
            draft = client.invoke("documents.compose", payload)
            receipts.record("documents.compose", key, payload, draft)
            counts["composed"] += 1
        outcome, written = governed_publish(
            client, draft, key=plan["unit"], category=plan["category"], receipts=receipts,
        )
        if outcome == "awaiting":
            counts["awaiting"] += 1
            continue
        if not written.get("published_at"):
            raise SeedError(
                f"{plan['unit']}:{plan['category']} published but did not read back "
                f"published: {written!r}"
            )
        counts["published"] += 1
    return counts


# ── self-test ───────────────────────────────────────────────────────────────────────────────


def self_test() -> int:
    project = {
        "id": "p1", "key": "S00", "name": "Usage inventory", "status": "closed",
        "programme_id": "prog",
        "meta": {"track": "v1", "tranche": 0, "close_reason": "retrospective rework",
                 "closure_outputs": ["closure-review"],
                 "decision_record": {"summary": "retrospective rework chosen over retirement",
                                     "alternatives": ["retire"], "evidence": ["closure review"],
                                     "source": "#526"}},
    }
    bare = {"id": "p2", "key": "S01", "name": "Bare project", "status": "active",
            "programme_id": "prog", "meta": {"track": "v2", "tranche": 0}}
    p0 = {"id": "p0", "key": "P0", "name": "Programme", "status": "closed",
          "programme_id": "prog", "meta": {"track": "programme"}}
    tranche = {"id": "t0", "number": 0, "state": "closed", "authorised_at": "2026-11-17"}
    snapshot = {
        "projects": [p0, project, bare],
        "tranches": [tranche],
        "tranche_reviews": [
            {"id": "tr1", "tranche_id": "t0", "decision": "continue", "reviewed_by": "rev",
             "reviewer_name": "Reviewer", "reviewed_at": "2026-11-18", "evidence": {"B0": "accepted"}},
            {"id": "tr2", "tranche_id": "t0", "decision": "pause", "reviewed_by": "rev",
             "reviewer_name": "Reviewer", "reviewed_at": "2026-11-19", "evidence": {}},
        ],
        "tranche_reconciliation": [
            {"number": 0, "declared_state": "closed", "projects": {"closed": 2, "total": 2}},
        ],
        "benefit_links": [],
        "benefit_realisation": [],
        "register_items": [],
        "wbs_nodes": [{"id": "w1", "project_id": "p1"}],
        "contracts": [{"id": "c1", "project_id": "p1", "kind": "delivery_contract",
                       "status": "live", "title": "Delivery contract — S00"}],
        "reviews": [{"id": "r1", "project_id": "p1", "contract_id": "c1", "level": "non_conformant"}],
        "waivers": [],
        "artifacts": [{"id": "a1", "project_id": "p1", "status": "draft", "title": "draft diagram"}],
        "governed_assets": [{"id": "d1", "kind": "adr", "key": "adr-0001", "title": "UI stack",
                             "status": "approved", "project_id": "p1"}],
        "documents": [{"id": "doc1", "project_id": "p1", "category": "closure-review",
                       "title": "S00 closure review", "published_at": "2026-12-01T00:00:00Z"}],
        "gaps": [{"rule": "seed_live_drift", "severity": "P2", "subject": "S00",
                  "detail": "seed status 'active' != live status 'closed'", "disposition": "rework"}],
    }
    templates = {
        "project-dossier": {"required": ["Why", "What was delivered", "Outcome", "Links"]},
        "tranche-summary": {"required": ["Decisions", "Reviews", "Metrics", "Exceptions"]},
    }
    plans = build_plans(snapshot)
    assert len(plans) == 4, len(plans)
    dossiers = {plan["unit"]: plan for plan in plans if plan["category"] == "project-dossier"}
    assert set(dossiers) == {"P0", "S00", "S01"}, sorted(dossiers)
    assert "retrospective rework chosen over retirement" in dossiers["S00"]["body"]
    assert "No decision record is recorded for S01" in dossiers["S01"]["body"]
    assert "`d1`" in dossiers["S00"]["body"]
    assert "`c1`" in dossiers["S00"]["body"]
    assert "S00 closure review" in dossiers["S00"]["body"]
    summaries = {plan["unit"]: plan for plan in plans if plan["category"] == "tranche-summary"}
    assert set(summaries) == {"tranche-0"}, sorted(summaries)
    body = summaries["tranche-0"]["body"]
    assert "tr1" in body and "tr2" in body
    assert "Refusals (a decision other than continue or close): 1" in body
    assert "Two tranche reviews are recorded for one tranche" in body
    assert "a1" in body and "seed_live_drift" in body
    for plan in plans:
        check_headings(plan["category"], plan["body"], templates)
    client = FakeClient()
    with tempfile.TemporaryDirectory() as tmp:
        counts = apply_plan(client, plans, templates, Receipts(Path(tmp) / "run"))
        # Nothing is composed public: four drafts, four gate requests, zero publications.
        assert counts == {"composed": 4, "published": 0, "awaiting": 4, "unchanged": 0}, counts
        assert len(client.approvals) == 4, client.approvals
        assert all(row.get("status") == "pending" for row in client.approvals)
        assert not any(row.get("published_at") for row in client.documents), client.documents
        assert all("publishable" not in payload
                   for name, payload in client.calls if name == "documents.compose")
        assert not [name for name, _ in client.calls if name == "approvals.decide"]
        # One receipt per step: the compose, the refused publish attempt, and the gate request.
        assert len(list((Path(tmp) / "run").glob("*.txt"))) == 12
        # A public-at-creation compose is refused, never silently accepted.
        try:
            client.invoke("documents.compose", {
                "title": "x", "project_id": "p0", "body": "# x",
                "category": "evidence", "publishable": True})
        except SeedError as error:
            assert "publish_requires_gate" in str(error), error
        else:
            raise AssertionError("a public-at-creation compose was accepted")

        # The approver decides; a re-run publishes the same drafts, never new ones.
        assert client.approve_pending() == 4
        again = apply_plan(client, plans, templates, Receipts(Path(tmp) / "run2"))
        assert again == {"composed": 0, "published": 4, "awaiting": 0, "unchanged": 0}, again
        assert all(row.get("published_at") for row in client.documents), client.documents
        assert len(client.documents) == 4, client.documents
        third = apply_plan(client, plans, templates, Receipts(Path(tmp) / "run3"))
        assert third == {"composed": 0, "published": 0, "awaiting": 0, "unchanged": 4}, third
    print("self-test: PASS")
    return 0


# ── CLI ─────────────────────────────────────────────────────────────────────────────────────


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="print the plan (default)")
    parser.add_argument("--apply", action="store_true", help="compose the documents live")
    parser.add_argument("--self-test", action="store_true", help="drive the fixture")
    parser.add_argument("--repo-root", default=str(REPO_ROOT), type=Path)
    parser.add_argument("--snapshot", type=Path, help="the snapshot data directory")
    parser.add_argument("--gap-register", type=Path, default=None,
                        help="the audit's conformance-gap-register.json (optional)")
    parser.add_argument("--stamp", default=None, help="receipt directory name (default: now)")
    # The live transport's host and key are private; they are never tracked. The session
    # names them through the environment.
    parser.add_argument("--host", default=os.environ.get("CONVEYOR_LIVE_SSH_HOST"))
    parser.add_argument("--ssh-key", default=os.environ.get("CONVEYOR_LIVE_SSH_KEY"))
    parser.add_argument("--namespace", default="conveyor")
    parser.add_argument("--deployment", default="conveyor")
    parser.add_argument("--tenant", default="nonagentic")
    parser.add_argument("--kubeconfig", default="/etc/rancher/k3s/k3s.yaml")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.snapshot is None:
        raise SeedError("--snapshot <data dir> is required")
    root: Path = args.repo_root
    snapshot = load_snapshot(args.snapshot, args.gap_register)
    templates = read_json(root / "seed" / "output-standard.json").get("templates") or {}
    plans = build_plans(snapshot)
    counts = {"project-dossier": sum(1 for p in plans if p["category"] == "project-dossier"),
              "tranche-summary": sum(1 for p in plans if p["category"] == "tranche-summary")}
    if not args.apply:
        print(f"dossiers: {counts['project-dossier']} · tranche summaries: {counts['tranche-summary']}")
        for plan in plans:
            print(f"  {plan['category']:16s} {plan['unit']}")
        return 0
    client = PodTransport(args.host, args.ssh_key, args.namespace, args.deployment, args.tenant,
                          args.kubeconfig)
    stamp = args.stamp or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    directory = root / "docs" / "evidence" / "choice-analysis" / stamp
    applied = apply_plan(client, plans, templates, Receipts(directory))
    summary = {"planned": len(plans), "counts": counts, "applied": applied, "stamp": stamp}
    (directory / "summary.json").write_text(json.dumps(summary, indent=1, sort_keys=True) + "\n",
                                            encoding="utf-8")
    print(f"apply: composed {applied['composed']}, published {applied['published']}, "
          f"awaiting {applied['awaiting']}, unchanged {applied['unchanged']}; receipts in {directory}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SeedError as error:
        print(f"publish-choice-documents: {error}", file=sys.stderr)
        sys.exit(1)
