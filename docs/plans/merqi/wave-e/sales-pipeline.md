---
document: merqi/wave-e/sales-pipeline
version: 1
status: draft
project: M3
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E.2 — Sales pipeline (M3, local definition)

## Ruling 26 status

Deferred by ruling 26; the owner lifted ruling 26 on 2026-12-22 for **local Wave E definitions
only**. This is local build-out only: **no live writes**, no live state claimed; status
`live-pending`. M3 remains a seed row marked deferred; its closure is deferred to tranche 15.

## What exists at HEAD

- Sales and campaign surfaces from #2719: `sales.advance` and `sales.approve` (2 actions;
  `crates/actions/src/sales.rs`; AS-33). `sales.advance` moves a lead card along a published sales
  procedure (default `crm_lead.READY`), records the procedure step and its evidence and fails
  closed naming the missing procedure when none is published; `sales.approve` opens the approval
  that closes a sale and refuses the bound job that carried the card.
- Campaign and lead intake: `campaign.create`, `campaign.get`, `campaign.list` (3 actions;
  `crates/actions/src/campaign.rs`) and 7 `lead.*` actions (`lead.capture`, `lead.intake`,
  `lead.qualify`, `lead.qualification_get`, `lead.handover`, `lead.handover_get`,
  `lead.handover_list`; `crates/actions/src/lead.rs`, `crates/actions/src/lead_handover.rs`).
- Tables: `campaign`, `lead`, `sales_transition` (`migrations/0208_campaign_lead_sales.sql`);
  `lead_qualification`, `lead_handover` (`migrations/0212_lead_qualification_handover.sql`);
  `lead_capture` (`migrations/0192_lead_capture.sql`). All carry `tenant_id` with ENABLE + FORCE
  row-level security (`tenant_isolation`).
- Document and approval primitives the pipeline steps reuse: `documents.compose`,
  `documents.create`, `documents.request_publish`, `documents.publish`, `documents.get`,
  `documents.list` (17 `documents.*` actions; `docs/design/data/actions.json`,
  `crates/actions/src/documents/actions.rs`) and `approvals.request`, `approvals.decide`,
  `approvals.list`, `approvals.escalate` (4 actions).
- The M3 brief and its acceptance: `docs/plans/merqi/M0/briefs/M3-sales-capability.md` carries
  M3.1–M3.4; the local verify documents exist under `docs/plans/merqi/M3/` (prepared,
  live-pending); the M2 architecture design exists at
  `docs/plans/merqi/M2/architecture-design.md` (00-INDEX records M2 paused by ADR 0037).

## What is absent or designed

- Absent at HEAD: no `opportunity.*`, `deal.*`, `pipeline.*`, `contact.*` or `company.*` action
  namespace (0 names in `docs/design/data/actions.json`); no typed contact/company card-to-card
  link (gap G5 in `docs/plans/merqi/M0/owner-vision-coverage.md`). Present at HEAD as seed data: the
  `crm_lead`, `crm_contact` and `crm_company` card types (`seed/catalogue.json:2072-2094`) and
  the `crm_lead` procedure (`seed/processes/types/crm_lead.yaml`, READY/DOING/QA/DONE); the M3
  local verify documents live under `docs/plans/merqi/M3/` (prepared, live-pending). No live
  pipeline and no `sales_crm` V1 unit (ruling 26; lifted 2026-12-22 for local build-out).
- Designed locally from the M3 brief: a qualified lead from the marketing handover becomes a
  governed typed sales card (`crm_lead`), the demo, pricing, proposal, contract and onboarding
  steps are governed procedures with documents and approvals, and every step is the same auditable
  record the rest of the programme uses. The pipeline is a project board; the work rides the
  existing Portfolio & plan destinations (D5), with no new walk room and no external CRM (D4).
- Seams not yet built: typed contact/company card links, a live published M3 procedure set
  (the `crm_lead` seed procedure is types data only), and the proposal/pricing/contract documents
  (defined in [`proposals-pricing-contracts.md`](proposals-pricing-contracts.md)).

