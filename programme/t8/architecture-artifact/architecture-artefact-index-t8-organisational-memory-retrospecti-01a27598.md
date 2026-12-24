---
document_id: "01a27598-eb9a-7427-b0ff-ceded43188de"
version: 1
title: "Architecture Artefact Index — T8 Organisational memory (retrospective, 2026-11-28)"
project: "T8"
unit: ""
category: "architecture-artifact"
published_at: "2026-12-14T17:43:15.378319+00:00"
---

# Architecture Artefact Index — T8 Organisational memory (retrospective, 2026-11-28)

## Metadata

Seven A–D artefacts are bound to T8 in the standard's order: stakeholder map, driver/goal/objective catalogue, requirements catalogue, solution concept, business capability map, data entity catalogue and technology standards catalogue. Owner: the programme architect; reviewer: the Architecture Board; phase G retrospective.

## Entries

- Stakeholder Map — Phase A, matrix: five seats, including the reviewer's human gate.
- Driver/Goal/Objective Catalog — Phase A, catalogue: the memory decision and three lifecycle drivers.
- Requirements Catalog — Phase A, catalogue: four requirements with their tests.
- Solution Concept Diagram — Phase A, diagram: run, proposal, review, doctrine.
- Business Capability Map — Phase B, diagram: organisational memory and auditable learning.
- Data Entity/Data Component Catalog — Phase C, catalogue: lesson, evidence, approval, finding.
- Technology Standards Catalog — Phase D, catalogue: Rust, Postgres, the approval primitive, CI.

## Links

- Plan: `docs/SPEC_V2.md` §12 T8; `docs/plans/T8/project-brief.md`; `docs/plans/T8/closure-review.md`.
- Evidence: `crates/actions/tests/lessons.rs`, `crates/store/tests/lesson.rs`, migration `0069_lesson_lifecycle.sql`.

## Document

The index is the published entry point to T8's typed artefacts. Every artefact carries its own document, so a reader can follow a lifecycle row from this index to the artefact and back without a second catalogue.
