#!/usr/bin/env python3
"""governance-chain — a project's TOGAF record through the deployed engine.

Generalises `scripts/t19-governance-chain.py` (which stays as a thin wrapper): the acts are the
same shape for a delivery project at phase G — the seven mandatory architecture artefacts, the
links, the Statement of Architecture Work, the phase-F delivery contract, the measured benefit,
the phase-G compliance reviews and the published `architecture-artifact` document — while the
content comes from the project's own plan.

Acts, in order:

  1. `architecture.artifacts_create` — one draft artefact per mandatory type, entries from the
     project's `architecture-design.md`. Approval is deferred to act 4.
  2. `architecture.contracts_request` → `architecture.board_decide` (the Architecture Board,
     citing the standing delegation) → `architecture.contracts_approve` (a distinct approver).
  3. `documents.compose` + `documents.publish` — the `architecture-artifact` output whose
     headings carry the standard's four sections.
  4. `architecture.artifacts_update` (a diagram artefact's `document_id` and `meta.viewpoint`) +
     `architecture.artifacts_approve` — the engine refuses a diagram's approval without both.
  5. `architecture.artifacts_link` — the derivation/realization/dependency edges.
  6. the benefit: T19 wrote B7's measured baseline; a profile with baseline mode `verify` (T19F)
     reads it back and never overwrites it.
  7. `architecture.reviews_record` — the profile's phase-G compliance reviews, one per live
     contract where the profile declares them.
  8. `documents.compose` + `documents.publish` again — idempotent; a published document is
     skipped.

Publication is governed (conveyor#2083 P1): `documents.publish` refuses an unpublished row
with 409 `approval_required` unless a completed approving `documents.publish` gate exists for
`document/<id>`, and the handler finds that gate itself. This chain therefore attempts the
publish — the attempt is the approved-gate check — and, when none exists, opens the gate with
`approvals.request`, prints its id and the next step, and stops that document's publication.
It NEVER calls `approvals.decide`; a person decides, and a later `--apply` publishes because
the handler finds the approved gate by its target. `--check` reports the document as not yet
published until then, which is the honest state.

The approver is the tenant's `conveyor-approver` member, acting under the published standing
delegation; the requester/writer is the operator's default tenant actor, so the contract's
requester is never its approver. Every write needs an evidence file first; the script writes one
beside the others and appends the engine's own output.

Usage:
    python3 scripts/governance-chain.py --project T19 --check
    python3 scripts/governance-chain.py --project T19F --check
    python3 scripts/governance-chain.py --project T19F --apply
    python3 scripts/governance-chain.py --project T19F --check --project-id <uuid>
    python3 scripts/governance-chain.py --project T16 --check
    python3 scripts/governance-chain.py --self-test

T19F's project id is resolved from the published snapshot (`docs/design/data/programme.json`),
which `docs/design/scripts/publish-data.sh` regenerates from the live database; pass
`--project-id` when the snapshot predates the seed. The compliance reviews are read back from the
snapshot's `architecture.json` (`compliance_reviews`) — the only read path that exposes them.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RECORDER = ROOT / "scripts" / "programme-record.py"
SNAPSHOT_DIR = ROOT / "docs" / "design" / "data"

BOARD_KEY = "conveyor-architecture-board"
DELEGATION = "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
APPROVER = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
# B7 is a programme-level benefit; the programme manager is its owner and business-change owner
# in this tenant's job model (organisation.jobs).
BENEFIT_OWNER_JOB = "01a1db6b-4f17-7e76-838d-590d71578ad1"

# The gate `documents.publish` reads before a row enters the public window (conveyor#2083 P1):
# a completed approving gate for the literal target `document/<id>`. The handler finds it; the
# publish input carries no approval id. This script opens the gate and stops — it never decides.
PUBLISH_GATE = "documents.publish"
GATE_SCAN_PAGES = 4
GATE_SCAN_LIMIT = 200
# The engine's 409 detail for a publish with no approving decision. The CLI prints the detail,
# not the error code, so this sentence distinguishes it from the other 409s (a stale version).
APPROVAL_MISSING = "has no completed approving decision"

REQUIRED_TYPES = [
    "stakeholder_map",
    "driver_goal_objective",
    "requirements_catalog",
    "solution_concept",
    "business_capability_map",
    "data_entity_catalog",
    "technology_standards",
]

# ── T19 profile — the content proven by the T19 live chain (docs/plans/T19/architecture-design.md)

T19_ARTEFACTS: dict[str, dict] = {
    "stakeholder_map": {
        "title": "T19 — Stakeholder map",
        "purpose": "Who holds an interest in the decision forum and how they are engaged.",
        "scope": "The forum's participants and consumers; §A3 of the T19 architecture design.",
        "entries": [
            ("Owner / sponsoring group", "the decision and the dissent are the record; can join any forum",
             {"influence": "high", "interest": "high", "engagement": "seat in the room or async; decides items"}),
            ("Chair", "the agenda is adopted, minutes publish behind its gate",
             {"influence": "high", "interest": "high", "engagement": "chair seat; adopts agenda; publishes minutes"}),
            ("Operations department", "its position is not outvoted silently; conditions are visible",
             {"influence": "high", "interest": "high", "engagement": "required department on operational items"}),
            ("Security department", "evidence and conflict rules are not waived",
             {"influence": "high", "interest": "high", "engagement": "required department on security items"}),
            ("Delivery department", "commitments have owners and dates",
             {"influence": "high", "interest": "high", "engagement": "required department on delivery items"}),
            ("Job bindings", "their position and evidence are typed",
             {"influence": "medium", "interest": "high", "engagement": "member/presenter seats"}),
            ("Observers", "they can read and be recorded, never count",
             {"influence": "low", "interest": "medium", "engagement": "observer seat"}),
            ("Architecture Board (T9)", "board sittings are meetings",
             {"influence": "high", "interest": "medium", "engagement": "governance_body convener"}),
            ("Programme cadence (T10)", "PI planning/demo/I&A are meeting instances",
             {"influence": "high", "interest": "medium", "engagement": "cadence agenda source"}),
        ],
    },
    "driver_goal_objective": {
        "title": "T19 — Drivers, goals and objectives",
        "purpose": "Why the decision forum exists and what it is measured against.",
        "scope": "§A4 of the T19 architecture design.",
        "entries": [
            ("DR1", "driver",
             "High-level work is decided in cross-department meetings; only the approval survives today."),
            ("G1", "goal",
             "Every decision that needed several positions carries those positions, conditions and dissent."),
            ("G2", "goal",
             "A meeting never weakens a gate; the stricter policy wins."),
            ("O1", "objective",
             "T19's §12 gate passes with a three-department majority, an inquorate deferral and a live owner decision."),
            ("O2", "objective",
             "Decision latency, agenda conversion, quorum-miss, commitment slippage and action closure recompute from rows."),
        ],
    },
    "requirements_catalog": {
        "title": "T19 — Requirements catalog",
        "purpose": "The typed conditions, constraints, assumptions and deltas the design satisfies.",
        "scope": "§A2 of the T19 architecture design; §6.8 of docs/SPEC_V2.md.",
        "entries": [
            ("R1", "condition", "A meeting is a card with a chair and a DoD; it is not a fifth unit."),
            ("R2", "condition", "A deciding item names exactly one pre-opened approval with evidence."),
            ("R3", "constraint", "A meeting cannot lower dual control, waive evidence or bypass AP-03."),
            ("R4", "constraint", "A required department's absence defers the item inquorate."),
            ("R5", "constraint", "One live position per participant per item; immutable after close."),
            ("R6", "condition", "A commitment needs an owner and a date; an action becomes a card."),
            ("R7", "condition", "Minutes are a chaired governed_asset; every line matches a row."),
            ("R8", "condition", "A human seat is an ordinary app_user; any seat role."),
            ("R9", "condition", "The owner can decide live or asynchronously over web/Telegram/MCP; first wins."),
            ("R10", "constraint", "No calendar or AV dependency; ICS is a read."),
            ("R11", "condition", "Participant-hours enter the D52 roll-up as a third source."),
            ("R12", "condition", "A forum with no decision over a cycle is flagged and retired."),
            ("R13", "assumption", "T9 governance_body and T10 programme_cadence remain the consumer seams."),
            ("R14", "delta", "approval_decision must accept a job-binding participant."),
        ],
    },
    "solution_concept": {
        "title": "T19 — Solution concept",
        "purpose": "The elements of the forum and how a position becomes a decision row.",
        "scope": "§A5 of the T19 architecture design.",
        "entries": [
            ("card(meeting)", "aggregate root",
             "The meeting is a card with its own DoD; the card type is `meeting`."),
            ("meeting", "aggregate",
             "Convener, type version, window and cadence slot; 1→1 card."),
            ("meeting_agenda_item", "aggregate member",
             "Sequence, the resolved approval, required departments, evidence and outcome."),
            ("approval", "linked decision store",
             "The pre-opened approval the item resolves; the meeting never creates a second store."),
            ("approval_decision", "decision row",
             "One row per qualifying seat, extended with a job-binding participant and the via surface."),
            ("meeting_position", "deliberation",
             "Stance, rationale, conditions, commitment and surface; never a decision."),
            ("meeting_attendance", "participant",
             "job_binding | app_user, seat and department; the record outlives the room."),
            ("governed_asset(kind=minutes)", "published artefact",
             "Drafted from the rows, published behind the chair's approval."),
            ("commitment", "outcome",
             "Becomes a project_dependency edge or a card with an owner and a date."),
            ("action", "outcome",
             "Becomes a card on the board."),
            ("decision", "outcome",
             "Derived by the close arithmetic over positions and the linked approval's stricter policy."),
        ],
    },
    "business_capability_map": {
        "title": "T19 — Business capability map",
        "purpose": "The forums the capability provides, their conveners, agenda sources and rules.",
        "scope": "§B1 of the T19 architecture design.",
        "entries": [
            ("Programme board", "MSP",
             {"convener": "sponsoring group / SRO", "agenda": "programme register, benefit-at-risk, tranche decisions",
              "rule": "chair", "outcome": "decision/commitment"}),
            ("Tranche review", "MSP",
             {"convener": "sponsoring group", "agenda": "baselines, benefit status, risk register",
              "rule": "unanimous or chair per type", "outcome": "continue/pause/stop"}),
            ("Architecture Board", "TOGAF",
             {"convener": "governance_body", "agenda": "architecture contracts, compliance, waivers, change requests",
              "rule": "majority", "outcome": "decision/action"}),
            ("Design Board", "TOGAF",
             {"convener": "governance_body", "agenda": "solution designs, design gate, deviations",
              "rule": "majority", "outcome": "decision/action"}),
            ("PI planning", "SAFe",
             {"convener": "programme manager", "agenda": "backlog by WSJF, capacity, plan approval",
              "rule": "majority", "outcome": "decision/commitment"}),
            ("System demo", "SAFe",
             {"convener": "programme manager", "agenda": "completed deliverables and evidence",
              "rule": "chair", "outcome": "information/decision"}),
            ("Inspect & adapt", "SAFe",
             {"convener": "coach", "agenda": "retro findings, lessons, kata candidates",
              "rule": "majority", "outcome": "action/commitment"}),
            ("Incident review", "operations",
             {"convener": "incident commander", "agenda": "incident, postmortem, runbook findings",
              "rule": "chair", "outcome": "decision/action"}),
        ],
    },
    "data_entity_catalog": {
        "title": "T19 — Data entity catalog",
        "purpose": "The entities the forum adds and the relationships that keep one record.",
        "scope": "§C1 of the T19 architecture design; migration 0065_meetings.sql.",
        "entries": [
            ("meeting_type", "policy, required participation, quorum, rule, evidence, window, outcomes, version",
             {"relationships": "1→* meeting"}),
            ("meeting", "card, convener, type version, window, cadence slot",
             {"relationships": "1→* agenda items, attendance; 1→1 card"}),
            ("meeting_agenda_item", "sequence, resolved object, departments, evidence, outcome",
             {"relationships": "*→1 approval; 1→* positions"}),
            ("meeting_attendance", "participant kind/id, seat, department, invitation/response",
             {"relationships": "*→1 meeting"}),
            ("meeting_position", "participant, stance, rationale, conditions, commitment, surface",
             {"relationships": "*→1 item"}),
            ("approval_decision (extended)", "human or job participant; via surface",
             {"relationships": "*→1 approval"}),
            ("governed_asset(kind=minutes)", "minutes body, status, approval",
             {"relationships": "1→1 meeting"}),
        ],
    },
    "technology_standards": {
        "title": "T19 — Technology standards",
        "purpose": "The platform the forum runs on and what it deliberately does not add.",
        "scope": "§D1 of the T19 architecture design.",
        "entries": [
            ("PostgreSQL 18", "storage",
             "RLS on every new meeting table; the four-unit model is unchanged."),
            ("Rust action registry", "interface",
             "The twelve meetings.* actions are ordinary registry actions with scopes and a parity id."),
            ("HTTP + MCP surfaces", "interface",
             "The same action reachable from the console, the agent front end and Telegram."),
            ("Leptos console", "presentation",
             "The /meetings and /meetings/:id routes render the room and the derived outcome."),
            ("Telegram adapter", "presentation",
             "The human seat answers an invitation and records a position."),
            ("ICS feed", "read-only integration",
             "Rendered from attendance; a read, never a calendar dependency."),
            ("Exclusions", "constraint",
             "No Redis, no new port, no hosted model, no calendar service, no AV service."),
        ],
    },
}

# ── T19F profile — the content of docs/plans/T19F/architecture-design.md (2026-11-25)

T19F_ARTEFACTS: dict[str, dict] = {
    "stakeholder_map": {
        "title": "T19F — Stakeholder map",
        "purpose": "Who holds an interest in the forum bindings and how they are engaged.",
        "scope": "§PSA stakeholders of the T19F architecture design.",
        "entries": [
            ("SRO / sponsoring group", "the board's decisions are deliberated and evidenced",
             {"influence": "high", "interest": "high", "engagement": "tranche review; the programme board"}),
            ("Programme manager", "the tranche-6 evidence and B7",
             {"influence": "high", "interest": "high", "engagement": "the meeting record"}),
            ("Architecture Board", "the sitting path, contracts and artefacts",
             {"influence": "high", "interest": "high", "engagement": "the sitting; the phase-G review"}),
            ("BCM", "B7's measurement",
             {"influence": "medium", "interest": "high", "engagement": "the benefit profile and the review"}),
            ("Department heads", "seats are invited and counted",
             {"influence": "high", "interest": "medium", "engagement": "the attendance rows"}),
            ("Delivery teams", "no change to the direct paths",
             {"influence": "low", "interest": "medium", "engagement": "the release note"}),
        ],
    },
    "driver_goal_objective": {
        "title": "T19F — Drivers, goals and objectives",
        "purpose": "Why the forum bindings exist and what they are measured against.",
        "scope": "§PSA drivers, goals and objectives of the T19F architecture design.",
        "entries": [
            ("DR1", "driver",
             "A policy change today has no route: the meeting type is versioned but only the schedule "
             "creates v1, and an inline policy is refused."),
            ("G1", "goal",
             "A governed policy lifecycle: a reviewed authoring asset publishes the next immutable "
             "meeting_type version."),
            ("O1", "objective",
             "A reviewed kind=policy asset publishes v2 while an in-flight meeting still resolves v1."),
            ("DR2", "driver",
             "The board's deliberation is not recorded as a meeting: architecture.board_decide writes "
             "one approval row directly."),
            ("G2", "goal",
             "A seated board decision taken in a sitting, one approval_decision row per qualifying "
             "seat with via='meeting'."),
            ("O2", "objective",
             "A sitting on a real subject closes through T19's close_item_tx and the approval status "
             "matches the derived rule."),
            ("DR3", "driver",
             "A cadence slot is scheduled by hand."),
            ("G3", "goal",
             "A cadence-driven forum: a cadence row names its meeting_type and materialises its meeting."),
            ("O3", "objective",
             "cadences.materialise called twice yields exactly one non-cancelled meeting with the "
             "bound type and the slot."),
        ],
    },
    "requirements_catalog": {
        "title": "T19F — Requirements catalog",
        "purpose": "The typed conditions and constraints the design satisfies.",
        "scope": "§PSA requirements R1–R8 of the T19F architecture design; docs/SPEC_V2.md §6.8, §12 T19F.",
        "entries": [
            ("R1", "condition", "A policy change publishes a new immutable version."),
            ("R2", "condition", "A policy change passes a human review gate (T17 authoring.review)."),
            ("R3", "condition", "An in-flight meeting keeps its pinned version."),
            ("R4", "condition", "A board subject decision can be taken in a sitting."),
            ("R5", "condition",
             "A sitting writes one approval_decision per qualifying seat with via='meeting'."),
            ("R6", "condition", "A cadence row names its meeting type and materialises one meeting."),
            ("R7", "constraint", "The direct board path is unchanged."),
            ("R8", "constraint", "The policy and cadence bindings are tenant-scoped and RLS-guarded."),
        ],
    },
    "solution_concept": {
        "title": "T19F — Solution concept",
        "purpose": "The four elements of the binding and how each keeps the one decision store.",
        "scope": "§PSA solution concept of the T19F architecture design.",
        "entries": [
            ("Authoring asset (kind=policy)", "the draft",
             "The payload carries the meeting_type; publishing the reviewed asset is the release."),
            ("meeting_type", "the runtime policy",
             "An immutable version written by authoring.publish; meetings pin a version."),
            ("Board sitting", "the decision",
             "An approval + a live meeting + a deciding agenda item; the decision is T19's "
             "close_item_tx arithmetic over positions and the linked approval's stricter policy."),
            ("Cadence materialisation", "the schedule",
             "A schedule carrying the slot and the cadence's pinned type, serialised on the cadence "
             "row; nothing else is added."),
        ],
    },
    "business_capability_map": {
        "title": "T19F — Business capability map",
        "purpose": "The capabilities the bindings realise.",
        "scope": "§HLD business capability map of the T19F architecture design.",
        "entries": [
            ("B1 Governed tenant assets", "T17",
             {"realisation": "T17's authoring route, extended with the policy payload"}),
            ("B2 Deliberated decisions", "T19",
             {"realisation": "T19's meeting, reused by the board sitting"}),
            ("B3 Cadence-driven forums", "T10",
             {"realisation": "T10's cadence row, binding to a meeting type"}),
        ],
    },
    "data_entity_catalog": {
        "title": "T19F — Data entity catalog",
        "purpose": "The columns the bindings add and the entities they reuse unchanged.",
        "scope": "§HLD data entity catalog of the T19F architecture design; migration 0073.",
        "entries": [
            ("meeting_type", "no schema change; the writer and the reads are new",
             {"migration": "reused"}),
            ("meeting", "no change; T19's uq_meeting_live stays the slot rule",
             {"migration": "reused"}),
            ("governance_body", "meeting_type_key",
             {"migration": "0073_meeting_bindings.sql"}),
            ("programme_cadence", "meeting_type_key",
             {"migration": "0073_meeting_bindings.sql"}),
            ("authoring_asset", "published_meeting_type_id",
             {"migration": "0073_meeting_bindings.sql"}),
            ("approval, approval_decision, meeting_agenda_item, meeting_attendance, meeting_position",
             "reused unchanged",
             {"migration": "reused"}),
        ],
    },
    "technology_standards": {
        "title": "T19F — Technology standards",
        "purpose": "The platform the bindings run on and the invariants they keep.",
        "scope": "§HLD technology standards of the T19F architecture design.",
        "entries": [
            ("Rust + sqlx, AdditiveForward migrations", "storage",
             "Migration 0073; every altered column is nullable and the direct paths keep working."),
            ("One ActionSpec per action", "interface",
             "HTTP + MCP + OpenAPI + generated client for the five new actions."),
            ("RLS and tenant scoping", "storage",
             "Every altered table keeps ENABLE and FORCE ROW LEVEL SECURITY."),
            ("Deterministic generators", "build",
             "Seed, coverage and docs are regenerated, never hand-edited."),
        ],
    },
}

# ── T20 profile — the content of docs/plans/T20/architecture-design.md (2026-12-07)

T20_ARTEFACTS: dict[str, dict] = {
    "stakeholder_map": {
        "title": "T20 — Stakeholder map",
        "purpose": "Who holds an interest in the command structure and how they are engaged.",
        "scope": "§A3 of the T20 architecture design.",
        "entries": [
            ("Owner / sponsoring group", "the command structure is auditable; a benefit names an accountable seat",
             {"influence": "high", "interest": "high", "engagement": "approves the tranche; owner of D70–D76"}),
            ("Programme manager", "every programme and project renders its chart from the one graph",
             {"influence": "high", "interest": "high", "engagement": "reads positions.chart; assigns RACI letters"}),
            ("Department / line seat holder", "standing authority survives every project",
             {"influence": "high", "interest": "high", "engagement": "holds line seats; grants and withholds"}),
            ("Delivery seat / job binding", "queue truth; escalation is bounded and computed",
             {"influence": "high", "interest": "high", "engagement": "reads the three queues; escalates up the chain"}),
            ("Verification / security seat", "R ≠ A; the implementer cannot accept their own work",
             {"influence": "high", "interest": "medium", "engagement": "holds A or R as the subject requires"}),
            ("Benefit owner / BCM", "the benefit resolves to an accountable seat, not a name",
             {"influence": "medium", "interest": "high", "engagement": "reads benefits.accountable_seat"}),
            ("Implementer", "excluded from the accepting A when the tenant has two or more humans",
             {"influence": "high", "interest": "medium", "engagement": "subject of the refusal; sole-holder exception"}),
            ("Console and walk user", "honest empty, denied and refusal states",
             {"influence": "medium", "interest": "medium", "engagement": "apps/web and walk destinations"}),
            ("Architecture Board", "the set is reviewed; approval is not claimed here",
             {"influence": "high", "interest": "low", "engagement": "reviews this document"}),
        ],
    },
    "driver_goal_objective": {
        "title": "T20 — Drivers, goals and objectives",
        "purpose": "Why the command structure exists and what it is measured against.",
        "scope": "The context boundary, principles AP-11, AP-01, AP-02, AP-03, AP-04 and the acceptance of the T20 architecture design.",
        "entries": [
            ("DR1", "driver",
             "The organisation is a placement (industry → department → job): authority is quoted in "
             "prose and four chart structures drift."),
            ("G1", "goal",
             "A seat with a parent, an authority set and a holder; two chains over one graph; four "
             "org charts that are four projections of one read."),
            ("O1", "objective",
             "A programme and a project each render their chart from the one graph (the plan §1 gate)."),
            ("DR2", "driver", "Authority must be computable from the record, not quoted in a charter."),
            ("G2", "goal",
             "The gate resolves position grant (or live delegation) → meta-role default → compiled "
             "scope → refuse; escalation is the lowest ancestor holding the class."),
            ("O2", "objective",
             "A seat resolves accept to the lowest ancestor holding it and refuses 409 "
             "no_authority_in_chain where none does."),
            ("DR3", "driver", "Conflicting responsibility must be structurally visible, not a convention."),
            ("G3", "goal", "Exactly one A per subject, at least one R, and one seat never both letters."),
            ("O3", "objective",
             "A second A is 409 accountable_exists and one seat as both R and A is 422 "
             "dual_control_same_holder; the sole-holder exception is tenant-scoped and visible."),
            ("DR4", "driver",
             "Derived state drifts from the work it describes when it is stored or quoted."),
            ("G4", "goal",
             "Escalation, the accountable seat, the queues and the charts are reads; a delegation "
             "expires on its own ends_at; a note never decides."),
            ("O4", "objective",
             "A benefit resolves to its accountable seat via the RACI A or the change chain's "
             "approve class; a lapsed delegation stops resolving on its own date; a note to a "
             "vacant seat is 409 position_vacant and no note moves a card."),
        ],
    },
    "requirements_catalog": {
        "title": "T20 — Requirements catalog",
        "purpose": "The typed conditions, constraints, assumptions and deltas the design satisfies.",
        "scope": "§A2 of the T20 architecture design; docs/SPEC_V2.md §4.7 and §15.1 D70–D76.",
        "entries": [
            ("R1", "condition",
             "A position is a seat, not a person: one command parent, chain ∈ line|change, six scope kinds."),
            ("R2", "constraint",
             "A parent is in the same chain at the same or a broader scope (422 position_scope_violation); "
             "a loop is 422 position_cycle."),
            ("R3", "condition",
             "The line chain is tenant → department → job; the change chain is tenant (the portfolio "
             "root) → programme → project → work package."),
            ("R4", "condition",
             "Whole-organisation, programme, project and work-package charts are one read; line seats "
             "holding a RACI letter over the scope are overlaid."),
            ("R5", "constraint",
             "Exactly one A per subject (409 accountable_exists); at least one R (422 responsible_required)."),
            ("R6", "constraint",
             "One seat is never both A and R (422 dual_control_same_holder); two seats held by one "
             "person only when the tenant has exactly one active human member."),
            ("R7", "constraint",
             "A position grant withholds, never adds, to the meta-role default (409 authority_escalation_denied)."),
            ("R8", "condition",
             "A vacant seat keeps its authority and loses its vote (409 position_vacant); it may not "
             "decide or be addressed."),
            ("R9", "constraint",
             "Escalation resolves to the lowest ancestor holding the class, or 409 "
             "no_authority_in_chain naming the class and the root."),
            ("R10", "constraint",
             "A delegation is time-boxed (ends_at mandatory); a lapsed row is ignored by the resolver, never swept."),
            ("R11", "constraint",
             "A note never moves a card; a thread resolves into a card or an approval, never a decision store."),
            ("R12", "condition",
             "A handoff is still a card; consultation, review and co-assignment are structured "
             "requests; a consultation writes a C row."),
            ("R13", "condition",
             "The three queues are computed over card, run and lease; no stored surface."),
            ("R14", "condition",
             "A benefit resolves to the A over its governing subject, else the change chain's lowest "
             "approve seat; vacant 409 position_vacant, none 409 no_authority_in_chain."),
            ("R15", "delta",
             "development_project.implementer_id becomes the project-scoped R ≠ A instance and "
             "carries the sole-holder exception."),
            ("R16", "assumption",
             "meeting_attendance.delegated_from is the delegation vocabulary; T20 reuses it."),
            ("R17", "constraint",
             "T20 touches neither organisation_layer, tenancy, the compiled role matrix, nor the four units."),
        ],
    },
    "solution_concept": {
        "title": "T20 — Solution concept",
        "purpose": "The elements of the command structure and how one graph becomes four projections.",
        "scope": "§A4 and §C1–C6 of the T20 architecture design.",
        "meta": {
            "viewpoint": "Solution Concept",
            "metamodel": "ArchiMate 3.2",
            "notation": "ArchiMate 3.2",
        },
        "entries": [
            ("position", "aggregate root",
             "A seat with at most one command parent, chain ∈ line|change, and one scope of tenant, "
             "department, programme, project, work_package or capability."),
            ("position_authority", "aggregate member",
             "position_authority(action, decision_class, allowed, max_effect); allowed=false is a "
             "withholding row and a grant never adds to the meta-role."),
            ("position_delegation", "aggregate member",
             "to_user, authority_class, starts_at, ends_at; a lapsed row is ignored by the resolver, never swept."),
            ("raci_assignment", "assignment",
             "subject_kind and subject_id, letter ∈ R|A|C|I, position_id; a row names a position, "
             "never a user, so a letter cannot escape the chain."),
            ("collaboration_request", "structured request",
             "kind ∈ consultation|review|handoff|co_assignment; a handoff names its card; a "
             "consultation writes the addressee's C row."),
            ("message_thread + message", "messaging",
             "The thread's subject is a card or an approval and resolution_kind is card|approval; "
             "thread_id is the sole membership; a note never decides."),
            ("chain_of_command", "read model",
             "(position_id, ancestor_id, depth): the one ancestry read over parent_position_id, "
             "security_invoker with the tenant predicate inside the recursion."),
            ("positions.chart", "read model",
             "The whole-organisation, programme, project and work-package charts are one graph "
             "filtered at scope with the line seats' RACI letters overlaid; no chart is authored."),
            ("position_queue | working_set | team_queue", "computed read",
             "Pure joins over card, board, list, lease and run; the surface is derived, so it cannot "
             "disagree with the work; no table."),
            ("authority resolver at precheck", "gate step",
             "position grant or live delegation → meta-role default → compiled scope → refuse; a "
             "vacant deciding seat is 409 position_vacant."),
            ("positions.escalate_for", "resolution",
             "The lowest ancestor holding the class, honouring a live delegation; else 409 "
             "no_authority_in_chain naming the class and the root."),
            ("benefits.accountable_seat", "resolution",
             "The A over the project (else programme), else the change chain's lowest approve seat; "
             "vacant is 409 position_vacant."),
            ("approval", "the only decision",
             "A note and a RACI letter are never a decision; only an approval row decides."),
        ],
    },
    "business_capability_map": {
        "title": "T20 — Business capability map",
        "purpose": "The capabilities the command structure provides, their action families and rules.",
        "scope": "§B1 of the T20 architecture design; the context boundary.",
        "meta": {
            "viewpoint": "Capability Map",
            "metamodel": "ArchiMate 3.2",
            "notation": "ArchiMate 3.2",
        },
        "entries": [
            ("Command structure", "positions",
             {"realisation": "A seat with a parent, an authority set and a holder; the four charts "
                             "are projections of the one graph (D70, D71)."}),
            ("Authority resolution", "authority",
             {"realisation": "The precheck resolver and positions.escalate_for; a grant withholds, "
                             "never adds (D73, D76)."}),
            ("Accountable assignment", "raci",
             {"realisation": "raci.matrix over the five subject kinds; exactly one A per subject; "
                             "the sole-holder exception is visible (D72)."}),
            ("Structured collaboration", "collaboration",
             {"realisation": "consultation, review, handoff and co-assignment requests; a handoff "
                             "is still a card."}),
            ("Recorded messaging", "messages",
             {"realisation": "message_thread and message; a thread resolves into a card or an "
                             "approval, never a decision (D75)."}),
            ("Computed work surface", "queues",
             {"realisation": "position_queue, working_set and team_queue over card, run and lease; "
                             "no stored surface."}),
            ("Accountable benefit ownership", "benefits",
             {"realisation": "benefits.accountable_seat resolves the A over the project (else "
                             "programme), else the change chain's approve seat."}),
        ],
    },
    "data_entity_catalog": {
        "title": "T20 — Data entity catalog",
        "purpose": "The seven table-shaped stores, the ancestry view and the computed queue reads.",
        "scope": "§C1 of the T20 architecture design; migrations 0119, 0121 and 0122.",
        "entries": [
            ("position", "tenant, chain, scope_kind, five typed scope FKs, job_id?, parent_position_id?, "
                         "holder_user_id?, binding_id?, status, version",
             {"relationships": "1→* position_authority, position_delegation; self-parent CHECK; unique "
                               "(tenant, chain, scope, five FKs, job_id, parent) NULLS NOT DISTINCT; RLS FORCE"}),
            ("position_authority", "position, action, decision_class, allowed, max_effect",
             {"relationships": "PK (position_id, action, decision_class); allowed=false withholds"}),
            ("position_delegation", "position, from/to user, authority_class, starts_at, ends_at, revoked_at",
             {"relationships": "CHECK ends_at > starts_at; live index WHERE revoked_at IS NULL; "
                               "lapses, never swept"}),
            ("raci_assignment", "tenant, subject_kind ∈ capability|department|programme|project|work_package, "
                                "subject_id, letter ∈ R|A|C|I, position_id, version",
             {"relationships": "partial unique uq_raci_accountable WHERE letter='A'; unique "
                               "uq_raci_cell; RLS FORCE"}),
            ("collaboration_request", "kind ∈ consultation|review|handoff|co_assignment, from/to seat, "
                                      "subject kind/id, verdict, card_id",
             {"relationships": "a handoff names its card (CHECK); one verdict per request"}),
            ("message_thread", "subject card|approval + id, position_id, status, resolution_kind ∈ "
                               "card|approval, resolution_id, resolved_by_position_id",
             {"relationships": "the subject and resolution CHECKs; a decision store cannot occupy a thread"}),
            ("message (extended)", "nullable from_position_id, to_position_id, thread_id, "
                                   "intent ∈ inform|ask|answer|notify",
             {"relationships": "thread_id is the sole message→thread membership; free refs stay in "
                               "meta; delivery rows unchanged"}),
            ("chain_of_command (view)", "(position_id, ancestor_id, depth) — the one ancestry read",
             {"relationships": "security_invoker = true; the tenant predicate sits inside the recursion"}),
            ("position_queue | working_set | team_queue (computed reads)",
             "ordered card rows over card, board, list, lease, run and chain descendants",
             {"relationships": "pure joins; never stored; orderings and exclusions per the design's C5"}),
        ],
    },
    "technology_standards": {
        "title": "T20 — Technology standards",
        "purpose": "The platform the command structure runs on and what it deliberately does not add.",
        "scope": "§D1 of the T20 architecture design.",
        "entries": [
            ("PostgreSQL 19", "storage",
             "ENABLE/FORCE ROW LEVEL SECURITY with tenant_isolation on every new table; the "
             "security_invoker recursive view carries the tenant predicate inside the recursion."),
            ("Rust action registry", "interface",
             "Every action is one ActionSpec → HTTP + MCP + OpenAPI + generated client; no new event kind."),
            ("Leptos console", "presentation",
             "The existing CSR/WASM console on the same binary and port serves /organisation/chart, "
             "/organisation/raci and /organisation/positions/:id."),
            ("Walk client", "presentation",
             "The same read routes and action registry; a seat is a view preset, never a privilege."),
            ("Forward-only migrations", "build",
             "0119, 0121 and 0122 carry their ledger rows; application on the live Postgres is to record."),
            ("Exclusions", "constraint",
             "No Redis, no new port, no hosted model, no graph or chat service, no second frontend, "
             "no stored chart, queue or metric."),
        ],
    },
}

T19F_LINKS = [
    ("driver_goal_objective", "requirements_catalog", "derivation"),
    ("requirements_catalog", "solution_concept", "derivation"),
    ("solution_concept", "data_entity_catalog", "realization"),
    ("solution_concept", "business_capability_map", "realization"),
    ("stakeholder_map", "business_capability_map", "dependency"),
    ("business_capability_map", "technology_standards", "realization"),
    ("data_entity_catalog", "technology_standards", "realization"),
]

T19_LINKS = [
    ("driver_goal_objective", "requirements_catalog", "derivation"),
    ("requirements_catalog", "solution_concept", "derivation"),
    ("solution_concept", "data_entity_catalog", "realization"),
    ("solution_concept", "business_capability_map", "realization"),
    ("stakeholder_map", "business_capability_map", "dependency"),
    ("business_capability_map", "technology_standards", "realization"),
    ("data_entity_catalog", "technology_standards", "realization"),
]

# The design's Artefact links: A2 derives the concept, A4 realizes C1 and B1, A3 depends on B1,
# C4's invariants are realized on D1.
T20_LINKS = [
    ("driver_goal_objective", "requirements_catalog", "derivation"),
    ("requirements_catalog", "solution_concept", "derivation"),
    ("solution_concept", "data_entity_catalog", "realization"),
    ("solution_concept", "business_capability_map", "realization"),
    ("stakeholder_map", "business_capability_map", "dependency"),
    ("business_capability_map", "technology_standards", "realization"),
    ("data_entity_catalog", "technology_standards", "realization"),
]

PROFILES: dict[str, dict] = {
    "T19": {
        "key": "T19",
        "plan": "docs/plans/T19",
        "project_id": "01a20c80-b9b8-7214-abc6-f2c4f75a1fc1",
        "programme_id": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "evidence": ROOT / "docs" / "evidence" / "t19" / "gov",
        "artefacts": T19_ARTEFACTS,
        "links": T19_LINKS,
        "enacting_actions": [
            "architecture.artifacts_create",
            "architecture.artifacts_approve",
            "architecture.contracts_request",
            "architecture.contracts_approve",
            "architecture.contracts_supersede",
            "architecture.reviews_record",
        ],
        "contract_title": "Statement of Architecture Work — T19 decision forums (2026-11-24)",
        "contract_body": {
            "assignment": "Build T19 — decision forums — to the §12 gate: a meeting is a card whose agenda items resolve approvals, whose participants hold typed positions, and whose outcomes are derived arithmetic over those positions.",
            "scope": "The meeting aggregate, the approval_decision participant extension, the minutes governed-asset kind, the twelve meetings.* actions, the Meetings destination and the two consumer seams (governance_body, programme_cadence).",
            "responsibilities": "The programme architect owns the artefact set; the Architecture Board reviews and approves; the SRO accepts the benefit B7 and the tranche evidence.",
            "acceptance_criteria": "The six §12 gate clauses plus D1–D8; the live gate recorded in docs/plans/T19/evidence.md; the closure decision in docs/plans/T19/closure-review.md.",
            "delegation_ref": DELEGATION,
        },
        "delivery_title": "Delivery contract — T19 decision forums (2026-11-24)",
        "delivery_body": {
            "commitments": [
                "The twelve meetings.* actions, the five tables and the approval_decision participant extension are delivered and live (migration 0065).",
                "The human seat is available in the web room, over Telegram and over MCP, and the first decision across surfaces counts.",
                "Minutes are a governed asset published behind the chair's approval; the meeting closes only with them.",
                "The slice's acceptance is the D1–D8 evidence and the live gate recorded in docs/plans/T19/evidence.md.",
            ],
            "compliance_method": "The Architecture Board's Phase-G compliance review reads the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
            "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
            "delegation_ref": DELEGATION,
        },
        "baseline": {
            "mode": "write",
            "value": 0,
            "unit": "deliberated cross-department decision rows before T19",
            "measured_at": "2026-11-24",
            "method": "count of meeting rows with a closed deciding agenda item before T19; the pre-T19 record holds approval rows only (docs/plans/T19/inception-analysis.md)",
        },
        "reviews": [],
        "document_title": "T19 — Architecture artifact (the typed TOGAF set)",
        "document_heading": "T19 decision forums",
        "document_intro": [
            "The typed TOGAF artefact set for T19: seven artefacts, their links, the published",
            "document and the Statement of Architecture Work they sit under.",
        ],
        "metadata": [
            ("Project", "T19 — Decision forums (meetings)"),
            ("Artefact type", "architecture-artifact (TOGAF, §8.1)"),
            ("Version", "1"),
            ("Owner", "programme-architect"),
            ("Reviewer", "Conveyor Architecture Board"),
            ("Review date", "2026-11-24"),
            ("Phase / plateau", "A–D / PSA + HLD"),
        ],
        "unit": "T19",
        "links_note": [
            "The edges follow the design's §5: goals derive requirements, requirements derive the",
            "solution concept, the concept realizes the data entities and the capability map, the",
            "stakeholder map depends on the capability map, and both the capability map and the data",
            "entities are realized on the technology standards.",
        ],
    },
    "T19F": {
        "key": "T19F",
        "plan": "docs/plans/T19F",
        "project_id": None,  # resolved from the published snapshot or --project-id
        "programme_id": None,
        "evidence": ROOT / "docs" / "evidence" / "t19f" / "gov",
        "artefacts": T19F_ARTEFACTS,
        "links": T19F_LINKS,
        "enacting_actions": [
            "architecture.artifacts_create",
            "architecture.artifacts_approve",
            "architecture.contracts_request",
            "architecture.contracts_approve",
            "architecture.contracts_supersede",
            "architecture.reviews_record",
        ],
        "contract_title": "Statement of Architecture Work — T19F forum bindings (2026-11-25)",
        "contract_body": {
            "assignment": "Build T19F — the forum bindings — to the plan's P1–P5: a meeting_type version is written only by the reviewed authoring route, a board subject is decided in a sitting with via='meeting' rows, and a cadence row materialises its own meeting exactly once.",
            "scope": "Migration 0073; the authoring publish hook and meetings.type_list/type_get; architecture.board_sit_open/board_sit_decide; cadences.materialise; the mock-UI and real-app surfaces; the programme record and its evidence.",
            "responsibilities": "The programme architect owns the artefact set; the Architecture Board reviews and approves; the programme manager owns B7's measurement; the SRO accepts the tranche-6 evidence.",
            "acceptance_criteria": "The T19F plan's P1–P5 scenarios, the live gate recorded in docs/plans/T19F/evidence.md, and the closure review in docs/plans/T19F/closure-review.md that defers project closure to the tranche-6 review.",
            "delegation_ref": DELEGATION,
        },
        "delivery_title": "Delivery contract — T19F forum bindings (2026-11-25)",
        "delivery_body": {
            "commitments": [
                "Migration 0073 is live: the authoring output link, the body and cadence meeting-type keys, and no new index on meeting.",
                "A reviewed kind=policy asset publishes the next immutable meeting_type version; an in-flight meeting keeps its pinned version.",
                "A board sitting decides a real subject through T19's close_item_tx with per-seat via='meeting' rows; the direct board path is unchanged.",
                "cadences.materialise schedules the cadence's meeting once, serialised on the cadence row; a second call returns the first.",
                "The slice's acceptance is the live gate recorded in docs/plans/T19F/evidence.md.",
            ],
            "compliance_method": "The Architecture Board's Phase-G compliance reviews read the delivered rows against the Statement of Architecture Work; each deviation is a change request or a recorded waiver.",
            "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
            "delegation_ref": DELEGATION,
        },
        "baseline": {
            "mode": "verify",
            "reference": "B7",
        },
        "reviews": [
            ("statement_of_architecture_work", "conformant"),
            ("delivery_contract", "conformant"),
        ],
        "document_title": "T19F — Architecture artifact (the typed TOGAF set)",
        "document_heading": "T19F forum bindings",
        "document_intro": [
            "The typed TOGAF artefact set for T19F: seven artefacts, their links, the published",
            "document and the Statement of Architecture Work they sit under.",
        ],
        "metadata": [
            ("Project", "T19F — Forum bindings (policy authoring, board sitting, cadence)"),
            ("Artefact type", "architecture-artifact (TOGAF, §8.1)"),
            ("Version", "1"),
            ("Owner", "programme-architect"),
            ("Reviewer", "Conveyor Architecture Board"),
            ("Review date", "2026-11-25"),
            ("Phase / plateau", "A–G / PSA + HLD + capability"),
        ],
        "unit": "T19F",
        "links_note": [
            "The edges follow the design's §Links: goals derive requirements, requirements derive the",
            "solution concept, the concept realizes the data entities and the capability map, the",
            "stakeholder map depends on the capability map, and both the capability map and the data",
            "entities are realized on the technology standards.",
        ],
    },
    "T20": {
        "key": "T20",
        "plan": "docs/plans/T20",
        "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
        "programme_id": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "evidence": ROOT / "docs" / "evidence" / "t20" / "gov",
        "artefacts": T20_ARTEFACTS,
        "links": T20_LINKS,
        "enacting_actions": [
            "architecture.artifacts_create",
            "architecture.artifacts_approve",
            "architecture.contracts_request",
            "architecture.contracts_approve",
            "architecture.contracts_supersede",
            "architecture.reviews_record",
        ],
        "contract_title": "Statement of Architecture Work — T20 org charts and the chain of command (2026-12-07)",
        "contract_body": {
            "assignment": "Build T20 — org charts, the chain of command and RACI — to the plan §1 gate: a seat with a parent, an authority set and a holder; four org charts that are projections of one position graph; a RACI surface over capability, department, programme, project and work package; and an escalation computed from the chain instead of quoted in a charter.",
            "scope": "The six new tables and the message seat-addressing columns; the chain_of_command recursive view; the authority resolver at precheck; the four chart projections; the RACI surface with exactly one A; structured collaboration, the three computed queues and recorded messaging; the apps/web /organisation destinations and the walk's Organisation routes.",
            "responsibilities": "The programme architect owns the artefact set; the Architecture Board reviews and approves; the SRO accepts the benefit and the acceptance evidence; the programme manager owns the WBS, the evidence and the closure review.",
            "acceptance_criteria": "The plan §1 gate's nine clauses, the unit gates U1–U7 in the Statement of Architecture Work's Acceptance section, and the evidence record in docs/plans/T20/evidence.md.",
            "delegation_ref": DELEGATION,
        },
        "delivery_title": "Delivery contract — T20 org charts and the chain of command (2026-12-07)",
        "delivery_body": {
            "commitments": [
                "Migrations 0119, 0121 and 0122 are applied forward-only on real Postgres: the position graph, the RACI surface, and collaboration with the message seat-addressing columns.",
                "The precheck resolver reads position grant or live delegation → meta-role default → compiled scope → refuse; a grant withholds and never adds.",
                "The four charts render from one graph; a second A is 409 accountable_exists and R alone is 422 responsible_required; the sole-holder exception is tenant-scoped and visible in raci.matrix.",
                "The three queues are computed over card, run and lease; a note never decides, and a note to a vacant seat is 409 position_vacant.",
                "A benefit resolves to its accountable seat through the RACI A or the change chain's approve class; the per-clause acceptance is the evidence record in docs/plans/T20/evidence.md.",
            ],
            "compliance_method": "The Architecture Board's Phase-G compliance review reads the delivered rows against this delivery contract, not the Statement of Architecture Work (T9 §4.3–§4.4, #395); each deviation is a change request or a recorded waiver.",
            "approval": "The Architecture Board approves this contract under the standing delegation; the board decision is cited in the approval field of the contract row.",
            "delegation_ref": DELEGATION,
        },
        # T20 has no benefit act of its own. `ensure_baseline` verify reads the programme benefit B7
        # back and never overwrites it; no T20 measurement is invented.
        "baseline": {
            "mode": "verify",
            "reference": "B7",
        },
        "reviews": [],
        "document_title": "T20 — Architecture artifact (the typed TOGAF set)",
        "document_heading": "T20 org charts and the chain of command",
        "document_intro": [
            "The typed TOGAF artefact set for T20: seven artefacts, their links, the published",
            "document and the Statement of Architecture Work they sit under.",
        ],
        "metadata": [
            ("Project", "T20 — Org charts, the chain of command and RACI"),
            ("Artefact type", "architecture-artifact (TOGAF, §8.1)"),
            ("Version", "1"),
            ("Owner", "programme-architect"),
            ("Reviewer", "Conveyor Architecture Board"),
            ("Review date", "2026-12-07"),
            ("Phase / plateau", "A–F / PSA + HLD"),
        ],
        "unit": "T20",
        "links_note": [
            "The edges follow the design's Artefact links section: the objectives derive the",
            "requirements, the requirements derive the solution concept, the concept realizes the",
            "data entities and the capability map, the stakeholder map depends on the capability map,",
            "and both the capability map and the data entities are realized on the technology standards.",
        ],
    },
}

# Assigned by select_profile().
KEY = "T19"
PLAN = "docs/plans/T19"
PROJECT = ""
PROGRAMME = ""
EVIDENCE = ROOT / "docs" / "evidence" / "t19" / "gov"
ARTEFACTS: dict[str, dict] = {}
LINKS: list = []
CONTRACT_TITLE = ""
CONTRACT_BODY: dict = {}
DELIVERY_TITLE = ""
DELIVERY_BODY: dict = {}
BASELINE: dict = {}
REVIEWS: list = []
DOCUMENT_TITLE = ""
DOCUMENT_HEADING = ""
DOCUMENT_INTRO: list = []
METADATA: list = []
UNIT = ""
LINKS_NOTE: list = []
ENACTING_ACTIONS: list | None = None


def resolve_from_snapshot(profile: dict, project_id: str | None, programme_id: str | None):
    """T19F's ids: the published snapshot, or an explicit override."""
    if project_id:
        return project_id, programme_id
    path = SNAPSHOT_DIR / "programme.json"
    if not path.exists():
        raise RuntimeError(
            f"{path} is missing; run docs/design/scripts/publish-data.sh after the seed, or pass "
            f"--project-id"
        )
    snapshot = json.loads(path.read_text(encoding="utf-8"))
    rows = snapshot.get("projects") or []
    row = next((p for p in rows if p.get("key") == profile["key"]), None)
    if row is None:
        raise RuntimeError(
            f"the snapshot has no project {profile['key']}; run `migrate --seed` and "
            f"docs/design/scripts/publish-data.sh first, or pass --project-id"
        )
    return row["id"], programme_id or row.get("programme_id")


