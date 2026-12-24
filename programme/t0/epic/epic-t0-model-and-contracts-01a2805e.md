---
document_id: "01a2805e-ca3c-753d-b989-1b9b98aacecb"
version: 1
title: "Epic — T0 Model and contracts"
project: "T0"
unit: "T0"
category: "epic"
published_at: "2026-12-16T19:40:42.618332+00:00"
---

# Epic — T0 Model and contracts

## Epic

The A–D set is approved; the project re-closes through the one gate.

The project row `01a1d039-0d32-7734-98da-fb7f1e2386c7` is `active` at version 17 (tranche 0, phase G). SPEC_V2 slice T0 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T0.toml` and its executable capability check `T0-ad-gate` (`scripts/check-t0-ad-gate.py --self-test`): the named tests and snapshot record prove the declared gate clause by clause: the A–D set is approved; the project re-closes through the one gate.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| The A–D set is approved | proved by the named executable tests, bound by `T0-ad-gate` | `crates/actions/tests/togaf_profile_gates.rs::an_absent_or_partial_profile_set_does_not_satisfy_the_gate`, `crates/actions/tests/togaf_artifact_requirements.rs::an_artefact_can_be_bound_to_its_type_by_update`, `crates/actions/tests/architecture_artifact_type.rs::approve_with_type_succeeds`, `crates/actions/tests/programme_close.rs::close_refuses_a_missing_mandatory_artefact` |
| the project re-closes through the one gate. | proved by the named executable tests, bound by `T0-ad-gate` | `crates/actions/tests/programme_close.rs::a_programme_project_closes_through_the_one_gate`, `crates/actions/tests/programme_close.rs::close_refuses_without_a_closure_gate`, `crates/actions/tests/close_gate.rs::a_human_decision_on_the_superseding_gate_closes`, `crates/actions/tests/closure_gate.rs::all_outputs_published_close_proceeds`, `crates/actions/tests/togaf_phase_g.rs::phase_g_requires_a_live_contract_a_review_and_a_waiver` |
| `T0-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-t0-ad-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t0.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T0.toml` (15 checks, 15 gate_checks).

- Live delivery contract `01a23d06-7e49-7ee0-9b10-e2283af0f106` (version 2, status `live`).

- Phase-G compliance review `01a28012-6ec9-7b35-afcf-2e0b177a0ae8` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 35 outputs for `T0` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/T0.json` and `docs/evidence/rework/T0/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 5 |
| **WSJF** | **(8 + 8 + 8) / 5 = 4.8** |

The inputs are 1 accepted WBS deliverable(s): `01a1ff47-4f70-70cd-add0-59feb9b25955` — The model and contracts — organisation spine, decision-ladder types and the Executor seam.


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T0.toml`, `scripts/check-t0-ad-gate.py`, `scripts/ci/tests/test_audit_t0.py`, evidence `docs/evidence/rework/T0.json`.

- Issues: #34.

- Review and contract: review `01a28012-6ec9-7b35-afcf-2e0b177a0ae8`, contract `01a23d06-7e49-7ee0-9b10-e2283af0f106`.
