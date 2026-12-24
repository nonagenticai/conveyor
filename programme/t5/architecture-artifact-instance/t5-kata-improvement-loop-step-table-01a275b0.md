---
document_id: "01a275b0-cede-73bc-9952-e1a259a79dd5"
version: 1
title: "T5 — Kata improvement loop — step table"
project: "T5"
unit: "T5"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:37.204596+00:00"
---

# T5 — Kata improvement loop — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `kata_improvement_loop`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `kata_improvement_loop` in unit `T5`. It was produced by converter `bpmn@1` from source asset `01a23bba-1ab4-731d-8bb8-c4dafe28e238` under authoring key `t5-process_flow-kata-improvement-loop-v1`, with process id `01a23bba-1ac2-72a8-add5-6be4041e1bc5` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 14 steps of `kata_improvement_loop` in sequence-flow order, from step 1 (`State the problem with data`) to step 14 (`Propagate to each target under its own approval`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | State the problem with data | computed | State the problem with data |
| 2 | Open the kata: instrument version, prediction and signature | computed | Open the kata: instrument version, prediction and signature |
| 3 | Are an instrument and a pre-registered prediction present? | gate | Are an instrument and a pre-registered prediction present? |
| 4 | Refuse the open and name the missing instrument or prediction | computed | Refuse the open and name the missing instrument or prediction |
| 5 | Propose one candidate with its base version and target reference | computed | Propose one candidate with its base version and target reference |
| 6 | Measure on the held-out split and record the noise band | computed | Measure on the held-out split and record the noise band |
| 7 | Is the result a measured regression? | gate | Is the result a measured regression? |
| 8 | Revert the candidate and restore the recorded base | computed | Revert the candidate and restore the recorded base |
| 9 | Is the result comparable and better than the base? | gate | Is the result comparable and better than the base? |
| 10 | Submit the candidate for adoption | computed | Submit the candidate for adoption |
| 11 | Is the adoption decision a person's, distinct from the kata's actor? | gate | Is the adoption decision a person's, distinct from the kata's actor? |
| 12 | Refuse the self-approval: the gate needs a distinct person | computed | Refuse the self-approval: the gate needs a distinct person |
| 13 | Adopt the candidate? | gate | Adopt the candidate? |
| 14 | Propagate to each target under its own approval | computed | Propagate to each target under its own approval |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `kata_improvement_loop` in unit `T5`, produced by converter `bpmn@1` from source asset `01a23bba-1ab4-731d-8bb8-c4dafe28e238` under authoring key `t5-process_flow-kata-improvement-loop-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/kata_improvement_loop.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `kata_improvement_loop` for unit `T5` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
