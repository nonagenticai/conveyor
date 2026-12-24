---
document_id: "01a275b0-d22a-76a9-b100-86aba611dc22"
version: 1
title: "T6 — Development project lifecycle — step table"
project: "T6"
unit: "T6"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:36.512018+00:00"
---

# T6 — Development project lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `development_project_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `development_project_lifecycle` in unit `T6`. It was produced by converter `bpmn@1` from source asset `01a23bc0-e293-73d1-b20d-52921665f232` under authoring key `t6-process_flow-development-project-lifecycle-v1`, with process id `01a23bc0-e2a6-7f8c-88a1-b4378001f62b` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 21 steps of `development_project_lifecycle` in sequence-flow order, from step 1 (`Charter the project: the repo, the lane, the scope and the acceptance evidence`) to step 21 (`Close: the closure record links the PR, the pipeline, the deploy evidence and the acceptance`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Charter the project: the repo, the lane, the scope and the acceptance evidence | computed | Charter the project: the repo, the lane, the scope and the acceptance evidence |
| 2 | Structural change? | gate | Structural change? |
| 3 | Write the design note: the architecture contract, the migration plan and the rollback | computed | Write the design note: the architecture contract, the migration plan and the rollback |
| 4 | Create the lane branch: one branch and at most one PR for the unit's life | computed | Create the lane branch: one branch and at most one PR for the unit's life |
| 5 | Implement through coding jobs; the executor cannot merge | computed | Implement through coding jobs; the executor cannot merge |
| 6 | Verify: CI-equivalent locally, then the pipeline; betterleaks; the eval or benchmark where the surface is measured | computed | Verify: CI-equivalent locally, then the pipeline; betterleaks; the eval or benchmark where the surface is measured |
| 7 | CI green? | gate | CI green? |
| 8 | Record the red run and stop: red CI is a refusal, never retry-until-green | computed | Record the red run and stop: red CI is a refusal, never retry-until-green |
| 9 | Independent review; the reviewer cannot be the implementer | computed | Independent review; the reviewer cannot be the implementer |
| 10 | Review passed? | gate | Review passed? |
| 11 | Revise the change | computed | Revise the change |
| 12 | Decide the merge gate: a human or an earned auto-merge policy, never the implementer | computed | Decide the merge gate: a human or an earned auto-merge policy, never the implementer |
| 13 | Merge approved? | gate | Merge approved? |
| 14 | Merge through the merge queue | computed | Merge through the merge queue |
| 15 | Rollback plan tested? | gate | Rollback plan tested? |
| 16 | Prepare and test the rollback plan | computed | Prepare and test the rollback plan |
| 17 | Deploy: rollout by image digest | computed | Deploy: rollout by image digest |
| 18 | Verify live: /health and the project's acceptance check | computed | Verify live: /health and the project's acceptance check |
| 19 | Live verification passed? | gate | Live verification passed? |
| 20 | Roll back to the previous digest and record both digests and the schema generation | computed | Roll back to the previous digest and record both digests and the schema generation |
| 21 | Close: the closure record links the PR, the pipeline, the deploy evidence and the acceptance | computed | Close: the closure record links the PR, the pipeline, the deploy evidence and the acceptance |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `development_project_lifecycle` in unit `T6`, produced by converter `bpmn@1` from source asset `01a23bc0-e293-73d1-b20d-52921665f232` under authoring key `t6-process_flow-development-project-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/development_project_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `development_project_lifecycle` for unit `T6` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
