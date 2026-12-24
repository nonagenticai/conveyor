---
document_id: "01a2758d-5c67-7474-bb09-eb22f9b2fb86"
version: 1
title: "Solution Concept Diagram — S10 Copilot / AG-UI (Phase A)"
project: "S10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:39.225491+00:00"
---

# Solution Concept Diagram — S10 Copilot / AG-UI (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S10; tranche 6; retrospective under the standing delegation. The diagram is textual: the record's artefact action carries entries, so the nodes and edges are enumerated rather than drawn.

## Entries

Twelve nodes and edges: the web chat routes, the action projection, the S04 `/mcp` transport, the turn runner, the external `completions.create` action, the registry and its invocation path, the proposal, the execution claim, the two conversation tables, the outbox and SSE, the AG-UI serializer, and the two scheduled sweeps. The entries name each node's module, its contract and its refusal behaviour; the proposal node records the sealed input and the per-turn unique index.

## Links

Derives from the requirements and realizes them on one wire. The source is `docs/plans/slices/S10-copilot-ag-ui.md` section 5 and the modules named in the entries: `crates/actions/src/agent_surface.rs`, `crates/api/src/copilot/turns.rs`, `crates/api/src/copilot/proposal.rs`, `crates/api/src/copilot/agui.rs`, `crates/store/src/copilot.rs` and `migrations/0018_copilot.sql`.

## Document

The diagram is published as an architecture-artifact-instance by the rework factory. It deliberately shows the chat transport as a route with the declared exemption, because S10-D6 is the reason the coverage gate does not demand an action for streaming; a reader sees the seam rather than reconstructing it from the plan.
