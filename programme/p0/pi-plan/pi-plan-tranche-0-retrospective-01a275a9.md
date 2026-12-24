---
document_id: "01a275a9-ae9b-7277-affe-c96f76f4a955"
version: 1
title: "PI plan — tranche 0 (retrospective)"
project: "P0"
unit: "tranche-0"
category: "pi-plan"
published_at: "2026-12-14T17:49:58.874195+00:00"
---

# PI plan — tranche 0 (retrospective)

## Objectives

The tranche-0 exit criteria, restated as this PI's objectives: every project in tranche 0 (P0,
PLATFORM, DESIGN-PUBLISH, SPEC-V2, S00, S01, T0) meets its acceptance with published evidence, and
the tranche review records continue, pause or stop. The seven deliverables below are the WBS nodes
that carry those objectives.

## Plan

The tranche-0 plan takes the seven deliverables below, one per project — P0, PLATFORM, DESIGN-PUBLISH, SPEC-V2, S00, S01 and T0 — each with its typed business value, time criticality, risk reduction and job size, and each stated as the deliverable materialised for this increment.

| project | deliverable | business value | time criticality | risk reduction | job size |
|---|---|---|---|---|---|
| P0 | the programme definition set, verified at the branch SHA | 8 | 8 | 5 | 15 |
| PLATFORM | the standing platform record (charter and baseline) | 5 | 5 | 3 | 6 |
| DESIGN-PUBLISH | the published design pack with its closure review | 5 | 5 | 3 | 12 |
| SPEC-V2 | the adopted specification and its closure record | 8 | 5 | 3 | 12 |
| S00 | the usage inventory and its evidence record | 5 | 5 | 3 | 12 |
| S01 | the UI-stack decision record | 3 | 5 | 3 | 13 |
| T0 | the model and contracts record | 8 | 5 | 3 | 12 |

## WSJF order

The four inputs are typed integers: business value is the contribution to B1 (auditable decisions);
time criticality is the tranche-0 review dependency; risk reduction is the conformance P0 count the
project closes; job size is the number of checks in its acceptance manifest. The score is computed
from those inputs, never stored.

Order: PLATFORM 2.17, P0 1.40, SPEC-V2 1.33, T0 1.33, DESIGN-PUBLISH 1.08, S00 1.08, S01 0.85.
P0 is taken before PLATFORM in the batch because the other six cite its definition set; that
dependency is the one exception to the order.

## Capacity and WIP

WIP limit 7 — the tranche's project count. The programme has one review board and one executor; the plan takes all seven, in the order above, and takes no project beyond them. The seven projects are P0, PLATFORM, DESIGN-PUBLISH, SPEC-V2, S00, S01 and T0, matching the WIP limit one for one, with P0 taken before PLATFORM because the other six cite its definition set.

## Evidence

The evidence for the tranche-0 PI lists the cadence rows `01a1ff21-33f0-7e5a-bafc-b09b6fc73c13` (pi) and `01a1ff21-547f-73e8-b256-4bee7fdc9c70` (refinement), the seven acceptance manifests under `acceptance/programme/` with their runs under `docs/evidence/rework/`, and the tranche-0 review of 2026-11-17 with delegation extension `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

- cadence rows `01a1ff21-33f0-7e5a-bafc-b09b6fc73c13` (pi) and `01a1ff21-547f-73e8-b256-4bee7fdc9c70`
  (refinement), recorded 2026-11-21
- the seven acceptance manifests under `acceptance/programme/` and their runs in `docs/evidence/rework/`
- the tranche-0 review of 2026-11-17 and the delegation extension `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

## Dependencies

P0's definition set is the input to the other six; the tranche-0 review is the gate the whole PI is judged by. That is the dependency behind the one exception to the WSJF order: P0 is taken before PLATFORM in the batch because the other six projects cite its definition set.

## Backlog refinement

The tranche-0 refinement cadence row is `01a1ff21-547f-73e8-b256-4bee7fdc9c70`, recorded 2026-11-21 beside the PI cadence row `01a1ff21-33f0-7e5a-bafc-b09b6fc73c13`. The refinement record fixes the seven deliverables and their typed WSJF inputs; the computed order above — PLATFORM 2.17, P0 1.40, SPEC-V2 1.33, T0 1.33, DESIGN-PUBLISH 1.08, S00 1.08, S01 0.85 — is taken from them, with P0 moved ahead of PLATFORM because the other six cite its definition set.

## Links

Issue #526; `docs/plans/P0-programme-definition.md`; `acceptance/programme/`.
