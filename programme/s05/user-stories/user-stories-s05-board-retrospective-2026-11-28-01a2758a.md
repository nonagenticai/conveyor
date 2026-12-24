---
document_id: "01a2758a-9502-76d8-94f3-5f5dc3f7da37"
version: 1
title: "User stories — S05 Board (retrospective, 2026-11-28)"
project: "S05"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:34:14.855605+00:00"
---

# User stories — S05 Board (retrospective, 2026-11-28)

## Personas

The slice's Stakeholder Map names: Sponsoring group — tranche-4 authorisation, the accepted P0 exception and the re-close decision (engagement: decide); SRO — accountable for the board capability and the tranche's outcome (engagement: accountable); Programme architect (conveyor-e2e) — owns the board slice, the Phase A–D set and the export/import design (engagement: responsible); Architecture Board — approves the Phase A–D set and the delivery contract (engagement: approve); S04 delivery team — supplies the ActionSpec registry the 39 board actions register through (engagement: consult). The live row is `closed` at version 7; the instrument each story is proved through is `acceptance/programme/S05.toml`.

## Stories

- As the Sponsoring group, I want one foreign-key read: project_type.meta.matrix through may_move, removing the driver: 280 board↔project lookup flows duplicated across board surfaces.
- As the SRO, I want one comment table and one board_membership row, removing the driver: multiple comment and membership stores across Planka and fr.
- As the Programme architect (conveyor-e2e), I want the group is carried in two columns, never joined, removing the driver: custom-field group entity sprawl.
- As the Architecture Board, I want emit from the event row through a job, removing the driver: a synchronous webhook POST couples a mutation to a third party.
- As the S04 delivery team, I want every write is an action, removing the driver: a second write path would bypass audit, idempotency and webhooks.
- As the S06 control plane, I want numeric midpoints, append max+1024, board advisory lock, removing the driver: floating-point positions drift after repeated midpoint inserts.
- As the S12 UI team, I want internal register names owned by S05, removing the driver: event-name drift between the internal register and Planka camelCase.
- As the Planka and fr source analysts, I want a defined key-referenced export and generated fixtures, removing the driver: the live Planka database holds five test cards and cannot be gate evidence.

## Scenarios

S1 R1 A 1,000-card export re-imports with zero deltas — acceptance: the four CLI subcommands; `conveyor admin diff board <fixture> <re-export>` prints zero deltas over 1,000 cards and 10 lists covering cards, lists, positions, labels, comments, tasks and field values; fixtures tests/fixtures/board/v1-recording.json and v1-1000.json replay through the real actions, never SQL (plan §5, §7).
S2 R2 Concurrent moves on one If-Match leave one winner — acceptance: two clients move one card with the same If-Match: one 200, one 412 carrying the current representation; version rises by one; crates/api/tests/race_move.rs (plan §7).
S3 R3 The card page holds p95 ≤ 120 ms at 20 rps — acceptance: k6 tests/load/board.js at 20 rps for 60 s on GET /api/boards/{id}/cards?limit=200 with authorization Bearer dev:alice; p95 ≤ 120 ms; 1,000 cards in five pages ≤ 500 ms; no sort in Rust; EXPLAIN asserts the index (plan §5, §7).
S4 R4 The emitted body is the register event with *Out payloads — acceptance: exactly {event,data,prevData,user}; event is card.moved; data.list_id is the new lane and prevData.list_id the old; crates/api/tests/webhook_shape.rs; Planka cardUpdate/listId spelling is absent (plan §7).
S5 R5 A second client sees the move live and on replay — acceptance: a second client on board:{id} receives card.moved ≤ 200 ms after the mover's 200, live and with Last-Event-ID replay; crates/api/tests/sse_board.rs; 200 events per topic replay and a 15 s keepalive (plan §5, §7).
S6 R6 One comment and one membership table; no attachments — acceptance: the catalog read returns no card_membership and no attachment tables; exactly one comment and one board_membership table exist (plan §7 clause f).
S7 R7 0004_board.sql owns the schema and FORCE RLS — acceptance: migrations/0004_board.sql creates exactly board_membership, label, card_label, comment, task_list, task, custom_field, custom_field_value and webhook_subscription with the §2.5 FKs and indexes, ENABLE and FORCE RLS and the tenant policy; migrate twice (plan §6).
S8 R8 Every write is a registered action writing one event row — acceptance: each action is registered through the S04 ActionSpec derive and served at POST /api/actions/{name}/invocations; the 39 action names and 15 event types match plan §5; each action test asserts event_count = 1 (plan §5, §8 trap 5).
S9 R9 The client reads boards, cards, comments and webhooks without writes — acceptance: GET /api/projects[/{id}], /api/boards/{id} (no cards), /api/boards/{id}/cards?cursor=&limit= (max 200), /api/boards/{id}/webhooks and /api/cards/{id}[/comments]; cursor pagination only (plan §5).
S10 R10 A subscription is created once, tested and selected by event — acceptance: webhooks.create returns the secret once; webhooks.test returns WebhookDeliveryOut; events[] and excluded_events[] select the subscription; the deliver job reads the event row and sends the Bearer secret (plan §5).
 The plan of record is `docs/plans/slices/S05-board.md`; the gate sentence is: replay a board export, win a two-client race and survive the 1k-card load — zero deltas on 1,000 cards, one 200 and one 412 with the current representation, p95 ≤ 120 ms at 20 rps, the exact webhook shape, SSE within 200 ms, and no second store

## Verify

`python3 scripts/verify-project.py --project S05 --snapshot <snap>/data` runs the 15 gate checks; `docs/evidence/rework/S05.json` is the receipt it writes. The pack's facts are checked offline by `scripts/rework-content-check.py --project S05`; the live record is the snapshot the receipt cites.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a223e7-afdd-74fe-a7cf-112ddf8c16e7.html`.

## Notes

- Scope: the stories of S05 — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
