---
document_id: "01a275b0-93de-7428-a128-22fb55d7c9d5"
version: 1
title: "T19F — Decision-forum process flow — step table"
project: "T19F"
unit: "T19F"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:20.433165+00:00"
---

# T19F — Decision-forum process flow — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `t19f_decision_forum`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `t19f_decision_forum` in unit `T19F`. It was produced by converter `bpmn@1` from source asset `01a2305b-170d-7352-a8ae-ac75f63cb2e0` under authoring key `t19f-process_flow-v1`, with process id `01a2305b-1812-733b-b7bf-1292b7999074` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 6 steps of `t19f_decision_forum` in sequence-flow order, from step 1 (`adopt_the_agenda`) to step 6 (`publish_the_minutes`). Each row gives the step number, the step name, its kind (`computed`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | adopt_the_agenda | computed | adopt_the_agenda |
| 2 | record_each_position | computed | record_each_position |
| 3 | quorum_met | computed | quorum_met |
| 4 | defer_the_item_inquorate | computed | defer_the_item_inquorate |
| 5 | close_the_item_with_dissent | computed | close_the_item_with_dissent |
| 6 | publish_the_minutes | computed | publish_the_minutes |

## Links

- `realization` → `business_use_case`

The bullet above records the typed relationship for this process flow in unit `T19F` for process key `t19f_decision_forum`; it ties the instance to the named target, and it is the link carried by this artefact alongside the step table and the source BPMN document.

## Document

The source of record is the ingested BPMN document `processes/decision_forum.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `t19f_decision_forum` for unit `T19F` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
