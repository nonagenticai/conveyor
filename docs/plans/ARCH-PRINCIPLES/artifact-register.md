---
document: ARCH-PRINCIPLES/artifact-register
version: 1
status: draft
project: ARCH-PRINCIPLES
category: architecture-artifact
artifact_kind: catalog
phase: A–G
plateau: PSA + HLD + capability
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Artefact register

The typed catalogue of the ARCH-PRINCIPLES project set. The live record is the
`development_projects` row `01a29282-42d1-725f-b781-b520b50b6b6b` (closed, version 6, tranche 0,
ADM phase preliminary, `measured_status` built). Its 18 declared outputs are listed in the
contract request `01a2b65a-cf52-71c9-8c50-31e84489f43a` and in
`docs/plans/architecture/a3-remediation-plan.json` (`projects[ARCH-PRINCIPLES].declared_outputs`).
The four mandatory documents were published on 2026-12-29: project-brief
`01a2c0aa-0924-72ed-85eb-59f42a47ba8b`, project-wbs `01a2c0aa-1e2a-7538-9137-dfb0255b0f0c`,
project-registers `01a2c0aa-3444-75d5-980f-d342663246df`, closure-review
`01a2c0aa-4959-746a-a6ed-62af697bf74f`.

## Register

| ID | Output | Type | Phase / plateau | Status in this pack | Owner | Reviewer | Document |
|---|---|---|---|---|---|---|---|
| AP-A0 | project-brief | project-brief | Preliminary / definition | draft | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/project-brief.md` |
| AP-A1 | inception-analysis | inception-analysis | Preliminary / definition | draft | business-analyst | Board | `docs/plans/ARCH-PRINCIPLES/inception-analysis.md` |
| AP-A2 | architecture-analysis | architecture-analysis | A / PSA | draft | programme-architect | Board | `docs/plans/ARCH-PRINCIPLES/architecture-analysis.md` |
| AP-A3 | architecture-design | architecture-design | A–F / PSA + HLD | draft | programme-architect | Board | `docs/plans/ARCH-PRINCIPLES/architecture-design.md` |
| AP-A4 | architecture-artifact | architecture-artifact | A–D / PSA + HLD | draft | programme-architect | Board | this file + live `architecture_artifact` rows |
| AP-A5 | statement-of-architecture-work | statement-of-architecture-work | A / PSA | draft | programme-architect | Board | `docs/plans/ARCH-PRINCIPLES/statement-of-architecture-work.md` |
| AP-A6 | delivery-contract | delivery-contract | F / HLD | draft | programme-architect | Board | `docs/plans/ARCH-PRINCIPLES/delivery-contract.md` |
| AP-A7 | compliance-review | compliance-review | G / capability | prepared | programme-architect | Board | `docs/plans/ARCH-PRINCIPLES/compliance-review.md` |
| AP-A8 | project-wbs | project-wbs | Preliminary / definition | draft | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/project-wbs-baseline-registers.md` |
| AP-A9 | project-baseline | project-baseline | Preliminary / definition | draft | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/project-wbs-baseline-registers.md` |
| AP-A10 | project-registers | project-registers | Preliminary / definition | draft | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/project-wbs-baseline-registers.md` + this file |
| AP-A11 | change-control | change-control | Preliminary / definition | draft | pmo-lead | Board | `docs/plans/ARCH-PRINCIPLES/change-control.md` |
| AP-A12 | user-stories | user-stories | G / capability | draft | business-analyst | Board | `docs/plans/ARCH-PRINCIPLES/user-stories.md` |
| AP-A13 | acceptance-criteria | acceptance-criteria | G / capability | draft | business-analyst | Board | `docs/plans/ARCH-PRINCIPLES/acceptance-criteria.md` |
| AP-A14 | definition-of-ready | definition-of-ready | G / capability | draft | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/definition-of-ready.md` |
| AP-A15 | definition-of-done | definition-of-done | G / capability | prepared | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/definition-of-done.md` |
| AP-A16 | evidence | evidence | G / capability | prepared | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/evidence.md` |
| AP-A17 | closure-review | closure-review | G / capability | prepared | programme-manager | Board | `docs/plans/ARCH-PRINCIPLES/closure-review.md` |

## Live artefact references (measured)

| Artefact | Live id | Status | Read from |
|---|---|---|---|
| Principles catalogue (PF-1 v5) | `architecture_artifact` `01a29265-dc42-7a32-9421-fda93f18518e` (document `01a2757c-9199-7578-9358-31365340f499`, project `PLATFORM` `01a1d039-0d39-79ce-84b6-1173b94bc67f`) | approved 2026-12-20 | `docs/architecture/principles/catalogue.v5.json` |
| Principle derivation diagram | `architecture_artifact` `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` (document `01a2ab50-2a98-7636-a8f9-bd530949c1f2`) | approved 2026-12-25 | `architecture.artifacts_list` |
| Principle realization diagram | `architecture_artifact` `01a2ab50-8e67-7ca7-8439-1eedcecf84ec` (document `01a2ab50-7b27-72cc-a981-ebaa054d61b4`) | approved 2026-12-25 | `architecture.artifacts_list` |
| Contract request (SoAW) | `architecture_contract` `01a2b65a-cf52-71c9-8c50-31e84489f43a` | draft row | `architecture.contracts_list` |
| Delivery contract | `architecture_contract` `01a2bdcf-21a3-783b-9ab5-6234bb79332d` | approved by board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f` | `architecture.contracts_list` |
| Reviews | `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` | level consistent | `architecture.reviews_list` |
| Baselines | scope `01a2bbb7-fc26-7930-a601-bf5c3e547851` (schedule `01a2bbb8-100b-7bf0-a9d0-9c427a59b3cf`, cost `01a2bbb8-2512-7cf4-a91c-627c2bb6b697`) | approved, snapshot frozen | `baselines.list` |
| Closure | closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved; `projects.close` approval `01a2c0b2-96f3-749a-af9c-d8909a53a505` | closed 2026-12-29, version 6, `measured_status: built` | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRINCIPLES/` |

The four mandatory documents were published on 2026-12-29 (project-brief, project-wbs,
project-registers, closure-review); the other pack documents are carried by this closure package.
The re-probed receipt remains red on the programme-wide standards-audit packages (product,
artefact-standard 6, rework 6, gate, closed-on-red).

## Coverage — which document satisfies which output

| Output | Satisfied by |
|---|---|
| project-brief | `docs/plans/ARCH-PRINCIPLES/project-brief.md` |
| inception-analysis | `docs/plans/ARCH-PRINCIPLES/inception-analysis.md` |
| architecture-analysis | `docs/plans/ARCH-PRINCIPLES/architecture-analysis.md` |
| architecture-design | `docs/plans/ARCH-PRINCIPLES/architecture-design.md` |
| architecture-artifact | this register + `docs/architecture/arch-principles/manifest.json` and live rows |
| statement-of-architecture-work | `docs/plans/ARCH-PRINCIPLES/statement-of-architecture-work.md` |
| delivery-contract | `docs/plans/ARCH-PRINCIPLES/delivery-contract.md` |
| compliance-review | `docs/plans/ARCH-PRINCIPLES/compliance-review.md` |
| project-wbs / project-baseline / project-registers | `docs/plans/ARCH-PRINCIPLES/project-wbs-baseline-registers.md` (+ this file) |
| change-control | `docs/plans/ARCH-PRINCIPLES/change-control.md` |
| user-stories / acceptance-criteria / definition-of-ready / definition-of-done | `user-stories.md`, `acceptance-criteria.md`, `definition-of-ready.md`, `definition-of-done.md` |
| evidence | `docs/plans/ARCH-PRINCIPLES/evidence.md` |
| closure-review | `docs/plans/ARCH-PRINCIPLES/closure-review.md` |

## Links

| From | Kind | To | Note |
|---|---|---|---|
| inception-analysis | derivation | architecture-design | the measured gap and assets shape the PSA/HLD |
| architecture-design | realization | architecture-artifact | the two diagrams and catalogue realize the design |
| statement-of-architecture-work | derivation | delivery-contract | the contract derives from the SoAW scope |
| delivery-contract | realization | evidence | the evidence measures the contract clauses |
| compliance-review | dependency | delivery-contract | the Phase-G verdict reads the delivery contract |
| user-stories | derivation | acceptance-criteria | each criterion verifies a story scenario |
| acceptance-criteria | realization | definition-of-done | one DoD row per scenario with command and result |
| evidence | realization | closure-review | the closure review reads the evidence and the contract |