def select_profile(key: str, *, project_id: str | None = None,
                   programme_id: str | None = None, plan: str | None = None) -> dict:
    global KEY, PLAN, PROJECT, PROGRAMME, EVIDENCE, ARTEFACTS, LINKS
    global CONTRACT_TITLE, CONTRACT_BODY, DELIVERY_TITLE, DELIVERY_BODY
    global BASELINE, REVIEWS, DOCUMENT_TITLE, DOCUMENT_HEADING, DOCUMENT_INTRO
    global METADATA, UNIT, LINKS_NOTE, ENACTING_ACTIONS
    profile = PROFILES.get(key)
    if profile is None:
        raise RuntimeError(f"unknown project {key!r}; known: {', '.join(PROFILES)}")
    resolved_project = profile["project_id"]
    resolved_programme = profile["programme_id"]
    if resolved_project is None:
        resolved_project, resolved_programme = resolve_from_snapshot(
            profile, project_id, programme_id
        )
    elif project_id:
        resolved_project = project_id
    KEY = profile["key"]
    PLAN = plan or profile["plan"]
    PROJECT = resolved_project
    PROGRAMME = resolved_programme or ""
    EVIDENCE = profile["evidence"]
    ARTEFACTS = profile["artefacts"]
    LINKS = profile["links"]
    CONTRACT_TITLE = profile["contract_title"]
    CONTRACT_BODY = profile["contract_body"]
    DELIVERY_TITLE = profile["delivery_title"]
    DELIVERY_BODY = profile["delivery_body"]
    BASELINE = profile["baseline"]
    REVIEWS = profile["reviews"]
    DOCUMENT_TITLE = profile["document_title"]
    DOCUMENT_HEADING = profile["document_heading"]
    DOCUMENT_INTRO = profile["document_intro"]
    METADATA = profile["metadata"]
    UNIT = profile["unit"]
    LINKS_NOTE = profile["links_note"]
    ENACTING_ACTIONS = profile.get("enacting_actions")
    return profile


