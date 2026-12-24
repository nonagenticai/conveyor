---
document_id: "01a2757b-eba1-7562-a293-bad70c9974cf"
version: 1
title: "Architecture and analysis pack — current state, options, risks"
project: "P0"
unit: "P0"
category: "architecture-analysis"
published_at: "2026-12-14T17:02:12.434919+00:00"
---

# Architecture and analysis pack — P0 (retrospective, 2026-11-26)

## Current state
The current-state analysis rests on the P0 baseline: V1 is far implemented with 25 measured-built slices and two partial (S14, S21), the T0 organisation spine is merged (#65, migration 0040), and the programme seed holds 47 projects with none for programme definition. `docs/SPEC_V2.md` is the design record and `docs/SPEC.md` the V1 build record. The pack published on 2026-11-18 at 08:18:20 (`01a1e007-09ee-73da-8733-28e0a343b509`) is the current-state, options and risk view between them.

## Options considered
The pack weighed defining the programme from the existing seed against inventing a parallel list, and adopted the seed update in plan §3 item 7. It weighed a document library against a row-backed programme model, and adopted SPEC_V2 §8.3's rows and gates. It also treated the SAFe cadence and the MSP definition track as complements rather than alternatives, which is the split SPEC_V2 §8.2 and §8.3 record.

## Risks
The risk view P0 leaves is one of dependencies: the typed architecture rows belong to T9 (#81), T1–T19 depend on P0's acceptance, and every benefit depends on operational change after delivery. The plan's acceptance conditions — passing `check-coverage`, an idempotent seed regen and a `build-docs` index of the plan — are the checks that would show the definition pack is coherent. This retrospective does not claim they were re-run on 2026-11-26.

## Dependency map
The map follows the SPEC_V2 §8.5 trace chain: stakeholder or driver to goal, to principle, requirement or decision record, to architecture artefact, to architecture contract, to project charter, to WBS deliverable and work package, then card, run, step, evidence, acceptance and closure. At programme level, P0 blocks T1–T19, tranche 1 depends on tranche 0's continue decision, and each benefit depends on the capability and operational area named in its profile.
