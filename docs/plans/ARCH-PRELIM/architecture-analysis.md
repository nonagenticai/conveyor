---
document: ARCH-PRELIM/architecture-analysis
version: 1
status: draft
project: ARCH-PRELIM
category: architecture-analysis
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
phase: A–H
plateau: psa + hld
---

# ARCH-PRELIM — architecture analysis

## Current state

Read back 2026-12-29 with `conveyor-ctl` against project `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`:
the project is `closed` at ADM phase `preliminary`, plateau `psa`, tranche 0 (`measured_status:
built`), with 5 contracts (4 live approved, 1 draft), 20 approved `architecture_artifact` rows,
1 compliance review (`01a2bbb7-8237-7d5c-8594-82248cb1e536`, consistent), approved baselines
(scope `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd`, snapshot frozen) and 17 WBS nodes with 6 work
packages accepted. The repository carries the companion model manifest
`docs/architecture/arch-prelim/manifest.json` (3 models, 6 artefacts).

## Capability and requirement

- Capability C-02 Enterprise architecture design (ADM); requirement RQ-02 (A3 plan project entry;
  draft contract `01a2b65a-bcfe-75d6-95a9-64e409ee9872` body).
- Mandatory artefacts for `preliminary / psa`: `principles_catalog`, `principle_derivation`,
  `principle_realization` (A3 plan; draft contract body).
- Declared outputs: 18 (`docs/plans/ARCH-PRELIM/artifact-register.md`).
- Scope map in `acceptance/programme/ARCH-PRELIM.toml`: requirement RQ-02, deliverable
  `c3c6071f-3f90-567e-9303-8a8883898d5c`, the 18 declared outputs — all mapped to ARCHPRELIM.1–4.

## The approved architecture artefact set (20 rows)

All 20 rows are `status: approved`, `model_binding: unbacked`, author `01a1cf1e-09dd-7580-99cc-de395f3e86cc`,
reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, reviewed 2026-12-25, `change_initiative` "T17 —
Architecture buildout (conveyor#3151); ADM phase content live act", `contract_id: null`.

| Phase | Plateau | Rows | Kinds |
|---|---|---:|---|
| preliminary | psa | 2 | catalog 2 |
| a | psa | 4 | catalog 2, diagram 1, matrix 1 |
| d | hld | 7 | catalog 2, diagram 3, matrix 2 |
| e | hld | 4 | catalog 1, diagram 2, matrix 1 |
| g | hld | 1 | catalog 1 |
| h | hld | 2 | catalog 2 |

Totals: catalog 10, diagram 6, matrix 4; plateau psa 6, hld 14. The full id/title table is in
`docs/plans/ARCH-PRELIM/artifact-register.md` §2. Every row has a published `document_id` in the
live record.

## Companion model manifest

`docs/architecture/arch-prelim/manifest.json` (`model-artefacts/v1`, order 61):

- Models: `models/preliminary_psa.archimate.json`, `models/e_hld.archimate.json`,
  `models/technology_hld.archimate.json`.
- Artefacts: `artefacts/solution_concept.json`, `artefacts/benefits_diagram.json`,
  `artefacts/project_context_diagram.json`, `artefacts/environments_locations.json`,
  `artefacts/platform_decomposition.json`, `artefacts/processing.json`.
- No UML and no BPMN subject is bound (manifest `notation`).

## Approved contracts

| Contract | Kind | Phase | Version | Approval |
|---|---|---|---|---|
| `01a2ab51-01d4-7076-9b2f-655f40470ccb` | statement_of_architecture_work | a | 2 | `01a2ab51-1bfd-7066-8479-e257f7747be4` |
| `01a2b151-c138-75b7-8c96-fa0fee57ac8e` | delivery_contract | f | 2 | `01a2b151-ce88-7987-b7f9-120a99927ae0` |
| `01a2b151-f44d-7651-89b1-40d4f87680e6` | statement_of_intent | g | 2 | `01a2b152-01f1-70e6-8c53-2c4032023e14` |
| `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` | request_for_architecture | h | 2 | `01a2ab51-54af-74a8-b352-8452e144104f` |

Draft, not approved: `01a2b65a-bcfe-75d6-95a9-64e409ee9872` (statement_of_architecture_work,
phase preliminary, version 1).

## Closure state and residual gaps

| Item | Measurement (closed 2026-12-29) |
|---|---|
| Compliance review | `01a2bbb7-8237-7d5c-8594-82248cb1e536` (level consistent) |
| Scope baseline | `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` approved, snapshot frozen (schedule `01a2bbb6-d9e0-7d52-8f8e-3b3610c63e05`, cost `01a2bbb6-f45c-7caf-9fad-0f2d9c473c88`) |
| Charter asset / gates | charter asset `01a2bbb6-8bf9-78ee-9164-062582658c78`; closure gate `01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved |
| WBS accepted | 6 work packages accepted; deliverable `01a2c09d-e8b9-7f9e-9a34-469cd2df4ab9` accepted |
| Artefact bindings unbacked | all 20 rows `model_binding: unbacked`; the companion manifest exists beside them |
| No contract link on artefacts | all 20 rows `contract_id: null` |
| Programme-wide standards-audit packages | product (1 open P0), artefact-standard (24), rework (9), gate, closed-on-red — open audit packages |

## Reuse decisions

- Reuse the governance baseline `docs/plans/architecture/preliminary/governance-baseline.md`
  (adopted 2026-12-19) and the procedure draft set
  `docs/plans/procedures/architecture-and-pm-procedures.md` (PR-ARCH-01…14).
- Reuse the model-artefact manifest and the offline acceptance harness
  `scripts/ci/tests/arch_projects_acceptance_proof.sh`; no new harness is introduced.
- The 31 prior ARCH-CU scenario ids are dropped from the manifest by the recorded decision
  (conveyor#4299, P2.1); the canonical scenarios are ARCHPRELIM.1–4.

## Constraints

Offline harnesses read committed source only (no network, no clock, no database, no compile);
the Rust proofs run in `preflight.yml`/`ci-public`. No private hostname or address is recorded in
this pack.
