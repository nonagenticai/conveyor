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

## Governance (live record, read 2026-12-28)

| Fact | Value |
|---|---|
| Project | `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, key ARCH-MODEL, status active, version 4 |
| Owner / programme / portfolio | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` / `01a1d039-0d24-7d16-ae52-4841e96ccfac` / `01a2377d-6a8b-7035-a6e1-2ffd1524c337` |
| Tranche / track | 0 / architecture; `plan_status: active`; `measured_status: proposed` |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; A3 plan `docs/plans/architecture/a3-remediation-plan.json` |
| Board | `01a29282-879c-7a89-b9c6-b12d6ada2674` |
| Scope baseline | none — `baselines.list` empty; `pm.get.baselines []`, `charter_asset_id` null, `gates []` |
| Contract | one draft `statement_of_architecture_work` `01a2b65a-a979-74f9-9901-3c96b2186b61`, approval null |
| Architecture artefacts / reviews | 0 / 0 (`architecture.artifacts_list`, `architecture.reviews_list` empty) |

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
source_sha `843619a91a910b3b93a50eab876e2c3a9826dd12`. The manifest also declares 12 gate checks
(project, project_baseline, contract, review, waivers, pi_cadence, wsjf, demo_credits,
product_findings, artefact_standard, rework_resolution, scope_coverage); the owner/live-record
checks are not met yet (see `closure-review.md`).

## Risks

| Risk | Posture |
|---|---|
| No approved scope baseline, no approved delivery contract, no Phase-G review | recorded as open; anchors #3868–#3870 and `closure-review.md` |
| Four mandatory artefacts have zero approved `architecture_artifact` rows | recorded; mandatory list carried by the draft contract body |
| Live WBS (19 buildout nodes) and the A3 re-baseline WBS ids differ | recorded in `project-wbs-baseline-registers.md`; not reconciled by this pack |

## Not claimed and gaps

No approval, baseline, live artefact, contract decision or compliance verdict is asserted here.
This pack is draft version 1; every live act is marked not recorded.

## Links

- Acceptance manifest: `acceptance/programme/ARCH-MODEL.toml`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Capability: `docs/plans/architecture/capability-model.md` §2 C-18
- Anchors: #3868, #3869, #3870
