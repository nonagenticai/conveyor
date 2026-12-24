---
document_id: "01a275aa-3326-7712-ab8f-bbdc7f288134"
version: 1
title: "Delivery Contract — TOGAF ADM capability"
project: "T9"
unit: "artefact:T9:delivery-contract:880b07fa30dd9a3f"
category: "delivery-contract"
published_at: "2026-12-14T17:50:33.592151+00:00"
---

# Delivery Contract — TOGAF ADM capability

## Commitments

The live record carries no commitments field on the delivery contract body: the contract's commitment list is recorded as an explicit absence rather than a statement of commitments. The only contract record supplied for this unit is the approval row `01a20280-3d7c-72fd-bb24-5fe966d512e2` (status `approved`), approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-22T09:04:53.740182+00:00` and requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d`. A compliance field is recorded for the contract, but it is treated under the Compliance method section below and does not supply a commitment list. Because no commitments field exists on the contract body, this section does not infer or paraphrase commitments that the record does not state; the absence stands as the recorded fact, and the approved contract is known here by its approval event, which is detailed under Approval.

## Compliance method

The contract_field record for `compliance`, made against contract `01a20280-25ea-759d-8f96-51980017b97e` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, states the compliance method in full.

> T9 is assessed clause by clause against the SPEC_V2 §12 gate and the plan's D1–D5 scenarios. The Preliminary and artefact clauses are proved by `crates/api/tests/architecture_artifacts.rs::a_catalog_is_queryable_rows`, `::an_approved_artefact_is_immutable`, `::reuse_is_searchable_across_plateaus` and `crates/api/tests/architecture_capability.rs::the_profile_names_the_mandatory_set`, `::a_maturity_assessment_needs_every_dimension`, `::a_skills_assessment_names_its_role`. The A–F order, draft refusal and contract-reopen clauses are proved by `crates/api/tests/togaf_architecture_phases.rs::phases_a_to_f_pass_in_order`, `::a_draft_artefact_refuses_the_contract`, `::a_contract_change_reopens_the_gate`. The design gate is proved by `crates/api/tests/togaf_delivery_design_gate.rs::a_delivery_project_without_a_contract_cannot_pass_design`, `::a_superseded_contract_refuses_design` and `::a_live_contract_opens_the_design_gate`; the one-level and dated-waiver clause by `crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver`. The fifth clause, an H review producing exactly one change or kata, is not proved: open finding v1-p81-6 records that Phase H enforces existence, not exactly one typed outcome, and the plan's `crates/api/tests/togaf_h_change.rs::a_systemic_finding_produces_a_kata_candidate` does not exist at HEAD; the file carries `::a_scope_change_produces_a_change_register_row` and `::an_unrecorded_review_refuses_the_gate`, and `crates/actions/tests/togaf_kata_outcome.rs::a_bare_kata_outcome_is_refused` and `::a_kata_outcome_names_a_kata_candidate_of_the_project` prove typed kata outcomes. Six findings remain open: v1-p81-4, v1-p81-5, v1-p81-6, v1-w2a-3, v1-w2a-4 and v1-w2a-6; six were resolved at `92e6b223` (v1-p81-1, v1-p81-2, v1-p81-3, v1-w2a-2, v1-u5a-t9-1, v1-u5a-t9-2). The compliance level is non_conformant. The rework's acceptance instrument is `acceptance/programme/T9.toml`.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a20280-25ea-759d-8f96-51980017b97e",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: T9 is assessed clause by clause against the SPEC_V2 \u00a712 gate and the plan's D1\u2013D5 scenarios. The Preliminary and artefact clauses are proved by `crates/api/tests/architecture_artifacts.rs::a_catalog_is_queryable_rows`, `::an_approved_artefact_is_immutable`, `::reuse_is_searchable_across_plateaus` and `crates/api/tests/architecture_capability.rs::the_profile_names_the_mandatory_set`, `::a_maturity_assessment_needs_every_dimension`, `::a_skills_assessment_names_its_role`. The A\u2013F order, draft refusal and contract-reopen clauses are proved by `crates/api/tests/togaf_architecture_phases.rs::phases_a_to_f_pass_in_order`, `::a_draft_artefact_refuses_the_contract`, `::a_contract_change_reopens_the_gate`. The design gate is proved by `crates/api/tests/togaf_delivery_design_gate.rs::a_delivery_project_without_a_contract_cannot_pass_design`, `::a_superseded_contract_refuses_design` and `::a_live_contract_opens_the_design_gate`; the one-level and dated-waiver clause by `crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver`. The fifth clause, an H review producing exactly one change or kata, is not proved: open finding v1-p81-6 records that Phase H enforces existence, not exactly one typed outcome, and the plan's `crates/api/tests/togaf_h_change.rs::a_systemic_finding_produces_a_kata_candidate` does not exist at HEAD; the file carries `::a_scope_change_produces_a_change_register_row` and `::an_unrecorded_review_refuses_the_gate`, and `crates/actions/tests/togaf_kata_outcome.rs::a_bare_kata_outcome_is_refused` and `::a_kata_outcome_names_a_kata_candidate_of_the_project` prove typed kata outcomes. Six findings remain open: v1-p81-4, v1-p81-5, v1-p81-6, v1-w2a-3, v1-w2a-4 and v1-w2a-6; six were resolved at `92e6b223` (v1-p81-1, v1-p81-2, v1-p81-3, v1-w2a-2, v1-u5a-t9-1, v1-u5a-t9-2). The compliance level is non_conformant. The rework's acceptance instrument is `acceptance/programme/T9.toml`.",
      "value": "T9 is assessed clause by clause against the SPEC_V2 \u00a712 gate and the plan's D1\u2013D5 scenarios. The Preliminary and artefact clauses are proved by `crates/api/tests/architecture_artifacts.rs::a_catalog_is_queryable_rows`, `::an_approved_artefact_is_immutable`, `::reuse_is_searchable_across_plateaus` and `crates/api/tests/architecture_capability.rs::the_profile_names_the_mandatory_set`, `::a_maturity_assessment_needs_every_dimension`, `::a_skills_assessment_names_its_role`. The A\u2013F order, draft refusal and contract-reopen clauses are proved by `crates/api/tests/togaf_architecture_phases.rs::phases_a_to_f_pass_in_order`, `::a_draft_artefact_refuses_the_contract`, `::a_contract_change_reopens_the_gate`. The design gate is proved by `crates/api/tests/togaf_delivery_design_gate.rs::a_delivery_project_without_a_contract_cannot_pass_design`, `::a_superseded_contract_refuses_design` and `::a_live_contract_opens_the_design_gate`; the one-level and dated-waiver clause by `crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver`. The fifth clause, an H review producing exactly one change or kata, is not proved: open finding v1-p81-6 records that Phase H enforces existence, not exactly one typed outcome, and the plan's `crates/api/tests/togaf_h_change.rs::a_systemic_finding_produces_a_kata_candidate` does not exist at HEAD; the file carries `::a_scope_change_produces_a_change_register_row` and `::an_unrecorded_review_refuses_the_gate`, and `crates/actions/tests/togaf_kata_outcome.rs::a_bare_kata_outcome_is_refused` and `::a_kata_outcome_names_a_kata_candidate_of_the_project` prove typed kata outcomes. Six findings remain open: v1-p81-4, v1-p81-5, v1-p81-6, v1-w2a-3, v1-w2a-4 and v1-w2a-6; six were resolved at `92e6b223` (v1-p81-1, v1-p81-2, v1-p81-3, v1-w2a-2, v1-u5a-t9-1, v1-u5a-t9-2). The compliance level is non_conformant. The rework's acceptance instrument is `acceptance/programme/T9.toml`."
    }
  ],
  "source": "computed:contract_field"
}
```

## Approval

The approval is recorded on row `01a20280-3d7c-72fd-bb24-5fe966d512e2` with status `approved`. The approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` approved it at `2026-11-22T09:04:53.740182+00:00`, and the request was raised by `01a1e607-17d9-77d3-98d3-a43a87c4633d`, and the two identifiers are distinct, so the record shows the decision taken by an approver other than the requester.

The record contains no delivery contract body row for this unit beyond the approval row above, so the approval event is the whole of what the record carries for the contract; no delegate, manifest or acceptance date is stated for it here.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-22T09:04:53.740182+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a20280-3d7c-72fd-bb24-5fe966d512e2",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a20280-3d7c-72fd-bb24-5fe966d512e2 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```
