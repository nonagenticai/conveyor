#!/usr/bin/env python3
"""Seed the MSP programme-definition set as typed governed assets on P0.

SPEC_V2 §8.3 requires twenty typed definition kinds on the programme-definition project: eight
narrative kinds (``mandate``, ``programme_brief``, ``blueprint``, ``business_case``,
``refined_vision``, ``benefits_strategy``, ``benefits_realization_plan``, ``projects_dossier``),
seven strategy kinds (``information_strategy`` … ``resource_strategy``) and the five paired plan
kinds (``information_plan``, ``communications_plan``, ``quality_plan``, ``resource_plan``,
``programme_plan``).  The live record
carried none of them: the definition existed only as published documents, and five programme-level
narrative ``kind='adr'`` rows carried fragments under a key grammar the ADR register cannot accept.

This seeder composes one approved ``governed_asset`` per kind on P0 from its published source
document (the seven strategy kinds slice their section out of the one Programme Strategies
document), and **re-homes** the five programme narrative rows: each row's text is carried into the
typed asset of its correct kind, its id is named in that asset's ``meta.derived_from``, and the old
row is archived (``approved → archived``).  The two GEMBA-WALK narrative rows are per-project
decision records (issue #1468), not MSP assets; this seeder refuses to touch them and names them
explicitly.

Modes
-----
``--check`` (default)
    Read the live record through the pod transport, validate the manifest against the fifteen
    kinds, print the plan, and exit non-zero on a duplicate kind, a missing source, an unaccounted
    carried row, or a P0 row of a required kind that this seeder did not write.  Writes nothing.
``--self-test`` (offline)
    Drive the whole plan against an in-memory record client twice, proving idempotency, the
    section slicer, the carried-text composition and every refusal.  Never touches the network.
``--apply``
    Write through the deployed pod's admin CLI (``conveyor admin action invoke``) over ssh, one
    action per invocation.  Every action's input and output is receipted under
    ``docs/evidence/asset-authoring/p0/<timestamp>/`` and indexed in ``journal.jsonl``.
``--read-back``
    Print the live state of P0's governed assets and the five carried rows; the acceptance
    read-back after an apply.

Whoever writes or submits a programme artefact cannot approve it (409 ``requester_is_approver``),
so ``--apply`` needs two active tenant members: ``--preparer-id`` composes and submits,
``--approver-id`` approves.

The append-only journal is the unit's evidence: a second ``--apply`` must report ``writes=0``.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile
import uuid
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent

# The programme-definition project.  Measured live 2026-12-04: key ``P0``.  The five narrative
# rows sit on PLATFORM (01a1d039-…-b67f), not here; the typed assets must land on P0.
P0_PROJECT_ID = "01a1dcb8-d24b-76de-b901-56fd56e001bc"
P0_PROJECT_KEY = "P0"

CODE_MAX_LEN = 64

# kind -> the published P0 document it is composed from (id, title, category as last measured)
# and, for the seven strategy kinds, the section heading inside the shared document.
MANIFEST: tuple[dict[str, Any], ...] = (
    {
        "kind": "mandate",
        "title": "Mandate — programme definition",
        "source": "01a22211-cfa3-75e0-813a-043579cc8c05",
        "source_title": "Programme Mandate — conveyor buildout (retrospective, 2026-11-22)",
        "category": "mandate",
    },
    {
        "kind": "programme_brief",
        "title": "Programme brief — programme definition",
        "source": "01a21a15-721e-7113-8d55-a8bbdd00267f",
        "source_title": "Programme Brief — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-brief",
    },
    {
        "kind": "blueprint",
        "title": "Blueprint — programme definition",
        "source": "01a21a16-224c-7231-b7de-8292b8e6048c",
        "source_title": "Programme Blueprint — conveyor buildout (retrospective, 2026-11-22)",
        "category": "blueprint",
    },
    {
        "kind": "business_case",
        "title": "Business case — programme definition",
        "source": "01a21a16-4bb3-7515-8cb9-c04fc11fda60",
        "source_title": "Programme Business Case — conveyor buildout (retrospective, 2026-11-22)",
        "category": "business-case",
    },
    {
        "kind": "refined_vision",
        "title": "Refined vision — programme definition",
        "source": "01a21a15-c328-72f8-8f9f-c6d2af0f56d8",
        "source_title": "Refined Vision — conveyor buildout (retrospective, 2026-11-22)",
        "category": "refined-vision",
        # P0 §3 defines fourteen outputs before this unit; SPEC_V2 §8.3 names refined_vision.
        # The determination is recorded on the row and the plan item is added by this unit.
        "determination": (
            "P0 §3 defined fourteen outputs before this unit; SPEC_V2 §8.3 requires refined_vision "
            "as a fifteenth kind. The plan item is added (P0-programme-definition.md §3 item 15) and "
            "this row is its record; the source is the published Refined Vision document."
        ),
    },
    {
        "kind": "benefits_strategy",
        "title": "Benefits strategy — programme definition",
        "source": "01a1e9e1-fd54-731e-945d-45d8e9f2d2a4",
        "source_title": "Benefits management strategy — measurement, review and realization",
        "category": "benefits-strategy",
    },
    {
        "kind": "benefits_realization_plan",
        "title": "Benefits realization plan — programme definition",
        "source": "01a1e9e2-275e-754f-836b-8738df8fdd8f",
        "source_title": "Benefits realization plan — transition, embedding and post-closure measurement",
        "category": "realization-plan",
    },
    {
        "kind": "projects_dossier",
        "title": "Projects dossier — programme definition",
        "source": "01a1e9e0-b03b-74e4-a6ff-1dd89a76ecc9",
        "source_title": "Projects dossier — the 48 projects, their tranches and dependencies",
        "category": "projects-dossier",
    },
    {
        "kind": "information_strategy",
        "title": "Information strategy — programme definition",
        "source": "01a21a15-98f9-708c-8b5c-cb8a937f5956",
        "source_title": "Programme Strategies — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-strategies",
        "section": "## Information strategy",
    },
    {
        "kind": "risk_strategy",
        "title": "Risk strategy — programme definition",
        "source": "01a21a15-98f9-708c-8b5c-cb8a937f5956",
        "source_title": "Programme Strategies — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-strategies",
        "section": "## Risk strategy",
    },
    {
        "kind": "issue_strategy",
        "title": "Issue strategy — programme definition",
        "source": "01a21a15-98f9-708c-8b5c-cb8a937f5956",
        "source_title": "Programme Strategies — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-strategies",
        "section": "## Issue strategy",
    },
    {
        "kind": "monitoring_strategy",
        "title": "Monitoring strategy — programme definition",
        "source": "01a21a15-98f9-708c-8b5c-cb8a937f5956",
        "source_title": "Programme Strategies — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-strategies",
        "section": "## Monitoring strategy",
    },
    {
        "kind": "communications_strategy",
        "title": "Communications strategy — programme definition",
        "source": "01a21a15-98f9-708c-8b5c-cb8a937f5956",
        "source_title": "Programme Strategies — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-strategies",
        "section": "## Communications strategy",
    },
    {
        "kind": "quality_strategy",
        "title": "Quality strategy — programme definition",
        "source": "01a21a15-98f9-708c-8b5c-cb8a937f5956",
        "source_title": "Programme Strategies — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-strategies",
        "section": "## Quality strategy",
    },
    {
        "kind": "resource_strategy",
        "title": "Resource strategy — programme definition",
        "source": "01a21a15-98f9-708c-8b5c-cb8a937f5956",
        "source_title": "Programme Strategies — conveyor buildout (retrospective, 2026-11-22)",
        "category": "programme-strategies",
        "section": "## Resource strategy",
    },
    {
        "kind": "information_plan",
        "title": "Information plan — programme definition",
        "source": "01a25c33-715a-72ea-87f7-f5330bbae5bc",
        "source_title": "Programme Plans — conveyor buildout (retrospective, 2026-12-09)",
        "category": "information-plan",
        "section": "## Information plan",
    },
    {
        "kind": "communications_plan",
        "title": "Communications plan — programme definition",
        "source": "01a25c33-715a-72ea-87f7-f5330bbae5bc",
        "source_title": "Programme Plans — conveyor buildout (retrospective, 2026-12-09)",
        "category": "communications-plan",
        "section": "## Communications plan",
    },
    {
        "kind": "quality_plan",
        "title": "Quality plan — programme definition",
        "source": "01a25c33-715a-72ea-87f7-f5330bbae5bc",
        "source_title": "Programme Plans — conveyor buildout (retrospective, 2026-12-09)",
        "category": "quality-plan",
        "section": "## Quality plan",
    },
    {
        "kind": "resource_plan",
        "title": "Resource plan — programme definition",
        "source": "01a25c33-715a-72ea-87f7-f5330bbae5bc",
        "source_title": "Programme Plans — conveyor buildout (retrospective, 2026-12-09)",
        "category": "resource-plan",
        "section": "## Resource plan",
    },
    {
        "kind": "programme_plan",
        "title": "Programme plan — programme definition",
        "source": "01a25c33-715a-72ea-87f7-f5330bbae5bc",
        "source_title": "Programme Plans — conveyor buildout (retrospective, 2026-12-09)",
        "category": "programme-plan",
        "section": "## Programme plan",
    },
)

# The five programme-level narrative rows and the kind each is re-homed under.  Measured live
# 2026-12-04: all five are approved `kind='adr'` rows on PLATFORM (01a1d039-…-b67f) with
# ``meta: {}``.  The two GEMBA-WALK narrative rows are #1468's and are not listed here.
CARRIED: tuple[dict[str, str], ...] = (
    {
        "key": "solution_intent",
        "id": "01a227ae-03ff-7c29-89a6-3d4b060838f4",
        "kind": "refined_vision",
        "why": "the ART's intended outcomes are the refined vision the programme is measured against",
    },
    {
        "key": "programme_appraisal",
        "id": "01a227ad-f09a-76f6-b574-c22c845cd0c0",
        "kind": "business_case",
        "why": "the appraisal is the business case's own record (P0 §3 item 4)",
    },
    {
        "key": "options_appraisal",
        "id": "01a227ad-dce2-7db0-9766-709a5eb47bcb",
        "kind": "business_case",
        "why": "the options considered sit in the business case (P0 §3 item 4: 'including doing nothing')",
    },
    {
        "key": "blueprint_states",
        "id": "01a227ad-c9ca-7b84-8154-ffd67eea1afa",
        "kind": "blueprint",
        "why": "the current/intermediate/target states are a blueprint section",
    },
    {
        "key": "licensing_frame",
        "id": "01a227ad-b6d0-774f-b76f-94d60f1ff5f8",
        "kind": "business_case",
        "why": "the public/opt-in licensing frame is business-case content (P0 §3 item 4)",
    },
)

# The rows this seeder must never touch; named so a refusal is explicit, not accidental.
FOREIGN_NARRATIVE_KEYS = (
    "correction_the_demo_credit_p1_was_resolved_before_the_gemba_walk",
    "reopen_gemba_walk_the_pending_closure_review_and_the_owner_s_dir",
)


class SeedError(RuntimeError):
    """A refusal: the live state or the manifest is not what the unit authorises."""


# ── keys ─────────────────────────────────────────────────────────────────────────────────────


def derive_key(title: str) -> str:
    """The server's own rule (crates/actions/src/governance/assets.rs `derive_key`)."""
    key: list[str] = []
    separator = True
    for ch in title:
        lower = ch.lower()
        if lower.isascii() and (lower.isalpha() or lower.isdigit()):
            key.append(lower)
            separator = False
        elif not separator:
            key.append("_")
            separator = True
    text = "".join(key)[:CODE_MAX_LEN].rstrip("_")
    return text or "asset"


