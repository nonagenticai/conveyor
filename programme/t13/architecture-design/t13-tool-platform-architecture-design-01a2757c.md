---
document_id: "01a2757c-ce99-72be-9e70-b4d67f99968c"
version: 1
title: "T13 Tool platform — architecture design"
project: "T13"
unit: "T13"
category: "architecture-design"
published_at: "2026-12-14T17:03:13.074140+00:00"
---

# T13 Tool platform — architecture design

This design adds the tool spine to the conveyor: one broker, four tables, one action family, an
effect ceiling that is data, a closed input schema, and a storage adapter a job can use without
ever seeing a key. It is the design T14 (estate toolkits), T15 (BYO), T16 (ingestion) and T17
(authoring) build on, and the one T6/T7 jobs call tools through.

## Context and boundary

- **Owns:** the `tool`, `toolkit`, `tool_binding` and `tool_call` tables; the `tools.*` action family; the broker's seven steps (resolve binding → pinned version → ceiling → schema → dispatch → ledger → event); the storage adapter's key discipline.
- **Does not own:** credentials (V1 `secret`, referenced by alias), approvals (the tenant's existing `approval_policy`/`approval_decision` and the destructive gate), the model (inference), the backends' health (their own probes), and the card/run state machine (a tool call never moves a card).
- **The one principle:** a job's only path to a backend is `tools.call`. V1's eight external actions migrate onto toolkit operations; the `externals_declared` guard keeps a second control plane from reappearing.

## Aggregates, tables and actions

**Migration `0052_tool_platform.sql`** (the next free number; `0051_tranche_review.sql` is last):

| Table | Key columns | Invariant |
|---|---|---|
| `tool` | `toolkit_id`, `name`, `version`, `input_schema`, `output_schema`, `effect`, `idempotent`, `timeout_ms`, `redact`, `destination`, `status` | the schema is closed (`additionalProperties:false`); `effect` is data, ranked `read<write<spend<destructive>` |
| `toolkit` | `key`, `version`, `auth_adapter`, `licence_app`, `owner_user_id`, `status` | immutable once published; a change is a new `key@version` |
| `tool_binding` | `scope` (`job`/`run`), `subject_id`, `toolkit_id`, `pinned_version`, `effect_ceiling`, `credential_alias`, `enabled` | the ceiling narrows, never raises; unpublishing unbinds new runs (`409 tool_not_ready`) |
| `tool_call` | `run_id`, `run_step_id`, `tool_id`, `tool_version`, `input_hash`, `status`, `latency_ms`, `bytes_in`, `bytes_out`, `cost`, `error_class` | one call is one row; no credential, no card transition |

**Reused, not created:** `secret` (credentials), `governed_asset(kind='tool_draft')`, `approval_policy`/`approval_decision`, `event`, `audit_event`, `inference_call`.

**Actions** (`tools.*`): `tools.list`, `tools.get`, `tools.probe`, `tools.call`, `toolkits.publish`, `toolkits.retire`, `tool_bindings.create`, `tool_bindings.update`, `tool_bindings.list`, `tool_bindings.retire`, `tool_calls.list`, `tool_calls.get`. Each is an `ActionSpec`, so HTTP, MCP and OpenAPI come from one declaration.

**The seven broker steps:** (1) resolve the binding for the run/step; (2) resolve the pinned toolkit version and the tool; (3) check the effect ceiling and the tenant's approvals for a `destructive` call; (4) validate the input against the closed schema (`422 tool_input_invalid`, zero network calls); (5) dispatch to the destination alias with the credential from the sealed profile; (6) write one `tool_call` row; (7) emit `tool.called`.

## Decisions

- **D44** — no runtime dependency on `nonagenticai_mcp_server`; its toolkits stay reference.
- **D57** — object storage is the MinIO instance directly, tenant-separated: every key is `tenant/<tenant_id>/project/<project_id>/run/<run_id>/<name>`, server-side encrypted, content-hashed, size-capped, with no bucket administration and no S3 key in the prompt.
- **No second control plane** — the eight V1 external actions are moved onto toolkit operations in the same PR; the externals guard proves no handler calls a service directly.
- **The ceiling is data** — `tool.effect` is the maximum; `tool_binding.effect_ceiling` narrows it; a request above the ceiling is `403 tool_effect_forbidden`; a `destructive` call without the tenant's configured approvals is refused before the destination is called.
- **Validation is closed** — `validate_input` gains `pattern`, `minimum`/`maximum`, `minLength`/`maxLength` and `minItems`/`maxItems`, and a tool-specific `422 tool_input_invalid` with the offending field.
- **Credentials are sealed** — a binding names a `credential_alias`; the broker resolves it from `secret`; the compiled prompt carries no key, token or URL.

## Acceptance

One scenario per issue part, each with its `Verify:` command in #76:

| Part | Scenario |
|---|---|
| P1 | a bound job calls coding through the broker (pinned version, no direct handler) — `tool_platform.rs::a_bound_job_calls_coding_through_the_broker`; no second control plane — the `nonagenticai_mcp_server` grep + `externals_declared` |
| P2 | one call is one ledger row with input hash, sizes and no credential — `tool_platform.rs::one_call_is_one_ledger_row` |
| P3 | a destructive call without approvals is refused before the destination — `tool_platform.rs::a_destructive_call_without_approvals_is_refused`; a binding cannot raise its ceiling — `tool_platform.rs::a_binding_ceiling_cannot_be_raised_at_run_time` |
| P4 | a closed schema refuses undeclared properties, patterns and bounds with zero requests — `tool_platform.rs::a_closed_schema_refuses_before_the_call` |
| P5 | a job round-trips a tenant-prefixed object — `tool_platform.rs::a_job_round_trips_a_tenant_prefixed_object`; the compiled prompt carries no S3 key — `tool_platform.rs::the_compiled_prompt_carries_no_s3_key` |

## Architecture artefacts

None are mandatory for this slice: the TOGAF ADM capability (T9) is not yet built, so there is no
ADM phase or plateau to satisfy and no typed artefact catalogue to fill. This design document is
the slice's architecture artefact; its reviewer is the T13 issue owner, and its acceptance is the
scenario table above. When T9 lands, T13's tables and actions enter the artefact repository as a
derivation of the blueprint.

## Migration and rollout

Forward-only, one migration `0052`. The V1 external actions move onto toolkit operations in the
same change; each destination alias is registered as a toolkit `key@version` with its tools and
schemas. Rollout is by binding: a toolkit is published, then bound to a job, then called. Rollback
is by retiring/unbinding the toolkit — new runs refuse `409 tool_not_ready`, in-flight runs finish,
and no migration is reversed.

## Links

Issue #76 · SPEC_V2 §11.1, §11.3, §11.4, §11.8, §11.10, §12 T13 · ADR 0004, ADR 0005 · the inception analysis published beside this document.
