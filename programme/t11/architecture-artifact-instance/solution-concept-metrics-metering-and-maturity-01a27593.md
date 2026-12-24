---
document_id: "01a27593-3ac7-7006-8b91-23edfe63c213"
version: 1
title: "Solution concept — metrics, metering and maturity"
project: "T11"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:58.140667+00:00"
---

# Solution concept — metrics, metering and maturity

## Metadata

Retrospective diagram for T11, authored 2026-11-26 from the 2026-11-21 rework transcript and the delivered code. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; subject project 01a1d039-0d36-782b-8b18-ff07a64dedbe.

## Entries

Seventeen rows: twelve components, four edges and one invariant. The call-grain ledgers hold the only spend source; run and run_step give attribution and drill-down; approval, card, list and event carry the governance and flow families; the benefit, organisation and price entities carry the MSP, department and cost figures. The pure rules and the store read models compute the families, the eight ActionSpecs serve them, and metric_threshold and metric_reconciliation hold the only writable configuration and verdict. The edges record the roll-up from a call to every level, the reconciliation input from billing.summary, the incident on a difference, and the console's read of the published snapshot; the invariant is that a metrics read writes no metric row.

## Links

This artefact carries one typed edge: Requirements catalog — metrics, metering and maturity as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: show the components and edges that carry a ledger row to a computed metric, a maturity verdict, a reconciliation verdict and the console. Scope: the source ledgers, the pure rules, the read models, the eight actions, the two T11 tables and the snapshot projection. It was drawn retrospectively on 2026-11-26 from the delivered build order and the test names, not from a design session held before the work.
