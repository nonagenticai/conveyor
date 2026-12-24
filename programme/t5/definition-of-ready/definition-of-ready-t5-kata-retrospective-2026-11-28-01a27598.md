---
document_id: "01a27598-1ad4-7490-9d2c-4863d797f48e"
version: 1
title: "Definition of Ready — T5 Kata (retrospective, 2026-11-28)"
project: "T5"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:42:17.635103+00:00"
---

# Definition of ready

## Independent

A kata unit lands inside the kata action family and its tests; it does not need another unit's files. The real orderings are typed: the instrument comes from S16-S20 and the development handoff is T6, neither of which this project's units edit.
## Negotiable

The outcome is fixed by SPEC_V2 §12's T5 gate and its five acceptance rows (A1-A5); the implementation of a new instrument class or a digest column is settled at delivery, not in this brief.
## Valuable

The outcome removes the named gap the register carries: an improvement that cannot be measured on the instrument it named, and a kata that could run inside the tenant it coaches. It maps to `B3` self-development and `B1` auditable decisions.
## Estimable

The baseline is `main@ea03b188a`, the files are named (the kata action family, migrations 0066/0067, the eval run row), and every acceptance command is a test target.
## Small

One unit is one issue, one branch and one PR; the three findings were split by the owner decision of 2026-11-28 into three code units — #962 (the run-pinned instrument digest), #975 (the kata tenant and its adoption gate) and #976 (the contract-test instrument class) — because each is independently testable and reviewable, though they share the kata and eval surfaces.
## Testable

Every scenario carries a `@verify` id and a test target; a scenario without a test is marked to create in the acceptance document rather than counted as passing.
## Dependencies

| Relation | Edge | Why |
|---|---|---|
| acceptance-blocked-by | #962 | `v1-p93-1:T5`, the run-pinned instrument digest — landed at `8588c1edf` (PR #978); the receipt's `T5-rework` reads the execution's re-derived register |
| acceptance-blocked-by | #975 | `v1-w1b-3:T5`, the kata tenant and its adoption gate, keeps the receipt's `T5-rework` red until it lands |
| acceptance-blocked-by | #976 | `v1-p119-1:T5`, the contract-test instrument class, keeps the receipt's `T5-rework` red until it lands |
| blocks | #755 | the tranche-10 exit reads T5's receipt and closure gate |
| related | #965 | S12's test-only unit; no ordering |
| acceptance-blocked-by | #755 | the factory run and the receipts wait on the tranche-10 authorisation |
| related | #852 | the same replay record is promoted there |
| needs | P0, T2, S16, S17, S18, S19, S20 | the instruments and surfaces the kata reuses |

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
