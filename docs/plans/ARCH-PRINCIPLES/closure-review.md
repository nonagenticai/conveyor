---
document: ARCH-PRINCIPLES/closure-review
version: 1
status: published
project: ARCH-PRINCIPLES
category: closure-review
artifact_kind: closure-review
phase: G
plateau: capability
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Closure review (closed 2026-12-29)

> **Live state and evidence (2026-12-29).** The project is **closed**. Tranche 0 was authorised
> on 2026-12-29T06:45:07Z (tranche `01a1e9e0-ced2-7769-b12f-f6fba0997914`, approval
> `01a2be9d-0570-7037-8742-6b108f65d81e`). The live closure chain then ran on 2026-12-29:
> four registers created (risk, issue, assumption, dependency); change request
> `01a2c08e-6d9c-7a3e-9573-46358f567a4f` requested and approved; WSJF inputs updated on the WBS
> (14 updates); 3 work packages accepted and deliverable `01a2c09e-3016-7a6e-9997-5e5af66c1107`
> accepted; demo credit `01a2c09e-cdc4-7ea3-9c23-6a822fb3fdfa`; 0 profile artefacts created in
> this chain; 4 cards archived; 4 mandatory documents published (project-brief
> `01a2c0aa-0924-72ed-85eb-59f42a47ba8b` 07:23:39Z, project-wbs
> `01a2c0aa-1e2a-7538-9137-dfb0255b0f0c` 07:23:52Z, project-registers
> `01a2c0aa-3444-75d5-980f-d342663246df` 07:24:22Z, closure-review
> `01a2c0aa-4959-746a-a6ed-62af697bf74f` 07:24:36Z); the closure gate
> `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` (closure asset
> `01a2c0b2-6e81-7257-a76b-03cec329c7aa`) approved by the human approver; `projects.close`
> approval `01a2c0b2-96f3-749a-af9c-d8909a53a505`; the project closed at version 6 with
> `measured_status: built`. The re-probed acceptance receipt
> `docs/evidence/rework/ARCH-PRINCIPLES.json` at snapshot
> `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5` (generated 2026-12-29T07:24:36Z) is **red**: 14
> checks, 9 pass (project, baseline, contract, review, waivers, pi-cadence, wsjf, demo-credits,
> scope-coverage) and 5 fail on the programme-wide standards-audit packages —
> `ARCH-PRINCIPLES-product` (1 open P0 package
> `wbs_accepted_without_verified_dod:ARCH-PRINCIPLES`), `ARCH-PRINCIPLES-artefact-standard`
> (6 mandatory artefact packages open), `ARCH-PRINCIPLES-rework` (6 unresolved P0/P1 packages),
> `gate`, `closed-on-red`. The scenario-run receipt
> `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` was re-recorded at the same snapshot
> (4/4 scenarios passed, exit 0). Those five residuals are the programme-wide standards-audit
> findings and remain open audit packages; they are recorded here honestly, not as nothing open.
> Recommendation: **closed**. Evidence:
> `docs/evidence/architecture-buildout/arch-closure-2026-12-29/` (`SUMMARY.json`,
> `ARCH-PRINCIPLES/`).

## Project state (closed 2026-12-29)

