---
document_id: "01a2758f-a0b0-7057-b206-4885a605732d"
version: 1
title: "Solution Concept Diagram — S06c MCP Tasks (Phase A)"
project: "S06c"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:01.743689+00:00"
---

# Solution Concept Diagram — S06c MCP Tasks (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06c; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

The concept is an identity, not a component: the task id is the run id. `projects.execute` opens a run and returns its id as a task. `tasks/get` reads that run and translates its pending approvals into `inputRequests`. `tasks/update` writes an `approvals.decide` against the same run. A terminal run is a terminal task, and `failed` is carried on the wire as a completed result with `isError`.

## Links

Realizes the Requirements Catalog; depends on the Business Capability Map and the Data Entity catalog; reuses the run state machine, the approval state machine and the `/mcp` transport the platform already ships. The diagram is prose because the artefact store holds text bodies; an image would be a second, unchecked source.

## Document

The concept deliberately adds no component. A reader looking for a task service will not find one, and that absence is the design: the identity between task and run is what makes the state machine, the reaper and the approval path work unchanged. The two partial indexes migration 0023 adds are the only new schema.
