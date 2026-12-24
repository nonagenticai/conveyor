---
document_id: "01a275b2-bc45-7359-b8ed-bd93e775736a"
version: 1
title: "BLOG-PROGRAMME — Editorial review — step table"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:01:35.693953+00:00"
---

# BLOG-PROGRAMME — Editorial review — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `blog-editorial-review`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `blog-editorial-review` in unit `BLOG-PROGRAMME`. It was produced by converter `bpmn@2` from source asset `01a24d53-a60a-7a00-bd80-bc6fe579664b` under authoring key `blog-programme-process-blog-editorial-review-v1`. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 5 steps of `blog-editorial-review` in sequence-flow order, from step 1 (`Run the deterministic checker`) to step 5 (`Fix only the failing sections`). Each row gives the step number, the step name, its kind (`human`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Run the deterministic checker | human | Run the deterministic checker |
| 2 | Map sentences to dossier claims | human | Map sentences to dossier claims |
| 3 | Editor records a quoted verdict | human | Editor records a quoted verdict |
| 4 | Every row passes? | human | Every row passes? |
| 5 | Fix only the failing sections | human | Fix only the failing sections |

## Links

- `derivation` → `process_application_realization`

The bullet above records the typed relationship for this process flow in unit `BLOG-PROGRAMME` for process key `blog-editorial-review`; it ties the instance to the named target, and it is the link carried by this artefact alongside the step table and the source BPMN document.

## Document

The source of record is the ingested BPMN document `processes/blog-editorial-review.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `blog-editorial-review` for unit `BLOG-PROGRAMME` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
