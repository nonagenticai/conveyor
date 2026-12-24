---
document_id: "01a27595-11a0-72e8-9dfc-7a6e101e33b1"
version: 1
title: "Driver/Goal/Objective Catalog — S08 Governance and Modelling (Phase A)"
project: "S08"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:45:39.602164+00:00"
---

# Driver/Goal/Objective Catalog — S08 Governance and Modelling (Phase A)

## Metadata

Type catalog; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 11 entries. D1 — One model shape with language as the discriminator replaces per-language tables; D2 — Profiles are curated and versioned; the registry supplies labels and edge hints, never the validation authority; D3 — Rendering determinism is a contract keyed on content_hash, view, format and renderer version; D4 — XMI is profile-scoped with stated guarantees and reported unsupported constructs; D5 — Portfolio registers are one table discriminated by kind; D6 — TOC tables stay S07's; S08 ships actions only; G1 — A model carries ArchiMate and UML without a second store; G2 — A kind outside the curated profile is refused at write time with a typed 422; G3 — The same revision and view render byte-identically in two processes; G4 — A foreign XMI document imports and re-exports canonically without silent loss; G5 — Portfolio and TOC governance reuse the S03 spine instead of new tables. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Requirements Catalog — S08 Governance and Modelling (Phase A) (derivation). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Driver/Goal/Objective Catalog — S08 Governance and Modelling (Phase A) for S08. It is anchored in the slice plan's scope and measured completion record: the governance surface reuses S03's spine and S07's outline, the modelling surface is the seven S08 tables, the renderer is deterministic across processes, and the XMI exchange is profile-scoped with reported unsupported constructs. The artefact is authored for the retrospective close; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
