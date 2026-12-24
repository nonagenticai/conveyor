---
document_id: "01a2805e-6952-716e-8476-4df93c2a3094"
version: 1
title: "Epic — S16 Inference ledger and prompt audit"
project: "S16"
unit: "S16"
category: "epic"
published_at: "2026-12-16T19:40:16.887220+00:00"
---

# Epic — S16 Inference ledger and prompt audit

## Epic

Every model call the conveyor makes becomes a durable, tenant-scoped row carrying the prompt's identity, the token counts and the provider's prompt-cache classes, so "what did this cost and was it cached" is a query rather than a guess.

The project row `01a1d039-0d30-72a1-9bba-29fadf6170cf` is `active` at version 16 (tranche 7, phase G). Plan: docs/plans/slices/S16-inference-audit.md

Acceptance is discharged by `acceptance/programme/S16.toml` and its executable capability check `S16-ledger-gate` (`scripts/check-s16-ledger-gate.py --self-test`): the named tests exercise the declared gate clause by clause: every model call the conveyor makes becomes a durable, tenant-scoped row; carrying the prompt's identity, the token counts and the provider's prompt-cache classes; so "what did this cost and was it cached" is a query rather than a guess

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| Every model call the conveyor makes becomes a durable, tenant-scoped row | proved by the named executable tests, bound by `S16-ledger-gate` | `crates/actions/tests/inference_capture.rs::a_real_external_call_records_the_router_usage_field_for_field`, `crates/actions/tests/inference_capture.rs::a_call_without_a_usage_context_writes_no_row`, `crates/api/tests/inference_capture_http.rs::http_and_mcp_calls_each_write_one_ledger_row`, `crates/actions/tests/inference_live.rs::one_real_call_through_the_router_writes_one_ledger_row_with_a_served_model`, `crates/store/tests/s16_schema.rs::three_tables_rls_forced_0024_applied_and_cache_check_refuses_a_bad_hit` |
| carrying the prompt's identity, the token counts and the provider's prompt-cache classes | proved by the named executable tests, bound by `S16-ledger-gate` | `crates/actions/tests/inference_capture.rs::a_real_external_call_records_the_router_usage_field_for_field`, `crates/actions/tests/inference_capture.rs::the_committed_live_capture_receipt_names_a_derived_cache_class`, `crates/actions/tests/prompt_identity.rs::the_compiled_hash_is_the_prompt_identity_not_the_full_request`, `crates/domain/src/inference.rs::usage_parses_the_router_fields_and_derives_a_missing_total`, `crates/domain/src/inference.rs::cache_class_is_exhaustive`, `crates/domain/src/inference.rs::the_prompt_hash_is_stable_across_key_order`, `crates/store/tests/inference_.rs::the_cache_check_refuses_a_hit_with_no_read_tokens`, `crates/store/tests/inference_.rs::insert_list_and_aggregate` |
| so "what did this cost and was it cached" is a query rather than a guess | proved by the named executable tests, bound by `S16-ledger-gate` | `crates/actions/tests/inference.rs::the_list_filters_and_the_report_groups_on_the_served_model`, `crates/actions/tests/inference.rs::a_refused_rows_status_and_cause_are_listed`, `crates/store/tests/inference_.rs::insert_list_and_aggregate`, `crates/store/tests/inference_.rs::usage_cost_is_derived_at_read_time_and_projects_are_visible`, `crates/store/tests/inference_.rs::the_extended_dimensions_group_by_programme_job_and_run` |
| `S16-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s16-ledger-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s16.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S16.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23d02-3e5c-7827-9923-3af83d87f2c1` (version 2, status `live`).

- Phase-G compliance review `01a28011-bb3c-7dd5-8065-00aa0ea47dc9` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 34 outputs for `S16` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S16.json` and `docs/evidence/rework/S16/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 9 |
| Time criticality | 7 |
| Risk reduction / opportunity enablement | 9 |
| Job size | 8 |
| **WSJF** | **(9 + 7 + 9) / 8 = 3.1** |

The inputs are 1 accepted WBS deliverable(s): `01a22919-6874-7475-a125-0459d491f6ea` — A queryable cost record — one ledger row per model call carrying the prompt's identity, the token counts and both cache classes, with a blocking prompt audit.


## Dependencies

- needs `S02` Skeleton — workspace, tenancy, auth, jobs, SSE
- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S10` Copilot / AG-UI — one action surface, proposals, conversations
- needs `S11` Processes, steps and SOPs — executable documentation


## Links

- Plan: `docs/plans/slices/S16-inference-audit.md`.

- Acceptance: `acceptance/programme/S16.toml`, `scripts/check-s16-ledger-gate.py`, `scripts/ci/tests/test_audit_s16.py`, evidence `docs/evidence/rework/S16.json`.

- Issues: #10.

- Review and contract: review `01a28011-bb3c-7dd5-8065-00aa0ea47dc9`, contract `01a23d02-3e5c-7827-9923-3af83d87f2c1`.
