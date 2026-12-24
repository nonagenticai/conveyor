---
document_id: "01a2758b-d6bc-722c-b7ba-6def65ae37ad"
version: 1
title: "Data Entity/Data Component Catalog — S17 Native Benchmark Harness (Phase C)"
project: "S17"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:42.251620+00:00"
---

# Data Entity/Data Component Catalog — S17 Native Benchmark Harness (Phase C)

## Metadata

Type catalog; phase c; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d30-794f-bd53-c72986b18e60; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 8 entries. benchmark_suite — the hashed identity: dataset revision, image lock, seed_sha256; benchmark_instance — the 50 seeded instances and their images; benchmark_run — arm, status, control_ok and the baseline promotion; benchmark_case — the per-instance verdict and log_document_id; seed/benchmark/verified50-v1.json — the committed seed artifact and its sha256; crates/actions/tests/fixtures/benchmark/2026-09-17/ — the banked parity fixtures (557 rows); document — the eval log sink, byte-backed in S09's object store; job, event, audit_event — the poll chain and the two benchmark events. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Technology Standards Catalog — S17 Native Benchmark Harness (Phase D) (dependency). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Data Entity/Data Component Catalog — S17 Native Benchmark Harness (Phase C) for S17. It is anchored in the slice plan's scope, the measured S17-CORE record and the 2026-11-22 live compute-1 run: the four benchmark tables, the banked parity oracle, the two control gates, the exact McNemar and the fail-closed sandbox are the build the record now governs. The artefact is authored for the retrospective active state; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
