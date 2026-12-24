---
document_id: "01a26618-025f-7383-b2fd-75658c2c05c0"
version: 1
title: "Statement of Architecture Work — S05 Board (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T17:59:25.667985+00:00"
---

# Statement of Architecture Work — S05 Board (retrospective, 2026-11-28)

## Assignment

Rework the V1 slice S05 (SPEC §8 S5) by the reconstituted TOGAF/MSP lifecycle: produce and publish the seven mandatory Phase A–D artefacts, the charter and the delivery contract, take the scope baseline with the one WBS deliverable, record the Phase-G compliance review, publish the expected outputs (`project-brief`, `evidence`) and the closure review, and re-close through the acceptance instrument.

## Scope

the board slice of the plan: the nine tables (board_membership, label, card_label, comment, task_list, task, custom_field, custom_field_value, webhook_subscription), the 39 actions, the read projections and cursors, the SSE topics `board:{id}` and the resolved `card:{id}`, the webhook emitter and its `webhook.deliver` job, and the key-referenced `board-export/v1` CLI. Out of scope: attachments and card-level memberships, claims/assignee/stopwatch writes (S06), webhook delivery rows as actions, and the UI (S12).

## Responsibilities

The accountable parties named by the pack are approver: conveyor-approver; architecture board: conveyor-architecture-board; programme architect: conveyor-e2e. The Architecture Board approves this Statement and the delivery contract; the programme architect owns the record and the Phase-G review; the conveyor-approver decides the gates under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Acceptance criteria

The slice gate in `acceptance/programme/S05.toml` and plan §7: (a) replay fidelity — 1,000 cards/10 lists, `admin diff` prints zero deltas; (b) one winner — two clients with the same `If-Match` get one 200 and one 412 carrying the current representation, `version` +1; (c) 1k load — `GET /api/boards/{id}/cards?limit=200` p95 ≤ 120 ms at 20 rps, 1,000 cards in five pages ≤ 500 ms; (d) webhook shape — `{event,data,prevData,user}` exactly, `event` the internal register type and `data.list_id`/`prevData.list_id` the lanes; (e) SSE — a second client on `board:{id}` gets `card.moved` ≤ 200 ms live and on replay; (f) no second store — one `comment`, one `board_membership`, no `card_membership`, no `attachment`. The instrument is `acceptance/programme/S05.toml`; the closure gate is decided by an approver other than its requester. The snapshot records no Phase-G review of these properties; this rework records that gap rather than claiming a pass.

## Contract

The delivery contract for S05 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `compliant`. At the 2026-11-24 snapshot S05 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, its compliant Phase-G level is recorded through the rework, and the close gate is d
