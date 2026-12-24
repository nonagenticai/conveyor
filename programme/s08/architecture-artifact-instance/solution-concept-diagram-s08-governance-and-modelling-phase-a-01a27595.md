---
document_id: "01a27595-1e63-74d0-a15e-b668ca6bd406"
version: 1
title: "Solution Concept Diagram — S08 Governance and Modelling (Phase A)"
project: "S08"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:45:42.069950+00:00"
---

# Solution Concept Diagram — S08 Governance and Modelling (Phase A)

## Metadata

Type diagram; phase a; plateau psa; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-27; project 01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2; tranche 5; retrospective under standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the 2026-11-27 retrospective rework and does not attest contemporaneous intent.

## Entries

The artefact carries 7 entries. Author — the model author creates a model, elements, relationships and a view; Publish — models.publish sets revision.status published and published_revision_id in one transaction; Render — models.render and GET /api/models/{id}/render call one entry point and return the same bytes; Exchange — models.export_xmi and models.import_xmi move the profile subset; import writes a draft revision; Validate — a post-commit job writes one model_validation_run; findings name the offending element or relationship; Govern — portfolio registers, stakeholders, capabilities and deliverables sit on the S03 spine; Trace — models.traceability, gaps, impact and completeness compute over trace_link and the model graph. The entries are the set the factory writes through architecture.artifacts_create; each carries axis_a, an optional axis_b value and a position, and the action ignores any field outside that schema.

## Links

The artefact is not an orphan: Business Capability Map — S08 Governance and Modelling (Phase B) (dependency). The link kinds are the four §8.1 kinds (derivation, realization, reuse, dependency) and both ends of every edge are artefacts of this pack, so the factory's architecture.artifacts_link read-back resolves.

## Document

The document records the Solution Concept Diagram — S08 Governance and Modelling (Phase A) for S08. It is anchored in the slice plan's scope and measured completion record: the governance surface reuses S03's spine and S07's outline, the modelling surface is the seven S08 tables, the renderer is deterministic across processes, and the XMI exchange is profile-scoped with reported unsupported constructs. The artefact is authored for the retrospective close; where the plan's measured state and the record differ, the measured state is carried and the difference is named in the Phase-G review.
