---
document: merqi/M5A/procedure-conversion
version: 1
status: draft
project: M5A
category: delivery-design
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5A — orchestrator production procedures are database-resident (M5A.4)

Status: conversion design and acceptance verify record authored from existing repository evidence.
No live database migration or run is claimed; every live clause is marked live-pending.

## Scenario (M5A.4)

From `docs/plans/merqi/M0/briefs/M5A-content-creation.md`:

> **M5A.4 — the orchestrator's production procedures are database-resident.** Given the
> orchestrator procedure inventory, when the conversion is complete, then each stage, step,
> project type, template and blueprint binding is a procedure or knowledge row, and no production
> definition remains hardcoded in an application.

## Design grounded in the repository

- **The inventory is the migration source.** `docs/plans/merqi/M1/procedure-inventory.md` records
  17 project-type rows — the 16 w2v orchestrator project types plus the conveyor-only
  `audit_video` blueprint — along with 140 stage/step definitions, 5 authoring presets and 21
  prompt templates from the w2v orchestrator, each with its conveyor conversion target. `D2`
  (`docs/plans/merqi/M0/decisions/D2-w2v-scope.md`) fixes that every production definition
  converts to a database-resident procedure, knowledge or catalogue row and that no orchestrator
  service, scheduler or Studio SPA is a target. `docs/plans/merqi/M2/procedure-conversion-design.md`
  is the design of the conversion.
- **Production definitions are committed as data rows, not code branches.**
  `seed/content-produce-procedures.json` holds the procedure and stage rows (each with its
  blueprint, stage, kind, action and parameters), `seed/content-knowledge.json` holds the
  authoring presets and prompt templates, `seed/content-stages.json` holds the folded stage rows,
  `seed/content-predecessors.json` holds the predecessor links, and `seed/catalogue.json` holds
  the content project types. The producing action family resolves these rows at run time
  (`crates/actions/src/produce/run.rs`, `crates/actions/src/produce/blueprint.rs`,
  `crates/produce/src/manifest.rs`).
- **Executable bindings exist in the repository.**
  `crates/actions/tests/produce_procedures.rs` exercises the database-resident procedures through
  the one run engine (`processes.*`, `process_runs.start`, `process.step`) — including P6.1.1
  (authoring procedure brief → script → storyboard), P6.2.2 (QC fail fails the run), P6.4.1
  (growth-bundle stage stores its document), P6.4.2 (narrative row calls `produce.speech`) and
  P6.5.2 (every production family reaches an authoring procedure).
  `crates/produce/tests/procedure_rows.rs` (FAB.P1.1) pins every content blueprint key as an
  active project type with matching phases, and `crates/actions/tests/produce_run.rs` pins
  `produce.run` compiling a committed blueprint into a published workflow and run.
  `crates/actions/tests/produce_procedures.rs` explicitly states that nothing here is a second
  scheduler.

## Sources

- `docs/plans/merqi/M0/briefs/M5A-content-creation.md`
- `docs/plans/merqi/M0/decisions/D2-w2v-scope.md`
- `docs/plans/merqi/M0/decisions/D10-m5t-content-tool-estate.md`
- `docs/plans/merqi/M1/procedure-inventory.md`
- `docs/plans/merqi/M2/procedure-conversion-design.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `seed/content-produce-procedures.json`
- `seed/content-stages.json`
- `seed/content-knowledge.json`
- `seed/content-predecessors.json`
- `seed/catalogue.json`
- `crates/actions/src/produce/run.rs`
- `crates/actions/src/produce/blueprint.rs`
- `crates/produce/src/manifest.rs`
- `crates/actions/tests/produce_procedures.rs`
- `crates/actions/tests/produce_run.rs`
- `crates/produce/tests/procedure_rows.rs`
- `crates/produce/tests/manifest.rs`

## Evidence status

The inventory, seed row sets, run-engine actions and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25; the live database rows of a
deployed tenant and a live converted-procedure run are not inspected.

## Live clauses

| Clause | State |
|---|---|
| The converted production stage, step, project type, template and blueprint-binding rows are loaded in a deployed tenant database | live-pending |
| A live converted production procedure runs from its database rows with no hardcoded application definition | live-pending |
| A live read-back shows each production definition resolves to a procedure or knowledge row in the deployed record | live-pending |
