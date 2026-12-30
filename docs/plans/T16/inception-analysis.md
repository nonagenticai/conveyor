---
document: T16/inception-analysis
version: 1
status: draft
project: T16
category: inception-analysis
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: G
plateau: HLD
---

# T16 — Inception analysis

## Question

What does an ingestion depend on, and what happens when one of those things is not configured?
RQ-07 answers for the whole service: *an unresolved binding, pack, prompt or tool refuses before
the first call or action*. This analysis applies it to each ingestion action.

## Dependencies and refusals

Read from `crates/actions/src/procedure/ingest.rs`, `integrations/convert.rs` and
`integrations/strata_dependency.rs` on 2026-12-30.

| Missing | Actions | Refusal | Before |
|---|---|---|---|
| Registered `llm_medium` endpoint | `ingest_sop`, each `ingest_batch` item | `503 unconfigured` | any row or call |
| A usable sealed `llm_medium.token`, when the tenant sealed one | the same, and `convert_source` | `503 unconfigured` | the model call |
| `strata_ingest` endpoint | `ingest_rdf`; `ingest_sop` and `ingest_process` with a store id | `503 source.strata_unavailable` | any row or call |
| The tenant's `strata_ingest.token` for an endpoint it chose | the same | `422 source.strata_not_configured` | any row or call |
| Object store | the same | `503 source.storage_unavailable` | the strata call |
| Published `procedure.author` process | `ingest_sop` | the run start's own refusal | the run |

A tenant that sealed no `llm_medium.token` is not misconfigured: its endpoint may need none, and
the endpoint itself refuses an unauthenticated call if it does.

## Two gaps found and closed (#4086)

1. **The intake accepted work it could not do.** With no converter registered, `ingest_sop`
   answered `200 queued`, opened a card and a run, and the failure appeared only in the worker's
   retries. It now refuses at the intake. A converter that is registered but down keeps the old
   behaviour: the source is recorded and the conversion is retried.
2. **A damaged credential was dropped.** If the sealed token could not be opened, or was not a
   bearer token, the converter logged a warning and sent the tenant's document without it. It now
   refuses and sends nothing.

## Acceptance of RQ-07

All three run against real Postgres in `crates/actions/tests/sop_ingestion.rs`, with the T16 gate:

| `@verify` | Test |
|---|---|
| `T16RQ07.1` | `an_unregistered_converter_refuses_the_sop_before_anything_is_recorded` |
| `T16RQ07.2` | `an_unusable_converter_credential_is_never_dropped` |
| `T16RQ07.3` | `an_ontology_import_refuses_on_each_missing_dependency` |

## Outside this work package

Other callers that log and drop a credential they cannot open (`artifact_store.rs`, the generic
external call in `invoke.rs`) are not ingestion code and are not changed here.
