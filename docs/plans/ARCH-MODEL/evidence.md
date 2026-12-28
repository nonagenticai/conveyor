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
live id below was read back from the live record on 2026-12-28 (`conveyor-ctl`, `conveyor doctor:
OK`); every file fact was read from the committed tree. Three status words are used in this
exact sense:

- **recorded** — the named file exists in the tree and was read by this session.
- **passed** — the named command was executed at HEAD and the receipt records exit 0.
- **not recorded** — no live row exists.

## Live record read-back (2026-12-28)

| Fact | Value | Source |
|---|---|---|
| Project | `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, key ARCH-MODEL, status active, version 4 | `projects.get` |
| Meta | `adm_phase: a`, `tranche: 0`, `track: architecture`, `plan_status: active`, `measured_status: proposed`, `start_state: started`, `depends_on: []` | `projects.get` |
| Owner / programme / portfolio | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` / `01a1d039-0d24-7d16-ae52-4841e96ccfac` / `01a2377d-6a8b-7035-a6e1-2ffd1524c337` | `projects.get` |
| Board | `01a29282-879c-7a89-b9c6-b12d6ada2674` | `projects.get` |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` | `projects.get` `meta.plan` |
| `pm.get` | `baselines: []`, `charter_asset_id: null`, `gates: []` | `pm.get` |
| Contracts | one `statement_of_architecture_work` `01a2b65a-a979-74f9-9901-3c96b2186b61`, status `draft`, version 1, approval null | `architecture.contracts_list` |
| Architecture artefacts | 0 | `architecture.artifacts_list` → `items: []` |
| Reviews | 0 | `architecture.reviews_list` → `items: []` |
| Baselines | 0 | `baselines.list` → `items: []` |
| Waivers | 0 | `architecture.waivers_list` → `items: []` |
| WBS | 19 nodes (9 phase, 3 milestone, 7 work_package), all `open` | `wbs.list` |

## Scenario evidence (passed)

Receipt `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`: schema `scenario-runs/v1`,
project `ARCH-MODEL`, recorded_at `2026-12-28T07:19:18Z`, source_sha
`843619a91a910b3b93a50eab876e2c3a9826dd12`, snapshot git_sha
`0233ef455da561b144e34d4ec137709d4d5d0cf8`.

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
- Anchor issues #3868, #3869, #3870 — OPEN (GitHub, read 2026-12-28).

## What evidence is still missing for closure

1. **Approved scope baseline** — `baselines.list` → `items: []`; `pm.get.baselines []`.
2. **Approved delivery contract** — no `delivery_contract` row; only the draft SoAW
   `01a2b65a-a979-74f9-9901-3c96b2186b61`.
3. **Approved architecture artefacts** — 0 rows; the 4 mandatory types
   (`driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map`) have
   no approved row.
4. **Phase-G compliance review** — `architecture.reviews_list` → `items: []`.
5. **WBS acceptance** — all 19 live WBS nodes `open`; milestone acceptance `met: false`; anchors
   #3868–#3870 OPEN.
6. **Closure gate** — not met; see `docs/plans/ARCH-MODEL/closure-review.md`.

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- Closure review: `docs/plans/ARCH-MODEL/closure-review.md`
- Anchors: #3868, #3869, #3870
