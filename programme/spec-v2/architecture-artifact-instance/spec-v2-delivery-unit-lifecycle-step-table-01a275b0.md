---
document_id: "01a275b0-9a55-71de-a3fc-34eb9eabf9a8"
version: 1
title: "SPEC-V2 — Delivery-unit lifecycle — step table"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:22.613603+00:00"
---

# SPEC-V2 — Delivery-unit lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `delivery_unit_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `delivery_unit_lifecycle` in unit `SPEC-V2`. It was produced by converter `bpmn@1` from source asset `01a237a6-0d09-7965-be25-c07630e14dd8` under authoring key `spec-v2-process_flow-delivery-unit-lifecycle-v1`, with process id `01a237a6-0e14-78b5-a2c6-2f25a4933870` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 20 steps of `delivery_unit_lifecycle` in sequence-flow order, from step 1 (`issue_the_unit_brief`) to step 20 (`prove_the_live_acceptance`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | issue_the_unit_brief | computed | issue_the_unit_brief |
| 2 | ready_to_claim | computed | ready_to_claim |
| 3 | revise_the_brief | computed | revise_the_brief |
| 4 | run_the_four_claim_checks | computed | run_the_four_claim_checks |
| 5 | already_claimed | computed | already_claimed |
| 6 | join_the_existing_claim | computed | join_the_existing_claim |
| 7 | push_the_claim | computed | push_the_claim |
| 8 | work_in_the_issue_worktree | computed | work_in_the_issue_worktree |
| 9 | run_the_local_gate | computed | run_the_local_gate |
| 10 | local_gate_green | computed | local_gate_green |
| 11 | fix_locally | computed | fix_locally |
| 12 | open_the_single_pr | computed | open_the_single_pr |
| 13 | ci_runs_the_pr_gate | computed | ci_runs_the_pr_gate |
| 14 | ci_green | computed | ci_green |
| 15 | fix_on_the_same_branch | computed | fix_on_the_same_branch |
| 16 | enqueue_the_merge | computed | enqueue_the_merge |
| 17 | merge_landed | computed | merge_landed |
| 18 | record_the_blocker_and_handoff | computed | record_the_blocker_and_handoff |
| 19 | deploy_the_merge | computed | deploy_the_merge |
| 20 | prove_the_live_acceptance | computed | prove_the_live_acceptance |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `delivery_unit_lifecycle` in unit `SPEC-V2`, produced by converter `bpmn@1` from source asset `01a237a6-0d09-7965-be25-c07630e14dd8` under authoring key `spec-v2-process_flow-delivery-unit-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/delivery_unit_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `delivery_unit_lifecycle` for unit `SPEC-V2` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
