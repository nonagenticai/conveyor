---
document: ARCH-PRELIM/artifact-register
version: 1
status: draft
project: ARCH-PRELIM
category: artifact-register
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
artifact_kind: catalog
phase: Preliminary–H
plateau: psa + hld
---

# ARCH-PRELIM — artefact register

The catalogue of the ARCH-PRELIM project set. Live facts read back 2026-12-29 via `conveyor-ctl`
against project `01a29281-ea0a-765f-8ef6-2b5f0d015b7e` (key `ARCH-PRELIM`, `closed`, version 6,
tranche 0, ADM phase `preliminary`, `measured_status: built`).

## 1. The 18 declared outputs (A3 plan; `declared_outputs`)

| # | Output | Pack document | Live record |
|---|---|---|---|
| 1 | project-brief | `docs/plans/ARCH-PRELIM/project-brief.md` | pack draft; no separate live row read |
| 2 | inception-analysis | `docs/plans/ARCH-PRELIM/inception-analysis.md` | pack draft |
| 3 | architecture-analysis | `docs/plans/ARCH-PRELIM/architecture-analysis.md` | pack draft |
| 4 | architecture-design | `docs/plans/ARCH-PRELIM/architecture-design.md` | pack draft |
| 5 | architecture-artifact | `docs/plans/ARCH-PRELIM/artifact-register.md` §2 | 20 live approved `architecture_artifact` rows |
| 6 | statement-of-architecture-work | `docs/plans/ARCH-PRELIM/statement-of-architecture-work.md` | live contract `01a2ab51-01d4-7076-9b2f-655f40470ccb`; draft `01a2b65a-bcfe-75d6-95a9-64e409ee9872` |
| 7 | delivery-contract | `docs/plans/ARCH-PRELIM/delivery-contract.md` | live contract `01a2b151-c138-75b7-8c96-fa0fee57ac8e` |
| 8 | compliance-review | `docs/plans/ARCH-PRELIM/compliance-review.md` | review `01a2bbb7-8237-7d5c-8594-82248cb1e536` (level consistent) |
| 9 | project-wbs | `docs/plans/ARCH-PRELIM/project-wbs-baseline-registers.md` §1 | published `01a2c0a9-c9ef-760c-9bc1-07454692f3a0`; 17 WBS nodes, 6 work packages accepted |
| 10 | project-baseline | `docs/plans/ARCH-PRELIM/project-wbs-baseline-registers.md` §2 | baseline `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` approved, snapshot frozen |
| 11 | project-registers | `docs/plans/ARCH-PRELIM/project-wbs-baseline-registers.md` §3 | published `01a2c0a9-de76-7357-a037-621922d168d5` |
| 12 | change-control | `docs/plans/ARCH-PRELIM/change-control.md` | closure change `01a2c08e-5055-7fdd-8f73-eb5eb350ed6a` approved |
| 13 | user-stories | `docs/plans/ARCH-PRELIM/user-stories.md` | pack draft |
| 14 | acceptance-criteria | `docs/plans/ARCH-PRELIM/acceptance-criteria.md` | manifest `acceptance/programme/ARCH-PRELIM.toml` |
| 15 | definition-of-ready | `docs/plans/ARCH-PRELIM/definition-of-ready.md` | pack draft |
| 16 | definition-of-done | `docs/plans/ARCH-PRELIM/definition-of-done.md` | receipt `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` |
| 17 | evidence | `docs/plans/ARCH-PRELIM/evidence.md` | receipt `docs/evidence/rework/ARCH-PRELIM/scenario-runs.json` |
| 18 | closure-review | `docs/plans/ARCH-PRELIM/closure-review.md` | published `01a2c0a9-f3ba-70f7-9130-4fce7a505ce2` (2026-12-29) |

## 2. Approved architecture artefacts (20 rows, `architecture.artifacts_list`)

All rows: `status: approved`, `model_binding: unbacked`, `contract_id: null`, author
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, reviewer `01a1e8a7-8b23-76a9-9114-aafb95f7a545`,
reviewed 2026-12-25.

