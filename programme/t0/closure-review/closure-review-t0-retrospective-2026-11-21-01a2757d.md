---
document_id: "01a2757d-e8ad-729f-ba72-ac937460bf03"
version: 1
title: "Closure review — T0 (retrospective, 2026-11-21)"
project: "T0"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:04:21.810808+00:00"
---

# Closure review — T0 Model and contracts (retrospective, 2026-11-21)

## Outcome vs acceptance

The SPEC_V2 §12 T0 gate has six clauses. Each is met:

- **A job is created in the conveyor.** `job_catalogue` is the position; the organisation action family serves `job_catalogue.create|update|retire|get|list` over HTTP and MCP from one `ActionSpec`.
- **A release is published, and a binding pins its hash.** `job_releases.publish` writes an append-only `job_release` whose `release_hash` is SHA-256 over the canonical snapshot; `job_bindings.create` stores the hash and the frozen snapshot. `crates/store/tests/organisation.rs::release_hash_is_deterministic_and_publish_is_idempotent` proves the same job and pins hash identically and that unchanged content is one release.
- **A run on a retired binding refuses `409 job_binding_stale`.** The binding is resolved before the run INSERT and the refusal names both hashes: `crates/store/tests/organisation.rs::a_run_pins_its_binding_and_a_retired_or_mismatched_pin_is_refused`; the action surface is exercised in `crates/actions/tests/sop_ingestion.rs::a_bound_job_runs_the_pddl_steps`.
- **No concept has two stores.** SPEC_V2 §10.1 assigns each fact one system of record; `job_catalogue` is the position and V1's `job` remains the durable work queue, two concepts, neither renamed into the other; no manifest is imported.
- **A test-only third executor kind registers without editing the run path.** `executor_kind` is an open slug; `crates/domain/src/executor.rs::a_third_kind_registers_without_touching_the_builtins` and `crates/store/tests/organisation.rs::third_executor_kind_registers_without_editing_the_run_path` prove it.
- **The decision-ladder types exist.** `decision`, `decision_option`, `decision_policy`, `decision_policy_refinement` and `laya_inference_config` are created with FORCE RLS; T2 owns evaluation, so no evaluation path is claimed here.

The close carried one P1 `mandatory_artefacts` finding. This rework produces the seven mandatory Phase A–D artefacts — stakeholder_map, driver_goal_objective, requirements_catalog, solution_concept, business_capability_map, data_entity_catalog, technology_standards — and the Phase-G record. The finding is closed.

## Evidence

- **Manifest:** `acceptance/programme/T0.toml`, run by `scripts/verify-project.py` against the published snapshot at main@d7293f96 (2026-11-21); the close records `result: green` — project closed, baseline approved, charter approved, closure outputs `closure-review` and `evidence` published, delivery contract live and board-approved, Phase-G review citing the published standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`, closure gate decided by a distinct approver, no active waiver, PI and refinement cadence rows, WSJF inputs on the WBS deliverable, and a demo credit on every accepted deliverable.
- **Published project evidence:** document `01a1e688-678d-76fd-8ae7-6ca2712b64c2` (main@cc88052, 2026-11-16): coverage 15/15 actions, 3/3 modules and 9/9 tables, with every cited path checked for presence.
- **Code and schema:** `crates/domain/src/executor.rs`, `crates/domain/src/organisation.rs`, `crates/store/src/organisation.rs`, `migrations/0040_organisation.sql` (ten tables), `crates/actions/src/organisation.rs`, `served-spec.lock.json`.
- **Tests:** `crates/store/tests/organisation.rs` (FORCE RLS, ordered placement, deterministic release hash, the pin and stale refusal, the third kind, the seed and the AHTAPol isolation) and `crates/actions/tests/sop_ingestion.rs` (the action-surface refusal).
- **Artefacts:** the seven A–D artefacts published in this rework, plus this review, the statement of architecture work, the delivery contract, the charter and the closure.
- **Archive:** `docs/evidence/rework/T0.json` (the manifest run) and `docs/evidence/rework/tranche-0/acts.md` (the retrospective tranche-0 cadence record).

## Open items

- **Original governance record: not recoverable.** No charter, statement of architecture work, delivery contract, Phase-G review or closure review was authored before the 2026-11-14 close. The contemporaneous record is the published evidence document and the git history; the records in this set are retrospective.
- **`project-brief` output:** the expected output has no published document at this snapshot; the published evidence page links `output-01a1e008-0d4f-7170-8a5e-0e89861340fe`, which is absent from the published index. It remains an open item, not a T0 gate clause.
- **Execution behaviour:** the `Executor` trait deliberately has no step-execution method in T0; T2 adds it so no second dispatch path can grow in the meantime. The decision-ladder tables likewise have no evaluation path until T2.
- **Two `job` concepts:** V1's `job` work queue and `job_catalogue` the position are distinct by design. The next slice that touches either must not merge them.

## Decision

Record the compliance level **compliant**. Close the P1 `mandatory_artefacts` finding: the A–D set is published and approved. Re-close T0 against the green manifest `acceptance/programme/T0.toml`, with closure outputs `closure-review` and `evidence`, and a closure gate decided by an approver other than its requester. This is a retrospective record under the standing delegation and states the evidence that exists; it does not claim a contemporaneous review that was never written.
