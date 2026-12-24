---
document_id: "01a27585-a3bc-767f-ac78-67e2c1dead85"
version: 1
title: "Statement of Architecture Work — T19 Decision forums (meetings) (retrospective, 2026-11-28)"
project: "T19"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:38:32.895599+00:00"
---

# Statement of Architecture Work — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Assignment

Author the retrospective Phase-A contract for T19 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14: reconstruct and publish the seven mandatory Phase A–D artefacts, this Statement of Architecture Work, the delivery contract and the single WBS deliverable; record the Phase-G review; publish the `project-brief` and `evidence` outputs; and record the retrospective re-close dated 2026-11-24. The work does not re-run acceptance; the close rests on the snapshot record and on the CLOSED linked issues #605 and #606.

## Scope

The decision-forums slice of SPEC_V2 §12 and §6.8: the five tables `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance` and `meeting_position`; the actions `meetings.schedule|open|invite|respond|agenda_add|position|defer|close_item|close|minutes_publish|list|get`; the `approval_decision` rows written with `via='meeting'`; the decision rules `unanimous | majority | chair` over quorum and required departments; the closed outcome set `decision | commitment | action | information | deferred`; commitments as project dependencies or cards; actions as cards; minutes as a chaired `governed_asset(kind='minutes')`; the human seat, including the owner, live and asynchronous over the web room, Telegram and MCP; participant-hours metering and the never-decided forum flag; the `/meetings` console and `meetings.spec.ts`. Out of scope: any chat, transcript store or AV product, a calendar dependency, an LLM that selects items, decides, infers a position or marks attendance, a second decision store, a rebuild of T9's board or T10's cadence, and the T18 UI shell.

## Responsibilities

The programme architect (conveyor-e2e) authors the artefacts and contracts; the Architecture Board (conveyor-architecture-board) reviews the architecture set and the SoAW; conveyor-approver decides the Phase-G contract reviews and the compliance verdict; the chair of each meeting owns the agenda, the minutes publish gate and each item's close; job bindings and human `app_user` seats record their own positions, conditions and commitments; the owner holds an ordinary seat and may participate live or asynchronously. No role may select agenda items by judgement, infer a position, mark attendance or waive evidence.

## Acceptance criteria

The gate in `acceptance/programme/T19.toml`: a meeting is a card plus a typed record; an agenda item that decides names exactly one approval; each qualifying seat records one position and `close_item` writes one `approval_decision` per seat with `via='meeting'`; the item outcome derives by arithmetic over those rows under the stricter of the meeting type's rule and the approval's policy, including quorum, required departments, dual control, evidence and the P4 conflict exclusion; an observer never counts; a quorum miss defers with reason `inquorate`; an item with no outcome cannot close; and no transcript or chat is a decision. The eight meetings suites and the web room spec pass at the delivered head. The snapshot records no rework-time execution of this instrument, and this pack records that limit rather than claiming a fresh pass.

## Contract

The delivery contract for T19 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The SoAW 01a20ce0-5183-776c-84bd-327f2301b19b and the delivery contract 01a20cea-91bb-77f4-a880-044c90bb5f0e are live, and the two contract reviews 01a20ceb-5316-7ea3-95df-001bd0b15560 and 01a20ceb-66b2-75a4-ac9f-6ceae8ab187d are recorded conformant, both decided by conveyor-approver on 2026-11-24 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The retrospective re-close of 202
