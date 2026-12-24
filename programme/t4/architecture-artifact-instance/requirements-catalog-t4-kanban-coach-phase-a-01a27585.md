---
document_id: "01a27585-a0e2-7763-aa2e-d57f20336bfa"
version: 1
title: "Requirements Catalog — T4 Kanban coach (Phase A)"
project: "T4"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:32.779591+00:00"
---

# Requirements Catalog — T4 Kanban coach (Phase A)

## Metadata

Type catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-94d6-7e50-9d94-9e94feda14aa; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten requirements. R1–R6 restate SPEC_V2 §12 in testable form and bind each clause to its named test in `crates/actions/tests/coach.rs`. R7 keeps the remedy honest: the effect runs before the row and a failure rolls both back. R8 makes the confidence floor explicit (0.7, ask below it). R9 requires the gate to be an instrument, not a prose claim, and binds its evidence to the checked-out HEAD. R10 protects the audit trail by grant rather than convention.

## Links

Derives from SPEC_V2 §12 and §6.2, the module documentation in `crates/actions/src/coach.rs`, the kata open gate in `crates/actions/src/kata.rs`, and the gate instrument `scripts/check-t4-coach-gate.py`. Realizes the Phase A requirements view for the coach capability.

## Document

The catalogue states what must hold. It does not state that it held at the snapshot: the executable mapping exists and names twelve tests, but no sha-bound run is present in the inputs, and the project acceptance record is red on governance checks.
