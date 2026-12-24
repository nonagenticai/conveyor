---
document_id: "01a2805e-0882-7686-80cb-6cfee3416f95"
version: 1
title: "Epic — S11 Processes, steps and SOPs — executable documentation"
project: "S11"
unit: "S11"
category: "epic"
published_at: "2026-12-16T19:39:51.312087+00:00"
---

# Epic — S11 Processes, steps and SOPs — executable documentation

## Epic

S11's gate is author → publish → execute a procedure run; §7 adds the gate, refusal, retry and publish-time proofs.

The project row `01a1d039-0d2d-7ec6-aef0-4096ea66e7a4` is `active` at version 16 (tranche 6, phase G). Plan: docs/plans/slices/S11-procedures.md

Acceptance is discharged by `acceptance/programme/S11.toml` and its executable capability check `S11-procedure-gate` (`scripts/check-s11-procedure-gate.py --self-test`): the named tests exercise the declared gate clause by clause: author → publish → execute a procedure run; §7 adds the gate, refusal, retry and publish-time proofs.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| S11's gate is author → publish → execute a procedure run | proved by the named executable tests, bound by `S11-procedure-gate` | `crates/actions/tests/process.rs::the_family_lifecycle_over_http`, `crates/actions/tests/procedures.rs::create_update_publish_and_retire_over_http`, `crates/actions/tests/process.rs::publish_freezes_the_revision_and_emits_one_event`, `crates/actions/tests/procedures.rs::one_published_version_per_key_and_only_one_draft`, `crates/actions/tests/process_start.rs::start_materialises_the_run_and_enqueues_the_first_step`, `crates/actions/tests/process_start.rs::only_the_published_version_can_start`, `crates/actions/tests/process_step.rs::a_step_claims_runs_and_records_its_resolved_input_and_output`, `crates/actions/tests/process_step.rs::a_step_chains_the_next_position_and_the_last_step_succeeds_the_run` |
| §7 adds the gate, refusal, retry and publish-time proofs. | proved by the named executable tests, bound by `S11-procedure-gate` | `crates/actions/tests/process_step.rs::a_gated_step_parks_on_an_approval_without_invoking_anything`, `crates/actions/tests/process_step.rs::an_approved_gate_records_the_step_once_without_invoking_an_action`, `crates/actions/tests/process_step.rs::a_rejected_gate_with_fail_closes_the_run_and_skips_the_rest`, `crates/actions/tests/process_step.rs::an_expired_gate_applies_the_steps_on_error`, `crates/actions/tests/process.rs::publish_refusals_are_named_slugs`, `crates/actions/tests/process_step.rs::an_unresolved_template_is_a_recorded_failure_not_a_crash`, `crates/actions/tests/process_start.rs::a_card_type_mismatch_is_refused_and_a_typeless_process_is_not`, `crates/actions/tests/process_start.rs::a_second_start_for_the_same_card_is_refused`, `crates/actions/tests/process_step.rs::retry_appends_a_new_attempt_and_stops_at_the_cap`, `crates/actions/tests/process_step.rs::a_member_may_not_publish_an_action_they_cannot_invoke`, `crates/actions/tests/process_publish_audit_gate.rs::a_high_finding_refuses_the_first_publish_and_an_acknowledgement_overrides_it` |
| `S11-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s11-procedure-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s11.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S11.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfe-ac60-7dd3-afd2-5f75864eb34e` (version 2, status `live`).

- Phase-G compliance review `01a28000-7dbd-7699-b8cf-6001bea1e0df` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `S11` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S11.json` and `docs/evidence/rework/S11/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 7 |
| Risk reduction / opportunity enablement | 7 |
| Job size | 8 |
| **WSJF** | **(8 + 7 + 7) / 8 = 2.8** |

The inputs are 1 accepted WBS deliverable(s): `01a2286d-ec76-7a48-8d93-036454d9df3c` — Executable documentation — a published process of steps, a versioned SOP per step, and an immutable run trace.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S06` Control plane — claims, runs, approvals, andon, comms and notifications
- needs `S07` Requirements, catalogues, revisions, quality scoring, search


## Links

- Plan: `docs/plans/slices/S11-procedures.md`.

- Acceptance: `acceptance/programme/S11.toml`, `scripts/check-s11-procedure-gate.py`, `scripts/ci/tests/test_audit_s11.py`, evidence `docs/evidence/rework/S11.json`.

- Issues: #5.

- Review and contract: review `01a28000-7dbd-7699-b8cf-6001bea1e0df`, contract `01a23cfe-ac60-7dd3-afd2-5f75864eb34e`.