# ── body composition ─────────────────────────────────────────────────────────────────────────


def slice_section(body: str, heading: str) -> str:
    """The text of one ``##`` section, heading inclusive, up to the next ``##``."""
    lines = body.splitlines()
    start = None
    for index, line in enumerate(lines):
        if line.strip() == heading.strip():
            start = index
            break
    if start is None:
        raise SeedError(f"the source body carries no {heading!r} section")
    end = len(lines)
    for index in range(start + 1, len(lines)):
        if lines[index].startswith("## "):
            end = index
            break
    return "\n".join(lines[start:end]).strip()


def compose_body(entry: dict[str, Any], document: dict[str, Any], carried: list[dict[str, Any]]) -> str:
    """The asset body: provenance, the source text (or its section), the re-homed rows verbatim."""
    blocks: list[str] = [
        f"# {entry['title']}",
        "",
        (
            f"Retrospective MSP definition asset (SPEC_V2 §8.3), composed from "
            f"**{document.get('title') or entry['source_title']}** (`{document.get('id') or entry['source']}`)."
        ),
        "",
    ]
    if entry.get("determination"):
        blocks += [f"Determination: {entry['determination']}", ""]
    if carried:
        names = ", ".join(f"`{row['key']}` (`{row['id']}`)" for row in carried)
        blocks += [
            (
                f"This asset re-homes the programme-level narrative `kind='adr'` row(s) {names}: each is "
                "named in `meta.derived_from`, its text is carried below verbatim, and the old row is "
                "archived. No content is lost."
            ),
            "",
        ]
    body = document.get("body") or ""
    if entry.get("section"):
        body = slice_section(body, entry["section"])
    blocks += [body.strip(), ""]
    for row in carried:
        blocks += [
            f"## Re-homed narrative — {row.get('title') or row['key']}",
            "",
            (
                f"Superseded by this asset under its correct kind (`{entry['kind']}`); source row "
                f"`{row['id']}` archived."
            ),
            "",
            (row.get("body") or "").strip(),
            "",
        ]
    return "\n".join(blocks).strip() + "\n"


