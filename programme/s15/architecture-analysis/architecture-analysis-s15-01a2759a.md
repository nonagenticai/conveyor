---
document_id: "01a2759a-26ca-733a-a40d-225f6c95c823"
version: 1
title: "Architecture Analysis — S15"
project: "S15"
unit: "S15"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:23.893905+00:00"
---

# Architecture Analysis — S15

## Current state

At S15's start S03 supplied `card_type`, `card`, `run`, `catalogue_entry` (including `kind='capability'` with 17 seeded rows) and `approval`; S06 supplied runs and approvals; S11 supplied `procedure`, `procedure_step` and action/gate validation; and S09 supplied `documents.ingest` → `strata_ingest` plus the external `retrieval.query` action. The slice builds five tables — `capability`, `capability_agent`, `capability_knowledge`, `capability_relation` and `work_package_memory` — with ten actions, two events, one consolidation job and a `strata_rag` client, migrating the 17 catalogue rows into `capability` in `0020_capability.sql`. The design authority is `docs/KNOWLEDGE-MEMORY.md`, and the frontmatter records the slice as built 2026-11-28 with build records covering steps 1–5, step 12 readiness and property (d). The objective is the persisted executor spec and its resolution, not a model loop: `capability_agent` is consumed by S13's `agent.run`.

## Options considered

Five tables are kept rather than one: `capability` and `capability_relation` are the aggregate, `capability_agent` is configuration with its own lifecycle, `capability_knowledge` is a versioned binding on a different cadence, and `work_package_memory` is the only high-write table, so folding them would put a per-run write behind the same lock as an admin edit. Capability is a table rather than a catalogue kind because it is an FK target carrying executable definition, and one `capability` pack is used rather than one per capability because a pack is one root with immutable versions. The conveyor owns the binding while `strata` owns retrieval, hot rows are the record and digests are derived, and `retrieval.query` stays a raw passthrough while `knowledge.query` is the only capability-bound path a run uses. Readiness is a pre-run refusal (`409 capability_not_ready` with `blocking[]`) rather than a mid-run warning, and `prompt_ref` resolves a built-in `<name>@<version>` rather than a tenant-authored prompt table.

## Risks

Cross-source dedupe in `strata_rag` is the first trap: identical text belongs to the first source and pruning that source deletes the shared document, so the digest carries a `work-package: <card_id>` header as the defence. Immutable documents mean consolidation is ingest-new plus prune-old, never a PUT, and one document per request is embedded synchronously, so consolidation runs in a job rather than per event. Pack targeting is explicit because a default query searches only the caller's tree and platform leaves must be named in `leaf_ids`; a missing required pack fails the run `knowledge_degraded` after start, while readiness blocks it before the first step. Removing `catalogue_entry(kind='capability')` must move the seed and every lookup in the same migration, and every new table needs `tenant_id` plus RLS because a table without it is a cross-tenant leak. The slice must not become a second model loop: `capability_agent` is configuration and the loop is S13's `agent.run`.

## Dependency map

`depends_on: [S03, S04, S06, S11]`; S09's ingestion and `retrieval.query` are inputs, not capability bindings. Downstream, S13's `agent.run` consumes the resolved `{capability_agent_id, prompt_ref, model_ref}` step input, S16's prompt audit reads the same `prompt_ref` provenance key, and S10's copilot is the interactive surface. Migration ordering is load-bearing: S11's `0021_s11_run_capability` added `run.capability_id`/`run.capability_agent_id` as forward references, `0020` creates the capability tables, `0027` adds their foreign keys, and S13's `0030` owns the prompt catalogue the readiness check resolves. The edge direction is S11/S09 → S15 → S13's executor and S16's audit, never the reverse.

Sources: docs/plans/slices/S15-capability-knowledge-memory.md
