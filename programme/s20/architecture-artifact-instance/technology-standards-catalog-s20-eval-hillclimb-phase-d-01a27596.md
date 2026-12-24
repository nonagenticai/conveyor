---
document_id: "01a27596-dcf5-718f-aa05-99176a3bce15"
version: 1
title: "Technology Standards Catalog — S20 Eval Hillclimb (Phase D)"
project: "S20"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:52.362895+00:00"
---

# Technology Standards Catalog — S20 Eval Hillclimb (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect; reviewer the Architecture Board; review date 2026-11-28; project S20; tranche 9; retrospective under the standing delegation. The standards are the ones the tree and the migration actually use; the catalog is a reading of the workspace at the 2026-11-28 snapshot, not a wish list.

## Entries

Seven technology standards: Postgres with forced row-level security, the three-crate Rust seam, S17's exact McNemar called rather than copied, S19's runner and tick, the MCP agent principal, the served OpenAPI lock and the GitHub-hosted preflight that carries the compile and lint verdict since rbuild was retired on 2026-11-20.

## Links

Reuses the Solution Concept Diagram's node set and depends on the Data Entity catalog's writers. The source is the workspace crates, `migrations/0029_s20_eval_climb_report.sql`, the plan's §4 source table and the owner decision of 2026-11-20 that retired the local compiling gate.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It closes the Phase D view: a reader can see which platforms the climb stands on, that comparison has exactly one implementation, and that the gate route named in the plan's §7 is historical rather than executable today.
