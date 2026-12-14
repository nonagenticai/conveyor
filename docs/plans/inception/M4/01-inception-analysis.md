# M4 — Inception analysis

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (business-analyst role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** M4 — marketing capability · merqi programme row · brief `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`
- **Rationale:** establish the measured current state and the reuse/build split for M4 before the architecture design.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — blocked by M2's live architecture contract.
- **ADM phase / plateau:** A / PSA for the artefact.
- **Entries:** current state, reuse sources, build vs reuse, risks.
- **Derivation / realization / reuse / dependency:** derived from the M0 brief and D4/D5/D7/D9; evidence rows cite an existing path and symbol; every unverified item is labelled "to measure in the first unit".
- **Links:** `00-project-brief.md`; `02-architecture-design.md`; `docs/plans/merqi/M0/governance.md` §5.

## Current state

| Fact | Evidence | Status |
|---|---|---|
| Page discovery and enrichment actions exist. | `crates/actions/src/integrations/research.rs:webscraper.scrape_url`; `crates/actions/src/integrations/research.rs:webscraper.scrape_bulk` | measured; live configuration and target suitability are to measure in the first unit |
| Marketing analysis actions exist. | `crates/actions/src/analysis/actions.rs:analyse.site`; the `analyse.*` family in `docs/design/data/actions.json` | measured as registered; live function is to measure in the first unit |
| A model call action and a usage ledger exist. | `docs/design/data/actions.json` (`inference.chat`); `crates/actions/src/inference/usage.rs:inference_usage.report` | measured |
| Campaign work can be a programme with plan and cards. | `crates/actions/src/portfolio/programmes.rs:programmes.create`; `crates/actions/src/pm/mod.rs:pm.charter`; `migrations/0044_plan_spine.sql:wbs_node`; `crates/actions/src/board/cards.rs:cards.create` | measured as actions/tables; a campaign-programme template is to measure in the first unit |
| Procedures, runs and a schedule row exist. | `migrations/0015_s11_procedure.sql:procedure`; `crates/actions/src/procedure/procedures.rs:procedures.publish`; `migrations/0001_platform.sql:schedule`; `crates/actions/src/handlers.rs:schedules.upsert` | measured; campaign sequencing on them is to measure in the first unit |
| Channel binding and testing actions exist. | `crates/actions/src/control/channels.rs:channels.bind`; `crates/actions/src/control/channels.rs:channels.test` | measured; a usable bound channel for a campaign is to measure in the first unit |
| Content and deck generation actions are registered. | `docs/design/data/actions.json` (`produce.*`, `decks.*`); e.g. `crates/actions/src/produce/still.rs:produce.still`; `crates/actions/src/deck.rs:decks.render` | measured as registered; live function belongs to M5A and is to measure in the first unit |
| Documents and approvals exist. | `migrations/0013_documents.sql:document`; `crates/actions/src/documents/actions.rs:documents.create`; `crates/actions/src/control/approvals.rs:approvals.request` | measured |
| Programme and usage metrics exist. | `crates/actions/src/metrics/mod.rs:metrics.programme`; `crates/actions/src/metrics/mod.rs:metrics.usage` | measured; a campaign-performance definition belongs to M5B and is to measure in the first unit |
| A spend budget is enforced per run/binding. | `crates/actions/src/invoke.rs:ensure_binding_budget` | measured; D9's per-programme campaign budget is to measure in the first unit (M2 design) |
| There is no contact, company or lead entity today. | schema and action search: no contact/company/lead table or action in `migrations/` or `docs/design/data/actions.json` | measured absent (D5 records the gap) |
| The operator app has Portfolio & plan routes. | `apps/web/src/app.rs` (`/portfolio`, `/portfolio/:programme_id`, `/plan`) | measured; whether they render marketing is to measure in the first unit |
| The walk has a portfolio/organisation room route. | `apps/walk/src/router/routes/portfolio-organisation.js` | measured; campaign content on that route is to measure in the first unit |
| The legacy marketing and growth applications are inputs only. | `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`; disposition record `docs/plans/merqi/M1/disposition-register.md` | decided; the kept/refactored capability rows are to measure in the first unit |
| M2's contract document exists. | `docs/plans/merqi/M2/architecture-design.md` | path exists; its live/approved status is to measure in the first unit |

## Reuse sources

- `crates/actions/src/integrations/research.rs:webscraper.scrape_url` and `scrape_bulk` — target
  discovery and enrichment; the typed absence of a JS-only page is recorded, not substituted.
- `crates/actions/src/analysis/actions.rs` and the `analyse.*` family — brand, content, site and app
  analysis.
- `docs/design/data/actions.json` (`inference.chat`); `crates/actions/src/inference/usage.rs` — the
  model-backed qualification and the usage ledger.
- `crates/actions/src/portfolio/programmes.rs`; `crates/actions/src/pm/mod.rs`;
  `migrations/0044_plan_spine.sql`; the card tables and actions — the campaign-programme, plan and
  work-package record.
- `crates/actions/src/procedure/procedures.rs`; `migrations/0015_s11_procedure.sql`;
  `migrations/0001_platform.sql:schedule`; `crates/actions/src/handlers.rs:schedules.upsert` — the
  campaign and sequence execution.
- `crates/actions/src/control/channels.rs` — channel binding and test; engagement is recorded as an
  action with its outcome.
- `docs/design/data/actions.json` (`produce.*`, `decks.*`); `crates/actions/src/deck.rs` — content
  produced by M5A and consumed here; M4 does not build the production actions.
- `crates/actions/src/documents/actions.rs`; `crates/actions/src/control/approvals.rs` — campaign
  documents and gates.
- `crates/actions/src/metrics/mod.rs`; `crates/actions/src/inference/usage.rs` — measurement and
  metering.
- `apps/web/src/app.rs`; `apps/walk/src/router/routes/portfolio-organisation.js` — the destinations
  D5 keeps; no new room.
- The legacy marketing and growth applications and M1's disposition register — input rows only (D4).

## Build vs reuse

**Reuse as-is.** Target discovery and enrichment (`webscraper.*`), analysis (`analyse.*`), model calls
and the usage ledger, programmes/WBS/cards, procedures/runs/schedules, channel binding, documents and
approvals, metrics, the licence/budget checks, and the existing Portfolio & plan destinations.

**Build (plan).** The marketing procedure set (discovery, enrichment, campaign setup, sequence,
qualification and handover), the campaign-programme template, the lead-scoring and handover
procedure, and the destination read rows that show a campaign. The exact `marketing.*` action family
and its names are fixed in the first unit against M2's contract.

**Consume, not build.** Content generation is M5A's; campaign-performance analysis is M5B's; website
review and redesign are M5C's. M4 invokes them and records the outcome; it does not reimplement them.

**Not built.** A CRM system of record, a growth-platform runtime dependency, a second scheduler,
queue or document store, external publishing of content in v1 (D7), and new walk rooms (D5). The
typed contact/company cards and their links are M2's design items; this record does not claim a new
table for them.

**No new table is claimed by this analysis.** Persistence for a typed link, contact or company, or a
per-programme campaign budget, if M2's contract requires it, is M2's decision and is measured in the
first M4 unit.

## Risks

| Risk | Source | Check |
|---|---|---|
| M2's contract is not live, so the design has no approved shape. | M4 brief dependency `blocked-by M2` | The first unit refuses until the Board-approved contract is recorded. |
| A contact/company/lead entity is assumed to exist. | D5; schema and action search show absence | The first unit measures M2's design; M4 does not invent a CRM table. |
| External publishing is claimed under the campaign path. | D7; D9 | Outputs are documents; an engagement step is a recorded action; no external publish leg is claimed. |
| A per-asset approval queue is built. | D9 | The control is the audit trail and the per-programme budget; no asset queue is introduced. |
| Paid generation crosses a budget silently. | D9 | The licence/budget decision precedes the spend; a crossing is refused or routed to a person's approval. |
| Discovery or enrichment ignores a suppression or lawful basis. | M4.2; data-protection capability | A refusal or suppression is recorded, never silently skipped; the typed absence is kept. |
| Content generation is treated as live. | D7/D8/D10; M5A dependency | Action registration is not function; M5A's live status is to measure in the first unit. |
| Campaign performance is invented as a metric. | D7 (analysis is M5B) | The definition is M5B's; M4 reports only measured usage and run facts. |
| A second scheduler, queue or document store is introduced. | M4 brief out-of-scope list | The existing schedule, runs, procedures and documents are reused; the boundary is read at the first unit. |
| The M3 handover receiver is unbuilt. | M3 sibling dependency | The handover contract is exercised with M3 or recorded as blocked; M4 does not claim M3 is live. |
