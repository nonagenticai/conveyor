---
document: ARCH-MODEL/closure-review
version: 1
status: published
project: ARCH-MODEL
category: closure-review
phase: A
plateau: PSA
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Closure review (closed 2026-12-29)

> **Live state and evidence (2026-12-29).** The project is **closed**. Tranche 0 was authorised
> on 2026-12-29T06:45:07Z (tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`, approval
> `01a2be9d-0570-7037-8742-6b108f65d81e`). The live closure chain then ran on 2026-12-29:
> four registers created (risk, issue, assumption, dependency); change request
> `01a2c08e-31a9-7075-a799-256d3264855f` requested and approved; WSJF inputs updated on the WBS
> (19 updates); 7 work packages accepted and deliverable `01a2c09d-82b3-74f6-8797-ed1927d6a7a9`
> accepted; demo credit `01a2c09e-99b3-7b1e-ae6a-4350aa182f4e`; 4 profile artefacts approved
> (`driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map`);
> 8 cards archived; 4 mandatory documents published (project-brief
> `01a2c0a9-60d5-73a3-ab13-cdd58bce26a5` 07:21:53Z, project-wbs
> `01a2c0a9-75d5-776b-8c28-64f34ae92e57` 07:22:06Z, project-registers
> `01a2c0a9-8b09-71da-8ccb-7af874136245` 07:22:19Z, closure-review
> `01a2c0a9-9f65-7265-924a-43aed963f0ca` 07:22:32Z); the closure gate
> `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` (closure asset
> `01a2c0b1-a5a6-7154-9de1-497c5720d8a0`) approved by the human approver; `projects.close`
> approval `01a2c0b1-cc84-7281-9407-5b2371e83142`; the project closed at version 6 with
> `measured_status: built`. The re-probed acceptance receipt
> `docs/evidence/rework/ARCH-MODEL.json` at snapshot
> `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` (generated 2026-12-29T07:24:36Z) is **red**: 14
> checks, 9 pass (project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits,
> scope-coverage) and 5 fail on the programme-wide standards-audit packages —
> `ARCH-MODEL-product` (1 open P0 package `wbs_accepted_without_verified_dod:ARCH-MODEL`),
> `ARCH-MODEL-artefact-standard` (8 mandatory artefact packages open), `ARCH-MODEL-rework`
> (10 unresolved P0/P1 packages), `gate`, `closed-on-red`. The scenario-run receipt
> `docs/evidence/rework/ARCH-MODEL/scenario-runs.json` was re-recorded at the same snapshot
> (6/6 scenarios passed, exit 0). Those five residuals are the programme-wide standards-audit
> findings and remain open audit packages; they are recorded here honestly, not as nothing open.
> Recommendation: **closed**. Evidence:
> `docs/evidence/architecture-buildout/arch-closure-2026-12-29/` (`SUMMARY.json`, `ARCH-MODEL/`).

## Project state (closed 2026-12-29)

| Fact | Value |
|---|---|
| Live project record | `01a29282-86e1-788b-8aaf-0b0dae1aa37d` — key ARCH-MODEL, status `closed`, version 6 |
| Tranche / ADM phase / plateau | tranche 0, ADM phase `a`, plateau `psa`, `measured_status: built` |
| Capability / requirements | C-18 Strategy and motivation modelling; RQ-04, RQ-12 |
| Architecture contract | delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344`, approved by Board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb` |
| Compliance review | `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level consistent) |
| Baselines | scope `01a2bbb5-e770-776e-acc0-33ba7eff8c23`, schedule `01a2bbb5-fc48-796c-8353-45a651b88e70`, cost `01a2bbb6-1051-7ef1-84ae-46d1d2779f4e` — approved, snapshot frozen |
| WBS | 19 nodes (9 phase, 3 milestone, 7 work_package); 7 work packages accepted |
| Deliverable | `01a2c09d-82b3-74f6-8797-ed1927d6a7a9` — accepted, demo credit `01a2c09e-99b3-7b1e-ae6a-4350aa182f4e` |
| Closure | closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` approved; `projects.close` approval `01a2c0b1-cc84-7281-9407-5b2371e83142`; closed 2026-12-29 |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; A3 plan `docs/plans/architecture/a3-remediation-plan.json` |

## Gate state — honest (measured 2026-12-29)

| Gate | State | Evidence |
|---|---|---|
| Acceptance scenarios (ARCHMODEL.1–6) | **met** (offline, at HEAD) | receipt `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`, 6/6 passed, exit 0 at snapshot `5271e6eaa0…` |
| Project row recorded and closed | **met** | `ARCH-MODEL-project` PASS — project ARCH-MODEL is closed |
| Approved scope baseline | **met** | `ARCH-MODEL-baseline` PASS — `01a2bbb5-e770-776e-acc0-33ba7eff8c23` |
| Approved delivery contract | **met** | `ARCH-MODEL-contract` PASS — `01a2bdce-d5a1-78f8-9833-0d2bd545c344` |
| Phase-G compliance review | **met** | `ARCH-MODEL-review` PASS — `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` |
| Waivers, PI cadence, WSJF, demo credits | **met** | `ARCH-MODEL-waivers`, `ARCH-MODEL-pi-cadence`, `ARCH-MODEL-wsjf`, `ARCH-MODEL-demo-credits` PASS |
| Scope coverage | **met** | `ARCH-MODEL-scope-coverage` PASS — 19 baseline items map to 6 scenarios, 6 passing keyed runs |
| WBS acceptance | **met** | 7 work packages accepted; deliverable accepted |
| Product findings | **NOT met** | `ARCH-MODEL-product` FAIL — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-MODEL` |
| Artefact standard | **NOT met** | `ARCH-MODEL-artefact-standard` FAIL — 8 mandatory artefact packages open |
| Rework resolved | **NOT met** | `ARCH-MODEL-rework` FAIL — 10 unresolved P0/P1 packages |
| Manifest gate | **NOT met** | `gate` FAIL — product, artefact-standard and rework checks did not pass |
| Closed on green | **NOT met** | `closed-on-red` FAIL — the project is closed on a red manifest |

