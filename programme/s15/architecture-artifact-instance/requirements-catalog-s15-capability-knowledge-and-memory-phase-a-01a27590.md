---
document_id: "01a27590-1aa0-73a8-9773-a8fce2d9648e"
version: 1
title: "Requirements Catalog — S15 Capability, Knowledge and Memory (Phase A)"
project: "S15"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:24.914943+00:00"
---

# Requirements Catalog — S15 Capability, Knowledge and Memory (Phase A)

## Metadata

Type catalog; phase A; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S15; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Five requirements. R1 a capability is a persisted aggregate with an executor spec and a versioned knowledge binding. R2 readiness is reported before the run starts and refuses with `409 capability_not_ready`. R3 a cited passage is retrieved from a pinned `strata` pack. R4 work-package memory is written and consolidated into `strata_rag`. R5 memory is recalled by `source_id`. A degraded knowledge source mid-run is `knowledge_degraded`, not the same refusal as R2.

## Links

Derives from the Driver/Goal/Objective Catalog; realized by the Solution Concept Diagram; sourced from `docs/plans/slices/S15-capability-knowledge-memory.md` §7, which names the counted test target behind each requirement. The distinction between the two refusals is a requirement rather than an error-code detail: a pre-run refusal and a mid-run degradation have different remedies.

## Document

Each requirement names the target that proves it. The two refusals matter because collapsing them would tell a caller to fix a capability that is already fine and merely lost its retrieval mid-run. `knowledge.query` and `memory.recall` live in the actions crate, never in the API crate, so the requirement is a placement rule as well as a behaviour one.
