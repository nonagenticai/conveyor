---
document_id: "01a27599-f6f9-7208-b693-3e0df5bb1561"
version: 1
title: "Inception Analysis — S15"
project: "S15"
unit: "S15"
category: "inception-analysis"
published_at: "2026-12-14T17:45:11.585814+00:00"
---

# Inception Analysis — S15

## Current state

S03 provides `card_type`, `card`, `run` and `catalogue_entry` (including `kind='capability'`, 17 seeded rows) plus `approval`; S06 the run and approval control plane; S11 `procedure`, `procedure_step` and action/gate validation; S09 `documents.ingest` → `strata_ingest` and the `retrieval.query` external action, neither of which is a capability binding. The design authority is `docs/KNOWLEDGE-MEMORY.md`, which this slice builds. S08's `project_capability` ledger was dropped by migration 0011 on the S00 day-2 verdict (0 rows, no consumer), so the capability aggregate has no predecessor to reconcile with. The slice builds the spec and its resolution, not a model loop: `capability_agent` is consumed by S13's `agent.run`.

## Reuse sources

`strata_rag/README.md` and `src/{query.rs,platform.rs,api/handlers.rs}`: Tenants, Query filters, Document sources, platform knowledge and migrations — the request/response shapes (`QueryBody`), pack keys, document-ingest fields and precedence rules, not the CLI or Rust types. `strata_ingest/README.md`: the API, job states and re-ingest copy — why ingestion is not reimplemented, not the job model. `crates/actions/src/integrations/external.rs` (S09): the external-call shape and breaker, giving timeout/breaker conventions but not an OpenAPI-ingested typed client. `crates/store/src/approval.rs`: `insert_approval_tx`'s nullable-`run_id` pattern. `docs/KNOWLEDGE-MEMORY.md` is the design authority the slice implements.

## Build vs reuse

Build five tables (`capability`, `capability_agent`, `capability_knowledge`, `capability_relation`, `work_package_memory`), ten actions, two events, one job kind and the `strata_rag` client for query, document write and source prune; migrate the 17 `catalogue_entry(kind='capability')` rows into `capability` and delete them in the same migration. The conveyor owns the binding and the hot memory rows; `strata` owns retrieval and the cold digest and is never the system of record. Do not build the model loop (S13's `agent.run`), embeddings or model hosting, answer generation, a tenant-authored prompt store (v1 resolves a built-in `<name>@<version>` `prompt_ref`), KAG (archived 2026-11-04) or the copilot (S10). `capability_agent` is configuration validated at write; `allowed_actions` registration and `prompt_ref` resolvability are readiness concerns checked before the run.

## Risks

- **Cross-source dedupe in `strata_rag`**: identical text belongs to the first source, and pruning that source deletes the shared document. First check: every digest carries the `work-package: <card_id>` header, and two cards with identical notes produce two documents with their own `source_id`.
- **Immutable documents**: there is no update-in-place. First check: consolidation is ingest-new + prune-old, and replaying `memory.consolidate` writes no second document.
- **Per-event ingestion**: one document per request, embedded synchronously. First check: consolidation runs as a job, never per event.
- **Pack targeting**: a default query searches only the caller's tree. First check: platform leaves are named in `leaf_ids`, and a pinned pack version does not follow a moved version.
- **Migration collision**: the plan named `0014`, which the webhook seal took, and S11's `0021` already added `run.capability_id`/`capability_agent_id` without FKs. First check: re-read `migrations/` at start, take the next free number (`0020` in the built plan), and add only the FKs and the `card_type`/`procedure` columns.
- **A second loop in S15**: if the slice calls a model it is building S13's `agent.run`. First check: zero `pgvector|hnsw|embedding` hits in `crates/` and `migrations/`, and a readiness `409 capability_not_ready` with zero `run_step` rows.
- **Two retrieval paths**: `retrieval.query` is the raw strata passthrough and `knowledge.query` is the capability-bound one — the only path a run uses. First check: a run never calls `retrieval.query` directly.

Sources: docs/plans/slices/S15-capability-knowledge-memory.md
