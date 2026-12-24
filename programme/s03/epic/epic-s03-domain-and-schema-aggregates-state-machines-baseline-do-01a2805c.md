---
document_id: "01a2805c-cd38-74f1-8c9f-2dff6052bfd7"
version: 1
title: "Epic — S03 Domain and schema — aggregates, state machines, baseline domain migration"
project: "S03"
unit: "S03"
category: "epic"
published_at: "2026-12-16T19:38:31.431597+00:00"
---

# Epic — S03 Domain and schema — aggregates, state machines, baseline domain migration

## Epic

proptest on transitions and schema review — no transition leaves `list.kind` and `archived_at` contradictory, a claim never succeeds twice without release or expiry, one pending approval per (run, gate), and truncate/archive invariants hold

The project row `01a1d039-0d28-743b-86c7-0d0698ed69c1` is `active` at version 16 (tranche 2, phase G). Plan: docs/plans/slices/S03-domain-schema.md

Acceptance is discharged by `acceptance/programme/S03.toml` and its executable capability check `S03-domain-gate` (`scripts/check-s03-domain-gate.py --self-test`): the named tests exercise the declared gate clause by clause: proptest on transitions and schema review — no transition leaves `list.kind` and `archived_at` contradictory, a claim never succeeds twice without release or expiry, one pending approval per (run, gate), and truncate/archive invariants hold

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| proptest on transitions and schema review | proved by the named executable tests, bound by `S03-domain-gate` | `crates/domain/src/run.rs::terminal_runs_never_transition`, `crates/domain/src/run.rs::non_terminal_transitions_follow_the_table`, `crates/domain/src/approval.rs::a_quorum_resolves_on_the_decision_that_reaches_it`, `crates/domain/src/governance.rs::retention_is_a_function_of_entity_type_and_depth`, `crates/store/tests/transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense`, `crates/store/tests/rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser` |
| no transition leaves `list.kind` and `archived_at` contradictory | proved by the named executable tests, bound by `S03-domain-gate` | `crates/domain/src/board.rs::archived_implies_the_card_sits_in_an_archive_list`, `crates/domain/src/board.rs::restore_off_a_non_archive_list_is_an_error`, `crates/domain/src/board.rs::archive_requires_an_archive_lane_and_restore_requires_a_stamp`, `crates/store/tests/transitions.rs::a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version` |
| a claim never succeeds twice without release or expiry | proved by the named executable tests, bound by `S03-domain-gate` | `crates/store/tests/claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic`, `crates/store/tests/claim_race.rs::thirty_two_app_users_race_one_live_lease`, `crates/store/tests/claim_race.rs::thirty_two_app_users_race_one_live_lease_holder_wins` |
| one pending approval per (run, gate) | proved by the named executable tests, bound by `S03-domain-gate` | `crates/store/tests/approval_race.rs::sixteen_racers_create_exactly_one_pending_approval`, `crates/store/tests/approval_race.rs::dual_control_needs_two_distinct_approvers_and_one_decision_each`, `crates/store/tests/approval_race.rs::a_refused_decision_writes_no_decision_row_even_when_committed`, `crates/domain/src/approval.rs::expire_needs_a_due_pending_gate_and_void_withdraws` |
| truncate/archive invariants hold | proved by the named executable tests, bound by `S03-domain-gate` | `crates/store/tests/privileges.rs::the_runtime_role_cannot_rewrite_facts_or_delete_the_anchor`, `crates/store/tests/s03_schema.rs::every_hot_card_index_excludes_archived_rows`, `crates/domain/src/governance.rs::only_model_revisions_are_prunable_and_only_past_fifty` |
| `S03-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s03-domain-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s03.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S03.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cf7-af02-707d-a640-03a588d3e851` (version 2, status `live`).

- Phase-G compliance review `01a27ffe-999c-7e31-8aba-1e812f2d55f2` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 32 outputs for `S03` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S03.json` and `docs/evidence/rework/S03/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 5 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 8 |
| **WSJF** | **(8 + 5 + 8) / 8 = 2.6** |

The inputs are 1 accepted WBS deliverable(s): `01a20063-7a23-7454-b5b6-0fedd41baf93` — The domain and schema — aggregates, state machines, leases and the baseline domain migration.


## Dependencies

- needs `S02` Skeleton — workspace, tenancy, auth, jobs, SSE


## Links

- Plan: `docs/plans/slices/S03-domain-schema.md`.

- Acceptance: `acceptance/programme/S03.toml`, `scripts/check-s03-domain-gate.py`, `scripts/ci/tests/test_audit_s03.py`, evidence `docs/evidence/rework/S03.json`.

- Review and contract: review `01a27ffe-999c-7e31-8aba-1e812f2d55f2`, contract `01a23cf7-af02-707d-a640-03a588d3e851`.
