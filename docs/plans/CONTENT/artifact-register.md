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
`01a289d0-b16c-77b5-adc0-faad7e8b5ead`, status `active`, version 3, tranche 0, ADM phase
a (read 2026-12-30). Its 18 declared outputs (`docs/plans/architecture/a3-remediation-plan.json`,
project key `CONTENT`) are catalogued below. Every row is draft version 1 in this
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

## Live typed architecture artefacts (read 2026-12-30)

`architecture.artifacts_list` returns 4 rows for CONTENT, all approved on 2026-12-29, phase a, plateau
psa. They are the four mandatory artefacts:

- driver goal objective (catalog) `01a2c251-8c5a-795c-8b3c-02ea6008964d`
- requirements catalog (catalog) `01a2c251-9c38-7675-a3f7-27632dea9971`
- solution concept (diagram) `01a2c251-b35e-7ba4-aeab-c1f8f7ec4697`
- stakeholder map (matrix) `01a2c251-c32e-702e-a27c-1a8454bdac3b`

The companion package `docs/architecture/content/manifest.json` (`model-artefacts/v1`) binds 8
models (`models/a_psa.archimate.json`, `b_hld.archimate.json`, `b_hld.uml.json`,
`c_hld-flow.uml.json`, `c_hld-model.uml.json`, `c_hld.archimate.json`, `c_hld.uml.json`,
`e_hld.archimate.json`) to 11 artefact files (solution concept, business capability map, business
use case, application communication, application use case, logical data, process/application
realization, class, sequence, project context and benefits diagrams) and 4 BPMN processes
(`content-page-production`, `content-review-correction`, `content-newsletter-issue`,
`content-video-input-pack`).

## Coverage

All 18 declared outputs map to a document in this folder. This register asserts no work-package
acceptance: the three work packages (anchors #3896–#3898) were open in the A3 plan and on the live
record on 2026-12-30.
