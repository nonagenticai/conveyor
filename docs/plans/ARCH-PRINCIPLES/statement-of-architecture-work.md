---
document: ARCH-PRINCIPLES/statement-of-architecture-work
version: 1
status: draft
project: ARCH-PRINCIPLES
category: statement-of-architecture-work
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Statement of Architecture Work

> Closed state (2026-12-29). The live contract is the approved delivery contract
> `01a2bdcf-21a3-783b-9ab5-6234bb79332d` (v2, declaring `architecture.*` enacting actions),
> approved by the Architecture Board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f` and
> reviewed in the Phase-G compliance review `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level
> consistent). The `statement_of_architecture_work` row
> `01a2b65a-cf52-71c9-8c50-31e84489f43a` (`kind=statement_of_architecture_work`, phase
> `preliminary`, version 1) remains a draft row.

## Assignment

The Architecture Board assigns the ARCH-PRINCIPLES project — "PF-1 v5 principles & citation truth"
— to deliver capability **C-19 Architecture governance and compliance** at ADM phase
**preliminary**, plateau **psa**, for requirements **RQ-04** and **RQ-06**. The contract request's
purpose reads: "ARCH-PRINCIPLES — PF-1 v5 principles & citation truth — delivers the Architecture
governance and compliance capability (C-19); gate: not recorded in seed"; its scope is
"capability-level delivery of C-19 (Architecture governance and compliance); owns no
application-service, component, interface or data subject".

## Scope

**In:** the PF-1 v5 principles catalogue `01a29265-dc42-7a32-9421-fda93f18518e` (AP-01…AP-33), the
hash-bound snapshot `docs/architecture/principles/catalogue.v5.json`, the checked
`docs/SPEC_V2.md` §3 projection and the `check-principles.py` citation lint; the
`principle_derivation` and `principle_realization` artefacts; the derivation/realization refresh,
phase-gate refusal and evidence truth; the compliance-review citation refactor (R-03); dual
control on gates (RQ-06) and trace links (RQ-04).

**Out, deliberately:** no second principles catalogue; no edit of a superseded artefact; no waiver
for a compliance review citing a retired principle id; no application-service, component,
interface or data subject; no private infrastructure in a published output.

## Responsibilities

| Role | Responsibility |
|---|---|
| Architecture Board | reviews this set; records the compliance level; approves the contract |
| programme-architect | owns the architecture set, the artefact register and the contract; never signs its own contract |
| programme-manager | owns the WBS, baseline, registers, issue queue, evidence and closure review |
| pmo-lead | owns change control and the project registers |
| business-analyst | owns the brief, inception and BDD pack |
| delivery sessions (WP0–WP2) | own their work package's files and acceptance; work in their anchor's branch |

## Deliverables

The 18 declared outputs (from the contract request `body.declared_outputs` and the A3 plan) map to
the pack documents in `docs/plans/ARCH-PRINCIPLES/artifact-register.md`. Mandatory standard
artefacts for preliminary / psa (`body.mandatory_artefacts`): `principles_catalog`,
`principle_derivation`, `principle_realization`.

## Acceptance

**Project gate** (`acceptance/programme/ARCH-PRINCIPLES.toml`): "PF-1 v5 is the adopted principles
catalogue (AP-01…AP-33) with a derivation and a realization for every principle, and a gate cannot
be decided by the principal that requested it". Four behavioural scenarios:

- `ARCHPRINCIPLES.1` — the adopted principles catalogue is PF-1 v5 (AP-01…AP-33); snapshot, SPEC §3 and the artefact agree.
- `ARCHPRINCIPLES.2` — every AP-01…AP-33 entry has a derivation edge and an existing realization path.
- `ARCHPRINCIPLES.3` — dual control: a distinct approver decides the artefact gate the requester opened.
- `ARCHPRINCIPLES.4` — a model element carries a validated trace link to the operational record it governs.

**Phase-G compliance review.** Read against the live delivery contract
`01a2bdcf-21a3-783b-9ab5-6234bb79332d`, not this statement. The review
`01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` is recorded (level consistent); the draft contract
request's `compliance_gate` is `{artefact: compliance_review, gate: null, phase: g, status:
"pending-baseline (A4)"}`.

## Constraints and assumptions

- The snapshot is hash-bound; SPEC §3 is a checked projection and `check-principles.py` refuses divergence.
- Approved artefacts are immutable; supersede, never edit in place.
- No local Rust compile: `preflight.yml` / CI is the compile and test verdict.
- The live contract's `requested_by` is `01a1cf1e-09dd-7580-99cc-de395f3e86cc`; the approver must
  be distinct from the requester (`architecture.contracts_approve`).

## Contract

This document is the Phase-A Statement of Architecture Work. The live contract is the approved
delivery contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d` (Board decision
`01a2bdcf-30ed-7617-aebc-db19fd78ed1f`); the `statement_of_architecture_work` row
`01a2b65a-cf52-71c9-8c50-31e84489f43a` remains a draft row. The project closed on 2026-12-29
(version 6, `measured_status: built`).

## Versioning

The approved body is immutable. A scope change is a new version with a dated version note and its
change reference; a change below that level is a decision against the project baseline, recorded
in `change-control.md`.

## Links

- Register: `docs/plans/ARCH-PRINCIPLES/artifact-register.md`
- Brief: `docs/plans/ARCH-PRINCIPLES/project-brief.md`
- Design: `docs/plans/ARCH-PRINCIPLES/architecture-design.md`
- Contract request: `01a2b65a-cf52-71c9-8c50-31e84489f43a`
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Work-package anchors: #3873, #3874, #3875 (discharged 2026-12-29)
