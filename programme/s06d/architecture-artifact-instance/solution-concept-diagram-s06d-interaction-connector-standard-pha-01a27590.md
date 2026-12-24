---
document_id: "01a27590-feaf-7773-840e-f4cbb72cc66d"
version: 1
title: "Solution Concept Diagram — S06d Interaction Connector Standard (Phase A)"
project: "S06d"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:04.862964+00:00"
---

# Solution Concept Diagram — S06d Interaction Connector Standard (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06d; tranche 8; retrospective under the standing delegation. The diagram is textual: the record's artefact action carries entries, so nodes and edges are enumerated rather than drawn.

## Entries

Eight nodes and edges: the interaction apps, the binding row, the adapter, the shared command grammar, the invoke path with Authority::Channel, the multicast dispatcher, the first-response close and the policy surface. Each entry names the node's contract, and the adapter entry records that it authenticates but never authorizes.

## Links

Derives from the Requirements Catalog and realizes R-1 to R-7 on one wire; the source is the plan's §2 table and §4 code map, whose route and module list is the component map. The Authority::Channel node is the seam that keeps a channel to the grant set it could actually invoke.

## Document

The diagram is published as an architecture-artifact-instance by the rework factory. It deliberately shows the factory boundary: the platform adapter parses, the core authorizes, dispatches, retries and closes, so a reader sees where per-kind code is allowed to exist and where it is forbidden.
