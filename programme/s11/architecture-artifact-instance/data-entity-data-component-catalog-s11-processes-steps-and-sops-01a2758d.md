---
document_id: "01a2758d-ae49-7245-8b74-9e810c441a38"
version: 1
title: "Data Entity/Data Component Catalog — S11 Processes, Steps and SOPs (Phase C)"
project: "S11"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:55.064146+00:00"
---

# Data Entity/Data Component Catalog — S11 Processes, Steps and SOPs (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S11; tranche 6; retrospective under the standing delegation. The entities are the rows the process author and the executor write or read; the revision and event rows are listed because they are the publish and trace contract.

## Entries

Nine entities: process, process_step, procedure (the SOP), process_map, run with its inputs, run_step with its attempt, revision, the S06 approval a gate opens, and the event row each transition appends. Each names its writer and the module that owns it; the run and run_step rows carry the columns the plan's §5.1 checklist adds.

## Links

Depends on the Technology Standards Catalog for the storage and transaction standards. The source is `crates/store/src/process.rs` for the process and run_step writers, `crates/store/src/procedure.rs` for the SOP, `migrations/0015_s11_procedure.sql` and `migrations/0035_process_tree.sql` for the table shapes, and the plan's §5.1 table for the two run columns.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It gives the Phase C view of executable documentation: the rows an auditor would read after a run, and the component that writes each one.
