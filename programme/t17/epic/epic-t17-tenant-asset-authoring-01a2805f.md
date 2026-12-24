---
document_id: "01a2805f-9931-719e-ac7d-0f419cd11cd3"
version: 1
title: "Epic — T17 Tenant asset authoring"
project: "T17"
unit: "T17"
category: "epic"
published_at: "2026-12-16T19:41:35.168918+00:00"
---

# Epic — T17 Tenant asset authoring

## Epic

A tenant supplies a short brief plus documents, and a reviewed catalogue of departments, jobs, procedures and policies is published; no asset can publish itself or widen a tool grant.

The project row `01a1d039-0d38-7db1-b685-d76bd4cebf47` is `active` at version 21 (tranche 5, phase G). SPEC_V2 slice T17 (docs/SPEC_V2.md §12)

Acceptance is discharged by `acceptance/programme/T17.toml` and its executable capability check `T17-authoring-gate` (`scripts/check-t17-authoring-gate.py --self-test`): the named tests exercise the declared gate clause by clause: a tenant supplies a short brief plus documents; a reviewed catalogue of departments, jobs, procedures and policies is published; no asset can publish itself or widen a tool grant

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| A tenant supplies a short brief plus documents | proved by the named executable tests, bound by `T17-authoring-gate` | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue`, `crates/actions/tests/authoring.rs::documents_yield_linked_procedure_and_policy_drafts`, `crates/actions/tests/authoring.rs::the_intake_queue_reads_the_tenants_intakes`, `crates/actions/tests/authoring.rs::the_intake_queue_is_tenant_scoped` |
| a reviewed catalogue of departments, jobs, procedures and policies is published | proved by the named executable tests, bound by `T17-authoring-gate` | `crates/actions/tests/authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`, `crates/actions/tests/authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused`, `crates/actions/tests/asset_review.rs::a_non_human_decision_cannot_complete_an_asset_gate`, `crates/actions/tests/authoring_standard.rs::an_incomplete_output_cannot_be_published`, `crates/actions/tests/authoring_standard.rs::a_dormancy_decision_needs_the_category_headings`, `crates/actions/tests/authoring_standard.rs::a_complete_output_publishes_and_unpublish_never_blocks`, `crates/actions/tests/authoring_standard.rs::a_publishable_but_unpublished_row_is_checked_on_transition`, `crates/actions/tests/authoring_standard.rs::a_return_clears_the_request_and_records_the_note`, `crates/actions/tests/authoring_standard.rs::a_published_draft_cannot_be_returned`, `crates/actions/tests/authoring_standard.rs::a_non_admin_cannot_return_a_draft` |
| no asset can publish itself or widen a tool grant | proved by the named executable tests, bound by `T17-authoring-gate` | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `crates/actions/tests/asset_review.rs::an_asset_never_widens_a_tool_grant`, `crates/actions/tests/authoring_standard.rs::an_output_composed_straight_to_public_is_refused`, `crates/actions/tests/authoring_standard.rs::a_publishable_but_unpublished_row_is_not_history_published` |

## Enablers

- Execution: `scripts/check-t17-authoring-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_t17.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/T17.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23ac6-ce65-7ad2-9531-f21d3caf8390` (version 2, status `live`).

- Phase-G compliance review `01a2800f-5d59-7270-a3e5-9e7d2a7f4767` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 35 outputs for `T17` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/T17.json` and `docs/evidence/rework/T17/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 6 |
| Time criticality | 5 |
| Risk reduction / opportunity enablement | 5 |
| Job size | 6 |
| **WSJF** | **(6 + 5 + 5) / 6 = 2.7** |

The inputs are 1 accepted WBS deliverable(s): `01a2284a-1614-71be-aa06-7397a4c3393d` — T17 tenant asset authoring — the retrospective active record.


## Dependencies

- needs `T16` SOP, RDF/OWL and process-document ingestion
- needs `T3` PM job
- needs `P0` Programme definition — vision, blueprint, plan and project briefs


## Links

- Plan: `docs/SPEC_V2.md#12`.

- Acceptance: `acceptance/programme/T17.toml`, `scripts/check-t17-authoring-gate.py`, `scripts/ci/tests/test_audit_t17.py`, evidence `docs/evidence/rework/T17.json`.

- Issues: #87, #629, #655.

- Review and contract: review `01a2800f-5d59-7270-a3e5-9e7d2a7f4767`, contract `01a23ac6-ce65-7ad2-9531-f21d3caf8390`.
