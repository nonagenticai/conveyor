# M4 — Architecture design

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (solution-architect role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15 (the Board approves the contract; this record is delivery-level design)
- **Related project:** M4 — marketing capability · merqi programme row · brief `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`
- **Rationale:** define the to-be architecture for the marketing capability: its boundary against M2's contract, the aggregate/table/action reuse, the decisions, the acceptance and the artefact set.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — blocked by M2's live architecture contract.
- **ADM phase / plateau:** A / PSA for the artefact.
- **Entries:** context and boundary; aggregates, tables and actions; decisions; acceptance; architecture artefacts; rollout; links.
- **Derivation / realization / reuse / dependency:** derived from the M4 brief and decisions D4/D5/D7/D9; realized by the M4 delivery units to open after tranche 14; reuse sources cited below; depends on M2, M5A, M5B, M5C, M3 and conditionally M6.
- **Links:** `00-project-brief.md`; `01-inception-analysis.md`; `docs/plans/merqi/M0/governance.md`.

## Context and boundary

M4 owns the marketing capability: the marketing procedures and their action family, the
campaign/sequence state as an MSP programme, target discovery and enrichment, lead scoring and the
handover to M3, the metering of paid analysis and generation, and the destination read rows. It
consumes M2's contract for the typed card, custom-field and link model (contact and company cards),
and M5A's production actions for content.

M4 does not own the sales pipeline after handover (M3), any external CRM system of record (D4), the
production actions themselves (M5A), campaign-performance analysis (M5B), website review and redesign
(M5C), a second scheduler, queue or document store, external publishing of content in v1 (D7), or
new walk rooms (D5). The operator app's existing Portfolio & plan routes and the walk's existing
portfolio route are the destinations.

## Aggregates, tables and actions

**Tables reused (existing).** `migrations/0002_domain.sql:card`, `card_type`, `run`, `approval`,
`approval_decision`; `migrations/0004_board.sql:custom_field`, `custom_field_value`;
`migrations/0044_plan_spine.sql:wbs_node`; `migrations/0015_s11_procedure.sql:procedure`,
`run_step`; `migrations/0001_platform.sql:schedule`; `migrations/0013_documents.sql:document`;
the inference usage ledger behind `crates/actions/src/inference/usage.rs:inference_usage.report`;
the channel rows behind `crates/actions/src/control/channels.rs`.

**No new table is claimed by this design.** If the typed contact/company card and its link, or D9's
per-programme campaign budget, require persistence, that is M2's contract decision (D5 records that
no contact or company entity exists today). M4 consumes the M2 shape; it does not add a CRM table,
a campaign table, a second scheduler/queue, a second document store or a second budget store.
Whether M2 adds a table is to be measured in the first unit.

**Invariants.**

I1 a campaign is an MSP programme with projects, WBS nodes and cards; no campaign table.
I2 a target, company, contact or lead is a typed card; no shadow entity.
I3 a sequence step is a recorded action with its outcome; a refusal or suppression is recorded.
I4 content is produced by M5A; M4 does not reimplement a production action.
I5 paid analysis or generation is decided before spend, and usage is recorded (D9).
I6 content output is a conveyor document; external publishing is out of v1 (D7).
I7 the existing destinations carry the work; no new walk room.
I8 no runtime dependency on a legacy application (D4).

**Actions reused (existing).** `programmes.create|get|update|list`; `pm.charter|plan`;
`wbs.*`; `cards.create|get|list|update|move`; `custom_fields.*`; `procedures.*`;
`schedules.list|upsert`; `runs.*` / `process_runs.start`; `webscraper.scrape_url|scrape_bulk`;
`analyse.*`; `inference.chat`; `channels.bind|test|policy_get`; `documents.*`; `approvals.*`;
`metrics.programme|usage`; `inference_usage.report`; the licence/budget checks inside
`crates/actions/src/invoke.rs`. M5A's `produce.*` and `decks.*` actions are consumed where they are
live; action registration is not function.

**Actions proposed (to create at the first unit).** A `marketing.*` family for the marketing
transitions (discovery procedure, campaign setup, sequence step, qualification and handover). The
exact verbs and their inputs are fixed in the first unit against M2's contract; this record does not
invent a broader family. A handover action writes M3's accepted-lead card; the shared contract is
owned jointly with M3.

## Decisions

D1 **A campaign is an MSP programme.** Alternative: a campaign aggregate or table. Consequence:
projects, WBS nodes, work packages, cards, runs and approvals are the record; no campaign table.

