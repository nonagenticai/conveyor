---
document_id: "01a2757c-fe4c-72e4-a8d9-c48516b6d90f"
version: 1
title: "Architecture Design — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)"
project: "T10"
unit: "T10"
category: "architecture-design"
published_at: "2026-12-14T17:03:20.339699+00:00"
---

# Architecture Design — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)

## Context and boundary

In scope: the programme_cadence state machine and its PI, demo, retro and refinement kinds; WSJF computed from four typed inputs and never stored; WIP-bounded materialisation behind an approved PI plan, with pending and rejected plans materialising nothing; the demo credit and its typed evidence; the retro lesson rule; the programme_tranche and programme_tranche_review record; and the benefit_transition baseline gate. Out of scope: the T2 decision ladder, the T1 plan-spine baseline contract, the T4 coach card except the retro card, T11 metrics and metering, T12's one-organisation-loop acceptance, and T19's meeting types.

## Aggregates, tables and actions

The Data Entity/Data Component Catalog names the stores: approval, benefit_transition, card, lesson, programme_baseline and programme, programme_cadence, programme_demo_credit, programme_tranche, programme_tranche_review, wbs_node. The actions and read projections are the ones the Requirements Catalog scores (R1 gate clause 1, R2 gate clause 2, R3 gate clause 3, R4 gate clause 4, R5 gate clause 5, R6 PI plan approval), and every write is an action rather than a bespoke route.

## Decisions

- D1 WSJF is computed from four typed inputs and never stored
- D2 Materialisation respects WIP
- D3 A zero job size is refused
- D4 Backlog refinement flags them and clears the flag on rescore
- D5 An approved plan gates materialisation
- D6 The cadence tick is idempotent
- D7 The demo credit needs typed evidence
- D8 Every retro finding becomes a lesson

## Acceptance

PI planning materialises cards from the backlog by WSJF within WIP; a deliverable without evidence cannot demo; retro produces lessons; an end-of-tranche review with no baselines, benefit status or risk evidence is refused; a transition that never measured its baseline cannot report the benefit realized. The instrument is `acceptance/programme/T10.toml`; the expected state is `closed`.

## Architecture artefacts

Stakeholder Map — T10 SAFe cadence and MSP tranches (Phase A); Driver/Goal/Objective Catalog — T10 SAFe cadence and MSP tranches (Phase A); Requirements Catalog — T10 SAFe cadence and MSP tranches (Phase A); Solution Concept Diagram — T10 SAFe cadence and MSP tranches (Phase A); Business Capability Map — T10 SAFe cadence and MSP tranches (Phase B); Data Entity/Data Component Catalog — T10 SAFe cadence and MSP tranches (Phase C); Technology Standards Catalog — T10 SAFe cadence and MSP tranches (Phase D)
