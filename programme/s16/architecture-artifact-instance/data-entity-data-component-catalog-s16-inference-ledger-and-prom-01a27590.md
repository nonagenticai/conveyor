---
document_id: "01a27590-9bd6-7680-8e67-070aa96f529c"
version: 1
title: "Data Entity/Data Component Catalog — S16 Inference Ledger and Prompt Audit (Phase C)"
project: "S16"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:42.273437+00:00"
---

# Data Entity/Data Component Catalog — S16 Inference Ledger and Prompt Audit (Phase C)

## Metadata

Type catalog; phase C; plateau hld; version 1; status draft; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-28; project S16; tranche 7; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. This artefact is authored by the retrospective rework and does not attest contemporaneous intent.

## Entries

Three data entities and their components. `inference_call` carries the prompt identity, the token counts, the cache classes and the cost context; `prompt_audit` carries the audit run and its prompt sha; `prompt_audit_finding` carries one finding with its severity and its determinism key. Join keys to `procedure`, `procedure_step`, `run_step` and `conversation_turn` are integers without foreign keys, deliberately.

## Links

Derives from the Business Capability Map; realizes the capture capability; depends on the Technology Standards catalog for the constraint and RLS conventions. The no-foreign-key choice is recorded here rather than in code comments because it is an architecture decision a later session will otherwise reverse by reflex.

## Document

The entities are tenant-scoped and carry row-level security forced, so the catalogue names the tenant column as a component of every entity rather than as a convention. The absent foreign keys are an integrity trade: referential integrity checked by the database bypasses row-level security, so an orphan join is possible and the report has to catch it.
