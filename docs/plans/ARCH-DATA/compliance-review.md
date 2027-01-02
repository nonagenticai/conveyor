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

# ARCH-DATA — Phase-G compliance review (recorded 2026-12-29)

> **Recorded.** The live record carries the Phase-G compliance review
> `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent) against the approved delivery
> contract `01a2bdce-8687-7886-86ef-08d6220d688d`, approved by Board decision
> `01a2bdce-948c-74ac-b72a-ee6975a8f48f`. The re-probed receipt
> `docs/evidence/rework/ARCH-DATA.json` at snapshot `5271e6eaa0…` records `ARCH-DATA-contract` and
> `ARCH-DATA-review` PASS. The project is closed (2026-12-29, version 6, `measured_status: built`).

## 1. Subject

The subject is the **live ARCH-DATA delivery contract** `01a2bdce-8687-7886-86ef-08d6220d688d`
(v2, declaring `architecture.*` enacting actions), approved by the Architecture Board decision
`01a2bdce-948c-74ac-b72a-ee6975a8f48f`. The earlier `statement_of_architecture_work`
`01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` (`status: draft`, `phase_code: c`) is not the live
contract.

- **Live project:** `01a29282-637c-76e6-8ce2-c2f8c39a71f4` — ARCH-DATA, `closed`, version 6,
  tranche 0, ADM phase c, `measured_status: built`.
- **Closure recorded:** scope baseline `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` (schedule
  `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd`), charter
  asset `01a2bbb4-cb86-7d8a-b0c0-78854340dc06`, closure gate
  `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved, `projects.close` approval
  `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00`.

## 2. Evidence assembled for the review

| Evidence | Live id / path | Status |
|---|---|---|
| Mandatory `data_entity_catalog` | `01a2ab4b-8eed-7063-910e-c3a939ed7148` (catalog, c/hld, v1) | approved 2026-12-25 |
| Conceptual Data Diagram | `01a2ab4a-5699-7fa4-8dfc-f8917ac20810` | approved 2026-12-25 |
| Logical Data Diagram | `01a2ab4b-27c4-7afa-960a-12ba0952b854` | approved 2026-12-25 |
| Data Dissemination Diagram | `01a2ab4a-be73-7b34-a93d-b22f40e467ea` | approved 2026-12-25 |
| Statement of Architecture Work | contract `01a2b65a-92f6-77ab-ab49-c9a7f39eaacb` | draft row |
| Delivery contract | `01a2bdce-8687-7886-86ef-08d6220d688d` | approved by board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f` |
| Phase-G compliance review | `01a2bdce-bfbb-7091-8a3b-33a792a6b840` | level consistent |
| Scope baseline | `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` | approved, snapshot frozen |
| Acceptance scenarios | `acceptance/programme/ARCH-DATA.toml`; receipt `docs/evidence/rework/ARCH-DATA/scenario-runs.json` | 5/5 passed (exit 0) at snapshot `5271e6eaa0…` |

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
| Delivery contract | `01a2bdce-8687-7886-86ef-08d6220d688d` | f / hld | approved | `architecture.contracts_list` |

## 4. Level determination

**Level consistent.** The Phase-G compliance review `01a2bdce-bfbb-7091-8a3b-33a792a6b840`
records one level against the live delivery contract; `ARCH-DATA-contract` and `ARCH-DATA-review`
pass. The closure chain then accepted the five work packages and closed the project on 2026-12-29.

## 5. Residual open audit packages

The re-probed receipt remains red on the programme-wide standards-audit packages:

1. `ARCH-DATA-product` — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-DATA`.
2. `ARCH-DATA-artefact-standard` — 13 mandatory artefact packages open.
3. `ARCH-DATA-rework` — 8 unresolved P0/P1 packages.
4. `gate` — product, artefact-standard and rework checks did not pass.
5. `closed-on-red` — the project is closed on a red manifest.

These remain open audit packages; they are not compliance-level findings.