D2 **Target discovery and enrichment compose the existing discovery, analysis and inference
actions.** Alternative: a new crawler or a marketing-only data store. Consequence: `webscraper.*`,
`analyse.*` and `inference.chat` are reused; their typed absence is recorded, not substituted.

D3 **A sequence runs on procedures, runs and the existing schedule.** Alternative: a second
scheduler or queue. Consequence: one execution model; a missing scheduling capability is measured
in the first unit, not filled by a second scheduler.

D4 **Content is M5A's.** Alternative: M4 builds content generation. Consequence: M4 invokes the
production actions and records the document; D7's output is a document, not an external publish.

D5 **Engagement steps are recorded actions; external publishing is out of v1 (D7).** A channel-bound
step reuses `channels.*` where a tenant has bound one; its outcome, refusal or suppression is
recorded. No external publish path is claimed, and a future channel decision is the owner's.

D6 **The handover is one typed card with score, evidence and source.** Alternative: a marketing-only
lead record. Consequence: M3's sales procedure starts from the same card; the contract is one card
shape, no copy.

D7 **Autonomous generation with audit and a per-programme budget (D9).** Alternative: per-asset
approval. Consequence: every generation is a run action with its cost; within budget the sequence
proceeds; crossing the budget is refused or routed to a person's approval, server-side.

D8 **Measurement uses existing run, usage and metric facts; campaign performance is M5B's
definition.** Alternative: M4 invents a marketing metric. Consequence: M4 reports measured usage,
run and card facts; the performance analysis is M5B's.

D9 **No growth-platform runtime dependency (D4).** Alternative: bind the growth application. The
legacy applications are read-only inputs; the capability is native.

## Acceptance

Gate, from the M4 brief. Acceptance matches the source brief; each scenario carries its `@verify`
id.

```gherkin
Feature: pull-based marketing runs on conveyor's governed primitives

  @verify=M4.1
  Scenario: a target is discovered, enriched and recorded as typed cards
    Given a target profile
    When the discovery procedure runs
    Then the company and contact cards are recorded with their typed fields and sources
    And the run and its evidence are visible in both clients

  @verify=M4.2
  Scenario: a campaign engages through governed runs
    Given a campaign and its target set
    When the sequence runs
    Then each engagement step is a recorded action with its outcome
    And a refusal or suppression is recorded, not silently skipped

  @verify=M4.3
  Scenario: a qualified lead is handed to sales with evidence
    Given a lead that meets the qualification rule
    When the handover runs
    Then the lead card carries the score, the evidence and the source
    And the sales procedure can start from it

  @verify=M4.4
  Scenario: the marketing work is reachable on the existing destinations
    Given M2's client-surface reuse map
    When the capability is delivered
    Then the operator app renders it on the existing Portfolio & plan routes
    And no new walk room is required
```

Verify: `docs/plans/merqi/M4/architecture-design.md` (to create) — M4.1
Verify: `docs/plans/merqi/M4/acceptance/campaign-run.md` (to create) — M4.2
Verify: `docs/plans/merqi/M4/acceptance/handover.md` (to create) — M4.3
Verify: `docs/plans/merqi/M4/acceptance/destinations.md` (to create) — M4.4

## Architecture artefacts

**PSA set at inception.** Principles applied from the programme blueprint: no second store, no
external platform, server-side gates, evidence per claim, documents-only content in v1. Requirements,
stakeholders, driver/goal/objective map and solution concept follow.

Common metadata for PSA-1 to PSA-5: owner the M4 delivery lead; reviewer this review, recorded on
the M4 inception PR; review date 2027-01-15; version 1; project M4; published document this
document; links per artefact; stakeholders default to PSA-1's rows.

**PSA-1 · Stakeholder map** — `matrix`, phase A, plateau `psa`; purpose who decides or is consulted
at each marketing gate. R responsible, A approves, C consulted, I informed, X must not act.

| Stakeholder \ concern | Campaign record | Discovery/enrichment | Engagement step | Budget/audit | Handover | Destinations |
|---|---|---|---|---|---|---|
| Marketing principal | R | R | R | C | R | C |
| Target/contact card owner | C | C | C | I | C | I |
| M5A content action | I | I | R content | C cost | I | I |
| M5B performance analysis | C | I | I | C | I | I |
| M3 sales receiver | I | I | I | I | A contract | I |
| M2 architecture Board | A contract | I | I | I | I | A reuse map |
| Programme SRO | I | I | I | A budget crossing | I | I |
| Data protection role | I | A lawful basis | A suppression | I | I | I |

**PSA-2 · Requirements catalog** — `catalog`, phase A, plateau `psa`, purpose the requirements the
actions satisfy; links: derives from the M4 brief, D4/D5/D7/D9, realized by the `marketing.*` family.

