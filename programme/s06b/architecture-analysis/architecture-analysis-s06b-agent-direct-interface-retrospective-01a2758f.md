---
document_id: "01a2758f-01e5-728c-b422-822d4e26f74d"
version: 1
title: "Architecture Analysis — S06b Agent Direct Interface (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:36:30.614920+00:00"
---

# Architecture Analysis — S06b Agent Direct Interface (retrospective, 2026-11-29)
## Current state

In scope are `_meta.operation` on every registered tool, the licence introspection in `crates/auth/src/machine.rs` with its 60-second capped cache and fail-closed rule, `Principal.kind` across human, agent and service, `approvals.request` over `insert_approval_tx`, and the end-to-end `/mcp` session in `crates/api/tests/mcp_agent.rs`. Out of scope are the `fr` toolkit, MCP tasks (S06c), the copilot surface (S10) and any signed HMAC channel (S06a, superseded).

## Options considered

1. Record the delivered architecture as it stands and close the artefact gap through the standard's authored set (chosen; the retrospective's purpose).
2. Rebuild the member to a fresh design (refused: the product is delivered and its tests are the evidence).
3. Defer the artefact set to a later tranche (refused: the standard binds the close).

## Risks

- S06b-R1 — The deployed agent-app task is S14's gate, so the consumer path is proven locally only
- S06b-R2 — Licence introspection is on the request path, so a licences outage refuses every machine call

## Dependency map

- S06b-D1 — S06b depends on S04, S05 and S06
- S06b-D2 — S06b blocks S10's copilot surface and S14's deployed task

The map is read from the member's register rows; the factory writes them before the close is attempted.