def run_recorder(action, payload, *, evidence=None, actor=None, if_match=None,
                 read_action=None, read_input=None, read_id_from_output=None):
    command = [sys.executable, str(RECORDER), "--action", action,
               "--input", json.dumps(payload, separators=(",", ":"))]
    if evidence is not None:
        command += ["--evidence", str(evidence)]
    if actor:
        command += ["--actor-id", actor]
    if if_match is not None:
        command += ["--if-match", str(if_match)]
    if read_action:
        command += ["--read-action", read_action]
    if read_input is not None:
        command += ["--read-input", json.dumps(read_input, separators=(",", ":"))]
    if read_id_from_output:
        command += ["--read-id-from-output", read_id_from_output]
    completed = subprocess.run(command, capture_output=True, text=True)
    if completed.returncode != 0:
        detail = (completed.stderr or "") + (completed.stdout or "")
        raise RecorderError(action, completed.returncode, detail)
    parts: dict[str, dict] = {}
    label = None
    buffer: list[str] = []
    for line in completed.stdout.splitlines():
        if line.startswith("== ") and line.endswith(" =="):
            if label and buffer:
                parts[label] = json.loads("\n".join(buffer))
            label = line.strip("= ").split(": ", 1)[0]
            buffer = []
        else:
            buffer.append(line)
    if label and buffer:
        parts[label] = json.loads("\n".join(buffer))
    return parts, completed.stdout


