---
document_id: "01a27595-051c-72cd-940e-d378eadf7905"
version: 1
title: "Project Brief — S06 (retrospective, 2026-11-29)"
project: "S06"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:45:31.525639+00:00"
---

# Project brief — S06 Control Plane (retrospective, 2026-11-27)

## Outcome

S06 turns claims, runs, approvals, andon, comms and notifications into one durable control plane: one conditional UPDATE per claim with a monotonic claim_fence, one idempotent job row per period in place of fr's 14 timers, one approvals.decide path with required_decisions and decided_by_kind shared by web and Telegram, an andon_state singleton that pauses the poller and refuses runs.create, and one message plus N delivery rows per notification with a bounded retry. The record claims the slice built (meta.measured_status: built); the acceptance gate is not evidenced at the snapshot, and this rework records that rather than claiming a pass.

## Boundary

Out of scope: the signed mcp_server channel (S06a: HMAC, payloads, ±300 s), MCP tool surfacing (S10), project_request.timeout (S07), the UI (S12 screens only) and the audience screens (PENDING-S0). S06 must not fork a second claim path, a second approval decision path, a second event write path or a second delivery store; the plan's traps fix those refusals, and the signed transport stays S06a's.

## Reuse sources

- `SPEC.md` §4.5 and `02-source-map/20-fr.md` (fr `6f7c5097`) Workers, approvals/conveyor/admin/schedules: the 14 runOnce handlers, andon_state, wip_slot and engagement_deliveries, carried as job kinds.
- `02-source-map/10-agent-patterns.md` (agent `83b8de7e`) `lease.rs` and `provision/outbox.rs`: the conditional UPDATE … RETURNING 1, the lease_until plus lease_token pair and enqueue-in-tx, send-outside.
- `02-source-map/30-rm-planka-mcp-n8n.md` §1 `pm_projects`: `_is_fr_close`, with the fr-only close case not carried.
- S03 (card claim columns, run, approval, approval_decision, andon_state), S04 (ActionSpec derive, registry and invocation route), S05 (comment, cards.move and board SSE) and S02 (job, schedule, event, audit_event and SSE replay).

## Inception units

The project row records meta.measured_status: built, meta.plan_status: planned, meta.viability: rework, meta.tranche: 5 and issues #4 (open) and #604 (closed). The only publication attached to the project is the evidence page 01a1e687-0674-7371-902f-58c7376b113f (2026-11-16T22:42:53Z). No inception analysis or architecture design document exists for S06 in the snapshot; the nine decisions closed in plan §9 are the design record.

## Dependencies

- blocked-by: S03 — card claim columns, run, approval, approval_decision and andon_state.
- blocked-by: S04 — the ActionSpec derive, the registry and POST /api/actions/{name}/invocations.
- blocked-by: S05 — comment, cards.move and the board SSE the reply path reuses.
- blocks: S06a's signed mcp channel (approval callback), S07's project_request.timeout, S10's MCP tool surfacing and S12's run-queue and notification screens.

## Acceptance

The slice gate is the one in acceptance/programme/S06.toml and plan §7: (a) golden card-type×list path; (b) dual-control approval; (c) retry after a kill -9; (d) andon refusal and pause; (e) delivery retry to failed; (f) no timers, an empty setInterval scan; (g) human versus agent decided_by_kind. The commands are the six conveyor-api test binaries and four conveyor-server binaries in plan §7. No run is recorded at the snapshot, so the Phase-G level is non_conformant and the project stays active for the rework.

## Capabilities

The capabilities the slice declares are claim and lease, the run lifecycle, dual-control approvals, andon, comms and notifications, channel bindings and Telegram inbound, the control-plane SSE topics, scheduled job kinds and human/agent decision identity. Maturity at the snapshot: the record claims built, all nine capabilities are declared but unevidenced, and the channel and decision-identity capability also carries open issue #4.

## Plan

Held to `docs/plans/slices/S06-control-plane.md`; the plan frontmatter still reads status: planned and the project row echoes meta.plan_status: planned although meta.measured_status is built. Tranche 5 (01a1e9e0-fe45-77e0-993a-d571fecc5ec1) was authorised at 2026-11-28T21:46:39Z by review 01a2241f-e3dd-7079-b4c6-40cbed252f8b; the refinement cadence 01a22214-01a1-7e17-b901-c08d4b6964e4 records the WSJF inputs 9/13/8/6. This rework publishes the missing lifecycle set and keeps the project active until the gate runs.
