# Architecture Design — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Context and boundary

The decision-forums slice of SPEC_V2 §12 and §6.8: the five tables `meeting_type`, `meeting`, `meeting_agenda_item`, `meeting_attendance` and `meeting_position`; the actions `meetings.schedule|open|invite|respond|agenda_add|position|defer|close_item|close|minutes_publish|list|get`; the `approval_decision` rows written with `via='meeting'`; the decision rules `unanimous | majority | chair` over quorum and required departments; the closed outcome set `decision | commitment | action | information | deferred`; commitments as project dependencies or cards; actions as cards; minutes as a chaired `governed_asset(kind='minutes')`; the human seat, including the owner, live and asynchronous over the web room, Telegram and MCP; participant-hours metering and the never-decided forum flag; the `/meetings` console and `meetings.spec.ts`. Out of scope: any chat, transcript store or AV product, a calendar dependency, an LLM that selects items, decides, infers a position or marks attendance, a second decision store, a rebuild of T9's board or T10's cadence, and the T18 UI shell.

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: the pack's data catalogue. The actions and read projections are the ones the Requirements Catalog scores (R-01, R-02, R-03, R-04, R-05, R-06), and every write is an action rather than a bespoke route.

## Decisions

- D1 An approval row records a decision but not the trade-offs, conditions, dissent and commitments around it
- D2 High-level programme, architecture, analysis and project work is decided between departments and needs their participation on the record
- G1 Meetings become the decision forum over the four existing primitives, never a fifth unit and never a chat
- G2 Each decision is arithmetic over typed positions and the linked approval's policy, not a summary written after the fact
- O1 Close_item writes one approval_decision per qualifying seat with via='meeting' on every deciding item
- O2 An item whose required department is absent defers with reason inquorate and cannot be decided
- O3 A change of decision rule or participation is a new meeting_type version, never an edit of a pinned version
- O4 The owner decides one item live in the web room and one asynchronously over MCP, both recorded via='meeting'

## Acceptance

The meeting is a card plus a typed record: an agenda item that decides names one approval, each qualifying seat records one position, close_item derives the item's outcome by arithmetic over the positions and the linked approval's stricter policy (quorum, required departments, dual control, evidence, conflict exclusion), an observer never counts, a human who requested the gate is always excluded (P4), a quorum miss defers with reason inquorate, an item with no outcome cannot close, and no transcript or chat is a decision; the eight meetings suites and the web room spec pass. The instrument is `acceptance/programme/T19.toml`; the expected state is `closed`.

## Architecture artefacts

T19 — Stakeholder map; T19 — Drivers, goals and objectives; T19 — Requirements catalog; T19 — Solution concept; T19 — Business capability map; T19 — Data entity catalog; T19 — Technology standards