def compose_meta(entry: dict[str, Any], document: dict[str, Any], carried: list[dict[str, Any]]) -> dict[str, Any]:
    derived: list[dict[str, Any]] = [
        {
            "kind": "document",
            "id": document.get("id") or entry["source"],
            "title": document.get("title") or entry["source_title"],
            "category": document.get("category") or entry.get("category"),
        }
    ]
    derived += [
        {
            "kind": "governed_asset",
            "id": row["id"],
            "key": row["key"],
            "status": "archived",
            "why": next(c["why"] for c in CARRIED if c["id"] == row["id"]),
        }
        for row in carried
    ]
    meta: dict[str, Any] = {
        "provenance": "retrospective",
        "standard": "SPEC_V2 §8.3",
        "plan_ref": "docs/plans/P0-programme-definition.md §3",
        "derived_from": derived,
    }
    if entry.get("determination"):
        meta["determination"] = entry["determination"]
    return meta


# ── plan ─────────────────────────────────────────────────────────────────────────────────────


@dataclass
class Step:
    action: str  # create | advance | archive | unchanged
    subject: str
    detail: str
    entry: dict[str, Any] | None = None
    row: dict[str, Any] | None = None


def build_plan(
    documents: dict[str, dict[str, Any]],
    carried_rows: dict[str, dict[str, Any]],
    p0_assets: list[dict[str, Any]],
) -> list[Step]:
    """The exact write plan; any state the unit does not authorise is a refusal."""
    kinds = [entry["kind"] for entry in MANIFEST]
    if len(kinds) != len(set(kinds)):
        raise SeedError("the manifest names a kind twice")
    if len(kinds) != 20:
        raise SeedError(f"the manifest carries {len(kinds)} kinds; SPEC_V2 §8.3 requires 20")
    for key in FOREIGN_NARRATIVE_KEYS:
        if any(c["key"] == key for c in CARRIED):
            raise SeedError(f"the foreign narrative row {key!r} is listed as carried")

    by_kind: dict[str, list[dict[str, Any]]] = {}
    for row in p0_assets:
        by_kind.setdefault(str(row.get("kind")), []).append(row)

    steps: list[Step] = []
    for entry in MANIFEST:
        key = derive_key(entry["title"])
        rows = by_kind.get(entry["kind"], [])
        mine = [row for row in rows if str(row.get("key")) == key]
        if len(mine) == 1 and mine[0].get("status") == "approved":
            steps.append(Step("unchanged", entry["kind"], f"{key} approved", entry, mine[0]))
            continue
        if not rows:
            steps.append(
                Step(
                    "create",
                    entry["kind"],
                    f"compose {key} -> submit -> approve",
                    entry,
                )
            )
            continue
        if len(mine) == 1 and mine[0].get("status") in {"draft", "in_review"}:
            steps.append(
                Step("advance", entry["kind"], f"{key} {mine[0]['status']} -> approved", entry, mine[0])
            )
            continue
        raise SeedError(
            f"P0 already carries {len(rows)} governed asset(s) of kind {entry['kind']!r} and none is "
            f"the expected {key!r}: "
            + ", ".join(f"{row.get('key')}={row.get('status')}" for row in rows)
            + " — inspect before writing"
        )

    for entry in CARRIED:
        row = carried_rows.get(entry["key"])
        if row is None:
            raise SeedError(f"the carried row {entry['key']!r} is absent from the live record")
        if row.get("kind") != "adr":
            raise SeedError(f"the carried row {entry['key']!r} is kind {row.get('kind')!r}, not adr")
        if row.get("status") == "archived":
            steps.append(Step("unchanged", entry["key"], "already archived", row=row))
        elif row.get("status") == "approved":
            steps.append(Step("archive", entry["key"], "approved -> archived", row=row))
        else:
            raise SeedError(
                f"the carried row {entry['key']!r} is {row.get('status')!r}; only an approved or "
                "archived row is re-homed"
            )

    return steps


