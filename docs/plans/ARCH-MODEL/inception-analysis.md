---
document: ARCH-MODEL/inception-analysis
version: 1
status: draft
project: ARCH-MODEL
category: inception-analysis
phase: A
plateau: PSA
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Inception analysis

## Business outcome

The programme Motivation/Strategy model becomes one profile-legal `models.*` graph that is
validated, published with a content hash, bound to the operational records it governs, and
readable through `benefits.trace`. The project delivers capability C-18 Strategy and motivation
modelling at ADM phase `a` / plateau `psa`, under requirements RQ-04 (Requirements Catalog types
and trace links) and RQ-12 (Strategy claim evidence and person approval (M8)) — both read from
`docs/plans/architecture/a2-trace-matrix.json` (`requirements.RQ-04`, `requirements.RQ-12`).

## Current state (measured 2026-12-29, live record)

| Part | State | Source |
|---|---|---|
| Project row | `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, closed, version 6, tranche 0, `measured_status: built`, ADM phase `a` | `projects.get` |
| Plan pointer | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`, `plan_status: active` | `projects.get` `meta.plan` |
| A3 re-baseline | disposition `re-baselined`, tranche 17 → 0, capability C-18, requirements RQ-04, RQ-12 | `docs/plans/architecture/a3-remediation-plan.json` (`projects[ARCH-MODEL]`, measured 2026-12-27) |
| Architecture contract | delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344`, approved by board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`; draft SoAW `01a2b65a-a979-74f9-9901-3c96b2186b61` remains a draft row | `architecture.contracts_list` |
| Architecture artefacts | 4 profile artefacts approved in the closure chain | `architecture.artifacts_list` |
| Reviews | 1 (`01a2bdcf-0dff-7726-a3ec-945f831d1cb5`, consistent) | `architecture.reviews_list` |
| Baselines | scope `01a2bbb5-e770-776e-acc0-33ba7eff8c23`, schedule `01a2bbb5-fc48-796c-8353-45a651b88e70`, cost `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e` — approved, snapshot frozen; closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` | `baselines.list`, `pm.get` |
| WBS | 19 nodes: 9 phases, 3 milestones (M1–M3), 7 work packages — 7 work packages accepted | `wbs.list` |
| Waivers | 0 rows | `architecture.waivers_list` → `items: []` |
| Documents | 4 mandatory documents published 2026-12-29 (project-brief, project-wbs, project-registers, closure-review) | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-MODEL/` |

## What already exists (reuse sources, read from the tree)

| Source | Fact |
|---|---|
| `docs/architecture/programme/manifest.json` | programme model mirror (`programme-model-mirror/v1`, `project_key: PROGRAMME`, `status: published`, `content_hash: 2bceed08…f4308`, counts: 21 active capabilities, `c-11` deferred, 3 value streams, 14 stages, 7 courses of action, 33 principles; `published_revision_id: null`) |
| `docs/plans/architecture/capability-model.md` §2 | C-18 row; L1 domain `strategy_architecture` (C-18, C-02, C-19, C-20) |
| `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` | canonical units C-U2, C-U3, C-U9, C-U4, C-U5, C-U7, C-U8, C-U6; critical path C-U2 → C-U9 → C-U4 → C-U5 → C-U7 → C-U6 |
| `scripts/ci/tests/arch_programme_model_core.sh` | CU9.1–CU9.3 offline harness for the model core |
| `scripts/ci/tests/arch_programme_model_bindings.sh` | CU6.1–CU6.12 offline harness for bindings and the committed mirror |
| `scripts/ci/tests/arch_strategy_join.sh` | CU4.1–CU4.8 offline harness for the join anchors (migration `0281_strategy_architecture_join.sql`) |
| `scripts/ci/tests/arch_benefits_trace.sh` | CU5.1–CU5.5 offline harness for `benefits.trace` |
| `scripts/ci/tests/arch_strategy_architect.sh` | CU7.1–CU7.4 offline harness for the skill, viewpoints and allowlist |
| `scripts/ci/tests/arch_trace_ends.sh` | CU2.1–CU2.6 offline harness for `trace_link` END_TYPES and the `trace_link.meta` column (migration 0233) |

## Gap risks

| Risk | Why the gap is real | What the delivery does, or records |
|---|---|---|
| Scope baseline approved | `01a2bbb5-e770-776e-acc0-33ba7eff8c23` (schedule `01a2bbb5-fc48-796c-8353-45a651b88e70`, cost `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e`) | closed 2026-12-29; snapshot frozen |
| Delivery contract approved | `01a2bdce-d5a1-78f8-9833-0d2bd545c344` (board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`) | closed 2026-12-29; Phase-G review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` consistent |
| Mandatory artefacts | 4 profile artefacts approved in the closure chain (`driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map`) | closed 2026-12-29 |
| WBS accepted | 7 live WBS work packages accepted; deliverable `01a2c09d-82b3-74f6-8797-ed1927d6a7a9` accepted | closed 2026-12-29; anchors #3868–#3870 discharged |
| Two WBS inventories | the live `wbs.list` returns the buildout nodes (P4.M1.1 …); the A3 plan names different node ids | recorded in `project-wbs-baseline-registers.md`; not reconciled by this pack |
| Offline harnesses only | the harnesses read committed files; `models.validate` / `models.publish` / `models.traceability` live results are live-pending per the harness headers | recorded; the receipt binds the manifest and harness at HEAD |
| Programme-wide standards-audit packages | product (1 open P0), artefact-standard (8), rework (10), gate, closed-on-red | open audit packages in `docs/evidence/rework/ARCH-MODEL.json` |

## Exclusions

- No application-service, component, interface or data subject (contract body `boundary`).
- No benefits recorded (`benefits: []`).

## Recommendation

**Closed (2026-12-29).** The tracked work-package anchors #3868 (architecture contract and scope
baseline), #3869 (Requirements Catalog types and trace links, RQ-04) and #3870 (Strategy claim
evidence and person approval (M8), RQ-12) were discharged; the contract and scope baseline are
approved, the Phase-G review is recorded and the project closed at version 6 with
`measured_status: built`. The programme-wide standards-audit packages remain open as audit
packages.

## Links

- Live record: project `01a29282-86e1-788b-8aaf-0b0dae1aa37d`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Trace matrix: `docs/plans/architecture/a2-trace-matrix.json`
- Capability model: `docs/plans/architecture/capability-model.md`
- Anchors: #3868, #3869, #3870
