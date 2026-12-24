---
document_id: "01a275b0-be8b-73a4-acd8-8e9c0031db2e"
version: 1
title: "T17 — Tenant asset authoring lifecycle — step table"
project: "T17"
unit: "T17"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:32.086741+00:00"
---

# T17 — Tenant asset authoring lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `asset_authoring_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `asset_authoring_lifecycle` in unit `T17`. It was produced by converter `bpmn@1` from source asset `01a23a47-dbd4-7be7-a62c-0c33e65bd2d4` under authoring key `t17-process_flow-asset-authoring-lifecycle-v1`, with process id `01a23a47-dce5-7bee-abc4-8b7c96481fbf` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 12 steps of `asset_authoring_lifecycle` in sequence-flow order, from step 1 (`intake_the_brief`) to step 12 (`publish_the_catalogue_with_its_decisions`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | intake_the_brief | computed | intake_the_brief |
| 2 | draft_the_org_and_job_catalogue | computed | draft_the_org_and_job_catalogue |
| 3 | draft_linked_procedures_and_policies | computed | draft_linked_procedures_and_policies |
| 4 | check_the_draft_references | computed | check_the_draft_references |
| 5 | references_unpublished_asset | computed | references_unpublished_asset |
| 6 | refuse_the_dependency_and_name_the_asset | computed | refuse_the_dependency_and_name_the_asset |
| 7 | submit_the_catalogue_for_review | computed | submit_the_catalogue_for_review |
| 8 | review_decision_is_human | computed | review_decision_is_human |
| 9 | return_the_non_human_decision | computed | return_the_non_human_decision |
| 10 | catalogue_approved | computed | catalogue_approved |
| 11 | return_the_catalogue_with_its_findings | computed | return_the_catalogue_with_its_findings |
| 12 | publish_the_catalogue_with_its_decisions | computed | publish_the_catalogue_with_its_decisions |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `asset_authoring_lifecycle` in unit `T17`, produced by converter `bpmn@1` from source asset `01a23a47-dbd4-7be7-a62c-0c33e65bd2d4` under authoring key `t17-process_flow-asset-authoring-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/asset_authoring_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `asset_authoring_lifecycle` for unit `T17` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