# ── apply ────────────────────────────────────────────────────────────────────────────────────


class Receipts:
    """One receipt per action plus the append-only journal (the harness's own shape)."""

    def __init__(self, directory: Path) -> None:
        self.directory = directory
        self.directory.mkdir(parents=True, exist_ok=True)
        self.journal = directory.parent / "journal.jsonl"
        self.sequence = 0

    def record(self, action: str, key: str, payload: dict[str, Any], result: Any) -> None:
        self.sequence += 1
        name = f"{self.sequence:02d}-{action}-{key}.txt"
        evidence = self.directory / name
        evidence.write_text(
            f"# {action} — {key}\n\n"
            f"at: {datetime.now(timezone.utc).isoformat()}\n\n"
            "## input\n\n```json\n"
            + json.dumps(payload, indent=1, sort_keys=True)
            + "\n```\n\n## result\n\n```json\n"
            + json.dumps(result, indent=1, sort_keys=True)
            + "\n```\n",
            encoding="utf-8",
        )
        try:
            evidence_ref = str(evidence.relative_to(REPO_ROOT))
        except ValueError:  # the self-test's temporary tree
            evidence_ref = str(evidence)
        with self.journal.open("a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    {
                        "at": datetime.now(timezone.utc).isoformat(),
                        "action": action,
                        "key": key,
                        "input_sha256": hashlib.sha256(
                            json.dumps(payload, sort_keys=True).encode()
                        ).hexdigest(),
                        "write": result if isinstance(result, dict) else {"value": result},
                        "evidence": evidence_ref,
                    },
                    sort_keys=True,
                )
                + "\n"
            )


