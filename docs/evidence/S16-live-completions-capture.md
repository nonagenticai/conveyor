# S16 — the live rehearsal: one real `completions.create` capture with its cache class

**Date:** 2026-12-11T21:50Z · **Unit:** conveyor#2317 · **Branch:** `issue/2317-s16-live-capture`
**Test:** `crates/actions/tests/inference_live.rs::one_real_call_through_the_router_writes_one_ledger_row_with_a_served_model`, run with `--ignored --nocapture` and a real per-tenant licence token.

## Why this exists

`docs/evidence/v1-conformance-findings.json` finding `v1-s16-1` kept the live half of S16's gate a
**named gap**: the ignored rehearsal existed but had never run, because it needs a real
inference-router licence token that no checked-in file may carry. `docs/SPEC.md` §9 requires the
ledger to be "proved against a real call, not a fixture", and `docs/evidence/D23-EVAL-CALLER.md`
and `docs/evidence/IMPROVE-01.md:58` record stub hits only. This file is the record of that one
real call.

## The call

- **Router:** the deployed inference router's public endpoint,
  `https://api.nonagentic.ai/inference-router` (the action's declared path is
  `/api/chat/completions`, so the invocation posted to
  `https://api.nonagentic.ai/inference-router/api/chat/completions`).
- **Request:** model `local-llm` (the router's reserved platform model), one user message
  `say ok`, invoked through the action engine with a process-step usage context
  (`prompt_ref = process:s16-live`, `prompt_version = 1:1`).
- **Licence:** a 60-minute bundle token minted for app `inference-router` on a scratch licensing
  tenant — `s16live-20261211`, external ref `conveyor:s16live-20261211`, plan `standard`. The raw
  token lived only in a 0600 file for the run; it is not in this file, the commit, the PR or any
  message. The licence was revoked immediately after the run (see Cleanup).
- **Result:** HTTP 200 with a non-empty assistant message, and **exactly one** `inference_call`
  row for the test tenant: `outcome = ok`, `model = local-llm`, `served_model = local-llm`,
  `caller_kind = process_step`, one join key (the run id).

## The receipt (verbatim, credential-free)

```text
S16LIVE-RECEIPT {"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"cache_status":"miss","caller_kind":"process_step","completion_tokens":2,"created_at":"2026-12-11T21:50:33.788695+00:00","latency_ms":1366,"model":"local-llm","outcome":"ok","prompt_ref":"process:s16-live","prompt_tokens":25,"router_response_usage":{"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"completion_tokens":2,"prompt_tokens":25,"total_tokens":27,"usage_extra":null},"served_model":"local-llm","tenant":"01a26716-1d68-7ea6-b9c1-e292dbcc5ab4","total_tokens":27}
```

The test asserts the stored row against the router's own response, field for field: the five
counters (`prompt_tokens 25`, `completion_tokens 2`, `total_tokens 27`,
`cache_creation_input_tokens 0`, `cache_read_input_tokens 0`) and the derived cache class. The
committed receipt is itself guarded: `crates/actions/tests/inference_capture.rs` parses this line
and refuses a class its counters deny.

## The cache class

The router's `usage` object carried `cache_creation_input_tokens = 0` and
`cache_read_input_tokens = 0`. By D23's rule (`CacheStatus::of`,
`crates/domain/src/inference.rs`): read > 0 is `hit`; read = 0 and creation > 0 is `write`; both
zero is `miss`; no usage is `unknown`. Neither counter moved, so the class is **`miss`** — and the
database's `inference_call_cache_status` CHECK refuses any other class for these counters.

Why not `hit`/`write`: the action's input schema exposes no provider cache-breakpoint control, and
`local-llm` is the estate's own weights, which have no provider prompt cache. The router reported
zeros; a zero-counter response is a miss by definition.

## Cleanup (mandatory, executed)

| step | call | result |
|---|---|---|
| Revoke | tenant-owner `POST /license/revoke` for licence `18f9e564-75e7-406b-ba37-915f9af37e26` with `X-Tenant-Id` | `{"revoked":true,"message":"License and all tokens revoked successfully",…}` |
| Archive | `PATCH /tenants/s16live-20261211/archive {"archived":true}` | `archived_at = 2026-12-11T21:50:41Z` |
| Erase | `POST /internal/tenants/01a26712-2193-72b5-b3e9-815bd652b3c1/erase` with the dry run's `plan_hash` as the erasure role | `{"already_erased":false,"erased":{"licences":1,"tokens":1,"subjects":1,"bundles":1,"grants":0,"dependency_grants":0,"byo_modes":0}}` |

**Retention rule:** none. The scratch licensing tenant, its licence, its token rows and its
bundle rows are destroyed. No conveyor tenant was installed for this run — the rehearsal's
Postgres is ephemeral and dropped by its own guard — so no conveyor-side schedule or row persists.

## What this does not do

- It does not exercise a provider prompt-cache `write` or `hit`: there is no cache breakpoint in
  the action's input, and `local-llm` has no provider prompt cache. The class recorded is the
  router's own answer for this call, not a probe of someone else's.
- It does not run on the deployed conveyor service (no `admin install` / sealed secret); the unit's
  scope is the shipped rehearsal against the deployed router on a fresh database.
- It does not edit the embedded audited ledger `docs/evidence/v1-conformance-findings.json`; the
  register row's live-gap sentence is superseded by this file, and re-resolving the ledger is a
  separate record change.
