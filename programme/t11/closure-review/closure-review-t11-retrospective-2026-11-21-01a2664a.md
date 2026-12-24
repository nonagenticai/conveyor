---
document_id: "01a2664a-5192-722c-9bce-f446212c2c93"
version: 1
title: "Closure review — T11 (retrospective, 2026-11-21)"
project: "T11"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:17:08.699529+00:00"
---

# Closure review — T11 Metrics, metering and maturity (retrospective, 2026-11-21)

## Outcome vs acceptance

The SPEC_V2 §12 gate has four clauses. Each is met on the committed evidence:

- **Every metric and every metering level recomputes from rows.** `metrics.flow`, `metrics.job`, `metrics.usage`, `metrics.programme` and `metrics.maturity` are read-time aggregates; migration `0059_metrics.sql` adds only `metric_threshold` and `metric_reconciliation`, and `crates/actions/tests/metrics.rs::a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold` shows that the reads write no metric row. `::every_metering_level_sums_to_its_children` proves tenant, department, programme, project, job, run, step and call all sum to the same 3 calls and 3,150 tokens, with an `unattributed` bucket for the `caller_kind='other'` call; `::the_run_drilldown_sums_to_the_call_rows` proves the steps and calls sum to the run.
- **The reconciliation with `billing_service` is exact or opens an incident.** `crates/actions/tests/metrics.rs::reconciliation_is_exact_or_opens_an_incident` matches 0.002 exactly, returns `difference` with delta 0.001 on 0.003 and opens an `incident` card whose meta carries both figures, and records a 503 as `unavailable` with null figures and the upstream error. `crates/domain/src/metrics.rs::reconciliation_is_exact_to_six_decimals` fixes the precision.
- **A C0–C5 level changes only when the measured evidence crosses its recorded threshold.** `::a_level_moves_only_when_the_evidence_crosses_the_recorded_threshold` shows C1 at version 1, a rejection that changes the evidence but keeps the level, a raised threshold version 2 that drops it to C0 with the evidence unchanged, and a lowered version 3 that returns it; a missing metric never lifts a level and `current_level` stops at the first gap.
- **A gate that never refused is flagged.** `::a_gate_with_no_refusal_is_flagged_and_one_refusal_clears_it` puts `tranche_review` (3 approvals, 0 rejections) in `never_refused`, clears it on one rejection, and leaves `benefit_review` untouched.

The accompanying delivery scope is present: the flow family (`::flow_recomputes_and_a_missing_ledger_is_unavailable`: throughput 1, with lead about 3,600 s, cycle 1,800 s, queue 1,800 s, block 540 s and efficiency 0.35, each within the test's tolerance) with missing knowledge ledgers reported as unavailable; the MSP benefit metrics (`::realised_versus_planned_recomputes_and_an_unmeasured_baseline_is_not_zero`, `::a_dependency_slip_names_the_benefits_it_puts_at_risk`); the eight actions at 8/8 coverage, 3/3 modules and 2/2 tables; and the console Metering screen from #458, which reads the snapshot's `measure.inference` (609 calls, 9,458,468 tokens on 2026-11-21T18:50:29Z) and shows no fixture number when the section is absent.

The project closed with four conformance findings: P0 `closed_without_closure_review`, P1 `contract_missing`, P1 `mandatory_artefacts` (all seven A–D artefacts) and P1 `unpublished_declared_output` (closure-review, evidence, project-brief). This rework produces the seven artefacts, the Statement of Architecture Work, the delivery contract, the Phase-G review and all three declared outputs; the findings are closed by this record.

## Evidence

- **Manifest:** `acceptance/programme/T11.toml`, run by `scripts/verify-project.py` against the published snapshot at the re-close; its checks cover the project, baseline, charter, closure outputs, delivery contract, Phase-G review, distinct closure approver, waivers, tranche-1 cadence, PI plan, PI objectives, WSJF inputs, demo credits and lessons.
- **Coverage:** `docs/evidence/v2-coverage.json` — `actions:metrics` `exists`; T11 `built`, 8/8 actions, 3/3 modules, 2/2 tables, gap null.
- **Code and schema:** `migrations/0059_metrics.sql` (two tables, FORCE RLS and the shape CHECK), `crates/domain/src/metrics.rs` (nine evidence names, C0–C5, six-decimal reconcile), `crates/store/src/metrics.rs` (the read models), `crates/actions/src/metrics/mod.rs` (the eight actions), `served-spec.lock.json` (the eight served contracts).
- **Tests:** `crates/actions/tests/metrics.rs` (eight integration tests) and `crates/store/tests/rls_domain.rs::metric_thresholds_are_tenant_isolated`.
- **Console:** `docs/design/v2.js` `meteringLive()`; `docs/design/scripts/check-v2.cjs` 9b–9d; the snapshot `measure.json` generated 2026-11-21T18:50:29Z.
- **Delivery record:** issue #84 merged 2026-11-19 (commit `183f5111`, PR #404); coverage correction `f7062f35` (PR #429); issue #458 merged 2026-11-20 (commit `0a8a6e95`, PR #499).
- **Artefacts:** the seven A–D artefacts produced in this rework, the Statement of Architecture Work, the delivery contract, the charter and this closure review.

## Open items

- **Original governance record: not recoverable.** No charter, Statement of Architecture Work, delivery contract, Phase-G review or closure review was authored before the project closed. This set is retrospective and does not claim contemporaneous intent.
- **Eval- and benchmark-backed quality metrics:** first-pass yield, rework rate, defect escapes, eval score and benchmark delta remain with S17–S20, which own the `eval*` and `benchmark*` ledgers; T11 delivers the approval- and run-derived quality figures only.
- **Knowledge metrics:** pack hit rate and lesson promotion rate are unavailable until T8's ledgers exist and are reported with that reason, never zero.
- **Threshold calibration:** the versioned configuration and its closed evidence vocabulary are delivered and tested; this record does not assert a live tenant threshold row, because none is visible in the 2026-11-21 snapshot.
- **Per-tool health and retirement:** the per-tool calls, success rate, p95 latency and zero-use retirement of SPEC_V2 §11.9 belong to the tool platform, not T11.
- **Measurement window:** the snapshot's inference aggregates are all-time at 2026-11-21T18:50:29Z; a bounded period is an API parameter, not a stored roll-up.

## Decision

Record the compliance level **compliant** on the delivered code and its committed tests. Close the P0 `closed_without_closure_review` and the P1 `contract_missing`, `mandatory_artefacts` and `unpublished_declared_output` findings: the seven A–D artefacts, the Statement of Architecture Work, the delivery contract, the Phase-G review, the project brief, the evidence page and this closure review are produced and published by the 2026-11-21 rework. Re-close T11 against the green manifest `acceptance/programme/T11.toml`, with closure output `closure-review` and a closure gate decided by an approver other than its requester. This is a retrospective record under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; it states the evidence that exists and does not claim a contemporaneous review that was never written.
