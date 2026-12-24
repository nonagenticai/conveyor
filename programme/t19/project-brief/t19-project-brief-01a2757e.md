---
document_id: "01a2757e-9590-7114-933d-45ab181a9d9e"
version: 1
title: "T19 — Project brief"
project: "T19"
unit: "T19"
category: "project-brief"
published_at: "2026-12-14T17:04:57.953452+00:00"
---

# Project brief — T19 Decision forums (meetings) (retrospective, 2026-11-24)

## Outcome

T19 makes the meeting the organisation's decision forum over the four existing primitives rather than a fifth unit: a meeting is a card, its agenda items resolve existing approvals, participants record typed positions, and `close_item` derives each item's outcome by arithmetic over one `approval_decision` row per qualifying seat under the stricter of the meeting type's rule and the approval's policy. After the slice the record shows who decided, for which department, with what conditions, dissent and commitments, and minutes are a chaired governed asset, without a chat system or a second decision store.

## Boundary

Out of scope: any chat, transcript store or AV product; a calendar dependency (an ICS feed is a read of attendance); an LLM that selects items, decides, infers a position or marks attendance; a second decision store; a rebuild of the approval primitive beyond the participant extension; a rebuild of T9's board or T10's cadence; the T18 UI lane; and ArchiMate-style rendering of minutes. The slice must not fork the approval, card, governed-asset or dependency primitives, and it must not let a position row stand in for a decision.

## Reuse sources

- SPEC_V2 §6.8 (Meetings — the decision forum), the T19 row at §12 and decision D66, with the gate at `acceptance/programme/T19.toml`.
- The slice plan `docs/plans/T19-decision-forums.md`: its D1–D8 deliverables, §6 data model and §7 actions.
- The existing approval and approval_decision primitives with the P4 conflict exclusion; the card and its DoD; the run and governed-asset standards; the event and job outbox.
- T9's `governance_body` and T10's `programme_cadence` as declared consumers, not rebuilt here.
- The SvelteKit console with `apps/web/e2e/meetings.spec.ts`, the MCP agent front end and the Telegram surface.

## Inception units

The project row 01a20c80-b9b8-7214-abc6-f2c4f75a1fc1 records T19 in tranche 4 with ADM phase G, capability plateau and track v2. Its meta names plan `docs/SPEC_V2.md#12` (draft), depends_on T1, T2, T3 and P0, expected outputs `project-brief` and `evidence`, and measured_status built; issue #605 carried the plan and programme artefacts and issue #606 carried the slice, and both are CLOSED at the snapshot. The seven Phase A–D artefacts are approved and the two contracts are live with conformant reviews.

## Dependencies

T19 depends on T1, T2 and T3 for the typed primitives the meeting references — the approval and its decision rows, the card, the governed asset and the dependency edge — and on P0 for the acceptance and ledger discipline. Its tranche-4 row 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce was authorised at 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The T9 governance_body and T10 programme_cadence bindings are follow-up integration units, not dependencies of this slice.

## Acceptance

The gate in `acceptance/programme/T19.toml` requires the meeting-as-card-plus-typed-record shape, one approval per deciding item, one position per qualifying seat, per-seat approval_decision rows with `via='meeting'`, the stricter-wins arithmetic including quorum, required departments, dual control, evidence and the P4 exclusion, an observer never counting, `inquorate` deferral on a missing required department, no close without an outcome, and no transcript or chat treated as a decision. The eight suites `meetings_policy`, `meetings_agenda`, `meetings_attendance`, `meetings_decision`, `meetings_outcomes`, `meetings_human_seat`, `meetings_metering` and `meetings_console`, plus `meetings.spec.ts`, are the declared checks; the snapshot records no rework-time run, and this pack does not claim one.

## Capabilities

The slice delivers convened forums with versioned policy, an agenda derived from L0 queries plus explicit additions, attendance for job bindings and human seats, one live typed position per participant per item, the decision arithmetic and the closed outcome set, commitments as dependencies or cards, actions as cards, minutes as a governed asset, human participation live in the web room or asynchronously over web, Telegram and MCP, participant-hours metering, the never-decided forum flag, and the `/meetings` console destination.

## Plan

The plan of record is `docs/plans/T19-decision-forums.md`, whose D1–D8 deliverables cover policy and convening, the agenda query, attendance and quorum, the outcome arithmetic, outcomes and minutes, the human seat across surfaces, metering and retirement, and the console. This retrospective authors the governance record around that plan; it changes no code and re-runs no suite, and it records the retrospective re-close dated 2026-11-24, consistent with the row's `status: closed` and the CLOSED linked issues #605 and #606.