class RecorderError(RuntimeError):
    def __init__(self, action: str, code: int, detail: str) -> None:
        super().__init__(f"{action}: recorder exited {code}\n{detail}")
        self.action = action
        self.code = code
        self.detail = detail


def read(action, payload):
    parts, _ = run_recorder(action, payload)
    return parts.get("read", {})


def evidence_file(name, header):
    EVIDENCE.mkdir(parents=True, exist_ok=True)
    path = EVIDENCE / name
    if not path.exists():
        path.write_text(header + "\n", encoding="utf-8")
    return path


def write_with_evidence(action, payload, *, name, header, actor=None, if_match=None,
                        read_action=None, read_input=None, read_id_from_output=None):
    path = evidence_file(name, header)
    try:
        parts, raw = run_recorder(
            action, payload, evidence=path, actor=actor, if_match=if_match,
            read_action=read_action, read_input=read_input,
            read_id_from_output=read_id_from_output,
        )
    except RecorderError as error:
        # A refusal is evidence too: the governed publish reads the engine's 409, and the
        # evidence file must carry the engine's own words rather than only a raised trace.
        with path.open("a", encoding="utf-8") as handle:
            handle.write("\n```\n" + (error.detail or "").rstrip() + "\n```\n")
        raise
    with path.open("a", encoding="utf-8") as handle:
        handle.write("\n```\n" + raw.rstrip() + "\n```\n")
    return parts.get("write", {}), parts.get("read-back", {})


