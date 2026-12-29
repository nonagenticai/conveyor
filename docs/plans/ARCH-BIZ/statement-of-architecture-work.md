---
document: ARCH-BIZ/statement-of-architecture-work
version: 1
status: draft
project: ARCH-BIZ
category: statement-of-architecture-work
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: b
plateau: hld
---

# ARCH-BIZ — Statement of Architecture Work

> Closed state (2026-12-29). The live contract is the approved delivery contract
> `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` (v2, declaring `architecture.*` enacting actions),
> approved by the Architecture Board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` and reviewed
> in the Phase-G compliance review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` (level consistent). The
> earlier draft `statement_of_architecture_work` `01a2b65a-76f8-77e2-9f3b-baf83ce988de`
> (phase_code `b`, v1) is not the live contract. The project board is
> `01a29282-aab7-7f01-a613-44711e60bc69`.

## Assignment

The Architecture Board assigns ARCH-BIZ — "Phase B business layer, strategy artefacts & live ADM
gate" — to deliver capability **C-02 Enterprise architecture design (ADM)** at ADM phase **b**,
plateau **hld**, for the conveyor programme (`01a1d039-0d24-7d16-ae52-4841e96ccfac`, tranche 0).
The live project row is `01a29282-a9f9-7212-8798-0311e8be4fc7`, closed, version 6,
`measured_status: built`. The plan is `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`;
the re-baseline is `docs/plans/architecture/a3-remediation-plan.json`.

## Scope

**In:** capability-level delivery of C-02; the mandatory artefact `business_capability_map`; the
18 declared outputs; requirement RQ-02 (Typed ADM artefacts and phase gates, D63); the seven live
WBS work packages P5.M1.1–P5.M1.5, P5.M2.1 and P5.M2.2.

**Out:** no application-service, component, interface or data subject; no change to the ADM
profile or the programme record outside the governed actions.

## Architecture orientation

- **Phase A (Preliminary / architecture analysis).** The project brief, inception analysis and
  architecture analysis of the C-02 capability.
- **Phase B / HLD (this statement).** The business layer catalogues, capability × stage matrix,
  RACI and bound views; the strategy artefacts, OUT catalogue and KPI views; the capability
  catalogue served from the database; the typed ADM artefacts and phase gate (D63).
- **Phases C–F.** Typed artefacts for data, application and technology; the Phase D technology
  baseline/target and technology_standards catalogue (ARCHBIZ.4); the Phase F implementation and
  migration plan `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8`.
- **Phase G.** The compliance review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` records one verdict
  (level consistent) against the live delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f`
  (see `compliance-review.md`).

## Responsibilities

| Role | Responsibility |
|---|---|
| Architecture Board | reviews the set; records one compliance level; approves the contract when the T9 repository is used |
| programme-architect | owns the architecture set, the artefact register and the contract |
| programme-manager | owns the WBS, baseline, registers and evidence |
| PMO lead | owns change control and the registers |
| business-analyst | owns the brief, analysis inception, user stories and acceptance criteria |
| delivery sessions | own the seven work packages and their acceptance scenarios |

## Deliverables

The 18 declared outputs map to the pack documents in `docs/plans/ARCH-BIZ/artifact-register.md`:
project-brief, inception-analysis, architecture-analysis, architecture-design, architecture-artifact,
statement-of-architecture-work (this file), delivery-contract, compliance-review, project-wbs,
project-baseline, project-registers, change-control, user-stories, acceptance-criteria,
definition-of-ready, definition-of-done, evidence, closure-review.

## Acceptance

The acceptance manifest `acceptance/programme/ARCH-BIZ.toml` binds four behavioural scenarios:
ARCHBIZ.1 (business layer catalogue and matrix agree with the Phase B model), ARCHBIZ.2 (a draft or
stale model binding is refused and writes no row), ARCHBIZ.3 (capability catalogue and domain
vocabulary served from the database), ARCHBIZ.4 (ADM phase coverage: Phase D technology
baseline/target and technology_standards catalogue). Each runs
`bash scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`. The gate reads: the Phase B
business layer is catalogued and bound to the Phase B model, the capability catalogue is served
from the database, the companion architecture artefacts bind their published models, and the ADM
phase coverage carries the Phase D technology baseline, target and standards.

## Contract and versioning

When the T9 repository is used, `architecture.contracts_request` records this statement,
`architecture.board_decide` records the Board decision, and `architecture.contracts_approve` is
performed by a distinct approver. The live contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` is
approved by Board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801`; the closure change is
`01a2c08d-f27c-7871-ac5f-66c5811291cf`. The approved body is immutable; a scope change is a new
version with a dated note and a change reference (`change-control.md`).
