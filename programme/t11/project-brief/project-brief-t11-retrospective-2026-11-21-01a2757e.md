---
document_id: "01a2757e-2345-747e-bb65-00d5a80ae9f9"
version: 1
title: "Project Brief — T11 (retrospective, 2026-11-21)"
project: "T11"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:04:36.624524+00:00"
---

# Project brief — T11 metrics, metering and maturity

## Outcome

Every flow, quality, cost and governance figure the conveyor reports is a read-time computation over its own rows; spend rolls up at eight organisational levels; C0–C5 maturity is decided by versioned threshold configuration; and billing reconciles exactly or opens an incident.

## Boundary

Out of scope: charging — `billing_service` remains the charging system; eval- and benchmark-backed quality metrics (first-pass yield, rework rate, defect escapes, eval score and benchmark delta), whose ledgers belong to S17–S20; knowledge metrics whose ledgers do not exist (T8); and per-tool health and retirement (SPEC_V2 §11.9, the tool platform). The console reads the published snapshot; it never recomputes cost from a stale cache.

## Reuse sources

- `docs/SPEC_V2.md` §7.5 (metrics, metering and the ledger), §10.4 (the `metrics.*` family) and §12 (T11).
- `crates/domain/src/metrics.rs`, `crates/store/src/metrics.rs` and `crates/actions/src/metrics/mod.rs` — the pure rules, the read models and the eight actions.
- `migrations/0059_metrics.sql` — the threshold configuration and the reconciliation record.
- `seed/catalogue.json` — the `incident` card type; `served-spec.lock.json` — the served contracts.
- `docs/design/v2.js` `meteringLive()` and the snapshot's `measure.inference` (#458).

## Inception units

None. T11 is the measurement slice; its inputs are the ledgers and the metric definitions in SPEC_V2 §7.5, not an inception analysis or architecture spike.

## Dependencies

blocked-by: P0 (the programme definition; `meta.depends_on`). related: S02 and T1, the other tranche-1 projects. blocks: T12 (one organisation loop, which follows all V2 slices per SPEC_V2 §12).

## Acceptance

The SPEC_V2 §12 gate, verbatim: "every metric and every metering level recomputes from rows; the reconciliation with `billing_service` is exact or opens an incident; a C0–C5 level changes only when the measured evidence crosses its recorded threshold; a gate that never refused is flagged". It is executed by `acceptance/programme/T11.toml` through `scripts/verify-project.py` against the published snapshot, together with the governance checks listed in the delivery contract.

## Capabilities

The eight `metrics.*` actions, the eight metering levels and the run drill-down, the C0–C5 threshold configuration, the billing reconciliation with an incident on divergence, and the console Metering screen over the snapshot's live inference aggregates.

## Plan

`docs/SPEC_V2.md` §12 (T11). Delivered 2026-11-19 (#84, PR #404); the console unit landed 2026-11-20 (#458, PR #499); reworked and re-closed retrospectively 2026-11-21.

## Risks

- The snapshot's `measure.inference` is the ledger at 2026-11-21T18:50:29Z, not a bounded business period; a windowed figure is the API's job, not the screen's.
- This record asserts the threshold mechanism and its tests, not a live calibrated threshold row; no such row is visible in the 2026-11-21 snapshot.

## Links

- Issues #84 and #458 (both closed); commits `183f5111`, `f7062f35` and `0a8a6e95`.
- `acceptance/programme/T11.toml`, `docs/evidence/v2-coverage.json`, `docs/evidence/rework/T11.json`.
