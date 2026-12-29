---
document: CONTENT/artifact-register
version: 1
status: draft
project: CONTENT
category: artifact-register
owner: solution-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: catalog
phase: a
plateau: psa
---

# CONTENT — Content production — Artefact register

The typed catalogue of the CONTENT project set. The live record is `development_projects`
`01a289d0-b16c-77b5-adc0-faad7e8b5ead`, status `active`, version 2, tranche 0, ADM phase
a. Its 18 declared outputs (`docs/plans/architecture/a3-remediation-plan.json`,
project key `CONTENT`) are catalogued below in the plan's order. Every row is draft version 1 in this
pack unless a live artefact is named.

## Declared outputs

| Output | Pack document | Register row |
|---|---|---|
| project-brief | `docs/plans/CONTENT/project-brief.md` | CONTENT-A0 |
| inception-analysis | `docs/plans/CONTENT/inception-analysis.md` | CONTENT-A1 |
| architecture-analysis | `docs/plans/CONTENT/architecture-analysis.md` | CONTENT-A2 |
| architecture-design | `docs/plans/CONTENT/architecture-design.md` | CONTENT-A3 |
| architecture-artifact | this file; register package below | CONTENT-A4 |
| statement-of-architecture-work | `docs/plans/CONTENT/statement-of-architecture-work.md` | CONTENT-A5 |
| delivery-contract | `docs/plans/CONTENT/delivery-contract.md` | CONTENT-A6 |
| compliance-review | `docs/plans/CONTENT/compliance-review.md` | CONTENT-A7 |
| project-wbs | `docs/plans/CONTENT/project-wbs-baseline-registers.md` | CONTENT-A8 |
| project-baseline | `docs/plans/CONTENT/project-wbs-baseline-registers.md` | CONTENT-A9 |
| project-registers | `docs/plans/CONTENT/project-wbs-baseline-registers.md` | CONTENT-A10 |
| change-control | `docs/plans/CONTENT/change-control.md` | CONTENT-A11 |
| user-stories | `docs/plans/CONTENT/user-stories.md` | CONTENT-A12 |
| acceptance-criteria | `docs/plans/CONTENT/acceptance-criteria.md` | CONTENT-A13 |
| definition-of-ready | `docs/plans/CONTENT/definition-of-ready.md` | CONTENT-A14 |
| definition-of-done | `docs/plans/CONTENT/definition-of-done.md` | CONTENT-A15 |
| evidence | `docs/plans/CONTENT/evidence.md` | CONTENT-A16 |
| closure-review | `docs/plans/CONTENT/closure-review.md` | CONTENT-A17 |

## Live typed architecture artefacts (read 2026-12-28)

`architecture.artifacts_list` returns 0 typed artefact rows for CONTENT: none has been approved or
recorded on the live record.

The companion package `docs/architecture/content/manifest.json` (`model-artefacts/v1`) binds 8
models (`models/a_psa.archimate.json`, `b_hld.archimate.json`, `b_hld.uml.json`,
`c_hld-flow.uml.json`, `c_hld-model.uml.json`, `c_hld.archimate.json`, `c_hld.uml.json`,
`e_hld.archimate.json`) to 11 artefact files (solution concept, business capability map, business
use case, application communication, application use case, logical data, process/application
realization, class, sequence, project context and benefits diagrams) and 4 BPMN processes
(`content-page-production`, `content-review-correction`, `content-newsletter-issue`,
`content-video-input-pack`).

## Coverage

All 18 declared outputs map to a document in this folder. The mandatory artefacts
(`driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map`) are open
on the live record; no approved scope baseline, contract approval or compliance review is
asserted here — those are the open work-package anchors #3896–#3898.
