---
document_id: "01a27599-f723-713e-aa35-288a3d5426a3"
version: 1
title: "Inception Analysis — S06"
project: "S06"
unit: "S06"
category: "inception-analysis"
published_at: "2026-12-14T17:45:11.044815+00:00"
---

# Inception Analysis — S06

## Current state

S03 provides `card` (claim columns, `claim_fence`), `run`, `approval`, `approval_decision` and `andon_state`; S04 the action registry and invocation route; S05 `comment`, `cards.move` and the `board:{id}` SSE topic; S02 `job`, `schedule`, `event`, `audit_event` and SSE replay. The `audience`/`audience_member` pair was built by migration 0005 and dropped by 0011 after S00 day 2 measured zero usage — no `streams` node operation in any of the 348 flows, `fr.streams` 0 rows and no `/api/streams` route — so `messages.send` takes an explicit recipient list and its `audience_id` field is gone. S06 is the control plane over those primitives: claims, runs, approvals, andon, comms and notifications, with the signed MCP channel deferred to S06a.

## Reuse sources

SPEC §4.5 and `02-source-map/20-fr.md` (fr `6f7c5097` Workers, `approvals`, `conveyor`, `admin`, `schedules`): both signed directions, the fourteen `runOnce` handlers, `andon_state`, `wip_slot` and `engagement_deliveries` — the handlers become job kinds and the seam shape is carried, but the timers and HMAC are not (S06a owns the signed transport). `02-source-map/10-agent-patterns.md` (`agent@83b8de7e`) `lease.rs` and `provision/outbox.rs`: the conditional `UPDATE … RETURNING 1`, `lease_until` + `lease_token`, enqueue-in-tx/send-outside and the fence pair, not the per-process `owner()`. `30-rm-planka-mcp-n8n.md` §1 `pm_projects`: `_is_fr_close`, not the fr-only close case. The built slices supply the tables and routes: S03's domain rows, S04's registry, S05's move/SSE and S02's jobs/events.

## Build vs reuse

Build `0005_control_plane.sql` (the four surviving tables), seventeen actions, job kinds replacing eleven of fr's fourteen timers, the SSE topics `run:{id}`, `approval:{id}` and `tenant`, Telegram in/out and the andon gauge. The claim is one conditional `UPDATE` (`claim_fence` monotonic, the `If-Match` version bound as `$5`, zero rows means not granted); dual control is `required_decisions` with a unique `(approval_id, approver_id)`; first-response-counts closes the delivery set but not a gate requiring more decisions. Reuse the existing approval primitive end to end: Telegram inbound resolves `(chat_id, topic_id) → channel_binding → tenant → sender` and calls the same `approvals.decide`/`cards.comment` as the web, with no per-channel decision path. Out of scope: S06a's signed MCP channel, MCP tool surfacing (S10), `project_request.timeout` (S07) and the UI screens (S12).

## Risks

- **Expiry delivering after close**: decision and expiry race on `WHERE status='pending'`. First check: the loser re-reads status in-transaction and emits nothing.
- **Delivery granularity**: one row per recipient, not per message, or "delivered once" is only a convention. First check: a two-recipient send produces two `delivery` rows.
- **Andon tied to the process**: state is a row and the gauge scrapes from the worker, with `absent()` an alarm. First check: `conveyor_andon_engaged == 1` and the dead-exporter alarm.
- **Non-idempotent handlers**: handlers are idempotent on `(kind, dedupe_key)` and the index covers `pending`/`running` only. First check: a killed run re-enqueues and a `dead` job never blocks.
- **Claim version versus renew**: an unrelated `cards.update` bumps the version, so renew re-checks `claim_fence`, not version. First check: the same-assignee renew succeeds and a stranger at the current version is refused.
- **Retention**: delivery retention prunes terminal states only. First check: the 30-day prune leaves `pending`/`sent` untouched.
- **Timer regression**: `rg -n 'setInterval' crates apps` must be empty; three fr timers (`analytics-rollup`, `signup-onboarding-tick`, `workflows-cache`) are deleted, not ported.

Sources: docs/plans/slices/S06-control-plane.md
