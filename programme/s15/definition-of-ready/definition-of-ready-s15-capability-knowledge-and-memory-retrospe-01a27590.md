---
document_id: "01a27590-4fda-7401-a462-017b75ef72e9"
version: 1
title: "Definition of ready — S15 Capability, Knowledge and Memory (retrospective, 2026-11-28)"
project: "S15"
unit: ""
category: "definition-of-ready"
published_at: "2026-12-14T17:37:30.189569+00:00"
---

# Definition of ready — S15 Capability, Knowledge and Memory (retrospective)

## Independent

The pack writes only S15's record rows against the pinned snapshot. It shares the tranche's four cadence rows and the snapshot with S06c and S16, but its product lane (#9, PR #949) is separate, and the pack is authored so that the member stays active whatever the other two do.

## Negotiable

The rework completes the lifecycle record for a capability that is partly built; the remaining product work is the slice plan's, not this pack's. The review level (`consistent`) is the negotiated honest position: the set is consistent with the plan and not yet compliant with the gate.

## Valuable

S15 is the tranche's largest bet: a capability aggregate that binds an executor and pinned knowledge to memory. A green receipt with an active row tells the review exactly what exists and what remains, which is worth more than a closed row that would hide step 5.

## Estimable

The refinement record measures thirteen open packages for S15: the same record set as the closed members plus the unpublished declared output and the active-member checks. The WSJF job size (13) is the largest in the tranche for that reason.

## Small

One pack, one factory run with `--keep-active`, one receipt; no product rebuild and no closure. The unit remains one branch and one pull request, and the pack is authored prose bound to the snapshot.

## Testable

The offline content checker refuses any identifier absent from the snapshot; the factory's post-write receipt carries one row per manifest check; the tranche exit refuses a red or stale receipt. The review level is testable against the open findings, not against its own prose.

## Dependencies

S15 depends on S13's `agent.run`, S10's copilot surface, S09's strata ingest and retrieval, S11's start seam, S03's catalogue and S16's prompt-audit provenance; the product lane #9 (PR #949) remains open and is the acceptance block named in the issue.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
