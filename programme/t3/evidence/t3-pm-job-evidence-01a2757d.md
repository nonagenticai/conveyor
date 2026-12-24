---
document_id: "01a2757d-5253-709f-a455-854e8ff0ebd5"
version: 1
title: "T3 PM job — evidence"
project: "T3"
unit: "T3"
category: "evidence"
published_at: "2026-12-14T17:03:40.620181+00:00"
---

# Evidence — T3 PM job (retrospective, 2026-11-26)

## Claim

T3 delivered the PM job of SPEC_V2 §12: a PM runs a project request end to end; the PM cannot approve its own gate; a baseline change requires a change request. The project is recorded as built under closed issue #74, and the 2026-11-26 rework completes the governance record around it — the charter, the seven A–D artefacts, the scope baseline, the delivery contract, the five register kinds, the WBS deliverable, the Phase-G review, the project-brief, the evidence and the closure review.

## Evidence
The snapshot carries the approved scope baseline, of kind scope, taken on 2026-11-26 and approved by 01a1e8a7-8b23-76a9-9114-aafb95f7a545. The published outputs are the evidence 01a1ee73-db2e-76b5-8c92-076f14dc94ec, the project brief, the closure review, the architecture artefact index, the project registers, the project WBS, the change-control record and the delivery-contract page. Issue #74 is closed, and the tranche-3 review decided continue on 2026-11-26.

## Verification
The T3 gate is checked by the record: the closure gate was decided by an approver distinct from its requester, the baseline is approved, the charter gate is approved, the WBS deliverable carries 8, 8, 5, 3, the accepted deliverables carry demo credits, the tranche retro carries a lesson, and no open P0 product finding remains. The pre-rework receipt docs/evidence/rework/T3.json, generated 2026-11-25, was red on T3-contract, T3-review, T3-artefact-standard and T3-rework, and this pack is the authored record that supplies those rows. The pack itself is checked offline by scripts/rework-content-check.py --project T3 --wsjf 8,8,5,3 --closes true before the factory performs any live write; the live checks are read back after the factory run, not asserted here.

## Links
The governance record is the delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the project 01a1d039-0d33-7915-8833-75f4dc31cc07, the approved scope baseline, the tranche-3 row 01a1e9e0-eb54-74d8-a2b5-44fb2b87eb52 and the tranche-3 review. The plan is docs/SPEC_V2.md#12 and the issue is nonagenticai/conveyor#74. The existing receipt docs/evidence/rework/T3.json remains beside this pack as the statement of what the rework had to close.

## Gap

Two limits are recorded and neither is closed by the pack alone. First, the record is reconstructed from the snapshot facts, the SPEC_V2 row and the existing receipt; it does not replay each PM run that preceded the rework, so it evidences the lifecycle record rather than every execution step. Second, the pre-rework receipt also carried seed_live_drift:T3, which is closed by the factory's live publish of this record rather than by the authored pack; until that publish is recorded, the drift stays visible instead of being declared green.
