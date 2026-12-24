---
document_id: "01a2758d-3b89-7293-809b-7bce66655152"
version: 1
title: "T19 — Solution concept"
project: "T19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:45.876837+00:00"
---

# T19 — Solution concept

## Metadata

Type diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1; artefact 01a20cde-5f86-7720-9a16-36a964ef255d, status approved; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

The diagram flows from policy to record: meeting_type pins the rule and participation; the meeting card convenes one instance; the agenda item names exactly one approval; attendance and one live position per participant capture the deliberation; close_item writes the per-seat approval_decision rows and derives the outcome by arithmetic under the stricter policy; minutes are drafted from those rows; actions become cards and commitments become dependencies or cards. The human surfaces in the web room, Telegram and MCP write the same rows, so the record does not depend on the room.

## Links

Derives from SPEC_V2 §6.8 and D66, with the slice row at §12, and from docs/plans/T19-decision-forums.md §4. The live SoAW contract 01a20ce0-5183-776c-84bd-327f2301b19b and delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e bound the solution, and the acceptance gate is acceptance/programme/T19.toml.

## Document

The concept deliberately has one decision store: every decision is an approval_decision row on the linked approval, and meeting_position is rationale and commitment, never a second decision. A transcript, where a tenant attaches one, is evidence on the item and never a position. The LLM drafts the agenda wording, the pre-read pack and the minutes, but it does not select, decide, infer or mark attendance; observers never count toward the arithmetic.
