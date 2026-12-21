---
document: T20/artifact-register
version: 1
status: draft
project: T20
category: artifact-register
owner: programme-architect
reviewer: Architecture Board
review_date: 2026-12-07
artifact_kind: catalog
phase: A–G
plateau: PSA + HLD + capability
---

# T20 — Artefact register

The typed catalogue of the T20 project set. Each row carries the T9 standard's common metadata:
title, status, version, owner, reviewer, review date, purpose, stakeholders, scope, related project
and its published document. Links use `derivation | realization | reuse | dependency`.

The live record is the T20 `development_projects` row `01a249bc-6380-7de8-bf09-8367397aa880`,
active, `programme_stage` capability, ADM phase G. Its 17 `expected_outputs` are catalogued below in
the record's order; the declared closure output `closure-review` is the last row. Every row is draft
version 1 in this pack. No live artefact id, contract, board decision or approval is asserted here:
those rows are **to record** by the delivery session (§ Links).

## Purpose, stakeholders and scope

**Purpose.** Give T20 one navigable set of decision, architecture, programme and delivery artefacts,
each with an owner, a reviewer and a linked source, so the design gate, the Phase-G compliance
review and the tranche review read the same record.

**Stakeholders.** The SRO and sponsoring group, the BCM, the programme manager and architect, the
PMO lead, the Architecture Board, the seats that T20 makes addressable, and the delivery team.

**Scope.** T20 only. The T9 artefact repository, the T10 cadence rows, the T19 meeting/approval
surfaces and the T0 organisation spine are consumers or reuse sources, not part of this register.

## Register

| ID | Artefact | Type | Phase / plateau | Status | Version | Owner | Reviewer | Review date | Document |
|---|---|---|---|---|---|---|---|---|---|
| T20-A0 | Project brief | project-brief | Preliminary / definition | draft | 1 | programme-manager | SRO | 2026-12-07 | draft in this pack — `docs/plans/T20/project-brief.md` |
| T20-A1 | Evidence | evidence | G / capability | draft | 1 | programme-manager | Architecture Board | 2026-12-07 | draft in this pack — `docs/plans/T20/evidence.md` |
| T20-A2 | Inception analysis | inception-analysis | Preliminary / definition | draft | 1 | business-analyst | programme-architect | 2026-12-07 | draft in this pack — `docs/plans/T20/inception-analysis.md` |
| T20-A3 | Architecture analysis (PSA) | architecture-analysis | A / PSA | draft | 1 | programme-architect | Architecture Board | 2026-12-07 | draft in this pack — `docs/plans/T20/architecture-design.md` (analysis/PSA half) |
| T20-A4 | Architecture design (PSA + HLD) | architecture-design | A–F / PSA+HLD | draft | 1 | programme-architect | Architecture Board | 2026-12-07 | draft in this pack — `docs/plans/T20/architecture-design.md` |
| T20-A5 | Typed architecture artefacts | architecture-artifact | A–D / PSA+HLD | draft | 1 | programme-architect | Architecture Board | 2026-12-07 | `docs/architecture/t20/manifest.json` (`model-artefacts/v1`, `project_key` T20, `project_id` `01a249bc-6380-7de8-bf09-8367397aa880`) with models `a_psa`/`b_hld` and artefacts `solution_concept`/`business_capability_map`; seven live approved T9 rows recorded at `docs/plans/T20/architecture-design.md:85-94` |
| T20-A6 | Statement of Architecture Work | statement-of-architecture-work | A / PSA | draft | 1 | programme-architect | Architecture Board | 2026-12-07 | draft in this pack — `docs/plans/T20/statement-of-architecture-work.md`; live contract and board decision to record |
| T20-A7 | Delivery contract | delivery-contract | F / HLD | draft | 1 | programme-architect | Architecture Board | 2026-12-07 | draft in this pack — `docs/plans/T20/delivery-contract.md`; live contract and board decision to record |
| T20-A8 | Phase-G compliance review | compliance-review | G / capability | draft | 1 | programme-architect | Architecture Board | 2026-12-07 | draft in this pack — `docs/plans/T20/compliance-review.md`; live verdict to record |
| T20-A9 | Project WBS | project-wbs | Preliminary / definition | draft | 1 | project-manager | programme-manager | 2026-12-07 | draft in this pack — `docs/plans/T20/project-wbs-baseline-registers.md` (WBS section) |
| T20-A10 | Project baseline | project-baseline | Preliminary / definition | draft | 1 | project-manager | programme-manager | 2026-12-07 | draft in this pack — `docs/plans/T20/project-wbs-baseline-registers.md` (baseline section) |
| T20-A11 | Project registers | project-registers | Preliminary / definition | draft | 1 | pmo-lead | programme-manager | 2026-12-07 | draft in this pack — `docs/plans/T20/project-wbs-baseline-registers.md` (registers) and this file (artefact catalogue) |
| T20-A12 | Change control | change-control | Preliminary / definition | draft | 1 | pmo-lead | programme-manager | 2026-12-07 | draft in this pack — `docs/plans/T20/project-wbs-baseline-registers.md` (change-control section) |
| T20-A13 | User stories | user-stories | G / capability | draft | 1 | business-analyst | programme-manager | 2026-12-07 | draft in this pack — `docs/plans/T20/bdd-pack.md` |
| T20-A14 | Acceptance criteria | acceptance-criteria | G / capability | draft | 1 | business-analyst | programme-manager | 2026-12-07 | draft in this pack — `docs/plans/T20/bdd-pack.md` |
| T20-A15 | Definition of Ready | definition-of-ready | G / capability | draft | 1 | programme-manager | SRO | 2026-12-07 | draft in this pack — `docs/plans/T20/bdd-pack.md` |
| T20-A16 | Definition of Done | definition-of-done | G / capability | draft | 1 | programme-manager | SRO | 2026-12-07 | draft in this pack — `docs/plans/T20/bdd-pack.md` |
| T20-A17 | Closure review (closure output) | closure-review | G / capability | draft | 1 | programme-manager | Architecture Board | 2026-12-07 | draft in this pack — `docs/plans/T20/closure-review.md` |

