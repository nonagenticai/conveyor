---
document_id: "01a2758b-d698-7748-9fe2-cd46fb6f1c66"
version: 1
title: "Solution Concept Diagram — S17 Native Benchmark Harness (Phase A)"
project: "S17"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:29.246932+00:00"
---

# Solution Concept Diagram — S17 Native Benchmark Harness (Phase A)

## Metadata

Type diagram; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d30-794f-bd53-c72986b18e60; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 8 entries. Seed — a hashed suite artifact pins the 50 instances, the image lock and the eval scripts; Start — benchmark_runs.start queues an arm and refuses the conveyor arm 409; Poll — benchmark.run.poll starts at most concurrency Jobs, reads them, grades and re-enqueues per tick; Sandbox — a ConfigMap plus a Job on the grading node runs the patch and the eval; Grade — the pure grader parses the log, resolves FAIL_TO_PASS and PASS_TO_PASS and stores the verdict; Control — gold and empty runs prove the grader before a number is shown; Compare — benchmark_runs.compare pairs the graded intersection and runs the exact McNemar; Reap — benchmark.reap fails a dead driver and never a slow run. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Business Capability Map — S17 Native Benchmark Harness (Phase B) (dependency). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Solution Concept Diagram — S17 Native Benchmark Harness (Phase A) for S17. It is anchored in the slice plan's scope, the measured S17-CORE record and the 2026-11-22 live compute-1 run: the four benchmark tables, the banked parity oracle, the two control gates, the exact McNemar and the fail-closed sandbox are the build the record now governs. The artefact is authored for the retrospective active state; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
