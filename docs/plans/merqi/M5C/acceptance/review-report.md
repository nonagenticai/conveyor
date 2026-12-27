---
document: merqi/M5C/acceptance/review-report
version: 1
status: draft
project: M5C
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5C acceptance — a website review runs and stores its report (M5C.1)

Status: acceptance verify record authored from existing repository evidence. No live website was
reviewed and no live report was stored by this record; every live clause is marked live-pending.

## Scenario (M5C.1)

From `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`:

> **M5C.1 — a website review runs and stores its report.** Given a target website and the review
> blueprint, when the review procedure runs, then every phase resolves to a registered action,
> and the review report document names its findings and evidence sources.

## Design grounded in the repository

- **The review blueprint is data with resolved phases.**
  `crates/produce/blueprints/website_review.json` carries the `website_review` blueprint
  (`family: analysis`) whose phases name registered actions: `capture` (`analyse.site`),
  `analyse` and `slide_plan` (`analyse.assess`), `slides` (`decks.render`), `report`
  (`analyse.report`), `store` (`documents.compose`), and its opt-in phases `critique`
  (`analyse.assess`), `critique_store` (`documents.compose`), `redesign` (`produce.redesign`),
  `redesign_store` (`documents.compose`), `script` (`produce.script`), `narrate`
  (`produce.speech`), `record` (`media.record_browser`), `compile` (`media.compile_video`),
  `growth_bundle` (`documents.compose`) and `deliver` (`produce.deliver`). Its
  `unresolved` list is empty, and `crates/actions/tests/produce_blueprints.rs` asserts every
  committed blueprint phase names a registered action.
- **The review execution and stored findings document are pinned by tests.**
  `crates/actions/tests/analysis_scan_run.rs` (ANA.P3.1,
  `a_scan_assess_report_run_stores_its_findings`) compiles the committed `website_review`
  blueprint through `produce.run` into a workflow, ticks its six action nodes through the real
  executor and asserts the report findings land on a stored document's metadata.
  `crates/actions/tests/audit_family.rs` (AUD.P5.1 `website_review_opt_ins`, AUD.P7.1
  `every_audit_blueprint_resolves_and_stores_its_report`) drives the opt-in phases and asserts
  that every audit blueprint resolves and stores its report. `crates/actions/tests/audit_variants.rs`
  pins the crawl, intent, model and sealed-auth behaviour of the `analyse.site`/`analyse.assess`
  evidence path, and `crates/actions/tests/analyse_actions.rs` pins the analysis actions'
  execution against stored evidence.
- **The report is a conveyor document, not a new store.** The report and its findings are stored
  via `documents.compose` into the existing document store and revision model, with the source
  URL and findings recorded in the document metadata; `documents.compose` is the existing
  document path used by the other analysis blueprints. `D7`
  (`docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`) fixes the outputs as conveyor
  documents only; no deployment action exists in the blueprint.
- **Boundary:** the deliverable is the report document; a live site is never modified, deployed
  or redesigned by this procedure.

## Sources

- `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/produce/blueprints/website_review.json`
- `crates/actions/tests/analysis_scan_run.rs`
- `crates/actions/tests/audit_family.rs`
- `crates/actions/tests/audit_variants.rs`
- `crates/actions/tests/analyse_actions.rs`
- `crates/actions/tests/produce_blueprints.rs`
- `crates/actions/tests/produce_run.rs`
- `crates/actions/src/produce/run.rs`
- `crates/actions/src/analysis/actions.rs`
- `crates/actions/src/analysis/assess.rs`
- `crates/actions/src/analysis/report.rs`

## Evidence status

The blueprint, actions and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live website was reviewed and no live report
was stored for this record.

## Live clauses

| Clause | State |
|---|---|
| A live review procedure run on a target website resolves every phase to a registered action | live-pending |
| The live review report document names its findings and evidence sources | live-pending |
| The live report document is stored and readable on the tenant work | live-pending |
