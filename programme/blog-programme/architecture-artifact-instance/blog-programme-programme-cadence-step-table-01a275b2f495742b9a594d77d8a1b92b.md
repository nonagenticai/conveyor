---
document_id: "01a275b2-f495-742b-9a59-4d77d8a1b92b"
version: 1
title: "BLOG-PROGRAMME — Programme cadence — step table"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:01:49.852245+00:00"
---

# BLOG-PROGRAMME — Programme cadence — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `blog-programme-cadence`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `blog-programme-cadence` in unit `BLOG-PROGRAMME`. It was produced by converter `bpmn@2` from source asset `01a24db2-2603-725b-8e90-cde437ed6799` under authoring key `blog-programme-process-blog-programme-cadence-v1`, with procedure id `01a24db2-26ab-73c9-b88f-1f69bd82509f` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 4 steps of `blog-programme-cadence` in sequence-flow order, from step 1 (`Select the next unclaimed row`) to step 4 (`Review the tranche measures`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Select the next unclaimed row | computed | Select the next unclaimed row |
| 2 | Under the WIP limit? | computed | Under the WIP limit? |
| 3 | Start the article project | computed | Start the article project |
| 4 | Review the tranche measures | computed | Review the tranche measures |

## Links

- `derivation` → `process_application_realization`

The bullet above records the typed relationship for this process flow in unit `BLOG-PROGRAMME` for process key `blog-programme-cadence`; it ties the instance to the named target, and it is the link carried by this artefact alongside the step table and the source BPMN document.

## Document

The source of record is the ingested BPMN document `processes/blog-programme-cadence.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `blog-programme-cadence` for unit `BLOG-PROGRAMME` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