def engine_refusal(text: str) -> tuple[int, str] | None:
    """The engine's own `(status, detail)` from the recorder's output, or None.

    The CLI prints `… refused (409): <detail>`; `programme-record` surfaces that stderr.
    """
    match = re.search(r"refused \((\d{3})\):\s*(.*)", text or "")
    if match is None:
        return None
    return int(match.group(1)), match.group(2).strip()


def pending_publish_gate(document_id: str) -> dict | None:
    """The already-open `documents.publish` gate for this document, if there is one.

    `approvals.list` cannot filter by gate or target, so the pending set is scanned
    newest-first (a prior run's gate is the newest) within a bounded number of pages.
    """
    target = f"document/{document_id}"
    cursor = None
    for _ in range(GATE_SCAN_PAGES):
        payload = {"status": "pending", "limit": GATE_SCAN_LIMIT}
        if cursor is not None:
            payload["cursor"] = cursor
        page = read("approvals.list", payload)
        gate = next(
            (row for row in page.get("items", [])
             if row.get("gate") == PUBLISH_GATE and row.get("target") == target),
            None,
        )
        if gate is not None:
            return gate
        cursor = page.get("next_cursor")
        if cursor is None:
            return None
    return None


def request_publish_gate(document_id: str) -> str:
    """Open the gate that authorises publishing `document_id`; return the approval id.

    The request names the literal `document/<id>` target the handler looks up
    (`approved_for_target_tx`); `proposed_input` is what the approver's screen shows. The
    approver is a person: this script never calls `approvals.decide`.
    """
    existing = pending_publish_gate(document_id)
    if existing is not None:
        return str(existing["id"])
    payload = {
        "gate": PUBLISH_GATE,
        "kind": "gate",
        "target": f"document/{document_id}",
        "proposed_input": {"id": document_id, "publish": True},
        "description": (
            f"Publish the `architecture-artifact` output {DOCUMENT_TITLE} ({document_id}) — "
            f"the project's published TOGAF record."
        ),
    }
    try:
        gate, _ = write_with_evidence(
            "approvals.request", payload,
            name="artifact-document-approval.md",
            header=(
                f"# {DOCUMENT_TITLE} — the publication gate\n\n"
                f"Action `approvals.request` for gate `{PUBLISH_GATE}` with target "
                f"`document/{document_id}`. The approver decides; a later run's "
                f"`documents.publish` finds the approved gate by that target.\n"
            ),
            read_action="approvals.list", read_input={"status": "pending"},
            read_id_from_output="id",
        )
    except RecorderError as error:
        refused = engine_refusal(error.detail)
        if refused is not None and refused[0] == 409:
            # A concurrent run opened this target's gate first; reuse it rather than fail.
            existing = pending_publish_gate(document_id)
            if existing is not None:
                return str(existing["id"])
        raise
    if not gate.get("id"):
        raise RuntimeError(
            f"approvals.request returned no approval id for document {document_id}: {gate}"
        )
    return str(gate["id"])


def publish_document(document, *, name, header):
    """Publish `document`, or open its gate and stop for the approver.

    `documents.publish` looks the approval up itself, so the attempt IS the approved-gate
    check: it succeeds only with a completed approving decision, and a 409 naming a missing
    decision means none exists. The gate is requested and None is returned — the chain stops
    at the human gate, and a later `--apply` publishes. Never decides.
    """
    try:
        published, _ = write_with_evidence(
            "documents.publish", {"id": document["id"], "publish": True},
            name=name, header=header, if_match=document["version"],
            read_action="documents.get", read_input={"id": document["id"]},
        )
    except RecorderError as error:
        refused = engine_refusal(error.detail)
        if refused is None or refused[0] != 409 or not (
            APPROVAL_MISSING in refused[1] or "approval_required" in refused[1]
        ):
            raise
        approval_id = request_publish_gate(document["id"])
        print(
            f"AWAIT document: approval {approval_id} is open; the approver decides "
            f"{approval_id}; re-run after"
        )
        return None
    if not (published.get("published_at") or published.get("publishable")):
        raise RuntimeError(f"document did not read back published: {published}")
    return published


def contract_body(body):
    """The profile body with its enacting actions merged in.

    The declaration is authored in the contract body; the store projects it into the typed
    `enacting_actions` column that `architecture.contracts_approve` validates. A contract with
    an empty set cannot be approved (409 `architecture_enacting_action_required`).
    """
    if not ENACTING_ACTIONS:
        return body
    return {**body, "enacting_actions": list(ENACTING_ACTIONS)}


def draft_needs_supersede(contract) -> bool:
    """True when the profile declares enacting actions and this draft does not carry them."""
    if not ENACTING_ACTIONS:
        return False
    declared = list(contract.get("enacting_actions") or [])
    return not declared or sorted(declared) != sorted(ENACTING_ACTIONS)


def supersede_stale_contract(contract, *, name):
    """Supersede a draft that cannot be approved, so a correct one can be requested."""
    header = (
        f"# {KEY} {contract.get('kind')} — stale draft superseded\n\n"
        f"Action `architecture.contracts_supersede` for contract {contract['id']}, If-Match "
        f"{contract['version']}: the draft declares no (or different) `enacting_actions`, and a "
        f"contract is approved only when it enacts at least one `architecture.*` action. A fresh "
        f"contract is requested next with {', '.join(ENACTING_ACTIONS)}.\n"
    )
    superseded, _ = write_with_evidence(
        "architecture.contracts_supersede",
        {"id": contract["id"]},
        name=name, header=header, if_match=contract["version"],
        read_action="architecture.contracts_get", read_input={"id": contract["id"]},
    )
    if superseded.get("status") != "superseded":
        raise RuntimeError(f"stale draft did not read back superseded: {superseded}")
    print(f"SUPERSEDE contract: stale draft {contract['id']} is superseded")


def load_state():
    profile = read("architecture.profile_get", {})
    artefacts = read("architecture.artifacts_list", {"project_id": PROJECT}).get("items", [])
    contracts = read("architecture.contracts_list", {"project_id": PROJECT}).get("items", [])
    benefits = read("benefits.list", {"programme_id": PROGRAMME}).get("items", [])
    reference = BASELINE.get("reference", "B7")
    benefit = next((b for b in benefits if b.get("reference") == reference), None)
    documents = read("documents.list", {"project_id": PROJECT, "category": "architecture-artifact"})
    board = read("architecture.board_get", {"key": BOARD_KEY})
    delegation = read("documents.get", {"id": DELEGATION})
    project = read("projects.get", {"id": PROJECT})
    return {
        "profile": profile,
        "artefacts": artefacts,
        "contracts": contracts,
        "benefit": benefit,
        "documents": documents.get("items", []),
        "board": board,
        "delegation": delegation,
        "project": project,
    }


def standard_types(state):
    return {row["key"]: row for row in state["profile"].get("standard") or []}


def approved_artefacts(artefacts):
    return [row for row in artefacts if row.get("status") == "approved"]


def ensure_artefacts_draft(state):
    """Create or resume each required artefact; approval is a separate, later pass.

    The engine refuses a `diagram` artefact's approval while its `document_id` is missing
    (`409 the diagram artefact is incomplete`), and the document cannot be composed until the
    rows exist — so the chain drafts the set, composes the document, and only then approves.
    Returns the live rows (id, version, artifact_kind, status) for every required type.
    """
    types = standard_types(state)
    existing = {row.get("artifact_type_id"): row for row in state["artefacts"]}
    rows = []
    for key in REQUIRED_TYPES:
        type_row = types.get(key)
        if type_row is None:
            raise RuntimeError(f"the standard has no artefact type {key!r}")
        current = existing.get(type_row["id"])
        if current and current.get("status") == "approved":
            print(f"SKIP  {key}: artefact {current['id']} is approved")
        elif current is None:
            content = ARTEFACTS[key]
            entries = [
                {"axis_a": axis_a, "axis_b": axis_b, "value": value, "position": position}
                for position, (axis_a, axis_b, value) in enumerate(content["entries"])
            ]
            payload = {
                "project_id": PROJECT,
                "artifact_type_id": type_row["id"],
                "phase_code": type_row["phase_code"],
                "plateau": type_row["plateau"],
                "artifact_kind": type_row["artifact_kind"],
                "title": content["title"],
                "purpose": content["purpose"],
                "scope": content["scope"],
                "entries": entries,
            }
            if content.get("meta"):
                # A diagram's ArchiMate metadata rides on the create, so a fresh apply does not
                # need the attach update to satisfy the approval's completeness rule.
                payload["meta"] = content["meta"]
            header = (
                f"# {content['title']}\n\n"
                f"Action `architecture.artifacts_create` for project {KEY}, type `{key}` "
                f"({type_row['phase_code']}/{type_row['plateau']}, {type_row['artifact_kind']}).\n"
                f"Entries from {PLAN}/architecture-design.md; the act is delegated by the "
                f"published standing delegation {DELEGATION}.\n"
            )
            written, read_back = write_with_evidence(
                "architecture.artifacts_create", payload, name=f"artifact-{key}.md",
                header=header, read_action="architecture.artifacts_get",
                read_id_from_output="id",
            )
            current = written
            print(f"CREATE {key}: artefact {current['id']} v{current['version']}")
        else:
            print(f"RESUME {key}: draft artefact {current['id']} v{current['version']}")
        if current.get("version") is None:
            current = read("architecture.artifacts_get", {"id": current["id"]})
        rows.append({
            "key": key,
            "id": current["id"],
            "version": current["version"],
            "artifact_kind": current.get("artifact_kind") or type_row["artifact_kind"],
            "status": current.get("status"),
            "document_id": current.get("document_id"),
        })
    return rows


