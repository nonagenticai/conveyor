---
document: ARCH-BIZ/delivery-contract
version: 1
status: draft
project: ARCH-BIZ
category: delivery-contract
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: F
plateau: hld
---

# ARCH-BIZ — Delivery contract

> Approved (2026-12-29). The live record holds the delivery contract
> `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` (v2, declaring `architecture.*` enacting actions),
> approved by the Architecture Board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` and
> reviewed in the Phase-G compliance review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` (level
> consistent). The project is closed (version 6, `measured_status: built`).

## 1. Record and assignment

Live project `01a29282-a9f9-7212-8798-0311e8be4fc7` (ARCH-BIZ), closed, version 6, tranche 0,
ADM phase b, plateau hld, capability C-02, requirement RQ-02, mandatory artefact
`business_capability_map`. Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`. The
contract derives from the statement of architecture work
(`docs/plans/ARCH-BIZ/statement-of-architecture-work.md`) and commits the delivery to the A3
re-baseline scope.

## 2. Delivery commitments

### 2.1 Aggregate acceptance

The gate, from `acceptance/programme/ARCH-BIZ.toml`: the Phase B business layer is catalogued and
bound to the Phase B model; the capability catalogue is served from the database; the companion
architecture artefacts bind their published models; and the ADM phase coverage carries the Phase D
technology baseline, target and standards.

### 2.2 The scenarios

| Scenario | Behaviour | Command |
|---|---|---|
| ARCHBIZ.1 | the Phase B business layer catalogue and matrix agree with the Phase B model | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.1` |
| ARCHBIZ.2 | a draft or stale model binding on a typed ADM artefact is refused and writes no row | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.2` |
| ARCHBIZ.3 | the capability catalogue and domain vocabulary are served from the database | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.3` |
| ARCHBIZ.4 | ADM phase coverage: Phase D technology baseline/target and technology_standards catalogue | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.4` |

### 2.3 The live work packages

P5.M1.1 (#3111, BA1.1–BA1.3), P5.M1.2 (#3115, PLAT.1–2), P5.M1.3 (#3116, TABC.1–4), P5.M1.4
(#3119, OUTG.1–3), P5.M1.5 (#3121, KPI.1–3), P5.M2.1 (#3137, ADMP1.1–ADMP3.2), P5.M2.2 (#3067,
CLOWN.T9.1–4), all 7 accepted on the live WBS (`wbs.list`, 18 nodes); the deliverable
`01a2c09b-2c72-7256-8787-7b512dfe6311` is accepted with demo credit
`01a2c09e-6792-789d-aea7-edc14dc32b6b`.

## 3. Delivery method

The tracked anchors #3861 (WP0 architecture contract and scope baseline) and #3862 (WP1 Typed
ADM artefacts and phase gates (D63)) are discharged. The closure chain recorded the change
`01a2c08d-f27c-7871-ac5f-66c5811291cf`, WSJF updates on the WBS, and the accepted work packages
on 2026-12-29.

## 4. Evidence

The scenario-run receipt `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` (`scenario-runs/v1`,
source_sha `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, recorded 2026-12-29T07:29:21Z) records
ARCHBIZ.1–4 passed, exit 0, at snapshot `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`.

## 5. Compliance method

The Phase-G compliance review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` records one level
(consistent) against the live delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f`; the
receipt records `ARCH-BIZ-contract` and `ARCH-BIZ-review` PASS.

## 6. Definition of done and change rule

Done when every scenario passes at the delivery SHA, the gate checks in
`acceptance/programme/ARCH-BIZ.toml` pass, and a live board-approved delivery contract and
Phase-G review exist. A scope change is a new contract version with a change reference
(`change-control.md`), never an edit in place.

## 7. Closed state

The project closed on 2026-12-29 through the closure gate
`01a2c0b0-15e6-7b8d-b8fa-241c895d5405` (approved by the human approver) and `projects.close`
approval `01a2c0b0-454c-7395-9221-2226e241f4b0`; status `closed`, version 6,
`measured_status: built`. The re-probed receipt remains red on the programme-wide standards-audit
packages (product, artefact-standard, rework, gate, closed-on-red), which stay open as audit
packages. See `closure-review.md`.
