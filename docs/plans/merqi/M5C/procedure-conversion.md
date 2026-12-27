---
document: merqi/M5C/procedure-conversion
version: 1
status: draft
project: M5C
category: delivery-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5C — the website procedures are database-resident and document-only (M5C.4)

Status: conversion design and acceptance verify record authored from existing repository evidence.
No live database row load or run is claimed; every live clause is marked live-pending.

## Scenario (M5C.4)

From `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`:

> **M5C.4 — the website procedures are database-resident and document-only.** Given the
> orchestrator website inventory, when the conversion is complete, then each stage and step is a
> procedure or knowledge row, and the procedures declare document effects with no deployment
> action.

## Design grounded in the repository

- **The website inventory and conversion targets are recorded.**
  `docs/plans/merqi/M1/procedure-inventory.md` records the orchestrator website project types
  (`cro_audit` PR-P06, `seo_audit` PR-P13, `web_design` PR-P15, `web_design_v2` PR-P16 and
  `website_review` PR-P17) and their stages (PR-P50–PR-P56 for `cro_audit`,
  PR-P116–PR-P122 for `seo_audit`, PR-P141–PR-P157 for `web_design`, `web_design_v2` and
  `website_review`), each with its conveyor conversion target. `D2`
  (`docs/plans/merqi/M0/decisions/D2-w2v-scope.md`) fixes the conversion to database-resident
  procedures and knowledge; `docs/plans/merqi/M2/procedure-conversion-design.md` is the design.
- **The converted website rows are committed as data.**
  `seed/content-stages.json` carries the folded stage rows for `website_review`, `cro_audit`,
  `seo_audit`, `web_design` and `web_design_v2` (for example `website_critique` →
  `analyse.assess`, `website_redesign`/`web_design`/`design` → `produce.redesign`,
  `web_design_v2` `brand_extract` → `analyse.brand_extract`, `verify` → `produce.qc`,
  `assemble` → `produce.deliver`); `seed/content-produce-procedures.json` carries the procedure
  and stage bindings; `seed/content-knowledge.json` carries the presets/templates;
  `seed/catalogue.json` carries the project types. Every website blueprint in
  `crates/produce/blueprints/` is data with an empty `unresolved` list
  (`website_review`, `web_design`, `web_design_v2`, `cro_audit`, `seo_audit`).
- **Document-only effects; no deployment action.** The website blueprint phases call only
  analysis, creation, render and document actions (`analyse.site`, `analyse.assess`,
  `analyse.report`, `analyse.brand_extract`, `produce.redesign`, `produce.script`,
  `produce.speech`, `decks.render`, `decks.animate`, `media.render_html`, `media.record_browser`,
  `media.compile_video`, `produce.qc`, `produce.deliver` and `documents.compose`); no phase names
  a deploy, publish-site or cutover action. `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
  fixes the document-only deliverable; the M5C brief's amended boundary keeps live website
  publication in the separate W1 scope, not this project.
- **Executable bindings exist in the repository.**
  `crates/actions/tests/audit_family.rs` (AUD.P7.1) asserts every website/audit blueprint
  resolves and stores its report; `crates/actions/tests/analysis_scan_run.rs` (ANA.P3.1) drives
  the committed `website_review` blueprint through the real workflow executor and stores the
  findings document; `crates/actions/tests/webdesign.rs` pins the redesign actions storing a
  new HTML document; `crates/actions/tests/produce_blueprints.rs` pins the sixteen committed
  blueprints loading with every phase naming a registered action;
  `crates/produce/tests/procedure_rows.rs` (FAB.P1.1) pins the project-type catalogue rows and
  ordered phases; `crates/actions/tests/produce_procedures.rs` exercises the database-resident
  procedures through the one run engine. The resolution lives in
  `crates/actions/src/produce/run.rs`, `crates/actions/src/produce/blueprint.rs` and
  `crates/produce/src/manifest.rs`; no website definition is hardcoded in an application.

## Sources

- `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`
- `docs/plans/merqi/M0/decisions/D2-w2v-scope.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M1/procedure-inventory.md`
- `docs/plans/merqi/M2/procedure-conversion-design.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `seed/content-stages.json`
- `seed/content-produce-procedures.json`
- `seed/content-knowledge.json`
- `seed/catalogue.json`
- `crates/produce/blueprints/website_review.json`
- `crates/produce/blueprints/web_design.json`
- `crates/produce/blueprints/web_design_v2.json`
- `crates/produce/blueprints/cro_audit.json`
- `crates/produce/blueprints/seo_audit.json`
- `crates/actions/src/produce/run.rs`
- `crates/actions/src/produce/blueprint.rs`
- `crates/produce/src/manifest.rs`
- `crates/actions/tests/audit_family.rs`
- `crates/actions/tests/analysis_scan_run.rs`
- `crates/actions/tests/webdesign.rs`
- `crates/actions/tests/produce_blueprints.rs`
- `crates/actions/tests/produce_procedures.rs`
- `crates/produce/tests/procedure_rows.rs`

## Evidence status

The inventory, seed row sets, blueprints, actions and tests exist in the repository. Their
compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25; the live database
rows of a deployed tenant are not inspected.

## Live clauses

| Clause | State |
|---|---|
| Every converted website stage and step is loaded as a procedure or knowledge row in a deployed tenant database | live-pending |
| Each live website procedure declares document effects with no deployment action | live-pending |
| A live website review/redesign run changes no live website and stores only documents | live-pending |
