---
document: merqi/M4/discovery
version: 1
status: draft
project: M4
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
live_status: live-pending
---

# M4 acceptance — target discovery and enrichment (M4.1)

Status: locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending. The discovery recording action
family, migration, store, seeded procedure definition, tests and static harness exist as
local source in this repository; their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live discovery run, card, evidence or client read-back is claimed; every
live clause is marked live-pending.

## User story

As a marketing operator, I want a target profile's captured evidence turned into typed company
and contact cards that carry their sources, so that discovery and enrichment run inside
conveyor's existing capture, analysis, card and campaign records with no bought lists and no
invented or unconsented contact facts.

## Gherkin acceptance criteria

```gherkin
Feature: A target is discovered, enriched and recorded as typed cards

  @verify=DISC.1
  Scenario: discovery records typed company and contact cards with their evidence sources
    Given a campaign anchored to a target profile and active tenant evidence documents
    When discovery.record records a company and a contact citing those evidence documents
    Then the typed crm_company and crm_contact cards and rows carry the typed fields and sources
    And the contact is linked to the company and the campaign/cards are trace-linked to the
      evidence documents
    And one append-only discovery_record row is written and discovery.get and discovery.list
      read it back
    And UPDATE and DELETE on discovery_record are refused by the database

  @verify=DISC.2
  Scenario: discovery fails closed on missing or unusable sources and foreign rows
    Given a discovery request with a missing, foreign, inactive or non-evidence source
    Or a bought-list or unknown source kind, an explicit consent basis without a consent_record
      source, a mismatched target profile, a reserved attribute or an empty run
    When discovery.record runs
    Then the request is refused with its named error and no card or discovery_record is written
    And a foreign campaign, target profile or discovery record is refused 404 in the caller's
      tenant

  @verify=DISC.3
  Scenario: the seeded discovery procedure names only registered actions and closed schemas
    Given the seeded discovery procedure row in seed/content-produce-procedures.json and the
      definition under docs/plans/merqi/M4/
    When the seed row, the definition and the discovery action schemas are inspected
    Then every step names a registered action (research.web_capture, analyse.site,
      discovery.record)
    And the discovery.record input schema is closed to its declared fields
    And the no-bought-list and evidence-required rules are explicit
```

## Design grounded in the repository

- **Existing actions supply capture and analysis; no second scraper service.** The repository
  already registers `research.web_capture` (stores a fetched page as an active tenant evidence
  `document`, `category = 'evidence'`, content hash and `external_ref`),
  `webscraper.scrape_url|scrape_bulk` (the scraper-backed read actions), the `analyse.*` family
  (including `analyse.site` over a stored document) and the typed card actions
  `company.create` / `contact.create` over the `sales_pipeline` store path
  (`crates/actions/src/sales_pipeline.rs`, `migrations/0247_sales_pipeline.sql`). The M4 design
  (`docs/plans/merqi/M4/architecture-design.md`) fixes that the discovery procedure assembles
  these existing actions and introduces no second scraper, analysis service, queue or client.
- **Seeded procedure definition.** `docs/plans/merqi/M4/discovery-procedure.json` (status
  `seeded`) and `seed/content-produce-procedures.json` (`procedures` row
  `merqi.marketing.target_discovery`) carry the same definition for the procedure
  `merqi.marketing.target_discovery`: step 1 `research.web_capture` captures the target page as
  an evidence document, step 2 `analyse.site` analyses that stored evidence with the stated
  intent, and step 3 `discovery.record` records the typed cards citing the evidence document.
  It also names the related existing actions (`webscraper.scrape_url|scrape_bulk`,
  `company.create`, `contact.create`, `lead.capture`) and their roles. The look-up-first
  content-procedure seed (`crates/store/src/process_seed.rs`) installs the row per tenant as a
  published SOP and matching published process, idempotently; no new migration is required.
- **The missing recording step is the local `discovery.*` family.**
  `crates/actions/src/discovery.rs` registers `discovery.record` (write, `cards:write`),
  `discovery.get` and `discovery.list` (read, `cards:read`), all `kind = "internal"`,
  `tenancy = "tenant"`, closed input schemas. `discovery.record` validates the campaign, the
  ICP target profile (refusing a campaign anchored to a different profile), the active owner
  and every cited evidence document before writing; it then writes typed `crm_company` /
  `crm_contact` cards and rows through the existing `sales_pipeline` store functions, links a
  contact to its company through `contact_company_link`, writes `campaign -> card` and
  `card -> document` trace links, and appends one `discovery_record` row in the same
  transaction.
