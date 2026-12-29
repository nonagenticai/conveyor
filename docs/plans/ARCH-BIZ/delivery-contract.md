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

> Draft version 1. The live record holds no `delivery_contract` row: `architecture.contracts_list`
> returns only the draft `statement_of_architecture_work`
> `01a2b65a-76f8-77e2-9f3b-baf83ce988de`. Its `compliance_gate` body records artefact
> `compliance_review`, phase `g`, gate null, status `pending-baseline (A4)`. The Board decision
> and the distinct-approver approval are **to record**.

## 1. Record and assignment

Live project `01a29282-a9f9-7212-8798-0311e8be4fc7` (ARCH-BIZ), active, version 4, tranche 0,
ADM phase b, plateau hld, capability C-02, requirement RQ-02, mandatory artefact
`business_capability_map`. Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`. The
contract derives from the statement of architecture work
(`docs/plans/ARCH-BIZ/statement-of-architecture-work.md`; live draft `01a2b65a-76f8-77e2-9f3b-baf83ce988de`)
and commits the delivery to the A3 re-baseline scope.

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
CLOWN.T9.1–4), all open on the live WBS (`wbs.list`, 18 nodes).

## 3. Delivery method

One work package = one PR on its anchor branch; the anchor issue carries the `work-package` label
and the `wp:<uuid>` label. The tracked anchors are #3861 (WP0 architecture contract and scope
baseline) and #3862 (WP1 Typed ADM artefacts and phase gates (D63)).

## 4. Evidence

The scenario-run receipt `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` (`scenario-runs/v1`,
source_sha `843619a91a910b3b93a50eab876e2c3a9826dd12`, recorded 2026-12-28T07:19:10Z) records
ARCHBIZ.1–4 passed, exit 0, at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8`. The receipt is
stale against the current snapshot `3d38a377cf71c0afb8c06846e83e67f083e7143f`
(`ARCH-BIZ-scope-coverage`).

## 5. Compliance method

The Phase-G compliance review reads a live delivery contract; the live record has no such
contract and `architecture.reviews_list` returns 0 rows, so the review is to record. The
compliance gate on the draft contract body is `pending-baseline (A4)`.

## 6. Definition of done and change rule

Done when every scenario passes at the delivery SHA, the gate checks in
`acceptance/programme/ARCH-BIZ.toml` pass, and a live board-approved delivery contract and
Phase-G review exist. A scope change is a new contract version with a change reference
(`change-control.md`), never an edit in place.

## 7. Not claimed

No approved scope baseline, no approved contract, no Phase-G review, no accepted WBS and no
closure gate. See `closure-review.md` for the open items (#3861, #3862).