def apply_plan(client: Any, steps: list[Step], documents: dict[str, dict[str, Any]],
               carried_rows: dict[str, dict[str, Any]], receipts: Receipts) -> dict[str, int]:
    counts = {"created": 0, "advanced": 0, "archived": 0, "unchanged": 0}
    for step in steps:
        if step.action == "unchanged":
            counts["unchanged"] += 1
            continue
        if step.action == "archive":
            row = step.row
            receipts.record("decisions.transition", row["key"], {"id": row["id"], "to": "archived"},
                            client.invoke("decisions.transition", {"id": row["id"], "to": "archived"}))
            counts["archived"] += 1
            continue
        entry = step.entry
        assert entry is not None
        carried = [carried_rows[c["key"]] for c in CARRIED if c["kind"] == entry["kind"]]
        document = documents[entry["kind"]]
        payload = {
            "kind": entry["kind"],
            "project_id": P0_PROJECT_ID,
            "title": entry["title"],
            "body": compose_body(entry, document, carried),
            "meta": compose_meta(entry, document, carried),
        }
        key = derive_key(entry["title"])
        if step.action == "create":
            result = client.invoke("governed_assets.compose", payload)
            receipts.record("governed_assets.compose", key, payload, result)
            asset_id = result.get("id") if isinstance(result, dict) else None
            if not asset_id:
                raise SeedError(f"compose returned no id for {key}: {result!r}")
            status = result.get("status")
            counts["created"] += 1
        else:
            asset_id = step.row["id"] if step.row else None
            status = step.row.get("status") if step.row else None
            if not asset_id:
                raise SeedError(f"advance step for {key} carries no row")
        if status == "draft":
            receipts.record("governed_assets.submit", key, {"id": asset_id},
                            client.invoke("governed_assets.submit", {"id": asset_id}))
        receipts.record("governed_assets.approve", key, {"id": asset_id},
                        client.invoke("governed_assets.approve", {"id": asset_id}))
        counts["advanced"] += 1
    return counts


# ── clients ──────────────────────────────────────────────────────────────────────────────────


def require_two_people(preparer: str | None, approver: str | None) -> None:
    """Refuse an apply whose artefacts would be approved by the member who prepared them."""
    if not preparer or not approver:
        raise SeedError("name both --preparer-id and --approver-id: whoever prepares a programme "
                        "artefact cannot approve it")
    try:
        same = uuid.UUID(preparer) == uuid.UUID(approver)
    except ValueError as error:
        raise SeedError(f"--preparer-id and --approver-id must be member ids: {error}") from error
    if same:
        raise SeedError("--preparer-id and --approver-id name the same member: whoever prepares a "
                        "programme artefact cannot approve it")


class PodTransport:
    """The deployed pod's admin CLI over ssh — the operator transport, no HTTP scopes."""

    def __init__(self, host: str, ssh_key: str, namespace: str, deployment: str, tenant: str,
                 kubeconfig: str, preparer: str | None = None,
                 approver: str | None = None) -> None:
        self.preparer = preparer
        self.approver = approver
        self.host = host
        self.ssh_key = os.path.expanduser(ssh_key)
        self.namespace = namespace
        self.deployment = deployment
        self.tenant = tenant
        self.kubeconfig = kubeconfig

    def remote_command(self, name: str) -> str:
        """The pod command; the approver approves and the preparer does everything else."""
        actor = self.approver if name == "governed_assets.approve" else self.preparer
        remote = (
            f"sudo KUBECONFIG={shlex.quote(self.kubeconfig)} kubectl -n {shlex.quote(self.namespace)} "
            f"exec -i deploy/{shlex.quote(self.deployment)} -- conveyor admin action invoke "
            f"--tenant {shlex.quote(self.tenant)} --name {shlex.quote(name)} --input /dev/stdin"
        )
        return f"{remote} --actor-id {shlex.quote(actor)}" if actor else remote

    def invoke(self, name: str, payload: dict[str, Any]) -> Any:
        remote = self.remote_command(name)
        command = ["ssh", "-i", self.ssh_key, "-o", "IdentitiesOnly=yes", self.host, remote]
        proc = subprocess.run(
            command, input=json.dumps(payload), capture_output=True, text=True, timeout=180
        )
        if proc.returncode != 0:
            raise SeedError(f"{name} failed ({proc.returncode}): {proc.stderr.strip()[-400:]}")
        try:
            return json.loads(proc.stdout)
        except json.JSONDecodeError as error:
            raise SeedError(f"{name} returned non-JSON ({error}): {proc.stdout[:300]!r}")


