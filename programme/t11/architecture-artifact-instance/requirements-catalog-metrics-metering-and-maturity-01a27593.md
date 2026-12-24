---
document_id: "01a27593-35f2-73ab-b793-207136c8caba"
version: 1
title: "Requirements catalog — metrics, metering and maturity"
project: "T11"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:42.004776+00:00"
---

# Requirements catalog — metrics, metering and maturity

## Metadata

Retrospective catalogue for T11, authored 2026-11-26 from the 2026-11-21 rework transcript and SPEC_V2 §7.5, §10.4 and §12. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; subject project 01a1d039-0d36-782b-8b18-ff07a64dedbe.

## Entries

Twelve requirements. R1 to R4 fix the read-time and drill-down behaviour: no stored metric, every level summing to its children, the run drill-down summing to its calls, and flow recomputing while a missing ledger is unavailable. R5 and R6 fix versioned thresholds and the contiguous C0–C5 ladder. R7 fixes the six-decimal reconciliation and the incident on a difference. R8 flags a gate that never refused. R9 derives cost from the pinned catalogue. R10 forces tenant isolation on both tables. R11 pins the eight actions as one served surface, and R12 keeps the console on the live snapshot with no fixture fallback. Each acceptance line names a test, a migration or a check that the record carries.

## Links

This artefact carries one typed edge: Driver/goal/objective — metrics, metering and maturity as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: state the testable requirements behind the T11 gate. Scope: the eight actions, the two T11 tables, the read models, the console screen and the served-spec manifest. It was reconstructed retrospectively on 2026-11-26 from the merged tests and the migration, so each acceptance line names an instrument that ran against the delivered code rather than a check the pack hopes to run later.
