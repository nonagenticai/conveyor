---
document_id: "01a27596-a68d-77e6-ab6c-534ccde3bbca"
version: 1
title: "Technology Standards Catalog — S18 Kata Continuous Improvement (Phase D)"
project: "S18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:39.041332+00:00"
---

# Technology Standards Catalog — S18 Kata Continuous Improvement (Phase D)

## Metadata

Type catalog; phase D; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S18; tranche 9; retrospective under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`. This artefact is authored by the tranche-9 viability rework and does not attest contemporaneous intent.

## Entries

Six standards, each with the failure it prevents. Postgres row-level security with a tenant column on every row keeps a producer from running an instance in a tenant other than the run's; the empty `adds_tables` keeps the trend derived rather than rolled up; the public action surface keeps the loop from becoming a second implementation; the exact McNemar through S17 keeps one statistical path; the OpenAPI lock keeps the served surface equal to the checked-in document; and the GitHub-hosted preflight is the compile verdict under the 2026-11-20 owner direction.

## Links

Derives from the Data Entity catalog; realizes the technology half of the Solution Concept Diagram; reuses the platform's existing RLS, migration, action, job and lock conventions rather than adding a parallel one. The source is the plan's §3, §7 and §8, which record each rule against a measured failure mode — the non-comparable run, the second executor, the drifting roll-up — rather than a preference.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. The standards are the ones the plan actually leans on: a reader can see which failure each convention prevents, which is what makes them enforceable in review instead of aspirational. No migration is S18's default, and any migration that is added would be proven through the sqlx ledger rather than a log line.
