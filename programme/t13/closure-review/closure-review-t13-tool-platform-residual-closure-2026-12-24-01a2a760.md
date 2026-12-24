---
document_id: "01a2a760-aae5-701a-9547-f572e7c90438"
version: 1
title: "Closure review — T13 Tool platform (residual closure, 2026-12-24)"
project: "T13"
unit: "T13"
category: "closure-review"
published_at: "2026-12-24T09:27:52.722495+00:00"
---

# Closure review — T13 Tool platform (residual closure, 2026-12-24)

Supersedes the published closure review output `01a27588-da9c-7408-9b5b-875e6cea6ccd`
(2026-12-14, gate `01a27588-fc81-77d8-8667-2a39e1b31e65`) and the 2026-12-23 reconciliation
output `01a2a33e-bd23-75c0-9583-402d3c249a88`. Reconciled 2026-12-24 against the merged
evidence including the wave-2 delivery merge `6b56c67aa7` (PR #3266); the measurement of every
open item is in `docs/evidence/rework/T13/2026-12-23-reconcile/evidence.md`.

## Outcome vs acceptance

The gate is SPEC_V2 §12 T13: a development job calls coding through the broker (not
`nonagenticai_mcp_server`); a `tool_call` is recorded; a destructive call without the tenant's
configured approvals is refused; schema-invalid input is refused before the backend call; and
a job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt.

| Gate clause | Evidence | Result |
|---|---|---|
| A development job calls coding through the broker (not `nonagenticai_mcp_server`) | `crates/actions/tests/tool_platform.rs::a_bound_job_calls_coding_through_the_broker`; `crates/actions/tests/coding_jobs.rs::a_granted_agent_reaches_coding_through_the_broker`; `crates/actions/tests/tool_job_path.rs::the_job_path_decision_is_recorded`; `crates/api/tests/externals_declared.rs::no_handler_calls_a_service_directly` | pass |
| A `tool_call` is recorded | `tool_platform.rs::one_call_is_one_ledger_row`; `crates/actions/tests/tool_ledger.rs::the_ledger_names_the_version_alias_and_evidence` | pass |
| A destructive call without the tenant's configured approvals is refused | `tool_platform.rs::a_destructive_call_without_approvals_is_refused`; `crates/actions/tests/tool_execution_destructive.rs::a_destructive_tool_executes_under_its_gate` | pass |
| Schema-invalid input is refused before the backend call | `tool_platform.rs::a_closed_schema_refuses_before_the_call`; `crates/actions/tests/tool_input_schema.rs::a_schema_invalid_call_is_refused_and_writes_no_tool_call_row`, `::an_extra_input_field_is_refused` | pass |
| A job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt | `tool_platform.rs::a_job_round_trips_a_tenant_prefixed_object`, `::the_compiled_prompt_carries_no_s3_key`; `crates/actions/tests/tool_job_storage.rs::a_job_storage_round_trip_survives_a_new_process`; `crates/actions/tests/s3_wire.rs::the_s3_wire_round_trips_over_http_with_sigv4`, `::the_job_storage_adapter_round_trips_under_the_tenant_prefix` | pass |

The executable acceptance manifest `acceptance/programme/T13.toml` binds `T13-tool-platform-gate`
(`scripts/check-t13-tool-platform-gate.py`), which maps the five clauses to 16 named tests and
binds the executed real-S3 wire proof `docs/evidence/rework/T13/s3-wire-proof.json` (backend
`rustfs`, SSE-S3 `AES256`, marker `S3_WIRE_PROVEN`, exit 0, commit
`9eb8bdd4f66dd20ecd69a9a19363c58ad2549680`, recorded 2026-12-22T13:03:10Z). The recorded
receipt `docs/evidence/rework/T13.json` is green (17 checks, 0 failures); its `snapshot` block
names the installed snapshot (see the receipt). The gate's `--self-test` exits 0 at HEAD.

## Evidence

- The 2026-12-23 reconciliation of every open item in the superseded closure review:
  `docs/evidence/rework/T13/2026-12-23-reconcile/evidence.md`.
- Delivery evidence for the five clauses: `acceptance/programme/T13.toml`,
  `scripts/check-t13-tool-platform-gate.py`, `scripts/ci/tests/t13_tool_platform_proof.sh`,
  `scripts/ci/tests/test_audit_t13.py`, and `docs/evidence/rework/T13.json`.
- Open items from the superseded review, all discharged on merged evidence:
  - `v1-p116-1` — `crates/actions/tests/sop_ingestion.rs::a_missing_operation_opens_a_tool_request_and_binds_once_published`; recorded resolved at commit `68a38449a` in the superseded review and `fa0ba44ac` in `docs/evidence/v1-conformance-findings.json`.
  - `v1-p111-1` — production binding writer actions `tool_bindings.create|update|retire|list` in `crates/actions/src/toolkits/bindings.rs`; `crates/actions/tests/tool_platform.rs::a_registered_binding_writer_creates_the_grant`; `crates/actions/tests/tool_bindings.rs::the_production_path_writes_a_binding` (`@verify=TOOL.13`).
  - `v1-p1110-1` — `crates/actions/tests/tool_store.rs::no_endpoint_refuses_instead_of_falling_back_to_memory`; `crates/actions/tests/storage_actions.rs::a_job_object_round_trips_through_the_actions_and_a_cross_tenant_name_is_refused`; `docs/evidence/rework/T13/s3-wire-proof.json`.
  - Destructive execution — `crates/actions/tests/tool_execution_destructive.rs::a_destructive_tool_executes_under_its_gate` (authorised `secrets.rotate` executes and moves to version 2 under its gate; the ungated call is refused 403 `approval_required`; one ok and one refused audit row).
  - Kag-era toolkit and V1 external-action migration live calls — `docs/evidence/t14/live/2026-11-26/01-probe.json` (`coding` and `retrieval` live HTTP 200), `14-call-coding.json` (job `7104f3e6-f814-4f91-a1e0-8a1c6bc30285`), `14-call-retrieval.json` (strata_rag answer, routing `hybrid`); asserted by `crates/actions/tests/toolkit_publish_live.rs::coding_and_kagera_toolkits_publish_with_probes` and `crates/actions/tests/tool_v1_migration.rs::a_v1_external_action_migrates_and_runs_live`; recorded in `docs/evidence/t14/live-gate.md`. The 2026-11-26 receipts were taken through the branch binary; `live-gate.md` records that the deployed retrieval/scientific URLs were set the same day (#1699), and the retrieval call returned zero hits because the tenant has no indexed leaves.
  - Sub-features — `v1-w4a-5`: `crates/actions/tests/tool_platform.rs::a_call_over_the_tool_timeout_is_pending_and_resumes` (202 `pending`, `resume_token`, pending ledger row, resume completes); `v1-p111-3`: `tool_platform.rs::a_declared_redact_field_is_replaced` and `crates/actions/src/toolkits/manifest.rs::a_redact_only_change_moves_the_content_hash`; `v1-p118-2`: `crates/actions/tests/tool_authoring.rs::a_published_tool_carries_its_idempotency_and_output_schema`; `v1-w4a-6`: `crates/actions/tests/byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited`, `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped`, `crates/actions/tests/tool_byo_publication.rs::a_byo_toolkit_publishes_or_is_waived` (`@verify=TOOL.11`), `tool_authoring.rs::the_publishing_job_cannot_widen_its_own_effect_ceiling`. `docs/evidence/v1-conformance-findings.json` records each finding's resolution (`v1-w4a-5`, `v1-p111-3`, `v1-p118-2`, `v1-w4a-6`).
- Live record state: project row `01a1d039-0d37-730f-8f8a-2f50e5a0933d` (`T13`) is `active` at version 18 (`docs/evidence/rework/T13/2026-12-16-projects-get.json`), reopened 2026-12-16 for output commit provenance pending #2918; the refreshed receipt's `project` check reads `active` (`docs/evidence/rework/T13.json`). The published issue registry `docs/design/data/issues.json` (registry refresh `a7116cb9d8`, PR #3559) records issue #3133 `CLOSED`; the wave-2 delivery merge is `6b56c67aa7` (PR #3266, "#3133 wave-2 completion: T13, T1/T2, T18, T20, T6/T7/T14 and T10").

## Open items

None.

## Decision

Close T13 on delivered acceptance: every item listed open in the superseded closure review
`01a27588-da9c-7408-9b5b-875e6cea6ccd` is discharged by merged evidence including the wave-2
delivery merge `6b56c67aa7` (PR #3266), and the five-clause gate with its 16-test mapping and
real-S3 wire proof remain bound at the head. Recorded 2026-12-24 under the published standing
delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` (rule decision by `conveyor-approver`
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester). The live project row
remains `active` at version 18; updating the record status is a separate live record act, and
issue #3133 is recorded `CLOSED` in the published issue registry.
