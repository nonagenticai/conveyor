---
document_id: "01a2805e-0aab-75d7-868e-a91a892073a1"
version: 1
title: "Epic — S13 Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored"
project: "S13"
unit: "S13"
category: "epic"
published_at: "2026-12-16T19:39:51.747570+00:00"
---

# Epic — S13 Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored

## Epic

Green when the process limb passes with the gate parked and resumed and the coach child proving the run tree; the judge proves accept, reject-rerun, the two-reject BLOCK and the outage wait; the bus proves duplicate idempotency, re-delivery after `FLUSHALL` and the DLQ; the default catalogue is exactly 280; the dispositions have no `delta:` row; and with Redis stopped the Postgres-only limb still passes.

The project row `01a1d039-0d2e-7ed4-9cda-a7fce9fffa8e` is `active` at version 18 (tranche 8, phase G). Plan: docs/plans/slices/S13-n8n-engine.md

Acceptance is discharged by `acceptance/programme/S13.toml` and its executable capability check `S13-process-gate` (`scripts/check-s13-process-gate.py --self-test`): the named tests exercise the declared gate clause by clause — the process limb with the gate parked and resumed and the coach child proving the run tree; the judge's accept, reject-rerun, two-reject BLOCK and outage wait; the bus's duplicate idempotency, FLUSHALL re-delivery and DLQ; the default catalogue's 280 matrix processes; the 348-row disposition ledger with no delta row; and the Redis-absent Postgres-only limb

## Features

| Feature / clause | Acceptance | Evidence (named tests) |
|---|---|---|
| Green when the process limb passes with the gate parked and resumed and the coach child proving the run tree | proved by the named executable tests, bound by `S13-process-gate` | `crates/actions/tests/process_step.rs::a_gated_step_parks_on_an_approval_without_invoking_anything`, `crates/actions/tests/process_step.rs::an_approved_gate_records_the_step_once_without_invoking_an_action`, `crates/actions/tests/process_catalogue.rs::the_shipped_catalogue_runs_a_process_end_to_end`, `crates/store/tests/process_tree.rs::the_run_tree_store_path_enforces_its_edges`, `crates/actions/tests/call_step.rs::a_call_runs_a_child_process_once_and_judges_its_output` |
| the judge proves accept, reject-rerun, the two-reject BLOCK and the outage wait | proved by the named executable tests, bound by `S13-process-gate` | `crates/actions/tests/judge.rs::a_checker_accepts_a_non_empty_step_output`, `crates/actions/tests/agent_judge_reject.rs::an_agent_step_reruns_a_judge_reject_with_the_reason`, `crates/actions/tests/judge.rs::a_budget_does_not_delay_a_computed_steps_verdict`, `crates/actions/tests/judge.rs::a_laya_outage_parks_the_attempt_without_rejecting_it` |
| the bus proves duplicate idempotency, re-delivery after `FLUSHALL` and the DLQ | proved by the named executable tests, bound by `S13-process-gate` | `crates/actions/tests/bus_delivery.rs::two_consumers_of_one_group_carry_the_same_envelope`, `crates/actions/tests/process_step.rs::a_terminal_replay_is_a_noop`, `crates/actions/tests/bus_delivery.rs::a_flushall_replays_from_postgres_without_a_double_outcome`, `crates/actions/tests/bus_delivery.rs::five_deliveries_dead_letter_the_envelope_and_its_reason`, `crates/actions/tests/bus_delivery.rs::a_redelivered_dead_letter_is_written_once` |
| the default catalogue is exactly 280 | proved by the named executable tests, bound by `S13-process-gate` | `crates/store/tests/process_seed.rs::the_manifest_matches_the_type_files_exactly`, `crates/actions/tests/flow_migration.rs::every_process_target_resolves_to_a_seeded_key` |
| the dispositions have no `delta:` row | proved by the named executable tests, bound by `S13-process-gate` | `crates/actions/tests/flow_migration.rs::no_cell_carries_a_delta`, `crates/actions/tests/flow_migration.rs::the_ledger_holds_348_rows_of_five_cells` |
| with Redis stopped the Postgres-only limb still passes | proved by the named executable tests, bound by `S13-process-gate` | `crates/actions/tests/process_step.rs::a_step_chains_the_next_position_and_the_last_step_succeeds_the_run`, `crates/api/tests/project_start.rs::create_writes_the_start_card_and_its_root_run`, `crates/api/tests/computed_set.rs::a_failed_run_blocks_the_card_comments_once_and_starts_one_coach` |
| `S13-closure-gate` | the closure gate was decided by an approver other than its requester | `closure_gate` |

## Enablers

- Execution: `scripts/check-s13-process-gate.py` binds the manifest's clauses to the named repository tests; `scripts/ci/tests/test_audit_s13.py` checks the manifest, receipt and live read-back.

- Acceptance manifest: `acceptance/programme/S13.toml` (18 checks, 18 gate_checks).

- Live delivery contract `01a23d00-7483-723e-873b-50fe0c861326` (version 2, status `live`).

- Phase-G compliance review `01a28010-de4f-7b72-b805-cf93cbca2e43` (level `compliant`), recorded under published delegation `01a2757d-b30b-7256-990c-b6bed029befa`.

- Published record: 35 outputs for `S13` across 22 categories (acceptance-criteria, architecture-analysis, architecture-artifact, architecture-artifact-instance, architecture-design, change-control, closure-review, compliance-review, definition-of-done, definition-of-ready, delivery-contract, evidence, ...).

- Evidence: `docs/evidence/rework/S13.json` and `docs/evidence/rework/S13/`; coverage model status `built`.


## WSJF

| Input | Value |
|---|---|
| Business value | 9 |
| Time criticality | 7 |
| Risk reduction / opportunity enablement | 9 |
| Job size | 13 |
| **WSJF** | **(9 + 7 + 9) / 13 = 1.9** |

The inputs are 1 accepted WBS deliverable(s): `01a22939-075b-7bb2-8b22-730b744bc4eb` — The process executor, judge, run tree and care-bus — the process is the executor and the workflow engine stays the tool-sequence engine.


## Dependencies

- needs `S03` Domain and schema — aggregates, state machines, baseline domain migration
- needs `S04` Action registry — derive, manifest, OpenAPI, MCP, invocation, external ingest
- needs `S11` Processes, steps and SOPs — executable documentation
- needs `S15` Capability, knowledge and memory


## Links

- Plan: `docs/plans/slices/S13-n8n-engine.md`.

- Acceptance: `acceptance/programme/S13.toml`, `scripts/check-s13-process-gate.py`, `scripts/ci/tests/test_audit_s13.py`, evidence `docs/evidence/rework/S13.json`.

- Issues: #7, #136, #179, #198, #620, #626.

- Review and contract: review `01a28010-de4f-7b72-b805-cf93cbca2e43`, contract `01a23d00-7483-723e-873b-50fe0c861326`.
