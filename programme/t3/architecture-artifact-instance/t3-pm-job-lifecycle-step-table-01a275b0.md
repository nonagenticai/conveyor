---
document_id: "01a275b0-ccbd-7732-8efe-e865c8c15ec1"
version: 1
title: "T3 — PM job lifecycle — step table"
project: "T3"
unit: "T3"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:35.989205+00:00"
---

# T3 — PM job lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `pm_job_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `pm_job_lifecycle` in unit `T3`. It was produced by converter `bpmn@1` from source asset `01a23bac-7026-72c0-9074-b70584e46253` under authoring key `t3-process_flow-pm-job-lifecycle-v1`, with process id `01a23bac-703a-70ac-9904-185bc0f8cac1` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 8 steps of `pm_job_lifecycle` in sequence-flow order, from step 1 (`Charter the project`) to step 8 (`Publish the closure outputs and close on the record`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Charter the project | computed | Charter the project |
| 2 | Decompose the scope into WBS deliverables with WSJF inputs | computed | Decompose the scope into WBS deliverables with WSJF inputs |
| 3 | Take the scope baseline | computed | Take the scope baseline |
| 4 | Baseline change requested? | gate | Baseline change requested? |
| 5 | Record the change request and its approval | computed | Record the change request and its approval |
| 6 | Name an owner for every deliverable | computed | Name an owner for every deliverable |
| 7 | Route the gate to an approver other than the requester | computed | Route the gate to an approver other than the requester |
| 8 | Publish the closure outputs and close on the record | computed | Publish the closure outputs and close on the record |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `pm_job_lifecycle` in unit `T3`, produced by converter `bpmn@1` from source asset `01a23bac-7026-72c0-9074-b70584e46253` under authoring key `t3-process_flow-pm-job-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/pm_job_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `pm_job_lifecycle` for unit `T3` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
