# #1639 — a human BPMN lifecycle derives the SOP and no process

## Decision

The issue's recorded Open Q1 default is adopted: a lifecycle whose activities are human tasks is
the **SOP** — the procedure is the human contract — and the conversion creates no process for it.
The gate-per-step alternative was not taken: a gate is the runtime's authorisation point, not a
person's work item, and the executor would park on it forever.

## What changed (18be6d426)

- `crates/actions/src/procedure/ingest.rs` — `derives_process` decides process derivation: at
  least one activity exists and every activity names an executable step (a `computed` step with
  an action). The BPMN conversion assigns no actions, so a converted lifecycle derives the draft
  SOP alone; the source asset's `converter_notes` and the SOP's `definition_of_ready` record
  "no process is derived". `IngestOut.process_id` is optional.
- `crates/actions/src/procedure/convert/bpmn.rs` — an activity records whether it is human
  (`userTask`/`manualTask`). A diagram of human tasks has no approval to route, so the
  `bpmn_gateway` outcome vocabulary is not required of it; its own outcome names stay on the
  routing, which nothing executes. Structural routing checks are unchanged.
- `apps/web/e2e/procedures.spec.ts` — the unreviewed-source e2e asserts the SOP-only shape.
- `served-spec.lock.json` — regenerated: the `procedures.ingest_process` and
  `procedures.convert_source` output schemas changed (optional `process_id`).

## Engine proof (at 18be6d426)

Run against real Postgres 19 (the CI image) in a fresh container; the model and the
`strata_ingest` handoff are the repository's stub seam.

| Scenario | Command | Result |
|---|---|---|
| `@verify=BPMND.1` | `cargo test -p conveyor-actions --test sop_ingestion a_human_bpmn_diagram_derives_the_sop_and_no_process` | passed (in the binary's 25/25) |
| `@verify=BPMND.2` | `cargo test -p conveyor-actions --test sop_ingestion the_pm_lifecycle_is_a_human_sop_with_no_process_executor` | passed (in the binary's 25/25) |
| converter | `cargo test -p conveyor-actions --lib convert::bpmn` | ok. 13 passed; 0 failed |
| ingest shape | `cargo test -p conveyor-actions --test procedure_bpmn` | ok. 8 passed; 0 failed |
| prose supersede | `cargo test -p conveyor-actions --test sop_ingestion a_corrected_source_supersedes_the_derived_process_draft_in_place` | passed (in the binary's 25/25) |
| full ingest binary | `cargo test -p conveyor-actions --test sop_ingestion` | ok. 25 passed; 0 failed |

Measured 2026-12-06 on the tree committed as 18be6d426. The shared-target trap (another
worktree's `conveyor_actions` rlib served as fresh) produced two phantom results before the
package was cleaned from the shared target; the numbers above are from the clean rebuild.

## The 15 existing drafts (read-only record)

The live baseline (issue #1639, measured 2026-12-06) is `process` 334 published / **15 draft** /
12 retired. The 15 derived drafts are:
`asset_authoring_lifecycle`, `close_gate`, `delivery_unit_lifecycle`,
`development_project_lifecycle`, `eval_authoring_lifecycle`, `hillclimb_round`,
`kata_improvement_loop`, `organisation_loop`, `pm_job_lifecycle`,
`procedure_ingestion_lifecycle`, `process_execution_lifecycle`, `programme_cadence_lifecycle`,
`t19f_decision_forum`, `tool_authoring_lifecycle`, `tranche_review`.

**Why they stay:** the issue's Out of scope says publishing and retiring the 15 drafts are not
this unit's. They are the prior conversion's record; the fix stops new stranded drafts from being
created. A re-ingest of a human source is not attempted here: the key's SOP draft still guards a
second ingest, and the DoR says no live write for this unit.

## Not done, by design

- No live ingest and no retirement of the 15 drafts (issue Out of scope; DoR: no live write).
- The converter change reaches the live engine with the next image; the deploy digest is recorded
  on the issue after the merge.
