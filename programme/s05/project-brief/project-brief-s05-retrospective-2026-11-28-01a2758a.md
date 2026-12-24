---
document_id: "01a2758a-c656-77d4-8d90-082407c6c050"
version: 1
title: "Project Brief — S05 (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:34:30.559470+00:00"
---

# Project brief — S05 Board (retrospective, 2026-11-24)

## Outcome

S05 is the board slice: `project → board → list → card` plus labels, comments, tasks, custom fields, board membership and webhook subscriptions, on one action registry, one comment store, one membership model and one outbox, so that the 280 board↔project lookup flows become one foreign-key read through the project_type matrix and `domain::board::may_move`. The record claims the slice built (`meta.measured_status: built`); the acceptance gate is not evidenced at the snapshot, and this rework records that rather than claiming a pass.

## Boundary

Out of scope: attachments and card-level memberships (never a table, route or action), claims, assignee and stopwatch writes (S06), webhook delivery rows as actions (they are jobs), and the UI (S12). S05 must not create a second comment store, a second membership model or a second write path; the plan's traps fix the refusals.

## Reuse sources

- `kanban/docs/openapi.json` 2.0.0-rc.4 (67 paths): Card, List, Board, Label, Comment, Task*, CustomField*, BoardMembership and Webhook field shapes.
- The live `kanban` schema inventory (33 tables): columns, FKs and indexes; never row data as evidence.
- `30-rm-planka-mcp-n8n.md` §2: the identity correction and the `{event,data,prevData,user}` envelope; event names and comma-separated `events`.
- `20-fr.md` cards, kanban, decompositions and projects: the board surface and the comment/member consolidation.
- `40-live-state.md`: 4 boards, 12 lists, 5 cards, 3 webhooks and 0 tasks; the live DB is a test-data warning, not evidence.
- S03 (the nine-base tables and `may_move`), S04 (ActionSpec derive, registry and served spec) and S02 (event, job, audit_event and SSE replay).

## Inception units

The project row records `meta.measured_status: built`, `meta.plan_status: planned`, `meta.issues: []` and `meta.viability: rework`. The only publication attached to the project is the evidence page 01a1e686-f3ec-70d9-92f9-7dd6daef0c0f (2026-11-16T22:42:48Z). No inception analysis or architecture design document exists for S05 in the snapshot; the plan's decisions S5-D1 to S5-D8 are the design record.

## Dependencies

- blocked-by: S03 — project, board, list, card, card_type and catalogue_entry, `domain::board::may_move` and `card.version`.
- blocked-by: S04 — the ActionSpec derive, the registry and `POST /api/actions/{name}/invocations` with the OpenAPI and MCP projection.
- blocked-by: S02 — event, job, audit_event and `/api/events` SSE with `Last-Event-ID` replay.
- blocks: S12's declared board and card-cockpit surface; S06's control-plane writes over the board (claims).

## Acceptance

The slice gate: replay a board export, win a two-client race and survive the 1k-card load. The six properties are (a) replay fidelity — 1,000 cards/10 lists with zero deltas; (b) one winner — one 200 and one 412 with the current representation; (c) 1k load — p95 ≤ 120 ms at 20 rps, 1,000 cards in five pages ≤ 500 ms; (d) webhook shape — `{event,data,prevData,user}` exactly; (e) SSE — `card.moved` ≤ 200 ms live and on replay; (f) no second store. The commands are the four CLI subcommands, the k6 script and the four test binaries in plan §7. The instrument is `acceptance/programme/S05.toml`.

## Capabilities

The capabilities the slice declares are board delivery; one comment store; one membership model; custom fields as board data; the webhook emitter; the SSE topics; matrix-governed moves; the export/import/diff CLI; and cursor read projections. Maturity at the snapshot: the record claims built, eight capabilities are declared but unevidenced, and the matrix move is inherited from S03. The Phase-G level is non_conformant because the gate is not evidenced.

## Plan

Held to `docs/plans/slices/S05-board.md`; the plan frontmatter still reads `status: planned` and the project row echoes `meta.plan_status: planned` although `meta.measured_status` is `built`. The project closed at 2026-11-21T01:05:43Z in an unauthorised tranche; tranche 4 was authorised at 2026-11-24T17:04:34Z; the tranche-4 refinement cadence 01a202a2-2705-7392-a2d1-03ca2b3a174e records the WSJF inputs 10/8/10/5. This rework publishes the missing lifecycle set and re-closes on the P0 checks.
