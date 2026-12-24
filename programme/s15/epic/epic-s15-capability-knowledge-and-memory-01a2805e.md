---
document_id: "01a2805e-6655-77ed-8e08-1a831e7bb4d6"
version: 1
title: "Epic — S15 Capability, knowledge and memory"
project: "S15"
unit: "S15"
category: "epic"
published_at: "2026-12-16T19:40:16.109912+00:00"
---

# Epic — S15 Capability, knowledge and memory

## Epic

At the end, a card's run resolves its capability and executor, the capability's readiness is reported before the run starts, a cited passage is retrieved from a pinned `strata` pack, work-package memory is written, consolidated into `strata_rag`, and recalled by `source_id`.

The project row `01a1d039-0d2f-7ca0-9d3d-534ca7d673fb` is `active` at version 16 (tranche 7, phase G). Plan: docs/plans/slices/S15-capability-knowledge-memory.md

Acceptance is discharged by `acceptance/programme/S15.toml` and its executable capability check `S15-capability-gate` (`scripts/check-s15-capability-gate.py --self-test`): the named executable tests exercise the declared gate clause by clause: a card's run resolves its capability and executor; readiness is reported before the run starts; a cited passage is retrieved from a pinned `strata` pack; work-package memory is written, consolidated into `strata_rag`, and recalled by `source_id`.

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| At the end, a card's run resolves its capability and executor | proved by the named executable tests, bound by `S15-capability-gate` | `crates/actions/tests/run_capability.rs::a_generic_run_resolves_its_capability_or_refuses`, `crates/actions/tests/run_capability.rs::a_ready_capability_records_the_run_binding`, `crates/actions/tests/agent_run_resolved.rs::the_run_declares_its_executor_and_the_step_resolves_the_config`, `crates/actions/tests/process_agent_resolved.rs::a_process_step_resolves_its_executor_and_compiles_the_prompt_from_the_run` |
| the capability's readiness is reported before the run starts | proved by the named executable tests, bound by `S15-capability-gate` | `crates/api/tests/capability_readiness.rs::a_blocked_capability_refuses_the_same_projection_before_any_run_row`, `crates/api/tests/capability_readiness.rs::a_ready_capability_starts`, `crates/actions/tests/capability.rs::readiness_reports_each_blocking_fact`, `crates/actions/tests/run_capability.rs::no_active_agent_refuses_before_any_run_row` |
| a cited passage is retrieved from a pinned `strata` pack | proved by the named executable tests, bound by `S15-capability-gate` | `crates/actions/tests/knowledge_binding.rs::a_pack_bound_capability_returns_a_hit_carrying_pack_and_layer`, `crates/actions/tests/prompt_knowledge.rs::the_compile_carries_the_pack_content_the_memory_rows_and_the_card` |
| work-package memory is written | proved by the named executable tests, bound by `S15-capability-gate` | `crates/actions/tests/process_step.rs::memory_remember_step_writes_row_and_event`, `crates/store/tests/memory.rs::a_memory_round_trips_its_structured_metadata`, `crates/store/tests/run_memory.rs::only_root_card_runs_record_memory` |
| consolidated into `strata_rag` | proved by the named executable tests, bound by `S15-capability-gate` | `apps/server/tests/memory_consolidate.rs::a_digest_is_ingested_once_and_an_old_run_is_pruned`, `crates/store/tests/memory.rs::a_digest_covers_the_unconsolidated_rows_once` |
| and recalled by `source_id`. | proved by the named executable tests, bound by `S15-capability-gate` | `crates/actions/tests/process_step.rs::memory_remember_is_visible_to_recall`, `apps/server/tests/memory_consolidate.rs::a_digest_is_ingested_once_and_an_old_run_is_pruned` |

## Enablers

- Execution: `scripts/check-s15-capability-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s15.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S15.toml` (16 checks, 16 gate_checks).

- Live delivery contract `01a23d01-a682-7bd4-885f-b497e50ffb15` (version 2, status `live`).

- Phase-G compliance review `01a28011-738c-7acf-a5e1-29e4c3342c8f` (level `consistent`), recorded under published delegation `01a2757e-5905-778d-bf46-25155d50a106`.

- Published record: 34 outputs for `S15` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S15.json` and `docs/evidence/rework/S15/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 10 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 7 |
| Job size | 13 |
| **WSJF** | **(10 + 8 + 7) / 13 = 1.9** |

The inputs are 1 accepted WBS deliverable(s): `01a22912-5d78-79aa-8d9a-c5b2534a8544` — A resolved capability — one aggregate with an executor spec and a versioned knowledge binding, readiness checked before the run, with grounded retrieval and memory that consolidates and recalls by source_id.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S06` Control plane — claims, runs, approvals, andon, comms and notifications
- needs `S11` Processes, steps and SOPs — executable documentation


## Links

- Plan: `docs/plans/slices/S15-capability-knowledge-memory.md`.

- Acceptance: `acceptance/programme/S15.toml`, `scripts/check-s15-capability-gate.py`, `scripts/ci/tests/test_audit_s15.py`, evidence `docs/evidence/rework/S15.json`.

- Issues: #9.

- Review and contract: review `01a28011-738c-7acf-a5e1-29e4c3342c8f`, contract `01a23d01-a682-7bd4-885f-b497e50ffb15`.
