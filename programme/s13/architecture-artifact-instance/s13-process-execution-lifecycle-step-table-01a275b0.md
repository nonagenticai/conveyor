---
document_id: "01a275b0-bfcc-7255-a126-a703eecfbc77"
version: 1
title: "S13 — Process execution lifecycle — step table"
project: "S13"
unit: "S13"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:33.050959+00:00"
---

# S13 — Process execution lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `process_execution_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `process_execution_lifecycle` in unit `S13`. It was produced by converter `bpmn@1` from source asset `01a23b38-817c-7ab3-a198-166aefdd2f19` under authoring key `s13-process_flow-process-execution-lifecycle-v1`, with process id `01a23b38-8196-7994-9081-01ad0af3a0c5` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 13 steps of `process_execution_lifecycle` in sequence-flow order, from step 1 (`Load the run, the step and its SOP; write run_step`) to step 13 (`Move the card BLOCKED and start the coach root run`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Load the run, the step and its SOP; write run_step | computed | Load the run, the step and its SOP; write run_step |
| 2 | Which step kind? | gate | Which step kind? |
| 3 | Run the agent task as agent.run with the bound process agent | computed | Run the agent task as agent.run with the bound process agent |
| 4 | Run the registered computed action through the tool agent | computed | Run the registered computed action through the tool agent |
| 5 | Open the approval for the gate step and park the run | computed | Open the approval for the gate step and park the run |
| 6 | Start the child run and poll it | computed | Start the child run and poll it |
| 7 | Output or gate outcome ready? | gate | Output or gate outcome ready? |
| 8 | Judge the output against the SOP inspection (laya, eval or checker) | computed | Judge the output against the SOP inspection (laya, eval or checker) |
| 9 | Verdict? | gate | Verdict? |
| 10 | Rejects below the SOP max_rejects? | gate | Rejects below the SOP max_rejects? |
| 11 | Park the step on the outage and re-enqueue it; count no reject | computed | Park the step on the outage and re-enqueue it; count no reject |
| 12 | Re-run the same step kind with the judge's reason added | computed | Re-run the same step kind with the judge's reason added |
| 13 | Move the card BLOCKED and start the coach root run | computed | Move the card BLOCKED and start the coach root run |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `process_execution_lifecycle` in unit `S13`, produced by converter `bpmn@1` from source asset `01a23b38-817c-7ab3-a198-166aefdd2f19` under authoring key `s13-process_flow-process-execution-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/process_execution_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `process_execution_lifecycle` for unit `S13` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
