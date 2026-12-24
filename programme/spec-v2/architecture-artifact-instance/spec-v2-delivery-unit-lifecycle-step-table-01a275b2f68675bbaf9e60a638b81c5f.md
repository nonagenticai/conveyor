---
document_id: "01a275b2-f686-75bb-af9e-60a638b81c5f"
version: 1
title: "SPEC-V2 — Delivery-unit lifecycle — step table"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:01:51.874517+00:00"
---

# SPEC-V2 — Delivery-unit lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `delivery_unit_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `delivery_unit_lifecycle` in unit `SPEC-V2`. It was produced by converter `bpmn@1` from source asset `01a2429b-b253-7ebf-9f58-5b7a17d1d000` under authoring key `spec-v2-process_flow-delivery-unit-lifecycle-v1`, with procedure id `01a2429b-b2f2-7a52-9746-44275de43c8b` recorded on the instance; with process id `01a237a6-0e14-78b5-a2c6-2f25a4933870` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 24 steps of `delivery_unit_lifecycle` in sequence-flow order, from step 1 (`Issue the unit brief`) to step 24 (`Roll back the deployment to the previous revision`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Issue the unit brief | computed | Issue the unit brief |
| 2 | Definition of ready met? | gate | Definition of ready met? |
| 3 | Revise the brief | computed | Revise the brief |
| 4 | Run the four claim checks | computed | Run the four claim checks |
| 5 | Already claimed? | gate | Already claimed? |
| 6 | Join the existing branch and PR | computed | Join the existing branch and PR |
| 7 | Push the signed claim and label the issue | computed | Push the signed claim and label the issue |
| 8 | Implement in the issue worktree | computed | Implement in the issue worktree |
| 9 | Run the local gate | computed | Run the local gate |
| 10 | Local gate green? | gate | Local gate green? |
| 11 | Fix locally | computed | Fix locally |
| 12 | Open the one non-draft PR | computed | Open the one non-draft PR |
| 13 | CI runs the PR gate | computed | CI runs the PR gate |
| 14 | CI green? | gate | CI green? |
| 15 | Fix on the same branch | computed | Fix on the same branch |
| 16 | Enqueue the merge | computed | Enqueue the merge |
| 17 | Merge landed? | gate | Merge landed? |
| 18 | Record the blocker and hand off | computed | Record the blocker and hand off |
| 19 | Deploy the merge | computed | Deploy the merge |
| 20 | Deployment valid? | gate | Deployment valid? |
| 21 | Refuse the deployment and restore the previous revision | computed | Refuse the deployment and restore the previous revision |
| 22 | Prove the live acceptance | computed | Prove the live acceptance |
| 23 | Live acceptance passed? | gate | Live acceptance passed? |
| 24 | Roll back the deployment to the previous revision | computed | Roll back the deployment to the previous revision |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `delivery_unit_lifecycle` in unit `SPEC-V2`, produced by converter `bpmn@1` from source asset `01a2429b-b253-7ebf-9f58-5b7a17d1d000` under authoring key `spec-v2-process_flow-delivery-unit-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/delivery_unit_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `delivery_unit_lifecycle` for unit `SPEC-V2` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
