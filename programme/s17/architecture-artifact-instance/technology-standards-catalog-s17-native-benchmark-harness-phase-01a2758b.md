---
document_id: "01a2758b-d737-7266-8b22-91c3088d673c"
version: 1
title: "Technology Standards Catalog — S17 Native Benchmark Harness (Phase D)"
project: "S17"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:44.038191+00:00"
---

# Technology Standards Catalog — S17 Native Benchmark Harness (Phase D)

## Metadata

Type catalog; phase d; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d30-794f-bd53-c72986b18e60; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 8 entries. Language — Rust for the product, the grader, the seed generator and the sandbox adapter; no Python anywhere; Kubernetes — a Job plus a ConfigMap; the three files share the 1 MiB cap; Images — suite images pinned by digest; a re-seed with different hashes is a 409; Grading node — SANDBOX_NODE_SELECTOR/SANDBOX_TOLERATION are deployment config; the recorded live run used conveyor.ai/grading=compute-1; Parser — swebench 5.0.2's verdict ladder ported byte for byte; 12 repo parsers; Statistics — exact two-sided McNemar, both banked vectors; Object store — the eval log is stored as a document before the Job is deleted; Dataset — the pinned verified50 dataset revision and the committed seed. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Stakeholder Map — S17 Native Benchmark Harness (Phase A) (dependency). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Technology Standards Catalog — S17 Native Benchmark Harness (Phase D) for S17. It is anchored in the slice plan's scope, the measured S17-CORE record and the 2026-11-22 live compute-1 run: the four benchmark tables, the banked parity oracle, the two control gates, the exact McNemar and the fail-closed sandbox are the build the record now governs. The artefact is authored for the retrospective active state; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
