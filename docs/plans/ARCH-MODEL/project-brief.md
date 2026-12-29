---
document: ARCH-MODEL/project-brief
version: 1
status: draft
project: ARCH-MODEL
category: project-brief
artifact_kind: project-brief
phase: A
plateau: PSA
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Motivation & Strategy model core and trace: project brief

## Outcome

The programme Motivation/Strategy model — the Motivation and Strategy layers in one profile-legal
`models.*` graph — is published, validated and traceable. Its elements trace to the operational
records they govern through `trace_link` (END_TYPES 10→18, trace meta); model-backed ADM artefacts
name the published model revision they render; `benefits.trace` reads the
outcome→goal→driver→principle→capability→value-stream→campaign path; the `strategy-architect`
skill authors under a declared allowlist; and the console carries a "Motivation & Strategy" tab.
This restates the project's recorded `meta.desired_outcome` (read from `projects.get`, 2026-12-28).

## Business problem

The recorded `meta.problem_statement` is: "Motivation/Strategy elements exist only as untyped
entries or generic elements, and nothing binds them to benefits, campaigns and strategy sets."
The capability is C-18 Strategy and motivation modelling: "Authors, validates and publishes the
Motivation and Strategy layers in one profile-legal `models.*` graph, and traces each element to
the operational record it governs" (`docs/plans/architecture/capability-model.md` §2 C-18).
Requirements: RQ-04 Requirements Catalog types and trace links, and RQ-12 Strategy claim
evidence and person approval (M8) (`docs/plans/architecture/a2-trace-matrix.json`).

## Boundary

**In:** capability-level delivery of C-18 (Strategy and motivation modelling); the project owns
no application-service, component, interface or data subject (contract body `boundary`, read
2026-12-28). Plateau `psa`, ADM phase `a`. Mandatory artefacts: driver_goal_objective,
requirements_catalog, solution_concept, stakeholder_map.

**Out, deliberately:** no application-service, component, interface or data subject; no recorded
benefits (`benefits: []`); no canonical components or interfaces (`canonical_components: []`,
`canonical_interfaces: []`) — all read from the live contract body.

## Governance (live record, closed 2026-12-29)

| Fact | Value |
|---|---|
| Project | `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, key ARCH-MODEL, status closed, version 6 |
| Owner / programme / portfolio | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` / `01a1d039-0d24-7d16-ae52-4841e96ccfac` / `01a2377d-6a8b-7035-a6e1-2ffd1524c337` |
| Tranche / track | 0 / architecture; `plan_status: active`; `measured_status: built` |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; A3 plan `docs/plans/architecture/a3-remediation-plan.json` |
| Board | `01a29282-879c-7a89-b9c6-b12d6ada2674` |
| Scope baseline | `01a2bbb5-e770-776e-acc0-33ba7eff8c23` (schedule `01a2bbb5-fc48-796c-8353-45a651b88e70`, cost `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e`), snapshot frozen |
| Contract | delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344`, approved by board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`; draft SoAW `01a2b65a-a979-74f9-9901-3c96b2186b61` remains a draft row |
| Architecture artefacts / reviews | 4 approved profile artefacts / 1 review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (consistent) |

Tranche 0 placement is owner decision OD-27 (2026-12-27); OD-35 folds the Strategy contract into
M8 / C-18 (`docs/plans/architecture/owner-decisions-2026-12-27.md`).

## Declared outputs (18)

project-brief, inception-analysis, architecture-analysis, architecture-design,
architecture-artifact, statement-of-architecture-work, delivery-contract, compliance-review,
project-wbs, project-baseline, project-registers, change-control, user-stories,
acceptance-criteria, definition-of-ready, definition-of-done, evidence, closure-review.

## Acceptance

The manifest `acceptance/programme/ARCH-MODEL.toml` (evidence_class behavioural) states the gate:
"the programme Motivation/Strategy model core validates structurally, its published mirror binds
by content hash, strategy sets and campaigns join the programme by tenant-composite keys, and
benefits.trace reads the motivation-to-benefit path". Six scenarios ARCHMODEL.1–6 are proved by
`scripts/ci/tests/arch_projects_acceptance_proof.sh`; the receipt
`docs/evidence/rework/ARCH-MODEL/scenario-runs.json` records all six passed, exit 0, at
snapshot `5271e6eaa0…`, source_sha `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`. The manifest also
declares 12 gate checks (project, project_baseline, contract, review, waivers, pi_cadence, wsjf,
demo_credits, product_findings, artefact_standard, rework_resolution, scope_coverage); the
re-probed receipt passes 9 of 14 checks and remains red on the programme-wide standards-audit
packages (see `closure-review.md`).

## Risks

| Risk | Posture |
|---|---|
| Scope baseline, delivery contract and Phase-G review | closed 2026-12-29 — baseline `01a2bbb5-e770-776e-acc0-33ba7eff8c23`, contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344`, review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (consistent) |
| Four mandatory artefacts | 4 profile artefacts approved in the closure chain (2026-12-29) |
| Live WBS (19 buildout nodes) and the A3 re-baseline WBS ids differ | recorded in `project-wbs-baseline-registers.md`; not reconciled by this pack |
| Programme-wide standards-audit packages | open audit packages — product (1 open P0), artefact-standard (8), rework (10), gate, closed-on-red |

## Closed state

The project closed on 2026-12-29 through the closure gate
`01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` (approved by the human approver) and `projects.close`
approval `01a2c0b1-cc84-7281-9407-5b2371e83142`; status `closed`, version 6,
`measured_status: built`; deliverable `01a2c09d-82b3-74f6-8797-ed1927d6a7a9` accepted with demo
credit `01a2c09e-99b3-7b1e-ae6a-4350aa182f4e`.

## Links

- Acceptance manifest: `acceptance/programme/ARCH-MODEL.toml`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Capability: `docs/plans/architecture/capability-model.md` §2 C-18
- Anchors: #3868, #3869, #3870