def approve_artefacts(state, document_id=None):
    """Approve each required artefact, attaching the composed document to a diagram first."""
    types = standard_types(state)
    artefacts = read("architecture.artifacts_list", {"project_id": PROJECT}).get("items", [])
    existing = {row.get("artifact_type_id"): row for row in artefacts}
    approved_ids = []
    for key in REQUIRED_TYPES:
        type_row = types.get(key)
        if type_row is None:
            raise RuntimeError(f"the standard has no artefact type {key!r}")
        current = existing.get(type_row["id"])
        if current is None:
            raise RuntimeError(f"{key}: no live artefact row to approve")
        if current.get("status") == "approved":
            print(f"SKIP  {key}: artefact {current['id']} is approved")
            continue
        if current.get("artifact_kind") == "diagram":
            # A diagram is a document plus a viewpoint (SPEC_V2 §8.1): read the live row back,
            # because the list summary may not carry meta, and complete it in one update before
            # the engine's approval gate refuses it (409 `the diagram artefact is incomplete`).
            live = read("architecture.artifacts_get", {"id": current["id"]})
            live_meta = live.get("meta")
            if not isinstance(live_meta, dict):
                live_meta = {}
            profile_meta = (ARTEFACTS.get(key) or {}).get("meta") or {}
            # The live row wins on every key it already carries, including a viewpoint set by a
            # prior run; the profile fills only the absent (or blank) keys.
            merged_meta = dict(live_meta)
            for name, value in profile_meta.items():
                present = merged_meta.get(name)
                if present is None or (isinstance(present, str) and not present.strip()):
                    merged_meta[name] = value
            missing_document = not live.get("document_id")
            missing_viewpoint = not str(live_meta.get("viewpoint") or "").strip()
            if missing_document or missing_viewpoint:
                if missing_document and not document_id:
                    raise RuntimeError(
                        f"{key}: the diagram artefact needs the composed document's id first"
                    )
                patch = {"id": live["id"]}
                if missing_document:
                    patch["document_id"] = document_id
                if merged_meta != live_meta:
                    patch["meta"] = merged_meta
                view = patch.get("document_id") or live.get("document_id")
                header = (
                    f"# {live['title']} — complete the diagram artefact\n\n"
                    f"Action `architecture.artifacts_update` for artefact {live['id']}, If-Match "
                    f"{live['version']}: the engine refuses a diagram artefact's approval until "
                    f"it carries a `document_id` and a `meta.viewpoint` (`409 the diagram "
                    f"artefact is incomplete`). The architecture-artifact document it cites is "
                    f"{view}; the ArchiMate 3.2 viewpoint is "
                    f"{merged_meta.get('viewpoint')!r}.\n"
                )
                attached, read_back = write_with_evidence(
                    "architecture.artifacts_update",
                    patch,
                    name="artifact-document-attach.md", header=header,
                    if_match=live["version"],
                    read_action="architecture.artifacts_get", read_input={"id": live["id"]},
                )
                current = read_back or attached
                final_meta = current.get("meta")
                if not isinstance(final_meta, dict):
                    final_meta = {}
                if current.get("document_id") != view:
                    raise RuntimeError(f"{key}: document_id did not read back: {current}")
                if not str(final_meta.get("viewpoint") or "").strip():
                    raise RuntimeError(f"{key}: meta.viewpoint did not read back: {current}")
                print(
                    f"ATTACH {key}: artefact {current['id']} -> document "
                    f"{current.get('document_id')}, viewpoint {final_meta.get('viewpoint')!r}"
                )
            else:
                current = live
        if current.get("version") is None:
            current = read("architecture.artifacts_get", {"id": current["id"]})
        header = (
            f"# {current['title']} — approval\n\n"
            f"Action `architecture.artifacts_approve` for artefact {current['id']}, If-Match "
            f"{current['version']}. The reviewer is the tenant's `conveyor-approver` seat acting "
            f"under the standing delegation {DELEGATION}.\n"
        )
        approved, _ = write_with_evidence(
            "architecture.artifacts_approve", {"id": current["id"]}, name=f"approve-{key}.md",
            header=header, actor=APPROVER, if_match=current["version"],
            read_action="architecture.artifacts_get", read_input={"id": current["id"]},
        )
        if approved.get("status") != "approved":
            raise RuntimeError(f"{key}: approval did not read back approved: {approved}")
        approved_ids.append(approved["id"])
        print(f"APPROVE {key}: {approved['id']} is approved")
    return approved_ids


def ensure_links(state):
    # Re-read the artefacts so a resumed run sees the rows it just approved.
    artefacts = read("architecture.artifacts_list", {"project_id": PROJECT}).get("items", [])
    by_title = {row.get("artifact_type_id"): row["id"] for row in artefacts}
    types = standard_types(state)
    ids = {key: by_title.get(types[key]["id"]) for key in REQUIRED_TYPES}
    missing = [key for key, value in ids.items() if not value]
    if missing:
        raise RuntimeError(f"cannot link: no artefact for {missing}")
    existing: set[tuple[str, str, str]] = set()
    for key in REQUIRED_TYPES:
        edges = read("architecture.artifacts_links", {"id": ids[key]}).get("items", [])
        for edge in edges:
            existing.add((edge.get("from_artifact_id"), edge.get("to_artifact_id"), edge.get("kind")))
    for source_key, target_key, kind in LINKS:
        source, target = ids[source_key], ids[target_key]
        if (source, target, kind) in existing:
            print(f"SKIP  link {source_key} -{kind}-> {target_key}")
            continue
        header = (
            f"# {KEY} artefact link — {source_key} {kind} {target_key}\n\n"
            f"Action `architecture.artifacts_link` from {source} to {target}, kind `{kind}` "
            f"({PLAN}/architecture-design.md §Links).\n"
        )
        linked, _ = write_with_evidence(
            "architecture.artifacts_link",
            {"from_artifact_id": source, "to_artifact_id": target, "kind": kind},
            name="artifact-links.md", header=header,
            read_action="architecture.artifacts_links", read_input={"id": source},
        )
        print(f"LINK  {source_key} -{kind}-> {target_key}: {linked.get('id')}")


def ensure_contract(state):
    # The SoAW is THIS function's subject; once the delivery contract is live too, an unfiltered
    # `live[0]` (created_at DESC) would return it and the document body would cite the wrong
    # contract (measured 2026-12-07: the T20 document's v2 named the delivery contract as the
    # Statement of Architecture Work). Filter by kind.
    live = [
        row for row in state["contracts"]
        if row.get("status") == "live" and row.get("approved_at")
        and row.get("kind") == "statement_of_architecture_work"
    ]
    if live:
        print(f"SKIP  contract: live contract {live[0]['id']} ({live[0].get('kind')})")
        return live[0]
    draft = next(
        (row for row in state["contracts"] if row.get("status") == "draft"
         and row.get("kind") == "statement_of_architecture_work"),
        None,
    )
    contract = None
    if draft:
        current = read("architecture.contracts_get", {"id": draft["id"]})
        if draft_needs_supersede(current):
            supersede_stale_contract(current, name="contract-stale-supersede.md")
        else:
            contract = current
            print(f"RESUME contract: draft {contract['id']}")
    if contract is None:
        header = (
            f"# {CONTRACT_TITLE}\n\n"
            f"Action `architecture.contracts_request` for project {KEY}, kind "
            f"statement_of_architecture_work, phase a. Requested by the operator's default tenant "
            f"actor; approved by a distinct seat.\n"
        )
        contract, _ = write_with_evidence(
            "architecture.contracts_request",
            {"project_id": PROJECT, "kind": "statement_of_architecture_work",
             "phase_code": "a", "title": CONTRACT_TITLE,
             "purpose": "govern the architecture work for the programme",
             "scope": "the statement of architecture work",
             "review_date": "2027-01-15",
             "body": contract_body(CONTRACT_BODY)},
            name="contract-request.md", header=header,
            read_action="architecture.contracts_get", read_id_from_output="id",
        )
        print(f"REQUEST contract: {contract['id']} v{contract['version']}")
    header = (
        f"# {KEY} architecture contract — the Board's decision\n\n"
        f"Action `architecture.board_decide` by the Architecture Board on contract "
        f"{contract['id']}, citing the standing delegation {DELEGATION}. The outcome approval is "
        f"the independent authority the contract approval cites.\n"
    )
    decision, _ = write_with_evidence(
        "architecture.board_decide",
        {"body_id": state["board"]["id"], "decision": "approved",
         "subject_kind": "contract", "subject_id": contract["id"],
         "delegation_ref": DELEGATION,
         "evidence": {"delegation_ref": DELEGATION,
                      "basis": f"{KEY}'s architecture design, its artefact set and its live gate"}},
        name="contract-board-decision.md", header=header, actor=APPROVER,
        read_action="architecture.board_get", read_input={"id": state["board"]["id"]},
    )
    approval_id = decision.get("approval_id")
    if not approval_id:
        raise RuntimeError(f"board_decide returned no approval_id: {decision}")
    print(f"BOARD contract {contract['id']} approved: {approval_id}")
    header = (
        f"# {KEY} architecture contract — approval\n\n"
        f"Action `architecture.contracts_approve` for contract {contract['id']}, If-Match "
        f"{contract['version']}, approval {approval_id}, delegation {DELEGATION}. The approver is "
        f"`conveyor-approver`, distinct from the requester.\n"
    )
    approved, _ = write_with_evidence(
        "architecture.contracts_approve",
        {"id": contract["id"], "approval_id": approval_id, "delegation_ref": DELEGATION},
        name="contract-approve.md", header=header, actor=APPROVER,
        if_match=contract["version"],
        read_action="architecture.contracts_get", read_input={"id": contract["id"]},
    )
    if approved.get("status") != "live" or not approved.get("approved_at"):
        raise RuntimeError(f"contract did not read back live: {approved}")
    if approved.get("requested_by") and approved.get("requested_by") == approved.get("approved_by"):
        raise RuntimeError(f"contract requester is its approver: {approved}")
    print(f"APPROVE contract: {contract['id']} is live")
    return approved


def complete_baseline(baseline) -> bool:
    """A measurement record; `value` may legitimately be 0 (a pre-T19 count)."""
    return (
        isinstance(baseline, dict)
        and baseline.get("value") is not None
        and all(baseline.get(k) for k in ("unit", "measured_at", "method"))
    )


def ensure_delivery_contract(state):
    """The programme's second contract kind: the phase-F delivery contract.

    Every closed delivery project in the tenant carries a `statement_of_architecture_work`
    (phase A) and a `delivery_contract` (phase F); T19 carried only the first. The
    delivery-contract artefact standard and phase F's contract section resolve on this row.
    """
    live = [
        row for row in state["contracts"]
        if row.get("kind") == "delivery_contract" and row.get("status") == "live"
    ]
    if live:
        print(f"SKIP  delivery contract: live {live[0]['id']}")
        return live[0]
    draft = next(
        (row for row in state["contracts"]
         if row.get("kind") == "delivery_contract" and row.get("status") == "draft"),
        None,
    )
    contract = None
    if draft:
        current = read("architecture.contracts_get", {"id": draft["id"]})
        if draft_needs_supersede(current):
            supersede_stale_contract(current, name="delivery-contract-stale-supersede.md")
        else:
            contract = current
            print(f"RESUME delivery contract: draft {contract['id']}")
    if contract is None:
        header = (
            f"# {DELIVERY_TITLE}\n\n"
            f"Action `architecture.contracts_request` for project {KEY}, kind delivery_contract, "
            f"phase f. Requested by the operator's default tenant actor; approved by a distinct "
            f"seat after the Board's decision.\n"
        )
        contract, _ = write_with_evidence(
            "architecture.contracts_request",
            {"project_id": PROJECT, "kind": "delivery_contract", "phase_code": "f",
             "title": DELIVERY_TITLE,
             "purpose": "govern the delivery for the programme",
             "scope": "the delivery contract",
             "review_date": "2027-01-15",
             "body": contract_body(DELIVERY_BODY)},
            name="delivery-contract-request.md", header=header,
            read_action="architecture.contracts_get", read_id_from_output="id",
        )
        print(f"REQUEST delivery contract: {contract['id']} v{contract['version']}")
    header = (
        f"# {KEY} delivery contract — the Board's decision\n\n"
        f"Action `architecture.board_decide` by the Architecture Board on contract "
        f"{contract['id']}, citing the standing delegation {DELEGATION}.\n"
    )
    decision, _ = write_with_evidence(
        "architecture.board_decide",
        {"body_id": state["board"]["id"], "decision": "approved",
         "subject_kind": "contract", "subject_id": contract["id"],
         "delegation_ref": DELEGATION,
         "evidence": {"delegation_ref": DELEGATION,
                      "basis": f"{KEY}'s delivered actions, tables and live gate against the Statement of Architecture Work"}},
        name="delivery-contract-board-decision.md", header=header, actor=APPROVER,
        read_action="architecture.board_get", read_input={"id": state["board"]["id"]},
    )
    approval_id = decision.get("approval_id")
    if not approval_id:
        raise RuntimeError(f"board_decide returned no approval_id: {decision}")
    header = (
        f"# {KEY} delivery contract — approval\n\n"
        f"Action `architecture.contracts_approve` for contract {contract['id']}, If-Match "
        f"{contract['version']}, approval {approval_id}, delegation {DELEGATION}. The approver is "
        f"`conveyor-approver`, distinct from the requester.\n"
    )
    approved, _ = write_with_evidence(
        "architecture.contracts_approve",
        {"id": contract["id"], "approval_id": approval_id, "delegation_ref": DELEGATION},
        name="delivery-contract-approve.md", header=header, actor=APPROVER,
        if_match=contract["version"],
        read_action="architecture.contracts_get", read_input={"id": contract["id"]},
    )
    if approved.get("status") != "live" or not approved.get("approved_at"):
        raise RuntimeError(f"delivery contract did not read back live: {approved}")
    print(f"APPROVE delivery contract: {contract['id']} is live")
    return approved


