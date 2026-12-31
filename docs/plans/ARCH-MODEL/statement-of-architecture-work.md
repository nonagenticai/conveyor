---
document: ARCH-MODEL/statement-of-architecture-work
version: 1
status: draft
project: ARCH-MODEL
category: statement-of-architecture-work
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Statement of Architecture Work

## Live contract (closed 2026-12-29)

The live contract is the approved delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344`
(v2, declaring `architecture.*` enacting actions), approved by the Architecture Board decision
`01a2bdce-e4ac-77cd-b6d3-e533754150fb` and reviewed in the Phase-G compliance review
`01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent). The earlier
`statement_of_architecture_work` row `01a2b65a-a979-74f9-9901-3c96b2186b61` (`phase_code: a`,
`status: draft`, version 1, `requested_by: 01a1cf1e-09dd-7580-99cc-de395f3e86cc`) remains a draft
row:

| Field | Value |
|---|---|
| id | `01a2b65a-a979-74f9-9901-3c96b2186b61` |
| kind | `statement_of_architecture_work` |
| phase_code | `a` |
| status | `draft` |
| version | 1 |
| title | Architecture contract — ARCH-MODEL ARCH-MODEL — Motivation & Strategy model core and trace |
| requested_by | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` |
| review_date | 2027-01-15 |
| scope | capability-level delivery of C-18 (Strategy and motivation modelling); owns no application-service, component, interface or data subject |
| purpose | ARCH-MODEL — Motivation & Strategy model core and trace — delivers the Strategy and motivation modelling capability (C-18); gate: not recorded in seed |
| capability | C-18; plateau `psa`; ADM phase `a` |
| mandatory_artefacts | driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map |
| requirements | RQ-04, RQ-12 |
| compliance_gate | artefact `compliance_review`, phase `g`, gate null, status `pending-baseline (A4)` |
| source | A3 remediation plan (`conveyor-remediation-plan/v1`) |

## Assignment

The project is assigned the capability-level delivery of C-18 Strategy and motivation modelling
at ADM phase `a` / plateau `psa`, under requirements RQ-04 (Requirements Catalog types and trace
links) and RQ-12 (Strategy claim evidence and person approval (M8)). The assignment carries the
18 declared outputs listed in `artifact-register.md`.

## Scope

**In:** the programme Motivation/Strategy model core; the trace bridge (`trace_link` END_TYPES
10→18, trace meta); model-backed ADM artefacts; the strategy join anchors; `benefits.trace`; the
`strategy-architect` skill, viewpoints and allowlist; the console Motivation & Strategy tab; the
model bindings and committed mirror.

**Out, deliberately:** no application-service, component, interface or data subject is owned
(contract body `boundary`); no recorded benefits (`benefits: []`); no canonical components or
interfaces.

## Responsibilities

| Role | Responsibility |
|---|---|
| Board | reviews the set; approved the delivery contract (`01a2bdce-e4ac-77cd-b6d3-e533754150fb`); recorded the Phase-G compliance review (`01a2bdcf-0dff-7726-a3ec-945f831d1cb5`, consistent) |
| programme-architect | owns the architecture set, the artefact register and the contract; never signs its own contract |
| programme-manager | owns the WBS, baseline, registers and the closure review |
| business-analyst | owns the brief, the inception analysis and the BDD pack |
| pmo-lead | owns change control |
| delivery sessions | own their work package (anchors #3868, #3869, #3870) |

## Deliverables

The 18 declared outputs: project-brief, inception-analysis, architecture-analysis,
architecture-design, architecture-artifact, statement-of-architecture-work, delivery-contract,
compliance-review, project-wbs, project-baseline, project-registers, change-control,
user-stories, acceptance-criteria, definition-of-ready, definition-of-done, evidence,
closure-review. Each maps to its document in `artifact-register.md`.

## Acceptance

The manifest `acceptance/programme/ARCH-MODEL.toml` states the gate and binds six scenarios
ARCHMODEL.1–6 to `scripts/ci/tests/arch_projects_acceptance_proof.sh`. The receipt
`docs/evidence/rework/ARCH-MODEL/scenario-runs.json` records all six passed (exit 0) at snapshot
`5271e6eaa0…`, source_sha `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`. The closure acts (approved
baseline, board-approved contract, Phase-G review, WBS acceptance, closure gate) are recorded;
the re-probed receipt remains red on the programme-wide standards-audit packages — see
`closure-review.md`.

## Constraints and assumptions

- The graph is profile-legal under `conveyor-archimate-3.2-v1`.
- The published mirror binds the model revision by content hash (`docs/architecture/programme/manifest.json`).
- The model anchor surface allows at most one of project, programme or portfolio
  (`docs/architecture/programme/model-anchor-surface.md`).
- Offline harnesses read committed files only; the live results of `models.validate`,
  `models.publish` and `models.traceability` are live-pending per the harness headers.

## Contract

This document is the Phase-A Statement of Architecture Work. The live contract is the approved
delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344` (Board decision
`01a2bdce-e4ac-77cd-b6d3-e533754150fb`); the Phase-G compliance review
`01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent) reads that contract. The project
closed on 2026-12-29 (version 6, `measured_status: built`).

## Versioning

The approved body is immutable; a scope change is a new version with a dated version note. A
change below this level is a decision against the project baseline, recorded in
`change-control.md`.

## Links

- Register: `docs/plans/ARCH-MODEL/artifact-register.md`
- Brief: `docs/plans/ARCH-MODEL/project-brief.md`
- Design: `docs/plans/ARCH-MODEL/architecture-design.md`
- Live contract: `01a2b65a-a979-74f9-9901-3c96b2186b61`
- Anchors: #3868, #3869, #3870
