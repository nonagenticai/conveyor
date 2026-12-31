---
document: ARCH-BIZ/artifact-register
version: 1
status: draft
project: ARCH-BIZ
category: artifact-register
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: catalog
phase: A–G
plateau: hld
---

# ARCH-BIZ — Artefact register

The typed catalogue of the ARCH-BIZ project set. The live record is the `development_projects` row
`01a29282-a9f9-7212-8798-0311e8be4fc7`, closed (version 6, `measured_status: built`), ADM phase b,
tranche 0. Its 18 declared outputs (`docs/plans/architecture/a3-remediation-plan.json`, project
key `ARCH-BIZ`) are catalogued below in the plan's order. The four mandatory documents were
published on 2026-12-29: project-brief `01a2c0a8-b571-71fc-bd81-507b87bd83ef`, project-wbs
`01a2c0a8-c969-77fc-b44d-73e6a6263316`, project-registers
`01a2c0a8-dd7d-77cb-9489-125efe3d450b`, closure-review `01a2c0a8-f406-725a-a427-503d66bbafee`.

## Declared outputs

| Output | Pack document | Register row |
|---|---|---|
| project-brief | `docs/plans/ARCH-BIZ/project-brief.md` | ARCH-BIZ-A0 |
| inception-analysis | `docs/plans/ARCH-BIZ/inception-analysis.md` | ARCH-BIZ-A1 |
| architecture-analysis | `docs/plans/ARCH-BIZ/architecture-analysis.md` | ARCH-BIZ-A2 |
| architecture-design | `docs/plans/ARCH-BIZ/architecture-design.md` | ARCH-BIZ-A3 |
| architecture-artifact | this file; live typed artefacts below | ARCH-BIZ-A4 |
| statement-of-architecture-work | `docs/plans/ARCH-BIZ/statement-of-architecture-work.md` | ARCH-BIZ-A5 |
| delivery-contract | `docs/plans/ARCH-BIZ/delivery-contract.md` | ARCH-BIZ-A6 |
| compliance-review | `docs/plans/ARCH-BIZ/compliance-review.md` | ARCH-BIZ-A7 |
| project-wbs | `docs/plans/ARCH-BIZ/project-wbs-baseline-registers.md` | ARCH-BIZ-A8 |
| project-baseline | `docs/plans/ARCH-BIZ/project-wbs-baseline-registers.md` | ARCH-BIZ-A9 |
| project-registers | `docs/plans/ARCH-BIZ/project-wbs-baseline-registers.md` | ARCH-BIZ-A10 |
| change-control | `docs/plans/ARCH-BIZ/change-control.md` | ARCH-BIZ-A11 |
| user-stories | `docs/plans/ARCH-BIZ/user-stories.md` | ARCH-BIZ-A12 |
| acceptance-criteria | `docs/plans/ARCH-BIZ/acceptance-criteria.md` | ARCH-BIZ-A13 |
| definition-of-ready | `docs/plans/ARCH-BIZ/definition-of-ready.md` | ARCH-BIZ-A14 |
| definition-of-done | `docs/plans/ARCH-BIZ/definition-of-done.md` | ARCH-BIZ-A15 |
| evidence | `docs/plans/ARCH-BIZ/evidence.md` | ARCH-BIZ-A16 |
| closure-review | `docs/plans/ARCH-BIZ/closure-review.md` | ARCH-BIZ-A17 |

## Live typed architecture artefacts (read 2026-12-28)

`architecture.artifacts_list` returns 5 approved rows for the project, all version 2, all
`model_binding: unbacked`, all `contract_id: null`, author `01a1cf1e-09dd-7580-99cc-de395f3e86cc`,
reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, reviewed 2026-12-25:

| id | type | phase | document | title |
|---|---|---|---|---|
| `01a2ac6a-f663-793b-9315-e2577f130dbf` | business_capability_map | b | `01a2ac6a-e5a9-7107-b2e8-b129fd09abca` | Conveyor — Business Capability Map (Phase B, HLD) |
| `01a2ac6b-3c66-7bcf-b920-7f5e6453b8a9` | business_footprint | b | `01a2ac6b-2af1-70cb-9972-53a96005f4f2` | Conveyor — Business Footprint (Phase B, HLD) |
| `01a2ac6b-822e-7e03-bdd1-5b394368086c` | functional_decomposition | b | `01a2ac6b-70de-7594-b37b-68e91d979be1` | Conveyor — Functional Decomposition (Phase B, HLD) |
| `01a2ac6b-cb23-70cb-af8d-105dd2f4e7d1` | value_stream_stages | b | `01a2ac6b-b482-7099-a338-dcd720dbaef7` | Conveyor — Value Stream Stages (Phase B, HLD) |
| `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8` | implementation_migration_plan | f | `01a2ab4e-18eb-76cf-bbf0-e6274cdce779` | Conveyor — Implementation and Migration Plan (Phase F, HLD) |

The companion package `docs/architecture/arch-biz/manifest.json` (`model-artefacts/v1`) binds the
model `models/business_hld.archimate.json` to five artefact files under
`docs/architecture/arch-biz/artefacts/`: `business_capability_map.json`, `business_footprint.json`,
`actor_role_process.json`, `functional_decomposition.json`, `value_stream_stages.json`.

## Coverage

All 18 declared outputs map to a document in this folder. The typed artefacts cover the mandatory
`business_capability_map` and three optional Phase B views plus the Phase F plan. The closure
chain approved 4 profile artefacts (`driver_goal_objective`, `requirements_catalog`,
`solution_concept`, `stakeholder_map`); the scope baseline
`01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`, the delivery contract
`01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` and the Phase-G compliance review
`01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` are approved, and the project is closed.
