---
document: ARCH-MODEL/project-wbs-baseline-registers
version: 1
status: draft
project: ARCH-MODEL
category: project-wbs
phase: A
plateau: PSA
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — WBS, scope baseline, registers and change control

This one document satisfies ARCH-MODEL-A9 (`project-wbs`), A10 (`project-baseline`) and A11
(`project-registers`); change control is `docs/plans/ARCH-MODEL/change-control.md` (A12). It
records facts read from the live record (2026-12-29) and the A3 plan in the closed state.

## 1. Status and authority

- **Project (live):** `01a29282-86e1-788b-8aaf-0b0dae1aa37d` — ARCH-MODEL, closed, version 6,
  tranche 0, ADM phase `a`, plateau `psa`, `measured_status: built`.
- **Plan:** `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` (`meta.plan`).
- **A3 re-baseline:** `docs/plans/architecture/a3-remediation-plan.json` (measured 2026-12-27;
  disposition `re-baselined`, tranche 17 → 0).
- **Owner decisions:** OD-27 (the five ARCH-* projects in tranche 0), OD-35 (Strategy contract
  folded into M8 / C-18) — `docs/plans/architecture/owner-decisions-2026-12-27.md`.

## 2. WBS — live record (`wbs.list`, closed 2026-12-29)

19 nodes; 9 phase nodes (preliminary, a, b, c, d, e, f, g, h), 3 milestones, 7 work packages; all
7 work packages accepted on 2026-12-29 and the deliverable `01a2c09d-82b3-74f6-8797-ed1927d6a7a9`
accepted with demo credit `01a2c09e-99b3-7b1e-ae6a-4350aa182f4e`.

