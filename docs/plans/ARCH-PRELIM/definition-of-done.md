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
`docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` (recorded 2026-12-29T07:29:21Z at
`source_sha` `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, snapshot
`5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`).

## Scenario definition of done

| Scenario (@verify) | Command | Result |
|---|---|---|
| `ARCHPRELIM.1` — typed ADM artefacts are model-backed | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.1` (harness `arch_model_artefacts.sh CU3.1`) | **passed**, exit 0; receipt status `passed` |
| `ARCHPRELIM.2` — the ADM phase gate requires the mandatory approved artefacts | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.2` (harness `t9_adm_phase_gate.sh ADMP1.1`) | **passed**, exit 0; receipt status `passed` |
| `ARCHPRELIM.3` — a model-bound stale mandatory artefact is reported not-evidenced | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.3` (harness `arch_phase_model_stale.sh PGST.1`) | **passed**, exit 0; receipt status `passed` |
| `ARCHPRELIM.4` — the governance baseline is prepared | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRELIM.4` (harness `governance_followup.sh GOVP.1`) | **passed**, exit 0; receipt status `passed` |

## Gate checks

The twelve gate checks are evaluated by `python3 scripts/verify-project.py --project ARCH-PRELIM
--snapshot <snap>/data`. The re-probed receipt
`docs/evidence/rework/ARCH-PRELIM.json` at snapshot `5271e6eaa0…` records 14 checks, 9 pass
(project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits, scope-coverage)
and 5 fail on the programme-wide standards-audit packages:

| Check id | State (2026-12-29) |
|---|---|
| `ARCH-PRELIM-project` | PASS — project row closed, version 6 |
| `ARCH-PRELIM-baseline` | PASS — baseline `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd`, snapshot frozen |
| `ARCH-PRELIM-contract` | PASS — contract `01a2b151-c138-75b7-8c96-fa0fee57ac8e`, approved by board decision `01a2b151-ce88-7987-b7f9-120a99927ae0` |
| `ARCH-PRELIM-review` | PASS — review `01a2bbb7-8237-7d5c-8594-82248cb1e536` (consistent) |
| `ARCH-PRELIM-waivers` | PASS — 0 active waivers |
| `ARCH-PRELIM-pi-cadence` | PASS — PI cadence and refinement recorded |
| `ARCH-PRELIM-wsjf` | PASS — every WBS node carries the four WSJF inputs |
| `ARCH-PRELIM-demo-credits` | PASS — 1 accepted deliverable, with a demo credit |
| `ARCH-PRELIM-product` | FAIL — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-PRELIM` |
| `ARCH-PRELIM-artefact-standard` | FAIL — 24 mandatory artefact packages open |
| `ARCH-PRELIM-rework` | FAIL — 9 unresolved P0/P1 packages |
| `ARCH-PRELIM-scope-coverage` | PASS — 17 baseline items map to 4 scenarios, 4 passing keyed runs |
| `gate` | FAIL — product, artefact-standard and rework checks did not pass |
| `closed-on-red` | FAIL — the project is closed on a red manifest |

## Done rule

A scenario is done only when its command exits 0 and the result is recorded in the receipt at the
declared snapshot. The project closed on 2026-12-29 through the closure gate
`01a2c0b2-0a47-725c-8c38-21c14ad281fe` and `projects.close` approval
`01a2c0b2-2eab-70d7-b53a-7236cce8060b`; status `closed`, version 6, `measured_status: built`. The
re-probed receipt remains red on the programme-wide standards-audit packages, which stay open as
audit packages.
