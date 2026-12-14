# M3 — Inception analysis

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (business-analyst role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** M3 — sales capability · merqi programme row · brief `docs/plans/merqi/M0/briefs/M3-sales-capability.md`
- **Rationale:** establish the measured current state and the reuse/build split for M3 before the architecture design.
- **Published document:** not yet published — the live document id is recorded at publication.
- **Contract:** pending — blocked by M2's live architecture contract.
- **ADM phase / plateau:** A / PSA for the artefact.
- **Entries:** current state, reuse sources, build vs reuse, risks.
- **Derivation / realization / reuse / dependency:** derived from the M0 brief and D4/D5; evidence rows cite an existing path and symbol; every unverified item is labelled "to measure in the first unit".
- **Links:** `00-project-brief.md`; `02-architecture-design.md`; `docs/plans/merqi/M0/governance.md` §5.

## Current state

| Fact | Evidence | Status |
|---|---|---|
| A card, card type, board and list model exists. | `migrations/0002_domain.sql:card`; `crates/actions/src/board/cards.rs:cards.create` | measured |
| Card-type authoring is not an action surface; only listing exists. | `crates/actions/src/board/card_types.rs:card_types.list` | measured (D5 records seed/import-only as a gap) |
| Custom fields are board-scoped. | `migrations/0004_board.sql:custom_field`; `crates/actions/src/board/custom_fields.rs:custom_fields.set_value` | measured |
| A card has one same-board parent or a generic trace link; there is no contact or company entity. | `migrations/0002_domain.sql:card` (`parent_card_id`); `migrations/0002_domain.sql:trace_link` | measured; absence of contact/company confirmed by schema and action search |
| Procedures, runs, steps, approvals and documents exist. | `migrations/0015_s11_procedure.sql:procedure`; `crates/actions/src/procedure/procedures.rs:procedures.publish`; `migrations/0002_domain.sql:approval`; `crates/actions/src/control/approvals.rs:approvals.request`; `migrations/0013_documents.sql:document`; `crates/actions/src/documents/actions.rs:documents.create` | measured |
| A licence gate and usage ledger exist for paid destinations. | `crates/actions/src/invoke.rs:licence_refused`; `crates/actions/src/inference/usage.rs:inference_usage.report`; spend-class example `crates/actions/src/produce/script.rs:produce.script` | measured |
| A spend budget is enforced per run/binding. | `crates/actions/src/invoke.rs:ensure_binding_budget` | measured; a per-programme budget is to measure in the first unit |
| The operator app has Portfolio & plan routes. | `apps/web/src/app.rs` (`/portfolio`, `/portfolio/:programme_id`, `/plan`) | measured; whether they render sales is to measure in the first unit |
| The walk has a portfolio/organisation room route. | `apps/walk/src/router/routes/portfolio-organisation.js` | measured; sales content on that route is to measure in the first unit |
| The legacy sales application is an input only, with no runtime dependency. | `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`; disposition record `docs/plans/merqi/M1/disposition-register.md` | decided; the kept/refactored pipeline rows are to measure in the first unit |
| M2's contract document exists. | `docs/plans/merqi/M2/architecture-design.md` | path exists; its live/approved status is to measure in the first unit |
| Sales-domain actions and procedures do not exist yet. | action search: no sales family in `docs/design/data/actions.json` | measured absent; scope is the M3 brief |

## Reuse sources

- `crates/actions/src/board/cards.rs:cards.create` and the card/card-type/custom-field tables — the
  work item, its typed values and its lifecycle.
- `migrations/0004_board.sql:custom_field` and `crates/actions/src/board/custom_fields.rs` — the
  typed-field mechanism the lead card consumes.
- `migrations/0002_domain.sql:trace_link` — the only generic link edge today; the typed
  contact/company link is M2's design item (D5).
- `crates/actions/src/procedure/procedures.rs`; `migrations/0015_s11_procedure.sql:procedure` — the
  sales procedure set.
- `migrations/0002_domain.sql:approval`; `crates/actions/src/control/approvals.rs` — the proposal and
  contract gates.
- `migrations/0013_documents.sql:document`; `crates/actions/src/documents/actions.rs` — the proposal,
  pricing and contract documents and their versions.
- `crates/actions/src/invoke.rs:licence_refused` and `ensure_binding_budget`;
  `crates/actions/src/inference/usage.rs:inference_usage.report` — the paid-step gate and metering.
- `crates/actions/src/analysis/actions.rs`; `crates/actions/src/produce/mod.rs`;
  `crates/actions/src/deck.rs` — the sales-asset generation the paid steps may invoke.
- `apps/web/src/app.rs`; `apps/walk/src/router/routes/portfolio-organisation.js` — the destinations
  D5 keeps; no new room.
- The legacy sales application and M1's disposition register — input rows only (D4).

## Build vs reuse

**Reuse as-is.** Cards, card types, custom fields, boards, lists, the card ledger, procedures and
runs, approvals and their typed evidence, documents and revisions, the licence gate, the usage
ledger and the existing Portfolio & plan destinations. The M3 design composes these; it does not
fork them.

**Build (plan).** The sales procedure set (demo, pricing, proposal, contract, onboarding), the sales
card type's typed field values, the accepted-lead receiver, and the destination read rows that show
the pipeline. The exact `sales.*` action family and its names are fixed in the first unit against
M2's contract.

**Not built.** A CRM system of record, any CRM import or data migration, a second board, approval
store, document store or procedure engine, the production actions themselves (M5A), and new walk
rooms (D5). The typed contact/company cards and their links are M2's design items; this record does
not claim a new table for them.

**No new table is claimed by this analysis.** Persistence for a typed link, contact or company, if
M2's contract requires it, is M2's decision and is measured in the first M3 unit.

## Risks

| Risk | Source | Check |
|---|---|---|
| M2's contract is not live, so the design has no approved shape. | M3 brief dependency `blocked-by M2` | The first unit refuses until the Board-approved contract is recorded. |
| D5's measured gap (no contact/company entity, seed-only card type) is larger than the brief. | `D5-marketing-sales-operating-model.md` | The first unit measures the gap against M2's design and re-scopes rather than inventing a CRM record. |
| Existing pipeline data cannot be carried because D4 forbids a migration. | D4 | Acceptance starts from an accepted lead; no import path is built or claimed. |
| A client rule masquerades as the approval. | M3 brief M3.2 | The gate is exercised through the server-side approval action; separation of duties holds. |
| Paid spend occurs before the licence/budget decision. | M3 brief M3.3; D9 | The refusal is exercised before the spend and the usage row is checked. |
| A per-programme budget is assumed to exist. | D9 | The existing budget is per run/binding (`ensure_binding_budget`); a per-programme budget is to measure in the first unit. |
| The destination reuse map shows a sales screen is not reachable. | M2 client-surface work; D5 | The destination rows are measured in the first unit; if a route is missing, the gap is recorded, not filled with a new room. |
| The M4 handover is not built, so M3.1 has no live producer. | M4 sibling dependency | The first unit accepts a fixture or recorded handover card; it does not claim M4 is live. |
