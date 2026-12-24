---
document_id: "01a2758b-e1e7-7628-9300-54b9baa138f9"
version: 1
title: "Driver/Goal/Objective Catalog — T10 SAFe cadence and MSP tranches (Phase A)"
project: "T10"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:35:59.251518+00:00"
---

## Metadata

Type catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d36-70c1-a5e8-f50956c5e3f9; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Entries

Ten driver-goal pairs. D1–D3 cover the WSJF arithmetic and its refusals: no stored score, a WIP bound on materialisation, and a positive job size. D4 is backlog refinement, which flags stale or unscored rows and clears the flag when a row scores again. D5–D6 are the approved-plan gate and the idempotent cadence tick. D7 is the demo evidence gate; D8 is the retro lesson rule; D9 is the tranche review evidence, open on v1-p83-1 and v1-p83-4; and D10 is benefit realization, open in part on v1-p83-2 and v1-p83-3. Each pair names the test functions that record the goal, taken from the project's artefact entries rather than re-executed by this pass.

## Links

Derives from the SPEC_V2 §12 T10 gate and acceptance/programme/T10.toml. Realizes the Phase A driver-goal view over the programme cadence and tranche machinery; reuses the T1 plan-spine vocabulary (wbs_node, project_baseline, programme_tranche) rather than introducing a second planning store.

## Document

The catalog records the intent the slice answers. Two of its ten goals are open at the snapshot: the tranche review accepts placeholders and the benefit transition compares no typed value pair. The catalog states that rather than claiming conformance.
