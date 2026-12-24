---
document_id: "01a27595-1f65-7528-987c-be34be02ff96"
version: 1
title: "Requirements Catalog — S08 Governance and Modelling (Phase A)"
project: "S08"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:45:44.298221+00:00"
---

# Requirements Catalog — S08 Governance and Modelling (Phase A)

## Metadata

Type catalog; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 8 entries. R1 — Part A round-trip: principle to ADR to TOC to register to deliverable to capability to stakeholder; R2 — TOC move rejects a cycle with 422 and tocs.graph edges equal the stored edge_kind; R3 — No S08-owned principles.* or decisions.* appears in GET /api/actions; R4 — Three models render SVG, PNG and PDF from the same parse, byte-stable across processes; R5 — An out-of-profile kind is refused at write time; a dangling relationship is a validation finding; R6 — XMI export, import and re-export preserve the canonical multiset; unsupported[] is reported; R7 — Fifty-one revisions prune to fifty and a 91-day-old validation run prunes without losing the run row; R8 — models.render's base64 decodes to the bytes GET /api/models/{id}/render returns and the ETag is their SHA-256. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Solution Concept Diagram — S08 Governance and Modelling (Phase A) (realization). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Requirements Catalog — S08 Governance and Modelling (Phase A) for S08. It is anchored in the slice plan's scope and measured completion record: the governance surface reuses S03's spine and S07's outline, the modelling surface is the seven S08 tables, the renderer is deterministic across processes, and the XMI exchange is profile-scoped with reported unsupported constructs. The artefact is authored for the retrospective close; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
