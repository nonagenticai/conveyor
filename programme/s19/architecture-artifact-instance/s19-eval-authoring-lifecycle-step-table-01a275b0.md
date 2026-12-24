---
document_id: "01a275b0-bd2a-7296-9ac9-6e5dee528c2e"
version: 1
title: "S19 — Eval authoring lifecycle — step table"
project: "S19"
unit: "S19"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:31.844451+00:00"
---

# S19 — Eval authoring lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `eval_authoring_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `eval_authoring_lifecycle` in unit `S19`. It was produced by converter `bpmn@1` from source asset `01a23a44-4aae-71bf-b3df-43c5f323522e` under authoring key `s19-process_flow-eval-authoring-lifecycle-v1`, with process id `01a23a44-4bb6-7533-9c6d-ac45fad57e75` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 15 steps of `eval_authoring_lifecycle` in sequence-flow order, from step 1 (`define_the_eval_flow`) to step 15 (`read_the_report`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | define_the_eval_flow | computed | define_the_eval_flow |
| 2 | build_the_input_set | computed | build_the_input_set |
| 3 | draw_the_train_test_split | computed | draw_the_train_test_split |
| 4 | request_the_inputs_sign_off | computed | request_the_inputs_sign_off |
| 5 | inputs_signed_off | computed | inputs_signed_off |
| 6 | revise_the_inputs_and_redraw_the_split | computed | revise_the_inputs_and_redraw_the_split |
| 7 | choose_metrics_and_grader | computed | choose_metrics_and_grader |
| 8 | request_the_grading_sign_off | computed | request_the_grading_sign_off |
| 9 | grading_signed_off | computed | grading_signed_off |
| 10 | revise_the_metrics_and_grader | computed | revise_the_metrics_and_grader |
| 11 | run_the_pilot | computed | run_the_pilot |
| 12 | pilot_rows_complete | computed | pilot_rows_complete |
| 13 | record_the_pilot_failure | computed | record_the_pilot_failure |
| 14 | run_the_baseline | computed | run_the_baseline |
| 15 | read_the_report | computed | read_the_report |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `eval_authoring_lifecycle` in unit `S19`, produced by converter `bpmn@1` from source asset `01a23a44-4aae-71bf-b3df-43c5f323522e` under authoring key `s19-process_flow-eval-authoring-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/eval_authoring_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `eval_authoring_lifecycle` for unit `S19` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