| Id | Requirement | Type | Source |
|---|---|---|---|
| R1 | a campaign is an MSP programme with cards and runs | constraint | M4 brief; D5 |
| R2 | discovery and enrichment record typed cards and sources | condition | M4.1 |
| R3 | an engagement step is a recorded action with its outcome | condition | M4.2 |
| R4 | a refusal or suppression is recorded | constraint | M4.2 |
| R5 | a qualified lead is one typed card with score, evidence and source | condition | M4.3; D5 |
| R6 | the sales procedure can start from the handover card | condition | M4.3 |
| R7 | existing Portfolio & plan routes carry the work | constraint | M4.4; D5 |
| R8 | content is M5A's and its output is a document | constraint | D7; M5A |
| R9 | paid generation is decided before spend and metered | condition | D9 |
| R10 | no external system of record or growth runtime | constraint | D4 |

**PSA-3 · Driver/goal/objective map** — `matrix`, axes driver/goal/objective, phase A, plateau
`psa`; purpose the change case.

| Driver | Goal | Objective |
|---|---|---|
| DRV-1 marketing runs outside the governed record | GOAL-1 the campaign is a programme with cards and runs | OBJ-1 M4.1 and M4.2 pass on typed cards and recorded actions |
| DRV-2 lead handover loses its evidence | GOAL-2 the handover is one evidenced card | OBJ-2 M4.3 passes with score, evidence and source on the card |
| DRV-3 content or outreach has no audit or spend control | GOAL-3 every paid step is metered and bounded | OBJ-3 D9's budget rule is exercised before spend |
| DRV-4 marketing needs a new room | GOAL-4 the existing destinations carry it | OBJ-4 M4.4 passes with no new walk room |

**PSA-4 · Solution concept** — `diagram`, phase A, plateau `psa`, building block the marketing
delivery chain, viewpoint the campaign owner: where a target stops and what is recorded. target
profile → discovery/enrichment (`webscraper.*`, `analyse.*`, `inference.chat`) → typed company/contact
cards → campaign programme (projects, WBS, cards) → sequence run on procedures/runs/schedule →
engagement action with outcome/refusal → qualification → handover card to M3. M5A produces content
documents under D9's gate; M5B defines performance analysis.

**PSA-5 · Reuse and destination map** — `catalog`, phase A, plateau `psa`, purpose what M4 consumes
and where it appears; links: realizes R7–R10, reuses M2's client-surface map.

| Surface | Reused | M4 plan |
|---|---|---|
| Campaign record | `programmes.*`, `pm.charter|plan`, `wbs.*`, `cards.*` | campaign programme and template |
| Target/lead record | `card`, `card_type`, `custom_field`, M2's typed link | company/contact/lead cards (M2 shape) |
| Discovery | `webscraper.scrape_url|scrape_bulk` | discovery and enrichment procedure |
| Analysis | `analyse.*`, `inference.chat` | qualification evidence |
| Execution | `procedures.*`, `runs.*`, `schedules.*` | sequence and refusal record |
| Content | M5A `produce.*`, `decks.*`; `documents.*` | content document, not an external publish |
| Spend | `invoke.rs` licence/budget checks; usage ledger | D9 gate before spend; usage row |
| Channels | `channels.bind|test|policy_get` | bound channel step recorded; no external publish claimed |
| Measurement | `metrics.programme|usage`, `inference_usage.report` | measured facts; M5B defines performance |
| Destinations | `/portfolio`, `/plan`, `/boards`, `/card/:card_id`; walk portfolio route | read rows only; no new room |

HLD and SD follow the first M2-approved contract.

## Migration and rollout

**No migration is proposed by this record and no new table is claimed.** The first unit measures
M2's contract first. If M2's typed link/contact/company design, or D9's per-programme budget,
requires a migration, that migration belongs to M2 (or M5A for the enforcement); M4 consumes the
resulting shape.

Order (plan): M2's live contract → the `marketing.*` module → the campaign-programme template and
procedure seed (route fixed by M2) → discovery/enrichment on a proving target → a sequence run with a
recorded refusal → the qualification and handover card → M5A content through the D9 gate → the
destination read rows. Feature rollback is a procedure retirement; there is no M4 schema to roll
back.

## Links

- Project brief: `00-project-brief.md`.
- Inception analysis: `01-inception-analysis.md`.
- Brief: `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`.
- Decisions: `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`,
  `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`,
  `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`,
  `docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`.
- Governance: `docs/plans/merqi/M0/governance.md`.
