---
document_id: "01a2757d-b30b-7256-990c-b6bed029befa"
version: 1
title: "Standing delegation — retrospective MSP/TOGAF rework"
project: "P0"
unit: "#511"
category: "decision"
published_at: "2026-12-14T17:04:04.458937+00:00"
---

> **A2 reconciliation (2026-12-26).** Current record (reconciled 2026-12-26): 83 projects, 18 tranches, 13 benefit profiles. The figures below describe the 2026-11-22 retrospective snapshot (48 projects, 14 tranches, 7 benefit profiles) — the superseded historical baseline, not current; the definition seed carries 75 projects, 17 tranches and 12 benefit profiles.


# Standing delegation — retrospective MSP/TOGAF rework

## Context

On 2026-11-20 the programme owner directed that MSP and TOGAF be applied retroactively to the whole Conveyor buildout: where a project still has a point, its missing artefacts are produced and the project is reworked from start to finish by the book; closure, waiver and retirement are not ways of avoiding the work. The operating record has no human seat to sign a decision — the owner's instruction is the delegation, and this output records it rather than inventing a human actor.

## Decision

The owner delegates to the delegate identity `conveyor-approver` (`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), with `conveyor-e2e` (`01a1e607-17d9-77d3-98d3-a43a87c4633d`) as executor, until 2027-02-18 or the owner's revocation, the authority to:

- record the 48 project viability verdicts;
- authorise tranche 1 from the existing tranche-0 `continue` review;
- decide Architecture Board matters and approve the capability-level Preliminary set once;
- take and approve the management, governance and boundary programme baselines;
- accept the 19 out-of-sequence closures as retrospective exceptions;
- accept conformance baseline v2 and re-baseline tranches 9–13 through change control.

Every act performed under this delegation cites this output's id in its evidence. The executor drafts the record and the evidence; the delegate approves, authorises, waives and closes. No act claims a human actor who did not act, and no act approves its own request.

## Consequences

- The authority record is repaired by dated delegated acts, not by rewriting history; the original tranche-0 review and the 19 closures remain as recorded.
- A gate that requires a distinct approver is satisfied by two real identities (`conveyor-e2e` and `conveyor-approver`), both active members of the tenant, not by a fabricated signature.
- When the delegation expires or is revoked, the authority to perform these acts ends with it; the records it produced remain.

## Evidence

- Issue #511 (the approved rework plan and its parts A–D).
- Claim commit `26506e41` on `issue/511-rework-path-authority`.
- Tenant members read live at 2026-11-20: `conveyor-e2e` and `conveyor-approver` are active admins of `nonagentic`.
- `docs/evidence/conformance-gap-register.json` at snapshot `a33e656`: 22 P0 / 131 P1 / 12 P2.
