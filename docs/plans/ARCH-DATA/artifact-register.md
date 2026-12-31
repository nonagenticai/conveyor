---
document: ARCH-DATA/artifact-register
version: 1
status: draft
project: ARCH-DATA
category: artifact-register
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: catalog
phase: C
plateau: HLD
---

# ARCH-DATA — Artefact register

The typed catalogue of the ARCH-DATA project set. The live project row is
`01a29282-637c-76e6-8ce2-c2f8c39a71f4` (`ARCH-DATA`, closed, version 6, tranche 0, ADM phase c,
`measured_status: built`). Its 18 declared outputs are the A3 plan's `declared_outputs` list; the
closure output is `closure-review`.

## Register — declared outputs (closed 2026-12-29)

The four mandatory documents were published on 2026-12-29: project-brief
`01a2c0a9-0b39-7775-8949-8bcec7fa3510`, project-wbs `01a2c0a9-20ce-77e6-8cb1-b5dc4d29af7b`,
project-registers `01a2c0a9-35da-7777-a091-b34298fb0375`, closure-review
`01a2c0a9-4aac-73b0-89f0-136ff45eb712`. The pack rows are version 1; the project is closed.

| ID | Output | Document | Phase / plateau | Status | Owner |
|---|---|---|---|---|---|
| A0 | project-brief | `docs/plans/ARCH-DATA/project-brief.md` | C / HLD | draft | programme-architect |
| A1 | inception-analysis | `docs/plans/ARCH-DATA/inception-analysis.md` | C / HLD | draft | business-analyst |
| A2 | architecture-analysis | `docs/plans/ARCH-DATA/architecture-analysis.md` | C / HLD | draft | programme-architect |
| A3 | architecture-design | `docs/plans/ARCH-DATA/architecture-design.md` | C / HLD | draft | programme-architect |
| A4 | architecture-artifact | the four live approved rows below + `docs/plans/ARCH-DATA/architecture-design.md` | C / HLD | approved (live) | programme-architect |
| A5 | statement-of-architecture-work | `docs/plans/ARCH-DATA/statement-of-architecture-work.md`; live contract `01a2bdce-8687-7886-86ef-08d6220d688d` (approved) | C / HLD | prepared | programme-architect |
| A6 | delivery-contract | `docs/plans/ARCH-DATA/delivery-contract.md`; live contract `01a2bdce-8687-7886-86ef-08d6220d688d` | F / HLD | prepared | programme-architect |
| A7 | compliance-review | `docs/plans/ARCH-DATA/compliance-review.md`; live review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` | G / capability | prepared | programme-architect |
| A8 | project-wbs | `docs/plans/ARCH-DATA/project-wbs-baseline-registers.md` (WBS) | C / HLD | draft | project-manager |
| A9 | project-baseline | `docs/plans/ARCH-DATA/project-wbs-baseline-registers.md` (baseline) | C / HLD | draft | project-manager |
| A10 | project-registers | `docs/plans/ARCH-DATA/project-wbs-baseline-registers.md` (registers) + this file | C / HLD | draft | pmo-lead |
| A11 | change-control | `docs/plans/ARCH-DATA/change-control.md` | C / HLD | draft | pmo-lead |
| A12 | user-stories | `docs/plans/ARCH-DATA/user-stories.md` | C / HLD | draft | business-analyst |
| A13 | acceptance-criteria | `docs/plans/ARCH-DATA/acceptance-criteria.md` | C / HLD | draft | business-analyst |
| A14 | definition-of-ready | `docs/plans/ARCH-DATA/definition-of-ready.md` | C / HLD | draft | programme-manager |
| A15 | definition-of-done | `docs/plans/ARCH-DATA/definition-of-done.md` | C / HLD | prepared | programme-manager |
| A16 | evidence | `docs/plans/ARCH-DATA/evidence.md` | G / capability | prepared | programme-manager |
| A17 | closure-review | `docs/plans/ARCH-DATA/closure-review.md` | G / capability | prepared | programme-manager |

## Live approved architecture artefacts (read back)

`architecture.artifacts_list` returns 4 rows, all `approved`, `artifact_version: 1`, phase `c`,
plateau `hld`, `model_binding: unbacked`, `contract_id: null`, `reviewed_at` 2026-12-25, reviewer
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`.

