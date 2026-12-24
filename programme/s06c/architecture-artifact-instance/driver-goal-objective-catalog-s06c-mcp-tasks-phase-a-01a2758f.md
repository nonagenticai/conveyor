---
document_id: "01a2758f-9465-722a-bfb3-4d2474ecd4f6"
version: 1
title: "Driver/Goal/Objective Catalog — S06c MCP Tasks (Phase A)"
project: "S06c"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:00.117543+00:00"
---

# Driver/Goal/Objective Catalog — S06c MCP Tasks (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06c; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Three drivers. A long-running project must survive a client that disconnects — a call that blocks for a day is not a task, it is a stuck socket. A project waiting on a human must be answerable without a second channel — the approval already exists and polling it is enough. And the estate must not grow a second store — the run table already holds the lifecycle, so a task table would duplicate a fact.

## Links

Derives from `docs/plans/slices/S06c-mcp-tasks.md` §1 and §9; feeds the Requirements Catalog, which turns each driver into a checkable requirement; depends on the Stakeholder Map for ownership. The third driver is the one that constrains the other two: it rules out the obvious design, which is a tasks table with its own state machine.

## Document

The catalogue records why the task protocol was adopted rather than a bespoke polling endpoint, and why the reuse constraint is architectural rather than stylistic. A reader who treats the missing table as an omission will propose adding one; the catalogue is the place that explains why that proposal would duplicate the run lifecycle.
