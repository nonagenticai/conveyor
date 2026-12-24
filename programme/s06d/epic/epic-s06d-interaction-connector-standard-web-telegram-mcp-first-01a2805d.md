---
document_id: "01a2805d-360a-7101-b472-7e11289d2838"
version: 1
title: "Epic — S06d Interaction connector standard — web, Telegram, MCP first"
project: "S06d"
unit: "S06d"
category: "epic"
published_at: "2026-12-16T19:39:00.516666+00:00"
---

# Epic — S06d Interaction connector standard — web, Telegram, MCP first

## Epic

The connector standard — one registry entry per kind, one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix — is accepted on the §5 Gate result at `99ed39f` plus the five-failure fix: clippy/fmt clean, lock OK, and every affected binary re-run green.

The project row `01a1d039-0d2b-7b80-93fe-c1daf60c5c1f` is `active` at version 14 (tranche 8, phase G). Plan: docs/plans/slices/S06d-connector-standard.md

Acceptance is discharged by `acceptance/programme/S06d.toml` and its executable capability check `S06d-connector-gate` (`scripts/check-s06d-connector-gate.py --self-test`): the named tests exercise the declared gate clause by clause: one registry entry per kind, one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix; the §5 Gate result at 99ed39f plus the five-failure fix is recorded and its affected binaries exist

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| one registry entry per kind | proved by the named executable tests, bound by `S06d-connector-gate` | `crates/api/tests/channel_policy.rs::kinds_are_a_catalogue_with_schemas_and_the_bind_refuses_a_missing_secret`, `crates/actions/src/channel/mod.rs::every_default_is_inside_the_floor_and_known_to_the_registry`, `crates/actions/src/channel/mod.rs::the_kind_spelling_rule_is_the_database_check` |
| one inbound route | proved by the named executable tests, bound by `S06d-connector-gate` | `crates/actions/src/control/channels.rs::the_inbound_path_names_the_binding`, `crates/api/tests/channel_inbound.rs::a_mapped_senders_reply_is_that_principals_decision_with_its_transport`, `crates/api/tests/channel_inbound.rs::an_unmapped_sender_is_refused_and_writes_no_decision`, `crates/api/tests/channel_inbound.rs::a_revoked_grant_refuses_the_command_and_a_granted_create_runs`, `crates/api/tests/channel_inbound.rs::the_callback_refuses_a_bad_secret_and_acks_a_foreign_chat`, `crates/api/tests/channel_inbound.rs::a_webhook_gateway_uses_the_shared_grammar_and_the_same_identity_model` |
| one command grammar | proved by the named executable tests, bound by `S06d-connector-gate` | `crates/actions/src/channel/command.rs::the_lifecycle_verbs_map_to_the_registered_actions`, `crates/actions/src/channel/command.rs::approve_and_reject_keep_the_legacy_text_shape`, `crates/actions/src/channel/command.rs::a_structured_escape_hatch_requires_an_object`, `crates/actions/src/channel/command.rs::anything_else_is_a_no_op_and_help_is_a_verb`, `crates/actions/src/channel/command.rs::help_never_advertises_a_revoked_command` |
| one multicast dispatcher | proved by the named executable tests, bound by `S06d-connector-gate` | `apps/server/tests/interaction_dispatch.rs::one_approval_is_multicast_then_the_losers_are_closed`, `crates/store/tests/channel.rs::a_replayed_fan_out_hits_the_unique_key_and_the_attempt_budget_lands_failed` |
| a tenant-admin grant matrix | proved by the named executable tests, bound by `S06d-connector-gate` | `crates/api/tests/channel_policy.rs::the_matrix_grants_a_lifecycle_action_but_never_an_eval_signoff`, `crates/api/tests/channel_policy.rs::a_member_cannot_read_the_matrix_and_another_tenant_sees_its_own`, `crates/actions/src/channel/mod.rs::an_override_beats_the_default_and_an_unknown_kind_has_none` |
| `S06d-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s06d-connector-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s06d.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S06d.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfb-adf3-7893-9654-a4793b52fa33` (version 2, status `live`).

- Phase-G compliance review `01a27fff-1046-725c-a97d-add625de8fdd` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `S06d` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S06d.json` and `docs/evidence/rework/S06d/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 7 |
| Time criticality | 6 |
| Risk reduction / opportunity enablement | 7 |
| Job size | 8 |
| **WSJF** | **(7 + 6 + 7) / 8 = 2.5** |

The inputs are 1 accepted WBS deliverable(s): `01a2292f-c019-735e-a8c0-709b2193be0a` — The interaction connector standard — one ConnectorSpec per kind behind one inbound route, one command grammar, one multicast dispatcher and a tenant-admin grant matrix.


## Dependencies

- needs `S02` Skeleton — workspace, tenancy, auth, jobs, SSE
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S05` Board — projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks, SSE
- needs `S06` Control plane — claims, runs, approvals, andon, comms and notifications
- needs `S06b` Agent direct interface — the conveyor's own MCP surface
- needs `S06c` MCP tasks — a long-running project asks for input


## Links

- Plan: `docs/plans/slices/S06d-connector-standard.md`.

- Acceptance: `acceptance/programme/S06d.toml`, `scripts/check-s06d-connector-gate.py`, `scripts/ci/tests/test_audit_s06d.py`, evidence `docs/evidence/rework/S06d.json`.

- Review and contract: review `01a27fff-1046-725c-a97d-add625de8fdd`, contract `01a23cfb-adf3-7893-9654-a4793b52fa33`.