## Coverage — which document satisfies which output

Each row above names the pack document; the live artefact id and publication remain to record.
This table is the authoritative mapping, and it is the check the delivery session applies when the
files land.

| Output | Satisfied by | Note |
|---|---|---|
| project-brief | `docs/plans/T20/project-brief.md` | outcome, boundary, reuse sources, dependencies, acceptance, capabilities, plan |
| evidence | `docs/plans/T20/evidence.md` | the measured acceptance per unit and per contract clause |
| inception-analysis | `docs/plans/T20/inception-analysis.md` | current state and reuse, per P0 §5 |
| architecture-analysis | `docs/plans/T20/architecture-design.md` (PSA/analysis half) | no separate document: P0 §5 treats analysis and architecture as the two inception parts, and the pack carries them as one architecture inception. If the live category is read on its own, split it at delivery |
| architecture-design | `docs/plans/T20/architecture-design.md` | PSA + HLD sets and the D## decision record |
| architecture-artifact | `docs/architecture/t20/manifest.json` and the live T9 rows and links; entries drawn from `architecture-design.md` | the published output is the T9 set, not a markdown file. The manifest `docs/architecture/t20/manifest.json` (`model-artefacts/v1`, `project_key` T20, `project_id` `01a249bc-6380-7de8-bf09-8367397aa880`) carries two models (`a_psa`, `b_hld`) and two artefacts (`solution_concept`, `business_capability_map`) since commit `2ac7cc9dfb` (#1838, 2026-12-07), and the live record's seven approved rows are traced in `docs/plans/T20/architecture-design.md:85-94` (heads `01a25c4c-6bc8-726a-97b5-b61a04d6fee3` and `01a25c4f-b1ca-7c89-9b89-19137b4afb59`); `scripts/ci/tests/t20_model_source.sh` asserts the manifest against the live project id |
| statement-of-architecture-work | `docs/plans/T20/statement-of-architecture-work.md` | live contract and board decision to record, not asserted |
| delivery-contract | `docs/plans/T20/delivery-contract.md` | live contract and board decision to record, not asserted |
| compliance-review | `docs/plans/T20/compliance-review.md` | one of the six verdicts against the contract; the live record is to record |
| project-wbs | `docs/plans/T20/project-wbs-baseline-registers.md` | the U1–U7 work packages with their acceptance commands |
| project-baseline | `docs/plans/T20/project-wbs-baseline-registers.md` | the approved WBS advanced, not a second plan |
| project-registers | `docs/plans/T20/project-wbs-baseline-registers.md` + this file | risk/issue/dependency/assumption registers; this file is the artefact catalogue |
| change-control | `docs/plans/T20/project-wbs-baseline-registers.md` | every change a decision against the baseline |
| user-stories | `docs/plans/T20/bdd-pack.md` | one story per unit, `As a <role>, I want <capability>, so that <value>` |
| acceptance-criteria | `docs/plans/T20/bdd-pack.md` | Gherkin per scenario, one unique `@verify` id per scenario in one file |
| definition-of-ready | `docs/plans/T20/bdd-pack.md` | INVEST with evidence |
| definition-of-done | `docs/plans/T20/bdd-pack.md` | one row per scenario with command and result |
| closure-review | `docs/plans/T20/closure-review.md` | the live `meta.closure_outputs` entry; closure evidence per #302 |

**Supporting documents outside the 17 expected-output categories.** The pack also carries
`docs/plans/T20/msp-profile.md` (the benefit profile, P0 §6 — including the B7/R20 and stakeholder
facts) and `docs/plans/T20/safe-epic.md` (the SAFe epic: features, enablers, WSJF inputs, PI). They
carry the standard's common metadata but do not satisfy one of the 17 live categories. If the
project's output-standard class `now` set (conformance `project_class_outputs`) requires
`benefit-profile` or `epic`, the delivery session records the category and its publication rather
than leaving the document unregistered; if not, it records a determination.

## Links

Every edge below is an `architecture_artifact_link` row
(`derivation | realization | reuse | dependency`) in the T9 repository, recorded live by the
delivery session against the artefact ids it creates. No id, decision or approval is asserted in
this register; a row whose live record does not yet exist is **to record**.

| From | Kind | To | Note |
|---|---|---|---|
| T20-A2 inception analysis | derivation | T20-A4 architecture design | the measured gaps and reuse decisions shape the PSA/HLD |
| T20-A4 architecture design | realization | T20-A5 typed artefacts | each typed artefact realises an aggregate, action or view in the design |
| T20-A0 project brief | derivation | T20-A9 WBS | the brief's boundary and units govern the WBS |
| T20-A9 WBS | realization | T20-A10 baseline | the baseline is the WBS advanced, not a second plan |
| T20-A12 change control | dependency | T20-A10 baseline | every change is a decision against the baseline |
| T20-A6 Statement of Architecture Work | derivation | T20-A7 delivery contract | the contract request derives from the SoAW's scope and constraints |
| T20-A7 delivery contract | realization | T20-A1 evidence | the evidence is the measured acceptance of each contract clause |
| T20-A8 compliance review | dependency | T20-A7 delivery contract | the Phase-G verdict is read against the contract |
| T20-A13 user stories | derivation | T20-A14 acceptance criteria | each criterion verifies a story scenario |
| T20-A13 user stories | dependency | T20-A15 definition of ready | a story enters the backlog only through the DoR |
| T20-A14 acceptance criteria | realization | T20-A16 definition of done | the DoD is one row per scenario with command and result |
| T20-A1 evidence | realization | T20-A17 closure review | the closure review reads the evidence and the contract |
| T20-A5 typed artefacts | reuse | T9 artefact repository and `governance_body`; T10 `programme_cadence` | the repository and link vocabulary are reused, not rebuilt |
| T20-A0 project brief | reuse | T0 organisation spine (`job`, `job_binding`, `job_authority`); T19 approval primitive | refine, never replace (plan §3) |

## Review

The set is reviewed together on 2026-12-07. An artefact missing its owner, reviewer, review date or
document is refused at the review; an approved artefact is superseded, never edited in place. The
delivery session replaces each "to record" pointer with the live document, artefact id
or verdict as it is produced, and updates the row's status and version only from that record — it
does not mark a row published because the markdown exists.
