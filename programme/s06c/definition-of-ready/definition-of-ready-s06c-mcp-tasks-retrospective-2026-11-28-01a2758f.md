---
document_id: "01a2758f-d925-773e-81f1-04938a41f171"
version: 1
title: "Definition of ready — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:37:11.472630+00:00"
---

# Definition of ready — S06c MCP Tasks (retrospective)

## Independent

The pack stands on its own row set: it reads the pinned snapshot `/tmp/snap-7` and writes only S06c's charter, baseline, artefacts, registers, contract, WBS deliverable and closure records. The other two tranche members share the snapshot and the four cadence rows, but no act of S06c depends on their products or moves their rows.

## Negotiable

The record set is the pack's scope; the review's decision (#755) and the production promotion (#852) are owned elsewhere. Within the set, the wording of the charter, the seven A–D artefacts and the closure review is the author's to negotiate with the standard, not a fixed template.

## Valuable

S06c is benefit `B1` (auditable decisions): the task surface makes the run the durable record of what a client asked, was asked, and got. A green receipt turns that claim into a checked record instead of a prose claim, which is what the tranche review needs.

## Estimable

The refinement record measures eight open record packages for S06c (0 P0, 8 P1): charter, baseline, contract, review, the seven artefacts, the closure set. The factory journals every act, so an interrupted run resumes at the member it stopped on.

## Small

One pack, one factory run, one receipt, one closure; no product rebuild and no cluster change. The whole unit is one branch and one pull request, and the pack is 45 KB of authored prose rather than generated volume.

## Testable

Every claim has an executable check: the offline content checker at the pinned snapshot, the factory's post-write receipt with one row per manifest check, and the tranche exit gate that refuses a stale or red receipt.

## Dependencies

S06c depends on S04 (the action registry and `/mcp` transport), S05 (project and card actions), S06 (run and approval state machines) and S06b (the licence principal and tool list). No dependency is outside a closed tranche.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
