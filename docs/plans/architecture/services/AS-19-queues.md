---
document: architecture/services/AS-19-queues
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T20
---

# AS-19 — Queues

Layer: application · Capability: **C-06** Accountability assignment (RACI) · Business service:
**BS-06** Accountability (RACI) · Provider: `apps/server` (R-A01), `crates/actions` (R-A05).
Source: [`capability-model.md`](../capability-model.md) §5.1,
[`service-catalogue.md`](../service-catalogue.md) §3.2.

## Action family

| Action | Effect |
|---|---|
| `queues.position` | the seat's assigned cards in board order, with lease and run flags |
| `queues.working_set` | the position queue narrowed to leased-or-live-run cards |
| `queues.team` | the same predicate over command-chain descendants plus the R/A overlay |

The `queues.*` family is 3 actions in `docs/design/data/actions.json` (1413 actions, version 1).

## User story

As a **seat holder**, I want **three computed queues — position, working set and team — that are
reads of one predicate over live cards with lease and RACI overlay**, so that **what I hold, what
is active and what my team owns come from card, run and position rows rather than a second
ordered store**.

## Gherkin acceptance

```gherkin
Feature: Queues
  # source: capability-model.md §5.1 (AS-19); action family queues.*

  @verify=svc-19.1
  Scenario: the position queue lists the seat's assigned live cards in board order
    Given a root seat holding assigned cards, one leased card, one card with a live run, an archived card and a done card
    When queues.position is invoked for the root seat
    Then the queue returns the assigned cards in board order with lease and run status
    And archived cards and done lanes are excluded

  @verify=svc-19.2
  Scenario: the working set narrows the queue to leased or running cards
    Given the same root seat and assigned cards including a leased card and a live-run card
    When queues.working_set is invoked for the root seat
    Then only the leased and live-run cards are returned
    And the queue leads with the leased card

  @verify=svc-19.3
  Scenario: the team queue reaches command-chain descendants and the R/A overlay
    Given a root seat whose command-chain descendants hold and are accountable for project cards
    When queues.team is invoked for the team root
    Then descendant cards and the R/A overlay appear depth first
    And vacant-seat rows appear only when include_vacant is requested

  @verify=svc-19.4
  Scenario: a queue for an unknown seat or team root is not found
    Given a position id and a team-root id that do not exist
    When queues.position, queues.working_set or queues.team is invoked with them
    Then each call is refused with 404
    And no queue row is returned
```

## Verification

| @verify | Verify |
|---|---|
| `svc-19.1` | `cargo test -p conveyor-actions --test integration queues::the_three_queues_follow_one_predicate` |
| `svc-19.2` | `cargo test -p conveyor-store --test integration collaboration_graph::the_queues_are_three_reads_of_one_predicate` |
| `svc-19.3` | `cargo test -p conveyor-actions --test integration queues::the_three_queues_follow_one_predicate` |
| `svc-19.4` | `cargo test -p conveyor-actions --test integration queues::a_queue_for_an_unknown_seat_is_not_found` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the three queues are read-only views over card, run, position and RACI rows; no queue table is owned and no writer's row is changed |
| **Negotiable** | the outcome (one predicate across three scopes, live cards only) is fixed; row payload fields settle at delivery |
| **Valuable** | realises C-06 and gives a seat the computed view of its work, the active working set and its team's reach without duplicating card state |
| **Estimable** | the `queues.*` family (3 actions) is in `actions.json`; `crates/actions/tests/queues.rs` and `crates/store/tests/collaboration_graph.rs` already prove the reads |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands in the action and store test suites |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-19.1` | assigned cards in board order with `leased`/`run_status`, archived and done excluded, each row resolving to a real card | `cargo test -p conveyor-actions --test integration queues::the_three_queues_follow_one_predicate` |
| `svc-19.2` | working set contains only leased-or-live-run cards, lease leading | `cargo test -p conveyor-store --test integration collaboration_graph::the_queues_are_three_reads_of_one_predicate` |
| `svc-19.3` | descendant cards plus R/A overlay depth first; vacant rows only with `include_vacant` | `cargo test -p conveyor-actions --test integration queues::the_three_queues_follow_one_predicate` |
| `svc-19.4` | 404 for an unknown position or team root on all three actions | `cargo test -p conveyor-actions --test integration queues::a_queue_for_an_unknown_seat_is_not_found` |

Invariant proved: **INV-SVC-1** (reads join by pinned id, no copied card), **INV-SVC-3** (tenant
scope) and **INV-SVC-5** (no second store). Refusal vocabulary: `404` for an unknown seat.

## Source references

- [`capability-model.md`](../capability-model.md) §5.1 and §6 (INV-SVC-1–8).
- [`service-catalogue.md`](../service-catalogue.md) §3.2 and §5 (rules A1, A2, D1, D2, D4).
- `docs/design/data/actions.json`: `queues.*` (3 actions).
- `crates/actions/tests/queues.rs`: the one-predicate queue test and the unknown-seat 404 test.
- `crates/store/tests/collaboration_graph.rs`: `the_queues_are_three_reads_of_one_predicate` store
  proof of position, working-set and team membership.
