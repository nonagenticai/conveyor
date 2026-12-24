---
document_id: "01a28060-007c-72f8-8862-455aeeb9d655"
version: 1
title: "Epic — T13 Tool platform"
project: "T13"
unit: "T13"
category: "epic"
published_at: "2026-12-16T19:42:00.756140+00:00"
---

# Epic — T13 Tool platform

## Epic

T13 delivers the tool platform of SPEC_V2 §12: the broker `tools.call` is the only path from a
conveyor-internal run to a job backend; one call writes one `tool_call` ledger row; a destructive
call without the tenant's configured approvals is refused before dispatch; schema-invalid input
is refused before the backend call; and a job writes and reads a tenant-prefixed MinIO object
with no S3 key in the prompt.

The outcome is observable end to end through the executable acceptance manifest
`acceptance/programme/T13.toml` and its capability check `T13-tool-platform-gate` (5 clauses, 15
named tests mapped and bound): a bound job calls coding through the registered broker
destination and never `nonagenticai_mcp_server`; the ledger records the version, credential
alias and evidence; a destructive tool without approvals is refused `403 approval_required` with
zero destination requests; a closed-schema violation is refused `422 tool_input_invalid` with
zero network calls; and the storage adapter keys every object under `tenant/<tenant_id>/` while
the compiled prompt carries no access key, secret or S3 URL. The live project row
`01a1d039-0d37-730f-8f8a-2f50e5a0933d` is `active` at version 18 (phase G, tranche 3,
`measured_status: built`), reopened on the 2026-12-16 output-provenance gap tracked by #2918.

## Features

| Feature | Acceptance | Test / evidence |
|---|---|---|
| A development job calls coding through the broker, not `nonagenticai_mcp_server` | a bound job dispatches to the registered coding destination alias and no runtime crate or app names `nonagenticai_mcp_server` | `crates/actions/tests/tool_platform.rs::a_bound_job_calls_coding_through_the_broker`, `crates/actions/tests/coding_jobs.rs::a_granted_agent_reaches_coding_through_the_broker`, `crates/actions/tests/tool_job_path.rs::the_job_path_decision_is_recorded`, `crates/api/tests/externals_declared.rs::no_handler_calls_a_service_directly` |
| A `tool_call` is recorded | one successful broker call writes exactly one `tool_call` row and one `tool.called` event, and the ledger names the version, credential alias and evidence | `crates/actions/tests/tool_platform.rs::one_call_is_one_ledger_row`, `crates/actions/tests/tool_ledger.rs::the_ledger_names_the_version_alias_and_evidence` |
| A destructive call without the tenant's configured approvals is refused | a destructive effect with no approved matching approval is refused `403 approval_required` before dispatch, with an empty ledger; an authorised destructive call executes under its gate | `crates/actions/tests/tool_platform.rs::a_destructive_call_without_approvals_is_refused`, `crates/actions/tests/tool_execution_destructive.rs::a_destructive_tool_executes_under_its_gate` |
| Schema-invalid input is refused before the backend call | undeclared properties, pattern violations and numeric-bound violations are refused `422 tool_input_invalid` with zero destination calls and no `tool_call` row | `crates/actions/tests/tool_platform.rs::a_closed_schema_refuses_before_the_call`, `crates/actions/tests/tool_input_schema.rs::a_schema_invalid_call_is_refused_and_writes_no_tool_call_row`, `crates/actions/tests/tool_input_schema.rs::an_extra_input_field_is_refused` |
| A job writes and reads a tenant-prefixed MinIO object with no S3 key in the prompt | the storage adapter round-trips an object under `tenant/<tenant_id>/` (including across processes and over the S3 wire) and the compiled prompt carries no S3 access key, secret or `CONVEYOR_S3_` name | `crates/actions/tests/tool_platform.rs::a_job_round_trips_a_tenant_prefixed_object`, `crates/actions/tests/tool_platform.rs::the_compiled_prompt_carries_no_s3_key`, `crates/actions/tests/tool_job_storage.rs::a_job_storage_round_trip_survives_a_new_process`, `crates/actions/tests/s3_wire.rs::the_job_storage_adapter_round_trips_under_the_tenant_prefix` |

## Enablers

- The single broker path `crates/actions/src/broker.rs`: `validate_input(` before dispatch,
  `require_approval_tx` for destructive effects, and `insert_call` for the ledger row.
- The tool tables (`tool`, `toolkit`, `tool_binding`, `tool_call`) over the single PostgreSQL
  store, with effect classes `read`, `write`, `destructive` and `spend` and binding-scoped
  credential aliases over sealed secrets.
- The storage adapter `crates/actions/src/storage.rs` with `TENANT_PREFIX = "tenant"` and the
  `key_for` builder used by the MinIO/S3 adapter.
