---
document_id: "01a2758f-ffd0-76a0-b8d7-1498b57c110e"
version: 1
title: "Project Brief — S06c (retrospective, 2026-11-29)"
project: "S06c"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:37:16.480703+00:00"
---

# Project Brief — S06c MCP Tasks (retrospective, 2026-11-28)

## Outcome

An MCP client that declares the task extension drives a long-running project as a durable task: it calls `projects.execute`, receives a task, polls `tasks/get` through a project waiting on an approval, answers with `tasks/update` and reads a terminal result — with no Python service in the path and no new table.

## Boundary

S06c owns the task mapping over `/mcp`. It does not own the agent's client-side task support against external MCP servers, the decommissioning of `mcp_server`, SSE or push delivery, a progress percentage, or any new table.

## Reuse sources

The rmcp 3.9.0 transport and the action registry (S04); the `app_user(kind='agent')` bearer (S06b); the `run`, `approval` and `approval_decision` tables with the `runs.*` and `approvals.list|decide` actions (S06); and the `runs.cancel` state machine. Migration 0023 adds two indexes and nothing else.

## Inception units

Four: the Phase A set (stakeholders, drivers, requirements, concept), the Phase B capability map, the Phase C data entities and the Phase D standards. Each is one authored artefact in this pack.

## Dependencies

S04 supplies the registry and transport, S05 the project and card actions, S06 the run and approval state machines, and S06b the licence principal. S13 populates the task status message; the agent's own task support is a separate plan.

## Acceptance

`acceptance/programme/S06c.toml` at the pinned snapshot. The gate is the task round trip through a project that waits on an approval, and the compiled-registry assertion is the one that cannot be faked by a serialised flag.

## Capabilities

Two: durable execution (start a project and stop listening) and deferred answer (resolve a blocked project through the same protocol). Both reuse the run and approval state machines; neither adds a surface.

## Plan

The work is complete and the record is being supplied retrospectively. The operative order was migration, contract, surface, parity; the remaining work is none in this project, and the push and percentage requests are new units rather than defects here.
