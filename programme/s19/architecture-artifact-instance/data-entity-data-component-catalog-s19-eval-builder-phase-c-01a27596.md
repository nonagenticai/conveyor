---
document_id: "01a27596-4514-73df-90ca-b7858cdbbffd"
version: 1
title: "Data Entity/Data Component Catalog — S19 Eval Builder (Phase C)"
project: "S19"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:40:07.158505+00:00"
---

# Data Entity/Data Component Catalog — S19 Eval Builder (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S19; tranche 8; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Six entity groups and two additive changes. The instrument tables carry the eval, its frozen version, cases and metrics; `eval_run` names a version and a variant; the result row is the earned slot; `eval_attempt_error` is append-only; traces and audits carry the transcript and the construction review. The two amendments are S03's `approval.eval_id` with its partial unique index and S16's `inference_call.eval_run_id` with `caller_kind` gaining `eval`. No entity carries a cost column.

## Links

Derives from the Business Capability Map; realizes all five capabilities; depends on the Technology Standards catalog for the RLS, invariant and derivation rules. The source is `docs/plans/slices/S19-eval-builder.md` §2 and §5 plus `02-DATA-ARCHITECTURE §2.19`, which is the DDL of record. The two amendments are named as contract changes in the plan's §9 decisions.

## Document

The catalog is published as an architecture-artifact-instance by the rework factory. The entity choices are the architecture: the answer key is absent from every viewable type, the failed attempt cannot write the slot, and cost is derived from the inference ledger, so no eval table can disagree with the bill.
