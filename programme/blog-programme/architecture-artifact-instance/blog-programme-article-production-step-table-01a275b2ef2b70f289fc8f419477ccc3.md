---
document_id: "01a275b2-ef2b-70f2-89fc-8f419477ccc3"
version: 1
title: "BLOG-PROGRAMME — Article production — step table"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:01:48.903112+00:00"
---

# BLOG-PROGRAMME — Article production — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `blog-article-production`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `blog-article-production` in unit `BLOG-PROGRAMME`. It was produced by converter `bpmn@2` from source asset `01a24db0-86ca-7f90-843c-f97504353dd8` under authoring key `blog-programme-process-blog-article-production-v1`, with procedure id `01a24db0-876f-7930-b1dc-314db7968a3e` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 10 steps of `blog-article-production` in sequence-flow order, from step 1 (`Commission the brief`) to step 10 (`Open the publish PR`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Commission the brief | computed | Commission the brief |
| 2 | Research the evidence | computed | Research the evidence |
| 3 | Merge and validate the dossier | computed | Merge and validate the dossier |
| 4 | Outline the claim and beats | computed | Outline the claim and beats |
| 5 | Write three candidate cores | computed | Write three candidate cores |
| 6 | Judge and select a merge plan | computed | Judge and select a merge plan |
| 7 | Synthesise the article | computed | Synthesise the article |
| 8 | Mechanical and editorial review | computed | Mechanical and editorial review |
| 9 | Review passed? | computed | Review passed? |
| 10 | Open the publish PR | computed | Open the publish PR |

## Links

- `derivation` → `process_application_realization`

The bullet above records the typed relationship for this process flow in unit `BLOG-PROGRAMME` for process key `blog-article-production`; it ties the instance to the named target, and it is the link carried by this artefact alongside the step table and the source BPMN document.

## Document

The source of record is the ingested BPMN document `processes/blog-article-production.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `blog-article-production` for unit `BLOG-PROGRAMME` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
