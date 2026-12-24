---
document_id: "01a2758f-db06-74eb-9fd6-93abcf74d5d8"
version: 1
title: "Architecture Analysis — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:37:13.577761+00:00"
---

# Architecture Analysis — S06c MCP Tasks (retrospective, 2026-11-28)

## Current state

Before the task protocol the conveyor already owned the primitives a long-running request needs: the run state machine (S06), the approval gate (S05/S06) and the `/mcp` transport (S04). What did not exist was a protocol answer to the client that asked: a `projects.execute` call ran synchronously in the caller's HTTP request, so a client that disconnected lost the ability to follow the run without re-deriving state from the run table. A durable execution existed; a durable *task contract* did not.

## Options considered

Three options were weighed. (a) A task service with its own store and queue: rejected — it duplicates the run record, adds a Python service to the path and gives the operator two places to look. (b) Map the run to the protocol task and let the existing actions serve it: chosen — the run id becomes the task id, polling reads the run, and an answer routes through `approvals.decide`. (c) Client-side extension only: rejected — it would define a private contract no server enforces.

## Risks

The risk register carries the three that survive the choice: the one-live-run property rests on a partial unique index that does not deduplicate nulls, so a check-then-insert in application code could create two live executions; the reaper must skip project executions, or a long-poll task is failed by housekeeping; and the terminal wire must never say `failed` because of check ordering. Each has a named owning check in the manifest.

## Dependency map

S04 supplies the action registry and the `/mcp` transport; S05 the project and card actions; S06 the run and approval state machines and the events the task surface reads; S06b the licence principal and tool list that authenticate the client. No dependency sits outside a closed tranche, and none is a service outside this repository.
