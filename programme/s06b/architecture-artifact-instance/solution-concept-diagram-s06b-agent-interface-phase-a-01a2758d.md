---
document_id: "01a2758d-1869-701e-b469-7a555603eef0"
version: 1
title: "Solution Concept Diagram — S06b Agent Interface (Phase A)"
project: "S06b"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:28.070335+00:00"
---

# Solution Concept Diagram — S06b Agent Interface (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S06b; tranche 6; retrospective under the standing delegation. The diagram is textual: the record's artefact action carries entries, so the nodes and edges are enumerated rather than drawn.

## Entries

Eight nodes and edges: the agent app over rmcp, the /mcp surface and its scoped registry, the actions and their store writers, the licences service on the request path, the agent membership, the retired S06a channel, and the polling fallback. The entries name each node's contract and its refusal behaviour.

## Links

Derives from the requirements and realizes them on one wire. The source is `docs/plans/slices/S06b-agent-direct-interface.md` §5, whose deliverable list is the component map, and `crates/actions/src/mcp.rs`, whose tool shape carries the operation key the diagram shows.

## Document

The diagram is published as an architecture-artifact-instance by the rework factory. It deliberately shows the absence of the signed channel as a node: the plan's trap 7 warns later sessions that S06a text is superseded, so a reader of the diagram sees the seam rather than reconstructing it.
