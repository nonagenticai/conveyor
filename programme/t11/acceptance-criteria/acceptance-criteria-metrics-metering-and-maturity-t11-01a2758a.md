---
document_id: "01a2758a-2975-77de-9c0b-2c60ed4c0e09"
version: 1
title: "Acceptance criteria — Metrics, metering and maturity (T11)"
project: "T11"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:33:43.317239+00:00"
---

# Acceptance criteria — Metrics, metering and maturity (T11)

## Scenarios

- @verify=T11.1 — every metric and metering level recomputes from its rows; an unattributed call has its own bucket; reading writes no metric row.
- @verify=T11.2 — a run's drill-down returns its steps and calls and their spend sums to the run total.
- @verify=T11.3 — reconciliation is exact or opens an incident: a match records the totals, a difference opens an incident card with both totals and the delta, an unreachable service is unavailable, never a zero.
- @verify=T11.4 — a C0–C5 level changes only when measured evidence crosses the recorded threshold, and the result names the threshold version.
- @verify=T11.5 — threshold configuration and computed levels are tenant-isolated.
- @verify=T11.6 — a gate with approvals and no refusal is listed as never-refused with its count; one rejecting decision clears the flag.
- @verify=T11.7 — benefits realised versus planned, tranche gate outcomes and benefit-at-risk recompute from the MSP rows, and a null baseline reads `unmeasured`.
- @verify=T11.8 — the Metering console screen renders the snapshot's live `measure.inference` rows and shows no fixture number.

## Verify commands

- T11.1 — `cargo test -p conveyor-actions --test metrics every_metering_level_sums_to_its_children` and `cargo test -p conveyor-actions --test metrics flow_recomputes_and_knowledge_rates_are_null_without_rows` and `cargo test -p conveyor-actions --test metrics rework_rate_is_a_read_time_ratio_over_runs_and_approvals`
- T11.2 — `cargo test -p conveyor-actions --test metrics the_run_drilldown_sums_to_the_call_rows`
- T11.3 — `cargo test -p conveyor-actions --test metrics reconciliation_is_exact_or_opens_an_incident` and `cargo test -p conveyor-actions --test metrics an_unpriced_period_refuses_an_exact_reconciliation` and `cargo test -p conveyor-actions --test metrics a_malformed_billing_rollup_is_refused_not_read_as_zero`
- T11.4 — `cargo test -p conveyor-actions --test metrics a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold`
- T11.5 — `cargo test -p conveyor-store --test rls_domain metric_thresholds_are_tenant_isolated`
- T11.6 — `cargo test -p conveyor-actions --test metrics a_gate_with_no_refusal_is_flagged_and_one_refusal_clears_it`
- T11.7 — `cargo test -p conveyor-actions --test metrics realised_versus_planned_recomputes_and_an_unmeasured_baseline_is_not_zero` and `cargo test -p conveyor-actions --test metrics a_dependency_slip_names_the_benefits_it_puts_at_risk`
- T11.8 — `node docs/design/scripts/check-v2.cjs` and `node docs/design/scripts/check-console.cjs`

## Results

| Id | Result | Where |
|---|---|---|
| T11.1 | PASS at `0dc1eb8` | #84's Evidence at completion (P1.1, P1.2, P1.4) |
| T11.2 | PASS at `0dc1eb8` | #84 (P1.3) |
| T11.3 | PASS at `0dc1eb8` | #84 (P2.1–P2.3) |
| T11.4 | PASS at `0dc1eb8` | #84 (P3.1–P3.3) |
| T11.5 | PASS at `0dc1eb8` | #84 (P3.4, `rls_domain`) |
| T11.6 | PASS at `0dc1eb8` | #84 (P4.1, P4.2) |
| T11.7 | PASS at `0dc1eb8` | #84 (P5.1–P5.4) |
| T11.8 | closed | #458's console checks in `check-v2.cjs` |

Honest scope: the named test functions are present in the tree at this baseline (`crates/actions/tests/metrics.rs`, 1171 lines; `crates/store/tests/rls_domain.rs:210`); the PASS verdict is #84's recorded evidence at `0dc1eb8`, not a re-run made for this document. #84's final DoD snapshot still showed the merge box unchecked, while the issue now reads CLOSED and #458's body — written after it — states that #84 built the engine and is closed.

## Status

met — T11 is closed with `measured_status: built`; both units are closed (#84 with PR #404, #458 with its console branch). The live half of P2 — a real `billing_service` answer — is recorded when the platform is deployed, as #84's deployment prerequisite states; no unit gates on it.

## Links

- `docs/SPEC_V2.md` §12 T11 row; #84; #458; the seed's T11 row.
