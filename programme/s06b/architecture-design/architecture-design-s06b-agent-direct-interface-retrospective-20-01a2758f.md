---
document_id: "01a2758f-0205-7125-920a-23476c4d8205"
version: 1
title: "Architecture Design — S06b Agent Direct Interface (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:36:29.012981+00:00"
---

# Architecture Design — S06b Agent Direct Interface (retrospective, 2026-11-29)
## Context and boundary

In scope are `_meta.operation` on every registered tool, the licence introspection in `crates/auth/src/machine.rs` with its 60-second capped cache and fail-closed rule, `Principal.kind` across human, agent and service, `approvals.request` over `insert_approval_tx`, and the end-to-end `/mcp` session in `crates/api/tests/mcp_agent.rs`. Out of scope are the `fr` toolkit, MCP tasks (S06c), the copilot surface (S10) and any signed HMAC channel (S06a, superseded).

The boundary is the member's own product surface and the record rows this rework writes; no other project's files are touched.

## Aggregates, tables and actions

The design is the delivered one: the member's product surfaces named in the SoAW, the register and WBS rows the factory writes, and the actions the acceptance manifest exercises. The WBS deliverable is "The conveyor's own /mcp as the agent interface — one wire, one principal, attributable decisions".

## Decisions

S06b delivers the conveyor's own `/mcp` as the agent interface: every tool carries `_meta.operation`; a licence bearer resolves a machine principal under the fail-closed introspection rule; `approvals.request` opens a standalone approval with a NULL run_id; and the three `actor_kind` sites read the principal so a decision is attributable. The project also records the one thing it does not deliver — the deployed agent-app task — as S14's gate.

The Phase-G review level is `compliant`: This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The 2026-11-09 build was measured and re-read at the 2026-11-27 snapshot: the tool key is on every tool, the machine principal is resolved from a licence bearer with the fail-closed cache, `approvals.request` opens a standalone approval, and the three attribution sites read the principal. No contemporaneous lifecycle review or contract e…

## Acceptance

The gate is one real agent task over `/mcp`: create a project, read its progress, open and answer an approval, close the project, with `decided_by_kind='agent'` recorded, no `nonagenticai_mcp_server` component in the path, and no `X-MCP-Binding` header. The local proof is `crates/api/tests/mcp_agent.rs::one_licence_principal_task_creates_reads_decides_and_closes`; the deployed agent-app run is S14's gate and is recorded as deferred.

## Architecture artefacts

- Stakeholder Map — S06b Agent Interface (Phase A)
- Driver/Goal/Objective Catalog — S06b Agent Interface (Phase A)
- Requirements Catalog — S06b Agent Interface (Phase A)
- Solution Concept Diagram — S06b Agent Interface (Phase A)
- Business Capability Map — S06b Agent Interface (Phase B)
- Data Entity/Data Component Catalog — S06b Agent Interface (Phase C)
- Technology Standards Catalog — S06b Agent Interface (Phase D)
