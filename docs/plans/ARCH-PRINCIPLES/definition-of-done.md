---
document: ARCH-PRINCIPLES/definition-of-done
version: 1
status: prepared
project: ARCH-PRINCIPLES
category: definition-of-done
phase: G
plateau: capability
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Definition of Done

One row per scenario of `acceptance/programme/ARCH-PRINCIPLES.toml`, with the command and the
recorded result. The receipt `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` records all
four `status: passed`, `exit: 0` at source sha
`843619a91a910b3b93a50eab876e2c3a9826dd12` (recorded 2026-12-28T07:19:36Z); the four commands were
re-run at this pack's HEAD and each exited 0.

| Scenario (@verify) | Command | Result |
|---|---|---|
| ARCHPRINCIPLES.1 — PF-1 v5 catalogue agrees with snapshot and SPEC §3 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.1` | passed, exit 0 |
| ARCHPRINCIPLES.2 — every AP-01…AP-33 entry derived and realized | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.2` | passed, exit 0 |
| ARCHPRINCIPLES.3 — distinct approver decides the artefact gate | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.3` | passed, exit 0 |
| ARCHPRINCIPLES.4 — validated trace link to the operational record | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.4` | passed, exit 0 |

## Manifest gate checks — state on the live record

| Check | State |
|---|---|
| `ARCH-PRINCIPLES-project` | project row recorded, `active` (`projects.get`) |
| `ARCH-PRINCIPLES-baseline` | **not met** — no approved scope baseline (`pm.get` `baselines: []`) |
| `ARCH-PRINCIPLES-contract` | **not met** — no approved delivery contract; draft SoAW `01a2b65a-…` (`approval_id: null`) |
| `ARCH-PRINCIPLES-review` | **not met** — no Phase-G review (`architecture.reviews_list` `[]`) |
| `ARCH-PRINCIPLES-waivers` | no waiver recorded |
| `ARCH-PRINCIPLES-pi-cadence` | not evidenced in the live record read for this pack |
| `ARCH-PRINCIPLES-wsjf` | **not met** — live WBS nodes carry zero WSJF inputs (`wbs.list`) |
| `ARCH-PRINCIPLES-demo-credits` | not evidenced in the live record read for this pack |
| `ARCH-PRINCIPLES-product` | no open P0 product finding recorded in the live record read for this pack |
| `ARCH-PRINCIPLES-artefact-standard` | mandatory artefacts exist: principles catalogue approved; two diagrams approved |
| `ARCH-PRINCIPLES-rework` | no unresolved rework package recorded in the live record read for this pack |
| `ARCH-PRINCIPLES-scope-coverage` | manifest scope map covers RQ-04, RQ-06 and the 18 outputs; receipt binds the scenarios |

## Project-level DoD

The project-level Definition of Done is **not met**: the delivery record has no approved scope
baseline, no approved delivery contract, no Phase-G compliance review and no accepted WBS. The
tracked open work-package anchors are #3873 (WP0), #3874 (WP1) and #3875 (WP2).

## Links

- Manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
- Evidence: `docs/plans/ARCH-PRINCIPLES/evidence.md`
- Closure review: `docs/plans/ARCH-PRINCIPLES/closure-review.md`
