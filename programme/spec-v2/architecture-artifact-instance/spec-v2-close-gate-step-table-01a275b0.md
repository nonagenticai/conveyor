---
document_id: "01a275b0-a59c-73a1-9651-be8d2924cd0e"
version: 1
title: "SPEC-V2 — Close gate — step table"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:25.933625+00:00"
---

# SPEC-V2 — Close gate — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `close_gate`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `close_gate` in unit `SPEC-V2`. It was produced by converter `bpmn@1` from source asset `01a237a7-1dd8-72f6-ba21-26c77d917a32` under authoring key `spec-v2-process_flow-close-gate-v1`, with process id `01a237a7-1ee6-7f18-9fef-f3495faf9e01` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 19 steps of `close_gate` in sequence-flow order, from step 1 (`assemble_the_closure_pack`) to step 19 (`close_the_project`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | assemble_the_closure_pack | computed | assemble_the_closure_pack |
| 2 | check_every_declared_output | computed | check_every_declared_output |
| 3 | outputs_published | computed | outputs_published |
| 4 | block_closure_and_name_the_next_item | computed | block_closure_and_name_the_next_item |
| 5 | check_the_cost_baseline_and_registers | computed | check_the_cost_baseline_and_registers |
| 6 | register_set_complete | computed | register_set_complete |
| 7 | record_the_register_gap | computed | record_the_register_gap |
| 8 | check_benefit_transitions | computed | check_benefit_transitions |
| 9 | record_retirement_evidence | computed | record_retirement_evidence |
| 10 | every_transition_closed | computed | every_transition_closed |
| 11 | hold_the_retirement | computed | hold_the_retirement |
| 12 | dispatch_the_independent_acceptance | computed | dispatch_the_independent_acceptance |
| 13 | acceptance_passed | computed | acceptance_passed |
| 14 | record_the_acceptance_finding | computed | record_the_acceptance_finding |
| 15 | prepare_the_closure_decision | computed | prepare_the_closure_decision |
| 16 | record_the_closure_decision | computed | record_the_closure_decision |
| 17 | closure_approved | computed | closure_approved |
| 18 | record_the_rejection | computed | record_the_rejection |
| 19 | close_the_project | computed | close_the_project |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `close_gate` in unit `SPEC-V2`, produced by converter `bpmn@1` from source asset `01a237a7-1dd8-72f6-ba21-26c77d917a32` under authoring key `spec-v2-process_flow-close-gate-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/close_gate.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `close_gate` for unit `SPEC-V2` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
