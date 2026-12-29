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

## Gate checks — `python3 scripts/verify-project.py --project ARCH-BIZ` (13 checks, 9 failures)

| Check | Result | Detail |
|---|---|---|
| ARCH-BIZ-project | PASS | project ARCH-BIZ is active |
| ARCH-BIZ-waivers | PASS | 0 active waivers |
| ARCH-BIZ-pi-cadence | PASS | PI cadence `01a2ac9f-9386-72fb-8273-73ed554c5984`, refinement `01a2ac9f-bfb9-79d0-b194-aedd0a6d6be5` |
| ARCH-BIZ-product | PASS | no open P0 package |
| ARCH-BIZ-baseline | FAIL | no project baseline |
| ARCH-BIZ-contract | FAIL | no live board-approved delivery contract |
| ARCH-BIZ-review | FAIL | no Phase-G compliance review |
| ARCH-BIZ-wsjf | FAIL | 9 WBS nodes with every value input zero |
| ARCH-BIZ-demo-credits | FAIL | no accepted deliverable to demo |
| ARCH-BIZ-artefact-standard | FAIL | 8 mandatory artefact packages open |
| ARCH-BIZ-rework | FAIL | 8 unresolved P0/P1 packages |
| ARCH-BIZ-scope-coverage | FAIL | as recorded by the committed verify-project receipt (pre-baseline snapshot); see the closure review's live state note |
| gate | FAIL | 8 checks did not pass |

## Work-package done criteria

A work package is done when its issue Definition of Done is evidenced, its `@verify` scenarios
pass at the delivery PR head, one PR closes the issue, the repo gate is green, and live
verification is recorded where declared. The live WBS acceptance criteria for every node are
`met: false`.
