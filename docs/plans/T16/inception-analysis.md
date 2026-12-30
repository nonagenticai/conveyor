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
| `strata_ingest` endpoint | `ingest_rdf`; `ingest_sop` and `ingest_process` with a store id | `503 source.strata_unavailable` | the strata call |
| The tenant's `strata_ingest.token` for an endpoint it chose | the same | `422 source.strata_not_configured` | the strata call |
| Object store | the same | `503 source.storage_unavailable` | the strata call |
| Published `procedure.author` process | `ingest_sop`, each `ingest_batch` item | `404`, or `409 process.not_published` when only a draft exists | the strata call |
| A board, and a lane on it, for the named project | the same | `409 intake_board_missing`, `409 intake_lane_missing` | the strata call |
| A free source key | every ingestion action | `409 source.conflict` | the strata call |
| A readable diagram | `ingest_process` | `422 converter.invalid`; the source stays recorded | the strata call |
| No open draft for the process key | `ingest_process` | `409 procedure.draft_exists` | the strata call |

"Before the strata call" means that rows already written in the request roll back with the refusal.

A tenant that sealed no `llm_medium.token` is not misconfigured: its endpoint may need none, and
the endpoint itself refuses an unauthenticated call if it does.

## Three gaps found and closed (#4086)

1. **The intake accepted work it could not do.** With no converter registered, `ingest_sop`
   answered `200 queued`, opened a card and a run, and the failure appeared only in the worker's
   retries. It now refuses at the intake. A converter that is registered but down keeps the old
   behaviour: the source is recorded and the conversion is retried.
2. **A damaged credential was dropped.** If the sealed token could not be opened, or was not a
   bearer token, the converter logged a warning and sent the tenant's document without it. It now
   refuses and sends nothing.
3. **The document left before the conveyor had checked its own state.** `ingest_sop`,
   `ingest_batch`, `ingest_process` and `ingest_rdf` submitted to strata first, and only then found
   a taken source key, a missing board, lane or authoring process, or an existing draft. The
   request was refused and strata kept the document. Now the strata submission is the last step.
   Two requests with one source key meet on the key's unique constraint, so the second waits, is
   refused and sends nothing.

## What one transaction cannot close

Strata accepts the document before the conveyor commits. If that commit fails, or the request is
cancelled in between, strata and the object store keep a document that no conveyor row names. In a
batch the window lasts until the whole batch commits. `documents.ingest` has the same window and
the same answer: the submission names a `source_id` derived from the tenant, the source key and
the content, so the caller's retry names the same upstream source and not a second one. When
strata refuses the document, the stored object is deleted.

The source key and the intake board stay locked while strata answers, so other intakes on that
board wait for at most the submission's timeout.

## Acceptance of RQ-07

All six run against real Postgres in `crates/actions/tests/sop_ingestion.rs`, with the T16 gate:

| `@verify` | Test |
|---|---|
| `T16RQ07.1` | `an_unregistered_converter_refuses_the_sop_before_anything_is_recorded` |
| `T16RQ07.2` | `an_unusable_converter_credential_is_never_dropped` |
| `T16RQ07.3` | `an_ontology_import_refuses_on_each_missing_dependency` |
| `T16RQ07.4` | `an_sop_intake_that_refuses_sends_nothing_to_strata` |
| `T16RQ07.5` | `one_source_key_reaches_strata_once_and_a_retry_names_the_same_source` |
| `T16RQ07.6` | `a_refused_diagram_or_ontology_sends_nothing_to_strata` |

## Outside this work package

Every other caller that opens a sealed credential was read on 2026-12-30. Four log a credential
they cannot open and treat it as absent. None is ingestion code, so none is changed here:

| Where | What happens next |
|---|---|
| `produce/compose.rs` `ask` (scripts, briefs, storyboards, narration, web design, assessment) | the model call is made without the credential |
| `artifact_store.rs` (the coding job's artifact) | the coding service is called without the credential |
| `invoke.rs` (the generic external call) | refused, unless the action declares its credential optional: then called without it |
| `studio/providers.rs` (media generation) | refused, unless the service declares no credential: then called without it |

`integrations/research_evidence.rs` and `blog_commission.rs` also hide the reason, but they make no
call without the credential.
