---
document: ARCH-DATA/statement-of-architecture-work
version: 1
status: prepared
project: ARCH-DATA
category: statement-of-architecture-work
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: C
plateau: HLD
---

# ARCH-DATA — Statement of Architecture Work

> **Approved (2026-12-29).** The live contract is the approved delivery contract
> `01a2bdce-8687-7886-86ef-08d6220d688d` (v2, declaring `architecture.*` enacting actions),
> approved by the Architecture Board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f` and
> reviewed in the Phase-G compliance review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level
> consistent). The earlier `statement_of_architecture_work` row
> `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` (version 1, `status: draft`, `phase_code: c`) remains a
> draft row.

## Assignment

The Architecture Board assigns ARCH-DATA — "Capability catalogue, data truth & portfolio" — to
deliver the **C-22 Data architecture and ownership** capability at ADM phase c / plateau hld for
requirements **CON-05, CON-07, RQ-10, RQ-14** (live project row
`01a29282-637c-76e6-8ce2-c2f8c39a71f4`, status `closed`, version 6, tranche 0, `measured_status:
built`). The assignment authorises the architecture work of the A3 re-baselined plan
(`docs/plans/architecture/a3-remediation-plan.json`, disposition `re-baselined`) and the plan of
record `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`.

The live contract's `purpose` reads: "ARCH-DATA — Capability catalogue, data truth & portfolio —
delivers the Data architecture and ownership capability (C-22); gate: not recorded in seed". Its
`scope` is "capability-level delivery of C-22 (Data architecture and ownership); owns no
application-service, component, interface or data subject".

## Scope

**In:** the full-scope data architecture review and roadmap; the capability catalogue and 9→7
domain vocabulary; the database-is-the-truth refactor; strategy/campaign join anchors and strict
`campaign.create`; retirement of `business_capability`; tenant provisioning (tenant, first user,
one-time licence token); governance rows and coverage read model; structural tenant isolation; the
mandatory Phase-C `data_entity_catalog`.

**Out, deliberately:** application-service, component, interface and data-subject ownership; a
second store; replacement of the record database; private infrastructure changes.

## Mandatory artefacts

The A3 contract profile records `mandatory_artefacts: ["data_entity_catalog"]` at c/hld and
`compliance_gate: {artefact: compliance_review, gate: null, phase: g, status: "pending-baseline
(A4)"}`. The live approved catalog row is `01a2ab4b-8eed-7063-910e-c3a939ed7148`; the three
approved diagrams are `01a2ab4b-27c4-7afa-960a-12ba0952b854`,
`01a2ab4a-be73-7b34-a93d-b22f40e467ea` and `01a2ab4a-5699-7fa4-8dfc-f8917ac20810`.

## Responsibilities

| Role | Responsibility |
|---|---|
| Architecture Board | reviews this statement; approved the contract (`01a2bdce-948c-74ac-b72a-ee6975a8f48f`); recorded the Phase-G compliance level (`01a2bdce-bfbb-7091-8a3b-33a792a6b840`, consistent) |
| programme-architect | owns the architecture set, the register and the contract; never signs its own contract |
| programme-manager | owns the WBS, baseline, registers, issue queue and closure review |
| PMO lead | owns change control and the project registers |
| business-analyst | owns the brief, inception and the BDD set |
| data owners and stewards | own the catalogue, classification and retention rows |

Separation of duties holds: the role that builds a gate's subject never certifies it.

## Architecture orientation

Phase C / HLD: the data entity/data component catalogue, the conceptual, logical and dissemination
data views, the governance rows, and the structural tenancy boundary. The Phase-G compliance
review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` reads the approved delivery contract
`01a2bdce-8687-7886-86ef-08d6220d688d`.

## Closed acts (2026-12-29)

- Delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d` approved by Board decision
  `01a2bdce-948c-74ac-b72a-ee6975a8f48f`.
- Phase-G compliance review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` recorded (level consistent).
- Scope baseline `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` approved, snapshot frozen.
- The five work packages tracked as #3863–#3867 accepted; closure gate
  `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved; `projects.close` approval
  `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00` executed; project closed (version 6,
  `measured_status: built`).