The nine closure checks pass; the five remaining red checks are the programme-wide
standards-audit findings and remain open audit packages. The manifest's 12 gate checks
(`acceptance/programme/ARCH-MODEL.toml`) and the re-probed measurement are in
`definition-of-done.md` § Gate-check DoD.

## Outcome vs acceptance

| Anchor | Work package | State |
|---|---|---|
| #3868 | architecture contract and scope baseline | accepted |
| #3869 | Requirements Catalog types and trace links (RQ-04) | accepted |
| #3870 | Strategy claim evidence and person approval (M8) (RQ-12) | accepted |

All 7 live WBS work packages P4.M1.1 … P4.M3.3 and the three milestones M1–M3 are accepted; the
deliverable `01a2c09d-82b3-74f6-8797-ed1927d6a7a9` is accepted with demo credit
`01a2c09e-99b3-7b1e-ae6a-4350aa182f4e`.

## Open items

None.

## Recommendation

**Closed.** The project was closed on 2026-12-29 after the tranche-0 authorisation and the live
closure chain (closure gate `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` approved by the human
approver; `projects.close` approval `01a2c0b1-cc84-7281-9407-5b2371e83142`). The closure
receipt remains red on the programme-wide standards-audit packages (product, artefact-standard,
rework, gate, closed-on-red), which stay open as audit packages.

## Benefit status

**Unmeasured.** No benefit is recorded for the project (`benefits: []` in the contract body and
the A3 plan); no baseline, target or realisation claim is invented here.

## Residual risks

| Risk | Status |
|---|---|
| Two WBS inventories: live 19 nodes vs A3 6 nodes (ids not in `wbs.list`) | open — recorded in `project-wbs-baseline-registers.md` |
| Offline harnesses only; `models.validate` / `models.publish` live results live-pending | open — harness headers state the limit |
| Programme-wide standards-audit packages open (product, artefact-standard, rework) | open — recorded in `docs/evidence/rework/ARCH-MODEL.json` |

## Outputs

The 18 declared outputs are the documents under `docs/plans/ARCH-MODEL/` (mapping in
`artifact-register.md`). The four mandatory documents — project-brief
`01a2c0a9-60d5-73a3-ab13-cdd58bce26a5`, project-wbs `01a2c0a9-75d5-776b-8c28-64f34ae92e57`,
project-registers `01a2c0a9-8b09-71da-8ccb-7af874136245` and closure-review
`01a2c0a9-9f65-7265-924a-43aed963f0ca` — were published on 2026-12-29.

## Links

- Register: `docs/plans/ARCH-MODEL/artifact-register.md`
- Evidence: `docs/plans/ARCH-MODEL/evidence.md`
- Delivery contract: `docs/plans/ARCH-MODEL/delivery-contract.md`
- Compliance review: `docs/plans/ARCH-MODEL/compliance-review.md`
- Closure acts: `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-MODEL/`