## Local definition

- **Owner:** M3 (`merqi`, tranche 15; deferred by ruling 26). **Activation:** owner approval.
- **In scope locally:** the sales-domain actions and procedures, their tables and RLS, the
  documents and templates, the approval gates, the metering of paid steps, and destinations in
  the operator app on existing Portfolio & plan routes.
- **Out of scope:** marketing acquisition (M4); any external CRM system of record (D4); the
  production actions themselves (M5A); a second board, approval store or document store; new walk
  rooms (D5); conversational SDR and proposals/pricing/contracts detail are their own Wave E
  definitions.
- **Sequence:** `lead.handover` record → typed `crm_lead` card → `sales.advance` along a published
  procedure (`crm_lead.READY` default) → `sales.approve` approval at the closing step →
  documents/approvals for proposal and contract steps.

## Acceptance criteria

```gherkin
Feature: a qualified lead can be sold through conveyor without leaving the record

  @verify=WVE.2.1
  Scenario: a qualified lead becomes a governed typed sales card
    Given an accepted lead from the marketing handover
    When the sales procedure starts with sales.advance along a published procedure
    Then the card carries the typed fields, the linked contact/company cards and the owner
    And the run is visible in the manifest and both clients
    And the advance fails closed naming the missing procedure when none is published

  @verify=WVE.2.2
  Scenario: proposal and contract steps produce documents behind approvals
    Given a card at the proposal step
    When the proposal is generated as a governed document and sent for approval
    Then the document is stored and versioned in conveyor
    And the approval is the gate, never a client rule

  @verify=WVE.2.3
  Scenario: paid generation is gated and metered
    Given a step that generates a paid asset
    When the step runs
    Then the licence gate allows or refuses before the spend
    And the usage is recorded against the tenant

  @verify=WVE.2.4
  Scenario: the sales work is reachable on the existing destinations
    Given M2's client-surface reuse map
    When the capability is delivered
    Then the operator app renders it on the existing Portfolio & plan routes
    And no new walk room is required
```

Verify: `bash scripts/ci/tests/merqi_wave_e_definitions.sh WVE.2`

## Dependencies and blockers

- **blocked-by M2:** a live architecture contract; the M2 design is at
  `docs/plans/merqi/M2/architecture-design.md` and M2 is paused by ADR 0037
  (`docs/plans/merqi/00-INDEX.md`).
- **acceptance-blocked-by M5A:** paid asset generation must be gated and metered.
- **related M6:** only if M1 confirms an autonomy-governance gap; **related M4:** the lead
  handover contract; **ruling 26** defers the M3 pipeline and needs **owner approval** to build.
- **Sales surface at HEAD:** `sales.advance` and `sales.approve` (#2719) are the existing steps
  this pipeline extends; the M3 procedure set itself is not built.
- **Live blockers:** **#3164** (C-U6 published-model bindings), **#3337** (tenant A package),
  the Wave D live run and owner approval.

## Live-pending

Status: `live-pending`. No `sales.advance` or `sales.approve` invocation, no M3 sales procedure
run and no M3 acceptance document has run live; no live writes were made and no live state
claimed. Blocked by ruling 26 / owner approval, #3164, #3337 and the M2 contract.

## Non-claims

- The M3 sales pipeline is **not shipped**; only the #2719 surface (`sales.advance`,
  `sales.approve`, `campaign.*`, `lead.*` and their tables) exists at HEAD.
- No typed contact/company card links, no live published M3 procedure set and no live sales step
  exist or are claimed (the `crm_lead`/`crm_contact`/`crm_company` seed types and the `crm_lead`
  seed procedure exist as seed data only).
- No proposal/pricing/contract action is claimed here (see
  [`proposals-pricing-contracts.md`](proposals-pricing-contracts.md)); no external CRM (D4).
