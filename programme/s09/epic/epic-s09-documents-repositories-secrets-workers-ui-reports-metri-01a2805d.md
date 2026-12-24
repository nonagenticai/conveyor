---
document_id: "01a2805d-a508-7423-8694-6e8ac027d2ca"
version: 1
title: "Epic — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display"
project: "S09"
unit: "S09"
category: "epic"
published_at: "2026-12-16T19:39:26.615345+00:00"
---

# Epic — S09 Documents, repositories, secrets, workers UI, reports/metrics, billing display

## Epic

the feature-list items are green — a 1 MiB round-trip whose sha256 equals `content_hash` with the object key gone after delete, a 10 MiB upload refused `413`, secrets never returning plaintext, the workers page rendering live rows, every report number equal to its SQL count, `timeout_ms` on every external, and billing with no write action and no metering event

The project row `01a1d039-0d2d-71f1-a403-c9abe52c1888` is `active` at version 18 (tranche 4, phase G). Plan: docs/plans/slices/S09-documents-integrations.md

Acceptance is discharged by `acceptance/programme/S09.toml` and its executable capability check `S09-feature-gate` (`scripts/check-s09-feature-gate.py --self-test`): the feature-list items are green — a 1 MiB round-trip whose sha256 equals `content_hash` with the object key gone after delete, a 10 MiB upload refused `413`, secrets never returning plaintext, the workers page rendering live rows, every report number equal to its SQL count, `timeout_ms` on every external, and billing with no write action and no metering event

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| a 1 MiB round-trip whose sha256 equals `content_hash` with the object key gone after delete | proved by the named executable tests, bound by `S09-feature-gate` | `crates/api/tests/documents_roundtrip.rs::a_document_round_trips_through_the_action_and_the_route`, `apps/server/tests/documents_purge.rs::the_purge_removes_the_object_and_clears_the_key` |
| a 10 MiB upload refused `413` | proved by the named executable tests, bound by `S09-feature-gate` | `crates/api/tests/documents_limits.rs::the_ten_mebibyte_cap_is_a_refusal_at_the_byte` |
| secrets never returning plaintext | proved by the named executable tests, bound by `S09-feature-gate` | `crates/api/tests/secrets_never_revealed.rs::a_secret_is_written_read_rotated_and_never_returned` |
| the workers page rendering live rows | proved by the named executable tests, bound by `S09-feature-gate` | `crates/actions/tests/tool_destinations.rs::workers_list_is_the_queue_and_the_host_registry`, `apps/web/e2e/admin.spec.ts::the Workers tab lists a live lease and the answering build`, `apps/web/e2e/admin.spec.ts::the registry, its schema, the audit trail, the licence and the honest externals` |
| every report number equal to its SQL count | proved by the named executable tests, bound by `S09-feature-gate` | `crates/api/tests/reports_match_sql.rs::every_number_equals_its_sql_count` |
| `timeout_ms` on every external | proved by the named executable tests, bound by `S09-feature-gate` | `crates/api/tests/externals_declared.rs::the_displays_are_read_only_and_carry_a_timeout`, `crates/api/tests/externals_declared.rs::no_handler_calls_a_service_directly`, `crates/actions/tests/external_actions.rs::the_external_fixtures_behave_exactly_as_the_plan_states`, `crates/actions/tests/registry.rs::the_registry_is_exactly_the_declared_set` |
| billing with no write action and no metering event | proved by the named executable tests, bound by `S09-feature-gate` | `crates/api/tests/externals_declared.rs::the_displays_are_read_only_and_carry_a_timeout`, `crates/actions/tests/tool_destinations.rs::billing_summary_is_the_ledger_figure`, `crates/actions/tests/registry.rs::the_registry_is_exactly_the_declared_set` |
| `S09-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s09-feature-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s09.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S09.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23cfd-7779-7126-984f-67a959c17105` (version 2, status `live`).

- Phase-G compliance review `01a27fff-ea40-78f6-86a6-f4c34d7ef6d8` (level `consistent`), recorded under published delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`.

- Published record: 34 outputs for `S09` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S09.json` and `docs/evidence/rework/S09/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 10 |
| Job size | 5 |
| **WSJF** | **(10 + 8 + 10) / 5 = 5.6** |

The inputs are 1 accepted WBS deliverable(s): `01a223f2-df56-7fb3-aea2-c12e7bb68835` — The S09 boundary — documents, repositories, secrets, declared externals and read-only displays.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest


## Links

- Plan: `docs/plans/slices/S09-documents-integrations.md`.

- Acceptance: `acceptance/programme/S09.toml`, `scripts/check-s09-feature-gate.py`, `scripts/ci/tests/test_audit_s09.py`, evidence `docs/evidence/rework/S09.json`.

- Issues: #156, #168, #183, #195, #231, #245, #571, #577, #579.

- Review and contract: review `01a27fff-ea40-78f6-86a6-f4c34d7ef6d8`, contract `01a23cfd-7779-7126-984f-67a959c17105`.