class FakeClient:
    """The self-test's in-memory record: the same action shapes the pod answers."""

    def __init__(self) -> None:
        self.assets: dict[str, dict[str, Any]] = {}
        self.documents: dict[str, dict[str, Any]] = {}
        self.bytes: dict[str, str] = {}
        self.calls: list[tuple[str, dict[str, Any]]] = []
        self._next = 0

    def add_document(self, doc_id: str, title: str, category: str, body: str) -> None:
        self.documents[doc_id] = {"id": doc_id, "title": title, "category": category, "body": body}

    def add_byte_document(self, doc_id: str, title: str, category: str, body: str) -> None:
        """A byte-backed source: `documents.get` returns no body; the text is the stored object."""
        self.documents[doc_id] = {"id": doc_id, "title": title, "category": category, "body": None}
        self.bytes[doc_id] = base64.b64encode(body.encode("utf-8")).decode("ascii")

    def add_asset(self, **row: Any) -> None:
        self.assets[row["id"]] = row

    def invoke(self, name: str, payload: dict[str, Any]) -> Any:
        self.calls.append((name, payload))
        if name == "documents.get":
            document = self.documents.get(payload["id"])
            if document is None:
                raise SeedError(f"no document {payload['id']}")
            return dict(document)
        if name == "documents.download":
            payload_bytes = self.bytes.get(payload["id"])
            if payload_bytes is None:
                raise SeedError(f"no document bytes {payload['id']}")
            return {
                "id": payload["id"],
                "content_type": "text/markdown",
                "content_base64": payload_bytes,
                "content_hash": "0" * 64,
                "byte_len": 0,
            }
        if name == "governed_assets.get":
            row = self.assets.get(payload["id"])
            if row is None:
                raise SeedError(f"no asset {payload['id']}")
            return dict(row)
        if name == "governed_assets.list":
            rows = [row for row in self.assets.values() if row.get("project_id") == payload.get("project_id")]
            return {"items": [dict(row) for row in rows], "total": len(rows)}
        if name == "governed_assets.compose":
            self._next += 1
            asset_id = f"00000000-0000-0000-0000-{self._next:012d}"
            row = {
                "id": asset_id,
                "key": derive_key(payload["title"]),
                "kind": payload["kind"],
                "title": payload["title"],
                "body": payload["body"],
                "meta": payload["meta"],
                "project_id": payload["project_id"],
                "status": "draft",
            }
            self.assets[asset_id] = row
            return dict(row)
        if name in {"governed_assets.submit", "governed_assets.approve"}:
            row = self.assets.get(payload["id"])
            if row is None:
                raise SeedError(f"no asset {payload['id']}")
            row["status"] = "in_review" if name.endswith("submit") else "approved"
            return dict(row)
        if name == "decisions.transition":
            row = self.assets.get(payload["id"])
            if row is None:
                raise SeedError(f"no asset {payload['id']}")
            if payload.get("to") != "archived":
                raise SeedError("the fake client only archives")
            row["status"] = "archived"
            return dict(row)
        raise SeedError(f"the fake client does not implement {name}")


# ── live reads ──────────────────────────────────────────────────────────────────────────────


def read_sources(client: Any) -> tuple[dict[str, dict[str, Any]], dict[str, dict[str, Any]], list[dict[str, Any]]]:
    documents: dict[str, dict[str, Any]] = {}
    by_source: dict[str, dict[str, Any]] = {}
    for entry in MANIFEST:
        source = entry["source"]
        if source not in by_source:
            document = client.invoke("documents.get", {"id": source})
            if not (document.get("body") or "").strip():
                # A byte-backed document carries no body on `documents.get`; its text is the
                # stored object, served (hash-verified) by `documents.download`.
                payload = client.invoke("documents.download", {"id": source})
                text = base64.b64decode(payload["content_base64"]).decode("utf-8")
                document = {**document, "body": text}
            by_source[source] = document
        documents[entry["kind"]] = by_source[source]
    carried_rows: dict[str, dict[str, Any]] = {
        entry["key"]: client.invoke("governed_assets.get", {"id": entry["id"]}) for entry in CARRIED
    }
    listed = client.invoke("governed_assets.list", {"project_id": P0_PROJECT_ID, "limit": 200})
    p0_assets = list(listed.get("items") or [])
    return documents, carried_rows, p0_assets


# ── self-test ───────────────────────────────────────────────────────────────────────────────


