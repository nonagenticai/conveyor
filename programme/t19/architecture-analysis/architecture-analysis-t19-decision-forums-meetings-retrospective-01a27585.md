---
document_id: "01a27585-a45e-75a0-accd-548066463393"
version: 1
title: "Architecture Analysis — T19 Decision forums (meetings) (retrospective, 2026-11-28)"
project: "T19"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:38:33.131360+00:00"
---

# Architecture Analysis — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Current state

The slice's capability map is the state of record; the live row is `closed` at version 2. The data the design owns is catalogued in the Data Entity/Data Component Catalog: the pack's data catalogue.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 An approval row records a decision but not the trade-offs, conditions, dissent and commitments around it; D2 High-level programme, architecture, analysis and project work is decided between departments and needs their participation on the record; G1 Meetings become the decision forum over the four existing primitives, never a fifth unit and never a chat; G2 Each decision is arithmetic over typed positions and the linked approval's policy, not a summary written after the fact; O1 Close_item writes one approval_decision per qualifying seat with via='meeting' on every deciding item; O2 An item whose required department is absent defers with reason inquorate and cannot be decided; O3 A change of decision rule or participation is a new meeting_type version, never an edit of a pinned version; O4 The owner decides one item live in the web room and one asynchronously over MCP, both recorded via='meeting'. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- T19-R1: The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven — The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.
- T19-R2: A meeting_position row could be read as a decision, creating the second decision store R-12 forbids — The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.

## Dependency map

T1, T2, T3, P0 → T19. T19 supplies: Sponsoring group; Architecture Board; Meeting chair; Job bindings by department; Human app_user seats including the owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T2', 'T3', 'P0'].
