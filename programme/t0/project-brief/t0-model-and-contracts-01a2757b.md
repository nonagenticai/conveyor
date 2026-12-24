---
document_id: "01a2757b-eb29-73f3-9bf4-0318d85915ac"
version: 1
title: "T0 — Model and contracts"
project: "T0"
unit: "T0"
category: "project-brief"
published_at: "2026-12-14T17:02:12.412371+00:00"
---

# T0 — Model and contracts

- **Status:** published
- **Version:** 1.1
- **Author / date:** conveyor programme session / 2026-12-11 (retrospective, under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the 2026-11-14 close carried no contemporaneous brief)
- **Reviewer / review date:** the T0 closure review `01a1ff47-7d5c-7431-9a56-63b73c739d92` (retrospective, 2026-11-21)
- **Related project:** T0 — Model and contracts · issue #34 · live document `01a1e008-0d4f-7170-8a5e-0e89861340fe`
- **Rationale:** state the inception basis for T0: the organisation spine and the internal Executor contract, their boundary, the reused surfaces, and how the delivery is accepted.
- **Published document:** `01a1e008-0d4f-7170-8a5e-0e89861340fe` — published 2026-12-11
- **Contract:** the live board-approved delivery contract (T0 closure review)
- **ADM phase / plateau:** A / PSA for the artefact (project row: G / capability)
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan, risks, links.
- **Derivation:** `docs/SPEC_V2.md` §12 (the T0 row), §4.4 (the executor seam, D61) and §10.1 (the ownership matrix); P0 §4; `docs/architecture/t0/manifest.json`.
- **Links:** issue #34 (closed); #2150 (this settlement); #2088 (the carrier ledger); `docs/architecture/t0/manifest.json`; `acceptance/programme/T0.toml`; the T0 closure review `01a1ff47-7d5c-7431-9a56-63b73c739d92`; the evidence page `01a1e688-678d-76fd-8ae7-6ca2712b64c2`.

## Outcome

The V2 model is adopted: the ownership matrix, the organisation vocabulary, the decision-ladder types and the internal Executor contract are in the conveyor, with a job, an immutable release and a pinned binding proven.

## Boundary

In scope: the V2 slice as defined in `docs/SPEC_V2.md` §12 — the ownership matrix; `industry`, `department`, `job_catalogue`, `job_release` and `job_binding`; the decision-ladder types; the internal Executor contract with two live kinds and an open `executor_kind`.

Out of scope: V1's built slices (they are not re-opened); T1's plan spine, T2's decision evaluation path and T3's PM job execution; the product surfaces outside this slice's aggregates. V1's `job` work queue and `job_catalogue` the position are two concepts and are never merged.

## Reuse sources

- `migrations/0040_organisation.sql` — the ten organisation tables, their RLS and the immutability rules.
- `crates/domain/src/executor.rs` — the internal Executor trait; the two live kinds; the open `executor_kind` slug.
- `crates/domain/src/organisation.rs` — the industry, department, job catalogue and release types.
- `crates/store/src/organisation.rs` — the release hash, the binding pin and the transactional writers.
- `crates/actions/src/organisation.rs` — the organisation action family over HTTP and MCP from one `ActionSpec`.
- `seed/organisation.json` — the industry, departments and jobs image input; a publish never rewrites it.
- `docs/architecture/t0/manifest.json` — the T0 A–D artefact pack and its sources.
- `docs/plans/04-TOOL-ESTATE-INVENTORY.md` — the estate capabilities this slice does not re-build.
- Upstream: PostgreSQL 19 and sqlx; every rule stays a constraint or an action in `crates/`.

## Inception units

