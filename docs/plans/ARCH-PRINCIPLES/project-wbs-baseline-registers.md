---
document: ARCH-PRINCIPLES/project-wbs-baseline-registers
version: 1
status: draft
project: ARCH-PRINCIPLES
category: project-wbs
phase: Preliminary
plateau: definition
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — WBS, scope baseline and registers

> This document satisfies the `project-wbs`, `project-baseline` and `project-registers` outputs of
> the ARCH-PRINCIPLES project. The facts are read from the live record (`wbs.list`, `pm.get`,
> `baselines.list`) and the A3 plan (`docs/plans/architecture/a3-remediation-plan.json`) in the
> closed state of 2026-12-29.

## 1. Status and authority

- **Plan.** `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` (project meta `plan`,
  `plan_status: active`); A3 remediation plan key `ARCH-PRINCIPLES`
  (`docs/plans/architecture/a3-remediation-plan.json`).
- **Live project record.** `development_projects` `01a29282-42d1-725f-b781-b520b50b6b6b`, key
  `ARCH-PRINCIPLES`, status `closed`, version 6, tranche 0, ADM phase `preliminary`,
  `measured_status` `built`, capability C-19, requirements RQ-04 and RQ-06.
- **Baseline state.** Scope baseline `01a2bbb7-fc26-7930-a601-bf5c3e547851` approved (snapshot
  frozen); schedule `01a2bbb8-100b-7bf0-a9d0-9c427a59b3cf`, cost
  `01a2bbb8-2512-7cf4-a91c-627c2bb6b697`; charter asset `01a2bbb7-c28a-7424-8506-02f34b1adbff`;
  closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved.

## 2. WBS — live record (`wbs.list`, 14 nodes, 3 work packages accepted)

