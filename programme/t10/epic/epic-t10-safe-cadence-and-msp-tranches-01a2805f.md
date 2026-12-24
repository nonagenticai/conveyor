---
document_id: "01a2805f-30fe-7075-bf5e-b7719a2f966f"
version: 1
title: "Epic — T10 SAFe cadence and MSP tranches"
project: "T10"
unit: "T10"
category: "epic"
published_at: "2026-12-16T19:41:08.250731+00:00"
---

# Epic — T10 SAFe cadence and MSP tranches

## Epic

PI planning materialises cards from the backlog by WSJF within WIP; a deliverable without evidence cannot demo; retro produces lessons; an end-of-tranche review with no baselines, benefit status or risk evidence is refused; a transition that never measured its baseline cannot report the benefit realized

The project row `01a1d039-0d36-70c1-a5e8-f50956c5e3f9` is `active` at version 19 (tranche 4, phase G). SPEC_V2 slice T10 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T10.toml` and its executable capability check `T10-cadence-gate` (`scripts/check-t10-cadence-gate.py --self-test`): the named tests discharge the declared gate clause by clause: PI planning materialises cards from the backlog by WSJF within WIP; a deliverable without evidence cannot demo; retro produces lessons; an end-of-tranche review with no baselines, benefit status or risk evidence is refused; a transition that never measured its baseline cannot report the benefit realized

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| PI planning materialises cards from the backlog by WSJF within WIP | proved by the named executable tests, bound by `T10-cadence-gate` | `crates/store/tests/programme_cadence.rs::materialisation_respects_wip_slots`, `crates/store/tests/programme_cadence.rs::wsjf_is_computed_not_stored`, `crates/actions/tests/cadence_execution.rs::a_pi_plan_selects_items_and_records_the_planning_cadence`, `crates/actions/tests/pi_plan_approval.rs::an_approved_plan_still_respects_the_wip_limit` |
| a deliverable without evidence cannot demo | proved by the named executable tests, bound by `T10-cadence-gate` | `crates/actions/tests/cadence_execution.rs::a_demo_records_one_approval_and_refuses_an_evidenceless_deliverable`, `crates/store/tests/demo_gate.rs::a_credit_needs_typed_evidence`, `crates/actions/tests/cadence_t10.rs::the_t10_cadence_properties_hold` |
| retro produces lessons | proved by the named executable tests, bound by `T10-cadence-gate` | `crates/actions/tests/cadence_execution.rs::a_retro_turns_each_finding_into_an_evidenced_lesson`, `crates/actions/tests/demo_credit.rs::a_retro_close_without_a_lesson_is_refused_and_stays_open`, `crates/actions/tests/demo_credit.rs::a_retro_close_writes_the_lesson_and_a_systemic_candidate` |
| an end-of-tranche review with no baselines, benefit status or risk evidence is refused | proved by the named executable tests, bound by `T10-cadence-gate` | `crates/store/tests/tranche_review.rs::a_review_without_evidence_is_refused`, `crates/store/tests/tranche_review.rs::a_review_refuses_evidence_ids_that_do_not_resolve`, `crates/store/tests/tranche_review.rs::a_review_refuses_an_unapproved_or_wrong_kind_baseline`, `crates/actions/tests/tranche_review_evidence.rs::a_review_without_blueprint_alignment_is_refused` |
| a transition that never measured its baseline cannot report the benefit realized | proved by the named executable tests, bound by `T10-cadence-gate` | `crates/actions/tests/benefit_evaluation.rs::a_benefit_with_no_baseline_measurement_is_not_realisable`, `crates/store/tests/benefit_transition.rs::a_missing_baseline_cannot_claim_realization`, `crates/actions/tests/benefit_lifecycle.rs::a_realized_status_needs_a_complete_transition`, `crates/actions/tests/benefit_lifecycle.rs::a_placeholder_baseline_is_refused` |
| `T10-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-t10-cadence-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t10.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T10.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23ac4-7142-71e8-a5d1-8220d43b757a` (version 2, status `live`).

- Phase-G compliance review `01a28013-1360-7410-8210-ad3ce8517c2b` (level `consistent`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 43 outputs for `T10` across 26 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, benefits-diagram, candidate-solutions, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, ...).

- Evidence: `docs/evidence/rework/T10.json` and `docs/evidence/rework/T10/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 7 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 8 |
| **WSJF** | **(8 + 7 + 8) / 8 = 2.9** |

The inputs are 1 accepted WBS deliverable(s): `01a20289-78c8-70b5-98ce-784f39be9408` — SAFe cadence and MSP tranches — WSJF materialisation, demo evidence, retro lessons, tranche review and benefit realisation.


## Dependencies

- needs `T1` Plan spine
- needs `T3` PM job
- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T10.toml`, `scripts/check-t10-cadence-gate.py`, `scripts/ci/tests/test_audit_t10.py`, evidence `docs/evidence/rework/T10.json`.

- Issues: #82, #502.

- Review and contract: review `01a28013-1360-7410-8210-ad3ce8517c2b`, contract `01a23ac4-7142-71e8-a5d1-8220d43b757a`.
