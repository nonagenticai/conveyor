---
document: BLOG-PROGRAMME/artifact-register
version: 1
status: draft
project: BLOG-PROGRAMME
category: artifact-register
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: catalog
phase: g
plateau: hld
---

# BLOG-PROGRAMME — the conveyor-native blog programme — Artefact register

The typed catalogue of the BLOG-PROGRAMME project set. The live record is `development_projects`
`01a24d28-ff17-713e-9270-5e00b83ee86a`, status `active`, version 7, tranche 0, ADM phase
g (read 2026-12-30). Its 18 declared outputs (`docs/plans/architecture/a3-remediation-plan.json`,
project key `BLOG-PROGRAMME`) are catalogued below. Every row is draft version 1 in this
pack unless a live artefact is named.

## Declared outputs

| Output | Pack document | Register row |
|---|---|---|
| project-brief | `docs/plans/BLOG-PROGRAMME/project-brief.md` | BLOG-PROGRAMME-A0 |
| inception-analysis | `docs/plans/BLOG-PROGRAMME/inception-analysis.md` | BLOG-PROGRAMME-A1 |
| architecture-analysis | `docs/plans/BLOG-PROGRAMME/architecture-analysis.md` | BLOG-PROGRAMME-A2 |
| architecture-design | `docs/plans/BLOG-PROGRAMME/architecture-design.md` | BLOG-PROGRAMME-A3 |
| architecture-artifact | this file; live typed artefacts below | BLOG-PROGRAMME-A4 |
| statement-of-architecture-work | `docs/plans/BLOG-PROGRAMME/statement-of-architecture-work.md` | BLOG-PROGRAMME-A5 |
| delivery-contract | `docs/plans/BLOG-PROGRAMME/delivery-contract.md` | BLOG-PROGRAMME-A6 |
| compliance-review | `docs/plans/BLOG-PROGRAMME/compliance-review.md` | BLOG-PROGRAMME-A7 |
| project-wbs | `docs/plans/BLOG-PROGRAMME/project-wbs-baseline-registers.md` | BLOG-PROGRAMME-A8 |
| project-baseline | `docs/plans/BLOG-PROGRAMME/project-wbs-baseline-registers.md` | BLOG-PROGRAMME-A9 |
| project-registers | `docs/plans/BLOG-PROGRAMME/project-wbs-baseline-registers.md` | BLOG-PROGRAMME-A10 |
| change-control | `docs/plans/BLOG-PROGRAMME/change-control.md` | BLOG-PROGRAMME-A11 |
| user-stories | `docs/plans/BLOG-PROGRAMME/user-stories.md` | BLOG-PROGRAMME-A12 |
| acceptance-criteria | `docs/plans/BLOG-PROGRAMME/acceptance-criteria.md` | BLOG-PROGRAMME-A13 |
| definition-of-ready | `docs/plans/BLOG-PROGRAMME/definition-of-ready.md` | BLOG-PROGRAMME-A14 |
| definition-of-done | `docs/plans/BLOG-PROGRAMME/definition-of-done.md` | BLOG-PROGRAMME-A15 |
| evidence | `docs/plans/BLOG-PROGRAMME/evidence.md` | BLOG-PROGRAMME-A16 |
| closure-review | `docs/plans/BLOG-PROGRAMME/closure-review.md` | BLOG-PROGRAMME-A17 |

## Live typed architecture artefacts (read 2026-12-30)

`architecture.artifacts_list` returns 34 rows for the project: 19 approved and 15 superseded, across
phases a (4), b (17), c (10), d (1) and e (2). Five approved rows are not diagrams: the stakeholder
map (matrix) and the requirements, driver/goal/objective, data entity and technology standards
catalogs. The 14 approved diagrams are the Solution concept (`01a24d2e-44de-7cfb-b3c4-eeb2e1195335`, phase a, plateau psa), Article production
(`01a24dc1-4e58-7933-8388-c27c83c48785`, phase b, plateau hld), Business capability map, Business use
case, Editorial review, Programme
cadence, Publish and verify, Research and review fan-out, Application communication, Application
use case, Logical data, Process/application realization, Benefits and Project context diagrams.

The companion package `docs/architecture/blog-programme/manifest.json` (`model-artefacts/v1`)
binds 8 models (`models/a_psa.archimate.json`, `b_hld.archimate.json`, `b_hld.uml.json`,
`c_hld.archimate.json`, `c_hld.uml.json`, `c_hld-evidence.uml.json`, `c_hld-fanout.uml.json`,
`e_hld.archimate.json`) to 11 artefact files and 5 process artefacts under
`docs/architecture/blog-programme/`.

## Coverage

All 18 declared outputs map to a document in this folder. The companion package covers the
model-backed architecture register. This register asserts no work-package acceptance: the four work
packages (anchors #3879–#3882) were open in the A3 plan and on the live record on 2026-12-30.
