---
document: T13/evidence
version: 1
status: published
project: T13
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-12-23
artifact_kind: evidence
phase: G
plateau: capability
---

# T13 — Tool platform: evidence

## Claim

The tool platform's declared acceptance is exercised against real systems: the MinIO/S3 wire
tests run un-ignored against a real S3-compatible endpoint with SSE-S3 AES256 and the T13 gate
refuses an ignored mapped test and binds the executed wire proof; `coding_jobs.*`,
`coding_workspaces.*` and `coding_github.call` are reachable only through `tools.call` under a
binding; the job storage adapter resolves the tenant's sealed MinIO credential profile with no
process-env fallback and no encryption-disable escape; and `tools.usage` reports per-tool
success rate, p95 latency, error classes with counts and total cost from the `tool_call` ledger
over the window.

## Evidence

- Wire proof: `crates/actions/tests/s3_wire.rs::the_s3_wire_round_trips_over_http_with_sigv4`,
  `::the_job_storage_adapter_round_trips_under_the_tenant_prefix`,
  `crates/actions/tests/tool_job_storage.rs::a_job_storage_round_trip_survives_a_new_process`
  (un-ignored; child half `tool_job_storage::the_child_process_reads_the_job_object` stays reachable only
  through the parent re-exec), `::every_sealed_write_requests_sse_s3_aes256`.
- `scripts/prove-s3.sh` starts RustFS with `RUSTFS_SSE_S3_MASTER_KEY`, creates the bucket,
  refuses `CONVEYOR_S3_BACKEND=memory`, runs `s3_wire` and `tool_job_storage` un-ignored and
  prints `S3_WIRE_PROVEN`; `.github/workflows/ci-public.yml` asks
  `scripts/ci/shard_s3_profile.py` which shards' nextest plan selects `s3_wire` or
  `tool_job_storage` (full four-shard plan: shards 2 and 3; affected plans are followed too) and
  starts the same RustFS endpoint only there. The executed receipt is
  `docs/evidence/rework/T13/s3-wire-proof.json`, bound by the gate's content binding and by
  `docs/evidence/rework/T13.json`.
- Broker-only coding path: `crates/actions/src/integrations/external.rs::is_coding_destination`
  names all 28 actions; `crates/actions/src/invoke.rs::precheck` and `invoke_imported` refuse a
  direct HTTP/MCP/run-context call `403 internal_action` before any backend request or ledger
  row. Tests: `crates/actions/tests/coding_jobs.rs::every_coding_external_action_refuses_a_direct_call`,
  `::a_granted_agent_reaches_coding_through_the_broker`,
  `crates/actions/tests/tool_platform.rs::a_bound_job_calls_coding_through_the_broker`,
  `::one_call_is_one_ledger_row`;
  `crates/api/tests/externals_declared.rs::no_handler_calls_a_service_directly`.
- Sealed credential profile: `crates/actions/src/integrations/objects.rs::MinioProfile` /
  `MINIO_PROFILE_SECRET` (`minio.profile`), `crates/actions/src/storage.rs::open_for_tenant`,
  `crates/actions/src/storage_actions.rs` (`storage.put`/`storage.get`). Tests:
  `crates/actions/tests/tool_platform.rs::a_job_storage_uses_the_tenants_sealed_minio_profile`,
  `::an_absent_or_unreadable_minio_profile_is_storage_unavailable`,
  `::a_job_round_trips_a_tenant_prefixed_object`,
  `::the_compiled_prompt_carries_no_s3_key`,
  `::a_call_uses_the_bindings_sealed_credential`,
  `::a_binding_without_a_credential_cannot_call_a_credentialed_toolkit`,
  `crates/actions/tests/tool_store.rs::no_endpoint_refuses_instead_of_falling_back_to_memory`,
  `s3_wire.rs::every_sealed_write_requests_sse_s3_aes256`.
- Per-tool metrics: `crates/actions/src/toolkits/usage.rs` (`ToolUsage` success rate, p95
  latency, error classes with counts, total cost; zero-use rows carry empty metrics) and
  `crates/store/src/tool.rs::usage_since` (windowed, non-refused `tool_call` aggregation).
  Tests: `crates/actions/tests/estate_toolkits.rs::tools_usage_reports_per_tool_metrics_from_the_ledger`,
  `::tools_usage_window_refused_and_zero_use_stay_truthful`,
  `::the_zero_use_report_flags_only_uncalled_tools`,
  `crates/actions/tests/tool_platform.rs::tools_retire_unbinds_a_zero_use_toolkit`.
