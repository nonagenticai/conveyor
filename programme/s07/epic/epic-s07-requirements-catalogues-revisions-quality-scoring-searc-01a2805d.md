---
document_id: "01a2805d-a156-7537-a50b-f697406c75e0"
version: 1
title: "Epic — S07 Requirements, catalogues, revisions, quality scoring, search"
project: "S07"
unit: "S07"
category: "epic"
published_at: "2026-12-16T19:39:25.448097+00:00"
---

# Epic — S07 Requirements, catalogues, revisions, quality scoring, search

## Epic

the relevance eval set beats the agreed baseline — 3 revisions with a dense sequence, an idempotent seed, both GIN indexes used, relevance targets met, traceability in both directions with 0 cross-tenant rows, quality read-only, and no orphan

The project row `01a1d039-0d2c-7322-b2f9-4dd041153894` is `active` at version 14 (tranche 4, phase G). Plan: docs/plans/slices/S07-requirements-search.md

Acceptance is discharged by `acceptance/programme/S07.toml` and its executable capability check `S07-requirements-gate` (`scripts/check-s07-requirements-gate.py --self-test`): the named tests, actions and structural checks discharge the declared gate clause by clause: the relevance eval set beats the agreed baseline — 3 revisions with a dense sequence, an idempotent seed, both GIN indexes used, relevance targets met, traceability in both directions with 0 cross-tenant rows, quality read-only, and no orphan

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| the relevance eval set beats the agreed baseline | proved by the named executable tests, bound by `S07-requirements-gate` | ('test', 'crates/api/tests/search_eval.rs', 'full_text_beats_the_ilike_floor') |
| 3 revisions with a dense sequence | proved by the named executable tests, bound by `S07-requirements-gate` | ('test', 'crates/store/tests/s07_governance.rs', 'create_update_transition_write_exactly_three_revisions'), ('test', 'crates/api/tests/s07_assets.rs', 'update_requires_the_current_version_and_writes_exactly_one_revision'), ('test', 'crates/api/tests/s07_assets.rs', 'create_update_transition_then_compare_reports_the_status_change') |
| an idempotent seed | proved by the named executable tests, bound by `S07-requirements-gate` | ('test', 'crates/store/tests/s07_seed.rs', 'the_catalogue_seed_imports_every_exported_row_and_is_idempotent'), ('test', 'crates/api/tests/s07_requests.rs', 'a_dry_run_import_writes_nothing_and_a_real_one_imports_once'), ('test', 'crates/store/tests/s07_seed.rs', 'the_dev_seed_leaves_dev_b_empty_and_is_idempotent') |
| both GIN indexes used | proved by the named executable tests, bound by `S07-requirements-gate` | ('test', 'crates/api/tests/search_index.rs', 'the_search_indexes_exist'), ('test', 'crates/api/tests/search_index.rs', 'a_stemmed_query_uses_the_full_text_gin'), ('test', 'crates/api/tests/search_index.rs', 'a_typo_query_uses_the_trigram_gin'), ('test', 'crates/api/tests/search_index.rs', 'the_planner_picks_an_index_without_help_at_scale') |
| relevance targets met | proved by the named executable tests, bound by `S07-requirements-gate` | ('test', 'crates/api/tests/search_eval.rs', 'full_text_beats_the_ilike_floor'), ('test', 'crates/api/tests/search_eval.rs', 'the_eval_data_is_structurally_sound') |
| traceability in both directions with 0 cross-tenant rows | proved by the named executable tests, bound by `S07-requirements-gate` | ('test', 'crates/api/tests/s07_requests.rs', 'a_trace_link_is_visible_from_both_ends_and_never_across_tenants'), ('test', 'crates/store/tests/s07_store.rs', 'trace_links_read_both_directions_and_resolve_both_ends_in_tenant'), ('test', 'crates/store/tests/s07_store.rs', 'the_trace_view_walks_requirement_to_run_step_artefact_and_evidence') |
| quality read-only | proved by the named executable tests, bound by `S07-requirements-gate` | ('action', 'crates/actions/src/governance/quality.rs', 'quality_score'), ('test', 'crates/store/tests/s07_store.rs', 'quality_evaluations_append_and_similarity_is_read_in_tenant'), ('check', 'quality-read-only', '') |
| no orphan | proved by the named executable tests, bound by `S07-requirements-gate` | ('check', 'rm-coverage', ''), ('test', 'crates/api/tests/s07_requests.rs', 'an_orphan_card_in_a_governed_project_is_refused_and_writes_nothing') |
| `S07-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s07-requirements-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s07.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S07.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfc-4465-7877-b5aa-12a0d50b8ae7` (version 2, status `live`).

- Phase-G compliance review `01a27fff-4d40-7756-82d2-f5f68e5dfedd` (level `consistent`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 34 outputs for `S07` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S07.json` and `docs/evidence/rework/S07/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 10 |
| Job size | 8 |
| **WSJF** | **(10 + 8 + 10) / 8 = 3.5** |

The inputs are 1 accepted WBS deliverable(s): `01a223ec-df3b-7697-aed0-ee0dd963747f` — The requirements and search slice — one governed_asset lifecycle, one revision per mutation, the advisory quality rubric, FTS plus trigram search and its eval set, the catalogue seed and the project-request intake.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest


## Links

- Plan: `docs/plans/slices/S07-requirements-search.md`.

- Acceptance: `acceptance/programme/S07.toml`, `scripts/check-s07-requirements-gate.py`, `scripts/ci/tests/test_audit_s07.py`, evidence `docs/evidence/rework/S07.json`.

- Review and contract: review `01a27fff-4d40-7756-82d2-f5f68e5dfedd`, contract `01a23cfc-4465-7877-b5aa-12a0d50b8ae7`.
