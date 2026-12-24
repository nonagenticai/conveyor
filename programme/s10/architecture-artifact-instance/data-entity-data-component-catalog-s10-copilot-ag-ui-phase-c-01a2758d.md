---
document_id: "01a2758d-6a3b-74ce-8f61-78287bb9b069"
version: 1
title: "Data Entity/Data Component Catalog — S10 Copilot / AG-UI (Phase C)"
project: "S10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:43.431773+00:00"
---

# Data Entity/Data Component Catalog — S10 Copilot / AG-UI (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-27; project S10; tranche 6; retrospective under the standing delegation. The entities are the rows the copilot path writes or reads; the sealer and the schedule are listed as components because they sit on the execution and recovery paths.

## Entries

Eight data entities and components: the conversation, its turns, the proposal approval, the sealed input and redacted projection, the decision, the invocation audit row, the terminal outbox event, and the two scheduled sweeps. Each names its writer and the module that owns it; the proposal row records that a copilot proposal has a NULL run_id and is made unique per turn by a partial index.

## Links

Depends on the Technology Standards Catalog for the storage and wire standards. The source is `migrations/0018_copilot.sql` for the tables and index, `crates/store/src/copilot.rs` for the writers, `crates/store/src/schedule.rs` for the sweeps, and `crates/api/src/copilot/proposal.rs` for the seal and redaction rule.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. It gives the Phase C view of the copilot: the rows an auditor would read after a proposed and executed action, and the component that writes each one, including the seal that keeps a secret-bearing input out of the member-readable approval row.
