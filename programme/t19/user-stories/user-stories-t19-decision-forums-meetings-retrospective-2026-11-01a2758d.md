---
document_id: "01a2758d-61ac-72d7-a9f5-2272d590acc8"
version: 1
title: "User stories — T19 Decision forums (meetings) (retrospective, 2026-11-28)"
project: "T19"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:38:00.508740+00:00"
---

# User stories — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation and the decision to keep the slice in the rework queue (engagement: decide); Architecture Board — reviews the SoAW and the architecture set; a standing decision forum over its own meeting_type (engagement: approve); Meeting chair — owns the agenda, the minutes publish gate and the close of every item (engagement: accountable); Job bindings by department — state positions, conditions and commitments for their seat (engagement: participate); Human app_user seats including the owner — live room participation and asynchronous decisions over web, Telegram and MCP (engagement: participate). The live row is `closed` at version 2; the instrument each story is proved through is `acceptance/programme/T19.toml`.

## Stories

- As the Sponsoring group, I want an approval row records a decision but not the trade-offs, conditions, dissent and commitments around it, removing the driver: D1.
- As the Architecture Board, I want high-level programme, architecture, analysis and project work is decided between departments and needs their participation on the record, removing the driver: D2.
- As the Meeting chair, I want meetings become the decision forum over the four existing primitives, never a fifth unit and never a chat, removing the driver: G1.
- As the Job bindings by department, I want each decision is arithmetic over typed positions and the linked approval's policy, not a summary written after the fact, removing the driver: G2.
- As the Human app_user seats including the owner, I want close_item writes one approval_decision per qualifying seat with via='meeting' on every deciding item, removing the driver: O1.
- As the Programme manager, I want an item whose required department is absent defers with reason inquorate and cannot be decided, removing the driver: O2.
- As the Auditors, I want a change of decision rule or participation is a new meeting_type version, never an edit of a pinned version, removing the driver: O3.
- As the T18 console and agent front ends, I want the owner decides one item live in the web room and one asynchronously over MCP, both recorded via='meeting', removing the driver: O4.

## Scenarios

S1 R-01 meeting_type is a tenant-scoped, versioned policy row: agenda_sources, required_participation, quorum, decision_rule (unanimous|majority|chair), evidence_minimum, decision_window, timebox and allowed_outcomes; a version is immutable once a meeting pins it — acceptance: the gate check.
S2 R-02 a meeting is a card owned by its chair under WIP limits and DoD, with one live instance per cadence slot (uq_meeting_live) — acceptance: the gate check.
S3 R-03 the agenda is an L0 query over agenda_sources plus explicit meetings.agenda_add actions; a deciding item names exactly one approval with its evidence — acceptance: the gate check.
S4 R-04 attendance covers job_binding and app_user seats (chair, member, presenter, observer, delegate) with department, invitation and response state; delegation only where the type allows — acceptance: the gate check.
S5 R-05 one live position per participant per item: stance (approve|approve_with_conditions|reject|abstain|request_evidence), rationale, conditions, optional commitment, surface and time; immutable once the item closes — acceptance: the gate check.
S6 R-06 close_item derives the outcome by arithmetic: meeting rule and quorum first, then the approval's policy; the stricter wins; observers never count; a conflict-excluded participant is excluded by P4; a tie defers — acceptance: the gate check.
S7 R-07 the closed outcome set is decision|commitment|action|information|deferred; commitments become project dependencies or cards and actions become cards — acceptance: the gate check.
S8 R-08 minutes are a governed_asset(kind='minutes') drafted from the typed rows and published behind the chair's gate; dissent is kept verbatim and every action becomes a card — acceptance: the gate check.
S9 R-09 a human, including the owner, holds an ordinary seat and participates live in the room or asynchronously over web, Telegram or MCP; the first decision across surfaces is recorded once and via records the surface — acceptance: the gate check.
S10 R-10 participant-hours derive from attendance and duration as the third D52 metering source; a meeting_type with no decision over a cycle is flagged for retirement — acceptance: the gate check.
 The plan of record is `docs/SPEC_V2.md#12`; the gate sentence is: the meeting is a card plus a typed record: an agenda item that decides names one approval, each qualifying seat records one position, close_item derives the item's outcome by arithmetic over the positions and the linked approval's stricter policy (quorum, required departments, dual control, evidence, conflict exclusion), an observer never counts, a human who requested the gate is always excluded (P4), a quorum miss defers with reason inquorate, an item with no outcome cannot close, and no transcript or chat is a decision; the eight meetings suites and the web room spec pass

## Verify

`python3 scripts/verify-project.py --project T19 --snapshot <snap>/data` runs the 17 gate checks; `docs/evidence/rework/T19.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project T19`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #605 — T19-0: plan and programme artefacts for decision forums (meetings)
  - #606 — T19: decision forums — meetings as the decision forum
  - #650 — T19 close-out: the live gate, the closure review and the published programme record
- This document's published page: `docs/design/docs/output-01a22408-64a5-7728-aa0e-d865577622a7.html`.

## Notes

- Scope: the stories of T19 — Decision forums (meetings); the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