def self_test() -> int:
    def fixture() -> FakeClient:
        client = FakeClient()
        for entry in MANIFEST:
            body = (
                "# " + entry["source_title"] + "\n\nA published source body.\n\n"
                + "".join(f"{heading}\n\nThe {heading[3:]} content.\n\n" for heading in
                          ("## Information strategy", "## Risk strategy", "## Issue strategy",
                           "## Monitoring strategy", "## Communications strategy",
                           "## Quality strategy", "## Resource strategy",
                           "## Information plan", "## Communications plan", "## Quality plan",
                           "## Resource plan", "## Programme plan"))
            )
            client.add_document(entry["source"], entry["source_title"], entry.get("category", ""), body)
        # One source is byte-backed, so the `documents.download` fallback is exercised offline:
        # deleting the fallback leaves an empty body and the section slice refuses.
        plan_source = "01a25c33-715a-72ea-87f7-f5330bbae5bc"
        client.add_byte_document(
            plan_source,
            client.documents[plan_source]["title"],
            client.documents[plan_source]["category"],
            client.documents[plan_source]["body"],
        )
        for carried in CARRIED:
            client.add_asset(
                id=carried["id"], key=carried["key"], kind="adr", status="approved",
                title=carried["key"].replace("_", " ").capitalize(),
                body=f"# {carried['key']}\n\nThe narrative text of {carried['key']}.",
                meta={}, project_id="01a1d039-0d39-79ce-84b6-1173b94bc67f",
            )
        for key in FOREIGN_NARRATIVE_KEYS:
            client.add_asset(
                id="foreign-" + key[:8], key=key, kind="adr", status="approved",
                title=key, body="foreign", meta={},
                project_id="01a21af4-f064-79b3-b302-7d9d81f9d072",
            )
        return client

    # 1. The manifest covers the twenty kinds exactly once.
    kinds = [entry["kind"] for entry in MANIFEST]
    assert len(kinds) == 20 and len(set(kinds)) == 20, "manifest kinds"

    # 2. A full apply, then a second apply is a no-op (idempotency).
    client = fixture()
    documents, carried_rows, p0_assets = read_sources(client)
    assert any(name == "documents.download" for name, _ in client.calls), "the byte-backed source fallback"
    steps = build_plan(documents, carried_rows, p0_assets)
    assert sum(1 for step in steps if step.action == "create") == 20, "first run creates 20"
    assert sum(1 for step in steps if step.action == "archive") == 5, "first run archives 5"
    with tempfile.TemporaryDirectory() as directory:
        receipts = Receipts(Path(directory) / "run1")
        first = apply_plan(client, steps, documents, carried_rows, receipts)
        assert first["created"] == 20 and first["archived"] == 5, first
        assert all(client.assets[c["id"]]["status"] == "archived" for c in CARRIED), "carried archived"
        approved = {row["kind"] for row in client.assets.values()
                    if row["project_id"] == P0_PROJECT_ID and row["status"] == "approved"}
        assert approved == set(kinds), approved
        calls_after_first = len(client.calls)

        documents, carried_rows, p0_assets = read_sources(client)
        steps = build_plan(documents, carried_rows, p0_assets)
        second = apply_plan(client, steps, documents, carried_rows, Receipts(Path(directory) / "run2"))
        assert second == {"created": 0, "advanced": 0, "archived": 0, "unchanged": 25}, second
        assert all(name in {"documents.get", "documents.download", "governed_assets.get", "governed_assets.list"}
                   for name, _ in client.calls[calls_after_first:]), "second run writes nothing"

        # 3. The receipts exist for every write of the first run and the journal is append-only.
        run1 = Path(directory) / "run1"
        receipts_written = sorted(path.name for path in run1.glob("*.txt"))
        assert len(receipts_written) == 20 * 3 + 5, receipts_written
        assert (Path(directory) / "journal.jsonl").exists()

    # 3b. The approver approves; the preparer performs every other act. One person is refused.
    one, two = (f"00000000-0000-7000-8000-{n:012d}" for n in (1, 2))
    pod = PodTransport("host", "identity", "ns", "deploy", "t", "config", one, two)
    assert pod.remote_command("governed_assets.approve").endswith(f"--actor-id {two}")
    for name in ("governed_assets.compose", "governed_assets.submit", "decisions.transition"):
        assert pod.remote_command(name).endswith(f"--actor-id {one}"), name
    require_two_people(one, two)
    for pair in ((one, one), (one, None), (None, two), ("x", two)):
        try:
            require_two_people(*pair)
        except SeedError as error:
            assert "--approver-id" in str(error), error
        else:
            raise AssertionError(f"an apply without two people was accepted: {pair}")

    # 4. A re-homed narrative row is carried into its successor's body and meta.
    client = fixture()
    documents, carried_rows, p0_assets = read_sources(client)
    steps = build_plan(documents, carried_rows, p0_assets)
    body_of = {}
    for step in steps:
        if step.action != "create":
            continue
        carried = [carried_rows[c["key"]] for c in CARRIED if c["kind"] == step.entry["kind"]]
        body_of[step.entry["kind"]] = compose_body(step.entry, documents[step.entry["kind"]], carried)
        meta = compose_meta(step.entry, documents[step.entry["kind"]], carried)
        if carried:
            assert [d["id"] for d in meta["derived_from"] if d["kind"] == "governed_asset"] == [
                row["id"] for row in carried
            ], step.entry["kind"]
    assert "The narrative text of solution_intent." in body_of["refined_vision"]
    assert "The narrative text of blueprint_states." in body_of["blueprint"]
    assert "The narrative text of licensing_frame." in body_of["business_case"]

    # 5. The strategy kinds slice their own section and nothing else.
    information = body_of["information_strategy"]
    assert "The Information strategy content." in information
    assert "Risk strategy content." not in information
    assert all(f"{heading}\n" in body_of["quality_strategy"] for heading in ("## Quality strategy",))

    # 6. An unexpected approved row of a required kind is refused, never duplicated.
    client = fixture()
    client.add_asset(
        id="unexpected", key="some_other_mandate", kind="mandate", status="approved",
        title="Some other mandate", body="", meta={}, project_id=P0_PROJECT_ID,
    )
    documents, carried_rows, p0_assets = read_sources(client)
    try:
        build_plan(documents, carried_rows, p0_assets)
    except SeedError as error:
        assert "already carries" in str(error), error
    else:
        raise AssertionError("an unexpected approved row of a kind was not refused")

    # 7. A carried row that is draft is refused (only approved/archived is re-homed).
    client = fixture()
    client.assets[CARRIED[0]["id"]]["status"] = "draft"
    documents, carried_rows, p0_assets = read_sources(client)
    try:
        build_plan(documents, carried_rows, p0_assets)
    except SeedError as error:
        assert "only an approved" in str(error), error
    else:
        raise AssertionError("a draft carried row was not refused")

    # 8. The foreign GEMBA-WALK rows are never carried.
    client = fixture()
    documents, carried_rows, p0_assets = read_sources(client)
    steps = build_plan(documents, carried_rows, p0_assets)
    touched = {step.row["key"] for step in steps if step.row is not None}
    assert not (touched & set(FOREIGN_NARRATIVE_KEYS)), touched & set(FOREIGN_NARRATIVE_KEYS)

    print("self-test: 8 checks pass (20 creates, 5 archives, idempotent second run, receipts, "
          "re-homed text, section slice, two refusals, foreign rows untouched)")
    return 0


