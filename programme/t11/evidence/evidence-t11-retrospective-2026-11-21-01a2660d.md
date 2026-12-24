---
document_id: "01a2660d-5701-7407-b589-6fa3d1c8ef6d"
version: 1
title: "Evidence — T11 (retrospective, 2026-11-21)"
project: "T11"
unit: ""
category: "evidence"
published_at: "2026-12-11T17:54:29.030371+00:00"
---

# Evidence — T11 metrics, metering and maturity

## Claim

T11 delivered computed metrics, eight-level metering, C0–C5 maturity from versioned thresholds and an exact-or-incident billing reconciliation; every figure is a read-time aggregate over the conveyor's own rows and no metric or cost is stored. The console Metering screen reads the published snapshot's live inference aggregates and borrows no fixture number.

## Evidence

- **Coverage:** `docs/evidence/v2-coverage.json` records `actions:metrics` as `exists`; the T11 row is `built` with 8/8 actions, 3/3 modules and 2/2 tables, citing `crates/actions/src/metrics`, `crates/domain/src/metrics.rs`, `crates/store/src/metrics.rs` and `migrations/0059_metrics.sql`.
- **Delivery:** issue #84 merged 2026-11-19 (commit `183f5111`, PR #404): migration `0059_metrics.sql`, the pure rules, the read models, the eight actions and the integration tests. The coverage correction followed in commit `f7062f35` (PR #429). Issue #458 merged 2026-11-20 (commit `0a8a6e95`, PR #499): `meteringLive()` renders `measure.inference`.
- **Schema:** `metric_threshold` holds one versioned row per tenant and C0–C5 level; `metric_reconciliation` holds `matched | difference | unavailable` with `numeric(18,6)` figures, a shape CHECK and an incident-card FK. Both tables enable and force RLS. No metric table exists.
- **Proof:** `crates/actions/tests/metrics.rs` has eight integration tests — every metering level sums to its children (tenant 3 calls / 3,150 tokens and every level equal, with an `unattributed` bucket); the run drill-down sums to 4,500 tokens; flow recomputes (throughput 1; lead about 3,600 s, cycle 1,800 s, queue 1,800 s, block 540 s and efficiency 0.35, each within the test's tolerance) and a missing ledger is unavailable; the C0–C5 ladder moves only across recorded threshold versions 1→2→3; a never-refused gate is flagged and one rejection clears it; benefits recompute and an unmeasured baseline is not zero; a dependency slip names the benefits at risk; reconciliation matches 0.002 exactly, opens an incident on the 0.003 difference and records 503 as unavailable.
- **Tenant isolation:** `crates/store/tests/rls_domain.rs::metric_thresholds_are_tenant_isolated` proves tenant A sees only its own threshold and a forged write under A's scope fails WITH CHECK.
- **Live aggregates:** the published snapshot's `measure.json` (generated 2026-11-21T18:50:29Z) reports 609 calls, 9,458,468 tokens (9,374,195 prompt and 84,273 completion), 606 cache misses, 0 hits, 3 unknown cache classes and 0 non-ok calls; by caller, agent_run 604 calls / 9,457,017 tokens and other 5 / 1,451; by model, claude-sonnet-5-5 81 calls / 970,518 tokens, image_gen 3 / 0 and local-llm 525 / 8,487,950. Its note fixes cost as a read-time derivation, not a stored figure.

## Verification

- `cargo test -p conveyor-actions --test metrics` — the eight integration tests listed above.
- `cargo test -p conveyor-store --test rls_domain metric_thresholds_are_tenant_isolated` — tenant isolation of the threshold configuration.
- `python3 scripts/verify-project.py --project T11 --snapshot <published-snapshot>/data` — the manifest, including its governance checks.
- `node docs/design/scripts/check-v2.cjs` — the console checks 9b–9d for the live Metering screen.
- Read `migrations/0059_metrics.sql`, `crates/domain/src/metrics.rs`, `crates/store/src/metrics.rs` and `crates/actions/src/metrics/mod.rs` for the absence of a stored metric.

## Links

- `docs/SPEC_V2.md` §7.5, §10.4 and §12; `acceptance/programme/T11.toml`; `docs/evidence/v2-coverage.json`; `served-spec.lock.json`.
- Issues #84 and #458; commits `183f5111`, `f7062f35` and `0a8a6e95`.
- `crates/actions/tests/metrics.rs`, `crates/store/tests/rls_domain.rs`, `migrations/0059_metrics.sql`.
- `docs/design/v2.js` `meteringLive()`; the snapshot `measure.json`.

## Gap

- **Governance record:** the original charter, Statement of Architecture Work, delivery contract, Phase-G review and closure review were never authored; the contemporaneous record is the merged code, the coverage row and the git history. This set is retrospective.
- **Outputs:** the project closed with `project-brief`, `evidence` and `closure-review` unpublished; this rework publishes them.
- **Manifest:** the green `acceptance/programme/T11.toml` run is the rework's closing gate; no earlier green run is claimed here.
- **Quality family:** eval- and benchmark-backed metrics (first-pass yield, rework rate, defect escapes, eval score, benchmark delta) remain S17–S20; T11's implemented quality evidence is approval- and run-derived.
- **Knowledge metrics:** pack hit rate and lesson promotion rate are `unavailable` until their ledgers exist (T8); they are not zero and not claimed.
- **Threshold values:** no live tenant C0–C5 threshold row is asserted by this record; the mechanism, the closed vocabulary and their tests are what is evidenced.
- **Measurement window:** the snapshot aggregates are the whole ledger at 2026-11-21T18:50:29Z, not a bounded period; the window is an API parameter.
