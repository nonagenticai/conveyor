---
document: ARCH-PRELIM/definition-of-done
version: 1
status: draft
project: ARCH-PRELIM
category: definition-of-done
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: Preliminary
plateau: psa
---

# ARCH-PRELIM — definition of done

One row per manifest scenario with the command and the measured result, then the twelve gate
checks of `acceptance/programme/ARCH-PRELIM.toml`. Results are read from
`docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` (recorded 2026-12-28T07:19:19Z at
`source_sha` `843619a91a910b3b93a50eab876e2c3a9826dd12`) and from a direct run on 2026-12-28 in
this worktree.

## Scenario definition of done

| Scenario (@verify) | Command | Result |
|---|---|---|
| `ARCHPRELIM.1` — typed ADM artefacts are model-backed | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.1` (harness `arch_model_artefacts.sh CU3.1`) | **passed**, exit 0; receipt status `passed` |
| `ARCHPRELIM.2` — the ADM phase gate requires the mandatory approved artefacts | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.2` (harness `t9_adm_phase_gate.sh ADMP1.1`) | **passed**, exit 0; receipt status `passed` |
| `ARCHPRELIM.3` — a model-bound stale mandatory artefact is reported not-evidenced | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.3` (harness `arch_phase_model_stale.sh PGST.1`) | **passed**, exit 0; receipt status `passed` |
| `ARCHPRELIM.4` — the governance baseline is prepared | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.4` (harness `governance_followup.sh GOVP.1`) | **passed**, exit 0; receipt status `passed` |

## Gate checks

The twelve gate checks are evaluated by `python3 scripts/verify-project.py --project ARCH-PRELIM
--snapshot <snap>/data`. They were **not run** in this session and are not part of the scenario
receipt; the live record read on 2026-12-28 shows:

| Check id | Live state (2026-12-28) |
|---|---|
| `ARCH-PRELIM-project` | project row `active`, version 4 |
| `ARCH-PRELIM-baseline` | unmet — `baselines.list` `items: []` |
| `ARCH-PRELIM-contract` | four live approved contracts exist |
| `ARCH-PRELIM-review` | unmet — `architecture.reviews_list` `items: []` |
| `ARCH-PRELIM-waivers` | no waiver row read back |
| `ARCH-PRELIM-pi-cadence` | not evidenced in the live record read |
| `ARCH-PRELIM-wsjf` | unmet — all 17 WBS nodes carry WSJF inputs 0.0 |
| `ARCH-PRELIM-demo-credits` | not evidenced in the live record read |
| `ARCH-PRELIM-product` | not evidenced in the live record read |
| `ARCH-PRELIM-artefact-standard` | 20 approved `architecture_artifact` rows; no mandatory-standards receipt read |
| `ARCH-PRELIM-rework` | not evidenced in the live record read |
| `ARCH-PRELIM-scope-coverage` | scope map present; scenario runs passed in the receipt |

## Done rule

A scenario is done only when its command exits 0 and the result is recorded in the receipt at the
declared snapshot. The project is done only when the twelve gate checks pass and the closure gate
is decided by a distinct approver — neither is recorded here. Open anchors: #3871, #3872.
