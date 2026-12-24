---
document_id: "01a2805f-3580-7105-bb98-6cf7751f8ae1"
version: 1
title: "Epic — T11 Metrics, metering and maturity"
project: "T11"
unit: "T11"
category: "epic"
published_at: "2026-12-16T19:41:09.328547+00:00"
---

# Epic — T11 Metrics, metering and maturity

## Epic

The A–D artefacts, the delivery contract, the closure review and the declared outputs exist; the project re-closes through the one gate.

The project row `01a1d039-0d36-782b-8b18-ff07a64dedbe` is `active` at version 20 (tranche 1, phase G). SPEC_V2 slice T11 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T11.toml` and its executable capability check `T11-metrics-gate` (`scripts/check-t11-metrics-gate.py --self-test`): the named tests exercise the declared gate clause by clause: the A–D artefacts, the delivery contract, the closure review and the declared outputs exist; and the project re-closes through the one gate.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| The A–D artefacts | proved by the named executable tests, bound by `T11-metrics-gate` | `crates/actions/tests/architecture_artifacts.rs::create_and_update_return_the_stored_entries`, `crates/actions/tests/architecture_artifacts.rs::entries_read_back_after_write`, `crates/actions/tests/architecture_artifacts.rs::an_update_can_replace_the_entry_set`, `crates/actions/tests/programme_close.rs::close_refuses_a_missing_mandatory_artefact` |
| the delivery contract | proved by the named executable tests, bound by `T11-metrics-gate` | `crates/actions/tests/architecture_contracts.rs::the_board_decision_records_the_action_input`, `crates/actions/tests/programme_close.rs::close_refuses_without_a_contract` |
| the closure review | proved by the named executable tests, bound by `T11-metrics-gate` | `crates/actions/tests/closure_gate.rs::a_missing_closure_review_blocks_close`, `crates/actions/tests/programme_close.rs::closure_review_with_no_open_items_passes` |
| the declared outputs exist | proved by the named executable tests, bound by `T11-metrics-gate` | `crates/actions/tests/closure_gate.rs::an_expected_output_blocks_close`, `crates/actions/tests/closure_gate.rs::all_outputs_published_close_proceeds`, `crates/actions/tests/closure_gate.rs::a_draft_deleted_or_foreign_output_does_not_count` |
| the project re-closes through the one gate | proved by the named executable tests, bound by `T11-metrics-gate` | `crates/actions/tests/programme_close.rs::a_programme_project_closes_through_the_one_gate`, `crates/actions/tests/programme_close.rs::close_refuses_without_a_closure_gate`, `crates/actions/tests/programme_close.rs::a_standalone_project_with_a_closure_gate_is_held_to_its_mandatory_set`, `crates/actions/tests/close_gate.rs::a_human_decision_on_the_superseding_gate_closes` |

## Enablers

- Execution: `scripts/check-t11-metrics-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t11.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T11.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23ac4-a7f1-7c89-a2da-3c766ad98b7e` (version 2, status `live`).

- Phase-G compliance review `01a28013-6841-78c1-b62d-3f03ca735ab5` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `T11` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/T11.json` and `docs/evidence/rework/T11/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 5 |
| Time criticality | 3 |
| Risk reduction / opportunity enablement | 5 |
| Job size | 8 |
| **WSJF** | **(5 + 3 + 5) / 8 = 1.6** |

The inputs are 1 accepted WBS deliverable(s): `01a1ff8f-46f3-7d8c-bac2-ee1ec2d1ac20` — The T11 read models — eight metrics actions, eight metering levels, C0–C5 threshold configuration and the billing reconciliation.


## Dependencies

- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T11.toml`, `scripts/check-t11-metrics-gate.py`, `scripts/ci/tests/test_audit_t11.py`, evidence `docs/evidence/rework/T11.json`.

- Issues: #84, #458.

- Review and contract: review `01a28013-6841-78c1-b62d-3f03ca735ab5`, contract `01a23ac4-a7f1-7c89-a2da-3c766ad98b7e`.
