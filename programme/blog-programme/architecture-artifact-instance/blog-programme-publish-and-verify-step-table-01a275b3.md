---
document_id: "01a275b3-9d32-7248-be5a-a6597084e9a8"
version: 1
title: "BLOG-PROGRAMME — Publish and verify — step table"
project: "BLOG-PROGRAMME"
unit: "BLOG-PROGRAMME"
category: "architecture-artifact-instance"
published_at: "2026-12-14T18:01:15.324649+00:00"
---

# BLOG-PROGRAMME — Publish and verify — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `blog-publish-verify`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `blog-publish-verify` in unit `BLOG-PROGRAMME`. It was produced by converter `bpmn@2` from source asset `01a25c36-3fb2-7ba8-abd9-d07d8b32c766` under authoring key `blog-programme-process-blog-publish-verify-v1`, with procedure id `01a25c36-4058-7ed7-b559-b323057051b3` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 9 steps of `blog-publish-verify` in sequence-flow order, from step 1 (`Render the article document`) to step 9 (`Probe the site chat`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Render the article document | computed | Render the article document |
| 2 | Review the rendered article | computed | Review the rendered article |
| 3 | Render the OG card | computed | Render the OG card |
| 4 | Publish: open one branch and one PR | computed | Publish: open one branch and one PR |
| 5 | Homepage dist rebuild | computed | Homepage dist rebuild |
| 6 | Dist rebuild green? | computed | Dist rebuild green? |
| 7 | Merge the one PR | computed | Merge the one PR |
| 8 | Verify pinned to the merge SHA | computed | Verify pinned to the merge SHA |
| 9 | Probe the site chat | computed | Probe the site chat |

## Links

- `derivation` → `process_application_realization`

The bullet above records the typed relationship for this process flow in unit `BLOG-PROGRAMME` for process key `blog-publish-verify`; it ties the instance to the named target, and it is the link carried by this artefact alongside the step table and the source BPMN document.

## Document

The source of record is the ingested BPMN document `processes/blog-publish-verify.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `blog-publish-verify` for unit `BLOG-PROGRAMME` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
