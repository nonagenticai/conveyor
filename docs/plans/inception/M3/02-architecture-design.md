# M3 — Architecture design

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (solution-architect role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15 (the Board approves the contract; this record is delivery-level design)
- **Related project:** M3 — sales capability · merqi programme row · brief `docs/plans/merqi/M0/briefs/M3-sales-capability.md`
- **Rationale:** define the to-be architecture for the sales capability: its boundary against M2's contract, the aggregate/table/action reuse, the decisions, the acceptance and the artefact set.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — blocked by M2's live architecture contract.
- **ADM phase / plateau:** A / PSA for the artefact.
- **Entries:** context and boundary; aggregates, tables and actions; decisions; acceptance; architecture artefacts; rollout; links.
- **Derivation / realization / reuse / dependency:** derived from the M3 brief and decisions D4/D5; realized by the M3 delivery units to open after tranche 14; reuse sources cited below; depends on M2, M5A and conditionally M6.
- **Links:** `00-project-brief.md`; `01-inception-analysis.md`; `docs/plans/merqi/M0/governance.md`.

## Context and boundary

M3 owns the sales capability: the sales domain procedures and their action family, the sales card
type's typed values, the accepted-lead receiver, the proposal/contract document flow and its
approvals, the metering of paid steps, and the destination read rows. It consumes M2's contract for
the typed card, custom-field and link model, including any contact/company card design.

M3 does not own the card, board, procedure, run, approval, document, licence or usage primitives
themselves, the production actions (M5A), the marketing acquisition path (M4), any external CRM
system of record (D4), or new walk rooms (D5). The operator app's existing Portfolio & plan routes
and the walk's existing portfolio route are the destinations.

## Aggregates, tables and actions

**Tables reused (existing).** `migrations/0002_domain.sql:card`, `card_type`, `trace_link`, `run`,
`approval`, `approval_decision`; `migrations/0004_board.sql:custom_field`,
`custom_field_value`, `card_label`; `migrations/0053_card_ledger.sql:card_ledger`;
`migrations/0015_s11_procedure.sql:procedure`, `procedure_step`, `run_step`;
`migrations/0013_documents.sql:document`; `migrations/0050_approval_policies.sql:approval_policy`;
the inference usage ledger behind `crates/actions/src/inference/usage.rs:inference_usage.report`.

**No new table is claimed by this design.** If the typed contact/company card and its link require
persistence, that is M2's contract decision (D5: no contact or company entity exists today). M3
consumes the M2 shape; it does not add a CRM table, a second board store, a second approval store or
a second document store. Whether M2 adds a table is to be measured in the first unit.

**Invariants.**

I1 one lead is one typed card; no shadow pipeline record.
I2 a proposal or contract is a conveyor document with a version, never an attachment elsewhere.
I3 the approval is a server-side `approvals.*` decision; a client never decides the gate.
I4 the licence/budget decision precedes the spend; usage is recorded against the tenant.
I5 the pipeline is a project board; no second board model.
I6 the sales work reaches the existing destinations; no new walk room.
I7 no import from, or runtime dependency on, a legacy application (D4).

**Actions reused (existing).** `cards.create|get|list|update|move`; `custom_fields.*`;
`card_types.list`; `procedures.create|get|list|update|publish|retire`; `approvals.request|decide|
list`; `documents.create|compose|get|list|download|update`; `process_runs.start`; `pm.charter|plan`;
`inference_usage.report`; the licence and budget checks inside `crates/actions/src/invoke.rs`.

**Actions proposed (to create at the first unit).** A `sales.*` family for the sales transitions
(lead acceptance, pipeline start/advance, proposal/contract generation and submission). The exact
verbs and their inputs are fixed in the first unit against M2's contract; this record does not
invent a broader family.

## Decisions

D1 **Sales is a card type, a board and procedures on the existing stack.** Alternative: a dedicated
sales aggregate or application. Consequence: no second work-item, procedure or document store; D5's
typed card is the record.

D2 **A lead is a typed card linked to contact and company cards.** Alternative: a flat card with
text fields. Consequence: the typed link/contact/company shape is M2's contract; M3 consumes it and
does not build a CRM entity. The persistence gap is measured in the first unit.

D3 **The pipeline is a project board under the existing programme/project destinations.**
Alternative: a new walk room or a sales-only route. Consequence: `/portfolio`,
`/portfolio/:programme_id`, `/programme`, `/plan`, `/boards`, `/board/:board_id` and
`/card/:card_id` carry the work; no new destination family.

D4 **The proposal/contract approval is an `approvals.*` decision.** Alternative: a card state or a
client-side rule. Consequence: separation of duties is a server check; the builder does not certify
its own gate.

D5 **Paid generation is refused before spend by the licence/budget gate and metered after.** The
existing per-run/binding budget (`ensure_binding_budget`) and the usage ledger are reused. The
per-programme budget D9 requires for campaigns is M2/M5A's design, not claimed here; a sales paid
step uses the budget primitive that exists at the first unit.

D6 **No CRM import and no external system of record.** Alternative: migrate or connect a legacy
system. Consequence: D4 is read as a constraint; the pipeline starts at an accepted lead and the
legacy applications remain input-only.

D7 **The sales procedure set is data, not code paths.** Alternative: hard-coded sales transitions.
Consequence: the demo, pricing, proposal, contract and onboarding steps are procedure rows and runs,
so they are auditable and changeable without a new deployment.

## Acceptance

Gate, from the M3 brief. Acceptance matches the source brief; each scenario carries its `@verify`
id.

```gherkin
Feature: a lead can be sold through conveyor without leaving the record

  @verify=M3.1
  Scenario: a qualified lead becomes a governed typed sales card
    Given an accepted lead from the marketing handover
    When the sales procedure starts
    Then the card carries the typed fields, the linked contact/company cards and the owner
    And the run is visible in the manifest and both clients

  @verify=M3.2
  Scenario: proposal and contract steps produce documents behind approvals
    Given a card at the proposal step
    When the proposal is generated and sent for approval
    Then the document is stored and versioned in conveyor
    And the approval is the gate, never a client rule

  @verify=M3.3
  Scenario: paid generation is gated and metered
    Given a step that generates a paid asset
    When the step runs
    Then the licence gate allows or refuses before the spend
    And the usage is recorded against the tenant

  @verify=M3.4
  Scenario: the sales work is reachable on the existing destinations
    Given M2's client-surface reuse map
    When the capability is delivered
    Then the operator app renders it on the existing Portfolio & plan routes
    And no new walk room is required
```

Verify: `docs/plans/merqi/M3/architecture-design.md` (to create) — M3.1
Verify: `docs/plans/merqi/M3/acceptance/proposal-contract.md` (to create) — M3.2
Verify: `docs/plans/merqi/M3/acceptance/paid-gate.md` (to create) — M3.3
Verify: `docs/plans/merqi/M3/acceptance/destinations.md` (to create) — M3.4

## Architecture artefacts

**PSA set at inception.** Principles applied from the programme blueprint: no second store, no
external system of record, server-side gates, evidence per claim. Requirements, stakeholders,
driver/goal/objective map and solution concept follow.

Common metadata for PSA-1 to PSA-5: owner the M3 delivery lead; reviewer this review, recorded on
the M3 inception PR; review date 2027-01-15; version 1; project M3; published document this
document; links per artefact; stakeholders default to PSA-1's rows.

**PSA-1 · Stakeholder map** — `matrix`, phase A, plateau `psa`; purpose who decides or is consulted
at each sales gate. R responsible, A approves, C consulted, I informed, X must not act.

| Stakeholder \ concern | Pipeline record | Proposal/contract gate | Paid spend | Destinations | CRM boundary |
|---|---|---|---|---|---|
| Sales principal | R | R | R | C | X |
| Contact/company card owner | C | I | I | I | X |
| Approval decider | I | A | I | I | I |
| M2 architecture Board | A contract | I | I | A reuse map | A scope |
| M5A licence/budget gate | I | I | A allow/refuse | I | I |
| Programme SRO | I | I | I | I | A gate change |
| Platform operations | I | I | C | I | I |

**PSA-2 · Requirements catalog** — `catalog`, phase A, plateau `psa`, purpose the requirements the
actions satisfy; links: derives from the M3 brief and D4/D5, realized by the `sales.*` family.

| Id | Requirement | Type | Source |
|---|---|---|---|
| R1 | a lead is a typed card with contact/company links | constraint | D5; M3.1 |
| R2 | the sales step is a governed run | condition | M3.1 |
| R3 | proposal and contract are versioned documents | condition | M3.2 |
| R4 | approval is a server-side gate | constraint | M3.2 |
| R5 | paid generation is refused before spend | condition | M3.3; D9 |
| R6 | usage is recorded against the tenant | condition | M3.3 |
| R7 | existing Portfolio & plan routes carry the work | constraint | M3.4; D5 |
| R8 | no CRM system of record or import | constraint | D4 |

**PSA-3 · Driver/goal/objective map** — `matrix`, axes driver/goal/objective, phase A, plateau
`psa`; purpose the change case.

| Driver | Goal | Objective |
|---|---|---|
| DRV-1 sales runs outside the governed record | GOAL-1 the pipeline is conveyor's card and procedure record | OBJ-1 M3.1 passes on a typed lead card and a visible run |
| DRV-2 a proposal or contract can bypass approval | GOAL-2 every commercial document is gated | OBJ-2 M3.2 passes only through the approval action |
| DRV-3 paid assets are generated without a decision | GOAL-3 spend is decided before it happens | OBJ-3 M3.3 refuses or allows before spend and records usage |
| DRV-4 sales work needs a new room | GOAL-4 the existing destinations carry it | OBJ-4 M3.4 passes with no new walk room |

**PSA-4 · Solution concept** — `diagram`, phase A, plateau `psa`, building block the sales delivery
chain, viewpoint the approval decider: where the lead stops and what is decided. accepted lead →
typed card + linked contact/company cards → sales procedure run → generated document → `approvals.*`
→ contract/onboarding → usage and audit. Paid assets pass the licence/budget gate before the call.

**PSA-5 · Reuse and destination map** — `catalog`, phase A, plateau `psa`, purpose what M3 consumes
and where it appears; links: realizes R7 and R8, reuses M2's client-surface map.

| Surface | Reused | M3 plan |
|---|---|---|
| Work item and lifecycle | `card`, `card_type`, `custom_field`, `card_ledger` | sales card type and typed values |
| Link model | `trace_link`; M2's typed link design | linked contact/company cards (M2 shape) |
| Procedure and run | `procedure`, `run_step`, `run` | sales procedure set |
| Gate | `approval`, `approval_decision`, `approvals.*` | proposal/contract approval |
| Document | `document`, `documents.*` | pricing, proposal, contract, onboarding |
| Spend | `invoke.rs` licence/budget checks; usage ledger | refusal before spend; usage row |
| Destinations | `/portfolio`, `/plan`, `/boards`, `/card/:card_id`; walk portfolio route | read rows only; no new room |

HLD and SD follow the first M2-approved contract.

## Migration and rollout

**No migration is proposed by this record and no new table is claimed.** The first unit measures
M2's contract first. If M2's typed link/contact/company design requires a migration, that migration
belongs to M2; M3 consumes the resulting shape.

Order (plan): M2's live contract → the `sales.*` module → the sales card type and procedure seed
(route fixed by M2) → a proving lead through the pipeline → the proposal/contract gate → a paid step
through the licence/budget gate → the destination read rows. Feature rollback is a procedure
retirement; there is no M3 schema to roll back.

## Links

- Project brief: `00-project-brief.md`.
- Inception analysis: `01-inception-analysis.md`.
- Brief: `docs/plans/merqi/M0/briefs/M3-sales-capability.md`.
- Decisions: `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`,
  `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`.
- Governance: `docs/plans/merqi/M0/governance.md`.
