---
document_id: "01a2805c-4921-7115-aadb-dc4df00bef40"
version: 1
title: "Epic — S02 Skeleton — workspace, tenancy, auth, jobs, SSE"
project: "S02"
unit: "S02"
category: "epic"
published_at: "2026-12-16T19:37:57.056135+00:00"
---

# Epic — S02 Skeleton — workspace, tenancy, auth, jobs, SSE

## Epic

The A–D artefacts and the delivery contract exist, the brief and the evidence are published, the P2 long-job proof is landed, and the project closes through the one gate.

The project row `01a1d039-0d27-7b45-abb5-bf851a4c3d4a` is `active` at version 19 (tranche 1, phase G). Plan: docs/plans/slices/S02-skeleton.md

Acceptance is discharged by `acceptance/programme/S02.toml` and its executable capability check `S02-skeleton-gate` (`scripts/check-s02-skeleton-gate.py --self-test`): the named tests exercise the declared gate clause by clause — the A–D artefacts and the delivery contract exist, the brief and the evidence are published, the P2 long-job proof is landed, and the project closes through the one gate — and the S02 platform capability gate (two tenants isolated, login works, SSE replay, append-only audit)

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| The A–D artefacts and the delivery contract exist | proved by the named executable tests, bound by `S02-skeleton-gate` | `crates/api/tests/togaf_architecture_phases.rs::phases_a_to_f_pass_in_order`, `crates/api/tests/togaf_delivery_design_gate.rs::a_live_contract_opens_the_design_gate`, `crates/api/tests/togaf_delivery_design_gate.rs::a_delivery_project_without_a_contract_cannot_pass_design`, `crates/api/tests/architecture_artifacts.rs::an_approved_artefact_is_immutable`, `crates/store/tests/architecture_gates.rs::the_phase_c_catalogue_is_seeded` |
| the brief and the evidence are published | proved by the named executable tests, bound by `S02-skeleton-gate` | `crates/api/tests/document_workflow.rs::a_member_drafts_and_requests_an_admin_publishes_and_history_restores`, `crates/api/tests/document_workflow.rs::update_publish_and_unpublish_move_published_at`, `crates/api/tests/programme_outputs.rs::closure_outputs_declares_brief_and_evidence`, `crates/api/tests/document_outputs.rs::a_text_output_round_trips_and_refuses_a_foreign_card` |
| the P2 long-job proof is landed | proved by the named executable tests, bound by `S02-skeleton-gate` | `apps/server/tests/jobs_lease_two_workers.rs::a_long_handler_is_renewed_and_runs_once_under_two_workers`, `apps/server/tests/jobs_kill.rs::a_killed_worker_is_reclaimed_and_its_stale_token_writes_nothing`, `crates/store/tests/jobs.rs::claim_fences_the_finish_and_the_expired_lease_is_reclaimed`, `crates/store/tests/jobs.rs::a_renewed_lease_is_not_reclaimable_and_a_lost_token_cannot_renew`, `apps/server/tests/lease_sweep.rs::a_stale_lease_opens_one_interruption` |
| the project closes through the one gate | proved by the named executable tests, bound by `S02-skeleton-gate` | `crates/api/tests/pm_close_gate.rs::a_project_closes_only_after_the_closure_gate`, `crates/api/tests/pm_lifecycle.rs::only_pm_creates_and_closes` |
| two tenants isolated (including RLS) | proved by the named executable tests, bound by `S02-skeleton-gate` | `apps/server/tests/rls.rs::tenant_isolation_is_forced_for_the_runtime_role`, `crates/api/tests/active_tenant.rs::the_selected_membership_is_what_authorises_an_action`, `apps/server/tests/prune.rs::event_prune_deletes_only_the_callers_tenant` |
| login works | proved by the named executable tests, bound by `S02-skeleton-gate` | `apps/server/tests/rls.rs::dev_auth_resolves_to_the_seeded_tenant_through_the_router`, `crates/api/tests/active_tenant.rs::a_person_with_two_memberships_names_the_tenant_and_gets_that_rows_role` |
| SSE replay | proved by the named executable tests, bound by `S02-skeleton-gate` | `apps/server/tests/events.rs::replay_is_ordered_filters_by_tenant_and_resumes_after_last_event_id`, `apps/server/tests/events.rs::a_live_event_reaches_an_open_stream_and_another_tenants_does_not` |
| append-only audit | proved by the named executable tests, bound by `S02-skeleton-gate` | `crates/store/tests/audit_idempotency.rs::append_only_is_a_grant_not_a_convention` |

## Enablers

- Execution: `scripts/check-s02-skeleton-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s02.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S02.toml` (17 checks, 17 gate_checks).

- Live delivery contract `01a23cf7-1477-7d3f-a639-e666accc6ee6` (version 2, status `live`).

- Phase-G compliance review `01a27ffe-0891-7057-9edc-e5c59ddaad9d` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 34 outputs for `S02` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S02.json` and `docs/evidence/rework/S02/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 13 |
| **WSJF** | **(8 + 8 + 8) / 13 = 1.8** |

The inputs are 1 accepted WBS deliverable(s): `01a1ff85-f9d6-75b3-93cf-65b5df192376` — S02 — Skeleton: tenancy, auth, jobs and SSE on Postgres 18.


## Dependencies

- needs `S00` Usage inventory → parity/parity.yaml


## Links

- Plan: `docs/plans/slices/S02-skeleton.md`.

- Acceptance: `acceptance/programme/S02.toml`, `scripts/check-s02-skeleton-gate.py`, `scripts/ci/tests/test_audit_s02.py`, evidence `docs/evidence/rework/S02.json`.

- Issues: #2.

- Review and contract: review `01a27ffe-0891-7057-9edc-e5c59ddaad9d`, contract `01a23cf7-1477-7d3f-a639-e666accc6ee6`.
