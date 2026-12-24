---
document_id: "01a2805e-0682-7448-8be8-550106653aff"
version: 1
title: "Epic — S10 Copilot / AG-UI — one action surface, proposals, conversations"
project: "S10"
unit: "S10"
category: "epic"
published_at: "2026-12-16T19:39:50.706705+00:00"
---

# Epic — S10 Copilot / AG-UI — one action surface, proposals, conversations

## Epic

S10 is accepted when a scripted agent session passes — the tool list is the projection of the ActionSpecs the caller's scopes admit, a destructive tool call becomes an S06 approval, and the conversation is two tables plus an SSE stream, not a second action system.

The project row `01a1d039-0d2d-787e-853e-fef542ec8815` is `active` at version 14 (tranche 6, phase G). Plan: docs/plans/slices/S10-copilot-ag-ui.md

Acceptance is discharged by `acceptance/programme/S10.toml` and its executable capability check `S10-copilot-gate` (`scripts/check-s10-copilot-gate.py --self-test`): the named tests exercise the declared gate clause by clause: a scripted agent session passes — the tool list is the projection of the ActionSpecs the caller's scopes admit, a destructive tool call becomes an S06 approval, and the conversation is two tables plus an SSE stream, not a second action system

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| a scripted agent session passes | proved by the named executable tests, bound by `S10-copilot-gate` | `crates/api/tests/copilot_session.rs::a_scripted_session_runs_a_read_tool_and_completes`, `crates/api/tests/copilot_proposal.rs::a_tool_call_that_must_be_approved_becomes_one_pending_approval`, `crates/api/tests/copilot_approve.rs::approval_gates_execution_and_a_second_decision_changes_nothing`, `crates/api/tests/copilot_replay.rs::a_reconnect_after_the_cursor_receives_the_turn_exactly_once`, `crates/api/tests/copilot_turn.rs::an_unavailable_router_fails_the_turn_and_runs_no_tool` |
| the tool list is the projection of the ActionSpecs the caller's scopes admit | proved by the named executable tests, bound by `S10-copilot-gate` | `crates/api/tests/copilot_surface.rs::a_low_scope_principal_omits_the_same_tools_on_both_surfaces`, `crates/actions/tests/copilot_coverage.rs::every_mutating_action_is_in_the_owners_copilot_surface`, `crates/actions/tests/copilot_coverage.rs::an_unmapped_operation_fails_by_name_and_the_transport_exemption_is_declared` |
| a destructive tool call becomes an S06 approval | proved by the named executable tests, bound by `S10-copilot-gate` | `crates/api/tests/copilot_proposal.rs::a_tool_call_that_must_be_approved_becomes_one_pending_approval`, `crates/api/tests/copilot_approve.rs::approval_gates_execution_and_a_second_decision_changes_nothing`, `crates/api/tests/copilot_destructive.rs::an_ops_proposal_opens_at_the_policy_floor`, `crates/api/tests/copilot_destructive.rs::a_rejected_proposal_executes_nothing`, `crates/api/tests/copilot_crash_replay.rs::a_crashed_execution_replays_on_the_proposal_key_and_runs_nothing_twice` |
| the conversation is two tables plus an SSE stream, not a second action system | proved by the named executable tests, bound by `S10-copilot-gate` | `crates/api/tests/copilot_session.rs::a_scripted_session_runs_a_read_tool_and_completes`, `crates/api/tests/copilot_replay.rs::a_reconnect_after_the_cursor_receives_the_turn_exactly_once`, `crates/api/tests/copilot_surface.rs::a_low_scope_principal_omits_the_same_tools_on_both_surfaces`, `crates/actions/tests/copilot_coverage.rs::every_mutating_action_is_in_the_owners_copilot_surface` |
| `S10-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s10-copilot-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s10.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S10.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfe-150f-732c-8205-c21c9478ed9a` (version 2, status `live`).

- Phase-G compliance review `01a28000-2863-7e89-8956-a4e08338f387` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `S10` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S10.json` and `docs/evidence/rework/S10/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 9 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 9 |
| **WSJF** | **(9 + 8 + 8) / 9 = 2.8** |

The inputs are 1 accepted WBS deliverable(s): `01a22869-0a4b-7b87-acdd-e320b07b02c5` — The copilot as one action surface — proposals, durable conversations and replay.


## Dependencies

- needs `S02` Skeleton — workspace, tenancy, auth, jobs, SSE
- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S06` Control plane — claims, runs, approvals, andon, comms and notifications


## Links

- Plan: `docs/plans/slices/S10-copilot-ag-ui.md`.

- Acceptance: `acceptance/programme/S10.toml`, `scripts/check-s10-copilot-gate.py`, `scripts/ci/tests/test_audit_s10.py`, evidence `docs/evidence/rework/S10.json`.

- Review and contract: review `01a28000-2863-7e89-8956-a4e08338f387`, contract `01a23cfe-150f-732c-8205-c21c9478ed9a`.
