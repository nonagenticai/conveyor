---
document_id: "01a27593-3672-74c5-8d6e-cbd0ae0405e3"
version: 1
title: "Data entity catalog — metrics, metering and maturity"
project: "T11"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:41:43.810427+00:00"
---

# Data entity catalog — metrics, metering and maturity

## Metadata

Retrospective catalogue for T11, authored 2026-11-26 from the 2026-11-21 rework transcript, migration 0059_metrics.sql and the snapshot. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; subject project 01a1d039-0d36-782b-8b18-ff07a64dedbe.

## Entries

Thirteen entities. The two T11 rows are metric_threshold, an append-only version per tenant and level, and metric_reconciliation, one verdict per tenant and period with six-decimal figures and an incident-card reference. The ledgers T11 reads are inference_call and tool_call for spend, run and run_step for attribution, approval for governance, card, list and event for flow, the organisation join for department attribution, the project and programme rows for roll-ups, the benefit rows for realisation, and commercial_price for the derived cost. measure.inference is the console projection, and the thirteenth row records the absence: there is no metric, roll-up or cost table.

## Links

This artefact carries two typed edges: Business capability map — metrics, metering and maturity and Solution concept — metrics, metering and maturity, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.

## Document

Purpose: name the two entities T11 adds, the ledger entities it reads and the deliberate absence of a stored metric. Scope: migration 0059_metrics.sql, the read-model source tables and the snapshot projection. It was authored retrospectively on 2026-11-26 from the migration and the store code, so the catalogue names a table and a key the record actually carries and marks the one absence that the design requires.