| Node | Kind | id | Title |
|---|---|---|---|
| M1 | milestone | `01a29284-93c6-735c-b5cb-c2459e1dd554` | M1 — Model-backed ADM artefacts and trace bridge |
| P4.M1.1 | work_package | `01a29285-f697-74db-8ee7-ab502082c3df` | trace_link END_TYPES 10→18 and trace meta column (0233) (#3148) |
| P4.M1.2 | work_package | `01a29285-ffca-78c9-b9b5-2f20145c8c58` | model-backed ADM artefacts, phase-gate staleness and Board subject_kind=model (#3149) |
| M2 | milestone | `01a29284-aefa-78ec-bf45-0937b4422a88` | M2 — Programme Motivation/Strategy model core and benefit trace |
| P4.M2.1 | work_package | `01a29286-0896-7bee-9824-e7213c6365d2` | publish the programme Motivation/Strategy model core (#3151) |
| P4.M2.2 | work_package | `01a29286-111d-79d1-ac9c-b85a11a7746c` | benefits.trace read and benefit_link text-ref resolution (#3160) |
| M3 | milestone | `01a29284-cac9-70b7-a2ee-aef6ec089127` | M3 — Strategy skill, console and model binding |
| P4.M3.1 | work_package | `01a29286-19b2-78a6-a668-8caa5d7ac047` | strategy-architect skill, viewpoints and allowlist tests (#3162) |
| P4.M3.2 | work_package | `01a29286-225f-7b5a-8844-acd37b120b75` | console Motivation & Strategy tab, benefit rail and Playwright (#3163) |
| P4.M3.3 | work_package | `01a29286-2ad6-7b9b-9a90-900a405105ac` | bind published model to campaigns, benefits and strategy sets (#3164) |

Every milestone and work package is accepted (2026-12-29); the milestone acceptance criteria read
`met: true` and the closure chain recorded 7 WSJF updates, 7 work-package acceptances and the
accepted deliverable.

## 3. WBS — A3 re-baseline (`a3-remediation-plan.json`, 2026-12-27)

The A3 plan names a different WBS inventory for the project: 2 phases, 3 work packages and 1
deliverable. **These ids are not in the live `wbs.list` read** (checked 2026-12-28: 0 of 6 found).

| Node | Kind | id | Title / output |
|---|---|---|---|
| Phase | phase | `d900aeca-a176-5b57-b154-70248c9d98ce` | ARCH-MODEL — Architecture and contract (ADM a, psa) |
| WP0 | work_package | `d0cac381-d29d-5c8a-b1d8-5ec11fb91223` | architecture contract and scope baseline — output `architecture-design`, RQ-04; anchor #3868 |
| Phase | phase | `e5304885-9720-5ffa-818e-6d7fe66cd46a` | ARCH-MODEL — Delivery and closure |
| WP1 | work_package | `37224e68-b927-58c9-aa46-c726de7e23c8` | Requirements Catalog types and trace links (RQ-04) — output `project-brief`, RQ-04; anchor #3869 |
| WP2 | work_package | `14c49271-ff54-580b-bff4-5e7418191ee1` | Strategy claim evidence and person approval (M8) (RQ-12) — output `inception-analysis`, RQ-12; anchor #3870 |
| Deliverable | deliverable | `79198578-f2af-5831-a039-df8ef37feeb4` | carries all 18 declared outputs; requirements RQ-04, RQ-12 |

The three anchor issues #3868, #3869, #3870 were discharged on 2026-12-29; none has a `needs`
prerequisite in the A3 plan.

## 4. Scope baseline

**The scope baseline is approved** — `01a2bbb5-e770-776e-acc0-33ba7eff8c23`, snapshot frozen,
approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; schedule `01a2bbb5-fc48-796c-8353-45a651b88e70`,
cost `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e`; charter asset `01a2bbb5-b11d-7c4f-b062-f7bb9ec28667`;
closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` approved. The closure change is
`01a2c08e-31a9-7075-a799-256d3264855f` (approved 2026-12-29).

| Baseline | id | approved_by | taken_at |
|---|---|---|---|
| scope | `01a2bbb5-e770-776e-acc0-33ba7eff8c23` | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | snapshot frozen |
| schedule | `01a2bbb5-fc48-796c-8353-45a651b88e70` | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | snapshot frozen |
| cost | `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e` | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | snapshot frozen |

The `ARCH-MODEL-baseline` check reads the approved baseline row
`01a2bbb5-e770-776e-acc0-33ba7eff8c23`.

**Scope:** capability-level delivery of C-18 (Strategy and motivation modelling) at ADM phase `a` /
plateau `psa`; mandatory artefacts driver_goal_objective, requirements_catalog, solution_concept,
stakeholder_map; requirements RQ-04 and RQ-12; no application-service, component, interface or
data subject; no benefits recorded.

A re-baseline needs an approved change request citing the current baseline (`change_id`).

## 5. Registers

### 5.1 Risk register

| ID | Risk | Owner | Control | Status |
|---|---|---|---|---|
| R-ARCHMODEL-1 | No approved scope baseline; the project cannot close | programme-manager | resolved — baseline `01a2bbb5-e770-776e-acc0-33ba7eff8c23` approved; project closed | Closed |
| R-ARCHMODEL-2 | No approved delivery contract; the Phase-G review has no subject | programme-architect | resolved — contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344` approved; review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` recorded | Closed |
| R-ARCHMODEL-3 | Zero approved `architecture_artifact` rows for the 4 mandatory types | programme-architect | resolved — 4 profile artefacts approved in the closure chain | Closed |
| R-ARCHMODEL-4 | Two WBS inventories (live 19 nodes vs A3 6 nodes) are not reconciled | programme-manager | recorded in this document; not reconciled | Open |
| R-ARCHMODEL-5 | Offline harnesses only: `models.validate` / `models.publish` live results are live-pending | programme-architect | harness headers record the limit; live act recorded separately | Open |
| R-ARCHMODEL-6 | Programme-wide standards-audit packages open (product, artefact-standard 8, rework 10) | programme-manager | recorded in `docs/evidence/rework/ARCH-MODEL.json` | Open |

### 5.2 Assumption register

| ID | Assumption | If false |
|---|---|---|
| A-ARCHMODEL-1 | The A3 re-baseline WBS is the delivery WBS for tranche 0 | the live buildout WBS governs; re-baseline by change request |
| A-ARCHMODEL-2 | The programme model mirror `docs/architecture/programme/manifest.json` stays the content-hash reference | the binding scenario ARCHMODEL.2 is re-measured |
| A-ARCHMODEL-3 | The live project row stays closed at tranche 0 | this baseline lapses |
| A-ARCHMODEL-4 | The 18 declared outputs stay as listed in the contract body | a change request amends the baseline |

### 5.3 Dependency register

| ID | Dependency | What the project consumes | Affected nodes |
|---|---|---|---|
| D-ARCHMODEL-1 | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` | canonical units C-U2 … C-U9 and the critical path | WP0–WP2 |
| D-ARCHMODEL-2 | capability C-18 (`capability-model.md` §2) | capability definition and maturity 4 — managed | all |
| D-ARCHMODEL-3 | requirements RQ-04, RQ-12 (`a2-trace-matrix.json`) | the requirement rows and objectives GO-01, GO-09 | WP1, WP2 |
| D-ARCHMODEL-4 | programme model mirror (`docs/architecture/programme/manifest.json`) | published model content hash and counts | ARCHMODEL.2, ARCHMODEL.4 |
| D-ARCHMODEL-5 | migrations 0233 and 0281 | trace meta column and join anchors | ARCHMODEL.3, ARCHMODEL.6 |
| D-ARCHMODEL-6 | owner decisions OD-27, OD-35 (2026-12-27) | tranche 0 placement; Strategy contract folded into M8 / C-18 | all |

## 6. Links

- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Trace matrix: `docs/plans/architecture/a2-trace-matrix.json`
- Capability model: `docs/plans/architecture/capability-model.md`
- Anchors: #3868, #3869, #3870
- Change control: `docs/plans/ARCH-MODEL/change-control.md`
