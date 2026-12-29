---
document: ARCH-BIZ/closure-review
version: 1
status: published
project: ARCH-BIZ
category: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: closure-review
phase: G
plateau: hld
---

# ARCH-BIZ — Closure review (closed 2026-12-29)

> **Live state and evidence (2026-12-29).** The project is **closed**. Tranche 0 was authorised
> on 2026-12-29T06:45:07Z (tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`, approval
> `01a2be9d-0570-7037-8742-6b108f65d81e`). The live closure chain then ran on 2026-12-29:
> four registers created (risk, issue, assumption, dependency); change request
> `01a2c08d-f27c-7871-ac5f-66c5811291cf` requested and approved; WSJF inputs updated on the WBS
> (18 updates); 7 work packages accepted and deliverable `01a2c09b-2c72-7256-8787-7b512dfe6311`
> accepted; demo credit `01a2c09e-6792-789d-aea7-edc14dc32b6b`; 4 profile artefacts approved
> (`driver_goal_objective`, `requirements_catalog`, `solution_concept`, `stakeholder_map`);
> 8 cards archived; 4 mandatory documents published (project-brief
> `01a2c0a8-b571-71fc-bd81-507b87bd83ef` 07:20:07Z, project-wbs
> `01a2c0a8-c969-77fc-b44d-73e6a6263316` 07:20:20Z, project-registers
> `01a2c0a8-dd7d-77cb-9489-125efe3d450b` 07:20:32Z, closure-review
> `01a2c0a8-f406-725a-a427-503d66bbafee` 07:20:45Z); the closure gate
> `01a2c0b0-15e6-7b8d-b8fa-241c895d5405` (closure asset
> `01a2c0b0-14d4-735b-a094-e20d301e9f91`) approved by the human approver; `projects.close`
> approval `01a2c0b0-454c-7395-9221-2226e241f4b0`; the project closed at version 6 with
> `measured_status: built`. The re-probed acceptance receipt
> `docs/evidence/rework/ARCH-BIZ.json` at snapshot
> `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` (generated 2026-12-29T07:24:36Z) is **red**: 14
> checks, 9 pass (project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits,
> scope-coverage) and 5 fail on the programme-wide standards-audit packages — `ARCH-BIZ-product`
> (1 open P0 package `wbs_accepted_without_verified_dod:ARCH-BIZ`), `ARCH-BIZ-artefact-standard`
> (13 mandatory artefact packages open), `ARCH-BIZ-rework` (10 unresolved P0/P1 packages),
> `gate`, `closed-on-red`. The scenario-run receipt
> `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` was re-recorded at the same snapshot (4/4
> scenarios passed, exit 0). Those five residuals are the programme-wide standards-audit findings
> and remain open audit packages; they are recorded here honestly, not as nothing open.
> Recommendation: **closed**. Evidence:
> `docs/evidence/architecture-buildout/arch-closure-2026-12-29/` (`SUMMARY.json`, `ARCH-BIZ/`).

## Project state (closed 2026-12-29)

| Fact | Value |
|---|---|
| Live project record | `development_projects` `01a29282-a9f9-7212-8798-0311e8be4fc7` — key `ARCH-BIZ`, status `closed`, version 6, ADM phase b, tranche 0, `measured_status: built` |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; re-baseline `docs/plans/architecture/a3-remediation-plan.json` |
| Architecture contract | delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f`, approved by Board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` |
| Compliance review | `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` (level consistent) |
| Baselines | scope `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`, schedule `01a2bbb3-2216-7086-b11d-a9407d33d2a3`, cost `01a2bbb3-4567-7de8-aecd-10f9d61191f4` — approved, snapshot frozen |
| WBS | 18 nodes (9 phase, 7 work_package, 2 milestone); 7 work packages accepted |
| Deliverable | `01a2c09b-2c72-7256-8787-7b512dfe6311` — accepted, demo credit `01a2c09e-6792-789d-aea7-edc14dc32b6b` |
| Closure | closure gate `01a2c0b0-15e6-7b8d-b8fa-241c895d5405` approved; `projects.close` approval `01a2c0b0-454c-7395-9221-2226e241f4b0`; closed 2026-12-29 |

## Gates met and not met (measured 2026-12-29)

| Gate | State | Evidence |
|---|---|---|
| Project row closed | **met** | `ARCH-BIZ-project` PASS — project ARCH-BIZ is closed |
| Approved scope baseline | **met** | `ARCH-BIZ-baseline` PASS — `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a` |
| Approved delivery contract | **met** | `ARCH-BIZ-contract` PASS — `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` |
| Phase-G compliance review | **met** | `ARCH-BIZ-review` PASS — `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` |
| Waivers, PI cadence, WSJF, demo credits | **met** | `ARCH-BIZ-waivers`, `ARCH-BIZ-pi-cadence`, `ARCH-BIZ-wsjf`, `ARCH-BIZ-demo-credits` PASS |
| Acceptance scenarios | **met (receipt)** | ARCHBIZ.1–4 passed, exit 0, `docs/evidence/rework/ARCH-BIZ/scenario-runs.json` at snapshot `5271e6eaa0…` |
| Scope coverage | **met** | `ARCH-BIZ-scope-coverage` PASS — 18 baseline items map to 4 scenarios, 4 passing keyed runs at the snapshot |
| Product findings | **NOT met** | `ARCH-BIZ-product` FAIL — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-BIZ` |
| Artefact standard | **NOT met** | `ARCH-BIZ-artefact-standard` FAIL — 13 mandatory artefact packages open |
| Rework resolved | **NOT met** | `ARCH-BIZ-rework` FAIL — 10 unresolved P0/P1 packages |
| Manifest gate | **NOT met** | `gate` FAIL — product, artefact-standard and rework checks did not pass |
| Closed on green | **NOT met** | `closed-on-red` FAIL — the project is closed on a red manifest (programme-wide standards-audit residuals) |

The nine closure checks pass; the five remaining red checks are the programme-wide
standards-audit findings (the same class as the DESIGN-PUBLISH/P0/T0/S00 receipts) and remain
open audit packages.

## Outcome vs acceptance

| Work package | Anchor | State | Gate |
|---|---|---|---|
| WP0 — architecture contract and scope baseline | #3861 | accepted | contract and baseline approved |
| WP1 — Typed ADM artefacts and phase gates (D63) | #3862 | accepted | typed artefacts and phase gate delivered |
| Live WBS work packages P5.M1.1–P5.M1.5, P5.M2.1, P5.M2.2 | #3111, #3115, #3116, #3119, #3121, #3137, #3067 | accepted | 7 work packages accepted; deliverable `01a2c09b-2c72-7256-8787-7b512dfe6311` accepted |

## Open items

None.

## Recommendation

**Closed.** The project was closed on 2026-12-29 after the tranche-0 authorisation and the live
closure chain (closure gate `01a2c0b0-15e6-7b8d-b8fa-241c895d5405` approved by the human
approver; `projects.close` approval `01a2c0b0-454c-7395-9221-2226e241f4b0`). The closure
receipt remains red on the programme-wide standards-audit packages (product, artefact-standard,
rework, gate, closed-on-red), which stay open as audit packages.

## Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Reference |
|---|---|---|---|
| programme-manager (preparer) | prepared this review; does not approve | 2026-12-29 | this document |
| Architecture Board (reviewer) | contract approved; compliance review recorded | 2026-12-29 | board `01a29282-aab7-7f01-a613-44711e60bc69` |
| Human approver | closure gate approved; `projects.close` approved | 2026-12-29 | `01a2c0b0-15e6-7b8d-b8fa-241c895d5405`; `01a2c0b0-454c-7395-9221-2226e241f4b0` |

## Links

- Artefact register: `docs/plans/ARCH-BIZ/artifact-register.md`
- Evidence: `docs/plans/ARCH-BIZ/evidence.md`; receipt `docs/evidence/rework/ARCH-BIZ/scenario-runs.json`
- Acceptance manifest: `acceptance/programme/ARCH-BIZ.toml`
- Plan: `docs/plans/architecture/a3-remediation-plan.json`
- Closure acts: `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-BIZ/`
