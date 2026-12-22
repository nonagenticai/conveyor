---
document: architecture/services/AS-33-sales-lead-to-order
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: M3, M6
---

# AS-33 — Sales lead-to-order

Layer: application · Capability: **C-11** Sales · Business service: **BS-11** · Provider:
`apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Design target — action family served.** `sales.*` (2: `sales.advance`, `sales.approve`)
> exists in `docs/design/data/actions.json` (1204 actions, version 1). The delivery project M3
> measures 0 actions / 0 modules / 0 tables (`unproven`), C-11 is `DEFERRED`, and the BDD's
> `Verify:` lines remain `to create` until M3 builds them. A lead is also a typed card today
> (`cards.*` with `card_types.*`/`custom_fields.*`); the typed-card substitution is still to be
> decided.

## Action family

**Served family** — `sales.*` (2: `sales.advance`, `sales.approve`). Adjacent typed-card rows:
`cards.create`, `cards.move`, `cards.update`, `custom_fields.set_value`, `cards.spec_put`.

## User story

As a **qualified lead owner (M3/M6)**, I want **a qualified lead to become a governed sales card
that advances through a published sales procedure**, so that **a sale is a typed transition with
an accountable seat and evidence, not an untracked conversation**.

## Gherkin acceptance

```gherkin
Feature: Sales lead-to-order
  # source: capability-model.md §5.3 (AS-33: action family sales.*)

  @verify=svc-33.1
  Scenario: a qualified lead advances to an order
    Given a qualified lead card with its accountable seat
    And a published sales procedure for the tenant
    When the target sales advance is invoked for the next procedure step
    Then the lead card moves to that step's state
    And the transition records the procedure step and its evidence

  @verify=svc-33.2
  Scenario: an unqualified lead cannot become an order
    Given a lead card that fails the qualification fields
    When the target sales advance is invoked to the order step
    Then the call is refused
    And the lead card keeps its state

  @verify=svc-33.3
  Scenario: the executor cannot approve its own sale
    Given a sales card carried by a bound job
    When that same job requests the approval that closes the sale
    Then the call is refused
    And no approval row is written

  @verify=svc-33.4
  Scenario: a missing sales procedure fails closed
    Given no published sales procedure for the tenant
    When the target sales advance is invoked
    Then the call fails before any transition
    And the error names the missing procedure
```

## Verification

| @verify | Verify |
|---|---|
| `svc-33.1` | to create at `crates/actions/tests/sales_lead_order.rs::a_qualified_lead_advances_to_an_order` |
| `svc-33.2` | to create at `crates/actions/tests/sales_lead_order.rs::an_unqualified_lead_cannot_reach_the_order_step` |
| `svc-33.3` | to create at `crates/actions/tests/sales_lead_order.rs::a_job_cannot_approve_its_own_sale` |
| `svc-33.4` | to create at `crates/actions/tests/sales_lead_order.rs::a_missing_sales_procedure_fails_closed` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the sales rows are new; the interim typed card reuses AS-10's contract unchanged |
| **Negotiable** | the outcome (a governed lead-to-order transition) is fixed; the family names and card type are the design decision |
| **Valuable** | realises C-11; the delivery project M3 is `unproven` with 0 actions / 0 modules / 0 tables measured, and C-11 is `DEFERRED` |
| **Estimable** | the project mapping exists (M3/M6); the action family is in the census and M3 measures 0/0/0, so the substitution decision and acceptance precede the build |
| **Small** | one service, one decision issue, one build issue |
| **Testable** | four scenarios; all Verify lines are `to create` |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-33.1` | lead card advanced and evidence recorded | to create at `crates/actions/tests/sales_lead_order.rs::a_qualified_lead_advances_to_an_order` |
| `svc-33.2` | refusal, state unchanged | to create at `crates/actions/tests/sales_lead_order.rs::an_unqualified_lead_cannot_reach_the_order_step` |
| `svc-33.3` | refusal, no approval row | to create at `crates/actions/tests/sales_lead_order.rs::a_job_cannot_approve_its_own_sale` |
| `svc-33.4` | config refusal naming the procedure | to create at `crates/actions/tests/sales_lead_order.rs::a_missing_sales_procedure_fails_closed` |

Invariant proved: **INV-SVC-7** (dual control) and **INV-SVC-4**. **Prerequisite:** decide the
typed-card substitution (a card type plus custom fields) or the served `sales.*` family, then
close M3's acceptance (`unproven`, 0/0/0 measured) and design the published sales procedure
(M3/M6).
