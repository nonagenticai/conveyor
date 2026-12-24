---
document_id: "01a2758b-e2c3-70c2-b3a9-6c508a6cf0fc"
version: 1
title: "Project Brief — P0 programme definition (retrospective, 2026-11-26)"
project: "P0"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:39:42.324682+00:00"
---

# Project Brief — P0 programme definition (retrospective, 2026-11-26)

## Outcome

After P0, the programme has a published and adopted definition set: the 21 output categories the standard declares, the 15-artefact TOGAF set, the seven measured benefit profiles with their map, the tranche plan and the governance record. Every delivery project then has a governing brief, and every benefit a measured profile, instead of a document library nobody binds to.

## Boundary

Out of scope is the delivery projects' own records and the U6 realization transition: P0 defines the programme, it does not deliver the slices or claim a benefit realised. The project must not fork the programme seed, the blueprint or the benefit profiles; a deviation is a change request, and the definition set is the one input the tranche reviews are held to.

## Reuse sources

The record already carries the SoAW, the delivery contract, the approved scope baseline and a compliant Phase-G review; those rows are verified, not duplicated. The design record docs/SPEC_V2.md supplies the standards, the plan docs/plans/P0-programme-definition.md supplies the definition set, and the existing published outputs supply the bodies the 21 categories must resolve.

## Inception units

The analysis unit inventories the record: the seven approved A–D artefacts, the 21 published output categories, the contracts, the baseline and the review, and states which packages are open. The architecture unit authors the eight E–H artefacts, the four Phase-E category documents and the five register kinds to the adopted standard, and records the artefact links the set is read through.

## Dependencies

The work runs under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14` and the tranche-0 authorisation recorded in the programme plan. The project depends on the closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` for its re-close, and every delivery project in tranches 1–13 depends on this definition set remaining live; the benefit profiles depend on U6 for their transitions.

## Acceptance

scripts/verify-project.py --project P0 on a fresh snapshot is green with zero failures, and the strict conformance audit carries no P0/P1 entry for P0. The closure gate `01a1fdd5-b773-78c3-87d1-8f3c5ae9eeda` is decided by an approver distinct from its requester, and the acceptance record is regenerated after the content pack is applied.

## Capabilities

The project exercises architecture, programme management, project management and business analysis. The sponsoring group authorises the mandate and the tranche decisions, the SRO is accountable for the coherent capability and the benefits, the BCM owns each benefit, and the programme architect authors the set under the delegation.

## Plan

The plan is docs/plans/P0-programme-definition.md: the definition set as 21 output categories, the project brief template and the per-project inception standard. The retrospective rework applies it through scripts/rework-batch.py --projects P0, which reopens, authors, reviews and re-closes the project on the record.
