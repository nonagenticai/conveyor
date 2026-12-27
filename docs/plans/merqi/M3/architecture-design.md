---
document: merqi/M3/architecture-design
version: 1
status: draft
project: M3
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M3 acceptance — a qualified lead becomes a governed typed sales card (M3.1)

Status: **draft — prepared acceptance verify record** authored from existing repository evidence.
This document is the local verify target for M3.1 (`acceptance/programme/M3.toml`). Its presence
satisfies the M3.1 presence check only; it does **not** prove the sales capability shipped or is
live. Every live clause is marked live-pending. No owner, `approved_by`, SRO or Board approval
row is written by this record — the owner/SRO and the Architecture Board sign their own gates
(separation of duties).

## Scenario (M3.1)

From `docs/plans/merqi/M0/briefs/M3-sales-capability.md` (also `docs/plans/inception/M3/00-project-brief.md`):

> **M3.1 — a qualified lead becomes a governed typed sales card.** Given an accepted lead from
> the marketing handover, when the sales procedure starts, then the card carries the typed fields,
> the linked contact/company cards and the owner, and the run is visible in the manifest and both
> clients.

## Design grounded in the repository

- **The lead is one typed card on the existing board spine, not a new CRM record (D5).**
  `migrations/0208_campaign_lead_sales.sql` adds `campaign`, `lead` and `sales_transition` with
  tenant-isolation RLS; `lead` carries `campaign_id`, `card_id`, `name`, `email`, `source`,
  `accountable_seat`, `consent_to_contact` and `qualification`, one lead per card. D5
  (`docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`) and the M3 inception
  design (`docs/plans/inception/M3/02-architecture-design.md`) fix the shape: a typed card, a
  project board whose lanes are the pipeline stages, and no second work-item store.
