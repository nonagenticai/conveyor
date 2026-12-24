---
document_id: "01a275b0-c51d-7734-ad96-dbcb2bb601fb"
version: 1
title: "S20 — Hillclimb round protocol — step table"
project: "S20"
unit: "S20"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:32.948760+00:00"
---

# S20 — Hillclimb round protocol — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `hillclimb_round`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `hillclimb_round` in unit `S20`. It was produced by converter `bpmn@1` from source asset `01a23b46-ad5f-74b7-9b74-9074a9047953` under authoring key `s20-process_flow-hillclimb-round-v1`, with process id `01a23b46-ad6e-797f-bf00-eaaef94f024f` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 18 steps of `hillclimb_round` in sequence-flow order, from step 1 (`Define the plan: goal, direction, stopping condition, a delta above the noise floor and the will/won't-change table`) to step 18 (`A person applies the winning version as an ordinary procedures.update`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Define the plan: goal, direction, stopping condition, a delta above the noise floor and the will/won't-change table | computed | Define the plan: goal, direction, stopping condition, a delta above the noise floor and the will/won't-change table |
| 2 | Request the plan sign-off (gate eval_climb_plan) under evals:approve | computed | Request the plan sign-off (gate eval_climb_plan) under evals:approve |
| 3 | Plan signed off? | gate | Plan signed off? |
| 4 | Revise the plan and re-request its sign-off | computed | Revise the plan and re-request its sign-off |
| 5 | Propose one change: change_md, change_patch and the prediction (metric, direction, interval, falsifier) | computed | Propose one change: change_md, change_patch and the prediction (metric, direction, interval, falsifier) |
| 6 | Request the per-round approval when approve_each_round (gate eval_round) | computed | Request the per-round approval when approve_each_round (gate eval_round) |
| 7 | Round approved, or approval not required? | gate | Round approved, or approval not required? |
| 8 | Revise the change and re-request the round approval | computed | Revise the change and re-request the round approval |
| 9 | Run the full set as an eval_run under S19's eval.run.tick, train and test side by side | computed | Run the full set as an eval_run under S19's eval.run.tick, train and test side by side |
| 10 | Record the round and keep or revert it on the held-out number | computed | Record the round and keep or revert it on the held-out number |
| 11 | Kept by the keep-or-revert rule? | gate | Kept by the keep-or-revert rule? |
| 12 | Record the revert and its reason | computed | Record the revert and its reason |
| 13 | Two consecutive flat test deltas? | gate | Two consecutive flat test deltas? |
| 14 | Categorise the stall in the five buckets before another content round | computed | Categorise the stall in the five buckets before another content round |
| 15 | Stopping condition met or plateau reached? | gate | Stopping condition met or plateau reached? |
| 16 | Compare the winner with the baseline: paired delta, CI and S17's exact McNemar | computed | Compare the winner with the baseline: paired delta, CI and S17's exact McNemar |
| 17 | Write the final report: per-round status table, four-part summary and the winner named | computed | Write the final report: per-round status table, four-part summary and the winner named |
| 18 | A person applies the winning version as an ordinary procedures.update | computed | A person applies the winning version as an ordinary procedures.update |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `hillclimb_round` in unit `S20`, produced by converter `bpmn@1` from source asset `01a23b46-ad5f-74b7-9b74-9074a9047953` under authoring key `s20-process_flow-hillclimb-round-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/hillclimb_round.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `hillclimb_round` for unit `S20` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
