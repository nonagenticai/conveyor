---
document_id: "01a2758f-a2c7-72c2-9331-2e06d80aebc1"
version: 1
title: "Data Entity/Data Component Catalog — S06c MCP Tasks (Phase C)"
project: "S06c"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:03.153711+00:00"
---

# Data Entity/Data Component Catalog — S06c MCP Tasks (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S06c; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

No new data entity. The task is the `run` row and its lifecycle is that row's state machine; the answer is the `approval` and its `approval_decision`. The only schema change is index-only: migration 0023 adds `uq_run_project_live`, a partial unique index because the existing `uq_run_live` does not dedupe nulls, and `approval_project_idx` for the project-scoped listing.

## Links

Derives from the Business Capability Map; realizes both capabilities over existing entities; depends on the Technology Standards catalog for the index and RLS conventions. Naming the absent entity is the point of this artefact: a data catalogue for a project that adds no table has to say so explicitly or a reader will assume the table was forgotten.

## Document

The partial index is a correctness fix as much as a performance one: a unique index that permits duplicates where a column is null lets two live executions of the same project coexist, so the task's one-live-run property would be a check in code rather than a constraint. Putting it in the schema removes the race rather than narrowing it.