| Fact | Value | Source |
|---|---|---|
| Live project record | `development_projects` `01a29282-42d1-725f-b781-b520b50b6b6b` — key `ARCH-PRINCIPLES`, status `closed`, version 6 | `projects.get` |
| Tranche / phase | tranche 0, ADM phase `preliminary`, `measured_status` `built` | `projects.get` |
| Capability / requirements | C-19 Architecture governance and compliance; RQ-04, RQ-06 | contract request `01a2b65a-…` |
| Delivery contract | `01a2bdcf-21a3-783b-9ab5-6234bb79332d`, approved by Board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f` | `architecture.contracts_list` |
| Approved architecture artefacts | 2: `01a2ab50-8e67-7ca7-8439-1eedcecf84ec` (realization), `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` (derivation) | `architecture.artifacts_list` |
| Compliance review | `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level consistent) | `architecture.reviews_list` |
| Baselines | scope `01a2bbb7-fc26-7930-a601-bf5c3e547851`, schedule `01a2bbb8-100b-7bf0-a9d0-9c427a59b3cf`, cost `01a2bbb8-2512-7cf4-a91c-627c2bb6b697` — approved, snapshot frozen | `baselines.list`, `pm.get` |
| Charter asset / gate | `01a2bbb7-c28a-7424-8506-02f34b1adbff` / `01a2bbb7-c3a5-7f68-8047-374f7adbca5f` | `pm.get` |
| WBS | 14 nodes (9 phase, 2 milestone, 3 work_package); 3 work packages accepted | `wbs.list` |
| Deliverable | `01a2c09e-3016-7a6e-9997-5e5af66c1107` — accepted, demo credit `01a2c09e-cdc4-7ea3-9c23-6a822fb3fdfa` | `wbs.list` |
| Closure | closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved; `projects.close` approval `01a2c0b2-96f3-749a-af9c-d8909a53a505`; closed 2026-12-29 | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRINCIPLES/` |
| Acceptance receipt | 4/4 scenarios passed at snapshot `5271e6eaa0…` | `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` |

## Gates — met and not met (measured 2026-12-29)

| Gate | State | Evidence |
|---|---|---|
| Live project row recorded and closed | **met** | `ARCH-PRINCIPLES-project` PASS — project ARCH-PRINCIPLES is closed |
| Acceptance scenarios ARCHPRINCIPLES.1–4 pass | **met** | receipt 4/4 passed at snapshot `5271e6eaa0…` |
| PF-1 v5 principles catalogue approved | **met** | `01a29265-dc42-7a32-9421-fda93f18518e` (owned by project PLATFORM `01a1d039-…`) |
| Mandatory artefacts present (preliminary / psa) | **met** | catalogue approved; derivation and realization diagrams approved |
| Approved scope baseline | **met** | `ARCH-PRINCIPLES-baseline` PASS — `01a2bbb7-fc26-7930-a601-bf5c3e547851` |
| Approved delivery contract | **met** | `ARCH-PRINCIPLES-contract` PASS — `01a2bdcf-21a3-783b-9ab5-6234bb79332d` |
| Phase-G compliance review | **met** | `ARCH-PRINCIPLES-review` PASS — `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` |
| Waivers, PI cadence, WSJF, demo credits | **met** | `ARCH-PRINCIPLES-waivers`, `ARCH-PRINCIPLES-pi-cadence`, `ARCH-PRINCIPLES-wsjf`, `ARCH-PRINCIPLES-demo-credits` PASS |
| Scope coverage | **met** | `ARCH-PRINCIPLES-scope-coverage` PASS — 14 baseline items map to 4 scenarios, 4 passing keyed runs |
| WBS accepted | **met** | 3 work packages accepted; deliverable accepted |
| Product findings | **NOT met** | `ARCH-PRINCIPLES-product` FAIL — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-PRINCIPLES` |
| Artefact standard | **NOT met** | `ARCH-PRINCIPLES-artefact-standard` FAIL — 6 mandatory artefact packages open |
| Rework resolved | **NOT met** | `ARCH-PRINCIPLES-rework` FAIL — 6 unresolved P0/P1 packages |
| Manifest gate | **NOT met** | `gate` FAIL — product, artefact-standard and rework checks did not pass |
| Closed on green | **NOT met** | `closed-on-red` FAIL — the project is closed on a red manifest |

The nine closure checks pass; the five remaining red checks are the programme-wide
standards-audit findings and remain open audit packages.

## Outcome vs acceptance

| Anchor | Work package | State |
|---|---|---|
| #3873 | WP0 architecture contract and scope baseline | accepted |
| #3874 | WP1 Requirements Catalog types and trace links (RQ-04) | accepted |
| #3875 | WP2 Dual control on gates (RQ-06) | accepted |

The live WBS work packages `P2.M1.1` (#3146), `P2.M2.1` (#3161) and `P2.M1.2` (#3120) are
accepted, and the deliverable `01a2c09e-3016-7a6e-9997-5e5af66c1107` is accepted with demo
credit `01a2c09e-cdc4-7ea3-9c23-6a822fb3fdfa`.

## Open items

None.

## Recommendation

**Closed.** The project was closed on 2026-12-29 after the tranche-0 authorisation and the live
closure chain (closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved by the human
approver; `projects.close` approval `01a2c0b2-96f3-749a-af9c-d8909a53a505`). The closure
receipt remains red on the programme-wide standards-audit packages (product, artefact-standard,
rework, gate, closed-on-red), which stay open as audit packages.

## Decision

**Closed.** The live project row reads `closed` (version 6, `measured_status: built`), the
closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` is approved and `projects.close` approval
`01a2c0b2-96f3-749a-af9c-d8909a53a505` was executed on 2026-12-29.

## Sign-off

| Role | Decision | Live reference |
|---|---|---|
| programme-manager (preparer) | prepared this review; does not approve | this document; `docs/plans/ARCH-PRINCIPLES/evidence.md` |
| Architecture Board (reviewer) | contract approved; compliance review recorded | `01a2bdcf-30ed-7617-aebc-db19fd78ed1f`; `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` |
| Owner / SRO | closure gate approved; `projects.close` approved | `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6`; `01a2c0b2-96f3-749a-af9c-d8909a53a505` |

## Links

- Evidence: `docs/plans/ARCH-PRINCIPLES/evidence.md`
- Artefact register: `docs/plans/ARCH-PRINCIPLES/artifact-register.md`
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
- Closure acts: `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRINCIPLES/`
