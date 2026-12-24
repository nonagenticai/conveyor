---
document_id: "01a275b0-c7be-7356-afeb-15f44b804662"
version: 1
title: "T15 — Tool authoring and BYO lifecycle — step table"
project: "T15"
unit: "T15"
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:59:33.542548+00:00"
---

# T15 — Tool authoring and BYO lifecycle — step table

## Metadata

- artefact type: `process_flow` (BPMN 2.0)
- process key: `tool_authoring_lifecycle`
- renderer: `none` — no BPMN-to-image renderer exists; the ingested XML and this table are the record

This instance is a `process_flow` (BPMN 2.0) artefact for process key `tool_authoring_lifecycle` in unit `T15`. It was produced by converter `bpmn@1` from source asset `01a23b8d-90c4-7e92-9453-ccd20a6ba5ba` under authoring key `t15-process_flow-tool-authoring-lifecycle-v1`, with process id `01a23b8d-90e1-7139-882d-326523463615` recorded on the instance. The fields above are the live metadata of the instance; the step table under Entries is the record of its flow, because the renderer is `none` and no BPMN-to-image renderer exists.

## Entries

The step table records the 15 steps of `tool_authoring_lifecycle` in sequence-flow order, from step 1 (`Import the source as a draft toolkit`) to step 15 (`A job calls the bound tool`). Each row gives the step number, the step name, its kind (`computed`, `gate`) and the action text, rendered from the ingested BPMN model in sequence-flow order.

| # | Step | Kind | Action text |
|---|---|---|---|
| 1 | Import the source as a draft toolkit | computed | Import the source as a draft toolkit |
| 2 | Validate schema, effect, egress and credential scope; replay the contract | computed | Validate schema, effect, egress and credential scope; replay the contract |
| 3 | Did validation and replay pass? | gate | Did validation and replay pass? |
| 4 | Refuse the draft and name the failed check | computed | Refuse the draft and name the failed check |
| 5 | Security review: a destructive tool needs a named approver | computed | Security review: a destructive tool needs a named approver |
| 6 | Does approval_policy require a person for tools.publish? | gate | Does approval_policy require a person for tools.publish? |
| 7 | Request the approval: approvals.request | computed | Request the approval: approvals.request |
| 8 | Publish the immutable toolkit@version | computed | Publish the immutable toolkit@version |
| 9 | A person other than the author decides: approvals.decide | computed | A person other than the author decides: approvals.decide |
| 10 | Is platform promotion sought? | gate | Is platform promotion sought? |
| 11 | Is the publication approved? | gate | Is the publication approved? |
| 12 | Open a kata/development request | computed | Open a kata/development request |
| 13 | Bind the toolkit with a ceiling and a credential alias | computed | Bind the toolkit with a ceiling and a credential alias |
| 14 | Return the draft with the decision | computed | Return the draft with the decision |
| 15 | A job calls the bound tool | computed | A job calls the bound tool |

## Links

No typed link row is recorded for this instance in the live body. The instance is a process flow for process key `tool_authoring_lifecycle` in unit `T15`, produced by converter `bpmn@1` from source asset `01a23b8d-90c4-7e92-9453-ccd20a6ba5ba` under authoring key `t15-process_flow-tool-authoring-lifecycle-v1`; its traceable references are those named in Metadata and the source BPMN document named under Document.

## Document

The source of record is the ingested BPMN document `processes/tool_authoring_lifecycle.bpmn` (the published `sop_source` governed asset) and the procedure derived from it; this table is a deterministic rendering of the steps in sequence-flow order.

It renders the steps of `tool_authoring_lifecycle` for unit `T15` in sequence-flow order from that BPMN source, so the table and the ingested XML together form the record.
