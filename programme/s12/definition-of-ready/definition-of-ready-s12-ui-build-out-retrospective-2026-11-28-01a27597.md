---
document_id: "01a27597-d368-744e-a5ac-e2b445fab345"
version: 1
title: "Definition of Ready — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:41:59.325461+00:00"
---

# Definition of ready

## Independent

A UI unit lands in `apps/web` and its spec; it needs no other unit's files. The real orderings are typed: the read model comes from the declaring slice and the cutover is S14's, neither of which this project's units edit.
## Negotiable

The outcome is the plan's screen table and gate; the markup, component split and exact assertions are settled at delivery, not in this brief.
## Valuable

A screen that shows its empty, error and happy state is what makes the UI's decisions auditable (`B1`), and the signed coverage check is what makes the delivery predictable (`B6`).
## Estimable

The baseline is `main@ea03b188a`, the files are named (the screen modules, the 22 specs, the parity check) and every acceptance command is a path or a check.
## Small

One unit is one issue, one branch and one PR; the gate's repair was one test-only unit (#965) that edited spec files only, and the closure is this pack's.
## Testable

Every scenario names its spec and carries a `@verify` id; a screen with no empty or error state is a product finding raised on the unit, not worked around in the test.
## Dependencies

| Relation | Edge | Why |
|---|---|---|
| acceptance-blocked-by | #755 | the factory run and the receipts wait on the tranche-10 authorisation |
| blocks | #755 | the tranche-10 exit reads S12's receipt and closure gate |
| related | #965 | the test-only unit that repaired the gate's state half at `9ef678e0f` (closed 2026-11-28); no ordering now |
| related | #962, #975, #976 | T5's code units; no ordering |
| related | #951, #952, #954 | the preparation pattern for tranches 7-9 |
| related | #852 | the same replay record is promoted there |
| needs | S01, S02, S04, S05-S11, S17, S18 | every one is built |

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
