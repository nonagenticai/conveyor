---
document: ARCH-PRELIM/evidence
version: 1
status: prepared
project: ARCH-PRELIM
category: evidence
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: evidence
phase: G
plateau: hld
---

# ARCH-PRELIM — implementation evidence

## Claim

This is the evidence register for ARCH-PRELIM. It records only what was read back from the live
record on 2026-12-29 (`conveyor-ctl`: `pm.get`, `projects.get`, `wbs.list`,
`architecture.contracts_list`, `architecture.artifacts_list`, `architecture.reviews_list`,
`baselines.list`) and what was executed in this worktree.

Three status words are used in the exact sense:

- **recorded** — the named row exists in the live record as read back.
- **passed / executed** — the named command was executed and exited 0; the receipt is under
  `docs/evidence/rework/ARCH-PRELIM/`.
- **NOT-RUN / not evidenced** — the check did not execute here; the reason is stated beside it.

## Provenance

- Live read: 2026-12-29 via `conveyor-ctl`, project `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`
  (closed, version 6, `measured_status: built`).
- Receipt: `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` (`scenario-runs/v1`),
  `recorded_at` 2026-12-29T07:29:21Z, `source_sha`
  `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, snapshot git_sha
  `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`.
- Manifest digest in receipt: `acceptance/programme/ARCH-PRELIM.toml`
  `sha256:c77af557c721a80b92c62ae88537ae554d8fe8a78a9a8d4109f7c78c5ada1338`; harness digest
  `scripts/ci/tests/arch_projects_acceptance_proof.sh`
  `sha256:e3b82b06a0826d5f29ada54785961fb8f626ed0b496c31737e08e1a0758184b0`.

## Contract evidence

| Contract | Kind | Phase | Status | Approval | Approved at |
|---|---|---|---|---|---|
| `01a2ab51-01d4-7076-9b2f-655f40470ccb` | statement_of_architecture_work | a | live | `01a2ab51-1bfd-7066-8479-e257f7747be4` | 2026-12-25T03:49:11Z |
| `01a2b151-c138-75b7-8c96-fa0fee57ac8e` | delivery_contract | f | live | `01a2b151-ce88-7987-b7f9-120a99927ae0` | 2026-12-26T07:47:42Z |
| `01a2b151-f44d-7651-89b1-40d4f87680e6` | statement_of_intent | g | live | `01a2b152-01f1-70e6-8c53-2c4032023e14` | 2026-12-26T07:47:55Z |
| `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` | request_for_architecture | h | live | `01a2ab51-54af-74a8-b352-8452e144104f` | 2026-12-25T03:49:26Z |
| `01a2b65a-bcfe-75d6-95a9-64e409ee9872` | statement_of_architecture_work | preliminary | draft | none | — |

All five requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`; the four live rows approved by
`01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from the requester).

## Artefact evidence

`architecture.artifacts_list`: 20 rows, all `status: approved`, `model_binding: unbacked`,
`contract_id: null`, reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, reviewed 2026-12-25.
Phase distribution: preliminary 2, a 4, d 7, e 4, g 1, h 2. The full id/title table is in
`docs/plans/ARCH-PRELIM/artifact-register.md` §2. Companion manifest
`docs/architecture/arch-prelim/manifest.json` (`model-artefacts/v1`, order 61; 3 models, 6
artefacts).

## Scenario evidence

| Scenario | Harness | Result |
|---|---|---|
| `ARCHPRELIM.1` | `arch_model_artefacts.sh CU3.1` | passed, exit 0 |
| `ARCHPRELIM.2` | `t9_adm_phase_gate.sh ADMP1.1` | passed, exit 0 |
| `ARCHPRELIM.3` | `arch_phase_model_stale.sh PGST.1` | passed, exit 0 |
| `ARCHPRELIM.4` | `governance_followup.sh GOVP.1` | passed, exit 0 |

All four were re-run in this worktree on 2026-12-28 through
`bash scripts/ci/tests/arch_projects_acceptance_proof.sh <id>` and printed `ok: <id> …` with exit
0; the receipt records the same four `passed`.

## Closed state and residual audit packages

The closure chain completed the governance closure on 2026-12-29: scope baseline
`01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` approved (snapshot frozen), Phase-G compliance review
`01a2bbb7-8237-7d5c-8594-82248cb1e536` recorded (level consistent), 6 work packages accepted,
deliverable `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` accepted with demo credit
`01a2c09e-b1eb-7fbc-94e7-6192739b2fff`, closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe`
approved and `projects.close` approval `01a2c0b2-2eab-70d7-b53a-7236cce8060b` executed; project
`closed`, version 6, `measured_status: built`.

The re-probed receipt `docs/evidence/rework/ARCH-PRELIM.json` at snapshot `5271e6eaa0…` is red
on the programme-wide standards-audit packages: `ARCH-PRELIM-product` (1 open P0 package
`wbs_accepted_without_verified_dod:ARCH-PRELIM`), `ARCH-PRELIM-artefact-standard` (24 mandatory
artefact packages open), `ARCH-PRELIM-rework` (9 unresolved P0/P1 packages), `gate`, and
`closed-on-red`. Those remain open audit packages.

## Open items

None. The tracked work-package anchors #3871 (WP0 — architecture contract and scope baseline) and
#3872 (WP1 — Typed ADM artefacts and phase gates (D63) (RQ-02)) were discharged on 2026-12-29.
