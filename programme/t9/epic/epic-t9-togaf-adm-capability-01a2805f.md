---
document_id: "01a2805f-ffc2-7690-aea2-dbeefefb9970"
version: 1
title: "Epic — T9 TOGAF ADM capability"
project: "T9"
unit: "T9"
category: "epic"
published_at: "2026-12-16T19:42:00.741879+00:00"
---

# Epic — T9 TOGAF ADM capability

## Epic

an architecture project passes Preliminary and A–F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata

The project row `01a1d039-0d35-7bd1-945d-cea12c5dfd6d` is `active` at version 20 (tranche 4, phase G). SPEC_V2 slice T9 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T9.toml` and its executable capability check `T9-adm-gate` (`scripts/check-t9-adm-gate.py --self-test`): the named tests exercise the declared gate clause by clause: an architecture project passes Preliminary and A–F with each phase's mandatory artefacts approved and its contract live; a phase missing a mandatory artefact is refused; a delivery project without a live contract is refused at design; a compliance review records one level and a waiver names its owner and review date; an H review produces exactly one change or kata

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| an architecture project passes Preliminary and A–F with each phase's mandatory artefacts approved and its contract live | proved by the named executable tests, bound by `T9-adm-gate` | `crates/api/tests/togaf_architecture_phases.rs::phases_a_to_f_pass_in_order`, `crates/api/tests/togaf_architecture_phases.rs::phase_progress_refuses_a_draft_artefact_and_a_superseded_contract` |
| a phase missing a mandatory artefact is refused | proved by the named executable tests, bound by `T9-adm-gate` | `crates/api/tests/togaf_architecture_phases.rs::phases_a_to_f_pass_in_order`, `crates/api/tests/togaf_architecture_phases.rs::a_draft_artefact_refuses_the_contract`, `crates/actions/tests/architecture_tailoring.rs::mandatory_gate_regression` |
| a delivery project without a live contract is refused at design | proved by the named executable tests, bound by `T9-adm-gate` | `crates/api/tests/togaf_delivery_design_gate.rs::a_delivery_project_without_a_contract_cannot_pass_design`, `crates/api/tests/togaf_delivery_design_gate.rs::a_superseded_contract_refuses_design`, `crates/api/tests/togaf_delivery_design_gate.rs::a_live_contract_opens_the_design_gate` |
| a compliance review records one level and a waiver names its owner and review date | proved by the named executable tests, bound by `T9-adm-gate` | `crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver`, `crates/actions/tests/togaf_phase_g.rs::waivers_are_listed_with_their_project_and_computed_status`, `crates/actions/tests/togaf_phase_g.rs::a_high_risk_waiver_needs_the_board` |
| an H review produces exactly one change or kata | proved by the named executable tests, bound by `T9-adm-gate` | `crates/api/tests/togaf_h_change.rs::a_scope_change_produces_a_change_register_row`, `crates/api/tests/togaf_h_change.rs::an_unrecorded_review_refuses_the_gate`, `crates/api/tests/togaf_h_change.rs::a_second_phase_h_outcome_is_refused`, `crates/api/tests/togaf_h_change.rs::a_systemic_finding_produces_a_kata_candidate` |
| `T9-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-t9-adm-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t9.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T9.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23ac8-f466-7c91-8880-dcf54d7fde9c` (version 2, status `live`).

- Phase-G compliance review `01a27ffb-4844-783b-a7ae-e44b0aeaabd4` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 46 outputs for `T9` across 31 categories (acceptance-criteria, adm-profile, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, architecture-principles, artifact-standard, benefits-diagram, candidate-solutions, change-control, closure-review, ...).

- Evidence: `docs/evidence/rework/T9.json` and `docs/evidence/rework/T9/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 13 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 13 |
| Job size | 13 |
| **WSJF** | **(13 + 8 + 13) / 13 = 2.6** |

The inputs are 1 accepted WBS deliverable(s): `01a20280-6f4b-77f0-87af-4e4a98414be5` — The TOGAF ADM capability — eleven tables, 26 actions, phase gates, contracts and compliance (BV 13 / TC 8 / RR 13 / size 13: the capability every delivery design gate and T10/T12 depend on; risk reduction is the highest input because the gates and waivers are the programme's control surface; size is large at eleven tables and 26 actions).


## Dependencies

- needs `T1` Plan spine
- needs `T3` PM job
- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T9.toml`, `scripts/check-t9-adm-gate.py`, `scripts/ci/tests/test_audit_t9.py`, evidence `docs/evidence/rework/T9.json`.

- Issues: #81, #503.

- Review and contract: review `01a27ffb-4844-783b-a7ae-e44b0aeaabd4`, contract `01a23ac8-f466-7c91-8880-dcf54d7fde9c`.
