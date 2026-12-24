---
document_id: "01a27585-a492-7654-bac5-abf253d97bba"
version: 1
title: "Driver/Goal/Objective Catalog — T4 Kanban coach (Phase A)"
project: "T4"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:38:32.318929+00:00"
---

# Driver/Goal/Objective Catalog — T4 Kanban coach (Phase A)

## Metadata

Type catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d33-7e7e-890e-b437b0c78db9; artefact 01a2028c-6415-7dbb-bb08-ef2baa58aaa4; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Seven drivers and their goals. D1–D3 are the SPEC_V2 §12 clauses themselves: one card, one remedy; repeat escalation; no recursion. D4 states the depth cap explicitly. D5 hands systemic learning to the kata family. D6 protects the audit trail: the append-only remedy table is enforced by grants, not by convention. D7 is the rework's own driver: the project row is active and viable as rework, its single review is non_conformant, and the packet is authored to make that state legible instead of papering over it.

## Links

Derives from SPEC_V2 §12, the §6.2 closed-set discipline, the coach module in `crates/actions/src/coach.rs` and the kata open gate in `crates/actions/src/kata.rs`. Realizes the Phase A driver view for the coach capability; reuses the board, process and approval primitives from P0 and the provenance from T3.

## Document

This catalogue records intent, not acceptance. `docs/evidence/rework/T4.json` shows the gate red at 2026-11-24T21:07:28Z: T4-charter, T4-review, T4-artefact-standard and T4-rework fail, and the overall gate follows them. Nothing here asserts a successful run.
