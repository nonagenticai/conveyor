---
document_id: "01a2805d-a3df-73bc-83a0-e92646ae4f3e"
version: 1
title: "Epic — S08 Governance, modelling, render and export"
project: "S08"
unit: "S08"
category: "epic"
published_at: "2026-12-16T19:39:26.615069+00:00"
---

# Epic — S08 Governance, modelling, render and export

## Epic

S08's gate is golden SVG/PNG/PDF/XMI fixtures, and Part A's round-trip is the governance floor.

The project row `01a1d039-0d2c-7bad-8e6c-b5c5d1fd40e2` is `active` at version 14 (tranche 5, phase G). Plan: docs/plans/slices/S08-governance-modelling.md

Acceptance is discharged by `acceptance/programme/S08.toml` and its executable capability check `S08-render-export-gate` (`scripts/check-s08-render-export-gate.py --self-test`): the named tests exercise the declared gate clause by clause: golden SVG/PNG/PDF/XMI fixtures, and Part A's round-trip is the governance floor

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| S08's gate is golden SVG/PNG/PDF/XMI fixtures, | proved by the named executable tests, bound by `S08-render-export-gate` | `crates/render/tests/golden.rs::every_fixture_matches_its_golden_bytes`, `crates/render/tests/golden.rs::rendering_twice_produces_the_same_bytes`, `crates/render/tests/golden.rs::each_format_is_actually_that_format`, `crates/render/tests/golden.rs::the_insertion_order_of_the_graph_does_not_move_a_byte`, `crates/render/tests/xmi_roundtrip.rs::export_is_deterministic`, `crates/render/tests/xmi_roundtrip.rs::the_dialect_follows_the_model_language`, `crates/render/tests/xmi_roundtrip.rs::archimate_round_trip_is_canonically_equal`, `crates/render/tests/xmi_roundtrip.rs::uml_round_trip_is_canonically_equal`, `crates/render/tests/xmi_roundtrip.rs::a_re_export_after_the_store_is_canonically_equal`, `crates/render/tests/xmi_roundtrip.rs::the_archi_5_12_round_trip_preserves_the_s08_models`, `crates/api/tests/model_render.rs::the_byte_route_returns_exactly_the_bytes_the_action_returns`, `crates/api/tests/model_render.rs::the_xmi_route_returns_the_document_the_action_returned` |
| and Part A's round-trip is the governance floor. | proved by the named executable tests, bound by `S08-render-export-gate` | `crates/api/tests/portfolio_roundtrip.rs::every_family_round_trips_and_announces_one_event_per_mutation`, `crates/api/tests/portfolio_roundtrip.rs::s08_owns_no_principles_or_decisions_action`, `crates/store/tests/s08_portfolio.rs::every_family_round_trips_and_the_update_bumps_the_version`, `crates/store/tests/s08_portfolio.rs::a_second_tenant_reads_no_portfolio_rows`, `crates/store/tests/s08_models.rs::the_seven_model_tables_force_rls_with_one_policy_each`, `crates/store/tests/s08_models.rs::publish_freezes_one_revision_and_supersedes_the_previous`, `crates/store/tests/s08_models.rs::deleting_a_model_removes_its_whole_graph_and_revisions`, `crates/api/tests/model_profile.rs::a_model_round_trips_publishes_and_compares`, `crates/api/tests/model_profile.rs::an_out_of_profile_element_kind_is_refused_at_the_door` |
| `S08-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s08-render-export-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s08.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S08.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfc-dbe8-715f-a5a4-5542b4190f49` (version 2, status `live`).

- Phase-G compliance review `01a27fff-96f0-75f1-bc50-cb6de547745e` (level `compliant`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `S08` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S08.json` and `docs/evidence/rework/S08/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 6 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 8 |
| Job size | 7 |
| **WSJF** | **(6 + 8 + 8) / 7 = 3.1** |

The inputs are 1 accepted WBS deliverable(s): `01a22836-d22e-7ffb-b162-d0271366e5d9` — S08 governance, modelling, render and export — the retrospective close.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S07` Requirements, catalogues, revisions, quality scoring, search


## Links

- Plan: `docs/plans/slices/S08-governance-modelling.md`.

- Acceptance: `acceptance/programme/S08.toml`, `scripts/check-s08-render-export-gate.py`, `scripts/ci/tests/test_audit_s08.py`, evidence `docs/evidence/rework/S08.json`.

- Review and contract: review `01a27fff-96f0-75f1-bc50-cb6de547745e`, contract `01a23cfc-dbe8-715f-a5a4-5542b4190f49`.
