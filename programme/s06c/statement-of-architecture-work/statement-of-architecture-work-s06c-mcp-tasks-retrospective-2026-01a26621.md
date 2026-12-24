---
document_id: "01a26621-a422-72b6-8a92-a4c4d29efc11"
version: 1
title: "Statement of Architecture Work — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:03:51.176019+00:00"
---

# Statement of Architecture Work — S06c MCP Tasks (retrospective, 2026-11-28)

## Assignment

Deliver the architectural record for durable agent tasks: a client that declares the MCP task extension drives a long-running project — starting it, polling it, answering the approval it waits on and reading a terminal result — without a second store and without a service between the client and the conveyor. The assignment is retrospective: the product shipped on 2026-11-09 and this statement records the architecture it was built to.

## Scope

In scope: the Phase A–D artefact set, the task-to-run identity, the project-scoped `inputRequests` listing, the answer path through `approvals.decide`, and the two indexes migration 0023 adds. Out of scope: the agent's own task support against external MCP servers, decommissioning `mcp_server`, SSE or push delivery, a progress percentage, and any new table.

## Responsibilities

The programme architect authors the set under the standing delegation; the Architecture Board reviews it; the SRO is accountable for the agent interface; the MCP client author is the consumer whose conformance the contract is written against. The retrospective author is not the accepting role, so the separation of duties holds even though one session wrote the product record and this set.

## Acceptance criteria

The manifest's checks, each with its own target: exactly one task-capable action read from the compiled registry; the project-scoped `inputRequests`; the answer written as `approvals.decide`; a terminal result that never says `failed` on the wire; one `-32602` for every ownership failure; and the parity suite proving the task surface and the HTTP action agree.

## Contract

The delivery contract records the commitments this statement is accepted against: The delivery commits to the five requirements the Requirements Catalog states, each with its owning check in `acceptance/programme/S06c.toml`, and to the boundary the Statement of Architecture Work draws: no new table, no new service, no push channel and no progress percentage. The retrospective nature of the contract is declared rather than concealed. The review cites the published delegation, and the contract is live in the record before the close gate reads it.
