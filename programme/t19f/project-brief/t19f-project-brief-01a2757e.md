---
document_id: "01a2757e-b68f-72e1-b4bf-e13a7ecc919b"
version: 1
title: "T19F — Project brief"
project: "T19F"
unit: "T19F"
category: "project-brief"
published_at: "2026-12-14T17:05:08.060346+00:00"
---

# Project Brief — T19F Decision-Forum Governance (retrospective, 2026-11-27)

## Outcome

A forum policy changes by publishing a new immutable version while an in-flight meeting keeps its pinned one; a board subject decision is taken in a sitting whose approval carries one decision per qualifying seat with `via='meeting'`; a cadence row names its meeting type and materialises exactly one meeting. The live gate asserts all three on the record, and the project's closure is deferred to the tranche-6 review.

## Boundary

T19F owns the policy authoring route, the body and cadence bindings, the sitting actions and the materialisation. It does not own the meeting arithmetic (T19), the authoring route itself (T17), the direct board path, the approval primitive, the T18 shell, or any chat/AV/transcript store. The `fr`-era decision surfaces are not revived.

## Reuse sources

T19's `close_item_tx` and the meeting outcome arithmetic; T17's `authoring.intake/draft/review/publish`; the existing approval and approval_decision rows; the existing `meeting`, `governance_body` and `programme_cadence` tables. The migration is additive and adds no table.

## Inception units

The plan's P1–P5 are the inception sequence: the policy authoring route and the type reads; the body-sitting binding; the cadence materialisation; the mock and real meetings surfaces; the programme record, the live chain and the live gate. Each has BDD scenarios with test targets in the plan.

## Dependencies

T19 supplies the decision forum and the arithmetic; T17 supplies the authoring route. The plan records #606/#650 as provenance, #655 as adjacent and #565/#566 as the T18 screen. The tranche-5 review authorised tranche 6, which carries this project as its last delivery member.

## Acceptance

The live gate is the acceptance: 13 checks over the policy v1/v2 pinning, the sitting's per-seat decision and the chair attribution, and the cadence materialisation, recorded in `docs/evidence/t19f/live-gate-check.txt`. The suites `meetings_authoring` and `meetings_binding` carry the construction proof, and the receipt is green on the sixteen manifest checks at the pinned snapshot.

## Capabilities

Versioned forum policy, bound board decisions, bound cadence slots and the preserved direct path. Each is delivered by a named action family and asserted by a suite or a live-gate check; the mechanisms are catalogued in the Phase C data view.

## Plan

The plan is `docs/plans/T19F-meeting-bindings.md`, delivered through #682 (plan), #683 (implementation) and #684 (live proof). The contemporaneous MSP, TOGAF and SAFe documents live under `docs/plans/T19F/`. This brief is the retrospective reading, and the tranche-6 review is the closure forum.
