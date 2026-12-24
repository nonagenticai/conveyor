---
document_id: "01a2757d-7f38-777b-bd5a-dfacf205eb53"
version: 1
title: "Tailored ADM profile"
project: "T9"
unit: "#387"
category: "adm-profile"
published_at: "2026-12-14T17:03:55.185092+00:00"
---

# Tailored ADM profile — T9 TOGAF ADM capability (retrospective, 2026-11-24)

## Phases

The adopted profile conveyor-software-delivery, row 01a1f2c1-14c1-74c5-a078-eef117c4f82c, runs the phases preliminary, a, b, c, d, e, f, g and h in that order for conveyor software delivery; it is status adopted, version 3, adopted 2026-11-19T07:50:26Z. T9 itself is recorded at `meta.adm_phase: G` on the capability plateau, so the project sits in the governance phase over a capability whose record already carries the Preliminary material, the A–D artefact set and live Phase-A and Phase-F contracts. The order is the gate order: a phase cannot advance before the previous phase's mandatory set is approved and its contract is live.

## Artefacts by phase and plateau

The profile's `artifact_requirements` name the mandatory set per phase and plateau. Preliminary at psa requires principles_catalog, principle_derivation and principle_realization; Phase A at psa requires stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept; Phase B at hld requires business_capability_map; Phase C at hld requires data_entity_catalog; and Phase D at hld requires technology_standards. The three plateaus are project start (psa), high-level design (hld) and solution design. The record matches these requirements: the Stakeholder Map 01a2027e-b3fc-7af8-a4d2-53e0ba2cca67, Driver/Goal/Objective Catalog 01a2027e-e784-7a23-9098-ca96a7610047, Requirements Catalog 01a2027f-1a9a-78d0-bddb-1f7d1898d3f8 and Solution Concept Diagram 01a2027f-4e4b-72dc-88de-d3ae876995c3 at A/psa; the Business Capability Map 01a2027f-835a-7682-922b-a5ed89a1c39e at B/hld; the Data Entity/Data Component Catalog 01a2027f-b71a-753f-adec-3d7c8185de80 at C/hld; and the Technology Standards Catalog 01a2027f-e9b2-7af9-9758-acc4947a9122 at D/hld. Phases E–H carry no mandatory artefact set in this profile; they close on their contract kinds.

## Contracts

The profile's `contract_kinds` bind each closing phase to one contract kind: Phase A closes on a statement_of_architecture_work, Phase F on a delivery_contract, Phase G on a statement_of_intent and Phase H on a request_for_architecture. In the record, the live Phase-A Statement of Architecture Work is 01a2023e-4e59-75ad-b2ab-fd7d014511d2, approved 2026-11-22 under approval 01a2023f-11ac-7fe6-bf6f-101ced8f4ba2 and superseding 01a1f2c2-0e1a-787f-9011-46b424d1ec71; the live Phase-F delivery contract is 01a20280-25ea-759d-8f96-51980017b97e, approved by the programme approver. The Architecture Board approves architecture contracts under its decision limits, and the programme approver records the review level; a contract change re-opens the phase gate rather than leaving the old contract live.

## Adoption

The profile row 01a1f2c1-14c1-74c5-a078-eef117c4f82c records the board decision that adopted the profile at 2026-11-19T07:50:26Z with status adopted and version 3. The Architecture Board charter fixes the review cadence: it meets at each tranche review and on a contract request, so the tailored profile is revisited at the tranche-4 review 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce rather than on a separate calendar. The open reconciliation of the draft plan against the built measurement is carried as T9-R1 with review date 2026-12-15 under the programme architect conveyor-e2e, and the unmeasured runtime gate as T9-R2 with the same review date; neither is a waiver of adoption, and runtime acceptance of `/design/adm` through `adm.spec.ts` remains unclaimed.
