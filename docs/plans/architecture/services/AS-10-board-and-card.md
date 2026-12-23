---
document: architecture/services/AS-10-board-and-card
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T0, T1
---

# AS-10 — Board and card

Layer: application · Capability: **C-04** Work-package completion · Business service: **BS-04** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `cards.create`, `_get`, `_list`, `_update`, `_move`, `_claim`, `_release`, `_renew`, `_assign`, `_comment`, `_archive`, `_unarchive`, `_duplicate`, `_add_label`, `_remove_label`, `_remove_feature` | the card lifecycle |
| `cards.spec_get`, `cards.spec_put` | the §5.8 work-package spec |
| `cards.ledger_append`, `cards.ledger_list` | the card's append-only ledger |
| `boards.get`, `boards.set_member` | board membership |
| `card_types.list`, `custom_fields.*` | typed card fields |

## User story

As an **implementer seat**, I want **a card whose spec carries the §5.8 story, scenarios, INVEST
and DoD, and whose transitions are typed**, so that **a work package can be claimed, carried and
proved without a second tracking store**.

## Gherkin acceptance

```gherkin
Feature: Board and card
  # source: capability-model.md §5 (AS-10); action family cards.*, boards.*

  @verify=svc-10.1
  Scenario: a card is created in a board
    Given an authorised seat on a board in a tenant scope
    When cards.create is invoked with a card type and an owner
    Then exactly one card row is written
    And exactly one event records the creation

  @verify=svc-10.2
  Scenario: an invalid transition is refused
    Given a card in a state that cannot move to the requested state
    When cards.move is invoked
    Then the call is refused with a 409
    And the card keeps its state

  @verify=svc-10.3
  Scenario: a spec missing the delivery-item shape is refused
    Given a spec with no user story or no scenario carrying @verify
    When cards.spec_put is invoked
    Then the call is refused with a 422
    And the stored spec is unchanged

  @verify=svc-10.4
  Scenario: completion without evidence is refused
    Given a card whose completion requires a proof
    When the card is moved to its done state with no evidence linked
    Then the call is refused with a 409
    And the card is not marked done
```

## Verification

| @verify | Verify |
|---|---|
| `svc-10.1` | `cargo test -p conveyor-actions --test integration board` |
| `svc-10.2` | `cargo test -p conveyor-actions --test integration board` |
| `svc-10.3` | `cargo test -p conveyor-server --test card_spec_refusal` |
| `svc-10.4` | `cargo test -p conveyor-actions --test integration card_done_gate` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | card and board rows are owned here; the change does not touch the run or approval services' files |
| **Negotiable** | the card outcome is fixed; the spec validator's exact message settles at delivery |
| **Valuable** | realises C-04, the unit the whole delivery protocol is carried on |
| **Estimable** | `cards.*` and `boards.*` are in `actions.json`; matching tests already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-10.1` | one card row and one event | `cargo test -p conveyor-actions --test integration board` |
| `svc-10.2` | 409, state unchanged | `cargo test -p conveyor-actions --test integration board` |
| `svc-10.3` | 422, stored spec unchanged | `cargo test -p conveyor-server --test card_spec_refusal` |
| `svc-10.4` | 409, card not done | `cargo test -p conveyor-actions --test integration card_done_gate` |

Invariant proved: **INV-SVC-2** and **INV-SVC-6** (no completion without evidence).