| ID | Kind | Phase / plateau | Title | Document |
|---|---|---|---|---|
| `01a2ab4f-dcd9-712e-bf96-f5c8081c557e` | catalog | preliminary / psa | Architecture Capability Project Plan | `01a2ab4f-bf2f-7333-8ca3-c01eaedd2438` |
| `01a2ab4f-77c6-7737-83b5-e69d32ca3fdf` | catalog | preliminary / psa | Terminology Register | `01a2ab4f-5a65-70ab-83f3-c6f7c8e7b6bc` |
| `01a2ab48-722a-78f9-9601-96cd797ca678` | matrix | a / psa | Stakeholder Map | `01a2ab48-5598-7566-ad1a-577c1adc8059` |
| `01a2ab49-0051-72ed-a6dd-17a48a29f940` | catalog | a / psa | Driver/Goal/Objective Catalog | `01a2ab48-e7c1-77de-aba3-3da3721f74e8` |
| `01a2ab49-6a00-7f74-b287-49bf46027cc4` | catalog | a / psa | Requirements Catalog | `01a2ab49-4ace-74f5-86f7-70d338aa66d2` |
| `01a2ab49-dfb9-78f1-9b20-342d237d8dfe` | diagram | a / psa | Solution Concept Diagram | `01a2ab49-c37d-705f-8781-626dee1146dc` |
| `01a2ab4b-d1d0-79d7-8b71-2a400a492a33` | matrix | d / hld | Application/Technology Matrix | `01a2ab4b-c107-716d-b099-5617aac9d2a6` |
| `01a2ab4c-131f-746f-923f-83bc679c5327` | matrix | d / hld | System/Technology Matrix | `01a2ab4c-022d-75bd-b636-e9d5ca4bfb91` |
| `01a2ab4c-58d5-77a9-870c-d1754e422362` | catalog | d / hld | Technology Portfolio Catalog | `01a2ab4c-4764-76a4-b72b-6a17a22eacbb` |
| `01a2ab4c-9ce5-7501-9dc7-897e0bf13680` | catalog | d / hld | Technology Standards Catalog | `01a2ab4c-8bf7-76ea-a875-bf21f99fd563` |
| `01a2ac6c-0ee0-78f0-a178-58a43f4d13cd` | diagram | d / hld | Phase D environments and locations | `01a2ac6b-fcd9-743c-8de4-ee325a958c3f` |
| `01a2ac6c-5217-7870-8f5d-ec2eeae7a64b` | diagram | d / hld | Phase D platform decomposition (technology baseline) | `01a2ac6c-40b7-76cb-8979-198bbd058442` |
| `01a2ac6c-9272-714d-8e8b-49b97dd226cc` | diagram | d / hld | Phase D processing (technology functions and processes) | `01a2ac6c-8185-7077-aed3-acac46fc8261` |
| `01a2ab4c-f046-7276-a7c7-9e0350c18c68` | diagram | e / hld | Benefits Diagram | `01a2ab4c-d949-7592-aed8-a41ffdd29fbd` |
| `01a2ab4d-41ce-7ada-9824-ba3718df6bda` | catalog | e / hld | Candidate Solutions Catalog | `01a2ab4d-294d-75fb-a342-6ed4f04960e7` |
| `01a2ab4d-8e52-7836-8c18-77ab782fcaf2` | matrix | e / hld | Gap Analysis Matrix | `01a2ab4d-7ca0-7302-8d13-f365bc3aed2c` |
| `01a2ab4d-d865-7944-8574-45eb78f6a1df` | diagram | e / hld | Project Context Diagram | `01a2ab4d-c690-7605-a23a-69c4be89dbb5` |
| `01a2ab4e-773b-7c68-970f-885fc0b80070` | catalog | g / hld | Phase-G Compliance Review | `01a2ab4e-6579-75f7-aafa-95b1e410d821` |
| `01a2ab4e-ca55-7c3d-88f3-2045807704bb` | catalog | h / hld | Architecture Change Request CHG-01: compliance-review coverage | `01a2ab4e-b132-70cc-a16e-b16e8fca1054` |
| `01a2ab4f-142f-70b8-a3db-afed675fe503` | catalog | h / hld | Architecture Requirements for CHG-01 | `01a2ab4f-0204-7350-9245-1b9f048f2095` |

Companion model manifest: `docs/architecture/arch-prelim/manifest.json` (`model-artefacts/v1`,
order 61; 3 models, 6 artefacts).

## 3. Architecture contracts (5 rows, `architecture.contracts_list`)

| ID | Kind | Status | Phase | Version | Approval |
|---|---|---|---|---|---|
| `01a2ab51-01d4-7076-9b2f-655f40470ccb` | statement_of_architecture_work | live | a | 2 | `01a2ab51-1bfd-7066-8479-e257f7747be4` |
| `01a2b151-c138-75b7-8c96-fa0fee57ac8e` | delivery_contract | live | f | 2 | `01a2b151-ce88-7987-b7f9-120a99927ae0` |
| `01a2b151-f44d-7651-89b1-40d4f87680e6` | statement_of_intent | live | g | 2 | `01a2b152-01f1-70e6-8c53-2c4032023e14` |
| `01a2ab51-3d24-73b6-9fc9-53b2367a08f4` | request_for_architecture | live | h | 2 | `01a2ab51-54af-74a8-b352-8452e144104f` |
| `01a2b65a-bcfe-75d6-95a9-64e409ee9872` | statement_of_architecture_work | draft | preliminary | 1 | none |

All five are requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc`; the four live rows are
approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, distinct from the requester.

## 4. Closed state

The live record carries the Phase-G compliance review `01a2bbb7-8237-7d5c-8594-82248cb1e536`
(level consistent), the approved scope baseline `01a2bbb6-c362-7476-a3a8-7b6ebf6f69dd` (snapshot
frozen), the charter asset `01a2bbb6-8bf9-78ee-9164-062582658c78`, the closure gate
`01a2c0b2-0a47-725c-8c38-21c14ad281fe` approved and the executed `projects.close` approval
`01a2c0b2-2eab-70d7-b53a-7236cce8060b`; the project closed on 2026-12-29 (version 6,
`measured_status: built`). The `compliance_gate` in the draft contract `01a2b65a-…` body reads
`status: pending-baseline (A4)`; the draft preliminary SoAW remains a draft row. The re-probed
receipt remains red on the programme-wide standards-audit packages (product, artefact-standard
24, rework 9, gate, closed-on-red).
