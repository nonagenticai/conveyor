---
document_id: "01a275b3-f67b-7224-9676-329c10853a4a"
version: 1
title: "Statement Of Intent — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE"
project: "S05"
unit: "artefact:S05:statement-of-intent:90f8861d7533b292"
category: "statement-of-intent"
published_at: "2026-12-14T18:01:48.518942+00:00"
---

# Statement Of Intent — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

## Intended use

S05 ships `project → board → list → card` plus its satellites on one action registry, one comment store, one membership model and one outbox, turning the 280-flow board↔project lookup into a foreign key. It provides the board, card cockpit and webhook surfaces S12 declares.

This statement is recorded on the live `statement_of_intent` contract `01a23f93-0daa-7c78-a4c3-cbf4c569c5e3` titled "Statement of Intent — S05" at phase `a`, version 2, for project `01a1d039-0d29-796d-967b-1e819a4dd40a`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:42:15.700985+00:00; the record was created at 2026-12-04T05:42:11.49417+00:00 and last updated at 2026-12-04T05:42:15.700985+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-c60d-710b-8461-d9a86ca181dd`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-c60d-710b-8461-d9a86ca181dd`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:15.700985+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S05 ships `project \u2192 board \u2192 list \u2192 card` plus its satellites on one action registry, one comment store, one membership model and one outbox, turning the 280-flow board\u2194project lookup into a foreign key. It provides the board, card cockpit and webhook surfaces S12 declares.",
        "Measures of effectiveness": "`docs/plans/slices/S05-board.md` \u00a77: replaying `tests/fixtures/board/v1-1000.json` (1,000 cards / 10 lists) through the real actions and re-exporting produces zero diffs; two clients moving one card with the same `If-Match` yield one 200 and one 412 carrying the current representation; `GET /api/boards/{id}/cards?limit=200` holds p95 \u2264120 ms at 20 rps and 1,000 cards page in \u2264500 ms; the webhook body is exactly `{event,data,prevData,user}` with register event names; SSE delivers live and replays; no `card_membership` or `attachment` table exists. Targets: `position`, `race_move`, `webhook_shape`, `sse_board`.",
        "Ownership": "S05 is the owning programme project and a fresh session is its executor. Every write is an action (S5-D2), the emitter owns each event name, and the project-type matrix in `catalogue_entry(kind='project_type').meta.matrix` is the only move authority."
      },
      "created_at": "2026-12-04T05:42:11.49417+00:00",
      "enacting_actions": [],
      "id": "01a23f93-0daa-7c78-a4c3-cbf4c569c5e3",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S05",
      "updated_at": "2026-12-04T05:42:15.700985+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S05 is the owning programme project and a fresh session is its executor. Every write is an action (S5-D2), the emitter owns each event name, and the project-type matrix in `catalogue_entry(kind='project_type').meta.matrix` is the only move authority.

Ownership of this intent is recorded against contract `01a23f93-0daa-7c78-a4c3-cbf4c569c5e3` ("Statement of Intent — S05", status `live`, phase `a`, version 2, project `01a1d039-0d29-796d-967b-1e819a4dd40a`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:42:15.700985+00:00; the record was created at 2026-12-04T05:42:11.49417+00:00 and updated at 2026-12-04T05:42:15.700985+00:00. The live meta gate for this record is `01a26900-c60d-710b-8461-d9a86ca181dd`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:15.700985+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S05 ships `project \u2192 board \u2192 list \u2192 card` plus its satellites on one action registry, one comment store, one membership model and one outbox, turning the 280-flow board\u2194project lookup into a foreign key. It provides the board, card cockpit and webhook surfaces S12 declares.",
        "Measures of effectiveness": "`docs/plans/slices/S05-board.md` \u00a77: replaying `tests/fixtures/board/v1-1000.json` (1,000 cards / 10 lists) through the real actions and re-exporting produces zero diffs; two clients moving one card with the same `If-Match` yield one 200 and one 412 carrying the current representation; `GET /api/boards/{id}/cards?limit=200` holds p95 \u2264120 ms at 20 rps and 1,000 cards page in \u2264500 ms; the webhook body is exactly `{event,data,prevData,user}` with register event names; SSE delivers live and replays; no `card_membership` or `attachment` table exists. Targets: `position`, `race_move`, `webhook_shape`, `sse_board`.",
        "Ownership": "S05 is the owning programme project and a fresh session is its executor. Every write is an action (S5-D2), the emitter owns each event name, and the project-type matrix in `catalogue_entry(kind='project_type').meta.matrix` is the only move authority."
      },
      "created_at": "2026-12-04T05:42:11.49417+00:00",
      "enacting_actions": [],
      "id": "01a23f93-0daa-7c78-a4c3-cbf4c569c5e3",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S05",
      "updated_at": "2026-12-04T05:42:15.700985+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S05-board.md` §7: replaying `tests/fixtures/board/v1-1000.json` (1,000 cards / 10 lists) through the real actions and re-exporting produces zero diffs; two clients moving one card with the same `If-Match` yield one 200 and one 412 carrying the current representation; `GET /api/boards/{id}/cards?limit=200` holds p95 ≤120 ms at 20 rps and 1,000 cards page in ≤500 ms; the webhook body is exactly `{event,data,prevData,user}` with register event names; SSE delivers live and replays; no `card_membership` or `attachment` table exists. Targets: `position`, `race_move`, `webhook_shape`, `sse_board`.

These measures are attached to the same contract `01a23f93-0daa-7c78-a4c3-cbf4c569c5e3` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-c60d-710b-8461-d9a86ca181dd`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:15.700985+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S05 ships `project \u2192 board \u2192 list \u2192 card` plus its satellites on one action registry, one comment store, one membership model and one outbox, turning the 280-flow board\u2194project lookup into a foreign key. It provides the board, card cockpit and webhook surfaces S12 declares.",
        "Measures of effectiveness": "`docs/plans/slices/S05-board.md` \u00a77: replaying `tests/fixtures/board/v1-1000.json` (1,000 cards / 10 lists) through the real actions and re-exporting produces zero diffs; two clients moving one card with the same `If-Match` yield one 200 and one 412 carrying the current representation; `GET /api/boards/{id}/cards?limit=200` holds p95 \u2264120 ms at 20 rps and 1,000 cards page in \u2264500 ms; the webhook body is exactly `{event,data,prevData,user}` with register event names; SSE delivers live and replays; no `card_membership` or `attachment` table exists. Targets: `position`, `race_move`, `webhook_shape`, `sse_board`.",
        "Ownership": "S05 is the owning programme project and a fresh session is its executor. Every write is an action (S5-D2), the emitter owns each event name, and the project-type matrix in `catalogue_entry(kind='project_type').meta.matrix` is the only move authority."
      },
      "created_at": "2026-12-04T05:42:11.49417+00:00",
      "enacting_actions": [],
      "id": "01a23f93-0daa-7c78-a4c3-cbf4c569c5e3",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d29-796d-967b-1e819a4dd40a",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S05",
      "updated_at": "2026-12-04T05:42:15.700985+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
