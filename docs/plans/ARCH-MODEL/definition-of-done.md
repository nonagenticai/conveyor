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
project ARCH-MODEL, recorded_at `2026-12-28T07:19:18Z`, source_sha
`843619a91a910b3b93a50eab876e2c3a9826dd12`, snapshot git_sha
`0233ef455da561b144e34d4ec137709d4d5d0cf8`).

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

## Gate-check DoD (12 checks declared in the manifest)

| Check | Severity | State at 2026-12-28 |
|---|---|---|
| project | P0 | project row recorded: `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, active, version 4 |
| project_baseline (require_approved) | P0 | **not met** — `baselines.list` → `items: []` |
| contract | P0 | **not met** — only a draft SoAW `01a2b65a-a979-74f9-9901-3c96b2186b61`, approval null; no delivery contract |
| review | P0 | **not met** — `architecture.reviews_list` → `items: []` |
| waivers | P0 | no active waiver recorded (`architecture.waivers_list` → `items: []`) |
| pi_cadence | P0 | not measured in this session |
| wsjf | P0 | not measured in this session |
| demo_credits | P0 | not measured in this session |
| product_findings | P0 | not measured in this session |
| artefact_standard | P1 | **not met** — `architecture.artifacts_list` → `items: []`; 0 approved rows for the 4 mandatory artefact types |
| rework_resolution | P0 | not measured in this session |
| scope_coverage | P0 | scenarios and scope map declared; scenario receipt binds the manifest and harness at HEAD |

## What a work package's DoD needs

Per the work-package anchor bodies (#3868, #3869, #3870): the merged work-package PR, its merge
SHA and a passing receipt for every `@verify` scenario at that SHA (`work_package_acceptance/v1`).
None of the three anchors is delivered: all are OPEN, and the live WBS nodes are all `open` with
their acceptance criteria `met: false`.

## Not claimed

Passing scenarios are not project closure. The closure gate is not met; see
`docs/plans/ARCH-MODEL/closure-review.md`.

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- Evidence: `docs/plans/ARCH-MODEL/evidence.md`
- Closure review: `docs/plans/ARCH-MODEL/closure-review.md`
- Anchors: #3868, #3869, #3870
