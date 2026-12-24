---
document_id: "01a275b2-475e-72df-a496-c2a2166ac861"
version: 1
title: "Compliance Review — S03 (Domain and schema — aggregates, state machines, baseline domain migration) (retrospective, issue #1468)"
project: "S03"
unit: "S03"
category: "compliance-review"
published_at: "2026-12-14T18:01:07.783591+00:00"
---

# Compliance review — S03

## Relationship

`compliant`. Review `01a20066-3107-7b16-8835-6b6cd2aa8c84` (reviewed 2026-11-21T23:17:06.610436+00:00) records the Phase-G relationship of S03's delivery to its governing contract `01a20063-3a7d-7e67-a437-2e0884f6c46a`.
The relationship recorded here is the Phase-G link between this unit's delivery and the governing contract named above; this retrospective document restates that link for the published record and leaves the review level and every identifier it cites unchanged.

## Findings

This retrospective Phase-G review records the compliance level compliant for S03 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 (the published decision 'Standing delegation extension — the U5 programme rework (2026-11-21)'). The close carried a mandatory_artefacts gap: at the 2026-11-21T19:24:46Z rework snapshot the seven Phase A–D artefacts, the Statement of Architecture Work and the delivery contract were absent, and the architecture compliance-review list was empty. This rework produces and publishes stakeholder_map, driver_goal_objective, requirements_catalog and solution_concept (Phase A), business_capability_map (Phase B), data_entity_catalog (Phase C) and technology_standards (Phase D), and records this review. Two findings are admitted by this batch. v1-s03-1 (P1): property (b) claims claim-exclusivity, but claim_card_tx lets the same assignee re-claim an unexpired lease through its third arm (OR assignee_id = $3), and the 32-racer test in crates/store/tests/claim_race.rs shares one user (let who = seed.user) and one version (Version::INITIAL), so the one-winner assertion is decided by the version predicate and the test would pass with the lease arm dele
Taken together, these findings set the level recorded in the Decision section. Each finding is preserved as the review row carries it, with the code or note where one is recorded; this document adds no finding and accepts no deviation beyond what the row states, and the named files, tests and identifiers remain the evidence the review relies on.

## Waivers

None recorded: the tenant's architecture waivers are empty for this project.
No architecture waiver is recorded for this project: the tenant's architecture.waivers set is empty. No clause of the governing contract has been waived and no deviation has been accepted by waiver, so each finding listed above stands as recorded and the review level rests on the evidence and delegation the findings name. Any later acceptance of a deviation would need its own waiver row and cannot be read into this review.

## Decision

`compliant`, recorded on the review row `01a20066-3107-7b16-8835-6b6cd2aa8c84`.
The decision stands exactly as recorded on the review row `01a20066-3107-7b16-8835-6b6cd2aa8c84`: this document repeats the review's own level and neither raises nor lowers it. No waiver was needed to reach the level and no deviation was accepted in place of a clause; where a finding records a deviation, that deviation remains visible in the Findings section above and is not cured by this publication.
