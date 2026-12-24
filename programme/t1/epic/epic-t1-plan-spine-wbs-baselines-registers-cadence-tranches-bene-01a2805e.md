---
document_id: "01a2805e-ce25-77d9-8320-41218ff5883b"
version: 1
title: "Epic — T1 Plan spine — WBS, baselines, registers, cadence, tranches, benefits"
project: "T1"
unit: "T1"
category: "epic"
published_at: "2026-12-16T19:40:43.182743+00:00"
---

# Epic — T1 Plan spine — WBS, baselines, registers, cadence, tranches, benefits

## Epic

The A–D artefacts, the delivery contract, the closure review and the declared outputs exist; the project re-closes through the one gate.

The project row `01a1d039-0d32-7c81-8365-371217d16ef7` is `active` at version 21 (tranche 1, phase G). SPEC_V2 slice T1 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T1.toml` and its executable capability check `T1-spine-gate` (`scripts/check-t1-spine-gate.py --self-test`): the named tests exercise the declared gate clause by clause: the A–D artefacts, the delivery contract, the closure review and the declared outputs exist; the project re-closes through the one gate.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| The A–D artefacts, the delivery contract, the closure review and the declared outputs exist | proved by the named executable tests, bound by `T1-spine-gate` | `crates/actions/tests/togaf_phase_g.rs::phase_g_requires_a_live_contract_a_review_and_a_waiver`, `crates/actions/tests/togaf_close_gate.rs::a_programme_track_project_is_not_exempt_from_phase_g`, `crates/actions/tests/closure_gate.rs::a_missing_closure_review_blocks_close`, `crates/actions/tests/closure_gate.rs::an_expected_output_blocks_close`, `crates/actions/tests/closure_gate.rs::all_outputs_published_close_proceeds`, `crates/actions/tests/programme_close.rs::close_refuses_a_missing_mandatory_artefact` |
| the project re-closes through the one gate. | proved by the named executable tests, bound by `T1-spine-gate` | `crates/actions/tests/programme_close.rs::a_programme_project_closes_through_the_one_gate`, `crates/actions/tests/close_gate.rs::a_pending_closure_gate_refuses_a_second_request`, `crates/actions/tests/close_gate.rs::a_human_approved_closure_gate_refuses_a_second_request`, `crates/actions/tests/close_gate.rs::a_human_decision_on_the_superseding_gate_closes`, `crates/actions/tests/reclosure_evidence.rs::the_ten_projects_closed_with_a_human_closure_decision` |
| `T1-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-t1-spine-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t1.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T1.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23ac1-3973-7b09-961e-0acb53a86e47` (version 2, status `live`).

- Phase-G compliance review `01a28012-bfb2-7aae-85b3-57b56b677a75` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `T1` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/T1.json` and `docs/evidence/rework/T1/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 5 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 8 |
| **WSJF** | **(8 + 5 + 8) / 8 = 2.6** |

The inputs are 1 accepted WBS deliverable(s): `01a1ff8a-b41e-739d-9398-1a910931746e` — The plan spine — baseline, change control, WSJF, portfolio, dependency graph and MSP rows, with the ten-scenario gate.


## Dependencies

- needs `T0` Model and contracts
- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T1.toml`, `scripts/check-t1-spine-gate.py`, `scripts/ci/tests/test_audit_t1.py`, evidence `docs/evidence/rework/T1.json`.

- Issues: #72, #744, #746, #762.

- Review and contract: review `01a28012-bfb2-7aae-85b3-57b56b677a75`, contract `01a23ac1-3973-7b09-961e-0acb53a86e47`.
