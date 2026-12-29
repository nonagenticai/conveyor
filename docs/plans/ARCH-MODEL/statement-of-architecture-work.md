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

## Live contract (read 2026-12-28)

`architecture.contracts_list` for the project returns exactly one contract:

| Field | Value |
|---|---|
| id | `01a2b65a-a979-74f9-9901-3c96b2186b61` |
| kind | `statement_of_architecture_work` |
| phase_code | `a` |
| status | `draft` |
| version | 1 |
| title | Architecture contract — ARCH-MODEL ARCH-MODEL — Motivation & Strategy model core and trace |
| requested_by | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` |
| approval_id / approved_at / approved_by | null / null / null |
| review_date | 2027-01-15 |
| scope | capability-level delivery of C-18 (Strategy and motivation modelling); owns no application-service, component, interface or data subject |
| purpose | ARCH-MODEL — Motivation & Strategy model core and trace — delivers the Strategy and motivation modelling capability (C-18); gate: not recorded in seed |
| capability | C-18; plateau `psa`; ADM phase `a` |
| mandatory_artefacts | driver_goal_objective, requirements_catalog, solution_concept, stakeholder_map |
| requirements | RQ-04, RQ-12 |
| compliance_gate | artefact `compliance_review`, phase `g`, gate null, status `pending-baseline (A4)` |
| source | A3 remediation plan (`conveyor-remediation-plan/v1`) |

The contract is a draft: it has no approval and no Board decision. No approved delivery contract
exists (`architecture.contracts_list` returns no `delivery_contract` row).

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
| Board | reviews the set; approves the contract when recorded — the decision and approval are not recorded |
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
`docs/evidence/rework/ARCH-MODEL/scenario-runs.json` records all six passed (exit 0) at
source_sha `843619a91a910b3b93a50eab876e2c3a9826dd12`. The manifest's 12 gate checks include the
live-record acts not yet met (approved baseline, board-approved contract, Phase-G review, WBS
acceptance) — see `closure-review.md`.

## Constraints and assumptions

- The graph is profile-legal under `conveyor-archimate-3.2-v1`.
- The published mirror binds the model revision by content hash (`docs/architecture/programme/manifest.json`).
- The model anchor surface allows at most one of project, programme or portfolio
  (`docs/architecture/programme/model-anchor-surface.md`).
- Offline harnesses read committed files only; the live results of `models.validate`,
  `models.publish` and `models.traceability` are live-pending per the harness headers.

## Contract

This document is the Phase-A Statement of Architecture Work. The live row is the draft contract
`01a2b65a-a979-74f9-9901-3c96b2186b61`; a Board decision and a distinct approver are not recorded.
The Phase-G compliance review reads the live delivery contract, not this statement.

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
