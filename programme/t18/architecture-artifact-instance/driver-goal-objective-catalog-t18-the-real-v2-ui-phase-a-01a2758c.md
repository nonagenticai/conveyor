---
document_id: "01a2758c-c1b4-7115-9ef8-4c1c531cf8bd"
version: 1
title: "Driver/Goal/Objective Catalog — T18 The real V2 UI (Phase A)"
project: "T18"
unit: ""
category: "architecture-artifact-instance"
published_at: "2026-12-14T17:37:09.259483+00:00"
---

# Driver/Goal/Objective Catalog — T18 The real V2 UI (Phase A)

## Metadata

Type catalog; phase A; plateau psa; owner the T18 lane under the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a20c80-b734-748a-b299-879ea19be681; tranche 4 id 01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The catalog is reconstructed from the plan's objective, the inception analysis and the measured starting state, and its objectives are stated so that the coverage instrument or a spec can falsify them.

## Entries

Six driver, goal and objective rows. D1 and G1 correct the measurement defect that credited the mock pages; D2 and G2 require real routes in the one application; D3 and G3 forbid fixtures and ad-hoc fetches; D4 and G4 sequence the five units on the single-writer router; D5 and G5 make the auth and tenancy gates explicit; D6 and G6 name the T12 loop as the final evidence. Each objective names the instrument that can test it, and the T12 objective is marked undelivered rather than assumed.

## Links

Derives from SPEC_V2 §10.5, §10.4 and §12 T18, docs/plans/T18-real-v2-ui.md, docs/plans/T18/inception-analysis.md and docs/decisions/0013-real-v2-ui.md (D64/D65, ADR 0009). Links the coverage instrument scripts/build-v2-coverage.py and docs/evidence/v2-coverage.json, the route table apps/web/src/app.rs, the e2e specs, acceptance/programme/T18.toml and issues #559, #562–#566, #629 and #630. The design pack is cited only as reference.

## Document

The document this catalog sits under is the T18 retrospective pack of 2026-11-24, whose live records are created by scripts/rework-project.py. The catalog supports the Statement of Architecture Work's acceptance criteria: the §12 gate is the objective set, the coverage instrument and the destination specs are the verifiers, and the two open delivery units are the remaining objectives. It records the drivers as reconstructed rationale, not as minutes of a contemporaneous workshop. Project id 01a20c80-b734-748a-b299-879ea19be681.
