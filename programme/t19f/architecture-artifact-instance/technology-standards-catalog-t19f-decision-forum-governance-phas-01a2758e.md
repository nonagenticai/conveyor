---
document_id: "01a2758e-6f7d-750d-896b-000c168fcad3"
version: 1
title: "Technology Standards Catalog — T19F Decision-Forum Governance (Phase D)"
project: "T19F"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:07.365612+00:00"
---

# Technology Standards Catalog — T19F Decision-Forum Governance (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project T19F; tranche 6; retrospective under the standing delegation. The standards are the ones the migration and the actions actually use; the live gate is listed because it is the instrument that holds the invariants on the record.

## Entries

Six technology standards: the additive migration, the cadence row lock, the untouched scheduling index, the T17 authoring route, row-level security and the live gate. Each names the rule that makes the binding safe and the evidence that holds it.

## Links

Reuses the Solution Concept Diagram's node set and depends on the Data Entity catalog's writers. The source is `migrations/0073_meeting_bindings.sql`, `crates/store/src/meetings.rs` and `scripts/t19f-live-gate-check.py`.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It closes the Phase D view: the migration is additive, the locking is explicit, the existing scheduling contract is preserved, and the instrument that proves it on the record is named.
