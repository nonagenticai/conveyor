---
document: ARCH-PRELIM/compliance-review
version: 1
status: prepared
project: ARCH-PRELIM
category: compliance-review
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: compliance-review
phase: G
plateau: hld
---

# ARCH-PRELIM — Phase-G compliance review (prepared; no live verdict recorded)

**Honest state: no `architecture_compliance_review` row is recorded for ARCH-PRELIM.**
`architecture.reviews_list` (read 2026-12-28 via `conveyor-ctl` against project
`01a29281-ea0a-765f-8ef6-2b5f0d015b7e`) returns `{"items": []}`. This document prepares the
evidence set and records the gaps; it records no compliance level, no waiver and no verdict.

## 1. Subject

The subject the review would read is the **live delivery contract**
`01a2b151-c138-75b7-8c96-fa0fee57ac8e` (`kind=delivery_contract`, phase `f`, version 2, status
`live`, approval `01a2b151-ce88-7987-b7f9-120a99927ae0`, approved 2026-12-26T07:47:42.396715Z by
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`).
The delivery contract body names the live `delivery_contract` as the compliance-review subject
(`compliance_method.subject`).

- Live project: `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, `active`, version 4, tranche 0.
- Live contract chain: `request_for_architecture` `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` (phase
  h), `statement_of_architecture_work` `01a2ab51-01d4-7076-9b2f-655f40470ccb` (phase a),
  `delivery_contract` `01a2b151-c138-75b7-8c96-fa0fee57ac8e` (phase f), `statement_of_intent`
  `01a2b151-f44d-7651-89b1-40d4f87680e6` (phase g) — all four `live`, approved 2026-12-25/26.

## 2. Evidence assembled (read 2026-12-28)

| Evidence | Read-back |
|---|---|
| Live contracts | 4 live approved + 1 draft (`01a2b65a-bcfe-75d6-95a9-64e409ee9872`) — `architecture.contracts_list` |
| Approved architecture artefacts | 20 rows, all `approved`, phases preliminary 2 / a 4 / d 7 / e 4 / g 1 / h 2 — `architecture.artifacts_list` |
| Acceptance manifest | `acceptance/programme/ARCH-PRELIM.toml`: 4 scenarios, 12 gate checks, scope map |
| Scenario receipt | `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`: 4/4 passed, exit 0, snapshot `0233ef455da561b144e34d4ec137709d4d5d0cf8` |
| Offline harness | `scripts/ci/tests/arch_projects_acceptance_proof.sh` — ARCHPRELIM.1–4 exit 0 (run 2026-12-28) |
| Model manifest | `docs/architecture/arch-prelim/manifest.json` — 3 models, 6 artefacts |
| Governance baseline | `docs/plans/architecture/preliminary/governance-baseline.md` v2, `adopted` |

## 3. Gaps that prevent a review today

| Gap | Measurement |
|---|---|
| No compliance review row | `architecture.reviews_list` `items: []` |
| No approved scope baseline | `baselines.list` `items: []`; `pm.get.baselines: []`; `measured_status: proposed` |
| WBS not accepted | 17 live WBS nodes all `open`; acceptance criteria `met: false` |
| No charter asset or gates | `pm.get.charter_asset_id: null`, `pm.get.gates: []` |
| Governance charter live-pending | `docs/plans/architecture/preliminary/design-board-charter.md` `prepared` |
| Draft preliminary SoAW | `01a2b65a-bcfe-75d6-95a9-64e409ee9872` `draft`, `compliance_gate.status: pending-baseline (A4)` |
| Artefact bindings unbacked | all 20 rows `model_binding: unbacked`, `contract_id: null` |

## 4. What a review would measure

Against the live delivery contract: the four delivery commitments (14 canonical delivery units in
waves 1–4; implementation and migration evolution phases 0–4; parallel tracks PT-1 and PT-2; the
plateau schedule), the two named artefacts (`implementation_migration_plan`,
`business_capability_map`), and the compliance method (six levels, distinct reviewer, waiver and
PDCA calendar, Phase-G gate). The behavioural acceptance (ARCHPRELIM.1–4) is the only green
evidence recorded so far.

## 5. Recommendation

Do not record a compliance level in this session. Record the baseline and the WBS acceptance
first, then record one review level through `architecture.reviews_record` under a published
standing delegation by a reviewer distinct from the requester (the live record's approver is
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`). No waiver is requested or accepted.

## 6. Sign-off

Roles only; no signature is manufactured here.

| Role | Act | Decision | Date |
|---|---|---|---|
| programme-architect (preparer) | assembled the evidence set and the gap table | prepared | 2026-12-28 |
| Architecture Board (reviewer) | not recorded — no live review row | not recorded | — |

## 7. Links

- Register: `docs/plans/ARCH-PRELIM/artifact-register.md`
- Delivery contract: `docs/plans/ARCH-PRELIM/delivery-contract.md`
- Evidence: `docs/plans/ARCH-PRELIM/evidence.md`
- Closure review: `docs/plans/ARCH-PRELIM/closure-review.md`