| Live artefact id | Title | Kind | Type id | Document id |
|---|---|---|---|---|
| `01a2ab4b-8eed-7063-910e-c3a939ed7148` | Conveyor — Data Entity/Data Component Catalog (Phase C, HLD) | catalog | `01a1f2c1-1470-71d6-a5a8-2e7d0d615178` | `01a2ab4b-7187-77c2-a444-8e461dcd7461` |
| `01a2ab4b-27c4-7afa-960a-12ba0952b854` | Conveyor — Logical Data Diagram (Phase C, HLD) | diagram | `01a22d94-a766-7891-a3a3-3b5c6ccd9882` | `01a2ab4b-0cca-74ec-99d7-da36931c558f` |
| `01a2ab4a-be73-7b34-a93d-b22f40e467ea` | Conveyor — Data Dissemination Diagram (Phase C, HLD) | diagram | `01a22d94-a766-7905-8342-3785967e058b` | `01a2ab4a-a363-7792-958b-3510d352e47d` |
| `01a2ab4a-5699-7fa4-8dfc-f8917ac20810` | Conveyor — Conceptual Data Diagram (Phase C, HLD) | diagram | `01a22d94-a766-7835-97dd-ffe51e85cb22` | `01a2ab4a-340c-7783-b2ba-ff4b7314a328` |

The catalog row is the mandatory `data_entity_catalog` at c/hld
(`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`). All four carry
`change_initiative: "T17 — Architecture buildout (conveyor#3151); ADM phase content live act"`.

## Coverage — which document satisfies which output

| Output | Satisfied by | Note |
|---|---|---|
| project-brief | `docs/plans/ARCH-DATA/project-brief.md` | outcome, boundary, governance, constraints |
| inception-analysis | `docs/plans/ARCH-DATA/inception-analysis.md` | measured current state, reuse, gaps |
| architecture-analysis | `docs/plans/ARCH-DATA/architecture-analysis.md` | C-22, requirements, contract profile, live read-back |
| architecture-design | `docs/plans/ARCH-DATA/architecture-design.md` | Phase-C data design, decisions D-AD1–D-AD7 |
| architecture-artifact | live approved rows above | four approved T9 rows; no markdown-only claim |
| statement-of-architecture-work | `docs/plans/ARCH-DATA/statement-of-architecture-work.md` | closed; live delivery contract `01a2bdce-8687-7886-86ef-08d6220d688d` approved |
| delivery-contract | `docs/plans/ARCH-DATA/delivery-contract.md` | closed; live contract `01a2bdce-8687-7886-86ef-08d6220d688d` approved |
| compliance-review | `docs/plans/ARCH-DATA/compliance-review.md` | closed; live review `01a2bdce-bfbb-7091-8a3b-33a792a6b840` recorded |
| project-wbs / project-baseline / project-registers | `docs/plans/ARCH-DATA/project-wbs-baseline-registers.md` | WBS, baseline and registers |
| change-control | `docs/plans/ARCH-DATA/change-control.md` | change rule and pending re-baseline |
| user-stories | `docs/plans/ARCH-DATA/user-stories.md` | one story per acceptance scenario |
| acceptance-criteria | `docs/plans/ARCH-DATA/acceptance-criteria.md` | Gherkin + `@verify` ids and scope map |
| definition-of-ready | `docs/plans/ARCH-DATA/definition-of-ready.md` | INVEST rows |
| definition-of-done | `docs/plans/ARCH-DATA/definition-of-done.md` | one row per scenario with command and result |
| evidence | `docs/plans/ARCH-DATA/evidence.md` | live read-backs and executed receipt |
| closure-review | `docs/plans/ARCH-DATA/closure-review.md` | closed 2026-12-29; open items None |

## Links

Derivation and realization edges are recorded live by the delivery session against the artefact
ids; this register asserts none. The catalogue (`A4`) realises `architecture-design`; the brief
derives the WBS; the acceptance criteria verify the user stories; the evidence realises the
delivery contract; the closure review reads the evidence. The mandatory artefact
`data_entity_catalog` is the approved catalog row `01a2ab4b-8eed-7063-910e-c3a939ed7148`.
