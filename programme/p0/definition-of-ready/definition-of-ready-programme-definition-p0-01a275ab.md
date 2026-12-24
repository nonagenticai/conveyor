---
document_id: "01a275ab-6db7-75fe-919f-a3466d796f4c"
version: 1
title: "Definition of ready — Programme definition (P0)"
project: "P0"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:51:56.848646+00:00"
---

# Definition of ready — Programme definition (P0)

## Independent

The three units are file-disjoint: #120 changes the seed and coverage; #121 authors the definition documents; #122 authors the reuse map and the architecture pack. P0 has no incoming dependency; T1–T19 depend on it.
The three units are file-disjoint: #120 changes the seed and coverage, #121 authors the definition documents, and #122 authors the reuse map and the architecture pack. P0 has no incoming dependency, and T1–T19 depend on it through the start gate, so the units can proceed without colliding on shared files.

## Negotiable

The outcome is fixed — the definition set accepted and the programme unblocked. The document set and the order of the three units were settled at delivery.
The fixed outcome is the accepted definition set and an unblocked programme; the exact document set and the order of the three units were settled at delivery rather than prescribed up front. This keeps the acceptance fixed while leaving the shape of the work open to change.

## Valuable

P0 removes the named gap: the programme had no definition project and T1–T19 could not start. It maps to B6 — the register, the audit and the published scorecard agree at every tranche review — and to the definition set's own acceptance.
The value is that the programme gains its definition project and T1–T19 are released to start, with the register, the audit and the published scorecard agreeing at every tranche review.

## Estimable

Baseline `main` at the P0 claim; the plan, the seed and the three units name every file. The plan's §8 acceptance is the measured target.
Baseline main at the P0 claim, the plan, the seed and the three units together name every file the work touches, and the plan's §8 acceptance is the measured target against which the result is checked. Nothing is estimated without a named file and a named target.

## Small

One issue per unit, one branch and one PR each; #120, #121 and #122 are the three units.
Each unit is a single issue with one branch and one PR: #120, #121 and #122 are the three units. No unit is split further and no unit carries an unrelated change, so the programme definition stays a small, bounded delivery.

## Testable

Every part of each unit carries a Given/When/Then scenario with a `Verify:` command; the plan §8 acceptance is the project-level test.
Every part of each unit carries a Given/When/Then scenario with a Verify: command, and the plan §8 acceptance is the project-level test. The definition is ready only when those scenarios can be run as written and the plan acceptance can decide the project.

## Dependencies

- blocked-by: none — P0 has `depends_on: []`.
- blocks: T1–T19, through the start gate.
- related: the programme definition set and the architecture capability baseline.
P0 has no blocked-by dependency; it blocks T1–T19 through the start gate and is related to the programme definition set and the architecture capability baseline. The relation is one-way through the gate, with no unrelated coupling added.

## Notes

Reconstructed for standard v4 on 2026-11-28; the project's closed state is the record's.
The reconstruction was made for standard v4 on 2026-11-28 from the project's record; the project's closed state is the record's own, and this document records its readiness without asserting a different status or re-dating the original delivery.