| Node | Kind | Title |
|---|---|---|
| `01a2b631-49f6-7851-80f3-52dc5c21b38b` | phase | Phase preliminary |
| `01a2b631-4a10-7a5c-9b23-d438cc386f54` | phase | Phase a |
| `01a2b631-4a2c-7375-942b-e64780138524` | phase | Phase b |
| `01a2b631-4b2b-7346-9c2e-4156e5a2bf31` | phase | Phase c |
| `01a2b631-4b44-744e-8efe-73fc0068a855` | phase | Phase d |
| `01a2b631-4b5d-757b-81f6-22e83fb1c85d` | phase | Phase e |
| `01a2b631-4b76-7650-971a-3bada08f41f9` | phase | Phase f |
| `01a2b631-4b8f-7fff-b3f2-07e578885551` | phase | Phase g |
| `01a2b631-4ba9-7017-a1aa-f5083e6adabb` | phase | Phase h |
| `01a29284-23ea-73f0-97d5-99ac2b445fc8` | milestone | M1 — PF-1 v5 published and citations re-keyed (#3146, #3120) |
| `01a29284-3f91-7ee5-8902-30498a255185` | milestone | M2 — Derivation, realization and evidence truth (#3161) |
| `01a29285-a3a2-75b5-9ef4-319f28a55b44` | work_package | P2.M1.1 — P-U1 re-author PF-1 v5 principles catalogue (AP-01…AP-33) with repo re-key (#3146, absorbs #3158) |
| `01a29285-ba79-71f6-bf67-2b16f1f39799` | work_package | P2.M2.1 — P-U3 derivation/realization refresh, phase-gate refusal and evidence truth (#3161) |
| `01a29285-aed5-7357-bf53-3bd7321e4864` | work_package | P2.M1.2 — refactor compliance reviews that cite old P# IDs (R-03) (#3120) |

All three work packages were accepted on 2026-12-29 and the deliverable
`01a2c09e-3016-7a6e-9997-5e5af66c1107` is accepted with demo credit
`01a2c09e-cdc4-7ea3-9c23-6a822fb3fdfa`. The WSJF inputs were recorded on the WBS (14 updates);
the `ARCH-PRINCIPLES-wsjf` check passes.

## 3. WBS — A3 plan nodes (`a3-remediation-plan.json`, key `ARCH-PRINCIPLES`)

| Node | Kind | Title | Parent |
|---|---|---|---|
| `04b4bf49-9433-5c91-bc3f-3ad9f1d437ee` | phase | Architecture and contract (ADM preliminary, psa) | — |
| `d08722ba-dcde-5762-b926-3fe51080a943` | phase | Delivery and closure | — |
| `71698e8a-99bd-5a04-bd9b-f84d7def3e99` | work_package | architecture contract and scope baseline | `04b4bf49-…` |
| `3c1bb130-52d0-52fc-949e-c2232956ec78` | work_package | Requirements Catalog types and trace links (RQ-04) | `d08722ba-…` |
| `1676f572-7613-55ae-8a13-6ee9cf522c5a` | work_package | Dual control on gates (RQ-06) | `d08722ba-…` |
| `39642203-164f-5576-a858-63353598c1b3` | deliverable | declared outputs and accepted evidence | `d08722ba-…` |

The three work packages were discharged on 2026-12-29 (anchors #3873, #3874 and #3875).

## 4. Scope baseline (approved 2026-12-29)

**In scope:** the PF-1 v5 catalogue (`AP-01…AP-33`), the hash-bound snapshot and SPEC §3
projection, the citation lint, the derivation/realization artefacts, the phase-gate refusal and
evidence truth, the compliance-review citation refactor (R-03), dual control on gates (RQ-06) and
trace links (RQ-04).

**Out of scope:** a second principles catalogue; editing a superseded artefact; a waiver for a
live review citing a retired principle id; any application-service, component, interface or data
subject; private infrastructure in a published output.

A change to either list is a change request (`change-control.md`).

## 5. Registers

**Risk register.**

| ID | Risk | Control |
|---|---|---|
| R-AP-1 | Legacy `P#` citation survives | `check-principles.py` lint; PU1.5 |
| R-AP-2 | A principle lacks derivation/realization | PU3.1/PU3.2 refuse; `arch_principles_derivation.sh` |
| R-AP-3 | Requester approves its own artefact | `409 requester_is_approver`; distinct-approver test |
| R-AP-4 | Compliance review cites retired id | R-03 refactor (#3299–#3316 under #3120); no waiver |
| R-AP-5 | Delivery record not closed | closed 2026-12-29 — anchors #3873, #3874, #3875 discharged; closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved |
| R-AP-6 | Programme-wide standards-audit packages open (product, artefact-standard 6, rework 6) | recorded in `docs/evidence/rework/ARCH-PRINCIPLES.json` |

**Assumption register.**

| ID | Assumption | If false |
|---|---|---|
| A-AP-1 | The snapshot `catalogue.v5.json` stays the governed mirror of the approved catalogue | SPEC §3 and the lint change by change request |
| A-AP-2 | The approved catalogue `01a29265-…` is owned by project PLATFORM `01a1d039-…` | a scope-baseline change names the owner |
| A-AP-3 | The acceptance receipt binds the manifest and proof harness digests at HEAD | re-record the receipt before closure |

**Dependency register.**

| ID | Dependency | What the project consumes |
|---|---|---|
| D-AP-1 | RQ-04 | Requirements Catalog types and trace links (WP1 #3874) |
| D-AP-2 | RQ-06 | Dual control on gates (WP2 #3875) |
| D-AP-3 | Capability C-19 | Architecture governance and compliance |
| D-AP-4 | A3 remediation plan | the project's declared outputs and WBS skeleton |

## 6. Links

- Live record: `wbs.list`, `pm.get`, `baselines.list` for `01a29282-42d1-725f-b781-b520b50b6b6b`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Change control: `docs/plans/ARCH-PRINCIPLES/change-control.md`
- Work-package anchors: #3873, #3874, #3875 (discharged 2026-12-29)
