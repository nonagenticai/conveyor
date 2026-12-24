---
document_id: "01a27585-a40a-77c0-b557-0b1d8e0299b9"
version: 1
title: "Data Entity/Data Component Catalog — T4 Kanban coach (Phase C)"
project: "T4"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:32.261994+00:00"
---

# Data Entity/Data Component Catalog — T4 Kanban coach (Phase C)

## Metadata

Type catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028d-27ab-7464-918c-e0e07c1a43dc; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Nine entities and components. The pair coach_interruption/coach_remedy is deliberately asymmetric: the interruption must change as triage and state advance, while the remedy is append-only and the runtime's grants forbid editing it. The partial unique index is the structural guarantee behind 'one card per signature'. The policy row is data, not code: operators can widen the window, move the confidence floor or declare additional systemic classes without a deploy. The kata and its measurement are referenced here because the coach opens them; their full lifecycle is T5's.

## Links

Derives from the coach store contract in `crates/store/src/coach.rs`, the policy read in `crates/actions/src/coach.rs`, the kata open path in `crates/actions/src/kata.rs`, and the grants in `scripts/grants-runtime.sql`. Realizes the Phase C data view for the coach capability.

## Document

The catalog describes the entities as the code and migrations define them. It does not assert that every migration ran in production at the snapshot, nor that the measurement path has been exercised; those claims belong to a green gate run that the inputs do not contain.