- **Evidence, consent and the no-bought-list rule are fail-closed.** Every company and contact
  must cite at least one active tenant `document` with `category = 'evidence'` and a content
  hash or body. The source-kind vocabulary is closed (`web_capture`, `research_evidence`,
  `site_analysis`, `consent_record`); a bought or purchased list is not a kind and has no
  evidence-document path. A contact claiming `consent_basis = explicit_consent` must cite a
  `consent_record` source; every other basis records `consent_to_contact = false`, and
  outreach still enforces recorded lead consent at `sequence.enroll` / handover. Reserved
  `discovery_*` attributes and `sources` / `consent_basis` / `consent_to_contact` are refused
  so a caller cannot forge the recorded sources or consent.
- **Migration `migrations/0261_campaign_performance_discovery.sql`.** Expand-only: adds the
  additive tenant-composite key `document_tenant_id_key` on `document` and the append-only
  `discovery_record` table (tenant-scoped FKs to tenant, campaign, `icp_profile`, owner and
  recording user; ENABLE + FORCE RLS with a `tenant_isolation` policy on
  `app_current_tenant()`; an append-only trigger refusing UPDATE and DELETE with SQLSTATE
  23514). No existing row changes meaning.
- **Store and tests.** `crates/store/src/discovery.rs` holds the tenant-bound insert/get/list
  queries; `crates/actions/tests/discovery.rs` binds `@verify=DISC.1`–`@verify=DISC.3`
  (happy path with typed cards/sources/links/read-back/append-only, fail-closed refusals and
  tenant scoping, closed schemas, the seeded procedure definition naming registered actions,
  and the published SOP/process created by the content-procedure seed).
  `scripts/ci/tests/merqi_discovery.sh` is the offline static harness for `DISC.1`–`DISC.3`
  with negative fixtures, including the seeded row.

## Definition of Ready (INVEST)

| Criterion | Evidence |
|---|---|
| Independent | New modules `crates/actions/src/discovery.rs`, `crates/store/src/discovery.rs`, migration 0261, the seeded `merqi.marketing.target_discovery` row in `seed/content-produce-procedures.json` and the definition |
| Negotiable | The outcome (typed cards with sources, closed kinds, fail-closed refusals) is fixed; step wiring and presentation are settled at delivery |
| Valuable | Removes the M4.1 gap: a target profile's discovery is recorded as typed cards with sources from existing captured evidence and visible from the campaign record |
| Estimable | Baseline, files and verify commands are named (`bash scripts/ci/tests/merqi_discovery.sh`, `cargo test -p conveyor-actions --test integration discovery` via CI, PR #3449 `b9b96f9849`) |
| Small | One action family, one store module, one migration file (shared with WP-M5B-M4), one test file, one harness, docs |
| Testable | Every scenario carries `@verify=DISC.1`–`@verify=DISC.3` and a harness scenario |

## Definition of Done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| DISC.1 | local source + static harness green (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25) | `bash scripts/ci/tests/merqi_discovery.sh DISC.1` |
| DISC.2 | local source + static harness green (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25) | `bash scripts/ci/tests/merqi_discovery.sh DISC.2` |
| DISC.3 | local source + static harness green (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25) | `bash scripts/ci/tests/merqi_discovery.sh DISC.3` |

Runtime tests are preflight/CI only (`crates/actions/tests/discovery.rs`); no local cargo
compilation and no live run are claimed.

## Sources

- `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`
- `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `docs/plans/merqi/M4/architecture-design.md`
- `docs/plans/merqi/M4/discovery-procedure.json`
- `seed/content-produce-procedures.json`
- `crates/store/src/process_seed.rs`
- `crates/actions/src/discovery.rs`
- `crates/store/src/discovery.rs`
- `crates/actions/tests/discovery.rs`
- `scripts/ci/tests/merqi_discovery.sh`
- `migrations/0261_campaign_performance_discovery.sql`
- `crates/actions/src/integrations/research_evidence.rs`
- `crates/actions/src/integrations/research.rs`
- `crates/actions/src/analysis/actions.rs`
- `crates/actions/src/sales_pipeline.rs`
- `crates/actions/src/lead.rs`
- `migrations/0247_sales_pipeline.sql`
- `migrations/0259_icp_gtm_campaign_management.sql`

## Evidence status

The discovery action family, store queries, migration table, seeded procedure definition
(`seed/content-produce-procedures.json` row `merqi.marketing.target_discovery`), tests and
static harness exist as local source in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. The discovery harness
(`bash scripts/ci/tests/merqi_discovery.sh`) is static source-reading only. No live target
discovery, card, evidence or client read-back was produced for this record.

## Live clauses

| Clause | State |
|---|---|
| A live target-profile discovery run records company and contact cards with typed fields and sources in a deployed tenant | live-pending |
| The run and its evidence are visible in both deployed clients (operator app and walk Portfolio & plan destinations) | live-pending |
| Enrichment proceeds only within the recorded consent, suppression and licence/budget gates on a live deployment | live-pending |
| The seeded discovery procedure is published as a database-resident procedure/process row in a deployed tenant and runs end to end | live-pending |
