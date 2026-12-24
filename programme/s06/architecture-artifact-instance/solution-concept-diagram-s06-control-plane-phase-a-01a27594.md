---
document_id: "01a27594-d3ff-7247-8d75-5a52aacca09b"
version: 1
title: "Solution Concept Diagram — S06 Control Plane (Phase A)"
project: "S06"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:45:10.623020+00:00"
---

# Solution Concept Diagram — S06 Control Plane (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d2a-7007-bcd8-29bb24f36b54; tranche 5; retrospective under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.

## Entries

Fifteen rows: nine components (the schema, the domain transitions, the store, the 17 actions, the channel module, the API and worker, the job runner and the two test packages) and six edges (card to claim, run to execute/reap, approval to decide/expire, message to delivery.send, event to SSE and pg_notify, and the S03/S04/S05/S02 primitives into S06).

## Links

Derives from the slice plan §5 and §6; realizes the Phase A solution concept for the control plane; reuses the S03 schema and claim columns, the S04 registry, the S05 comment and move actions and the S02 job, event and SSE primitives.

## Document

The artefact sits under the slice plan; the named test binaries are its executable counterpart, and the plan's seven gate properties are its acceptance. The snapshot records no run of those binaries, so the diagram describes the declared solution and not a demonstrated one.
