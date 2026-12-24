---
document_id: "01a2758f-3278-743f-8dd7-c2c12eb12b95"
version: 1
title: "Solution Concept Diagram — T0 Model and contracts (Phase A)"
project: "T0"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:24.950933+00:00"
---

## Metadata

Retrospective diagram artefact for T0, authored 2026-11-26 from SPEC_V2 §4 and §10 and the rework note. Phase a, plateau psa, kind diagram. The approved row it re-versions is 01a2021b-0621-701c-bc44-cc7f3b80e429, whose document is 01a2021b-11b8-70ae-ba49-b720c4f5c327, published 2026-11-22. The owner is the programme architect (conveyor-e2e) under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14; the Architecture Board reviews.

## Entries

The diagram reads top down. An industry holds ordered departments; a department holds positions in job_catalogue; a position compiles into an immutable job_release; a tenant-scoped job_binding pins one release's hash and snapshot and names its executor; a card names the binding and a run records the binding and the resolved release. The Executor seam sits behind the binding with two live kinds and an open slug, and the action registry serves the operation surface that served-spec.lock.json pins. The decision-ladder types are shown beside the spine because T0 declares their shape.

## Links

The artefact carries one typed edge: Requirements Catalog — T0 Model and contracts (Phase A) as realization. Every edge names another artefact this pack creates, so the set has no orphan, and the edge records that the diagram realises the eight requirements.

## Document

Purpose: show how a position becomes a pinned binding and a run, and where the executor seam and the action registry sit. Scope: the organisation spine, the release and binding chain, the Executor seam and the action-contract registry. It is a retrospective rendering of the structures the code and the spec carry, not a proposed design.