# ── main ────────────────────────────────────────────────────────────────────────────────────


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="offline plan validation (default)")
    mode.add_argument("--self-test", action="store_true", help="run the offline fixture tests")
    mode.add_argument("--apply", action="store_true", help="write through the deployed pod's admin CLI")
    mode.add_argument("--read-back", action="store_true", help="print the live state after an apply")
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
    parser.add_argument(
        "--kubeconfig", default="/etc/rancher/k3s/k3s.yaml",
        help="the pod's host kubeconfig path (read through sudo on the ssh host)",
    )
    parser.add_argument(
        "--evidence-dir", type=Path,
        default=Path("docs/evidence/asset-authoring/p0"),
        help="the register's evidence directory (relative to --root)",
    )
    parser.add_argument("--preparer-id", help="the member who composes and submits (--apply)")
    parser.add_argument("--approver-id", help="another member, who approves (--apply)")
    parser.add_argument("--timestamp", default=None, help="the receipt directory name (default: now)")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if not args.ssh_host or not args.ssh_key:
        parser.error("--ssh-host and --ssh-key (or CONVEYOR_SSH_HOST and CONVEYOR_SSH_KEY) are required")

    if args.apply:
        try:
            require_two_people(args.preparer_id, args.approver_id)
        except SeedError as error:
            print(f"REFUSED: {error}", file=sys.stderr)
            return 2

    transport = PodTransport(
        args.ssh_host, args.ssh_key, args.namespace, args.deployment, args.tenant, args.kubeconfig,
        args.preparer_id, args.approver_id,
    )
    documents, carried_rows, p0_assets = read_sources(transport)

    if args.read_back:
        print(read_back(transport, documents, carried_rows, p0_assets))
        return 0

    try:
        steps = build_plan(documents, carried_rows, p0_assets)
    except SeedError as error:
        print(f"REFUSED: {error}", file=sys.stderr)
        return 2

    for step in steps:
        print(f"  {step.action:10} {step.subject:22} {step.detail}")
    print(f"plan: {sum(1 for s in steps if s.action == 'create')} create, "
          f"{sum(1 for s in steps if s.action == 'advance')} advance, "
          f"{sum(1 for s in steps if s.action == 'archive')} archive, "
          f"{sum(1 for s in steps if s.action == 'unchanged')} unchanged")
    if not args.apply:
        return 0

    if args.timestamp:
        stamp = args.timestamp
    else:
        stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    receipts = Receipts(args.root / args.evidence_dir / stamp)
    try:
        counts = apply_plan(transport, steps, documents, carried_rows, receipts)
    except SeedError as error:
        print(f"STOPPED: {error}", file=sys.stderr)
        return 3
    print(
        f"apply: created={counts['created']} advanced={counts['advanced']} "
        f"archived={counts['archived']} unchanged={counts['unchanged']} "
        f"evidence={args.evidence_dir / stamp}"
    )
    return 0


def read_back(
    client: Any,
    documents: dict[str, dict[str, Any]],
    carried_rows: dict[str, dict[str, Any]],
    p0_assets: list[dict[str, Any]],
) -> str:
    """The acceptance read-back: every kind approved on P0, the five rows archived."""
    del documents
    approved: dict[str, int] = {}
    for row in p0_assets:
        if row.get("status") == "approved":
            approved[str(row.get("kind"))] = approved.get(str(row.get("kind")), 0) + 1
    missing = [entry["kind"] for entry in MANIFEST if approved.get(entry["kind"], 0) != 1]
    lines = [f"P0 approved typed assets: {sum(approved.values())} across {len(approved)} kinds"]
    if missing:
        lines.append("MISSING or duplicated kinds: " + ", ".join(missing))
    for entry in CARRIED:
        row = client.invoke("governed_assets.get", {"id": entry["id"]})
        lines.append(f"carried {entry['key']}: {row.get('status')}")
    return "\n".join(lines)


if __name__ == "__main__":
    sys.exit(main())
