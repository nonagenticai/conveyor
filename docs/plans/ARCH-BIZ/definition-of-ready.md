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

## Issue-content readiness (closed 2026-12-29)

- Anchors #3861 and #3862 were discharged; their work packages are accepted.
- The live WBS has 18 nodes; all 7 work packages were accepted on 2026-12-29 and the deliverable
  `01a2c09b-2c72-7256-8787-7b512dfe6311` is accepted.
- The project row is `closed`, version 6, ADM phase b, tranche 0, `measured_status: built`.
- The earlier blockers are resolved: approved scope baseline `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`,
  approved delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f`, Phase-G review
  `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72`, WSJF inputs on the WBS, closure gate
  `01a2c0b0-15e6-7b8d-b8fa-241c895d5405` approved. The programme-wide standards-audit packages
  (product, artefact-standard, rework) remain open audit packages.
