---
document_id: "01a2758a-4987-70f3-9591-61922afb4982"
version: 1
title: "Definition of ready — Metrics, metering and maturity (T11)"
project: "T11"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:33:44.294762+00:00"
---

# Definition of ready — Metrics, metering and maturity (T11)

## Independent

The two units are file-disjoint: #84 changes the metrics actions and read models, one migration, and `crates/actions/tests/metrics.rs`; #458 changes `docs/design/v2.js` and the `scripts/build-coverage.py` metering class. Neither touches the other's files. The seed's T11 `depends_on` is `["P0"]`, and P0 is closed; the typed blockers at delivery were #72 (the plan spine) and #74 (the PM gate path), both closed on 2026-11-17.

## Negotiable

The outcome is fixed by the spec row — every metric and level recomputes from rows, reconciliation is exact or opens an incident, a level moves only on recorded evidence, a never-refused gate is flagged. What was settled at delivery: the five parts P1–P5, the console half split out as #458, and the refusal of any metric store, snapshot table or nightly roll-up, which D37 forbids.

## Valuable

T11 is the measurement instrument for B1–B6, including B6 — the register, the audit and the published scorecard agree at every tranche review. It implements D37 (computed read models, calibrated thresholds as configuration), D50 (configuration, not literals) and D52. It removes the measured gap in the audit's `actions:metrics` row, which read `new` / "actions: metrics.* absent" at `5cf3d75`.

## Estimable

Baseline `origin/main@5cf3d75`, measured 2026-11-13, re-measured at claim on 2026-11-19 at `main@f14b7d36`. Every part names a code anchor (`inference_usage.report`, `usage_rows_tx`, `price_usage`, `billing.rs::tenant_billing`, `inference_call`, `approval`, `approval_decision`) and a test target. The one open question — which threshold values to calibrate — has a stated default: calibrate from recorded run/approval data, store as tenant configuration, invent no number.

## Small

#84 is one PR (#404), one migration and one new test file for five parts; #458 is one console branch plus one coverage class change. The one-PR scope was checked against the files #72 and #74 own.

## Testable

#84 carries 17 scenarios, each with a `Verify:` command; T11.1–T11.7 here map to functions in `crates/actions/tests/metrics.rs` and `crates/store/tests/rls_domain.rs`, and T11.8 to the console checks in `check-v2.cjs` and `check-console.cjs`. The no-persistence rule is part of the assertions — reading a metric writes no row.

## Dependencies

- blocked-by: P0 (seed `depends_on`); typed at delivery as #72 and #74, both closed 2026-11-17.
- blocks: T12 — the seed and §12 place T12 after all, and #84's dependency table names #88.
- related: #46 — the billing-service absorption; T11 owns the conveyor-side figures and the incident-opening rule, #46 owns the absorbed service and its transport.

## Links

- `docs/SPEC_V2.md` §12 T11 row, §7.5, §11.9, §15.1 D37/D50/D52; #84; #458; the seed's T11 row.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
