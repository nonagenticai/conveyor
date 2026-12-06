---
document: merqi/M0-decisions/D9-autonomous-content-and-budget
version: 1
status: draft
project: M0
category: decision
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
---

# D9 — Autonomous content operation, audit and the per-programme budget

## Context

Content generation is agent work: a campaign programme's runs produce assets without a person
invoking each tool. The existing controls are the action registry and audit trail, per-tenant
licences, and usage metering; there is no per-asset approval. The owner was asked on 2026-12-04
what gate applies to generated content and what spend control applies to paid generation.

## Decision

**Decided by the owner, 2026-12-04.**

1. **Content generation is autonomous with audit.** Agents produce content without a per-asset
   human approval. The control is the audit trail: every generation is a recorded action invocation
   with its input, cost, effect and resulting document; every procedure run is a run record.
2. **Each campaign programme carries a spend budget.** Paid generation is metered against the
   programme's budget. Within the budget, runs proceed autonomously; crossing it requires a
   person's approval (an approval action, never a client-side rule).
3. **External publishing is out of v1 (D7).** Because outputs are documents only, the autonomous
   path has no external side effect; a human publishes.
4. The control is server-side: the licence gate and the budget check refuse before spend, and a
   refusal is shown verbatim. A client never decides what is affordable.

## Consequences

- M2 designs the budget field, its enforcement point and the approval that raises it; M5A
  implements the enforcement for creation actions; M5B and M5C inherit the same metering.
- M5A's acceptance replaces the old "paid production is gated and metered" scenario with a
  per-programme budget scenario: within-budget runs succeed; a crossing run is refused or routed to
  a person's approval.
- The audit trail is not optional: an invocation without a recorded cost cannot be reconciled
  against the budget, so the action schema and the usage record are part of the design.
- No per-asset approval queue is built; the approval queue remains for gates the server already
  defines.

## Evidence

- Owner answers, 2026-12-04 interview: content gate = "autonomous with audit"; spend = "per-programme
  budget", crossing it needs a person.
- `M0/reuse-and-dependency-map.md` (licences, billing and usage metering are measured conveyor
  primitives).
- `M0/blueprint-delta.md` §3.4 (paid work is gated and metered).

## Alternatives

- **Approve every asset** — rejected by the owner: it turns agents into drafts and blocks the
  campaign flow.
- **Metering only, no budget** — rejected: it records spend but does not control it.
- **Threshold approval per asset** — rejected: the owner chose a programme budget as the control
  point, not an asset price list.

## Links

- `D7-content-capability-scope.md`
- `D8-three-content-projects.md`
- `../briefs/M5A-content-creation.md`
- `../blueprint-delta.md`
