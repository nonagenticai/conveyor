# Statement Of Intent — Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
