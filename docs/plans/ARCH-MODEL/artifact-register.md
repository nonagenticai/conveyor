---
document: ARCH-MODEL/artifact-register
version: 1
status: draft
project: ARCH-MODEL
category: architecture-artifact
artifact_kind: catalog
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Artefact register

The typed catalogue of the ARCH-MODEL project set. The live record is the project row
`01a29282-86e1-788b-8aaf-0b0dae1aa37d` (key ARCH-MODEL, active, version 4, tranche 0, ADM phase
`a`, plateau `psa`), read 2026-12-28. Its declared outputs are the 18 in the contract body and
the A3 plan (`docs/plans/architecture/a3-remediation-plan.json`). Every row below is draft version
1 in this pack; no live document id, artefact id, contract decision or approval is asserted here.

## Register

| ID | Artefact | Type | Phase / plateau | Status | Version | Owner | Reviewer | Review date | Document |
|---|---|---|---|---|---|---|---|---|---|
| ARCH-MODEL-A0 | Project brief | project-brief | A / PSA | draft | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/project-brief.md` |
| ARCH-MODEL-A1 | Evidence | evidence | A / PSA | prepared | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/evidence.md` |
| ARCH-MODEL-A2 | Inception analysis | inception-analysis | A / PSA | draft | 1 | business-analyst | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/inception-analysis.md` |
| ARCH-MODEL-A3 | Architecture analysis | architecture-analysis | A / PSA | draft | 1 | programme-architect | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/architecture-analysis.md` |
| ARCH-MODEL-A4 | Architecture design | architecture-design | A / PSA | draft | 1 | programme-architect | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/architecture-design.md` |
| ARCH-MODEL-A5 | Architecture artefact | architecture-artifact | A / PSA | draft | 1 | programme-architect | Board | 2027-01-15 | this file |
| ARCH-MODEL-A6 | Statement of Architecture Work | statement-of-architecture-work | A / PSA | draft | 1 | programme-architect | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/statement-of-architecture-work.md`; live contract `01a2b65a-a979-74f9-9901-3c96b2186b61` (draft) |
| ARCH-MODEL-A7 | Delivery contract | delivery-contract | A / PSA | draft | 1 | programme-architect | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/delivery-contract.md`; no live delivery contract row |
| ARCH-MODEL-A8 | Phase-G compliance review | compliance-review | A / PSA | prepared | 1 | programme-architect | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/compliance-review.md`; no live review row |
| ARCH-MODEL-A9 | Project WBS | project-wbs | A / PSA | draft | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` (WBS) |
| ARCH-MODEL-A10 | Project baseline | project-baseline | A / PSA | draft | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` (baseline) |
| ARCH-MODEL-A11 | Project registers | project-registers | A / PSA | draft | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` (registers) and this file |
| ARCH-MODEL-A12 | Change control | change-control | A / PSA | draft | 1 | pmo-lead | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/change-control.md` |
| ARCH-MODEL-A13 | User stories | user-stories | A / PSA | draft | 1 | business-analyst | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/user-stories.md` |
| ARCH-MODEL-A14 | Acceptance criteria | acceptance-criteria | A / PSA | draft | 1 | business-analyst | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/acceptance-criteria.md` |
| ARCH-MODEL-A15 | Definition of Ready | definition-of-ready | A / PSA | draft | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/definition-of-ready.md` |
| ARCH-MODEL-A16 | Definition of Done | definition-of-done | A / PSA | prepared | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/definition-of-done.md` |
| ARCH-MODEL-A17 | Closure review | closure-review | A / PSA | prepared | 1 | programme-manager | Board | 2027-01-15 | `docs/plans/ARCH-MODEL/closure-review.md` |

## Coverage — which document satisfies which output

| Output | Satisfied by |
|---|---|
| project-brief | `docs/plans/ARCH-MODEL/project-brief.md` |
| inception-analysis | `docs/plans/ARCH-MODEL/inception-analysis.md` |
| architecture-analysis | `docs/plans/ARCH-MODEL/architecture-analysis.md` |
| architecture-design | `docs/plans/ARCH-MODEL/architecture-design.md` |
| architecture-artifact | `docs/plans/ARCH-MODEL/artifact-register.md` |
| statement-of-architecture-work | `docs/plans/ARCH-MODEL/statement-of-architecture-work.md` |
| delivery-contract | `docs/plans/ARCH-MODEL/delivery-contract.md` |
| compliance-review | `docs/plans/ARCH-MODEL/compliance-review.md` |
| project-wbs | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` (WBS section) |
| project-baseline | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` (baseline section) |
| project-registers | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` (registers) and this file |
| change-control | `docs/plans/ARCH-MODEL/change-control.md` |
| user-stories | `docs/plans/ARCH-MODEL/user-stories.md` |
| acceptance-criteria | `docs/plans/ARCH-MODEL/acceptance-criteria.md` |
| definition-of-ready | `docs/plans/ARCH-MODEL/definition-of-ready.md` |
| definition-of-done | `docs/plans/ARCH-MODEL/definition-of-done.md` |
| evidence | `docs/plans/ARCH-MODEL/evidence.md` |
| closure-review | `docs/plans/ARCH-MODEL/closure-review.md` |

## Mandatory artefacts (contract body, read 2026-12-28)

| Mandatory artefact | Live approved row |
|---|---|
| driver_goal_objective | none — `architecture.artifacts_list` → `items: []` |
| requirements_catalog | none — same read |
| solution_concept | none — same read |
| stakeholder_map | none — same read |

## Live record (read 2026-12-28)

`architecture.artifacts_list` for `01a29282-86e1-788b-8aaf-0b0dae1aa37d` returns `items: []`.
`architecture.contracts_list` returns one draft `statement_of_architecture_work`
`01a2b65a-a979-74f9-9901-3c96b2186b61`; `architecture.reviews_list` and `baselines.list` return
`items: []`. The programme model mirror at `docs/architecture/programme/manifest.json`
(`programme-model-mirror/v1`, `project_key: PROGRAMME`) is a committed file, not a project
`architecture_artifact` row.

## Review

An artefact missing its owner, reviewer, review date or document is refused at review; an approved
artefact is superseded, never edited in place. No row in this register is marked published because
the markdown exists.

## Links

- Project: `01a29282-86e1-788b-8aaf-0b0dae1aa37d`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Contract: `01a2b65a-a979-74f9-9901-3c96b2186b61`
- Anchors: #3868, #3869, #3870