1. `analysis` — current state and reuse: what already exists, the contract and licence constraints, the build-vs-reuse decision, and the risks. The contemporaneous record is the published evidence document `01a1e688-678d-76fd-8ae7-6ca2712b64c2` (main@cc88052, 2026-11-16).
2. `architecture` — the project's design: aggregates, tables, actions, modules, integrations, the decision record, and acceptance. The A–D artefact pack is `docs/architecture/t0/manifest.json`; its approved rows include the solution_concept `01a22787-c252-7681-966c-18908d60abc9`, the business_capability_map `01a22787-e938-78b0-8aa6-f653d50a5200` and the stakeholder_map `01a22787-520e-76e7-b960-37b2fac96fcf`.

Both are documents on this project with `meta.category` set to `analysis` / `architecture`; both published is the inception standard.

## Dependencies

Blocked-by: P0 (the programme definition set that authorised the buildout) — closed.

Blocks: T1, T2 and T3 per `docs/SPEC_V2.md` §12; T18 and T20 start after T0/T1/T2.

Related: T2 owns the decision-ladder evaluation path (T0 ships only the types); T4 reads the run path the Executor contract defines.

## Acceptance

The `docs/SPEC_V2.md` §12 T0 gate: a job is created in the conveyor, a release is published, a binding pins its hash, and a run on a retired binding refuses `409 job_binding_stale`; no concept has two stores; a test-only third executor kind registers without editing the run path.

```gherkin
@verify=T0GATE.1
Scenario: a release is published and its hash is pinned by a binding
  Given a job in the job catalogue
  When a release is published and a binding pins its hash
  Then the same content yields one release with an identical hash

@verify=T0GATE.2
Scenario: a run on a retired binding is refused
  Given a binding whose release is retired
  When a run is created on that binding
  Then it refuses 409 job_binding_stale naming both hashes

@verify=T0GATE.3
Scenario: a test-only third executor kind registers without editing the run path
  Given the two live executor kinds
  When a test-only third executor_kind is registered
  Then it runs without touching the built-in kinds or the run path
```

Verify:

- `crates/store/tests/organisation.rs::release_hash_is_deterministic_and_publish_is_idempotent`
- `crates/store/tests/organisation.rs::a_run_pins_its_binding_and_a_retired_or_mismatched_pin_is_refused`
- `crates/actions/tests/sop_ingestion.rs::a_bound_job_runs_the_pddl_steps`
- `crates/domain/src/executor.rs::a_third_kind_registers_without_touching_the_builtins`
- `crates/store/tests/organisation.rs::third_executor_kind_registers_without_editing_the_run_path`

The gate manifest is `acceptance/programme/T0.toml`.

## Capabilities

`project_management`, `architecture`. The programme office's PM owns the gate; the architecture capability owns the model; delivery's Backend/Platform engineer and Tech lead build it (`seed/organisation.json`).

## Plan

`docs/SPEC_V2.md` §12 — the T0 row. The gate manifest is `acceptance/programme/T0.toml`; the close record is the T0 closure review `01a1ff47-7d5c-7431-9a56-63b73c739d92`. The A–D artefact pack is published in the T0 rework; its sources and approved rows are named in `docs/architecture/t0/manifest.json`.

## Risks

- A second dispatch path grows before T2 adds step execution: the Executor trait deliberately has no step-execution method; first check `crates/domain/src/executor.rs`.
- Two job stores merge: V1's `job` work queue and `job_catalogue` are distinct by design; first check `docs/SPEC_V2.md` §10.1 and the T0 closure review's open item.
- Retrospective authorship reads as contemporaneous: this header states the standing delegation and the review date; first check this header.

## Links

- Issue #34 (closed), #2150 (this settlement), #2088 (the carrier ledger).
- `docs/architecture/t0/manifest.json`; `acceptance/programme/T0.toml`; `docs/SPEC_V2.md` §12.
- T0 closure review `01a1ff47-7d5c-7431-9a56-63b73c739d92`; evidence page `01a1e688-678d-76fd-8ae7-6ca2712b64c2`.
- Live document `01a1e008-0d4f-7170-8a5e-0e89861340fe`.
