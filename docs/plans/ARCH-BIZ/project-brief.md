---
document: ARCH-BIZ/project-brief
version: 1
status: draft
project: ARCH-BIZ
category: project-brief
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: definition
artifact_kind: project-brief
---

# ARCH-BIZ — Phase B business layer, strategy artefacts & live ADM gate: project brief

## Outcome

ARCH-BIZ delivers the **C-02 Enterprise architecture design (ADM)** capability at ADM phase **b**,
plateau **hld**: the Phase B business layer and the adopted strategy artefacts are authored, the
live ADM phase gate and Preliminary approval govern the programme's architecture-governed
projects, and the four T9 board-and-contracts P1 findings are delivered by one open unit
(`docs/plans/architecture/a3-remediation-plan.json`, project key `ARCH-BIZ`;
`docs/plans/architecture/capability-model.md:81`).

## Business problem

The live project row's `problem_statement` (read back from `projects.get`) records that the Phase B
business layer, adopted strategy artefacts and ADM phase gate are not yet authored or enforced on
the live programme record, and T9 closure findings remain unowned. Its `desired_outcome`: the
Phase B business layer and adopted strategy artefacts are authored; the live ADM gate and
Preliminary approval govern the programme's architecture projects; the four T9 board and contracts
P1 findings are delivered by one open unit.

## Boundary

Capability-level delivery of C-02 (Enterprise architecture design (ADM)); the project owns no
application-service, component, interface or data subject (draft architecture contract
`01a2b65a-76f8-77e2-9f3b-baf83ce988de`, `boundary`). The mandatory artefact for phase b / plateau
hld is `business_capability_map`; the requirement is `RQ-02` ("Typed ADM artefacts and phase gates
(D63)", `docs/design/data/architecture.json`).

## Scope

**In (live WBS, read back through `wbs.list`, 18 nodes, 7 work packages accepted):**

- M1 — Phase B business layer and strategy artefacts authored: P5.M1.1 (#3111), P5.M1.2 (#3115),
  P5.M1.3 (#3116), P5.M1.4 (#3119), P5.M1.5 (#3121).
- M2 — Live ADM gate enforced and T9 closure findings delivered: P5.M2.1 (#3137), P5.M2.2 (#3067).
- The A3 re-baseline WBS skeleton: phase `59f549e5-7606-5c3d-9bcf-d884dc2eec9f`, phase
  `bd0604d3-d42c-5fb9-8893-121f7238413d`, work packages `b9e20b7d-9223-5649-b4a8-8c8900d7ae4c`
  (anchor #3861) and `e2e77d57-d61a-5f8a-be49-a5b4089644d4` (anchor #3862), and deliverable
  `8bb5c342-a2f2-5377-94b0-af1670f53d2f` carrying the 18 declared outputs.

**Out:** no application-service, component, interface or data subject; no work outside RQ-02.

## Governance

Live `development_projects` row `01a29282-a9f9-7212-8798-0311e8be4fc7`, key `ARCH-BIZ`, status
`closed`, version 6, `project_type_code` development, tranche 0, track architecture,
`measured_status` built; programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`, portfolio
`01a2377d-6a8b-7035-a6e1-2ffd1524c337`, owner `01a1cf1e-09dd-7580-99cc-de395f3e86cc`, board
`01a29282-aab7-7f01-a613-44711e60bc69`. Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`
(`plan_status` active). Owner decision OD-27 (2026-12-27) confirms the five ARCH-* projects in
tranche 0 (`docs/plans/architecture/owner-decisions-2026-12-27.md`).

## Declared outputs

The 18 declared outputs of the A3 plan: project-brief, inception-analysis, architecture-analysis,
architecture-design, architecture-artifact, statement-of-architecture-work, delivery-contract,
compliance-review, project-wbs, project-baseline, project-registers, change-control, user-stories,
acceptance-criteria, definition-of-ready, definition-of-done, evidence, closure-review. The
artefact register (`docs/plans/ARCH-BIZ/artifact-register.md`) maps each to a pack file.

## Stakeholders

Architecture Board and programme architect (C-02 capability, ADM gate); programme manager and PMO
lead (WBS, baseline, registers, change control); business analyst (brief, stories, acceptance
criteria); delivery sessions for the seven work packages; SRO and sponsoring group (closure).

## Closed state

The project closed on 2026-12-29 after the tranche-0 authorisation and the live closure chain:
approved scope baseline `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`, approved delivery contract
`01a2bdd2-ff8d-7d06-859c-d35fb3459b3f`, Phase-G compliance review
`01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` (consistent), 7 accepted work packages, accepted
deliverable `01a2c09b-2c72-7256-8787-7b512dfe6311`, closure gate
`01a2c0b0-15e6-7b8d-b8fa-241c895d5405` approved and `projects.close` approval
`01a2c0b0-454c-7395-9221-2226e241f4b0`; status `closed`, version 6, `measured_status: built`. The
re-probed receipt remains red on the programme-wide standards-audit packages (product,
artefact-standard, rework, gate, closed-on-red).
