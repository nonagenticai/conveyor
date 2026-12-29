---
document: ARCH-BIZ/project-wbs-baseline-registers
version: 1
status: draft
project: ARCH-BIZ
category: project-wbs
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: definition
---

# ARCH-BIZ — WBS, scope baseline, registers and change control

This document satisfies the `project-wbs`, `project-baseline` and `project-registers` outputs of
the A3 plan. It records the live WBS and the closed state read back from the record on
2026-12-29.

## 1. Status and authority

- Live project: `development_projects` `01a29282-a9f9-7212-8798-0311e8be4fc7`, closed, version 6,
  tranche 0, ADM phase b, `measured_status` built.
- Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; re-baseline:
  `docs/plans/architecture/a3-remediation-plan.json` (`disposition: re-baselined`, tranche 17 → 0).
- `pm.get` returns the approved baselines (scope `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`), the
  charter asset `01a2bbb2-a707-7947-bf35-5502973ef2c1`, and the closure gate
  `01a2c0b0-15e6-7b8d-b8fa-241c895d5405`.

## 2. WBS

### 2.1 Live WBS (`wbs.list` — 18 nodes: 9 phase, 7 work_package, 2 milestone; 7 work packages accepted)

| Node | Kind | Title | Issue / scenarios |
|---|---|---|---|
| `01a29284-ef14-7fa9-a725-6e905f091ab5` | milestone | M1 — Phase B business layer and strategy artefacts authored | #3111, #3115, #3116, #3119, #3121 |
| `01a29286-336b-7d6a-871e-dc2119aa6e84` | work_package | P5.M1.1 — adopt the Phase B Business layer in C-U9/C-U6 with new roles, RACI and bound views | #3111; BA1.1–BA1.3 |
| `01a29286-3c13-7663-ad8c-d8e7940a02df` | work_package | P5.M1.2 — extend the profile with the plateau kind and transition elements | #3115; PLAT.1–PLAT.2 |
| `01a29286-451c-77cd-b3bb-10eb831f1d1d` | work_package | P5.M1.3 — author the adopted Table C strategy artefacts | #3116; TABC.1–TABC.4 |
| `01a29286-4e4f-78a0-ba00-63b54840e628` | work_package | P5.M1.4 — author the OUT catalogue and run the source-grounded edge pass | #3119; OUTG.1–OUTG.3 |
| `01a29286-57bf-7520-8eb0-175910c847dc` | work_package | P5.M1.5 — author the architecture KPI set, heat-map criteria and Goal/Objective/Service view | #3121; KPI.1–KPI.3 |
| `01a29285-2880-72a0-a252-d6ef135d87a8` | milestone | M2 — Live ADM gate enforced and T9 closure findings delivered | #3137, #3067 |
| `01a29286-604c-7f58-9cf3-b108d442465a` | work_package | P5.M2.1 — apply the ADM phase gate and Preliminary approval on the programme's architecture-governed projects | #3137; ADMP1.1–ADMP3.2 |
| `01a29286-690d-7b02-a1cf-599eed95b1bd` | work_package | P5.M2.2 — T9 board and contracts owns the four P1 findings | #3067; CLOWN.T9.1–CLOWN.T9.4 |

Phases (9): `01a2b630-bd71-7b5b-bbfd-4d4195d1cd7d` preliminary; `01a2b630-bd8d-76b3-80d2-fdd94bb47aa0` a;
`01a2b630-bda7-77d6-87b9-d88629ee72d9` b; `01a2b630-bdc1-7ba8-9fcc-ecc0589fae16` c;
`01a2b630-bdda-7d15-8953-66ff3aa6aa46` d; `01a2b630-bdf3-7e23-bd30-e027729697f9` e;
`01a2b630-be0d-7bf7-9ba8-31b5a36fa848` f; `01a2b630-be29-78a9-ae8b-4ffd567b05fb` g;
`01a2b630-be42-7be3-a7ab-a383e349e59e` h. All 7 work packages were accepted on 2026-12-29 and
the deliverable `01a2c09b-2c72-7256-8787-7b512dfe6311` is accepted.

### 2.2 A3 re-baseline WBS skeleton

- Phase `59f549e5-7606-5c3d-9bcf-d884dc2eec9f` "ARCH-BIZ — Architecture and contract (ADM b, hld)"
  → work package `b9e20b7d-9223-5649-b4a8-8c8900d7ae4c` (output `ARCH-BIZ:architecture-design`;
  anchor #3861).
- Phase `bd0604d3-d42c-5fb9-8893-121f7238413d` "ARCH-BIZ — Delivery and closure" → work package
  `e2e77d57-d61a-5f8a-be49-a5b4089644d4` (output `ARCH-BIZ:project-brief`; anchor #3862) and
  deliverable `8bb5c342-a2f2-5377-94b0-af1670f53d2f` carrying the 18 declared outputs.

## 3. Baseline

The scope baseline is approved on the live record: `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`
(schedule `01a2bbb3-2216-7086-b11d-a9407d33d2a3`, cost `01a2bbb3-4567-7de8-aecd-10f9d61191f4`,
snapshot frozen), approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`. The baseline: capability
C-02, requirement RQ-02, mandatory artefact `business_capability_map`, 18 declared outputs,
tranche 0. The closure change is `01a2c08d-f27c-7871-ac5f-66c5811291cf` (approved 2026-12-29).

## 4. Registers

The closure chain created the four live registers (risk, issue, assumption, dependency) on
2026-12-29; the risks below are resolved or recorded as audit packages.

| ID | Risk | Owner | Status |
|---|---|---|---|
| R-ARCH-BIZ-1 | WSJF value inputs zero on the WBS nodes | programme-manager | resolved — WSJF inputs typed on the WBS (18 updates); `ARCH-BIZ-wsjf` PASS |
| R-ARCH-BIZ-2 | Mandatory artefact packages open (`ARCH-BIZ-artefact-standard` FAIL) | programme-architect | open audit package — 13 mandatory artefact packages open |
| R-ARCH-BIZ-3 | Unresolved P0/P1 rework packages (`ARCH-BIZ-rework` FAIL) | programme-manager | open audit package — 10 unresolved P0/P1 packages |
| R-ARCH-BIZ-4 | Scenario receipt stale against the snapshot | programme-manager | resolved — re-recorded at snapshot `5271e6eaa0…`, 4/4 passed |
| R-ARCH-BIZ-5 | No approved scope baseline, contract or Phase-G review | programme-architect | resolved — baseline, contract and review approved |

| ID | Assumption | If false |
|---|---|---|
| A-ARCH-BIZ-1 | The A3 re-baseline (tranche 0, ADM b / hld) governs scope | re-baseline by change request |
| A-ARCH-BIZ-2 | The owner-decided 2026-12-19 Phase B business layer is the baseline | Phase B content change request |
| A-ARCH-BIZ-3 | The five approved artefacts stay valid until a contract binds them | supersede by new version |

| ID | Dependency | Consumes |
|---|---|---|
| D-ARCH-BIZ-1 | RQ-02 Typed ADM artefacts and phase gates (D63) | typed artefact and phase-gate rule |
| D-ARCH-BIZ-2 | T9 architecture repository | `architecture_artifact` rows, contract, reviews |
| D-ARCH-BIZ-3 | T17 architecture buildout (#3151) | the live artefacts and `change_initiative` |
| D-ARCH-BIZ-4 | A3 remediation plan / A4 acceptance | the re-baseline record |
