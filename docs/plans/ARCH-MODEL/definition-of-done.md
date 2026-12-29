---
document: ARCH-MODEL/definition-of-done
version: 1
status: prepared
project: ARCH-MODEL
category: definition-of-done
phase: A
plateau: PSA
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Definition of Done

One row per scenario in `acceptance/programme/ARCH-MODEL.toml`, with the command and the result
recorded in `docs/evidence/rework/ARCH-MODEL/scenario-runs.json` (schema `scenario-runs/v1`,
project ARCH-MODEL, recorded_at `2026-12-29T07:29:21Z`, source_sha
`1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, snapshot git_sha
`5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`).

## Scenario DoD

| Scenario | Command | Result |
|---|---|---|
| ARCHMODEL.1 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.1` | passed, exit 0 |
| ARCHMODEL.2 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.2` | passed, exit 0 |
| ARCHMODEL.3 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.3` | passed, exit 0 |
| ARCHMODEL.4 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.4` | passed, exit 0 |
| ARCHMODEL.5 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.5` | passed, exit 0 |
| ARCHMODEL.6 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.6` | passed, exit 0 |

The receipt binds the manifest `acceptance/programme/ARCH-MODEL.toml` (sha256
`626c3c66…8c46`) and the proof harness `scripts/ci/tests/arch_projects_acceptance_proof.sh`
(sha256 `e3b82b06…84b0`) at HEAD; `bash scripts/ci/tests/arch_projects_closure_package.sh ARCP.2`
exits 0 at HEAD.

## Gate-check DoD (re-probed at snapshot `5271e6eaa0…`, 14 checks)

| Check | Severity | State at 2026-12-29 |
|---|---|---|
| project | P0 | PASS — project row `01a29282-86e1-788b-8aaf-0b0dae1aa37d` closed, version 6 |
| project_baseline (require_approved) | P0 | PASS — baseline `01a2bbb5-e770-776e-acc0-33ba7eff8c23`, snapshot frozen |
| contract | P0 | PASS — contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344` approved by board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb` |
| review | P0 | PASS — review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (consistent) |
| waivers | P0 | PASS — 0 active waivers |
| pi_cadence | P0 | PASS — PI cadence and refinement recorded |
| wsjf | P0 | PASS — every WBS node carries the four WSJF inputs |
| demo_credits | P0 | PASS — 1 accepted deliverable, with a demo credit |
| product_findings | P0 | FAIL — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-MODEL` |
| artefact_standard | P1 | FAIL — 8 mandatory artefact packages open |
| rework_resolution | P0 | FAIL — 10 unresolved P0/P1 packages |
| scope_coverage | P0 | PASS — 19 baseline items map to 6 scenarios, 6 passing keyed runs |
| gate | P0 | FAIL — product, artefact-standard and rework checks did not pass |
| closed-on-red | P0 | FAIL — the project is closed on a red manifest |

## What a work package's DoD needs

Per the work-package anchor bodies (#3868, #3869, #3870): the merged work-package PR, its merge
SHA and a passing receipt for every `@verify` scenario at that SHA (`work_package_acceptance/v1`).
All three anchors were discharged on 2026-12-29; the live WBS work packages were accepted and the
deliverable `01a2c09d-82b3-74f6-8797-ed1927d6a7a9` accepted with demo credit
`01a2c09e-99b3-7b1e-ae6a-4350aa182f4e`.

## Residual open audit packages

The project closed on 2026-12-29 (version 6, `measured_status: built`). The re-probed receipt
remains red on the programme-wide standards-audit packages (product, artefact-standard 8, rework
10, gate, closed-on-red), which stay open as audit packages; see
`docs/plans/ARCH-MODEL/closure-review.md`.

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- Evidence: `docs/plans/ARCH-MODEL/evidence.md`
- Closure review: `docs/plans/ARCH-MODEL/closure-review.md`
- Anchors: #3868, #3869, #3870
