---
document_id: "01a275b0-c9e5-72a0-9aea-5d2a3147884d"
version: 1
title: "T16 — Procedure ingestion lifecycle — step table"
project: "T16"
unit: "T16"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:34.533933+00:00"
---

# T16 — Procedure ingestion lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `procedure_ingestion_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `procedure_ingestion_lifecycle` in unit `T16`. It was produced by converter `bpmn@1` from source asset `01a23b94-8cdc-7bdb-9fdd-6f40d39759c4` under authoring key `t16-process_flow-procedure-ingestion-lifecycle-v1`, with process id `01a23b94-8ceb-7791-89ed-1ba15ec7c120` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 13 steps of `procedure_ingestion_lifecycle` in sequence-flow order, from step 1 (`Ingest the source through ingest_sop, ingest_rdf or ingest_process`) to step 13 (`Open the next draft version; the published row keeps its source and pack`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Ingest the source through ingest_sop, ingest_rdf or ingest_process | computed | Ingest the source through ingest_sop, ingest_rdf or ingest_process |
| 2 | Validate the source | computed | Validate the source |
| 3 | Is the source valid? | gate | Is the source valid? |
| 4 | Return the source with its findings | computed | Return the source with its findings |
| 5 | Draft the PDDL procedure with its capability and job drafts; bind an OWL/Turtle knowledge pack by reference | computed | Draft the PDDL procedure with its capability and job drafts; bind an OWL/Turtle knowledge pack by reference |
| 6 | Submit the draft for review | computed | Submit the draft for review |
| 7 | Is the review decision a person's? | gate | Is the review decision a person's? |
| 8 | Return the non-human decision: the publication gate needs a person | computed | Return the non-human decision: the publication gate needs a person |
| 9 | Procedure approved? | gate | Procedure approved? |
| 10 | Return the draft with its findings | computed | Return the draft with its findings |
| 11 | Publish the procedure with its version | computed | Publish the procedure with its version |
| 12 | Is another source version supplied? | gate | Is another source version supplied? |
| 13 | Open the next draft version; the published row keeps its source and pack | computed | Open the next draft version; the published row keeps its source and pack |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `procedure_ingestion_lifecycle` in unit `T16`, produced by converter `bpmn@1` from source asset `01a23b94-8cdc-7bdb-9fdd-6f40d39759c4` under authoring key `t16-process_flow-procedure-ingestion-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/procedure_ingestion_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `procedure_ingestion_lifecycle` for unit `T16` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
