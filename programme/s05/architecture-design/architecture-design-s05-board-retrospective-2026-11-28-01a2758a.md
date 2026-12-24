---
document_id: "01a2758a-bf1b-72fa-89af-6c8cb95e25da"
version: 1
title: "Architecture Design — S05 Board (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:34:29.462048+00:00"
---

# Architecture Design — S05 Board (retrospective, 2026-11-28)

## Context and boundary

The board slice of the plan: the nine tables (board_membership, label, card_label, comment, task_list, task, custom_field, custom_field_value, webhook_subscription), the 39 actions, the read projections and cursors, the SSE topics `board:{id}` and the resolved `card:{id}`, the webhook emitter and its `webhook.deliver` job, and the key-referenced `board-export/v1` CLI. Out of scope: attachments and card-level memberships, claims/assignee/stopwatch writes (S06), webhook delivery rows as actions, and the UI (S12).

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: board-export/v1, board_membership, card_label, comment, custom_field, custom_field_value, event emitter, label, may_move, task, task_list, webhook.deliver, webhook_subscription. The actions and read projections are the ones the Requirements Catalog scores (R1 Property (a) replay fidelity, R2 Property (b) one winner, R3 Property (c) 1k load, R4 Property (d) webhook shape, R5 Property (e) SSE, R6 Property (f) no second store), and every write is an action rather than a bespoke route.

## Decisions

- D1 One foreign-key read: project_type.meta.matrix through may_move
- D2 One comment table and one board_membership row
- D3 The group is carried in two columns, never joined
- D4 Emit from the event row through a job
- D5 Every write is an action
- D6 Numeric midpoints, append max+1024, board advisory lock
- D7 Internal register names owned by S05
- D8 A defined key-referenced export and generated fixtures

## Acceptance

Replay a board export, win a two-client race and survive the 1k-card load — zero deltas on 1,000 cards, one 200 and one 412 with the current representation, p95 ≤ 120 ms at 20 rps, the exact webhook shape, SSE within 200 ms, and no second store. The instrument is `acceptance/programme/S05.toml`; the expected state is `active`.

## Architecture artefacts

Stakeholder Map — S05 Board (Phase A); Driver/Goal/Objective Catalog — S05 Board (Phase A); Requirements Catalog — S05 Board (Phase A); Solution Concept Diagram — S05 Board (Phase A); Business Capability Map — S05 Board (Phase B); Data Entity/Data Component Catalog — S05 Board (Phase C); Technology Standards Catalog — S05 Board (Phase D)
