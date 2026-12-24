---
document_id: "01a275b3-675f-70ec-b7cd-ed479c7b2714"
version: 1
title: "SPEC-V2 — Close gate — step table"
project: "SPEC-V2"
unit: "SPEC-V2"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:00:41.959706+00:00"
---

# SPEC-V2 — Close gate — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `close_gate`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `close_gate` in unit `SPEC-V2`. It was produced by converter `bpmn@1` from source asset `01a2429f-1605-7ab9-9dd3-34282ab4c2c2` under authoring key `spec-v2-process_flow-close-gate-v1`, with procedure id `01a2429f-16a9-787e-b3f8-a2165abd3bc3` recorded on the instance; with process id `01a237a7-1ee6-7f18-9fef-f3495faf9e01` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 19 steps of `close_gate` in sequence-flow order, from step 1 (`Assemble the closure pack`) to step 19 (`Close the project and update its row`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Assemble the closure pack | computed | Assemble the closure pack |
| 2 | Check every declared output is published | computed | Check every declared output is published |
| 3 | Every declared output published? | gate | Every declared output published? |
| 4 | Block closure and name the next work item | computed | Block closure and name the next work item |
| 5 | Check the cost baseline and the four register kinds | computed | Check the cost baseline and the four register kinds |
| 6 | Register set complete? | gate | Register set complete? |
| 7 | Record the register gap as the next work item | computed | Record the register gap as the next work item |
| 8 | Check benefit transitions and realization | computed | Check benefit transitions and realization |
| 9 | Record retirement evidence with a reason | computed | Record retirement evidence with a reason |
| 10 | Every open transition closed? | gate | Every open transition closed? |
| 11 | Hold the retirement until the transition closes | computed | Hold the retirement until the transition closes |
| 12 | Dispatch the independent acceptance | computed | Dispatch the independent acceptance |
| 13 | Acceptance passed? | gate | Acceptance passed? |
| 14 | Record the acceptance finding | computed | Record the acceptance finding |
| 15 | Prepare the closure decision with its evidence | computed | Prepare the closure decision with its evidence |
| 16 | Record the owner or SRO decision | computed | Record the owner or SRO decision |
| 17 | Closure approved? | gate | Closure approved? |
| 18 | Record the rejection and its conditions | computed | Record the rejection and its conditions |
| 19 | Close the project and update its row | computed | Close the project and update its row |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `close_gate` in unit `SPEC-V2`, produced by converter `bpmn@1` from source asset `01a2429f-1605-7ab9-9dd3-34282ab4c2c2` under authoring key `spec-v2-process_flow-close-gate-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/close_gate.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `close_gate` for unit `SPEC-V2` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
