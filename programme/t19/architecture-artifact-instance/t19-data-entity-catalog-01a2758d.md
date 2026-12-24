---
document_id: "01a2758d-56f7-7537-a469-460a101b7b33"
version: 1
title: "T19 — Data entity catalog"
project: "T19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:50.568293+00:00"
---

# T19 — Data entity catalog

## Metadata

Type catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1; artefact 01a20cde-adbf-7626-9b2b-58faf7164755, status approved; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten entities carry the model. The five new tables own the forum policy, the convened card, the agenda, the attendance and the typed positions. The remaining rows are references the slice must not duplicate: the existing approval and its approval_decision rows, the card that the meeting is or an action becomes, the project_dependency a commitment may become, and the governed_asset that holds minutes. The catalog names the keys that give each table its identity, including the (tenant_id, key, version) uniqueness of meeting_type and the one-live-meeting-per-slot constraint on meeting.

## Links

Derives from SPEC_V2 §6.8's row table and from docs/plans/T19-decision-forums.md §6 (data model), with the migration ledgers and the participant extension recorded there. The acceptance gate is acceptance/programme/T19.toml, and the live delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e carries compliance.

## Document

The catalog's central rule is that meeting_position is not a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. A meeting can therefore never lower an approval's dual control, waive its evidence or bypass the P4 conflict exclusion; the decision arithmetic applies the meeting's rule first and the approval's policy second, and the stricter result wins. No transcript, chat or messages table exists, and none may be added under this slice.