- **The CRM card types and pipeline type are seeded.** `seed/catalogue.json` declares the card
  types `crm_company`, `crm_contact` and `crm_lead` and the `crm` project type ("A prospect
  pipeline: lead, contact and company cards") with the five lane kinds. Card types remain
  seed/import only (`card_types.list` is the only card-type action, per
  `docs/plans/merqi/M0/autonomy-governance-coverage.md`).
- **The accepted-lead receiver and typed intake exist.** `crates/actions/src/lead.rs` registers
  `lead.capture`; `crates/actions/src/campaign.rs` registers `campaign.create`, `campaign.get`,
  `campaign.list` and `lead.intake`, writing a typed `crm_lead` card with ensured custom fields,
  consent and an accountable seat (`crates/store/src/campaign.rs`). Qualification and handover
  live in `crates/actions/src/lead_handover.rs` (`lead.qualify`, `lead.qualification_get`,
  `lead.handover`, `lead.handover_get`, `lead.handover_list`) over
  `migrations/0212_lead_qualification_handover.sql`; the capture record is
  `migrations/0192_lead_capture.sql`. This is the handover M3.1 starts from (M4's boundary is
  manual handover only — `docs/plans/merqi/M4/acceptance/handover.md`).
- **The typed fields, links and owner are existing primitives.** Typed fields are the board's
  custom fields (`crates/actions/src/board/custom_fields.rs`; the CRM machine write path in
  `crates/actions/tests/crm_write_path.rs` shows the capture fields `source`, `email`,
  `company_name`). Links are typed card-to-card relations, not only generic trace edges:
  `migrations/0247_sales_pipeline.sql` builds `contact_company_link` (a `crm_contact` card
  works at a `crm_company` card) with `contact.link_company` / `contact.links`, and the local
  WP-M6 build-out adds `migrations/0256_crm_typed_links.sql` (`lead_link`: a `crm_lead` card
  linked to a `contact` or `company` record) with `contact.link_lead` / `contact.lead_links`;
  `opportunity.create` validates every supplied `company_id` / `contact_id` as a same-tenant
  record linked to the lead card (`409 lead_link_missing`) and the contact/company pair
  (`409 contact_company_link_missing`). Generic trace edges (`trace_links.create` /
  `trace_links.list` in `crates/actions/src/governance/trace.rs`, kind `traces`) remain for
  unrelated governance edges. The owner is the lead's `accountable_seat`
  (`migrations/0208_campaign_lead_sales.sql`).
- **The sales procedure is a published process over the existing engine.** `seed/processes/types/crm_lead.yaml`
  defines `crm_lead.READY` (two computed `cards.comment` evidence steps, a `human_approval` gate,
  then `cards.move` to the active lane) plus minimal `DOING`, `QA` and `DONE` stages.
  `crates/actions/src/sales.rs` registers `sales.advance` (advances a qualified `crm_lead` card
  along the published procedure, records the step, lane, state and evidence in
  `sales_transition`, fails closed `409 sales_procedure_missing` when none is published) and
  `sales.approve` (opens the `sales.approve` approval gate on the card; the job bound to the card
  cannot approve its own sale — `409 sales_self_approval`). `crates/store/src/sales.rs` is the
  transition store.
- **What the repository tests state.** `crates/actions/tests/m3.rs` carries the `M3-LEAD-CARD`
  (create `crm_lead` linked to `crm_contact`/`crm_company`, list, move), `M3-LEAD-TENANT`,
  `M3-UNKNOWN-LINK`, `M3-SALES-PROCEDURE` and `M3-SALES-GATE` tests; two advisory tests in the
  same file explicitly state their earlier `@verify` tags were removed until the surfaces exist.
  `crates/actions/tests/sales_lead_order.rs` covers `PBI-33.1`–`PBI-33.4` (qualified advance to
  the order step with evidence, unqualified refusal, self-approval refusal, missing-procedure
  fail-closed); `crates/actions/tests/campaign_lead.rs` covers intake refusals.
- **Designed vs built, stated plainly.** Built in the repository: the card types, `lead` /
  `sales_transition` schema, `lead.capture`, `lead.intake`, qualification/handover, the
  `crm_lead` procedure rows, `sales.advance` and `sales.approve`, the tests above, and the
  typed CRM link relations — `contact_company_link` (migration 0247, `contact.link_company` /
  `contact.links`) and the local `lead_link` relation (migration 0256, `contact.link_lead` /
  `contact.lead_links`), the run ledger and `/runs/:id` (`apps/web/src/app.rs`), the walk runs
  destination (`apps/walk/src/destinations/runs.js`), and the local `/sales` screen
  (`apps/web/src/screens/sales.rs`) — see `docs/plans/merqi/M3/acceptance/destinations.md`.
  The local Playwright full suite was run in session 27: full suite pre-merge 640 passed / 2
  failed / 1 skipped (both failed portfolio specs hardened) and the merged-bundle targeted
  board+tools+portfolio run passed 60 / 0. Not measured here: a live tenant end-to-end run and
  deployed rendering of the sales run in both deployed clients (live-pending). The earlier statement that no typed contact/company link relation existed is
  corrected: the typed relation is built locally and registered in
  `docs/design/data/actions.json` (migrations 0247 and 0256), runtime/compile verdict from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.
- **Local WP-M1 build-out (owner ruling 2026-12-22).** Besides the documents-only design, the
  owner ruling of 2026-12-22 authorised a dedicated local sales proposals/pricing/contracts
  family: migration `migrations/0253_proposals_pricing_contracts.sql`, store
  `crates/store/src/proposals.rs`, actions `crates/actions/src/proposals.rs`, tests
  `crates/actions/tests/proposals_pricing_contracts.rs` and offline harness
  `scripts/ci/tests/merqi_wave_e_proposals.sh` (definition:
  `docs/plans/merqi/wave-e/proposals-pricing-contracts.md`). It is locally built source,
  wired into `docs/design/data/actions.json` (13 actions; 1419 actions / 221 families at HEAD)
  and the compiled registry by the integration pass, no live writes, every live clause
  `live-pending`, runtime/compile verdict from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.
- **Local WP-M6 build-out (C2 typed CRM links, owner ruling 2026-12-22).** `migrations/0256_crm_typed_links.sql`
  adds the tenant-scoped `lead_link` table (ENABLE + FORCE RLS with `tenant_isolation`;
  tenant-composite FKs to `contact (tenant_id, id)` / `company (tenant_id, id)`; one target CHECK;
  unique active slots per lead card and partial unique primary indexes).
  `crates/store/src/sales_pipeline.rs` gains `insert_lead_link_tx`,
  `get_lead_link_tx`, `get_lead_link_by_lead_contact_tx`, `get_lead_link_by_lead_company_tx`
  and `list_lead_links_tx`; `crates/actions/src/sales_pipeline.rs` declares
  `contact.link_lead` and `contact.lead_links` and extends `opportunity.create` so supplied
  `company_id` / `contact_id` must be linked to the lead card (`lead_link_missing`) as well as
  the contact/company pair (`contact_company_link_missing`). Tests are
  `crates/actions/tests/crm_typed_links.rs` (CRML.1–CRML.2) and the updated
  `crates/actions/tests/sales_pipeline.rs`; the offline harness is
  `scripts/ci/tests/merqi_crm_links_d3.sh`. This is locally built source wired into
  `docs/design/data/actions.json` (`contact.link_lead`, `contact.lead_links`), the compiled
  registry and `tests/all.rs` by the integration pass; no live writes, every live clause stays
  `live-pending`, runtime/compile verdict from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.
- **Local M3 read build-out (G1, 2026-12-24; live-pending).** `crates/actions/src/sales_pipeline.rs`
  declares the tenant-scoped list reads `pipeline.list`, `opportunity.list`, `deal.list`,
  `company.list` and `contact.list` over the 0247 tables and the 0256 `lead_link` /
  `contact_company_link` relations (`crates/store/src/sales_pipeline.rs` list queries;
  `crates/actions/tests/sales_pipeline.rs` covers paging, filters, closed inputs and tenant
  isolation). Locally built source only: no live writes, every live clause `live-pending`,
  runtime/compile verdict from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25.

## Sources

- `docs/plans/merqi/M0/briefs/M3-sales-capability.md`
- `docs/plans/inception/M3/00-project-brief.md`
- `docs/plans/inception/M3/01-inception-analysis.md`
- `docs/plans/inception/M3/02-architecture-design.md`
- `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`
- `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
- `docs/plans/merqi/M0/autonomy-governance-coverage.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `migrations/0208_campaign_lead_sales.sql`
- `migrations/0192_lead_capture.sql`
- `migrations/0212_lead_qualification_handover.sql`
- `seed/catalogue.json`
- `seed/processes/types/crm_lead.yaml`
- `crates/actions/src/lead.rs`
- `crates/actions/src/campaign.rs`
- `crates/actions/src/lead_handover.rs`
- `crates/actions/src/sales.rs`
- `crates/store/src/sales.rs`
- `crates/store/src/campaign.rs`
- `crates/actions/src/board/custom_fields.rs`
- `crates/actions/src/governance/trace.rs`
- `apps/web/src/screens/sales.rs`
- `crates/actions/tests/m3.rs`
- `crates/actions/tests/sales_lead_order.rs`
- `crates/actions/tests/crm_write_path.rs`
- `crates/actions/tests/campaign_lead.rs`
- `docs/plans/merqi/M4/acceptance/handover.md`
- `migrations/0253_proposals_pricing_contracts.sql`
- `crates/store/src/proposals.rs`
- `crates/actions/src/proposals.rs`
- `crates/actions/tests/proposals_pricing_contracts.rs`
- `scripts/ci/tests/merqi_wave_e_proposals.sh`
- `docs/plans/merqi/wave-e/proposals-pricing-contracts.md`
- `migrations/0256_crm_typed_links.sql`
- `crates/actions/tests/crm_typed_links.rs`
- `scripts/ci/tests/merqi_crm_links_d3.sh`

## Evidence status

The schema, seed rows, actions, procedure file and tests exist in the repository at this
revision, including the local WP-M6 `lead_link` relation (migration 0256) and its registered
actions and tests. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 by this document; no local Rust compilation is run (owner direction 2026-11-20). No
live tenant executed the sales procedure for this record.

## Live clauses

| Clause | State |
|---|---|
| An accepted lead from a live marketing handover starts the sales procedure on a deployed tenant and records a `crm_lead` card with its typed fields, linked contact/company cards and accountable owner | live-pending |
| The M3 lead-card, tenant-isolation, link and sales-procedure tests pass at the candidate head in CI | live-pending |
| The sales run is visible in the manifest and in both deployed clients (operator app and walk) | live-pending |
| The deployed customer run starts from a real M4 handover record rather than a test fixture | live-pending |
