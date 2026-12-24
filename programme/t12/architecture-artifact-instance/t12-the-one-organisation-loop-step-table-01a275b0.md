---
document_id: "01a275b0-c7bd-73d0-b770-edee01e0c525"
version: 1
title: "T12 — The one organisation loop — step table"
project: "T12"
unit: "T12"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:34.608200+00:00"
---

# T12 — The one organisation loop — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `organisation_loop`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `organisation_loop` in unit `T12`. It was produced by converter `bpmn@1` from source asset `01a23b78-b643-7b52-8b5a-a09b4e24ec4b` under authoring key `t12-process_flow-organisation-loop-v1`, with process id `01a23b78-b652-763f-97b8-63789ff762ad` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 16 steps of `organisation_loop` in sequence-flow order, from step 1 (`The PM job turns the request into a project, charter, WBS and baseline`) to step 16 (`Promote the incident card to a lesson`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | The PM job turns the request into a project, charter, WBS and baseline | computed | The PM job turns the request into a project, charter, WBS and baseline |
| 2 | Charter approved? | gate | Charter approved? |
| 3 | Assign the wbs_node or card | computed | Assign the wbs_node or card |
| 4 | Return the request with its findings | computed | Return the request with its findings |
| 5 | Bind the job and execute: card → job_binding → run → runner_artefact / inference_call | computed | Bind the job and execute: card → job_binding → run → runner_artefact / inference_call |
| 6 | Is the call within budget? | gate | Is the call within budget? |
| 7 | Refuse the over-budget call before it is made | computed | Refuse the over-budget call before it is made |
| 8 | Did the run succeed? | gate | Did the run succeed? |
| 9 | Open the coach card for the interruption | computed | Open the coach card for the interruption |
| 10 | Record every transition in audit_event: one row per transition with tenant, actor kind and evidence ref | computed | Record every transition in audit_event: one row per transition with tenant, actor kind and evidence ref |
| 11 | Open the kata: six Gets and a prediction | computed | Open the kata: six Gets and a prediction |
| 12 | The kata proposes a development project | computed | The kata proposes a development project |
| 13 | Deploy the development project and verify it live | computed | Deploy the development project and verify it live |
| 14 | Is the deploy verified? | gate | Is the deploy verified? |
| 15 | Open the operations incident card | computed | Open the operations incident card |
| 16 | Promote the incident card to a lesson | computed | Promote the incident card to a lesson |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `organisation_loop` in unit `T12`, produced by converter `bpmn@1` from source asset `01a23b78-b643-7b52-8b5a-a09b4e24ec4b` under authoring key `t12-process_flow-organisation-loop-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/organisation_loop.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `organisation_loop` for unit `T12` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
