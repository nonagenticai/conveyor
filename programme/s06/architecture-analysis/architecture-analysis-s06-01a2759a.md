---
document_id: "01a2759a-26b1-751d-81d7-9b36acb4e6f7"
version: 1
title: "Architecture Analysis — S06"
project: "S06"
unit: "S06"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:24.192159+00:00"
---

# Architecture Analysis — S06

## Current state

At S06's start the platform had S03's `card` claim columns and `claim_fence`, `run`, `approval`, `approval_decision` and `andon_state`; S04's registry and invocation route; S05's `comment`, `cards.move` and `board:{id}` SSE; and S02's `job`, `schedule`, `event`, `audit_event` and SSE replay. The slice turns claims, runs, approvals, andon and notifications into one control plane: one conditional `UPDATE` per claim, one `job` row per period, and one `message` plus N `delivery` rows per notification, with 17 actions and the six §2.6 tables. The gate is a golden card-type × list path, dual-control approval and retry, with the worker-level proofs in the server package after the 2026-11-21 correction. Andon exposes `conveyor_andon_engaged{tenant_id}` and `conveyor_andon_engaged_at_seconds` from the worker's scrape path so a dead exporter alarms rather than falls silent.

## Options considered

Claim stays on the card row with a monotonic `claim_fence` as the ABA witness, rather than a separate claim table, and a blocked claimant enqueues a deduped `card.claim` job rather than writing a waiter row. Run liveness is the driving job's `lease_until`, with no `run.heartbeat_at`, and a reaped run retries at `attempt+1`. Approval expiry runs at 60 s rather than 900 s, and first-response-counts closes the delivery set, not the gate, so a `required_decisions > 1` approval stays pending after one response. Andon pauses the poller and refuses `runs.create` rather than scaling replicas; the three fr timers `analytics-rollup`, `signup-onboarding-tick` and `workflows-cache` are deleted, and the zero-use `audience`/`audience_member` tables leave `messages.send` with an explicit recipient list only.

## Risks

Approval expiry must not deliver after close: decision and expiry race on `WHERE status='pending'` and the loser emits nothing, so status is re-read in transaction. A delivery row exists per recipient, not per message, or "delivered once" is only a convention. Andon state must be a row scraped by the worker, never a process holding the cord, and its gauge is exported with an `absent()` alarm so a dead exporter is an alarm. Handlers are idempotent on `(kind, dedupe_key)` with the partial index covering `pending`/`running`, so a dead job never blocks re-enqueue. The claim's expected version is the request's `If-Match` bound as `$5`, never a body field, and `cards.renew`/`cards.release` check the fence rather than the version because an unrelated update bumps the version.

## Dependency map

`depends_on: [S03, S04, S05]`, and S02 supplies the job, schedule, event, audit and SSE machinery underneath. Downstream, S06a's signed mcp channel depends on S06 — the gate proves the direction by driving `approvals.decide` with a seeded agent principal — while S07 owns `project_request.timeout`, S10 surfaces MCP tools, S12 renders the run queue, and S14 alarms on `conveyor_andon_engaged == 1` and `absent()`. The 17 actions emit 17 events into the existing event/SSE path, so the edge is S02/S03 → S06 → S06a/S10/S12/S14, with the `audience` UI left PENDING-S0.

Sources: docs/plans/slices/S06-control-plane.md
