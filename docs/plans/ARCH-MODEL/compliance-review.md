---
document: ARCH-MODEL/compliance-review
version: 1
status: prepared
project: ARCH-MODEL
category: compliance-review
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Phase-G compliance review (recorded 2026-12-29)

> **Recorded.** The live record carries the Phase-G compliance review
> `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent) against the approved delivery
> contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344`, approved by Board decision
> `01a2bdce-e4ac-77cd-b6d3-e533754150fb`. The re-probed receipt
> `docs/evidence/rework/ARCH-MODEL.json` at snapshot `5271e6eaa0…` records `ARCH-MODEL-contract`
> and `ARCH-MODEL-review` PASS. The project is closed (2026-12-29, version 6,
> `measured_status: built`).

## 1. Subject

The Phase-G compliance review's subject is the **live delivery contract**
`01a2bdce-d5a1-78f8-9833-0d2bd545c344` (v2, declaring `architecture.*` enacting actions),
approved by the Architecture Board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`. The earlier
`statement_of_architecture_work` `01a2b65a-a979-74f9-9901-3c96b2186b61` (`status: draft`) is not
the live contract.

- **Not the subject:** the Statement of Architecture Work
  (`docs/plans/ARCH-MODEL/statement-of-architecture-work.md`).
- **Live project:** `01a29282-86e1-788b-8aaf-0b0dae1aa37d` — ARCH-MODEL, closed, version 6,
  tranche 0, ADM phase `a`, plateau `psa`, `measured_status: built`.
- **Closure recorded:** scope baseline `01a2bbb5-e770-776e-acc0-33ba7eff8c23` (schedule
  `01a2bbb5-fc48-796c-8353-45a651b88e70`, cost `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e`), charter
  asset `01a2bbb5-b11d-7c4f-b062-f7bb9ec28667`, closure gate
  `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` approved, `projects.close` approval
  `01a2c0b1-cc84-7281-9407-5b2371e83142`.

## 2. Evidence assembled

| Evidence | State (closed 2026-12-29) |
|---|---|
| Acceptance manifest `acceptance/programme/ARCH-MODEL.toml` | present: 12 gate checks, 6 scenarios ARCHMODEL.1–6, scope map |
| Scenario receipt `docs/evidence/rework/ARCH-MODEL/scenario-runs.json` | present: six runs passed, exit 0, snapshot `5271e6eaa0…`; ARCP.2 digests match HEAD |
| Proof harness `scripts/ci/tests/arch_projects_acceptance_proof.sh` | present; ARCHMODEL.1–6 bound to six canonical harnesses |
| Programme model mirror `docs/architecture/programme/manifest.json` | present: `status: published`, `content_hash: 2bceed08…f4308` |
| Approved scope baseline | `01a2bbb5-e770-776e-acc0-33ba7eff8c23` (snapshot frozen) |
| Approved delivery contract | `01a2bdce-d5a1-78f8-9833-0d2bd545c344` (Board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb`) |
| Approved `architecture_artifact` rows | 4 profile artefacts approved in the closure chain: `driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map` |
| Phase-G review row | `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent) |
| Waivers | 0 active (`ARCH-MODEL-waivers` PASS) |

## 3. Evidence table

| Artefact | Live id | Status | Evidence ref |
|---|---|---|---|
| ARCH-MODEL-A0 project-brief | `01a2c0a9-60d5-73a3-ab13-cdd58bce26a5` | published 2026-12-29 | `docs/plans/ARCH-MODEL/project-brief.md` |
| ARCH-MODEL-A1 evidence | not recorded | prepared | `docs/plans/ARCH-MODEL/evidence.md` |
| ARCH-MODEL-A2 inception-analysis | not recorded | draft | `docs/plans/ARCH-MODEL/inception-analysis.md` |
| ARCH-MODEL-A3 architecture-analysis | not recorded | draft | `docs/plans/ARCH-MODEL/architecture-analysis.md` |
| ARCH-MODEL-A4 architecture-design | not recorded | draft | `docs/plans/ARCH-MODEL/architecture-design.md` |
| ARCH-MODEL-A5 architecture-artifact | 4 profile artefacts approved | approved | `docs/plans/ARCH-MODEL/artifact-register.md` |
| ARCH-MODEL-A6 statement-of-architecture-work | `01a2b65a-a979-74f9-9901-3c96b2186b61` (draft row) | draft | `docs/plans/ARCH-MODEL/statement-of-architecture-work.md` |
| ARCH-MODEL-A7 delivery-contract | `01a2bdce-d5a1-78f8-9833-0d2bd545c344` | approved | `docs/plans/ARCH-MODEL/delivery-contract.md` |
| ARCH-MODEL-A8 compliance-review | `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` | recorded | this file |
| ARCH-MODEL-A9 project-wbs | `01a2c0a9-75d5-776b-8c28-64f34ae92e57` | published 2026-12-29 | `docs/plans/ARCH-MODEL/project-wbs-baseline-registers.md` |
| ARCH-MODEL-A10 project-baseline | `01a2bbb5-e770-776e-acc0-33ba7eff8c23` | approved | same file (baseline) |
| ARCH-MODEL-A11 project-registers | `01a2c0a9-8b09-71da-8ccb-7af874136245` | published 2026-12-29 | same file + `artifact-register.md` |
| ARCH-MODEL-A12 change-control | change `01a2c08e-31a9-7075-a799-256d3264855f` | approved | `docs/plans/ARCH-MODEL/change-control.md` |
| ARCH-MODEL-A13–A16 user-stories … definition-of-done | not recorded | draft / prepared | `docs/plans/ARCH-MODEL/user-stories.md`, `acceptance-criteria.md`, `definition-of-ready.md`, `definition-of-done.md` |
| ARCH-MODEL-A17 closure-review | `01a2c0a9-9f65-7265-924a-43aed963f0ca` | published 2026-12-29 | `docs/plans/ARCH-MODEL/closure-review.md` |

## 4. Review method

The review was executed against the live approved delivery contract
`01a2bdce-d5a1-78f8-9833-0d2bd545c344`. The six acceptance scenarios pass at the snapshot and
the receipt binds the manifest and harness digests (ARCP.2 passes). The nine closure checks pass
(project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits, scope-coverage);
five remain red on the programme-wide standards-audit packages (product, artefact-standard 8,
rework 10, gate, closed-on-red).

## 5. Level determination

**Level consistent.** The Phase-G compliance review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5`
records one level against the live delivery contract; `ARCH-MODEL-contract` and
`ARCH-MODEL-review` pass.

## 6. What this document does not decide

- No waiver is requested or accepted.
- No owner, SRO or Board signature is manufactured here; the human approver closed the project
  through the closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9`.
- The project closed on 2026-12-29; the programme-wide standards-audit packages remain open audit
  packages in `docs/evidence/rework/ARCH-MODEL.json`.

## 7. Sign-off

| Role | Act | Decision | Date | Live reference |
|---|---|---|---|---|
| programme-architect (preparer) | prepared this review and the evidence list | prepared | 2026-12-29 | this document |
| Board (reviewer) | reviewed the artefact set and determined a level | consistent | 2026-12-29 | `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` |
| Human approver | closure gate approved; `projects.close` approved | approved | 2026-12-29 | `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9`; `01a2c0b1-cc84-7281-9407-5b2371e83142` |

## 8. Links

- Register: `docs/plans/ARCH-MODEL/artifact-register.md`
- Delivery contract: `docs/plans/ARCH-MODEL/delivery-contract.md`
- Evidence: `docs/plans/ARCH-MODEL/evidence.md`
- Closure review: `docs/plans/ARCH-MODEL/closure-review.md`
- Closure acts: `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-MODEL/`
