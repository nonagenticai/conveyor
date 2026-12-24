---
document_id: "01a27590-a0ca-71e3-9bba-43bea9fe776e"
version: 1
title: "Technology Standards Catalog — S16 Inference Ledger and Prompt Audit (Phase D)"
project: "S16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:42.096805+00:00"
---

# Technology Standards Catalog — S16 Inference Ledger and Prompt Audit (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S16; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Four standards the delivery stands on: PostgreSQL 18 with row-level security as the storage floor; the sqlx migration runner, whose embedded migrations are compiled in, so a new file is invisible until a rebuild; the router's usage schema as the token contract; and the action registry's declaration pattern for the audit's single bounded call.

## Links

Derives from the Data Entity catalog; realizes the technology half of the Solution Concept Diagram; reuses the platform's existing standards rather than adding one. Each standard names the failure it prevents, because a standards list without a failure mode is a preference list and cannot be enforced in review.

## Document

No new technology is introduced by S16. The migration-runner entry is the one that has already cost a session a day: a migration that is not compiled in leaves the command green and the table absent, which reads exactly like a coding error. The catalogue records it so the next reader checks the rebuild before the code.
