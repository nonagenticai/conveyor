---
document_id: "01a27596-4143-709b-baed-9c3e8b91736b"
version: 1
title: "Technology Standards Catalog — S19 Eval Builder (Phase D)"
project: "S19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:07.311193+00:00"
---

# Technology Standards Catalog — S19 Eval Builder (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S19; tranche 8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Six standards, each with the failure it prevents. Postgres row-level security with a tenant column on every table; migrations verified through the ledger rather than a log line; the partial unique index as the sign-off guarantee instead of a check-then-insert; structured output for the two model graders; cost derived from the one inference ledger under D23 with no eval cost column; and database invariants plus a single escaping Leptos view so the report cannot become hand-rolled HTML.

## Links

Derives from the Data Entity catalog; realizes the technology half of the Solution Concept Diagram; reuses the platform's existing migration, RLS, approval and registry conventions rather than adding a parallel one. The source is the plan's §8 traps and §9 decisions, which record each rule against a measured failure mode rather than a preference.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. The standards are the ones the plan actually leans on: a reader can see which failure each convention prevents, which is what makes them enforceable in review instead of aspirational.