def ensure_baseline(state):
    benefit = state["benefit"]
    if not benefit:
        raise RuntimeError(f"{BASELINE.get('reference', 'B7')} is not a live benefit profile")
    if BASELINE.get("mode") == "verify":
        if complete_baseline(benefit.get("baseline")) and benefit.get("benefit_owner_job_id"):
            print(f"SKIP  {benefit['reference']}: read back, not overwritten ({benefit['baseline']})")
            return benefit
        raise RuntimeError(
            f"{benefit['reference']} has no complete baseline or owner; it is not this profile's "
            f"to write — the owning project sets it"
        )
    baseline = benefit.get("baseline")
    if complete_baseline(baseline) and benefit.get("benefit_owner_job_id"):
        print(f"SKIP  {benefit['reference']}: measurement record and owner are already set ({baseline})")
        return benefit
    header = (
        f"# {benefit['reference']} — the measured baseline and its owner\n\n"
        f"Action `benefits.update` for benefit profile {benefit['id']} ({benefit['reference']}): the "
        f"pre-T19 baseline is a measurement record (zero deliberated cross-department decision rows "
        f"existed before T19, docs/plans/T19/inception-analysis.md), and the benefit owner is the "
        f"programme manager job {BENEFIT_OWNER_JOB}. The act is delegated by the standing delegation "
        f"{DELEGATION}.\n"
    )
    payload = {
        "id": benefit["id"],
        "baseline": {
            "value": BASELINE["value"],
            "unit": BASELINE["unit"],
            "measured_at": BASELINE["measured_at"],
            "method": BASELINE["method"],
        },
        "measurement_method": benefit.get("measurement_method"),
        "owner_job_id": benefit.get("owner_job_id") or BENEFIT_OWNER_JOB,
        "benefit_owner_job_id": benefit.get("benefit_owner_job_id") or BENEFIT_OWNER_JOB,
    }
    updated, _ = write_with_evidence(
        "benefits.update", payload, name="benefit-b7-baseline.md", header=header,
        if_match=benefit["version"],
        read_action="benefits.get", read_input={"id": benefit["id"]},
    )
    if not complete_baseline(updated.get("baseline")) or not updated.get("benefit_owner_job_id"):
        raise RuntimeError(f"{benefit['reference']} did not read back: {updated}")
    print(f"UPDATE {benefit['reference']}: baseline {BASELINE['value']} {BASELINE['unit']}; "
          f"owner {BENEFIT_OWNER_JOB}")
    return updated


def review_checks(contract, delegation, types, artefacts):
    """What the compliance review checked, each with the row that shows it.

    Every entry is read from rows this run read back from the live record. A fact that does not
    hold refuses the review; one the record does not carry (an unknown requester) is not listed.
    """
    kind = contract.get("kind")
    if contract.get("status") != "live" or not contract.get("approved_at"):
        raise RuntimeError(f"the {kind} contract is not live and approved: {contract}")
    checks = [{
        "check": f"the {kind} contract is live and approved",
        "evidence": f"contract {contract['id']} version {contract.get('version')}, approved at "
                    f"{contract['approved_at']} under approval {contract.get('approval_id')}",
    }]
    requester, approver = contract.get("requested_by"), contract.get("approved_by")
    if requester and approver:
        if requester == approver:
            raise RuntimeError(f"the {kind} contract's requester approved it: {contract}")
        checks.append({
            "check": "the contract's approver is not its requester",
            "evidence": f"requested by {requester}, approved by {approver}",
        })
    if not delegation.get("published_at"):
        raise RuntimeError(f"the standing delegation is not published: {delegation}")
    checks.append({
        "check": "the standing delegation is published",
        "evidence": f"document {delegation.get('id')}, published at {delegation['published_at']}",
    })
    approved = {
        row.get("artifact_type_id"): row for row in artefacts if row.get("status") == "approved"
    }
    for key in REQUIRED_TYPES:
        artefact = approved.get((types.get(key) or {}).get("id"))
        if artefact is None:
            raise RuntimeError(f"no approved {key} artefact to review the {kind} contract against")
        checks.append({
            "check": f"the required {key} artefact is approved",
            "evidence": f"artefact {artefact['id']} version {artefact.get('version')}",
        })
    return checks


def review_already_recorded(detail):
    """Whether the engine refused a review because the contract already carries its one level.

    Only that conflict counts. Every other refusal of the action also speaks of "a compliance
    review" (the requester who reviews, a review with no checks), and none of them recorded a row.
    """
    refused = engine_refusal(detail)
    return refused is not None and refused[0] == 409 and "already records its one level" in refused[1]


def ensure_reviews(state):
    """Record the profile's phase-G compliance reviews, one per live contract.

    `architecture_compliance_review` is unique per (tenant, project, contract): the store's
    "one level per contract" rule surfaces a repeat as a conflict, which a resumed run treats as
    already recorded. No read action exposes the rows; `check()` reads them from the published
    snapshot's `architecture.json`.
    """
    if not REVIEWS:
        print("SKIP  reviews: this profile's chain records none")
        return []
    # Re-read: on a fresh run the two contracts were approved after `state` was loaded.
    contracts = read("architecture.contracts_list", {"project_id": PROJECT}).get("items", [])
    live = {
        row.get("kind"): row
        for row in contracts
        if row.get("status") == "live" and row.get("approved_at")
    }
    artefacts = read("architecture.artifacts_list", {"project_id": PROJECT}).get("items", [])
    delegation = state["delegation"].get("document", state["delegation"])
    recorded = []
    for kind, level in REVIEWS:
        contract = live.get(kind)
        if contract is None:
            raise RuntimeError(f"no live {kind} contract to review")
        payload = {
            "project_id": PROJECT,
            "contract_id": contract["id"],
            "level": level,
            "findings": [],
            "evidence": {
                "basis": f"{KEY}'s live gate and published evidence against the {kind}",
                "checks": review_checks(contract, delegation, standard_types(state), artefacts),
            },
            "delegation_ref": DELEGATION,
        }
        header = (
            f"# {KEY} phase-G compliance review — {kind}\n\n"
            f"Action `architecture.reviews_record` for contract {contract['id']} ({kind}), level "
            f"`{level}`, by `conveyor-approver` under the standing delegation {DELEGATION}. The "
            f"reviewer is distinct from the contract's requester.\n"
        )
        try:
            written, _ = write_with_evidence(
                "architecture.reviews_record", payload, name=f"review-{kind}.md",
                header=header, actor=APPROVER,
                read_action="architecture.contracts_get", read_input={"id": contract["id"]},
            )
        except RecorderError as error:
            if review_already_recorded(error.detail):
                print(f"SKIP  review {kind}: already recorded (the store refuses a second level)")
                recorded.append({"kind": kind, "level": level, "contract_id": contract["id"]})
                continue
            raise
        recorded.append(written)
        print(f"REVIEW {kind}: {level} recorded by {written.get('reviewed_by')}")
    return recorded


def snapshot_reviews():
    """The published `architecture.json` compliance reviews for this project."""
    path = SNAPSHOT_DIR / "architecture.json"
    if not path.exists():
        return None
    snapshot = json.loads(path.read_text(encoding="utf-8"))
    rows = snapshot.get("compliance_reviews")
    if rows is None:
        architecture = snapshot.get("architecture") or {}
        rows = architecture.get("compliance_reviews")
    if rows is None:
        return None
    return [row for row in rows if row.get("project_id") == PROJECT]


def document_body(state, contract, artefacts):
    types = standard_types(state)
    lines = [
        f"# Architecture artefact — {DOCUMENT_HEADING}",
        "",
        *DOCUMENT_INTRO,
        "",
        "## Metadata",
        "",
        "| Field | Value |",
        "|---|---|",
    ]
    for field, value in METADATA:
        lines.append(f"| {field} | {value} |")
    lines.append(f"| Authority | standing delegation {DELEGATION} (published decision output under P0) |")
    lines += [
        "",
        "## Entries",
        "",
        "| Artefact | Type | Phase / plateau | Entries | Status |",
        "|---|---|---|---|---|",
    ]
    for artefact in artefacts:
        type_row = next((t for t in types.values() if t["id"] == artefact.get("artifact_type_id")), {})
        lines.append(
            f"| {artefact.get('title')} ({artefact.get('id')}) | {type_row.get('key', '?')} | "
            f"{artefact.get('phase_code')}/{artefact.get('plateau')} | "
            f"{len(ARTEFACTS.get(type_row.get('key'), {}).get('entries', []))} | "
            f"{artefact.get('status')} |"
        )
    lines += [
        "",
        "Every entry is a row in `architecture_artifact_entry`; the seven types are the standard's "
        "phase A–D mandatory set for a project at phase G.",
        "",
        "## Links",
        "",
        "| From | Kind | To |",
        "|---|---|---|",
    ]
    for source_key, target_key, kind in LINKS:
        lines.append(f"| {ARTEFACTS[source_key]['title']} | {kind} | {ARTEFACTS[target_key]['title']} |")
    lines += [
        "",
        *LINKS_NOTE,
        "",
        "## Document",
        "",
        f"This output is the published `architecture-artifact` document for {KEY}. The artefact set "
        f"sits under the Statement of Architecture Work `{contract.get('title')}` "
        f"({contract.get('id')}), approved by the Architecture Board under the standing "
        f"delegation; the board decision is `{contract.get('approval_id')}`.",
        "",
    ]
    return "\n".join(lines)


def ensure_document(state, contract):
    # Re-read: the chain calls this twice per apply (before and after the artefact approval).
    # The second call sees either the document the first one published, or — while the
    # publication gate is pending — the composed draft, whose gate the pending scan reuses
    # instead of opening a second one.
    documents = read(
        "documents.list", {"project_id": PROJECT, "category": "architecture-artifact"}
    ).get("items", [])
    published = [
        doc for doc in documents
        if doc.get("published_at") or doc.get("publishable") is True
    ]
    if published:
        # The document is composed before the artefacts are approved (a diagram artefact needs
        # its document_id first), so a published body can still carry the draft rows. Recompose
        # from the live approved artefacts and rewrite a body that no longer matches.
        document_id = published[0]["id"]
        detail = read("documents.get", {"id": document_id})
        current = detail.get("document", detail)
        artefacts = read("architecture.artifacts_list", {"project_id": PROJECT}).get("items", [])
        approved = [row for row in artefacts if row.get("status") == "approved"]
        expected = document_body(state, contract, approved)
        if (current.get("body") or "") == expected:
            print("SKIP document: body matches the approved artefacts")
            return current
        header = (
            f"# {DOCUMENT_TITLE} — refresh after artefact approval\n\n"
            f"Action `documents.update` for document {document_id}, If-Match "
            f"{current['version']}: the body was composed before the artefacts were approved, so "
            f"its Entries table still shows the draft statuses. The body is recomposed from the "
            f"live approved artefacts only; `documents.publish` republishes it.\n"
        )
        updated, _ = write_with_evidence(
            "documents.update", {"id": document_id, "body": expected},
            name="artifact-document-update.md", header=header,
            if_match=current["version"],
            read_action="documents.get", read_input={"id": document_id},
        )
        header = (
            f"# {DOCUMENT_TITLE} — republication after artefact approval\n\n"
            f"Action `documents.publish` for document {document_id}, If-Match "
            f"{updated['version']}. The body now carries the approved artefact rows; the "
            f"republish advances the served record to the refreshed content.\n"
        )
        republished = publish_document(
            updated, name="artifact-document-republish.md", header=header
        )
        if republished is None:
            # A row someone unpublished before this refresh: the update stands and the
            # publication waits on the approver, exactly like a first publication.
            return current
        rows = []
        in_entries = False
        for line in (republished.get("body") or "").splitlines():
            if line.strip() == "## Entries":
                in_entries = True
                continue
            if in_entries and line.startswith("## "):
                break
            if in_entries and line.startswith("| "):
                cells = [cell.strip() for cell in line.strip("|").split("|")]
                if cells and cells[0] != "Artefact":
                    rows.append(cells)
        stale = [row for row in rows if row[-1] != "approved"]
        if stale or len(rows) != len(approved):
            raise RuntimeError(
                f"refreshed document Entries do not carry the approved artefact rows: "
                f"{len(rows)} row(s), {len(stale)} not approved"
            )
        print(
            f"REFRESH document: {document_id} v{republished.get('version')} carries "
            f"{len(rows)} approved artefact row(s)"
        )
        return republished
    draft = documents[0] if documents else None
    if draft:
        document = draft
        print(f"RESUME document: draft {document['id']} v{document['version']}")
    else:
        artefacts = read("architecture.artifacts_list", {"project_id": PROJECT}).get("items", [])
        # The document is composed before approval (a diagram artefact needs its document_id
        # first), so the body carries the draft rows, not only the approved ones.
        types = standard_types(state)
        required = {types[key]["id"] for key in REQUIRED_TYPES}
        focused = [row for row in artefacts if row.get("artifact_type_id") in required]
        body = document_body(state, contract, focused)
        header = (
            f"# {DOCUMENT_TITLE}\n\n"
            f"Action `documents.compose` for project {KEY}, category architecture-artifact. The body "
            f"carries the standard's Metadata / Entries / Links / Document headings; publication is "
            f"the admin act `documents.publish`.\n"
        )
        document, _ = write_with_evidence(
            "documents.compose",
            {"title": DOCUMENT_TITLE, "project_id": PROJECT, "category": "architecture-artifact",
             "unit": UNIT, "body": body},
            name="artifact-document-compose.md", header=header,
            read_action="documents.get", read_id_from_output="id",
        )
        print(f"COMPOSE document: {document['id']} v{document['version']}")
    header = (
        f"# {DOCUMENT_TITLE} — publication\n\n"
        f"Action `documents.publish` for document {document['id']}, If-Match "
        f"{document['version']}. Publication moves the output into the public window; the template "
        f"check covers the four required headings.\n"
    )
    published_doc = publish_document(
        document, name="artifact-document-publish.md", header=header
    )
    if published_doc is None:
        # The draft stands, composed and unpublished, for the run after the decision: the
        # handler then finds the approved gate by `document/<id>` and publishes it.
        return document
    print(f"PUBLISH document: {document['id']} is published")
    return published_doc


