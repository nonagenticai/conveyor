---
document_id: "01a2758a-85ae-7140-9b51-3da74bb015de"
version: 1
title: "Solution Concept Diagram — S05 Board (Phase A)"
project: "S05"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:12.279617+00:00"
---

# Solution Concept Diagram — S05 Board (Phase A)

## Metadata

Type diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d29-796d-967b-1e819a4dd40a; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Fourteen rows: seven components (the schema, the store, the actions, the projections, the export CLI, the gate tests and the load script) and seven edges (matrix to may_move, event to SSE, event to the webhook job, comment to its actions, membership to its action, S03 to S05 and the S04 registry to the actions).

## Links

Derives from the slice plan §5 and §6; realizes the Phase A solution concept; reuses the S03 schema/matrix and the S04 registry.

## Document

The artefact sits under the slice plan; the named test binaries and the k6 script are its executable counterpart, and the plan's six gate properties are its acceptance.
