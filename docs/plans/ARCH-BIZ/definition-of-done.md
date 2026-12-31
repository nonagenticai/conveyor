---
document: ARCH-BIZ/definition-of-done
version: 1
status: draft
project: ARCH-BIZ
category: definition-of-done
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: b
plateau: hld
---

# ARCH-BIZ — Definition of Done

Per-scenario rows from `acceptance/programme/ARCH-BIZ.toml`, with the recorded receipt
`docs/evidence/rework/ARCH-BIZ/scenario-runs.json` (its `recorded_at`, `source_sha` and `snapshot.git_sha` are the receipt's own fields).

| Scenario (@verify) | Command | Result |
|---|---|---|
| ARCHBIZ.1 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.1` | passed, exit 0 (committed receipt) |
| ARCHBIZ.2 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.2` | passed, exit 0 (committed receipt) |
| ARCHBIZ.3 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.3` | passed, exit 0 (committed receipt) |
| ARCHBIZ.4 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.4` | passed, exit 0 (committed receipt) |

## Gate checks — re-probed at snapshot `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` (14 checks, 9 pass, 5 fail)

| Check | Result | Detail |
|---|---|---|
| ARCH-BIZ-project | PASS | project ARCH-BIZ is closed |
| ARCH-BIZ-waivers | PASS | 0 active waivers |
| ARCH-BIZ-pi-cadence | PASS | PI cadence `01a1ff21-33f0-7e5a-bafc-b09b6fc73c13`, refinement `01a1ff21-547f-73e8-b256-4bee7fdc9c70` |
| ARCH-BIZ-baseline | PASS | baseline `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a` approved, snapshot frozen |
| ARCH-BIZ-contract | PASS | contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` approved by board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` |
| ARCH-BIZ-review | PASS | review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` (consistent) |
| ARCH-BIZ-wsjf | PASS | every WBS node carries the four WSJF inputs |
| ARCH-BIZ-demo-credits | PASS | 1 accepted deliverable, with a demo credit |
| ARCH-BIZ-scope-coverage | PASS | 18 baseline items map to 4 scenarios, 4 passing keyed runs at the snapshot |
| ARCH-BIZ-product | FAIL | 1 open P0 package: `wbs_accepted_without_verified_dod:ARCH-BIZ` |
| ARCH-BIZ-artefact-standard | FAIL | 13 mandatory artefact packages open |
| ARCH-BIZ-rework | FAIL | 10 unresolved P0/P1 packages |
| gate | FAIL | product, artefact-standard and rework checks did not pass |
| closed-on-red | FAIL | the project is closed on a red manifest |

The five red checks are the programme-wide standards-audit residuals; they remain open audit
packages.

## Work-package done criteria

A work package is done when its issue Definition of Done is evidenced, its `@verify` scenarios
pass at the delivery PR head, one PR closes the issue, the repo gate is green, and live
verification is recorded where declared. All 7 live WBS work packages were accepted on 2026-12-29
and the deliverable `01a2c09b-2c72-7256-8787-7b512dfe6311` is accepted.
