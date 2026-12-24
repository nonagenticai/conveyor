---
document_id: "01a2758c-95bf-75a6-9dff-46aec436200d"
version: 1
title: "Requirements Catalog — T7 Operations (Phase A)"
project: "T7"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:08.652577+00:00"
---

# Requirements Catalog — T7 Operations (Phase A)

## Metadata

Type catalog; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d34-7f89-a0be-f3de3c9f540e; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 10 entries. R1 — An injected pod failure is triaged with no write; R2 — An approved mitigation sets mitigated_at with a read-back; R3 — An incident resolves with a linked postmortem; R4 — A destructive call without an approval is refused; R5 — A single-decision or no-dry-run ops call is refused; R6 — Restart, scale, rollback and flag-flip are callable and read back; R7 — A zero-write incident resolves with a postmortem and one kata; R8 — The tenant policy sets the quorum; R9 — The /operations screen reads the live incident record; R10 — The executed operations suite is green at one revision. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position.

## Links

The artefact is not an orphan: Solution Concept Diagram — T7 Operations (Phase A) (realization). The link kinds are the four §8.1 kinds and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Requirements Catalog — T7 Operations (Phase A) for T7. It is anchored in SPEC_V2 §6.5/§9.2, the issue #78 delivery, the executed T7-acceptance suite and the two fixes at ca155fada: the incident lifecycle, the four gated writes, the postmortem/kata loop and the console are the build the record now governs. The artefact is authored for the retrospective close; where the execution record and the plan differ, the execution record is carried.
