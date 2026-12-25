---
document: merqi/M5B/procedure-conversion
version: 1
status: draft
project: M5B
category: delivery-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5B — the analysis procedures are database-resident (M5B.5)

Status: conversion design and acceptance verify record authored from existing repository evidence.
No live database row load or run is claimed; every live clause is marked live-pending.

## Scenario (M5B.5)

From `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`:

> **M5B.5 — the analysis procedures are database-resident.** Given the orchestrator analysis
> inventory, when the conversion is complete, then each analysis stage and step is a procedure or
> knowledge row, and no analysis definition remains hardcoded in an application.

## Design grounded in the repository

- **The analysis inventory is recorded.** `docs/plans/merqi/M1/procedure-inventory.md` lists the
  orchestrator project types and stage/step definitions with their conveyor conversion targets,
  including the analysis family (`app_review` PR-P02, `audit_video` PR-P04, `cro_audit` PR-P06,
  `growth_bundle` PR-P09, `seo_audit` PR-P13, `website_review` PR-P17) and the analysis stages
  such as `audiobook_qa` (PR-P40), `final_critique` (PR-P70) and `web_design_v2` `verify`
  (PR-P144). `D2` (`docs/plans/merqi/M0/decisions/D2-w2v-scope.md`) fixes the conversion to
  database-resident procedures and knowledge; `docs/plans/merqi/M2/procedure-conversion-design.md`
  is the conversion design.
- **The converted definitions are committed row data.**
  `seed/content-stages.json` holds the folded stage rows for the analysis blueprints
  (`app_review`, `cro_audit`, `seo_audit`, `website_review`, `growth_bundle`,
  `marketing_scorecard`, `web_design` and `web_design_v2`), each with its blueprint, stage,
  kind, action and parameters; `seed/content-produce-procedures.json` holds the stage and
  procedure rows, including the evaluation procedures (`merqi.evaluation.models`,
  `merqi.evaluation.rubrics._kernel`, `merqi.evaluation.rubrics._text`,
  `merqi.evaluation.rubrics.script_craft`, `merqi.evaluation.scoring`), the production/QC
  procedures (`merqi.stages.audiobook.qa`, `merqi.produce.final_critique_gate`,
  `merqi.produce.growth_bundle`) and the action bindings; `seed/content-knowledge.json` holds the
  5 authoring presets and 21 prompt templates; `seed/catalogue.json` holds the content project
  types. `audit_video` is a conveyor-only blueprint (M1 PR-P04) carried in
  `crates/produce/blueprints/audit_video.json`.
- **Executable bindings exist in the repository.**
  `crates/actions/tests/produce_blueprints.rs` pins the sixteen committed blueprints loading
  from the manifest with every phase naming a registered action;
  `crates/actions/tests/audit_family.rs` (AUD.P7.1) asserts every audit blueprint resolves and
  stores its report through the real workflow executor;
  `crates/actions/tests/analysis_scan_run.rs` (ANA.P3.1) drives the committed `website_review`
  blueprint through `produce.run` and the workflow node executor and asserts the stored findings
  document. `crates/actions/tests/produce_procedures.rs` exercises the database-resident
  procedures through the one run engine (`processes.*`, `process_runs.start`, `process.step`),
  and `crates/produce/tests/procedure_rows.rs` (FAB.P1.1) pins each content blueprint key as an
  active project type whose ordered phases match the blueprint ids. The action and manifest
  resolution lives in `crates/actions/src/produce/run.rs`, `crates/actions/src/produce/blueprint.rs`
  and `crates/produce/src/manifest.rs`; no analysis stage definition is hardcoded in application
  code.

## Sources

- `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`
- `docs/plans/merqi/M0/decisions/D2-w2v-scope.md`
- `docs/plans/merqi/M0/decisions/D8-three-content-projects.md`
- `docs/plans/merqi/M1/procedure-inventory.md`
- `docs/plans/merqi/M2/procedure-conversion-design.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `seed/content-stages.json`
- `seed/content-produce-procedures.json`
- `seed/content-knowledge.json`
- `seed/catalogue.json`
- `crates/produce/blueprints/audit_video.json`
- `crates/actions/src/produce/run.rs`
- `crates/actions/src/produce/blueprint.rs`
- `crates/produce/src/manifest.rs`
- `crates/actions/tests/produce_blueprints.rs`
- `crates/actions/tests/audit_family.rs`
- `crates/actions/tests/analysis_scan_run.rs`
- `crates/actions/tests/produce_procedures.rs`
- `crates/produce/tests/procedure_rows.rs`
- `crates/produce/tests/manifest.rs`

## Evidence status

The inventory, seed row sets, run-engine actions and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25; the live database rows of a
deployed tenant are not inspected.

## Live clauses

| Clause | State |
|---|---|
| Every converted analysis stage and step is loaded as a procedure or knowledge row in a deployed tenant database | live-pending |
| A live analysis procedure resolves from its database rows with no analysis definition hardcoded in an application | live-pending |
| A live read-back shows each analysis stage/step resolves to a procedure or knowledge row | live-pending |
