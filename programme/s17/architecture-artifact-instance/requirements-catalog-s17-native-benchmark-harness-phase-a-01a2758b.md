---
document_id: "01a2758b-d2c9-7798-913f-e37e4d9dd08c"
version: 1
title: "Requirements Catalog — S17 Native Benchmark Harness (Phase A)"
project: "S17"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:34:30.244815+00:00"
---

# Requirements Catalog — S17 Native Benchmark Harness (Phase A)

## Metadata

Type catalog; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d30-794f-bd53-c72986b18e60; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 10 entries. R1 — The 555 graded banked rows reproduce their verdicts from their logs; R2 — The gold control is 50/50 and the empty control is 0/50; R3 — The 50 golden eval scripts are byte-identical to the harness oracle; R4 — Exact McNemar matches both banked vectors and refuses an incomparable pair; R5 — Two tenants cannot see each other's run on any of the four tables; R6 — The sandbox is fail-closed and the manifest isolates the pod; R7 — A Job name is deterministic and fits 63 characters; a duplicate create is a reattach; R8 — A producer never sees gold_patch, test_patch or FAIL_TO_PASS; R9 — No benchmark action is in AGENT_TOOLS; R10 — The live sandbox lifecycle is proven on the compute-1 grading node. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Solution Concept Diagram — S17 Native Benchmark Harness (Phase A) (realization). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Requirements Catalog — S17 Native Benchmark Harness (Phase A) for S17. It is anchored in the slice plan's scope, the measured S17-CORE record and the 2026-11-22 live compute-1 run: the four benchmark tables, the banked parity oracle, the two control gates, the exact McNemar and the fail-closed sandbox are the build the record now governs. The artefact is authored for the retrospective active state; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
