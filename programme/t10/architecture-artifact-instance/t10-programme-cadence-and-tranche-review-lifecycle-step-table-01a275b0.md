---
document_id: "01a275b0-c646-77e0-99f0-fd94a2d831c4"
version: 1
title: "T10 — Programme cadence and tranche-review lifecycle — step table"
project: "T10"
unit: "T10"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:32.781998+00:00"
---

# T10 — Programme cadence and tranche-review lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `programme_cadence_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `programme_cadence_lifecycle` in unit `T10`. It was produced by converter `bpmn@1` from source asset `01a23b66-102c-7cd2-bc8c-24062fcc9e79` under authoring key `t10-process_flow-programme-cadence-lifecycle-v1`, with process id `01a23b66-104e-7f7c-8193-61c59034eb76` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 15 steps of `programme_cadence_lifecycle` in sequence-flow order, from step 1 (`Refine and score the backlog: the four WSJF inputs on each deliverable`) to step 15 (`Measure the baseline, enact the transition and measure the post-transition`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Refine and score the backlog: the four WSJF inputs on each deliverable | computed | Refine and score the backlog: the four WSJF inputs on each deliverable |
| 2 | Draft cards in computed-score order within the WIP slots | computed | Draft cards in computed-score order within the WIP slots |
| 3 | Request the PI-plan approval | computed | Request the PI-plan approval |
| 4 | Plan approved? | gate | Plan approved? |
| 5 | Revise the plan; nothing materialises | computed | Revise the plan; nothing materialises |
| 6 | Materialise one card per drafted deliverable | computed | Materialise one card per drafted deliverable |
| 7 | Run the system demo: each completed deliverable exhibits typed evidence | computed | Run the system demo: each completed deliverable exhibits typed evidence |
| 8 | Typed evidence exhibited? | gate | Typed evidence exhibited? |
| 9 | Withhold the demo credit and return the deliverable | computed | Withhold the demo credit and return the deliverable |
| 10 | Run inspect and adapt; every finding becomes a lesson before close | computed | Run inspect and adapt; every finding becomes a lesson before close |
| 11 | Prepare the end-of-tranche review with baselines, benefit status and risk evidence | computed | Prepare the end-of-tranche review with baselines, benefit status and risk evidence |
| 12 | Baselines, benefit status and risk evidence present? | gate | Baselines, benefit status and risk evidence present? |
| 13 | Refuse the review and collect the missing evidence | computed | Refuse the review and collect the missing evidence |
| 14 | The sponsoring group decides continue, pause or stop | computed | The sponsoring group decides continue, pause or stop |
| 15 | Measure the baseline, enact the transition and measure the post-transition | computed | Measure the baseline, enact the transition and measure the post-transition |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `programme_cadence_lifecycle` in unit `T10`, produced by converter `bpmn@1` from source asset `01a23b66-102c-7cd2-bc8c-24062fcc9e79` under authoring key `t10-process_flow-programme-cadence-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/programme_cadence_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `programme_cadence_lifecycle` for unit `T10` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
