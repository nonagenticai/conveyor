---
document_id: "01a2758a-525a-7729-ae4f-2d07fb12e8b9"
version: 1
title: "Definition of done — Metrics, metering and maturity (T11)"
project: "T11"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:33:57.224331+00:00"
---

# Definition of done — Metrics, metering and maturity (T11)

## Acceptance criteria

| Scenario | Evidence | Verify |
|---|---|---|
| T11.1 Every metric and metering level recomputes from its rows | `every_metering_level_sums_to_its_children`, `flow_recomputes_and_knowledge_rates_are_null_without_rows`, `rework_rate_is_a_read_time_ratio_over_runs_and_approvals` — PASS at `0dc1eb8` | `cargo test -p conveyor-actions --test metrics every_metering_level_sums_to_its_children` and the two further filters |
| T11.2 A run drill-down sums to its call rows | `the_run_drilldown_sums_to_the_call_rows` — PASS at `0dc1eb8` | `cargo test -p conveyor-actions --test metrics the_run_drilldown_sums_to_the_call_rows` |
| T11.3 Reconciliation is exact or opens an incident | `reconciliation_is_exact_or_opens_an_incident`, `an_unpriced_period_refuses_an_exact_reconciliation`, `a_malformed_billing_rollup_is_refused_not_read_as_zero` — PASS at `0dc1eb8` | `cargo test -p conveyor-actions --test metrics reconciliation_is_exact_or_opens_an_incident` and the two further filters |
| T11.4 A maturity level moves only on a threshold crossing | `a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold` — PASS at `0dc1eb8` | `cargo test -p conveyor-actions --test metrics a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold` |
| T11.5 Threshold configuration is tenant-isolated | `metric_thresholds_are_tenant_isolated` at `crates/store/tests/rls_domain.rs:210` — PASS at `0dc1eb8` | `cargo test -p conveyor-store --test rls_domain metric_thresholds_are_tenant_isolated` |
| T11.6 A gate that never refused is flagged | `a_gate_with_no_refusal_is_flagged_and_one_refusal_clears_it` — PASS at `0dc1eb8` | `cargo test -p conveyor-actions --test metrics a_gate_with_no_refusal_is_flagged_and_one_refusal_clears_it` |
| T11.7 MSP programme metrics recompute and an unmeasured baseline is named | `realised_versus_planned_recomputes_and_an_unmeasured_baseline_is_not_zero`, `a_dependency_slip_names_the_benefits_it_puts_at_risk` — PASS at `0dc1eb8` | the two `cargo test -p conveyor-actions --test metrics` filters |
| T11.8 The Metering screen renders the live aggregates | #458 closed; `check-v2.cjs:532-542` asserts live caller and model rows, the cache-hit total, no fixture number and the cost note | `node docs/design/scripts/check-v2.cjs` and `node docs/design/scripts/check-console.cjs` |

## Evidence at completion

#84 recorded PASS for all 17 scenarios at `0dc1eb8` and closed with PR #404; #458 closed after wiring the Metering screen to `measure.inference`, replacing the fixture roll-up and changing the coverage class. The seed's T11 row reads `status: closed`, `measured_status: built`, `tranche: 1`. The named test functions are present in the tree at this baseline; the PASS verdicts are the units' recorded evidence, not a re-run for this document. The live reconciliation half awaits a deployed `billing_service` and is recorded then, per #84's deployment prerequisite.

## Repo gate

The unit's recorded gate: clippy `--all-targets -D warnings`, fmt, registry, parity, the 17 scenarios, RLS, seed/schema/programme and `--check-lock`, with the full workspace suite in the PR's checks job. The historical #84 DoD names `rbuild --gate`; that route is retired — the compile/lint verdict is the repository's GitHub-hosted preflight and the PR's CI. #458's gate adds the console contract checks.

## Merge and closure

#84 was delivered as PR #404 and the issue is closed; #458 is closed with its branch. T11 closes at tranche 1, where its expected outputs and the closure-review are recorded by the programme record. The tranche-1 review decision remains the sponsoring group's act, not this project's.

## Links

- `docs/SPEC_V2.md` §12 T11 row; #84 (PR #404); #458; the seed's T11 row.
