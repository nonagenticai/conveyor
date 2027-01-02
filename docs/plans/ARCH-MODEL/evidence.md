---
document: ARCH-MODEL/evidence
version: 1
status: prepared
project: ARCH-MODEL
category: evidence
phase: A
plateau: PSA
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Evidence

## Claim

This is the evidence register for ARCH-MODEL (ARCH-MODEL-A1 in `artifact-register.md`). Every
live id below was read back from the live record on 2026-12-29 (`conveyor-ctl`, `conveyor doctor:
OK`); every file fact was read from the committed tree. Three status words are used in this
exact sense:

- **recorded** — the named file exists in the tree and was read by this session.
- **passed** — the named command was executed at HEAD and the receipt records exit 0.
- **not recorded** — no live row exists.

## Live record read-back (closed 2026-12-29)

| Fact | Value | Source |
|---|---|---|
| Project | `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, key ARCH-MODEL, status closed, version 6 | `projects.get` |
| Meta | `adm_phase: a`, `tranche: 0`, `track: architecture`, `plan_status: active`, `measured_status: built`, `start_state: started`, `depends_on: []` | `projects.get` |
| Owner / programme / portfolio | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` / `01a1d039-0d24-7d16-ae52-4841e96ccfac` / `01a2377d-6a8b-7035-a6e1-2ffd1524c337` | `projects.get` |
| Board | `01a29282-879c-7a89-b9c6-b12d6ada2674` | `projects.get` |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` | `projects.get` `meta.plan` |
| `pm.get` | scope baseline `01a2bbb5-e770-776e-acc0-33ba7eff8c23` (schedule `01a2bbb5-fc48-796c-8353-45a651b88e70`, cost `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e`); charter asset `01a2bbb5-b11d-7c4f-b062-f7bb9ec28667`; closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` approved | `pm.get` |
| Contracts | delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344` approved by board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`; `statement_of_architecture_work` `01a2b65a-a979-74f9-9901-3c96b2186b61` remains a draft row | `architecture.contracts_list` |
| Architecture artefacts | 4 profile artefacts approved in the closure chain (`driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map`) | `architecture.artifacts_list` |
| Reviews | `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent) | `architecture.reviews_list` |
| Baselines | 3 approved, snapshot frozen | `baselines.list` |
| Waivers | 0 | `architecture.waivers_list` → `items: []` |
| WBS | 19 nodes (9 phase, 3 milestone, 7 work_package); 7 work packages accepted | `wbs.list` |
| Closure | closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` approved; `projects.close` approval `01a2c0b1-cc84-7281-9407-5b2371e83142`; deliverable `01a2c09d-82b3-74f6-8797-ed1927d6a7a9` accepted; demo credit `01a2c09e-99b3-7b1e-ae6a-4350aa182f4e` | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-MODEL/` |

## Scenario evidence (passed)

Receipt `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`: schema `scenario-runs/v1`,
project `ARCH-MODEL`, recorded_at `2026-12-29T07:29:21Z`, source_sha
`1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, snapshot git_sha
`5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`.

| Scenario | Command | Result |
|---|---|---|
| ARCHMODEL.1 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.1` | passed, exit 0 |
| ARCHMODEL.2 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.2` | passed, exit 0 |
| ARCHMODEL.3 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.3` | passed, exit 0 |
| ARCHMODEL.4 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.4` | passed, exit 0 |
| ARCHMODEL.5 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.5` | passed, exit 0 |
| ARCHMODEL.6 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.6` | passed, exit 0 |

The receipt's `scenario_files` digests match HEAD (`bash
scripts/ci/tests/arch_projects_closure_package.sh ARCP.2` exits 0, executed 2026-12-28).

## Tree evidence (recorded)

- Acceptance manifest `acceptance/programme/ARCH-MODEL.toml` — 12 gate checks, 6 scenarios, the
  `[[scope]]` map of RQ-04, RQ-12, the 18 declared outputs and deliverable
  `79198578-f2af-5831-a039-df8ef37feeb4`.
- Proof harness `scripts/ci/tests/arch_projects_acceptance_proof.sh` — ARCHMODEL.1–6 bound to
  `arch_programme_model_core.sh CU9.1`, `arch_programme_model_bindings.sh CU6.1`,
  `arch_strategy_join.sh CU4.1`, `arch_benefits_trace.sh CU5.1`,
  `arch_strategy_architect.sh CU7.1`, `arch_trace_ends.sh CU2.1`.
- Programme model mirror `docs/architecture/programme/manifest.json` — `programme-model-mirror/v1`,
  `project_key: PROGRAMME`, `status: published`, `content_hash: 2bceed08…f4308`,
  `published_revision_id: null`.
- A3 plan `docs/plans/architecture/a3-remediation-plan.json` — measured 2026-12-27; project
  disposition `re-baselined`; 3 work packages `d0cac381-…`, `37224e68-…`, `14c49271-…`.
- Anchor issues #3868, #3869, #3870 — discharged on 2026-12-29.

## Residual open audit packages

The closure acts are complete (baseline, contract, Phase-G review, 4 profile artefacts approved,
WBS acceptance, demo credit, fresh scenario-run receipt at the snapshot). The re-probed receipt
`docs/evidence/rework/ARCH-MODEL.json` at snapshot `5271e6eaa0…` is red on the programme-wide
standards-audit packages:

1. `ARCH-MODEL-product` — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-MODEL`.
2. `ARCH-MODEL-artefact-standard` — 8 mandatory artefact packages open.
3. `ARCH-MODEL-rework` — 10 unresolved P0/P1 packages.
4. `gate` — product, artefact-standard and rework checks did not pass.
5. `closed-on-red` — the project is closed on a red manifest.

The project closed on 2026-12-29 (version 6, `measured_status: built`).

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- Closure review: `docs/plans/ARCH-MODEL/closure-review.md`
- Anchors: #3868, #3869, #3870
