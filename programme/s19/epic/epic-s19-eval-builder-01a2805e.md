---
document_id: "01a2805e-cab1-712d-9970-042cc31e848a"
version: 1
title: "Epic — S19 Eval builder"
project: "S19"
unit: "S19"
category: "epic"
published_at: "2026-12-16T19:40:42.171644+00:00"
---

# Epic — S19 Eval builder

## Epic

S19 is accepted when its twelve-step gate is green: ten tables RLS-forced and `0026` in the ledger, the second pending sign-off refused, no run without both sign-offs, the answer key unreachable from the subject input, the held-out wall enforced by access, a failed attempt unable to occupy its `(case,rep)` slot, cost derived with no cost column, the oracle ≈100% and null ≈0% controls, the variant grammar and grade shape enforced as database invariants, no answer-key or sign-off action machine-reachable, the served surface matching the lock, and `rbuild --gate`.

The project row `01a1d039-0d31-77b6-80e2-1c7205d63f99` is `active` at version 16 (tranche 8, phase G). Plan: docs/plans/slices/S19-eval-builder.md

Acceptance is discharged by `acceptance/programme/S19.toml` and its executable capability check `S19-eval-gate` (`scripts/check-s19-eval-gate.py --self-test`): the twelve-step gate is bound clause by clause to named executable tests and actions: ten tables RLS-forced and 0026 in the ledger, the second pending sign-off refused, no run without both sign-offs, the answer key unreachable from the subject input, the held-out wall enforced by access, a failed attempt unable to occupy its `(case,rep)` slot, cost derived with no cost column, the oracle ≈100% and null ≈0% controls, the variant grammar and grade shape enforced as database invariants, no answer-key or sign-off action machine-reachable, the served surface matching the lock, and the current CI equivalent of the retired `rbuild --gate`

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| ten tables RLS-forced and `0026` in the ledger | proved by the named executable tests, bound by `S19-eval-gate` | `crates/store/tests/eval_schema.rs::ten_tables_rls_forced_and_0026_applied` |
| the second pending sign-off refused | proved by the named executable tests, bound by `S19-eval-gate` | `crates/store/tests/eval_signoff_idx.rs::a_second_pending_signoff_is_refused` |
| no run without both sign-offs | proved by the named executable tests, bound by `S19-eval-gate` | `crates/actions/tests/eval_signoff_gate.rs::both_signoffs_a_metric_and_a_locked_split_are_what_makes_an_eval_ready`, `crates/actions/tests/eval_runs.rs::start_names_every_missing_gate_in_one_answer` |
| the answer key unreachable from the subject input | proved by the named executable tests, bound by `S19-eval-gate` | `crates/domain/tests/eval_isolation.rs::subject_input_carries_no_expected_bytes`, `crates/domain/tests/eval_grade.rs::the_answer_key_never_reaches_the_subject_request` |
| the held-out wall enforced by access | proved by the named executable tests, bound by `S19-eval-gate` | `crates/api/tests/eval_heldout.rs::an_agent_reads_the_instrument_but_never_the_held_out_half` |
| a failed attempt unable to occupy its `(case,rep)` slot | proved by the named executable tests, bound by `S19-eval-gate` | `crates/store/tests/eval_slot.rs::a_result_slot_is_unique_and_a_failed_attempt_never_fills_it`, `apps/server/tests/eval_controls.rs::an_induced_error_is_a_classified_attempt_and_never_a_slot` |
| cost derived with no cost column | proved by the named executable tests, bound by `S19-eval-gate` | `crates/store/tests/eval_constraints.rs::no_eval_table_has_a_cost_column`, `crates/actions/tests/eval_report.rs::every_amount_is_derived_from_the_ledger_and_the_remainder_is_explicit`, `crates/actions/tests/eval_accounting.rs::the_report_and_the_climb_agree_to_the_cent_on_the_same_model` |
| the oracle ≈100% and null ≈0% controls | proved by the named executable tests, bound by `S19-eval-gate` | `apps/server/tests/eval_controls.rs::the_oracle_scores_one_through_the_runner_and_grader`, `apps/server/tests/eval_controls.rs::the_null_scores_zero_through_the_runner_and_grader`, `crates/domain/tests/eval_grade.rs::the_oracle_scores_every_case_and_the_null_scores_none` |
| the variant grammar and grade shape enforced as database invariants | proved by the named executable tests, bound by `S19-eval-gate` | `crates/store/tests/eval_constraints.rs::a_bad_variant_a_scalar_grade_and_a_long_label_are_refused_by_name` |
| no answer-key or sign-off action machine-reachable | proved by the named executable tests, bound by `S19-eval-gate` | `crates/actions/tests/registry.rs::no_eval_signoff_or_answer_key_action_is_machine_reachable` |
| the served surface matching the lock | proved by the named executable tests, bound by `S19-eval-gate` | `crates/actions/tests/schema_contract.rs::the_lock_matches_the_served_document`, `scripts/ci/served-spec-lock.sh::--check` |
| `rbuild --gate` | proved by the named executable tests, bound by `S19-eval-gate` | `scripts/ci/tests/gate_text.sh::check_route docs/plans/slices/S19-eval-builder.md S19` |

## Enablers

- Execution: `scripts/check-s19-eval-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s19.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S19.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23d04-14bb-7770-9346-b8dd7e7fe874` (version 2, status `live`).

- Phase-G compliance review `01a28011-55c9-71a6-8c01-ad254058f119` (level `compliant`), recorded under published delegation `01a2757e-5905-778d-bf46-25155d50a106`.

- Published record: 35 outputs for `S19` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S19.json` and `docs/evidence/rework/S19/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 6 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 8 |
| **WSJF** | **(8 + 6 + 8) / 8 = 2.8** |

The inputs are 1 accepted WBS deliverable(s): `01a22942-0301-7741-8577-7f9d31e64a75` — The eval builder — a versioned eval instrument with signed inputs and grading, pilot and baseline runs, per-case transcripts, a recomputable report with a confidence interval and an audit, the answer key unreachable and cost derived from the inference ledger.


## Dependencies

- needs `S02` Skeleton — workspace, tenancy, auth, jobs, SSE
- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S06` Control plane — claims, runs, approvals, andon, comms and notifications
- needs `S09` Documents, repositories, secrets, workers UI, reports/metrics, billing display
- needs `S10` Copilot / AG-UI — one action surface, proposals, conversations
- needs `S11` Processes, steps and SOPs — executable documentation
- needs `S16` Inference ledger and prompt audit


## Links

- Plan: `docs/plans/slices/S19-eval-builder.md`.

- Acceptance: `acceptance/programme/S19.toml`, `scripts/check-s19-eval-gate.py`, `scripts/ci/tests/test_audit_s19.py`, evidence `docs/evidence/rework/S19.json`.

- Issues: #13, #31.

- Review and contract: review `01a28011-55c9-71a6-8c01-ad254058f119`, contract `01a23d04-14bb-7770-9346-b8dd7e7fe874`.
