---
document_id: "01a2758c-05d5-7515-9aed-a300fd828c2a"
version: 1
title: "Data Entity/Data Component Catalog — T10 SAFe cadence and MSP tranches (Phase C)"
project: "T10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:13.388295+00:00"
---

## Metadata

Type catalog; phase C; plateau hld; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d36-70c1-a5e8-f50956c5e3f9; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten persisted records. programme_cadence is the PI, demo, retro and refinement state machine; wbs_node carries the backlog deliverable and its four typed WSJF inputs; approval is the PI-plan gate; card holds the materialised draft and the retro card; programme_demo_credit is the typed demo evidence; lesson is the retro lesson; programme_tranche and programme_tranche_review are the MSP unit and its review; benefit_transition is the realisation record; and programme_baseline and programme are the governance rows. The cadence and tranche tables ship in migrations/0056_cadence_tranche.sql, per the recorded artefact entry; the suites run against real PostgreSQL 18.

## Links

Derives from the Phase B capability map and the data model in docs/SPEC_V2.md §8.2–§8.3. Reuses the T1 plan spine (wbs_node, project_baseline, project_register_item) and the S05 card table rather than creating a second plan or board store. The benefit rows follow the MSP six field groups described in §8.3.

## Document

The catalog is the data view of the slice. The note on each row names the recorded defect that matters to that row: presence-only tranche evidence, nullable baseline_ref, untyped benefit values, free-text ownership, the closure bypass and closure scope limited to the scope baseline.
