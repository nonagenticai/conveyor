---
document_id: "01a2758d-aee9-72d4-90d4-39a73baa9ea3"
version: 1
title: "Technology Standards Catalog — S11 Processes, Steps and SOPs (Phase D)"
project: "S11"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:55.969340+00:00"
---

# Technology Standards Catalog — S11 Processes, Steps and SOPs (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S11; tranche 6; retrospective under the standing delegation. The standards are the ones the tree actually uses; the catalog is a reading of the workspace, not a wish list.

## Entries

Eight technology standards: Postgres 18 with row-level security and partial unique indexes; sqlx transactions with one transaction per mutation; the action registry and JSON-Schema validation; SHA-256 over canonical JSON for the revision; problem+json refusal codes; the S06 approval state machine as the only gate; a deduplicating job queue for process.step; and the one-dot event naming rule.

## Links

Reuses the Solution Concept Diagram's node set and depends on the Data Entity catalog's writers. The source is migrations 0015, 0016, 0017, 0021, 0022 and 0035, `crates/domain/src/template.rs`, `crates/actions/src/process/step.rs`, `apps/server/src/worker.rs` and store::outbox::valid_event_type.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It closes the Phase D view: a reader can see which standards the executable-documentation capability rests on and which one (the S15 capability arm) is deliberately left to a later project.
