---
document: ARCH-BIZ/compliance-review
version: 1
status: draft
project: ARCH-BIZ
category: compliance-review
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: compliance-review
phase: G
plateau: hld
---

# ARCH-BIZ — Phase-G compliance review

> **Status: not recorded.** On 2026-12-28 `architecture.reviews_list` returned 0 rows for the
> project, and `verify-project.py --project ARCH-BIZ` reported `ARCH-BIZ-review` FAIL: "no Phase-G
> compliance review for the project's live contract". This document is the prepared review; no
> verdict, approval or delegation is asserted here.

## 1. Subject

The subject is the **live ARCH-BIZ delivery contract**. The live record holds none:
`architecture.contracts_list` returns only the draft `statement_of_architecture_work`
`01a2b65a-76f8-77e2-9f3b-baf83ce988de` (phase_code b, status draft, v1, requested by
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, `approval_id` null). Its body records `compliance_gate`:
artefact `compliance_review`, phase `g`, gate null, status `pending-baseline (A4)`. The subject is
therefore not yet eligible.

## 2. Evidence assembled

| Evidence | Live id / path | State |
|---|---|---|
| Project row | `01a29282-a9f9-7212-8798-0311e8be4fc7` | active, version 4, ADM phase b, tranche 0 |
| Architecture contract | `01a2b65a-76f8-77e2-9f3b-baf83ce988de` | draft `statement_of_architecture_work`, v1, unapproved |
| Typed artefacts (5) | `01a2ac6a-f663-793b-9315-e2577f130dbf` (business_capability_map), `01a2ac6b-3c66-7bcf-b920-7f5e6453b8a9` (business_footprint), `01a2ac6b-822e-7e03-bdd1-5b394368086c` (functional_decomposition), `01a2ac6b-cb23-70cb-af8d-105dd2f4e7d1` (value_stream_stages), `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8` (implementation_migration_plan) | approved, v2, model_binding unbacked, contract_id null |
| Compliance reviews | none | `architecture.reviews_list` 0 rows |
| Baselines | none | `baselines.list` 0 rows; `pm.get` baselines [] |
| Scenario receipt | `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` | ARCHBIZ.1–4 passed, snapshot `0233ef455da5…` |
| Gate measurement | `python3 scripts/verify-project.py --project ARCH-BIZ` | 13 checks, 9 failures |

## 3. Evidence table — declared outputs

All 18 declared outputs are draft version 1 in `docs/plans/ARCH-BIZ/` (see `artifact-register.md`).
This review reads no live document id for any of them; the five typed artefacts above are the
live approved architecture rows read back for the project.

## 4. Level determination

**Not determined.** No compliance level can be recorded until a live board-approved delivery
contract exists and the review is recorded through the governed action. The gate checks
`ARCH-BIZ-contract` and `ARCH-BIZ-review` both fail.

## 5. What this document does not decide

It decides no compliance level, records no approval, names no delegation, and does not close the
project. The reviewer must be distinct from the contract requester.

## 6. Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Reference |
|---|---|---|---|
| programme-architect (preparer) | prepared this review; does not approve | — | this document |
| Architecture Board (reviewer) | not recorded | — | board `01a29282-aab7-7f01-a613-44711e60bc69` |
| SRO | not recorded | — | — |

## 7. Open items

- #3861 — WP0 architecture contract and scope baseline (open).
- #3862 — WP1 Typed ADM artefacts and phase gates (D63) (open).
