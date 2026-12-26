---
document_id: "01a2757b-ee70-7069-af90-357a87022bb0"
version: 1
title: "Blueprint — the target architecture and operating model"
project: "P0"
unit: "P0"
category: "blueprint"
published_at: "2026-12-14T17:02:14.010447+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Blueprint — P0 (retrospective, 2026-11-26)

## Aggregates and services
P0 defined the target architecture as the V1 aggregates carried forward — board, card, run, approval and document — plus the T0 organisation spine merged under #65 with migration 0040 and the `organisation.*` actions. The blueprint published on 2026-11-18 at 08:18:34 under `01a1e006-dacb-76e0-a45b-4f94de2bde4c`, with a second document, sets services on those aggregates rather than on a parallel model.

## Action registry and data model
The data model P0 adopted is the row-backed programme model of SPEC_V2 §8.3: `governed_asset` for the mandate, brief, blueprint and business case; `benefit_profile` for the six measurement groups; `benefit_link` for the map edges; `programme_tranche` for the tranche unit; `stakeholder_profile`; and `project_register_item` with its six kinds for the registers. The action registry is the existing V1 registry; P0's plan front matter records `adds_tables: []` and `adds_actions: []`, so the blueprint adds structure without a new registry surface.

## Deployment estate
The blueprint's deployment estate is the programme's target estate. P0 itself stores every artefact in the definition set on the project in the console and publishes it on the design site, as plan §1 states. The pack does not re-describe host topology and no deployment change is claimed: the plan declares no added tables, actions, events or modules, so the estate is a target the delivery projects must reach.

## The to-be the projects deliver
The to-be is a row-backed programme rather than a document library: gates, benefit profiles, tranche reviews and the trace chain are computable from rows (SPEC_V2 §8.3 and §8.5). T1–T19 deliver that to-be. P0's acceptance record states that the Validation page shows P0 at tranche 0 with T1–T19 `blocked_by: [P0]`; the to-be is defined, and it is not yet delivered.

## Organisation and skills
The blueprint's organisation is the nine positions of SPEC_V2 §8.3: sponsoring group, SRO, programme board, programme office, programme manager, programme architect, BCM, PMO lead and quality manager, each a job key with authority rows. The skills side is the seven-category assessment published on 2026-11-18 at 08:18:18 (`01a1e9d1-3a6b-71cd-884b-5234febf5e45`); proficiency is baselined, not yet developed.

## Current, intermediate and target states
The current state at the P0 baseline was V1 far implemented: 25 measured-built slices and two partial (S14, S21), the T0 organisation spine merged, and a seed of 47 projects with no programme-definition project. The intermediate state is the accepted definition set. The target state is the programme the dossier describes, sequenced by the tranche plan's 14 tranches of the 2026-11-18 plan (historical baseline; the current record holds 83 projects, 18 tranches and 13 benefit profiles). The transition from intermediate to target is the delivery programme's work, not P0's.
