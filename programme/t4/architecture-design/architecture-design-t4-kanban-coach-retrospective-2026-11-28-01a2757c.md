---
document_id: "01a2757c-f62d-7333-b8f4-5e7f58f330da"
version: 1
title: "Architecture Design — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: "T4"
category: "architecture-design"
published_at: "2026-12-14T17:03:20.316613+00:00"
---

# Architecture Design — T4 Kanban coach (retrospective, 2026-11-28)

## Context and boundary

The coach write path on the board and the action spine: `coach_interruption` and `coach_remedy`, the five-term triage set and six-term remedy set, the `coach.window` policy (default 24-hour window, 0.7 confidence floor, systemic classes), the human gates `coach.escalation`, `coach.ask` and `coach.kata`, the `kata.open` hand-off for systemic classes, and the executable gate `scripts/check-t4-coach-gate.py` over the twelve tests in `crates/actions/tests/coach.rs`. Out of scope: the kata lifecycle after open (T5, issue #77), the board UI (S12), card writes outside the action path, and any second board or comment store.

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: coach card, coach.window policy, coach_interruption, coach_remedy, gate approvals, interrupted card and failed run, kata, kata measurement, signature. The actions and read projections are the ones the Requirements Catalog scores (R1, R2, R3, R4, R5, R6), and every write is an action rather than a bespoke route.

## Decisions

- D1 One coach card per interruption carrying one triage
- D2 A closed remedy set selected by the computed step
- D3 A per-signature window with escalation
- D4 A depth cap that settles at one card
- D5 One measured kata per systemic class
- D6 An append-only remedy record
- D7 A retrospective that records rather than hides

## Acceptance

An injected failure yields exactly one coach card and one remedy; a repeat signature escalates; no coach card about a coach card; a systemic class opens a kata. The instrument is `acceptance/programme/T4.toml`; the expected state is `closed`.

## Architecture artefacts

Stakeholder Map — T4 Kanban coach (Phase A); Driver/Goal/Objective Catalog — T4 Kanban coach (Phase A); Requirements Catalog — T4 Kanban coach (Phase A); Solution Concept Diagram — T4 Kanban coach (Phase A); Business Capability Map — T4 Kanban coach (Phase B); Data Entity/Data Component Catalog — T4 Kanban coach (Phase C); Technology Standards Catalog — T4 Kanban coach (Phase D)
