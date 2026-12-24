---
document_id: "01a275b2-c490-7119-92ff-3f61bd0ec568"
version: 1
title: "SPEC-V2 — Tranche review — step table"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:01:37.684233+00:00"
---

# SPEC-V2 — Tranche review — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `tranche_review`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `tranche_review` in unit `SPEC-V2`. It was produced by converter `bpmn@2` from source asset `01a24d3e-ea3c-72a4-b21f-fddf4925a0a2` under authoring key `spec-v2-process_flow-tranche-review-v1`, with procedure id `01a24d3e-eae0-777a-b3a6-72dcacf153d8` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 17 steps of `tranche_review` in sequence-flow order, from step 1 (`Read the live tranche, review, project and issue rows`) to step 17 (`Roll back the unauthorised delivery and record it`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Read the live tranche, review, project and issue rows | computed | Read the live tranche, review, project and issue rows |
| 2 | Assemble baselines, benefit status, risks and blueprint alignment | computed | Assemble baselines, benefit status, risks and blueprint alignment |
| 3 | Reconcile declared, authorised and delivered | computed | Reconcile declared, authorised and delivered |
| 4 | Every declared output delivered and published? | computed | Every declared output delivered and published? |
| 5 | Record the gap as the next work item | computed | Record the gap as the next work item |
| 6 | Check the tranche exit set | computed | Check the tranche exit set |
| 7 | Exit set met? | computed | Exit set met? |
| 8 | Prepare the review document with the decision blank | computed | Prepare the review document with the decision blank |
| 9 | Hand the review to the sponsoring group | computed | Hand the review to the sponsoring group |
| 10 | Record continue, pause, stop or close | computed | Record continue, pause, stop or close |
| 11 | Continue? | computed | Continue? |
| 12 | Authorise the next tranche | computed | Authorise the next tranche |
| 13 | Record the pause, stop or close (close only on the last tranche) | computed | Record the pause, stop or close (close only on the last tranche) |
| 14 | A baseline change is needed? | computed | A baseline change is needed? |
| 15 | Raise the change request through change control | computed | Raise the change request through change control |
| 16 | Every delivery authorised? | computed | Every delivery authorised? |
| 17 | Roll back the unauthorised delivery and record it | computed | Roll back the unauthorised delivery and record it |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `tranche_review` in unit `SPEC-V2`, produced by converter `bpmn@2` from source asset `01a24d3e-ea3c-72a4-b21f-fddf4925a0a2` under authoring key `spec-v2-process_flow-tranche-review-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/tranche_review.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `tranche_review` for unit `SPEC-V2` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
