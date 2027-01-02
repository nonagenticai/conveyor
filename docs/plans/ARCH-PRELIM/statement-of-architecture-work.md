---
document: ARCH-PRELIM/statement-of-architecture-work
version: 1
status: draft
project: ARCH-PRELIM
category: statement-of-architecture-work
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: A
plateau: psa
---

# ARCH-PRELIM — Statement of Architecture Work

The live record carries two `statement_of_architecture_work` contracts for ARCH-PRELIM (read
2026-12-29 via `architecture.contracts_list`):

- **Live, approved, phase A, version 2:** `01a2ab51-01d4-7076-9b2f-655f40470ccb`, approval
  `01a2ab51-1bfd-7066-8479-e257f7747be4`, approved 2026-12-25T03:49:11.880562Z by
  `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`.
- **Draft, phase preliminary, version 1:** `01a2b65a-bcfe-75d6-95a9-64e409ee9872`, no approval,
  `status: draft`.

This document records the live approved phase-A body. No approval beyond that live row is
claimed.

## Assignment

"Phase-A assignment for the conveyor programme's own architecture capability: the #3100 decision
package (owner-signed 2026-12-19) and the 14 canonical delivery units; the Statement of
Architecture Work records the assignment, scope, responsibilities and acceptance criteria."
(`assignment` in contract `01a2ab51-01d4-7076-9b2f-655f40470ccb` body.)

## Scope

**In** (contract `scope.in`):

- Principle catalogue PF-1 v5 in one fresh namespace, carried by
  `architecture_artifact(type='principles_catalog')` with SPEC_V2 §3 as a checked projection.
- Capability catalogue C-01…C-22 (22 defined, 21 active; C-11 DEFERRED), value streams
  VS-01…VS-03 with stages ST-01…ST-14, courses of action COA-01…COA-07.
- Data architecture: one `models.*` Motivation/Strategy graph; typed rows authoritative and bound
  by `trace_link` (END_TYPES 19 incl. `architecture_contract`; trace meta column added by
  migration `0233_trace_link_meta.sql`); `architecture_artifact` as the ADM deliverable layer.
- 14 canonical delivery units in waves 1–4; parallel programme tracks PT-1 and PT-2.

**Out** (contract `scope.out`):

- No new per-kind Motivation/Strategy tables; no second capability or value-stream store; no new
  tables at all.
- Profile expansion is profile-scoped legality only — no full ArchiMate 3.2 certification or full
  TOGAF conformance claim.
- C-11 Sales is DEFERRED and not seeded active until M3 opens.
- TOGAF's own standard evolution is out of scope — expected scope, not a gap.

## Deliverables

- The #3100 decision package: `ARCHITECTURE-VISION.md`, `DECISION-REGISTER.md`, `UNITS.md`,
  `TRACEABILITY.md`, `GLOSSARY.md`, `00-decisions/01–03` and `05-model`.
- PF-1 v5 snapshot `docs/architecture/principles/catalogue.v5.json`; capability rows and domains;
  published model core (C-U9); bindings and mirror (C-U6); ADM phase content
  `05-model/ADM-PHASES.md`.

## Responsibilities (contract `responsibilities`)

| Role | Responsibility |
|---|---|
| Programme owner / sponsoring group / SRO (SH-01) | accountable for coherent capability and benefits; authorises mandate, brief and tranches; signs the decision record and adoption date |
| Architecture Board (SH-03) | approves the principles catalogue, contracts, compliance and waivers; cannot approve a gate it requested |
| programme architect (SH-04) | prepares artefacts and the contract; never signs its own contract; `contracts_approve` is performed by a distinct approver |
| BCM (SH-02) | owns the benefit profile, measurement and realisation transition |
| Programme governance seats (SH-04) | planning and reporting, unit and traceability |
| Delivery teams and agent sessions (SH-05) | implementers bound via `job_binding`; claim units as issues/lanes |
| Operations / on-call (SH-07) | incident, runbook, postmortem and andon; release gate |

## Acceptance criteria (contract `acceptance_criteria`, 8)

1. One principle catalogue; SPEC_V2 §3 projection matches the snapshot.
2. 21 active capability rows, 22 defined, 7 default domains; C-11 excluded.
3. Published model core COA-01…COA-07, VS-01…VS-03 with ST-01…ST-14, 21 active capability
   elements, Motivation spine; `models.validate` 0 errors; `content_hash` returned.
4. All 21 active capability rows and 3 SAFe value-stream rows bound; zero unbound reported;
   mirror hash equals the published revision.
5. Stale or unpublished model binding refused at artefact create and phase advance.
6. Strict `campaign.create` refuses a missing, foreign or unpublished COA; `campaign.get|list`
   derived counts.
7. `benefits.trace` returns the full path or states unlinked; no storage on read.
8. Each mandatory phase artefact and contract resolves per the seeded artifact_type standard and
   adm_profile; a phase advances only on approved artefacts and a live contract.

## Contract record and versioning

The approved body is immutable; a scope change is a new version with a dated version note and its
change reference. The draft preliminary SoAW `01a2b65a-bcfe-75d6-95a9-64e409ee9872` declares the
mandatory artefacts `principle_derivation`, `principle_realization`, `principles_catalog`, the
boundary "capability-level delivery of C-02 … owns no application-service, component, interface or
data subject", and `compliance_gate.status: pending-baseline (A4)`. It is not approved.

## Closed state (2026-12-29)

The project closed on 2026-12-29: the Phase-G compliance review
`01a2bbb7-8237-7d5c-8594-82248cb1e536` (level consistent) is recorded, the scope baseline
`01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` is approved (snapshot frozen), the closure gate
`01a2c0b2-0a47-725c-8c38-21c14ad281fe` is approved and `projects.close` approval
`01a2c0b2-2eab-70d7-b53a-7236cce8060b` was executed; status `closed`, version 6,
`measured_status: built`. Work-package anchors #3871 and #3872 were discharged (6 work packages
accepted; deliverable `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` accepted). The re-probed receipt
remains red on the programme-wide standards-audit packages (product, artefact-standard 24,
rework 9, gate, closed-on-red).

## Links

- Register: `docs/plans/ARCH-PRELIM/artifact-register.md`
- Delivery contract: `docs/plans/ARCH-PRELIM/delivery-contract.md`
- Governance baseline: `docs/plans/architecture/preliminary/governance-baseline.md`
