---
document_id: "01a2757d-e2a8-756f-bc81-3f5014b2a8ac"
version: 1
title: "Project Brief — DESIGN-PUBLISH (retrospective, 2026-11-21)"
project: "DESIGN-PUBLISH"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:04:15.352150+00:00"
---

# Project brief — DESIGN-PUBLISH (retrospective, 2026-11-26)

## Outcome

DESIGN-PUBLISH publishes the SPEC_V2 studio design pack live. The project delivers the Project Brief, Evidence and Closure review outputs and the seven Phase A–D artefact documents dated 2026-11-22. The committed pack carries 165 outputs; the live public window carries 102 at the 2026-11-21 record. This brief is retrospective and dated 2026-11-26: it records the outcome the rework note describes, not a newly claimed delivery.

## Boundary

Out of scope is the republish from live rows, which the rework note assigns to U7, and any change to the live public window by this project. The project also does not re-author the seven A–D artefact documents, which were published on 2026-11-22; it adds the Phase E–H artefact content and the governance records the retro pack requires, including this brief.

## Reuse sources

The record reuses the snapshot's own rows: artefacts.json documents for the ten project documents, msp.json for the WBS deliverable 01a1ff3e-50d7-74e4-bf2c-5e866b75cc86 and the benefit profile 01a1e9df-1592-79a5-839e-037d8fe4251b, and programme.json for the project's meta. The rework note docs/evidence/rework/DESIGN-PUBLISH.md supplies the residuals, and docs/evidence/rework/DESIGN-PUBLISH.json supplies the acceptance state.

## Inception units

The project carries GitHub issues 32, 33, 36, 37, 89, 97, 103 and 149 in its meta, and it sits in tranche 0 under PI cadence 01a1ff21-33f0-7e5a-bafc-b09b6fc73c13 and refinement 01a1ff21-547f-73e8-b256-4bee7fdc9c70. The retrospective reconstitution of the lifecycle is the #526 unit; its 37 acts are the record of the work, read back one write at a time.

## Dependencies

The public window depends on U7's republish from live rows, and the project depends on the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 for its approvals. The benefit depends on the published pack, and the artefact packages depend on this content pack being applied by the rework batch before their red state can clear.

## Acceptance

scripts/verify-project.py --project DESIGN-PUBLISH --snapshot <fresh> is green with 11 checks and 0 failures at d7293f96, and the strict audit on the same snapshot carries no P0/P1 entry for the project. The closure gate 01a1ff3f-cc40-7000-bce5-85f41c4c0b13 is decided by an approver distinct from its requester. The later 2026-11-25 acceptance record is red on the artefact standard, which this pack addresses.

## Capabilities

The project exercises three capabilities: design publication, which turns the committed pack into live pages; evidence generation, which produces an evidence page and an acceptance record per project; and closure governance, which re-closes through the one gate with an approver distinct from the requester. Each is declared built in the record, and each names the document or gate that evidences it.

## Plan

The retrospective plan runs charter, Statement of Architecture Work, the seven A–D artefacts, the delivery contract and board decision, the WBS deliverable, the Phase-G review and the two declared outputs, then closure. This content pack extends the plan with the eight Phase E–H artefacts and the registers; it is authored on 2026-11-26 and is applied by scripts/rework-batch.py --tranche 0.
