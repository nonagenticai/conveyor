---
document: ARCH-MODEL/architecture-design
version: 1
status: draft
project: ARCH-MODEL
category: architecture-design
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Architecture design

## Design summary

One profile-legal `models.*` graph carries the Motivation and Strategy layers; the graph is
validated, published with a `content_hash`, mirrored to a committed manifest, and traced to the
operational records it governs. The design is the union of the canonical units recorded in
`docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` (C-U2, C-U3, C-U9, C-U4, C-U5, C-U7,
C-U8, C-U6), delivered at ADM phase `a` / plateau `psa` under capability C-18 and requirements
RQ-04 and RQ-12.

## Elements of the design

| Element | What it is | Evidence in the tree |
|---|---|---|
| Model core | Motivation and Strategy layers in one `models.*` graph: COA-01…COA-07, VS-01…VS-03 with ST-01…ST-14, 21 active capability elements (`c-01`…`c-10`, `c-12`…`c-22`; `c-11` absent), the Motivation spine, AP-01…AP-33 (PF-1 v5) | `scripts/ci/tests/arch_programme_model_core.sh` CU9.1; `docs/architecture/programme/manifest.json` counts |
| Trace bridge | `trace_link` END_TYPES 10→18 and the `trace_link.meta` column (migration 0233) | `scripts/ci/tests/arch_trace_ends.sh` CU2.1–CU2.6 |
| Model-backed ADM artefacts | an approved ADM artefact names the published model revision it renders; draft/stale/foreign bindings refused at artefact create and phase advance; Board `subject_kind=model` decides by published revision hash | `arch_model_artefacts.sh` (CU3.x); `arch_phase_model_stale.sh` |
| Join anchors | migration `0281_strategy_architecture_join.sql`: tenant-composite unique keys, nullable `model` / `strategy_set` / `campaign` anchors, composite `model_project_fk`, at-most-one CHECKs, partial indexes | `scripts/ci/tests/arch_strategy_join.sh` CU4.1–CU4.8 |
| Benefit trace | `benefits.trace` read action (internal, scope `portfolio:read`, effect read, idempotent, tenancy tenant) and `benefit_link` text-ref resolution | `scripts/ci/tests/arch_benefits_trace.sh` CU5.1–CU5.5 |
| Strategy skill | `strategy-architect` skill, Motivation/Strategy viewpoint pack and allowlist tests (no approve/decide action) | `scripts/ci/tests/arch_strategy_architect.sh` CU7.1–CU7.4 |
| Console tab | Architecture destination "Motivation & Strategy" tab, model render, benefit rail, Playwright spec | unit C-U8 (`UNITS.md` §1) |
| Bindings and mirror | published model bound to capabilities, value streams, campaigns, benefits and strategy sets; committed mirror hash-bound to the published revision; binding-completeness check | `scripts/ci/tests/arch_programme_model_bindings.sh` CU6.1–CU6.12; `docs/architecture/programme/manifest.json` |

## Mandatory artefacts (contract body, read 2026-12-28)

| Mandatory artefact | Approved live `architecture_artifact` row |
|---|---|
| driver_goal_objective | none — `architecture.artifacts_list` is empty |
| requirements_catalog | none — same read |
| solution_concept | none — same read |
| stakeholder_map | none — same read |

## Verification design

`acceptance/programme/ARCH-MODEL.toml` binds six behavioural scenarios to the proof harness
`scripts/ci/tests/arch_projects_acceptance_proof.sh`:

| Scenario | Harness | Canonical proof |
|---|---|---|
| ARCHMODEL.1 | `arch_programme_model_core.sh CU9.1` | the model core validates structurally |
| ARCHMODEL.2 | `arch_programme_model_bindings.sh CU6.1` | the published mirror binds the model revision by content hash |
| ARCHMODEL.3 | `arch_strategy_join.sh CU4.1` | strategy sets and campaigns join by tenant-composite keys |
| ARCHMODEL.4 | `arch_benefits_trace.sh CU5.1` | `benefits.trace` reads the motivation-to-benefit path as a tenant read |
| ARCHMODEL.5 | `arch_strategy_architect.sh CU7.1` | the `strategy-architect` allowlist holds only machine-grantable actions and not `strategy.claim.approve` |
| ARCHMODEL.6 | `arch_trace_ends.sh CU2.1` | a model element traces to the operational record it governs |

## Delivery shape

- A3 re-baseline work packages: `d0cac381-…` (architecture contract and scope baseline, output
  `architecture-design`), `37224e68-…` (Requirements Catalog types and trace links, RQ-04, output
  `project-brief`), `14c49271-…` (Strategy claim evidence and person approval (M8), RQ-12, output
  `inception-analysis`) — anchors #3868, #3869, #3870.
- Legacy buildout WBS (live `wbs.list`): milestones M1–M3 with work packages P4.M1.1…P4.M3.3
  (#3148, #3149, #3151, #3160, #3162, #3163, #3164), all accepted on 2026-12-29.

## Closed state

The closure acts are recorded: delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344` approved
by board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`, Phase-G compliance review
`01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent), scope baseline
`01a2bbb5-e770-776e-acc0-33ba7eff8c23`, 4 profile artefacts approved, 7 work packages accepted
and closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` approved; the project closed on 2026-12-29
(version 6, `measured_status: built`). The re-probed receipt remains red on the programme-wide
standards-audit packages; see `closure-review.md`.

## Links

- Capability model: `docs/plans/architecture/capability-model.md`
- Units: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`
- Model mirror: `docs/architecture/programme/manifest.json`
- Acceptance: `acceptance/programme/ARCH-MODEL.toml`
