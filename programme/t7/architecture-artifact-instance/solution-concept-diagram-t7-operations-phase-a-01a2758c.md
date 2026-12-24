---
document_id: "01a2758c-bc35-7333-a524-10bd1bf80efb"
version: 1
title: "Solution Concept Diagram — T7 Operations (Phase A)"
project: "T7"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:11.828886+00:00"
---

# Solution Concept Diagram — T7 Operations (Phase A)

## Metadata

Type diagram; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d34-7f89-a0be-f3de3c9f540e; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 7 entries. Detect — an alert or a person opens an incident card; Triage — the triage selects a runbook and records triaged_at with no write; Mitigate — an approved write (or a no-action record) sets mitigated_at and the read-back; Gate — approval + dry run + dual control precede every destructive write; Postmortem — one postmortem is linked; a systemic finding opens one kata; Resolve — the resolution follows the postmortem; Read — the /operations screen reads the incident lifecycle. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position.

## Links

The artefact is not an orphan: Business Capability Map — T7 Operations (Phase B) (dependency). The link kinds are the four §8.1 kinds and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Solution Concept Diagram — T7 Operations (Phase A) for T7. It is anchored in SPEC_V2 §6.5/§9.2, the issue #78 delivery, the executed T7-acceptance suite and the two fixes at ca155fada: the incident lifecycle, the four gated writes, the postmortem/kata loop and the console are the build the record now governs. The artefact is authored for the retrospective close; where the execution record and the plan differ, the execution record is carried.