- Gate: `scripts/check-t13-tool-platform-gate.py` maps the five declared clauses (16 tests,
  including the S3 wire round trip), refuses `#[ignore]` on a mapped test through the shared
  `gate_evidence.ignored_test_problems` helper, and validates the wire proof receipt. It also
  binds the six reconciled 2026-12-23 open-item clauses (14 tests) as `RECONCILED_CLAUSES`
  without altering the content-bound digest of the five declared clauses.
  Issue #3133; harness `scripts/ci/tests/t13_tool_platform_proof.sh`; audit
  `scripts/ci/tests/test_audit_t13.py`.

## Verification

`bash scripts/ci/tests/t13_tool_platform_proof.sh <T13P1.1|T13P1.2|T13P2.1|T13P2.2|T13P3.1|T13P3.2|T13P4.1|T13P4.2>`
runs the offline verifier; `python3 -I scripts/check-t13-tool-platform-gate.py --self-test` and
`--check` validate the gate binding and the content-bound receipt; `python3 -I
scripts/ci/tests/test_audit_t13.py` runs the audit fixtures. The named Rust targets run in the
PR's `preflight`/`ci-public`; `scripts/prove-s3.sh` is the real-S3 endpoint run.

## Reconciliation — 2026-12-23 (issue #3479)

The published closure review output `01a27588-da9c-7408-9b5b-875e6cea6ccd` (2026-12-14) left
items open; each is discharged on merged evidence at main@2389a9f0e0. The verdict table with
file and id references is `docs/evidence/rework/T13/2026-12-23-reconcile/evidence.md`; the
superseding closure review is `docs/plans/T13/closure-review.md`.

- `v1-p116-1` — `crates/actions/tests/sop_ingestion.rs::a_missing_operation_opens_a_tool_request_and_binds_once_published`.
- `v1-p111-1` — `tool_bindings.create|update|retire|list` in `crates/actions/src/toolkits/bindings.rs`; `crates/actions/tests/tool_bindings.rs::the_production_path_writes_a_binding` (`@verify=TOOL.13`); `crates/actions/tests/tool_platform.rs::a_registered_binding_writer_creates_the_grant`.
- `v1-p1110-1` — `crates/actions/tests/tool_store.rs::no_endpoint_refuses_instead_of_falling_back_to_memory`; `crates/actions/tests/storage_actions.rs::a_job_object_round_trips_through_the_actions_and_a_cross_tenant_name_is_refused`; `docs/evidence/rework/T13/s3-wire-proof.json`.
- Destructive execution — `crates/actions/tests/tool_execution_destructive.rs::a_destructive_tool_executes_under_its_gate`.
- Kag-era toolkit and V1 external-action migration live calls — `docs/evidence/t14/live/2026-11-26/01-probe.json`, `14-call-coding.json`, `14-call-retrieval.json`; `crates/actions/tests/toolkit_publish_live.rs::coding_and_kagera_toolkits_publish_with_probes`, `crates/actions/tests/tool_v1_migration.rs::a_v1_external_action_migrates_and_runs_live`.
- Sub-features — `v1-w4a-5` (`tool_platform.rs::a_call_over_the_tool_timeout_is_pending_and_resumes`); `v1-p111-3` (`tool_platform.rs::a_declared_redact_field_is_replaced`, `crates/actions/src/toolkits/manifest.rs::a_redact_only_change_moves_the_content_hash`); `v1-p118-2` (`tool_authoring.rs::a_published_tool_carries_its_idempotency_and_output_schema`); `v1-w4a-6` (`byo_tools.rs::only_the_bound_subset_is_callable_and_each_call_is_audited`, `::a_call_time_url_is_refused_and_a_byo_toolkit_is_tenant_scoped`, `tool_byo_publication.rs::a_byo_toolkit_publishes_or_is_waived`, `tool_authoring.rs::the_publishing_job_cannot_widen_its_own_effect_ceiling`).

Open items after reconciliation: None. The live project row remains `active` at version 18
(`docs/evidence/rework/T13/2026-12-16-projects-get.json`); the 2026-12-21 design-pack snapshot
records `provenance.commit` `9f38514dae2516c9ba2775143f66f22aeb95dd2f` on all 43 T13 outputs.
Issue #3133 still reads `OPEN` with `status:claimed` in the snapshot issue registry; the wave-2
delivery merge is `6b56c67aa7` (PR #3266).

## Links

- `docs/SPEC_V2.md` §11.3, §11.9, §11.10, §12 row T13
- `acceptance/programme/T13.toml`; `docs/evidence/rework/T13.json`;
  `docs/evidence/rework/T13/s3-wire-proof.json`
- `docs/plans/T13/closure-review.md`; `docs/evidence/rework/T13/2026-12-23-reconcile/`
- Issue #3133; historical T13 units #76, #2893.

## Gap

No live deployment is claimed: the wire proof runs against a throwaway RustFS endpoint and the
sealed credential profile is tenant data created through the existing platform path. Live
MinIO cluster deployment remains a separate operational act, out of this package's scope.
Open items from the superseded closure review: None.
