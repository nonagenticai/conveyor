---
document_id: "01a27591-9ce4-750c-b2eb-6b2e84e92d43"
version: 1
title: "Data Entity/Data Component Catalog — S13 Process Engine (Phase C)"
project: "S13"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:30.224996+00:00"
---

# Data Entity/Data Component Catalog — S13 Process Engine (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S13; tranche 8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The entities are the rows the executor, the judge, the relay and the published catalogue write or read, plus the one non-database component on the delivery path.

## Entries

Ten data entities and components: process, process_step, the SOP, the process map, run, run_step, event, capability_agent, the renamed inference caller kind and the care-bus stream. Each names its writer and the rule or index that makes it safe. The run and run_step rows carry the liveness indexes and the judge record; the event row is the relay's source; the care-bus is listed because it is on the delivery path but is explicitly not the system of record.

## Links

Depends on the Technology Standards Catalog for the storage, migration, stream and idempotency standards. The source is `crates/store/src/run.rs` for the live-run indexes, `crates/store/src/process_seed.rs` for the catalogue writes, `crates/actions` for the step and judge writers, and the plan's §5.1 and §5.3 for the schema and run-tree columns.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It gives the Phase C view of the process engine: the rows an audit would read after a run, the writer of each, and the one component whose loss must be recoverable from Postgres. The absence of a workflows catalogue row is the data-side statement of `v1-s13-1`; the table family has no shipped source for that limb.
