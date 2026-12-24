---
document_id: "01a2758f-e2b9-7229-ba48-d85c17f7365a"
version: 1
title: "Architecture Design — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "architecture-design"
published_at: "2026-12-14T17:37:13.604848+00:00"
---

# Architecture Design — S06c MCP Tasks (retrospective, 2026-11-28)

## Context and boundary

The design adds a protocol surface over the conveyor's existing execution boundary: an MCP client that declares `io.modelcontextprotocol/tasks` drives a project as a task. In scope are the wire behaviour of `projects.execute`/`tasks.get`/`tasks.update`, the task identity, and the terminal result. Out of scope are the client library, the model loop and any storage of its own.

## Aggregates, tables and actions

No new table and no new aggregate: the run row is the task, the approval row is its input request, and the events the run already emits are the task's state transitions. The actions are `projects.execute` (start, returning `resultType: "task"`), `tasks/get` (poll the run through the same read path) and `tasks/update` (answer an input request via `approvals.decide`). Exactly one action is task-capable, which the compiled registry enforces.

## Decisions

The run id is the task id; a terminal run exposes one result with `isError` on failure; ownership failures return one code regardless of which check caught them; and the task surface reuses the approval gate rather than inventing an input channel. The retrospective record keeps these as the implemented decisions, not as options.

## Acceptance

The manifest's seventeen checks accept the design: the round trip through `/mcp` with a waiting approval, the single task-capable action in the compiled registry, the project-scoped `inputRequests`, the terminal result, the closure set and the artefact standard. The contract suite `crates/actions/tests/mcp_tasks_contract.rs` and the live suite `crates/api/tests/mcp_tasks.rs` are the executing half.

## Architecture artefacts

The seven Phase A–D artefacts sit in the pack and the record: the Stakeholder Map, the Driver/Goal/Objective Catalog, the Requirements Catalog and the Solution Concept Diagram at Phase A; the Business Capability Map at Phase B; the Data Entity/Data Component Catalog at Phase C; and the Technology Standards Catalog at Phase D. The Architecture Artefact Index documents their titles and edges.
