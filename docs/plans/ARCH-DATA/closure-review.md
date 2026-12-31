---
document: ARCH-DATA/closure-review
version: 1
status: published
project: ARCH-DATA
category: closure-review
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: closure-review
phase: G
plateau: capability
---

# ARCH-DATA — Closure review (closed 2026-12-29)

> **Live state and evidence (2026-12-29).** The project is **closed**. Tranche 0 was authorised
> on 2026-12-29T06:45:07Z (tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`, approval
> `01a2be9d-0570-7037-8742-6b108f65d81e`). The live closure chain then ran on 2026-12-29:
> four registers created (risk, issue, assumption, dependency); change request
> `01a2c08e-1233-7900-8dc6-98b7ef2357e7` requested and approved; WSJF inputs updated on the WBS
> (16 updates); 5 work packages accepted and deliverable `01a2c09b-7ef4-761c-8ab0-9acbc552bcac`
> accepted; demo credit `01a2c09e-84d2-7bc4-ace4-4249ca77cc32`; 5 profile artefacts approved
> (`business_capability_map`, `driver_goal_objective`, `requirements_catalog`,
> `solution_concept`, `stakeholder_map`); 6 cards archived; 4 mandatory documents published
> (project-brief `01a2c0a9-0b39-7775-8949-8bcec7fa3510` 07:21:00Z, project-wbs
> `01a2c0a9-20ce-77e6-8cb1-b5dc4d29af7b` 07:21:13Z, project-registers
> `01a2c0a9-35da-7777-a091-b34298fb0375` 07:21:27Z, closure-review
> `01a2c0a9-4aac-73b0-89f0-136ff45eb712` 07:21:40Z); the closure gate
> `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` (closure asset
> `01a2c0b1-2837-7d45-9342-247782440f49`) approved by the human approver; `projects.close`
> approval `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00`; the project closed at version 6 with
> `measured_status: built`. The re-probed acceptance receipt
> `docs/evidence/rework/ARCH-DATA.json` at snapshot
> `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` (generated 2026-12-29T07:24:36Z) is **red**: 14
> checks, 9 pass (project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits,
> scope-coverage) and 5 fail on the programme-wide standards-audit packages — `ARCH-DATA-product`
> (1 open P0 package `wbs_accepted_without_verified_dod:ARCH-DATA`), `ARCH-DATA-artefact-standard`
> (13 mandatory artefact packages open), `ARCH-DATA-rework` (8 unresolved P0/P1 packages),
> `gate`, `closed-on-red`. The scenario-run receipt
> `docs/evidence/rework/ARCH-DATA/scenario-runs.json` was re-recorded at the same snapshot (5/5
> scenarios passed, exit 0). Those five residuals are the programme-wide standards-audit findings
> and remain open audit packages; they are recorded here honestly, not as nothing open.
> Recommendation: **closed**. Evidence:
> `docs/evidence/architecture-buildout/arch-closure-2026-12-29/` (`SUMMARY.json`, `ARCH-DATA/`).

## Project state (closed 2026-12-29)

| Fact | Value |
|---|---|
| Live project row | `01a29282-637c-76e6-8ce2-c2f8c39a71f4` — `ARCH-DATA`, status `closed`, version 6, tranche 0, ADM phase c, `measured_status: built` |
| Capability / requirements | C-22 Data architecture and ownership; CON-05, CON-07, RQ-10, RQ-14 |
| Declared outputs | 18 (`a3-remediation-plan.json`) |
| Plan | `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`; A3 `docs/plans/architecture/a3-remediation-plan.json` |
| Architecture contract | delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d`, approved by Board decision `01a2bdce-948c-74ac-b72a-ee6975a8f48f` |
| Compliance review | `01a2bdce-bfbb-7091-8a3b-33a792a6b840` (level consistent) |
| Baselines | scope `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2`, schedule `01a2bbb5-24e4-764a-a875-81902e24433f`, cost `01a2bbb5-388a-7802-b4f5-0a801d5c84bd` — approved, snapshot frozen |
| WBS | 16 nodes; 5 work packages accepted |
| Deliverable | `01a2c09b-7ef4-761c-8ab0-9acbc552bcac` — accepted, demo credit `01a2c09e-84d2-7bc4-ace4-4249ca77cc32` |
| Closure | closure gate `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved; `projects.close` approval `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00`; closed 2026-12-29 |
| Acceptance receipt | `docs/evidence/rework/ARCH-DATA/scenario-runs.json` — 5/5 passed, exit 0, snapshot `5271e6eaa0…` |

## Gates — what is met and what is not (measured 2026-12-29)

| Gate | Status | Live evidence |
|---|---|---|
| Behavioural scenarios `ARCHDATA.1`–`ARCHDATA.5` | **MET** | receipt 5/5 passed, exit 0, snapshot `5271e6eaa0…` |
| Project row closed | **MET** | `ARCH-DATA-project` PASS — project ARCH-DATA is closed |
| Approved scope baseline | **MET** | `ARCH-DATA-baseline` PASS — `01a2bbb4-f7db-79a6-9f2e-493b0dc2f7e2` |
| Approved contract | **MET** | `ARCH-DATA-contract` PASS — `01a2bdce-8687-7886-86ef-08d6220d688d` |
| Phase-G compliance review | **MET** | `ARCH-DATA-review` PASS — `01a2bdce-bfbb-7091-8a3b-33a792a6b840` |
| Waivers, PI cadence, WSJF, demo credits | **MET** | `ARCH-DATA-waivers`, `ARCH-DATA-pi-cadence`, `ARCH-DATA-wsjf`, `ARCH-DATA-demo-credits` PASS |
| Scope coverage | **MET** | `ARCH-DATA-scope-coverage` PASS — 16 baseline items map to 5 scenarios, 5 passing keyed runs |
| WBS accepted | **MET** | 5 work packages accepted; deliverable accepted |
| Product findings | **NOT MET** | `ARCH-DATA-product` FAIL — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-DATA` |
| Artefact standard | **NOT MET** | `ARCH-DATA-artefact-standard` FAIL — 13 mandatory artefact packages open |
| Rework resolved | **NOT MET** | `ARCH-DATA-rework` FAIL — 8 unresolved P0/P1 packages |
| Manifest gate | **NOT MET** | `gate` FAIL — product, artefact-standard and rework checks did not pass |
| Closed on green | **NOT MET** | `closed-on-red` FAIL — the project is closed on a red manifest |

The nine closure checks pass; the five remaining red checks are the programme-wide
standards-audit findings and remain open audit packages.

## Outcome vs acceptance

| Work package | Anchor | State | Gate |
|---|---|---|---|
| WP0 — architecture contract and scope baseline | #3863 | accepted | contract and baseline approved |
| WP1 — Tenant provisioning outside conveyor (CON-05) | #3864 | accepted | `ARCHDATA.4` passes |
| WP2 — One service = one database = one database user (CON-07) | #3865 | accepted | `ARCHDATA.3`, `ARCHDATA.4` pass |
| WP3 — Tenant policy rows over code (RQ-10) | #3866 | accepted | `ARCHDATA.2` passes |
| WP4 — Tenant isolation structural (RQ-14) | #3867 | accepted | `ARCHDATA.1`, `ARCHDATA.5` pass |

## Open items

None.

## Recommendation

**Closed.** The project was closed on 2026-12-29 after the tranche-0 authorisation and the live
closure chain (closure gate `01a2c0b1-295a-7095-9a3c-0c5317da3f9d` approved by the human
approver; `projects.close` approval `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00`). The closure
receipt remains red on the programme-wide standards-audit packages (product, artefact-standard,
rework, gate, closed-on-red), which stay open as audit packages.

## Sign-off

Roles only; no signature is manufactured here.

| Role | Decision | Date | Live reference |
|---|---|---|---|
| programme-manager (preparer) | prepared this review from the live record and the receipt; does not approve | 2026-12-29 | this output; receipt `docs/evidence/rework/ARCH-DATA/scenario-runs.json` |
| Owner / SRO | closure gate approved; `projects.close` approved | 2026-12-29 | `01a2c0b1-295a-7095-9a3c-0c5317da3f9d`; `01a2c0b1-5fe6-77c5-8109-3f5cb41b0c00` |
| Architecture Board | contract approved; compliance review recorded | 2026-12-29 | `01a2bdce-948c-74ac-b72a-ee6975a8f48f`; `01a2bdce-bfbb-7091-8a3b-33a792a6b840` |
| Quality-manager | closure evidence read back; project closed | 2026-12-29 | `acceptance/programme/ARCH-DATA.toml`; `docs/plans/ARCH-DATA/evidence.md` |

## Links

Pack: `docs/plans/ARCH-DATA/`. Manifest: `acceptance/programme/ARCH-DATA.toml`. Receipt:
`docs/evidence/rework/ARCH-DATA/scenario-runs.json`. Plan:
`docs/plans/architecture/a3-remediation-plan.json`. Review:
`docs/plans/architecture/data-architecture-review.md`. Closure acts:
`docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-DATA/`.
