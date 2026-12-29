---
document: ARCH-MODEL/architecture-analysis
version: 1
status: draft
project: ARCH-MODEL
category: architecture-analysis
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Architecture analysis

## Problem

The Motivation/Strategy layers of the architecture are not one graph: elements exist only as
untyped entries or generic elements, and nothing binds them to benefits, campaigns and strategy
sets (project `meta.problem_statement`, read 2026-12-28). The capability C-18 states the target:
"Authors, validates and publishes the Motivation and Strategy layers in one profile-legal
`models.*` graph, and traces each element to the operational record it governs"
(`docs/plans/architecture/capability-model.md` §2 C-18).

Two requirements carry the analysis:

| Requirement | Name | Type | Capabilities | Objectives | Source |
|---|---|---|---|---|---|
| RQ-04 | Requirements Catalog types and trace links | constraint | C-18, C-19 | GO-01, GO-09 | `docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` §4.3 |
| RQ-12 | Strategy claim evidence and person approval (M8) | constraint | C-18 | GO-01, GO-09 | same |

Both rows are read from `docs/plans/architecture/a2-trace-matrix.json` (`requirements`), with
`source_status: BUILT`.

## What the analysis finds in the tree

- The canonical unit set is recorded in `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`:
  C-U2 (trace bridge, `trace_link` END_TYPES 10→18), C-U3 (model-backed ADM artefacts + staleness
  gate + Board `subject_kind='model'`), C-U9 (publish the programme model core), C-U4 (join
  anchors, migration `0281_strategy_architecture_join.sql`), C-U5 (`benefits.trace`),
  C-U7 (`strategy-architect` skill, viewpoints, allowlist), C-U8 (console tab), C-U6 (model
  bindings, committed mirror, binding-completeness check). Critical path: C-U2 → C-U9 → C-U4 →
  C-U5 → C-U7 → C-U6.
- The programme model mirror exists at `docs/architecture/programme/manifest.json`
  (`programme-model-mirror/v1`, `project_key: PROGRAMME`, `status: published`,
  `content_hash: 2bceed08d38296c53c455c6c8a67d997298763c6a242e79996098fc2e73f4308`,
  `published_revision_id: null`), with counts 21 active capabilities (`c-11` deferred), 3 value
  streams, 14 stages, 7 courses of action, 33 principles.
- Offline proof harnesses exist for each unit family: `arch_programme_model_core.sh` (CU9.x),
  `arch_programme_model_bindings.sh` (CU6.x), `arch_strategy_join.sh` (CU4.x),
  `arch_benefits_trace.sh` (CU5.x), `arch_strategy_architect.sh` (CU7.x), `arch_trace_ends.sh`
  (CU2.x). Each reads committed files only — no network, clock, database or cargo compile.
- Migrations named by the harnesses: `0233` adds the nullable `trace_link.meta` jsonb column with
  default `'{}'`; `0281_strategy_architecture_join.sql` adds tenant-composite unique keys, the
  nullable `model` / `strategy_set` / `campaign` anchors, the composite `model_project_fk`, the
  at-most-one CHECKs and the partial indexes.

## Live record (closed 2026-12-29)

- `architecture.artifacts_list` carries the 4 profile artefacts approved in the closure chain
  (`driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map`).
- `architecture.contracts_list` holds the approved delivery contract
  `01a2bdce-d5a1-78f8-9833-0d2bd545c344` (board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`)
  and the draft `statement_of_architecture_work` `01a2b65a-a979-74f9-9901-3c96b2186b61`.
- `architecture.reviews_list` holds `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent);
  `baselines.list` holds the approved scope baseline `01a2bbb5-e770-776e-acc0-33ba7eff8c23`;
  `architecture.waivers_list` → `items: []`. The project closed on 2026-12-29 (version 6,
  `measured_status: built`). The re-probed receipt remains red on the programme-wide
  standards-audit packages (product, artefact-standard 8, rework 10, gate, closed-on-red).

## Constraints

- The graph is profile-legal under `conveyor-archimate-3.2-v1`
  (`crates/domain/src/profile/archimate.rs`, named by `arch_programme_model_core.sh`).
- The 21 active capability elements are `c-01`…`c-10`, `c-12`…`c-22` (`c-11` absent), grounded in
  `crates/actions/tests/capability_catalogue.rs` and `docs/plans/architecture/capability-model.md`.
- The mirror is content-hash bound; `scripts/check-programme-model-mirror.py --published-hash`
  fails named on a mismatch (harness CU6.2).
- Tenant isolation: the model anchor surface allows at most one of project, programme or
  portfolio (`docs/architecture/programme/model-anchor-surface.md`, CU6.10–CU6.12).

## Conclusion

The design target is one validated, published, hash-bound Motivation/Strategy model core, traced
to the operational records it governs and read through `benefits.trace`. The analysis is recorded;
the live record is not yet advanced — see `closure-review.md` for the honest gate state.

## Links

- Design: `docs/plans/ARCH-MODEL/architecture-design.md`
- Trace matrix: `docs/plans/architecture/a2-trace-matrix.json`
- Units: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`
- Model mirror: `docs/architecture/programme/manifest.json`
