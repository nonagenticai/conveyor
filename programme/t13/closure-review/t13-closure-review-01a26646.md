---
document_id: "01a26646-83d7-758b-9054-acd8e1a8bbaf"
version: 1
title: "T13 — Closure review"
project: "T13"
unit: "#387"
category: "closure-review"
published_at: "2026-12-11T18:15:11.086651+00:00"
---

# T13 — Closure review

Project: T13 — Tool platform · Track: v2 · Tranche: 3 · Plan: docs/SPEC_V2.md §12
Unit: issue #76; delivered by PR #352
Measured at: main@f14b7d36, 2026-11-19 · Project row: closed

## Outcome vs acceptance

The acceptance set is the `docs/SPEC_V2.md` §12 row T13; the project brief declares the same five clauses.

| Acceptance clause | Evidence | Verdict |
|---|---|---|
| A development job calls coding through the broker (not `nonagenticai_mcp_server`) | `crates/actions/src/tools.rs:57` (`tools.call`, `HandlerRef::Broker`), dispatch `crates/actions/src/invoke.rs:843`, `crates/actions/src/broker.rs:invoke_broker`; `crates/actions/tests/tool_platform.rs::a_bound_job_calls_coding_through_the_broker` | pass — proved against a counted stub of the declared `coding_jobs.create` destination, not the live coding service |
| A `tool_call` is recorded | `migrations/0055_tool_platform.sql::tool_call`; `crates/actions/src/broker.rs::write_ledger`; `tool_platform.rs::one_call_is_one_ledger_row` | pass |
| A destructive call without the tenant's configured approvals is refused | `crates/actions/src/broker.rs` destructive gate through `require_approval_tx`; `tool_platform.rs::a_destructive_call_without_approvals_is_refused` (403 `approval_required`, zero destination hits, no ledger row) | pass |
| Schema-invalid input is refused before the backend call | `crates/actions/src/spec.rs:validate_input` plus pattern/bounds; `crates/actions/src/broker.rs:invalid_tool_input`; `tool_platform.rs::a_closed_schema_refuses_before_the_call` (422 `tool_input_invalid`, zero hits) | pass |
| A job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt | `crates/actions/src/storage.rs:key_for`/`::put`/`::get_verified`; `tool_platform.rs::a_job_round_trips_a_tenant_prefixed_object`; `::the_compiled_prompt_carries_no_s3_key` | partial — adapter-level only, in-memory by default, no job-facing action; the prompt proof is a static compile |

Beyond the five clauses, the SPEC row also names the coding toolkit and one kag-era toolkit, credential profiles, and the migration of V1's external actions. None of those three landed as described: no toolkit or tool data exists (tests seed rows directly), `credential_alias` is stored but never read, and the external actions remain registered and directly invocable while the broker dispatches through them. The effect classes and the four tables are delivered.

## Evidence

- `migrations/0055_tool_platform.sql`: `toolkit`, `tool`, `tool_binding`, `tool_call`, all tenant-scoped and FORCE RLS; the effect enum, the binding's XOR target, the default-`read` ceiling and the append-only ledger's 64-hex input hash.
- `crates/actions/src/broker.rs:invoke_broker`: the seven-step order, typed `409 tool_not_ready`/`403 tool_effect_forbidden`/`422 tool_input_invalid`, approval before dispatch, one external dispatch after the read transaction closes, redaction, 1 MiB cap, one `tool_call` row and one `tool.called` event.
- `crates/store/src/tool.rs` and `crates/actions/src/storage.rs` (`tenant/<tenant>/…`, SHA-256, 64 MiB cap, hash-checked read-back, no bucket administration).
- Seven merged scenarios in `crates/actions/tests/tool_platform.rs`; the wire-level `crates/actions/tests/s3_wire.rs`; HTTP/MCP parity for the 409 in `crates/actions/tests/parity_http_mcp.rs:5435`; the externals guard `crates/api/tests/externals_declared.rs:31`.
- CI at merge sha `a409efe3`: `ci` push run 44378450546 `success`, `merge_group` `ci` run 44374460558 `success`, CodeQL/delivery/board/issue-registry `success`.
- Programme record: issue #76 CLOSED 2026-11-18T19:14:49Z; PR #352 MERGED 2026-11-18T19:14:47Z at `a409efe3`; `main@f14b7d36` contains the merge.

## Open items

1. Catalogue actions: eleven of the design's twelve are unbuilt. No claim checked — `gh issue list`/`git ls-remote` were not run by this review. Candidate homes: T14 for import, T15 for authoring/publication; the design assigned them to T13.
2. The coding and kag-era toolkits as published rows with probes: absent; T14's row is the import wave.
3. Direct invocation of the external actions: still possible; decide whether the broker is the only job path or the externals remain engine actions. The guard covers handlers, not callers.
4. Credential-profile resolution from `secret` by alias and the `sealed-profile` auth adapter: unimplemented; `credential_alias` has no consumer.
5. Spend budget (`429 tool_budget_exceeded`) and `rate_limit_per_min`: unimplemented and unenforced.
6. Job-facing storage: no action or tool calls `JobStorage`; the round-trip is in-process (in-memory by default) and the prompt proof is a static compile.
7. `input_schema` need not be closed (`additionalProperties:false` unenforced by the migration); published-toolkit immutability has no trigger.

## Decision

T13 is CLOSED, measured today: issue #76 closed 2026-11-18T19:14:49Z, two seconds after PR #352 merged at `a409efe3`. Four of the five gate clauses pass on merged tests; the storage clause is partial; the SPEC row's two toolkits, the external-action migration and the credential-profile mechanism did not land in this slice. The close records the core the gate was written for — one governed call path, a ledger, a data ceiling, a pre-dispatch refusal and a keyless storage adapter — and is not re-opened here. This review adds no new approval and makes no new close. The gaps above remain open items for T14/T15 and are not treated as satisfied.
