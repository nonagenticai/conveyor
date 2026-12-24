---
document_id: "01a27590-594a-7360-9121-be560b43bf5d"
version: 1
title: "Project Brief — S15 (retrospective, 2026-11-29)"
project: "S15"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:37:31.313092+00:00"
---

# Project Brief — S15 Capability, Knowledge and Memory (retrospective, 2026-11-28)

## Outcome

A capability is a persisted aggregate — executor spec, versioned knowledge binding and hot/cold memory — that a card's run resolves, readiness-checks and records before any step runs, rather than a word in a catalogue that a run can name but not resolve.

## Boundary

S15 owns the capability model, its tables, its readiness check, the retrieval binding and the memory record. It does not own the model loop (S13's `agent.run`), the copilot surface (S10), embeddings, model hosting or answer generation, a tenant-authored prompt store, KAG, or S08's dropped `project_capability` ledger.

## Reuse sources

S03's `card_type`, `card`, `run`, `catalogue_entry` and `approval`; S11's `procedure`, `procedure_step` and the `resolve_start_context` / `ensure_start_ready` seam; S09's `documents.ingest` to `strata_ingest`, `retrieval.query` and the external-call breaker; and the nullable-`run_id` approval insert. `knowledge.query` and `memory.recall` ship in `conveyor-actions`, never in `conveyor-api`.

## Inception units

Four: the Phase A set (stakeholders, drivers, requirements, concept), the Phase B capability map, the Phase C data entities and the Phase D standards. Each is one authored artefact in this pack.

## Dependencies

S13 supplies `agent.run`, S10 the copilot surface, S09 the strata actions, S11 the start seam, S03 the catalogue and S16 the prompt-audit provenance. S19-B's lease and S20's reserved migration number constrain the lane rather than the build.

## Acceptance

`acceptance/programme/S15.toml` at the pinned snapshot. The gate is capability resolution, pre-run readiness, pinned retrieval, consolidated memory and recall by `source_id`; two of those properties are currently unproved and are recorded as open.

## Capabilities

Three: capability resolution (a run becomes a resolved executor and binding), grounded retrieval (a question becomes a cited passage from a pinned pack) and memory (a run becomes a record that outlives it).

## Plan

Steps 1–4 are built; step 5's seven actions are open and are the slice lane's next work. No part of this pack claims the product is finished: the pack records the architecture, the shipped model and the exact open work.
