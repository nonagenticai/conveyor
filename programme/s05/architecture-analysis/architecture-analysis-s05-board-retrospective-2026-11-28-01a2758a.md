---
document_id: "01a2758a-be92-772a-8c77-0772d5049bb3"
version: 1
title: "Architecture Analysis — S05 Board (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:34:28.194210+00:00"
---

# Architecture Analysis — S05 Board (retrospective, 2026-11-28)

## Current state

Board delivery, the comment and membership stores, custom fields, webhooks, SSE, matrix moves, the export CLI and cursor projections. The data the design owns is catalogued in the Data Entity/Data Component Catalog: board-export/v1, board_membership, card_label, comment, custom_field, custom_field_value, event emitter, label, may_move, task, task_list, webhook.deliver, webhook_subscription.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 One foreign-key read: project_type.meta.matrix through may_move; D2 One comment table and one board_membership row; D3 The group is carried in two columns, never joined; D4 Emit from the event row through a job; D5 Every write is an action; D6 Numeric midpoints, append max+1024, board advisory lock; D7 Internal register names owned by S05; D8 A defined key-referenced export and generated fixtures. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- S05-R1: The six gate properties have no recorded run, so the built claim is unproven — The Phase-G review, the delivery contract and the evidence Gap all record that at the 2026-11-24 snapshot no review records a run of the six plan section 7 properties: replay fidelity, one winner, 1k load, webhook shape, SSE and no second store. The project row is closed with meta.measured_status built, but built is a record claim, not a gate pass, and acceptance/programme/S05.toml has 17 checks whose closed-on-red state is the reason this rework exists. Until the properties run at a rework head, the re-close rests on the record set and the accepted P0 exception that carries the out-of-sequence close.
- S05-R2: The plan frontmatter says planned while the project meta says built — The project brief's Plan section and the evidence Gap both record that the slice plan frontmatter still reads status: planned and the project meta echoes meta.plan_status: planned although meta.measured_status is built. The Phase-G review judges the record set and does not reconcile the two, so a reader can take an unaccepted plan for an accepted one; the re-close rests on the acceptance record, not on the plan.

## Dependency map

S03, S04 → S05. S05 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board; S04 delivery team. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['S03', 'S04'].