def apply():
    state = load_state()
    delegation = state["delegation"].get("document", state["delegation"])
    if not (delegation.get("status") == "active" and delegation.get("publishable")
            and delegation.get("published_at")):
        raise RuntimeError(f"standing delegation {DELEGATION} is not published and active: {delegation}")
    print(f"delegation: {delegation.get('title')} is active and published")
    project = state["project"].get("project", state["project"])
    if project.get("key") != KEY:
        raise RuntimeError(f"projects.get returned {project.get('key')!r}, not {KEY!r}")
    # Draft → contract → compose the document → approve. The engine refuses a diagram
    # artefact's approval until its `document_id` is set, so the document must exist first.
    ensure_artefacts_draft(state)
    contract = ensure_contract(state)
    ensure_delivery_contract(state)
    document = ensure_document(state, contract)
    approve_artefacts(state, document_id=document.get("id"))
    ensure_links(state)
    ensure_baseline(state)
    ensure_reviews(state)
    ensure_document(state, contract)
    return check()


def check():
    state = load_state()
    types = standard_types(state)
    failures: list[str] = []

    def expect(condition, message):
        print(f"{'PASS' if condition else 'FAIL'} {message}")
        if not condition:
            failures.append(message)

    project = state["project"].get("project", state["project"])
    expect(project.get("key") == KEY, f"the live project row is {KEY} (got {project.get('key')!r})")

    approved = {
        row.get("artifact_type_id"): row
        for row in state["artefacts"] if row.get("status") == "approved"
    }
    for key in REQUIRED_TYPES:
        type_row = types.get(key)
        expect(type_row is not None and type_row["id"] in approved,
               f"artefact {key} is approved on {KEY}")

    contracts = [row for row in state["contracts"]
                 if row.get("status") == "live" and row.get("approved_at")]
    expect(bool(contracts), f"{KEY} has a live, approved architecture contract")
    expect(any(row.get("kind") == "delivery_contract" for row in contracts),
           f"{KEY} has a live delivery contract")
    if contracts:
        contract = contracts[0]
        expect(not contract.get("requested_by") or contract.get("requested_by") != contract.get("approved_by"),
               "the contract's requester is not its approver")

    benefit = state["benefit"] or {}
    baseline = benefit.get("baseline")
    reference = BASELINE.get("reference", "B7")
    expect(complete_baseline(baseline), f"{reference}'s baseline is a measurement record")
    expect(bool(benefit.get("benefit_owner_job_id")), f"{reference} has a benefit owner job")

    documents = state["documents"]
    published = [doc for doc in documents if doc.get("published_at") or doc.get("publishable") is True]
    expect(bool(published), "the architecture-artifact document is published")
    if published:
        detail = read("documents.get", {"id": published[0]["id"]})
        document = detail.get("document", detail)
        body = document.get("body") or ""
        for heading in ("Metadata", "Entries", "Links", "Document"):
            expect(f"## {heading}" in body, f"the document carries the {heading} heading")

    if REVIEWS:
        rows = snapshot_reviews()
        if rows is None:
            expect(False, "the published architecture.json carries compliance reviews "
                          "(run docs/design/scripts/publish-data.sh)")
        else:
            by_contract = {row.get("contract_id"): row for row in rows}
            for kind, level in REVIEWS:
                live = next((row for row in contracts if row.get("kind") == kind), None)
                expect(live is not None, f"a live {kind} contract exists to review")
                if live is None:
                    continue
                row = by_contract.get(live["id"])
                expect(row is not None, f"the {kind} review is recorded for {KEY}")
                if row is not None:
                    expect(row.get("level") == level,
                           f"the {kind} review level is {level} (got {row.get('level')!r})")

    print(f"all {KEY} governance-chain checks passed" if not failures
          else f"{len(failures)} check(s) failed")
    return 0 if not failures else 1


# ── T16 (unit #2090, LIFE.16) — the delivery-contract record is a decision, not a live row.
#
# GAP-2090-15 measured that T16 has no live delivery contract: the 2026-11-23 closure review
# claimed a live contract and a compliant Phase-G review, and that claim is wrong. ADR 0030 §2
# raises and signs the T16 delivery-contract request on 2026-12-10 and keeps the 2026-11-23
# claim as unedited history. The T16 check therefore reads the record itself — no live engine
# call and no write — and proves all three facts in the Decision section, while the evidence
# record still carries the original claim wording unrewritten.

T16_DECISION = ROOT / "docs" / "decisions" / "0030-package-b-governance-contracts.md"
T16_CLAIM_RECORD = ROOT / "docs" / "evidence" / "rework" / "tranche-4" / "T16-pack-readiness.md"

T16_CLAUSES = [
    ("the T16 delivery-contract request is raised and signed",
     r"T16 delivery-contract request is raised and signed"),
    ("the request is recorded against T16",
     r"request is recorded against T16\b"),
    ("the Board approval is signed on 2026-12-10",
     r"its Board approval is signed on 2026-12-10"),
    ("the 2026-11-23 claim is marked superseded",
     r"2026-11-23 claim of a live contract and compliant Phase-G is marked superseded"),
    ("the superseded claim stands as unedited history",
     r"stands as unedited history"),
]

T16_CLAIM_CHECKS = [
    ("the original 2026-11-23 claim record is present", None),
    ("the original claim record still names the 2026-11-23 closure review",
     "2026-11-23 closure review"),
    ("the original claim record still carries its unedited 'claimed' wording", "claimed"),
]


def _normalise(text: str) -> str:
    return " ".join(text.split())


def _decision_section(text: str) -> str:
    """The Decision section only; a fact in the Context is not the decision."""
    start = text.find("## Decision")
    if start < 0:
        return ""
    end = text.find("## Consequences", start + len("## Decision"))
    return text[start:end if end >= 0 else len(text)]


def t16_findings(decision_text: str, claim_text: str | None) -> list[str]:
    """The record facts that are missing; an empty list means LIFE.16's chain holds."""
    section = _normalise(_decision_section(decision_text))
    findings = [label for label, pattern in T16_CLAUSES if not re.search(pattern, section)]
    claim = _normalise(claim_text or "")
    for label, needle in T16_CLAIM_CHECKS:
        if needle is None:
            if claim_text is None:
                findings.append(label)
        elif needle not in claim:
            findings.append(label)
    return findings


def check_t16(decision=None, claim_record=None) -> int:
    decision = Path(decision) if decision else T16_DECISION
    claim_record = Path(claim_record) if claim_record else T16_CLAIM_RECORD
    if not decision.exists():
        print(f"FAIL the T16 decision record exists at {decision}")
        return 1
    claim_text = claim_record.read_text(encoding="utf-8") if claim_record.exists() else None
    missing = set(t16_findings(decision.read_text(encoding="utf-8"), claim_text))
    for label, _pattern in T16_CLAUSES:
        print(f"{'FAIL' if label in missing else 'PASS'} {label}")
    for label, _needle in T16_CLAIM_CHECKS:
        print(f"{'FAIL' if label in missing else 'PASS'} {label}")
    print("all T16 governance-chain checks passed" if not missing
          else f"{len(missing)} check(s) failed")
    return 0 if not missing else 1


def t16_self_test() -> int:
    """Drive t16_findings with mutations of the record; no live read, no write."""
    if not T16_DECISION.exists() or not T16_CLAIM_RECORD.exists():
        print("FAIL T16 self-test: the record fixtures are present", file=sys.stderr)
        return 1
    real = T16_DECISION.read_text(encoding="utf-8")
    claim = T16_CLAIM_RECORD.read_text(encoding="utf-8")
    cases = [
        ("the intact record passes", real, claim, []),
        ("a removed request clause fails",
         real.replace("delivery-contract request is raised and signed",
                      "delivery-contract request is pending"),
         claim, ["the T16 delivery-contract request is raised and signed"]),
        ("an unsigned approval fails",
         real.replace("its Board approval is signed on 2026-12-10",
                      "its Board approval is unsigned"),
         claim, ["the Board approval is signed on 2026-12-10"]),
        ("a claim left in force fails",
         real.replace("is marked superseded", "remains in force"),
         claim, ["the 2026-11-23 claim is marked superseded"]),
        ("a lost 'unedited' statement fails",
         real.replace(" and stands as unedited history", ""),
         claim, ["the superseded claim stands as unedited history"]),
        ("a rewritten claim fails",
         real, claim.replace("claimed", "confirmed"),
         ["the original claim record still carries its unedited 'claimed' wording"]),
        ("a missing claim record fails", real, None,
         ["the original 2026-11-23 claim record is present",
          "the original claim record still names the 2026-11-23 closure review",
          "the original claim record still carries its unedited 'claimed' wording"]),
    ]
    failed = False
    for name, decision_text, claim_text, expected in cases:
        findings = t16_findings(decision_text, claim_text)
        if sorted(findings) != sorted(expected):
            print(f"FAIL T16 self-test: {name} (got {findings})", file=sys.stderr)
            failed = True
        else:
            print(f"T16 self-test: ok — {name}")
    if check_t16() != 0:
        print("FAIL T16 self-test: the on-disk record check fails", file=sys.stderr)
        failed = True
    else:
        print("T16 self-test: ok — the on-disk record passes")
    print("T16 self-test: all cases passed" if not failed else "T16 self-test: failed")
    return 0 if not failed else 1


def review_self_test() -> int:
    """`review_checks` over fixture rows: it lists what they show and refuses what they do not."""
    contract = {"id": "c1", "kind": "delivery_contract", "status": "live", "version": 2,
                "approved_at": "2026-12-01T00:00:00Z", "approval_id": "g1",
                "requested_by": "u1", "approved_by": "u2"}
    delegation = {"id": "d1", "published_at": "2026-12-01T00:00:00Z"}
    types = {key: {"id": f"type-{key}"} for key in REQUIRED_TYPES}
    artefacts = [{"id": f"a-{key}", "artifact_type_id": f"type-{key}", "status": "approved", "version": 1}
                 for key in REQUIRED_TYPES]
    full = 3 + len(REQUIRED_TYPES)
    cases = [
        ("every fact holds", contract, delegation, artefacts, full),
        ("an unknown requester is not claimed as distinct",
         {**contract, "requested_by": None}, delegation, artefacts, full - 1),
        ("a self-approved contract refuses",
         {**contract, "approved_by": "u1"}, delegation, artefacts, None),
        ("a draft contract refuses", {**contract, "status": "draft"}, delegation, artefacts, None),
        ("an unpublished delegation refuses", contract, {"id": "d1"}, artefacts, None),
        ("a missing artefact refuses", contract, delegation, artefacts[1:], None),
    ]
    failed = False
    for name, row, authority, rows, expected in cases:
        try:
            got = len(review_checks(row, authority, types, rows))
        except RuntimeError:
            got = None
        print(f"review self-test: {'ok' if got == expected else 'FAIL'} — {name}")
        failed = failed or got != expected
    refusals = [
        ("the contract's one level is already recorded", "409", "the compliance review conflicts: "
         "this delivery contract already records its one level", True),
        ("the requester reviewed", "409", "a compliance review is recorded by an actor other than "
         "the contract's requester", False),
        ("the review lists no checks", "422", "a compliance review with no findings must list what "
         "was checked with its evidence", False),
    ]
    for name, code, detail, expected in refusals:
        got = review_already_recorded(f"architecture.reviews_record refused ({code}): {detail}")
        print(f"review self-test: {'ok' if got == expected else 'FAIL'} — refusal: {name}")
        failed = failed or got != expected
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser()
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true")
    group.add_argument("--apply", action="store_true")
    group.add_argument("--self-test", action="store_true",
                       help="run the T16 record and review checks against fixtures; no live read or write")
    parser.add_argument("--project", default="T19",
                        help="the profile key (T19, T19F, T20, T16); default T19 keeps the old invocation")
    parser.add_argument("--plan", help="the plan directory the content is authored from")
    parser.add_argument("--project-id", help="override the resolved live project id")
    parser.add_argument("--programme-id", help="override the resolved live programme id")
    args = parser.parse_args()
    if args.self_test:
        return t16_self_test() or review_self_test()
    if args.project == "T16":
        if args.apply:
            print("T16's record is the accepted ADR 0030 §2; it is custody-only — no live write "
                  "is performed")
        return check_t16()
    try:
        select_profile(args.project, project_id=args.project_id,
                       programme_id=args.programme_id, plan=args.plan)
        return check() if args.check else apply()
    except (RuntimeError, RecorderError) as error:
        print(f"FAILED: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
