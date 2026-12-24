---
document_id: "01a2758f-3396-74e7-88d0-04f3689d5dc7"
version: 1
title: "Data Entity/Data Component Catalog — T0 Model and contracts (Phase C)"
project: "T0"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:27.563162+00:00"
---

## Metadata

Retrospective data artefact for T0, authored 2026-11-26 from SPEC_V2 §4, §7 and §10.3 and the rework note. Phase c, plateau hld, kind catalog. The approved row it re-versions is 01a20243-b153-728c-b4b8-5cb0f270a3dd, whose document is 01a20243-be53-768a-b737-c8fddc3bae4b, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.

## Entries

The catalog carries eight rows. Industry and department hold the organisation spine; job_catalogue holds the position; job_release holds the immutable compiled release; job_binding joins the position, the release and the executor for one tenant. The decision-ladder types are declared here as the shape T2 will exercise. The Executor contract and served-spec.lock.json are data components rather than tables: the one is the internal seam, the other is the pinned action surface. Each row names its owner system and key fields so no entity is claimed by a second store.

## Links

The artefact carries two typed edges: Business Capability Map — T0 Model and contracts (Phase B) and Solution Concept Diagram — T0 Model and contracts (Phase A), both derivation. Every edge names another artefact this pack creates, so the set has no orphan, and the edges tie each row to the capability and the structure it serves.

## Document

Purpose: name the entities and data components of the organisation spine, the ladder types and the executor seam so the repository has one entity list. Scope: the rows and pinned components T0 owns. Each row is read from the spec's data-model table or the named source file, and a concept that belongs to T1, T2 or T13 is not claimed here.
