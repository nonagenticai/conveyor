---
document_id: "01a2758f-1949-72c2-9711-1c38c8837959"
version: 1
title: "Inception Analysis — S10 Copilot / AG-UI (retrospective, 2026-11-29)"
project: "S10"
unit: ""
category: "inception-analysis"
published_at: "2026-12-14T17:36:42.955223+00:00"
---

# Inception Analysis — S10 Copilot / AG-UI (retrospective, 2026-11-29)
## Current state

The architecture work assigns S10 the copilot's one action surface: project the S04 registry by principal, turn a destructive tool call into an S06 approval, run the conversation as two tables and an event stream, and keep model access outside the conveyor. This statement governs the retrospective record of work built in the S10 slice and re-read at the 2026-11-27 snapshot.

The record's own issue register: S10-I1 — The record was closed with no charter, baseline, contract, artefact set or Phase-G review; S10-I2 — The slice plan's deliverable paths have drifted from the tree; S10-I3 — The agent-surface module header contradicts the suite on the omitted-call refusal.

## Reuse sources

The member is reworked from its authored pack: the SoAW, seven Phase A–D artefacts, charter, delivery contract, registers and Phase-G review already on this lane. Its product claims rest on the suites the review names (This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface…).

## Build vs reuse

Build nothing new: the retrospective records the capability the member already delivered and the governance rows it lacked (S10-D1 keeps the surface a query over `ActionSpec`, so no second registry or tool table exists. S10-D2 makes a proposal an approval created through S06's `insert_approval_tx`, with one pending proposal per turn enforced by the partial unique index on `(tenant_id, meta->>'turn_id')`. S10-D3 makes exe…). Reuse the slice plan, the acceptance manifest and the existing product tests; the rework writes the record, not a second implementation.

## Risks

- S10-R1 — The model boundary is external, so a router outage stops every turn
- S10-R2 — Exactly-once execution depends on the claim lease and the idempotency key together
- S10-R3 — A sealed proposal input depends on the tenant key being available at execution
- S10-R4 — The AG-UI adapter's live consumer is not proven by the golden-frame suite
