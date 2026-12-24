---
document_id: "01a2805e-6a7e-7493-95c3-010267a50dec"
version: 1
title: "Epic — S17 Native benchmark harness"
project: "S17"
unit: "S17"
category: "epic"
published_at: "2026-12-16T19:40:16.345635+00:00"
---

# Epic — S17 Native benchmark harness

## Epic

`conveyor-bench` is absorbed: the conveyor becomes the whole measurement loop — seed the SWE-bench subset, produce a patch per instance for an arm, run the graded test in a sandbox, parse the log with a ported swebench parser, resolve it, store the verdict, and compare runs.

The project row `01a1d039-0d30-794f-bd53-c72986b18e60` is `active` at version 18 (tranche 5, phase G). Plan: docs/plans/slices/S17-benchmark-harness.md

Acceptance is discharged by `acceptance/programme/S17.toml` and its executable capability check `S17-benchmark-gate` (`scripts/check-s17-benchmark-gate.py --self-test`): the named tests and anchors exercise the declared gate clause by clause: conveyor-bench is absorbed; the conveyor becomes the whole measurement loop; it seeds the SWE-bench subset, produces a patch per instance for an arm, runs the graded test in a sandbox, parses the log with a ported swebench parser, resolves it, stores the verdict, and compares runs.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| conveyor-bench is absorbed | proved by the named executable tests, bound by `S17-benchmark-gate` | `crates/domain/tests/benchmark_specgen.rs::every_golden_script_is_reproduced_byte_for_byte`, `crates/actions/tests/benchmark_parity.rs::every_banked_log_reproduces_its_banked_verdict`, `apps/server/tests/benchmark_improvement.rs::the_loop_reads_and_compares_through_the_public_actions`, `apps/server/tests/sandbox_live.rs::the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes` |
| the conveyor becomes the whole measurement loop | proved by the named executable tests, bound by `S17-benchmark-gate` | `apps/server/tests/benchmark_jobs.rs::the_driver_starts_grades_and_finishes_a_control_run`, `apps/server/tests/benchmark_producer.rs::the_process_arm_collects_the_typed_patch_once`, `apps/server/tests/benchmark_producer.rs::the_baseline_arm_fetches_the_source_and_records_a_patch`, `apps/server/tests/benchmark_improvement.rs::the_loop_reads_and_compares_through_the_public_actions` |
| seed the SWE-bench subset | proved by the named executable tests, bound by `S17-benchmark-gate` | `crates/domain/tests/benchmark_specgen.rs::every_golden_script_is_reproduced_byte_for_byte`, `crates/domain/tests/benchmark_specgen.rs::every_golden_instance_names_a_parser_we_can_run`, `crates/api/tests/benchmark_rls.rs::the_benchmark_tables_are_isolated_and_the_seed_is_immutable`, `crates/store/tests/benchmark_session.rs::the_session_projection_omits_the_gold_patch_and_pass_to_pass` |
| produce a patch per instance for an arm | proved by the named executable tests, bound by `S17-benchmark-gate` | `apps/server/tests/benchmark_producer.rs::the_process_arm_collects_the_typed_patch_once`, `apps/server/tests/benchmark_producer.rs::the_baseline_arm_fetches_the_source_and_records_a_patch`, `apps/server/tests/benchmark_producer.rs::the_snapshot_allowed_actions_are_the_model_tool_surface_and_the_workspace_is_the_patch`, `crates/api/tests/benchmark_arm.rs::the_conveyor_arm_refuses_what_it_cannot_measure`, `crates/api/tests/benchmark_arm.rs::a_ready_subject_is_measurable_and_the_run_pins_its_version` |
| run the graded test in a sandbox | proved by the named executable tests, bound by `S17-benchmark-gate` | `apps/server/tests/benchmark_jobs.rs::the_driver_starts_grades_and_finishes_a_control_run`, `apps/server/tests/benchmark_jobs.rs::the_manifest_carries_the_isolation_contract`, `apps/server/tests/benchmark_jobs.rs::the_runner_script_keeps_swebench_order_and_markers`, `apps/server/tests/sandbox_live.rs::the_live_sandbox_lifecycle_creates_runs_reads_logs_and_deletes` |
| parse the log with a ported swebench parser | proved by the named executable tests, bound by `S17-benchmark-gate` | `crates/domain/tests/benchmark_specgen.rs::every_golden_instance_names_a_parser_we_can_run`, `crates/actions/tests/benchmark_parity.rs::every_banked_log_reproduces_its_banked_verdict` |
| resolve it | proved by the named executable tests, bound by `S17-benchmark-gate` | `crates/actions/tests/benchmark_parity.rs::every_banked_log_reproduces_its_banked_verdict`, `crates/domain/tests/benchmark_specgen.rs::every_golden_script_yields_its_test_command` |
| store the verdict | proved by the named executable tests, bound by `S17-benchmark-gate` | `crates/store/tests/benchmark_session.rs::recording_a_terminal_outcome_clears_the_session_binding`, `apps/server/tests/benchmark_jobs.rs::the_driver_starts_grades_and_finishes_a_control_run`, `crates/actions/tests/benchmark_run_counts.rs::the_measured_shape_publishes_its_real_denominator` |
| compare runs | proved by the named executable tests, bound by `S17-benchmark-gate` | `crates/actions/tests/benchmark_parity.rs::the_banked_comparable_pair_is_p_0289_and_the_oracle_mismatch_is_refused`, `crates/api/tests/benchmark_trend.rs::the_trend_reads_each_point_against_the_promoted_baseline`, `apps/server/tests/benchmark_improvement.rs::the_loop_reads_and_compares_through_the_public_actions` |

## Enablers

- Execution: `scripts/check-s17-benchmark-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s17.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S17.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23d02-d4c0-77a1-8c90-c06d4c49530b` (version 2, status `live`).

- Phase-G compliance review `01a28012-05b2-7dc5-91ac-5349167d176a` (level `compliant`), recorded under published delegation `01a2757e-5905-778d-bf46-25155d50a106`.

- Published record: 34 outputs for `S17` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S17.json` and `docs/evidence/rework/S17/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 6 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 8 |
| **WSJF** | **(6 + 8 + 8) / 8 = 2.8** |

The inputs are 1 accepted WBS deliverable(s): `01a22841-faaf-715e-ad41-95d7530f342d` — S17 native benchmark harness — the retrospective active record.


## Dependencies

- needs `S02` Skeleton — workspace, tenancy, auth, jobs, SSE
- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S09` Documents, repositories, secrets, workers UI, reports/metrics, billing display


## Links

- Plan: `docs/plans/slices/S17-benchmark-harness.md`.

- Acceptance: `acceptance/programme/S17.toml`, `scripts/check-s17-benchmark-gate.py`, `scripts/ci/tests/test_audit_s17.py`, evidence `docs/evidence/rework/S17.json`.

- Issues: #11, #635.

- Review and contract: review `01a28012-05b2-7dc5-91ac-5349167d176a`, contract `01a23d02-d4c0-77a1-8c90-c06d4c49530b`.
