---
document: merqi/M4/architecture-design
version: 1
status: draft
project: M4
category: architecture-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M4 — marketing capability: architecture design (M4.1)

Status: design and acceptance verify record, authored from existing repository evidence. This
document claims no live execution and no test pass of its own; every live clause is marked
live-pending.

## Scenario (M4.1)

From `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`:

> **M4.1 — a target is discovered, enriched and recorded as typed cards.** Given a target profile,
> when the discovery procedure runs, then the company and contact cards are recorded with their
> typed fields and sources, and the run and its evidence are visible in both clients.

## Design grounded in the repository

- **Campaigns and leads are programme work and typed cards, not a new CRM.** D5
  (`docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`) fixes the operating
  model: a campaign is an MSP programme/project, a lead is a typed card with linked
  contact/company context, and the work rides the existing Portfolio & plan destinations. No
  Marketing/Sales rooms or line-management entities are introduced.
- **Discovery and enrichment reuse the registered read actions.** The repository registers the
  web capture actions `webscraper.scrape_url` and `webscraper.scrape_bulk` in
  `crates/actions/src/integrations/research.rs`, the eight `research.*` evidence actions in
  `crates/actions/src/integrations/research_evidence.rs`, and the analysis family
  (`analyse.site`, `analyse.content`, `analyse.brand`, `analyse.brand_extract`, `analyse.icp`,
  `analyse.assess`, `analyse.report`) under `crates/actions/src/analysis/`. The M2 architecture
  design (`docs/plans/merqi/M2/architecture-design.md`) names these same actions as the analysis
  supply for the content programme. The discovery procedure therefore assembles existing tool
  calls rather than adding a second scraping or analysis service.
- **Recording a target as typed cards already has a code path.**
  `crates/actions/src/lead.rs` registers `lead.capture`: one inbound request writes one `lead`
  card and one `lead_capture` row in the same transaction. Every different enquiry gets its own lead
  card; only identical content within 24 hours is recognised as a resend. Enquiries over a limit are
  held for review (`docs/plans/merqi/M4/enquiry-limits.md`). Schema migrations `migrations/0192_lead_capture.sql`
  and `migrations/0340_lead_held_enquiry.sql` create those records. `crates/actions/src/campaign.rs`
  registers `campaign.create` and `lead.intake`, writing a typed `crm_lead` card with ensured
  custom fields, a consent state and an accountable seat; migration
  `migrations/0208_campaign_lead_sales.sql` creates the `campaign`, `lead` and
  `sales_transition` tables with tenant-isolation RLS. The later qualification/handover records
  live in `migrations/0212_lead_qualification_handover.sql` and
  `crates/actions/src/lead_handover.rs` (see `docs/plans/merqi/M4/acceptance/handover.md`).
- **Evidence and outcome stay on the existing records.** A run is the existing process run and
  action-invocation ledger, a card carries its typed fields and sources, and `lead.qualification`
  snapshots criteria, evidence and band on `lead_qualification` rows. Suppression is server-side
  in `crates/actions/src/email.rs` against `email_suppression`
  (`migrations/0194_email_suppression.sql`), centralised for the outreach boundary.
- **Boundary:** the discovery/enrichment procedure is an orchestration over these existing actions
  and records; it introduces no new store, queue, client or external publishing path (D7's
  documents-only boundary).

## Local implementation — target discovery/enrichment recording (WP-M5B-M4)

Status: locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending. Runtime/compile verdict is from
PR #3449 CI; no live discovery run is claimed.

- **Seeded procedure definition.** `docs/plans/merqi/M4/discovery-procedure.json` defines the
  database-resident procedure `merqi.marketing.target_discovery`: step 1 `research.web_capture`
  captures the target page as an active tenant evidence document, step 2 `analyse.site`
  analyses that stored evidence, step 3 `discovery.record` records the typed cards citing the
  evidence document. It also names the related existing actions (`webscraper.scrape_url|
  scrape_bulk`, `company.create`, `contact.create`, `lead.capture`). The same definition is
  seeded as the `merqi.marketing.target_discovery` row in `seed/content-produce-procedures.json`
  (status seeded), installed per tenant by the content-procedure seed (`docs/plans/merqi/M4/discovery.md`).
