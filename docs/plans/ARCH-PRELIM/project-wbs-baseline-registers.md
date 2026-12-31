---
document: ARCH-PRELIM/project-wbs-baseline-registers
version: 1
status: draft
project: ARCH-PRELIM
category: project-wbs
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: psa
---

# ARCH-PRELIM — WBS, baseline and registers

This one document satisfies the declared outputs `project-wbs`, `project-baseline` and
`project-registers`. Every live fact was read 2026-12-29 with `conveyor-ctl` against project
`01a29281-ea0a-765f-8ef6-2b5f0d015b7e` (closed, version 6, `measured_status: built`).

## 1. WBS

### 1.1 Live WBS (17 nodes, `wbs.list` / `pm.get.wbs`) — 6 work packages accepted

| ID | Kind | Parent | Title |
|---|---|---|---|
| `01a2b631-28b9-740b-b687-d12bc7e30ae5` | phase | — | Phase preliminary |
| `01a2b631-28d2-7cd7-88cf-a19b090b50ba` | phase | — | Phase a |
| `01a2b631-29d1-71b8-9aae-2433a595d8ed` | phase | — | Phase b |
| `01a2b631-29ea-795a-8ae7-817e440a25a2` | phase | — | Phase c |
| `01a2b631-2a03-7844-8508-0792265f5e88` | phase | — | Phase d |
| `01a2b631-2a1c-7ffe-95bf-a967f9d76b0d` | phase | — | Phase e |
| `01a2b631-2a36-7b77-908c-5a6a616086ae` | phase | — | Phase f |
| `01a2b631-2a50-750d-83a3-ec522eb6b853` | phase | — | Phase g |
| `01a2b631-2a69-7b3d-88fa-c741f3c853b1` | phase | — | Phase h |
| `01a29283-ca0b-77f4-bee7-ef687407ebb1` | milestone | — | M1 — Preliminary governance and capability baseline complete |
| `01a29284-08ce-772c-b69a-9d024a4f4f1b` | milestone | — | M2 — Artefact metadata and ADM phase coverage enforced |
| `01a29285-63db-7537-923e-1a3f220f19c7` | work_package | M1 | P1.M1.1 — complete the architecture governance baseline (#3153) |
| `01a29285-7014-71e5-989b-67a38bea59b3` | work_package | M1 | P1.M1.2 — harden the maturity and skills assessment surface (#3154) |
| `01a29285-7ba5-7230-9190-10280b0161d1` | work_package | M1 | P1.M1.3 — publish the RCDA procedure drafts and exercise the architecture runway backlog (#3155) |
| `01a29285-859b-7762-948c-750832b070b1` | work_package | M1 | P1.M1.4 — give the Preliminary foundations their Claude Code harness skills and runtime agent-layer wiring (#3156) |
| `01a29285-8f6b-718a-ba93-fc8d3fb874a7` | work_package | M2 | P1.M2.1 — enforce the mandatory artefact metadata in the C-02/C-U3 artefact unit (#3152) |
| `01a29285-990e-7914-82a4-ec9b28887f7d` | work_package | M2 | P1.M2.2 — close the ADM phase coverage gaps — Phase D, Phase E, Phase H and Phase A content (#3157) |

All 17 nodes carry the four WSJF inputs (17 WSJF updates on 2026-12-29). All six work packages
were accepted on 2026-12-29 and the deliverable `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` is
accepted with demo credit `01a2c09e-b1eb-7fbc-94e7-6192739b2fff`. The six work packages name
verify scenarios: P1.M1.1 GOVP.1–3; P1.M1.2 MSH.1–2; P1.M1.3 RCDAP.1–2; P1.M1.4 PREAG.1–2;
P1.M2.1 METAENF.1–2; P1.M2.2 ADMC.1–3.

### 1.2 Plan WBS (A3 plan `wbs` block, `docs/plans/architecture/a3-remediation-plan.json`)

- Phases: `3c71a6bf-5827-5337-b90f-9e5f691b5ac4` ("Architecture and contract (ADM preliminary,
  psa)"), `df8b4c2f-ea5c-57fc-b73d-032f70f4cc15` ("Delivery and closure").
- Work packages: `7198601b-2eda-5630-ad9d-634b193e073e` ("architecture contract and scope
  baseline", anchor #3871) and `cfdd6ef2-6ddf-57d0-8a4f-beb5d610b7ff` ("Typed ADM artefacts and
  phase gates (D63) (RQ-02)", anchor #3872).
- Deliverable: `c3c6071f-3f90-567e-9303-8a8883898d5c` (declared outputs and accepted evidence).
- 31 prior scenario ids (ARCH-CU, ARCH-CU1.1 … ARCH-CU7.4) are recorded in the plan; they are
  dropped from the acceptance manifest by the recorded decision (conveyor#4299, P2.1).

## 2. Baseline — approved

The scope baseline is approved: `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` (schedule
`01a2bbb6-d9e0-7d52-8f8e-3b3610c63e05`, cost `01a2bbb6-f45c-7caf-9fad-0f2d9c473c88`, snapshot
frozen), approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`; charter asset
`01a2bbb6-8bf9-78ee-9164-062582658c78`, closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe`
approved. The closure change is `01a2c08e-5055-7fdd-8f73-eb5eb350ed6a` (approved 2026-12-29).

**Scope:** in scope — capability C-02, requirement RQ-02, the 18 declared outputs, the mandatory
artefacts `principles_catalog`, `principle_derivation`, `principle_realization`, the six live WBS
work packages. Out of scope — any application-service, component, interface or data subject
(`boundary` in draft contract `01a2b65a-…`).

## 3. Registers

### 3.1 Risk register

| ID | Risk | Owner | Control / status |
|---|---|---|---|
| R-PRELIM-1 | Baseline not approved | programme-manager | Closed — baseline `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` approved; project closed |
| R-PRELIM-2 | No compliance review recorded | programme-architect | Closed — review `01a2bbb7-8237-7d5c-8594-82248cb1e536` (consistent) |
| R-PRELIM-3 | WBS not accepted | programme-manager | Closed — 6 work packages accepted; deliverable `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` accepted |
| R-PRELIM-4 | Design Board charter live-pending | programme-architect | Open — charter `prepared`, no live row |
| R-PRELIM-5 | Artefact model bindings unbacked | programme-architect | Open — 20/20 `model_binding: unbacked` |
| R-PRELIM-6 | Programme-wide standards-audit packages open (product, artefact-standard 24, rework 9) | programme-manager | Open — recorded in `docs/evidence/rework/ARCH-PRELIM.json` |

### 3.2 Assumption register

| ID | Assumption | If false |
|---|---|---|
| A-PRELIM-1 | The live delivery contract `01a2b151-c138-75b7-8c96-fa0fee57ac8e` is the compliance-review subject | The subject is re-declared by a contract version |
| A-PRELIM-2 | The A4 re-baseline is accepted and recorded | recorded through the 2026-12-29 closure chain |
| A-PRELIM-3 | The offline harness proves the behavioural acceptance | The gate check must be re-run against a snapshot |

### 3.3 Dependency register

| ID | Dependency | What ARCH-PRELIM consumes |
|---|---|---|
| D-PRELIM-1 | RQ-02 / C-02 | The capability and requirement the project delivers |
| D-PRELIM-2 | Tranche 0 (OD-27, 2026-12-27) | The project's tranche placement |
| D-PRELIM-3 | Governance baseline (adopted 2026-12-19, P-BA-06) | Board charter, contract chain, waiver/PDCA |
| D-PRELIM-4 | RCDA practice (adopted 2026-12-19, P-BA-07) | RCDA procedures PR-ARCH-09/10 |
| D-PRELIM-5 | A4 acceptance (recorded 2026-12-29) | Approved scope baseline |

### 3.4 Open items

None. The work-package anchors #3871 (WP0 — architecture contract and scope baseline) and #3872
(WP1 — Typed ADM artefacts and phase gates (D63) (RQ-02)) were discharged on 2026-12-29.

## 4. Change control

See `docs/plans/ARCH-PRELIM/change-control.md`. The closure change
`01a2c08e-5055-7fdd-8f73-eb5eb350ed6a` was approved on 2026-12-29.
