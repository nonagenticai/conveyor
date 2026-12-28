---
document: ARCH-BIZ/definition-of-ready
version: 1
status: draft
project: ARCH-BIZ
category: definition-of-ready
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
phase: b
plateau: hld
---

# ARCH-BIZ — Definition of Ready (INVEST)

The delivery-item standard of `docs/SPEC_V2.md` §5.8. The rows below are the project-level
readiness of the ARCH-BIZ work package anchors #3861 and #3862.

| Criterion | Evidence |
|---|---|
| Independent | The A3 plan declares the project's `needs: []`; both work packages (`b9e20b7d…`, `e2e77d57…`) carry requirement RQ-02 only. |
| Negotiable | The outcome is fixed by the acceptance manifest; the delivery shape of each work package is settled at delivery. |
| Valuable | The capability C-02 (Enterprise architecture design (ADM)) is the programme's own architecture practice (`docs/plans/architecture/capability-model.md:81`). |
| Estimable | The WBS skeleton names two phases and two work packages; the 18 declared outputs are enumerated in the A3 plan; the four scenarios are bound to a committed harness. |
| Small | Two work-package anchors (#3861 contract and scope baseline; #3862 Typed ADM artefacts and phase gates (D63)); seven live work packages under the two milestones M1 and M2. |
| Testable | `acceptance/programme/ARCH-BIZ.toml` binds 4 behavioural scenarios ARCHBIZ.1–4 with unique `@verify` ids to `scripts/ci/tests/arch_projects_acceptance_proof.sh`. |

## Issue-content readiness (measured 2026-12-28)

- Anchors #3861 and #3862 are OPEN, each labelled `work-package`, `ARCH-BIZ` and its `wp:<uuid>`.
- The live WBS has 18 nodes, all open, with acceptance criteria `met: false`.
- The project row is `active`, ADM phase b, tranche 0.
- Open blockers before delivery: no approved scope baseline (`baselines.list` 0 rows), no approved
  delivery contract (only draft SoAW `01a2b65a-76f8-77e2-9f3b-baf83ce988de`), no Phase-G review
  (`architecture.reviews_list` 0 rows), 9 WBS nodes with zero WSJF inputs, 8 open mandatory
  artefact packages, 8 unresolved P0/P1 rework packages.
