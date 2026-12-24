---
document_id: "01a2758f-a0e2-751c-9ab4-22ef7eb994fb"
version: 1
title: "Business Capability Map — S06c MCP Tasks (Phase B)"
project: "S06c"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:00.900338+00:00"
---

# Business Capability Map — S06c MCP Tasks (Phase B)

## Metadata

Type diagram; phase B; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06c; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Two capabilities. Durable execution lets a client start a project and stop listening without losing the work. Deferred answer lets a project block on a human and be resolved through the same protocol that started it. Both are exposed through `/mcp` and both reuse the run and approval state machines; neither adds a surface.

## Links

Derives from the Solution Concept Diagram and the Requirements Catalog; feeds the Data Entity and Technology Standards catalogs. The capability view is the client author's: what can a task-capable client do that a plain tool caller cannot, and the answer is start-and-leave plus answer-later.

## Document

The map is deliberately two capabilities rather than four. A progress percentage, a push channel and a cancellation verb all look like capabilities and are out of scope by the slice plan; recording them as capabilities would invite a later session to build them under this project's name.
