---
document_id: "01a2758c-39d2-72ef-87b4-e0c5aca387cc"
version: 1
title: "Architecture Analysis — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)"
project: "T10"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:36:18.983864+00:00"
---

# Architecture Analysis — T10 SAFe cadence and MSP tranches (retrospective, 2026-11-28)

## Current state

Ten capabilities across the cadence, demo, retro, tranche and benefit functions; seven live and three partial on recorded findings. The data the design owns is catalogued in the Data Entity/Data Component Catalog: approval, benefit_transition, card, lesson, programme_baseline and programme, programme_cadence, programme_demo_credit, programme_tranche, programme_tranche_review, wbs_node.

## Options considered

The Driver/Goal/Objective Catalog records the options the slice settled: D1 WSJF is computed from four typed inputs and never stored; D2 Materialisation respects WIP; D3 A zero job size is refused; D4 Backlog refinement flags them and clears the flag on rescore; D5 An approved plan gates materialisation; D6 The cadence tick is idempotent; D7 The demo credit needs typed evidence; D8 Every retro finding becomes a lesson. The rejected alternative is consistently a second implementation — a second store, registry or write path — because the gate is read from the single record this slice already owns.

## Risks

- T10-R-01: The tranche-4 exit review is absent, so the tranche is reconciled unauthorised — Tranche reconciliation records authorised:false with review_missing and projects_closed_before_authorisation; the exit criteria — every tranche-4 project accepted with published evidence, and a recorded continue, pause or stop — are unmet. The T10 re-close is decided on acceptance/programme/T10.toml and is not blocked by the exit, so this is a programme-level risk carried open rather than a blocker on this project's closure.
- T10-R-02: No benefit can claim realization while no benefit transition has been measured — The seven benefit profiles are baselined, but benefit_transitions is empty and no post-transition measurement is recorded. Clause 5's refusal path is proved by benefit_transition.rs, yet the record stores timestamps plus free-form evidence with no typed baseline and post value pair (v1-p83-2), and benefit ownership is a free-text role rather than a job key (v1-p83-3).

## Dependency map

T1, T3, P0 → T10. T10 supplies: Sponsoring group; SRO / BCM; Architecture Board; ART and board operator; Product owner. The typed dependency table is in the definition-of-ready document; the live `meta.depends_on` carries ['T1', 'T3', 'P0'].
