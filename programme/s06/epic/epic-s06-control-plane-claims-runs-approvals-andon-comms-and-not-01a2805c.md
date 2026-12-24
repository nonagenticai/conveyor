---
document_id: "01a2805c-cb90-71a3-af89-fcafe30108d1"
version: 1
title: "Epic — S06 Control plane — claims, runs, approvals, andon, comms and notifications"
project: "S06"
unit: "S06"
category: "epic"
published_at: "2026-12-16T19:38:31.025949+00:00"
---

# Epic — S06 Control plane — claims, runs, approvals, andon, comms and notifications

## Epic

S06's gate is the golden card-type×list path, dual-control approval and retry.

The project row `01a1d039-0d2a-7007-bcd8-29bb24f36b54` is `active` at version 17 (tranche 5, phase G). Plan: docs/plans/slices/S06-control-plane.md

Acceptance is discharged by `acceptance/programme/S06.toml` and its executable capability check `S06-control-gate` (`scripts/check-s06-control-gate.py --self-test`): the named tests exercise the declared gate clause by clause: the golden card-type×list path, dual-control approval and retry

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| golden card-type×list path | proved by the named executable tests, bound by `S06-control-gate` | `crates/api/tests/golden_path.rs::the_golden_path_claim_run_gate_approve_finish_and_move_to_done`, `crates/api/tests/claim_race.rs::twenty_concurrent_claims_with_one_if_match_produce_one_winner_and_one_fence`, `crates/actions/tests/board_satellites.rs::cards_move_obeys_the_matrix_emits_one_event_and_races_on_one_if_match` |
| dual-control approval | proved by the named executable tests, bound by `S06-control-gate` | `crates/api/tests/approval_dual.rs::dual_control_needs_two_distinct_approvers_and_announces_only_the_terminal_decision`, `crates/api/tests/approval_dual.rs::the_requester_cannot_decide_their_own_gate`, `crates/api/tests/approval_dual.rs::decided_by_kind_is_derived_from_the_actor_never_from_the_input`, `crates/api/tests/channel_inbound.rs::a_mapped_senders_reply_is_that_principals_decision_with_its_transport` |
| retry | proved by the named executable tests, bound by `S06-control-gate` | `apps/server/tests/run_retry.rs::a_dead_driving_job_is_reaped_as_crashed_and_the_next_attempt_is_two`, `apps/server/tests/run_retry.rs::duplicate_retry_dispatches_once`, `apps/server/tests/delivery_retry.rs::a_failing_telegram_transport_exhausts_the_budget_and_the_backoff_grows`, `apps/server/tests/delivery_retry.rs::messages_send_writes_one_delivery_and_one_deduped_job_per_recipient` |

## Enablers

- Execution: `scripts/check-s06-control-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s06.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S06.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23cf9-8be4-75d1-a738-a3c29038b0ca` (version 2, status `live`).

- Phase-G compliance review `01a27fff-8de5-7280-99d4-598c4ac39d60` (level `compliant`), recorded under published delegation `01a2757e-5905-778d-bf46-25155d50a106`.

- Published record: 34 outputs for `S06` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S06.json` and `docs/evidence/rework/S06/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 9 |
| Time criticality | 13 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 6 |
| **WSJF** | **(9 + 13 + 8) / 6 = 5.0** |

The inputs are 1 accepted WBS deliverable(s): `01a2282d-77ad-7071-83f8-c5015a5f0c60` — The control plane — claims, runs, approvals, andon, comms and notifications.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S05` Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE


## Links

- Plan: `docs/plans/slices/S06-control-plane.md`.

- Acceptance: `acceptance/programme/S06.toml`, `scripts/check-s06-control-gate.py`, `scripts/ci/tests/test_audit_s06.py`, evidence `docs/evidence/rework/S06.json`.

- Issues: #4, #604.

- Review and contract: review `01a27fff-8de5-7280-99d4-598c4ac39d60`, contract `01a23cf9-8be4-75d1-a738-a3c29038b0ca`.
