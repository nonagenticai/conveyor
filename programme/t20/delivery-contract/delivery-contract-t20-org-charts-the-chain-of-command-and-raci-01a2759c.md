---
document_id: "01a2759c-a88c-7782-95eb-b9e4e7be8414"
version: 1
title: "Delivery contract — T20 Org charts, the chain of command and RACI"
project: "T20"
unit: "T20"
category: "delivery-contract"
published_at: "2026-12-14T17:48:08.073402+00:00"
---

# Delivery contract — T20 Org charts, the chain of command and RACI

## Commitments

The project is accepted when the SPEC_V2 §12 T20 gate holds in all nine clauses (`docs/plans/T20/delivery-contract.md` §2.1):

1. A programme and a project each render their chart from the one graph.
2. A seat resolves `accept` to the lowest ancestor holding it, refusing `409 no_authority_in_chain`.
3. A second `A` on a subject is `409 accountable_exists`.
4. One seat as both `R` and `A` is `422 dual_control_same_holder`, while a tenant with exactly one active human member may carry both letters on two seats held by that member.
5. A benefit resolves to its accountable seat through the RACI `A` or the change chain's `approve` class.
6. The implementer of a work package cannot be the seat that accepts it.
7. A lapsed delegation stops resolving on its own date.
8. A note to a vacant seat is `409 position_vacant`.
9. No note moves a card.

Each clause is owned by at least one unit and evidenced through that unit's scenarios, never by prose. Units: U1 seats/chain (#1130), U2 resolver/escalation (#1136), U3 RACI (#1141), U4 collaboration/queues (#1169, PR #1294), U5 destinations (#1182, PR #1323), U6 registration (#1183, PR #1353), U7 sole holder/accountable seat (#1194, PR #1309). The issue/PR facts are measured in `docs/plans/T20/evidence.md`; the live contract row, Board decision and approval are **to record**.

Delivery method: one issue = one branch `issue/<n>-<slug>` = one non-draft PR with `Closes #<n>`; work in `.worktrees/issue-<n>`; local gate (`gate-affected.sh`, `gate.sh`, docs link check) green before the PR; two full CI runs per issue plus at most one fix run.

## Compliance method

1. **Subject.** The Phase-G review reads the live delivery contract (`kind=delivery_contract`, phase `f`), not the SoAW; the contract is recorded through `architecture.contracts_request` → `architecture.board_decide` → `architecture.contracts_approve`.
2. **Exactly one level** per delivery project, from `irrelevant`, `consistent`, `compliant`, `conformant`, `fully_conformant`, `non_conformant`, with findings and evidence refs; a second level is refused.
3. **Measurement.** Each §2 clause is checked against its cited evidence, the unit DoD and the live read-backs. A clause without cited evidence is a finding, and the level names it.
4. **Waivers.** A deviation is rejected, mitigated, or accepted through `architecture_waiver` for a defined period, naming the accepting asset owner, reason, additional cost and risk and reassessment date. No session records an owner, approval or verdict on the owner's behalf.
5. **Definition of done.** `docs/plans/T20/bdd-pack.md` (T20-A13–A16): one story per unit, Gherkin with one `@verify` per scenario, INVEST DoR, and a DoD as one row per scenario with command and result.

## Approval

The live `architecture_contract` row, the Board decision and the distinct-approver approval are **to record**. The contract derives from the Statement of Architecture Work (`docs/plans/T20/statement-of-architecture-work.md`) and the plan's objective and gate; it commits the delivery to U1–U7 and to the SPEC §12 T20 gate and authorises nothing outside the plan's §3 scope and §11 not-claimed list.

A scope change is a change request plus a new contract version: the approved body is immutable, the change is recorded as `project_register_item(kind='change')`, and the new version re-opens its gate (`docs/plans/T20/delivery-contract.md` §6). No approval or verdict is claimed by the current draft; the Architecture Board reviews and a distinct approver approves.
