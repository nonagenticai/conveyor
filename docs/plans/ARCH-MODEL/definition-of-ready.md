---
document: ARCH-MODEL/definition-of-ready
version: 1
status: draft
project: ARCH-MODEL
category: definition-of-ready
phase: A
plateau: PSA
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Definition of Ready

INVEST per work package (the three A3 re-baseline anchors #3868, #3869, #3870), each with
evidence read from `docs/plans/architecture/a3-remediation-plan.json`, the anchor issue bodies
(read 2026-12-28) and `acceptance/programme/ARCH-MODEL.toml`.

## Project-level readiness

| Criterion | Evidence |
|---|---|
| Independent | Capability-level delivery of C-18; owns no application-service, component, interface or data subject (contract body `boundary`). |
| Negotiable | The outcome is the six acceptance scenarios; internal implementation is settled at delivery. |
| Valuable | Delivers C-18 Strategy and motivation modelling under RQ-04 and RQ-12 (`a2-trace-matrix.json`). |
| Estimable | A3 plan names 3 work packages with outputs, requirements and scenario ids; harnesses exist for all six scenarios. |
| Small | Three work packages: #3868 (contract and scope baseline), #3869 (RQ-04 trace links), #3870 (RQ-12 strategy claim evidence). |
| Testable | Six `@verify` scenarios ARCHMODEL.1–6 bound to `scripts/ci/tests/arch_projects_acceptance_proof.sh`; receipt at HEAD. |

## Per work package

| Criterion | #3868 (d0cac381) | #3869 (37224e68) | #3870 (14c49271) |
|---|---|---|---|
| Independent | no `needs` prerequisite in the A3 plan | no `needs` prerequisite | no `needs` prerequisite |
| Negotiable | outcome: contract and scope baseline; output `ARCH-MODEL:architecture-design` | outcome: Requirements Catalog types and trace links; output `ARCH-MODEL:project-brief` | outcome: Strategy claim evidence and person approval (M8); output `ARCH-MODEL:inception-analysis` |
| Valuable | requirement RQ-04; capability C-18 | requirement RQ-04 | requirement RQ-12 |
| Estimable | scenarios and outputs recorded in the A3 plan | same | same |
| Small | one work package = one PR (branch `wp/ARCH-MODEL-d0cac381-architecture-contract-and-scope-baseline`) | one PR (branch `wp/ARCH-MODEL-37224e68-requirements-catalog-types-and-trace-links-rq-04`) | one PR (branch `wp/ARCH-MODEL-14c49271-strategy-claim-evidence-and-person-approval-m8-r`) |
| Testable | the four delivery artefacts live on the PR body; `@verify` tags bind to tagged tests at the PR head | same | same |

## What is not ready

- The anchor issues are **OPEN** and carry no acceptance receipt of their own; the A3 status of
  each work package is `open`.
- No approved scope baseline exists (`baselines.list` → `items: []`); the anchor bodies state a PR
  is admitted only when the project is in the authorised active tranche with an accepted scope
  baseline and every `needs` prerequisite is accepted.
- The live WBS nodes (P4.M1.1 … P4.M3.3, all `open`) are not accepted; their milestone
  acceptance criteria read `met: false`.

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- A3 plan: `docs/plans/architecture/a3-remediation-plan.json`
- Stories: `docs/plans/ARCH-MODEL/user-stories.md`
- Criteria: `docs/plans/ARCH-MODEL/acceptance-criteria.md`
- Done: `docs/plans/ARCH-MODEL/definition-of-done.md`
- Anchors: #3868, #3869, #3870
