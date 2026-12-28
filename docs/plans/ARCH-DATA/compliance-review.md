---
document: ARCH-DATA/compliance-review
version: 1
status: prepared
project: ARCH-DATA
category: compliance-review
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: compliance-review
phase: G
plateau: capability
---

# ARCH-DATA — Phase-G compliance review (prepared, not recorded)

> **Not recorded.** `architecture.reviews_list` for ARCH-DATA returns `items: []` — no Phase-G
> compliance review exists in the live record. No compliance level, reviewer or review date is
> claimed here. This document states what a review would read and what is still missing.

## 1. Subject

A Phase-G compliance review is read against a live delivery contract. ARCH-DATA has none:
`architecture.contracts_list` returns one row, the `statement_of_architecture_work` contract
`01a2b65a-92f6-77ab-ab49-c9a7f39eaacb`, `status: draft`, `approval_id: null`, `phase_code: c`. A
SoAW is not the compliance subject. The A3 contract profile records the compliance gate as
`{artefact: compliance_review, gate: null, phase: g, status: "pending-baseline (A4)"}`
(`docs/plans/architecture/a3-remediation-plan.json`).

- **Live project:** `01a29282-637c-76e6-8ce2-c2f8c39a71f4` — ARCH-DATA, `active` version 4,
  tranche 0, ADM phase c, `measured_status: proposed`.
- **Precondition not met:** no live delivery contract; no approved scope baseline
  (`baselines: []`); no charter gate (`gates: []`, `charter_asset_id: null`).

## 2. Evidence assembled for a future review

| Evidence | Live id / path | Status |
|---|---|---|
| Mandatory `data_entity_catalog` | `01a2ab4b-8eed-7063-910e-c3a939ed7148` (catalog, c/hld, v1) | approved 2026-12-25 |
| Conceptual Data Diagram | `01a2ab4a-5699-7fa4-8dfc-f8917ac20810` | approved 2026-12-25 |
| Logical Data Diagram | `01a2ab4b-27c4-7afa-960a-12ba0952b854` | approved 2026-12-25 |
| Data Dissemination Diagram | `01a2ab4a-be73-7b34-a93d-b22f40e467ea` | approved 2026-12-25 |
| Statement of Architecture Work | contract `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` | draft, unapproved |
| Delivery contract | none | **absent** |
| Phase-G compliance review | none | **absent** |
| Scope baseline | `pm.get` `baselines: []` | **absent** |
| Acceptance scenarios | `acceptance/programme/ARCH-DATA.toml`; receipt `docs/evidence/rework/ARCH-DATA/scenario-runs.json` | 5/5 passed (exit 0) at snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` |

All four approved artefacts carry reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, reviewed
2026-12-25, `contract_id: null`, `model_binding: unbacked`.

## 3. Evidence table

| Artefact | Live id | Phase / plateau | Status | Evidence ref |
|---|---|---|---|---|
| data_entity_catalog | `01a2ab4b-8eed-7063-910e-c3a939ed7148` | c / hld | approved | `architecture.artifacts_list` |
| conceptual_data | `01a2ab4a-5699-7fa4-8dfc-f8917ac20810` | c / hld | approved | `architecture.artifacts_list` |
| logical_data | `01a2ab4b-27c4-7afa-960a-12ba0952b854` | c / hld | approved | `architecture.artifacts_list` |
| data_dissemination | `01a2ab4a-be73-7b34-a93d-b22f40e467ea` | c / hld | approved | `architecture.artifacts_list` |
| SoAW contract | `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` | c / hld | draft | `architecture.contracts_list` |

## 4. Gaps to close before a review can be recorded

1. Approve a delivery contract for ARCH-DATA (distinct approver, Board decision).
2. Approve the scope baseline (`projects.baseline`; requires charter gate and a card per
   work_package per the A4 recording plan's `prerequisite-charter-gate` and
   `prerequisite-work-package-card` gaps).
3. Record the Phase-G compliance review against that live delivery contract.
4. Accept the five work packages tracked as #3863–#3867.

No verdict is recorded here; the level is to record by the Board.