- The executable acceptance instrument: `acceptance/programme/T13.toml` with
  `scripts/check-t13-tool-platform-gate.py --self-test`, mapping every clause of the declared
  gate to the named tests above, plus `scripts/ci/tests/test_audit_t13.py`.
- The delivery contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed` (supersedes
  `01a23ac9-b976-7eed-bc32-d398849c9fff`) and its Phase-G review
  `01a27ffb-911a-7198-bcc4-ad149b06de33` (level `compliant`), recorded under the published
  standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

## WSJF

| Input | Value |
|---|---|
| Business value | 8 |
| Time criticality | 5 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 5 |
| **WSJF** | **(8 + 5 + 8) / 5 = 4.2** |

The inputs are the T13 WBS deliverable `01a20277-8d10-702f-a975-4dd6469e7b1d` (accepted) and
its counterpart `01a20279-82b3-77d7-afb4-19c99e62330b`, re-estimated in the tranche-3
refinement cadence `01a20280-d52b-7791-a9b1-ebc2a10b5c3d` ("one open P1 plus closure").
Ordering: the tranche-3 PI plan `01a20280-a739-7bb9-823f-232f34b32aaa` delivers T13 with S04
and T3; T13 follows its prerequisites T2 and P0.

## Dependencies

Upstream (kind `needs`): T2 Decision ladder and P0 Programme definition (`meta.depends_on`:
`needs` T2, `needs` P0).

Downstream tools built on the T13 platform include T14 Estate toolkits, T15 Content studio,
T16 SOP/RDF/OWL ingestion and T17 Tenant asset authoring.

## PI objectives

The tranche-3 PI plan cadence `01a20280-a739-7bb9-823f-232f34b32aaa` commits T13 to:

- **O1** (committed, business value 10): "T13 proves the governed call path: release-grant
  enforcement at tools.call, job storage over the broker, retirement over the zero-use report,
  and long-op resume"

## Demo evidence

The accepted WBS deliverable `01a20277-8d10-702f-a975-4dd6469e7b1d` carries demo credit
`01a202c3-3e75-7861-94f3-d4773631bc04` from the tranche-3 demo cadence
`01a20280-ef3f-7aac-8fad-3840a7995847`, credited 2026-11-22T10:17:58Z, with evidence
`acceptance/programme/T13.toml`, `docs/evidence/rework/T13.json` and
`docs/evidence/rework/T13/acts.md`. The demonstration is the five gate clauses above: the bound
coding call through the broker, one ledger row, the destructive approval refusal, the closed
schema refusal before the backend call, and the tenant-prefixed storage round trip with no S3 key
in the prompt. The published acceptance evidence is document
`01a2757d-73e9-74ec-bec7-69221c231e52` ("T13 — Evidence"); the executable gate check
`T13-tool-platform-gate` exits 0 with 5 clauses and 15 tests mapped and bound.

## Inspect & adapt

The tranche-3 retrospective produced lesson `01a22210-371f-727c-b652-c4668587b45a`: a clean
build before a lock regeneration is the only trustworthy verdict — the shared target answered
with another session's metadata and the first lock was hashed from a stale binary.

The 2026-12-16 acceptance repair (issue #2893) re-issued the T13 delivery contract under the
published standing delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` after the prior review
cited the unpublished `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, recorded the same compliant
verdict on the new live contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed`, bound the executable
`T13-tool-platform-gate` capability check into the manifest, and reopened the row to `active`
because output commit provenance (`provenance.commit=null` on all 42 published T13 outputs)
remains pending the shared output-provenance mechanism (#2918 / batch branch). The change
produced: T13's acceptance now rests on an executable clause-bound gate and a published
delegation rather than retrospective document-only claims.

## Links

- Project: T13 `01a1d039-0d37-730f-8f8a-2f50e5a0933d` (active), programme
  `01a1d039-0d24-7d16-ae52-4841e96ccfac`, tranche 3 `01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52`.
- Plan and acceptance: `docs/SPEC_V2.md` §11.3, §11.4, §11.10, §12;
  `acceptance/programme/T13.toml`; `scripts/check-t13-tool-platform-gate.py`;
  `scripts/ci/tests/test_audit_t13.py`.
- Contracts and review: delivery contract `01a27ffa-a293-702a-a99b-cd608e1fe6ed` (supersedes
  `01a23ac9-b976-7eed-bc32-d398849c9fff`), Phase-G review `01a27ffb-911a-7198-bcc4-ad149b06de33`,
  published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.
- Published record: acceptance evidence `01a2757d-73e9-74ec-bec7-69221c231e52`, project brief
  `01a2757e-5e51-7651-90e6-09b672fdcbd1`, closure review `01a2757f-2280-7649-b591-91eaf27a5f2c`.
- Issues: #76, #2893.
- Evidence: `docs/evidence/rework/T13.json` and `docs/evidence/rework/T13/`.