- **Action family.** `crates/actions/src/discovery.rs` registers `discovery.record` (write,
  `cards:write`), `discovery.get` and `discovery.list` (read, `cards:read`), all internal and
  tenant-scoped with closed input schemas. `discovery.record` validates the campaign, the ICP
  target profile (refusing a campaign anchored to a different profile), the active owner and
  every cited evidence document before writing, then writes typed `crm_company` / `crm_contact`
  cards and rows through the existing `sales_pipeline` store path, links a contact to its
  company (`contact_company_link`), writes `campaign -> card` and `card -> document` trace
  links, and appends one `discovery_record` row in the same transaction. It makes no external
  call of its own.
- **Evidence, consent and no bought lists.** Every company and contact must cite at least one
  active tenant `document` with `category = 'evidence'` and a content hash or body. The source
  kind vocabulary is closed (`web_capture`, `research_evidence`, `site_analysis`,
  `consent_record`); a bought list is not a kind and has no evidence-document path. A contact
  claiming `explicit_consent` must cite a `consent_record` source; every other basis records
  `consent_to_contact = false`, and outreach still enforces recorded lead consent at
  `sequence.enroll` / handover.
- **Schema and store.** `migrations/0261_campaign_performance_discovery.sql` adds the
  expand-only `discovery_record` table (tenant-scoped FKs, ENABLE + FORCE RLS, one
  `tenant_isolation` policy, append-only trigger refusing UPDATE/DELETE with SQLSTATE 23514)
  and the additive `document_tenant_id_key`; `crates/store/src/discovery.rs` holds the
  tenant-bound insert/get/list queries.
- **Tests and harness.** `crates/actions/tests/discovery.rs` binds `@verify=DISC.1`–`DISC.3`;
  `scripts/ci/tests/merqi_discovery.sh` is the offline harness for `DISC.1`–`DISC.3` with
  negative fixtures. The acceptance record is `docs/plans/merqi/M4/discovery.md`.

## Sources

- `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`
- `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `docs/plans/merqi/M2/client-surface-map.md`
- `crates/actions/src/lead.rs`
- `crates/actions/src/campaign.rs`
- `crates/actions/src/lead_handover.rs`
- `crates/actions/src/email.rs`
- `crates/actions/src/integrations/research.rs`
- `crates/actions/src/integrations/research_evidence.rs`
- `crates/actions/src/analysis/`
- `crates/actions/tests/lead_capture.rs`
- `crates/actions/tests/campaign_lead.rs`
- `crates/actions/tests/campaign_join.rs`
- `crates/actions/tests/lead_qualification_handover.rs`
- `crates/actions/tests/m4.rs`
- `migrations/0192_lead_capture.sql`
- `migrations/0340_lead_held_enquiry.sql`
- `migrations/0194_email_suppression.sql`
- `migrations/0208_campaign_lead_sales.sql`
- `migrations/0212_lead_qualification_handover.sql`
- `docs/plans/merqi/M4/acceptance/handover.md`
- `docs/plans/merqi/M4/discovery.md`
- `docs/plans/merqi/M4/discovery-procedure.json`
- `crates/actions/src/discovery.rs`
- `crates/store/src/discovery.rs`
- `crates/actions/tests/discovery.rs`
- `scripts/ci/tests/merqi_discovery.sh`
- `migrations/0261_campaign_performance_discovery.sql`

## Evidence status

The cited source modules, migrations, tests and decisions exist in the repository at this
revision, including the local `discovery.record` / `discovery.get` / `discovery.list` family,
the `discovery_record` table, the seeded procedure definition and the `DISC.1`–`DISC.3`
tests and harness. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 by this document. The end-to-end discovery procedure and its live
read-back are not executed here; the discovery recording surface is locally built source,
merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending.

## Live clauses

| Clause | State |
|---|---|
| A live target-profile discovery run records company and contact cards with typed fields and sources in a deployed tenant | live-pending |
| The run and its evidence are visible in both deployed clients (operator app and walk Portfolio & plan destinations) | live-pending |
| Enrichment proceeds only within the recorded consent, suppression and licence/budget gates on a live deployment | live-pending |
| The prepared discovery procedure is seeded and runs end to end on a deployed build | live-pending |
