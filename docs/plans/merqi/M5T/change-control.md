---
document: merqi/M5T/change-control
version: 1
status: draft
project: M5T
category: change-control
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# M5T — change control

The baseline this document controls is [baseline.md](baseline.md) v1, measured at
`origin/main@d8bb574bb` on 2026-12-06 plus the claim commit `0870b1ef2`. An approved baseline is
immutable: a scope, schedule or cost change is a change request, never an edit in place. The
programme-manager prepares the request; the Board or the owner decides; no session approves its
own change.

## Change requests

A change request is raised through the `changes.request` action (project-manager skill) and
carries:

- the identifier `CR-M5T-nnn` and the date;
- the affected baseline item — the part (P1–P9), the file set in [wbs.md](wbs.md), the scope or
  cost statement in [baseline.md](baseline.md), or the contract version;
- the cause: an owner direction, a measured defect, a dependency change, or a design discovery;
- the proposal and the alternative of doing nothing;
- the impact statement below, written before the decision;
- the requested decision and the decider.

A change after the delivery contract is approved is a **new contract version** and re-opens the
design gate and the Phase-G review. A change that forks a surface — a new crate, a second secret
store, a local video service, a second scheduler — is a change request, not an implementation
choice. A record without a named decider and date is `pending`, never approved.

Current requests:

| ID | Request | Cause | Status |
|---|---|---|---|
| CR-M5T-001 | the unit contract rewrite: the nine-part work package supersedes the old docs-only P1–P4 | owner direction 2026-12-06; #1725 | decided (owner, 2026-12-06) — recorded in the issue and `registers.md` C-M5T-04 |
| CR-M5T-002 | the platform prerequisite is an external change set (licence tuples, ingress forward rules, route registry), not conveyor work | the measured public routes; M5T-ADR-002 | decided (owner, 2026-12-06) — tracked as D-M5T-01, not absorbed into this lane |
| CR-M5T-003 | baseline v1 approval | the inception set at S3/S4 | pending — the Board/owner signature |

New requests are registered in this table and in the live record when they are raised; none is
invented here.

## Impact

Every request states its impact on all six dimensions; an impact statement that omits one is
returned, not decided.

| Dimension | What the request must state |
|---|---|
| Scope | the part and files added, removed or changed; the effect on the P1–P9 scope baseline and the out-of-scope list |
| Schedule | the session sequence S0–S14 and the gates affected; whether the serial order changes |
| Cost | the lane and CI budget effect (one PR, two full runs plus at most one fix run); any new runtime, service or host cost; no token-spend KPI is introduced |
| Benefit | the enabling-benefit status and any effect on M1's candidate baseline; the project claims no direct benefit |
| Risk | the register rows added, changed or closed (R-M5T-nn), with their check |
| Contract | whether the delivery contract version changes and which gate re-opens |
| Architecture | whether the change deviates from D2, D10, D7's amendment, D8 or ADR 0007; a deviation is a waiver or a new decision, never a silent fork |

The design gate and the Phase-G review are re-run only after the impact is recorded and the
decision is signed; a change does not retroactively approve work done before it.

## Decisions

| ID | Decision | Decider | Date | Record |
|---|---|---|---|---|
| CR-M5T-001 | approved: the nine-part unit contract replaces the old docs-only P1–P4 | owner | 2026-12-06 | #1725; D10; `registers.md` C-M5T-04 |
| CR-M5T-002 | approved: the platform prerequisite is external to the conveyor lane | owner | 2026-12-06 | D10; M5T-ADR-002; `registers.md` D-M5T-01 |
| CR-M5T-003 | baseline v1 | Architecture Board / owner | pending | this document; `baseline.md` v1 |

Rules:

- The requester never decides its own change; a distinct seat decides and the row records who and
  when.
- An approved change updates the WBS node, the baseline version and the affected registers in the
  same commit as the decision record.
- A rejected change is recorded with its reason; it is not deleted.
- A blocked decision is recorded as blocked; it is never fabricated as approved.

## Links

- Baseline under control: [baseline.md](baseline.md)
- WBS: [wbs.md](wbs.md)
- Registers: [registers.md](registers.md)
- Delivery contract: [delivery-contract.md](delivery-contract.md)
- Compliance review: [compliance-review.md](compliance-review.md)
- ADR register: [adr-register.md](adr-register.md)
- Unit: #1725
