---
document_id: "01a27599-990d-712e-a473-6c902b3c9bf8"
version: 1
title: "Definition of ready — T12 One organisation loop (retrospective, 2026-11-28)"
project: "T12"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:44:04.974816+00:00"
---

# Definition of ready — T12 One organisation loop (retrospective, 2026-11-28)

## Independent

The unit is one pack and one readiness set confined to `docs/evidence/rework/tranche-13/**`, `docs/evidence/record/inputs/tr13/**` and the `acceptance/programme/T12.toml` gate text. It is file-disjoint from the other tranche lanes, and its only ordering is the typed acceptance dependency on #755.

## Negotiable

The outcome is fixed: the readiness rows, the pack's acceptance by the offline checker at a pinned snapshot, the manifest's gate text and the closure review. The pack's prose, the WSJF integers and the closure review's wording are settled at delivery against the snapshot.

## Valuable

The unit clears six of T12's seven open packages, publishes the declared closure output and removes the manifest's false 'NOT built' claim, handing #755 a tranche whose only remaining step is authorisation. The benefit is enabling: T12 is V2's acceptance harness, and B1 is realised through it rather than by it.

## Estimable

The baseline is `main@e9628d61a`; every cited path resolves there; the replay record, the ten record acts and every acceptance command are named. The tranche-9 lane measured the same shape at ten acts and one pack, so the estimate is a measured one.

## Small

One issue, one branch `issue/968-tranche-13`, one PR opened at execution. One member, one pack, one readiness set and one manifest edit.

## Testable

Every scenario carries a `@verify` id and an exact command; the readiness assertion reads the fresh snapshot's cadences, WSJF, PI outputs and retro lesson; the checker reads the pack against the snapshot; the dry run names the single authorisation refusal.

## Dependencies

`acceptance-blocked-by #755` only, sourced from the tranche-13 entry criterion in `seed/programme-definition.json`. There is no `blocked-by` edge, so the issue is not `status:blocked`; the other tranche lanes are related, not ordered.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
