---
document_id: "01a2758c-9974-7419-b090-9458fb015629"
version: 1
title: "Driver/Goal/Objective Catalog — T7 Operations (Phase A)"
project: "T7"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:11.704631+00:00"
---

# Driver/Goal/Objective Catalog — T7 Operations (Phase A)

## Metadata

Type catalog; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d34-7f89-a0be-f3de3c9f540e; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 12 entries. D1 — An incident is a card with one lifecycle: open → triaged → mitigated → resolved; D2 — A destructive write needs an approval, a recorded dry run and human dual control (§6.5); D3 — The four verbs are the only cluster writes; the read family is read-first; D4 — A postmortem follows a mitigation; a systemic finding opens exactly one kata (§9.2); D5 — An incident whose fix needed no write can record a no-action mitigation and resolve; D6 — The tenant's approval policy sets the quorum; a one-decision ops gate is refused; G1 — Every state has one timestamp and one card meta block; G2 — A single-decision or no-dry-run ops call is refused before the cluster; G3 — Restart, scale, rollback and flag-flip each read back; G4 — A systemic postmortem opens exactly one kata; G5 — A zero-write incident reaches resolved with a postmortem; G6 — A one-decision ops gate is refused; a compliant gate proceeds. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position.

## Links

The artefact is not an orphan: Requirements Catalog — T7 Operations (Phase A) (derivation). The link kinds are the four §8.1 kinds and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Driver/Goal/Objective Catalog — T7 Operations (Phase A) for T7. It is anchored in SPEC_V2 §6.5/§9.2, the issue #78 delivery, the executed T7-acceptance suite and the two fixes at ca155fada: the incident lifecycle, the four gated writes, the postmortem/kata loop and the console are the build the record now governs. The artefact is authored for the retrospective close; where the execution record and the plan differ, the execution record is carried.
