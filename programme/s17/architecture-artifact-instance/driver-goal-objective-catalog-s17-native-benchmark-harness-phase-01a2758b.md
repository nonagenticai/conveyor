---
document_id: "01a2758b-8af1-747b-b846-f5f097165c64"
version: 1
title: "Driver/Goal/Objective Catalog — S17 Native Benchmark Harness (Phase A)"
project: "S17"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:28.668319+00:00"
---

# Driver/Goal/Objective Catalog — S17 Native Benchmark Harness (Phase A)

## Metadata

Type catalog; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d30-794f-bd53-c72986b18e60; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 12 entries. D1 — The parser is the score; the banked parity oracle is the authority; D2 — Controls make a number publishable: gold 50/50 and empty 0/50; D3 — No Python in the build, the image or the product; D4 — One writer per run; the poll chain is the only progress writer; D5 — The sandbox is fail-closed; the grading node is deployment config, never a repointed node; D6 — The conveyor arm belongs to S18; S17 refuses it with 409 arm_not_ready; G1 — Every banked row reproduces its verdict from its log; G2 — A run with a control miss is recorded control_ok=false and never shown as a score; G3 — The eval script is generated at seed time in Rust; Python never runs in the product; G4 — A run has one progress writer and a per-tick dedupe key; G5 — A missing or partial sandbox config is 503 benchmark_sandbox_not_configured; G6 — Starting the conveyor arm returns 409 arm_not_ready. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Requirements Catalog — S17 Native Benchmark Harness (Phase A) (derivation). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Driver/Goal/Objective Catalog — S17 Native Benchmark Harness (Phase A) for S17. It is anchored in the slice plan's scope, the measured S17-CORE record and the 2026-11-22 live compute-1 run: the four benchmark tables, the banked parity oracle, the two control gates, the exact McNemar and the fail-closed sandbox are the build the record now governs. The artefact is authored for the retrospective active state; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
