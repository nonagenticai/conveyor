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

# ARCH-PRELIM — Phase-G compliance review (recorded 2026-12-29)

**Recorded.** The live record carries the Phase-G compliance review
`01a2bbb7-8237-7d5c-8594-82248cb1e536` (level consistent) against the approved delivery contract
`01a2b151-c138-75b7-8c96-fa0fee57ac8e`, approved by Board decision
`01a2b151-ce88-7987-b7f9-120a99927ae0`. The re-probed receipt
`docs/evidence/rework/ARCH-PRELIM.json` at snapshot `5271e6eaa0…` records `ARCH-PRELIM-baseline`
and `ARCH-PRELIM-review` PASS. The project is closed (2026-12-29, version 6,
`measured_status: built`).

## 1. Subject

The subject is the **live delivery contract** `01a2b151-c138-75b7-8c96-fa0fee57ac8e`
(`kind=delivery_contract`, phase `f`, version 2, status `live`, approval
`01a2b151-ce88-7987-b7f9-120a99927ae0`, approved 2026-12-26T07:47:42.396715Z by
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc`).
The delivery contract body names the live `delivery_contract` as the compliance-review subject
(`compliance_method.subject`).

- Live project: `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, `closed`, version 6, tranche 0,
  `measured_status: built`.
- Live contract chain: `request_for_architecture` `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` (phase
  h), `statement_of_architecture_work` `01a2ab51-01d4-7076-9b2f-655f40470ccb` (phase a),
  `delivery_contract` `01a2b151-c138-75b7-8c96-fa0fee57ac8e` (phase f), `statement_of_intent`
  `01a2b151-f44d-7651-89b1-40d4f87680e6` (phase g) — all four `live`, approved 2026-12-25/26.

## 2. Evidence assembled

| Evidence | Read-back (closed 2026-12-29) |
|---|---|
| Live contracts | 4 live approved + 1 draft (`01a2b65a-bcfe-75d6-95a9-64e409ee9872`) — `architecture.contracts_list` |
| Approved architecture artefacts | 20 rows, all `approved`, phases preliminary 2 / a 4 / d 7 / e 4 / g 1 / h 2 — `architecture.artifacts_list` |
| Acceptance manifest | `acceptance/programme/ARCH-PRELIM.toml`: 4 scenarios, 12 gate checks, scope map |
| Scenario receipt | `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json`: 4/4 passed, exit 0, snapshot `5271e6eaa0…` |
| Offline harness | `scripts/ci/tests/arch_projects_acceptance_proof.sh` — ARCHPRELIM.1–4 exit 0 |
| Model manifest | `docs/architecture/arch-prelim/manifest.json` — 3 models, 6 artefacts |
| Governance baseline | `docs/plans/architecture/preliminary/governance-baseline.md` v2, `adopted` |

## 3. Closure acts recorded

| Act | Value |
|---|---|
| Scope baseline | `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` (schedule `01a2bbb6-d9e0-7d52-8f8e-3b3610c63e05`, cost `01a2bbb6-f45c-7caf-9fad-0f2d9c473c88`), snapshot frozen |
| Charter asset / gate | `01a2bbb6-8bf9-78ee-9164-062582658c78` / `01a2bbb6-8d08-7357-b646-b3a65732c16d` |
| WBS | 17 nodes; 6 work packages accepted |
| Deliverable | `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` accepted; demo credit `01a2c09e-b1eb-7fbc-94e7-6192739b2fff` |
| Closure | closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved; `projects.close` approval `01a2c0b2-2eab-70d7-b53a-7236cce8060b`; closed 2026-12-29 |

The draft preliminary SoAW `01a2b65a-bcfe-75d6-95a9-64e409ee9872` remains a draft row; the four
live contracts are the approved chain. All 20 artefacts are `model_binding: unbacked`,
`contract_id: null`.

## 4. What the review measures

Against the live delivery contract: the four delivery commitments (14 canonical delivery units in
waves 1–4; implementation and migration evolution phases 0–4; parallel tracks PT-1 and PT-2; the
plateau schedule), the two named artefacts (`implementation_migration_plan`,
`business_capability_map`), and the compliance method (six levels, distinct reviewer, waiver and
PDCA calendar, Phase-G gate). The behavioural acceptance (ARCHPRELIM.1–4) passes at the snapshot.

## 5. Level determination

**Level consistent.** The Phase-G compliance review `01a2bbb7-8237-7d5c-8594-82248cb1e536`
records one level against the live delivery contract; `ARCH-PRELIM-contract` and
`ARCH-PRELIM-review` pass. No waiver is requested or accepted.

## 6. Residual open audit packages

The re-probed receipt remains red on the programme-wide standards-audit packages:

1. `ARCH-PRELIM-product` — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-PRELIM`.
2. `ARCH-PRELIM-artefact-standard` — 24 mandatory artefact packages open.
3. `ARCH-PRELIM-rework` — 9 unresolved P0/P1 packages.
4. `gate` — product, artefact-standard and rework checks did not pass.
5. `closed-on-red` — the project is closed on a red manifest.

These remain open audit packages; they are not compliance-level findings.

## 7. Sign-off

Roles only; no signature is manufactured here.

| Role | Act | Decision | Date |
|---|---|---|---|
| programme-architect (preparer) | assembled the evidence set and the gap table | prepared | 2026-12-29 |
| Architecture Board (reviewer) | contract approved; compliance review recorded | consistent | 2026-12-29 |
| Human approver | closure gate approved; `projects.close` approved | approved | 2026-12-29 |

## 8. Links

- Register: `docs/plans/ARCH-PRELIM/artifact-register.md`
- Delivery contract: `docs/plans/ARCH-PRELIM/delivery-contract.md`
- Evidence: `docs/plans/ARCH-PRELIM/evidence.md`
- Closure review: `docs/plans/ARCH-PRELIM/closure-review.md`
- Closure acts: `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRELIM/`
