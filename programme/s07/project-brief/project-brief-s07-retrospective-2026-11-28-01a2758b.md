---
document_id: "01a2758b-4fd6-72f7-9003-235c7a95d501"
version: 1
title: "Project Brief — S07 (retrospective, 2026-11-28)"
project: "S07"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:35:08.779357+00:00"
---

# Project brief — S07 Requirements and search (retrospective, 2026-11-24)

## Outcome

S07 lands RM's requirement surface on S03's `governed_asset`, `revision`, `catalogue_entry` and `trace_link`: one lifecycle for requirements, principles and decisions, one revision per mutation with a Rust compare, an advisory quality rubric scored on immutable revisions, ranked full-text plus trigram search with a 40-query eval, a per-tenant catalogue import and a governed project-request intake. The record claims the slice built, but no run of the plan §7 gate is recorded at the snapshot, and this brief records that rather than claiming a pass.

## Boundary

Out of scope: the TOC API and screens and ArchiMate/UML/renders (S08), project CRUD (S05), `bulk` and RM's `promote`/`project-copy` (dropped), and the UI (S12). `outline` and `outline_node` were built by 0007 and dropped by 0011 after S00 measured zero usage, and this project does not recreate them. S07 must not filter in Rust, must not score quality inside the mutation transaction, and must not create a second writer of `trace_link` or a second lifecycle table.

## Reuse sources

- S03: `governed_asset` with its generated `tsv` and `gin(tsv)`, `revision`, `catalogue_entry`, `trace_link`, `card_type` and `card.tsv`.
- S04: the action registry, `/api/actions` and the OpenAPI plus MCP projection.
- S02: `migrate`, `event` and `job`, for the outbox and the post-commit quality job.
- 02-DATA-ARCHITECTURE §2.4, §2.7, §3.4, §4 and §5: columns, indexes, the state machine and the JSONB policy verbatim.
- 02-source-map/30-rm §1 (RM `9ee72ab`) and 20-fr `6f7c509`: the 28 routers, asset shape, traceability and intake — not `bulk`, `pm_card_ledger` or promote/project-copy.

## Inception units

The project row records `meta.measured_status: built`, `meta.plan_status: planned`, `meta.issues: []` and `meta.viability: rework`, with `expected_outputs: [project-brief, evidence]` and `closure_outputs: []`. The only publication attached is the evidence page 01a1e687-4d95-70a0-8cf9-a624a30dcb36, published 2026-11-16T22:43:11Z. No charter, Statement of Architecture Work, delivery contract, Phase A–D artefact set or closure review exists at the snapshot; the plan's decisions §9.1–§9.8 are the design record, and this pack supplies the rest.

## Dependencies

- blocked-by: S03 — `governed_asset`, `revision`, `catalogue_entry`, `trace_link`, the fixed catalogue kind vocabulary and `card.tsv`.
- blocked-by: S04 — the ActionSpec derive, the registry and the OpenAPI/MCP projection every one of the 32 actions ships through.
- blocked-by: S02 — `migrate` (the binary that re-applies runtime grants), `event` and `job`.
- blocks: S08 — requirement-to-`model_element` trace links and the outline drop decision; S12's requirements editor, revision diff and ranked search.

## Acceptance

The gate is SPEC §8 S7: the relevance eval set beats the agreed baseline. Plan §7 requires the six corrected test targets (`search_index`, `s07_assets`, `s07_requests`, `s07_store`, `s07_seed`, `s07_governance` — the 2026-11-09 correction replaced five targets that did not exist), the ignored `search_eval` run, and an EXPLAIN grep that names the GIN index rather than any index. §5.6 fixes recall@5 ≥ 0.75, MRR ≥ 0.60 and B ≥ C, with pgvector (D) shipped only on the stated trigger. The snapshot carries no run; the record-level instrument is `acceptance/programme/S07.toml`, 15 P0 checks and two P1.

## Capabilities

The capabilities the slice declares: requirement lifecycle; principle conflict detection and dismissal; ADR governance; catalogue import; quality scoring; ranked search; traceability; project intake and promotion; revision comparison. Each is realised by named actions or jobs in the plan §5 and declared through the registry, so a consumer reaches it by action name rather than by a route or a table.

## Plan

Sequence: `0007_requirements.sql` with the §5.1 tables, FKs, indexes, FORCE RLS, `pg_trgm` and the trigram indexes; `migrate` twice; domain governance, compare and quality; store writes with their revisions; the 32 actions; the compare snapshot test; the catalogue export and idempotent seed; the rubric and post-commit job; search; the eval harness and baselines A, B and C; the bounded weight grid search; the D decision; `project_requests`. The plan §7 command block and the 28-module coverage table (7 here, 2 dropped, 19 elsewhere) close the plan.
