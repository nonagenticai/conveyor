---
document_id: "01a275b0-99c9-77aa-b029-d02f918945ab"
version: 1
title: "SPEC-V2 — Tranche review — step table"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:21.940498+00:00"
---

# SPEC-V2 — Tranche review — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `tranche_review`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `tranche_review` in unit `SPEC-V2`. It was produced by converter `bpmn@1` from source asset `01a237a6-9f80-7c6e-8836-5be6b009aa84` under authoring key `spec-v2-process_flow-tranche-review-v1`, with process id `01a237a6-a08c-7495-9f6b-6d060305997e` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 15 steps of `tranche_review` in sequence-flow order, from step 1 (`read_the_live_tranche_state`) to step 15 (`raise_the_change_request`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | read_the_live_tranche_state | computed | read_the_live_tranche_state |
| 2 | assemble_the_four_evidence_classes | computed | assemble_the_four_evidence_classes |
| 3 | reconcile_declared_authorised_delivered | computed | reconcile_declared_authorised_delivered |
| 4 | every_declared_output_delivered | computed | every_declared_output_delivered |
| 5 | record_the_gap_as_next_work_item | computed | record_the_gap_as_next_work_item |
| 6 | check_the_tranche_exit_set | computed | check_the_tranche_exit_set |
| 7 | exit_set_met | computed | exit_set_met |
| 8 | prepare_the_review_document | computed | prepare_the_review_document |
| 9 | hand_the_review_to_the_sponsoring_group | computed | hand_the_review_to_the_sponsoring_group |
| 10 | record_the_review_decision | computed | record_the_review_decision |
| 11 | decision_is_continue | computed | decision_is_continue |
| 12 | authorise_the_next_tranche | computed | authorise_the_next_tranche |
| 13 | record_the_pause_or_stop | computed | record_the_pause_or_stop |
| 14 | baseline_change_needed | computed | baseline_change_needed |
| 15 | raise_the_change_request | computed | raise_the_change_request |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `tranche_review` in unit `SPEC-V2`, produced by converter `bpmn@1` from source asset `01a237a6-9f80-7c6e-8836-5be6b009aa84` under authoring key `spec-v2-process_flow-tranche-review-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/tranche_review.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `tranche_review` for unit `SPEC-V2` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
