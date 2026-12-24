---
document_id: "01a27598-ac05-7726-aead-620a01b33aa8"
version: 1
title: "Architecture Artefact Index — T6 Development project (retrospective, 2026-11-28)"
project: "T6"
unit: ""
category: "architecture-artifact"
published_at: "2026-12-14T17:42:58.999327+00:00"
---

# Architecture Artefact Index — T6 Development project (retrospective, 2026-11-28)

## Metadata

Seven A–D artefacts are bound to T6 in the standard's order: stakeholder map, driver/goal/objective catalogue, requirements catalogue, solution concept, business capability map, data entity catalogue and technology standards catalogue. Owner: the programme architect; reviewer: the Architecture Board; phase G retrospective.

## Entries

- Stakeholder Map — Phase A, matrix: five seats, including the implementer's exclusion.
- Driver/Goal/Objective Catalog — Phase A, catalogue: D36 and the three governance drivers.
- Requirements Catalog — Phase A, catalogue: six requirements with their tests.
- Solution Concept Diagram — Phase A, diagram: lane, CI, gate row, deploy and probe.
- Business Capability Map — Phase B, diagram: governed self-development and auditable delivery.
- Data Entity/Data Component Catalog — Phase C, catalogue: the project, approval, run and rollback rows.
- Technology Standards Catalog — Phase D, catalogue: Rust, hosted CI, Postgres, merge queue.

## Links

- Plan: `docs/SPEC_V2.md` §12 T6; `docs/plans/T6/closure-review.md`; `docs/plans/T6/evidence.md`.
- Evidence: `crates/actions/tests/development_project.rs`, migration `0068_development_project.sql`.

## Document

The index is the published entry point to T6's typed artefacts. Every artefact carries its own document, so a reader can follow a row from the index to the artefact and back without a second catalogue.
