---
document_id: "01a2758b-9753-73fc-bf69-b1432a5ce352"
version: 1
title: "Architecture Analysis — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:39:08.425332+00:00"
---

# Architecture Analysis — T4 Kanban coach (retrospective, 2026-11-28)

## Current state

Interruption capture, classification, remedy execution, escalation, recursion containment, systemic learning, human decision gates and conformance evidence. The data the design owns is catalogued in the Data Entity/Data Component Catalog: coach card, coach.window policy, coach_interruption, coach_remedy, gate approvals, interrupted card and failed run, kata, kata measurement, signature.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 One coach card per interruption carrying one triage; D2 A closed remedy set selected by the computed step; D3 A per-signature window with escalation; D4 A depth cap that settles at one card; D5 One measured kata per systemic class; D6 An append-only remedy record; D7 A retrospective that records rather than hides. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- T4-R1: No sha-bound green run of the coach gate exists, so T4's acceptance is unproven — The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 §12 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance.
- T4-R2: The acceptance run cannot reach the charter transport, so the governance gate fails at its first check — docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass.

## Dependency map

T3, P0 → T4. T4 supplies: Sponsoring group; SRO; Programme architect (conveyor-e2e); Architecture Board (conveyor-architecture-board); conveyor-approver. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T3', 'P0'].
