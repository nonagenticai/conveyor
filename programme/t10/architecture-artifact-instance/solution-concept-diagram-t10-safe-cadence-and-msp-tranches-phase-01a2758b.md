---
document_id: "01a2758b-fcd9-72b3-8857-b661f06d508a"
version: 1
title: "Solution Concept Diagram — T10 SAFe cadence and MSP tranches (Phase A)"
project: "T10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:36:01.041435+00:00"
---

## Metadata

Type diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d36-70c1-a5e8-f50956c5e3f9; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten nodes and flows. The approved PI plan is the gate on materialisation: programme_cadence drives cadence::tick, a wbs_node carries the four typed WSJF inputs, and a card is drafted per deliverable within the WIP slots. An accepted deliverable earns a programme_demo_credit only with a typed evidence array. A retro card must teach every finding as a lesson before it closes. The MSP unit is programme_tranche with programme_tranche_review as its continue, pause or stop gate, and benefit_transition records a measured baseline before a realized status. Two defects are drawn rather than hidden: the tranche-review key check is presence-only (v1-p83-1) and programmes.update is a bypass edge to closed (v1-p83-5).

## Links

Derives from the Phase A requirements catalog and the §8.2 and §8.3 concept in docs/SPEC_V2.md. Realizes the solution view over the T1 plan-spine tables and the S05 card table; it adds no second plan store, no second card store and no stored WSJF score. The cadence rows for tranche 4 are 01a202a1-dbb9-7e49-b64a-cf97c3fab095 (PI), 01a202a1-f4ee-7acc-8e57-50ac6f0417fd (demo), 01a202a2-0e3f-75be-9f2b-c572ddcdfce9 (retro) and 01a202a2-2705-7392-a2d1-03ca2b3a174e (refinement).

## Document

The diagram is the concept the seven A–D artefacts describe from their own viewpoints. The open edges are recorded as findings, not omitted: a reader can see exactly where the gate is proved and where the record still relies on presence-only checks.
