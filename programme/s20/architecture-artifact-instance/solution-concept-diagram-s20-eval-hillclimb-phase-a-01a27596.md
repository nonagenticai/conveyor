---
document_id: "01a27596-d80e-735a-8c63-183a161cf169"
version: 1
title: "Solution Concept Diagram — S20 Eval Hillclimb (Phase A)"
project: "S20"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:51.602312+00:00"
---

# Solution Concept Diagram — S20 Eval Hillclimb (Phase A)

## Metadata

Type diagram; phase A; plateau psa; version 1; status draft; owner the programme architect; reviewer the Architecture Board; review date 2026-11-28; project S20; tranche 9; retrospective under the standing delegation. The diagram is textual: the record's artefact action carries entries, so nodes and edges are enumerated rather than drawn.

## Entries

Nine nodes and edges: the caller, the eval_climb state, the round row on S19's existing tick, the plan sign-off, the optional per-round approval, the comparison against S17's exact McNemar, the stall-triage payload, the regrade path and the screen declared for S12. Each entry names the node's contract, and the round row records that a round adds no job kind.

## Links

Derives from the Requirements Catalog and realizes R-1 to R-8 on one wire; the source is the plan's §5 action table and §6 build order, whose route, module and event list is the component map. The eval_climb node is the seam that keeps the climb's goal and budget separate from the round it then runs.

## Document

The diagram is published as an architecture-artifact-instance by the rework factory. It deliberately shows where the loop stops: the round action returns to the caller after one round, and applying the winner is a person's procedures.update, so the conveyor hosts no autonomous model loop.
