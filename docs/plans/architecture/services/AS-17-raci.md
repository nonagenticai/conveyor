---
document: architecture/services/AS-17-raci
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T20
---

# AS-17 — RACI

Layer: application · Capability: **C-06** Accountability assignment (RACI) · Business service:
**BS-06** Accountability (RACI) · Provider: `apps/server` (R-A01), `crates/actions` (R-A05).
Source: [`capability-model.md`](../capability-model.md) §5.1,
[`service-catalogue.md`](../service-catalogue.md) §3.2.

## Action family

| Action | Effect |
|---|---|
| `raci.assign` | assign an A, R, C or I letter to a seat on a subject |
| `raci.list` | list a subject's assignments |
| `raci.matrix` | report completeness over a scope and its descendants |
| `raci.revoke` | revoke an assignment by id and version |

The `raci.*` family is 4 actions in `docs/design/data/actions.json` (1413 actions, version 1).

## User story

As an **accountable seat holder**, I want **one RACI assignment per subject with one accountable
and at least one responsible seat, a same-holder check and a completeness matrix**, so that
**accountability is a row the solver and every gate reads rather than a role name**.

## Gherkin acceptance

```gherkin
Feature: RACI
  # source: capability-model.md §5.1 (AS-17); action family raci.*

  @verify=svc-17.1
  Scenario: the four RACI letters round-trip and the matrix reports completeness
    Given an authorised administrator in a tenant scope and a project subject
    When raci.assign is invoked for the A, R, C and I letters
    And raci.list and raci.matrix are invoked for that project
    Then four assignment rows are listed and the matrix row is complete with four cells
    And raci.revoke removes a row with its version and a replayed revoke is not found

  @verify=svc-17.2
  Scenario: a second accountable is refused
    Given a project subject with one accountable seat
    When raci.assign is invoked with letter A for a second seat
    Then the call is refused with 409 accountable_exists
    And no second accountable row is written

  @verify=svc-17.3
  Scenario: a responsible seat without an accountable is refused
    Given a project subject with no accountable seat
    When raci.assign is invoked with letter R
    Then the call is refused with 422 responsible_required
    And no assignment row is written

  @verify=svc-17.4
  Scenario: one holder cannot be both accountable and responsible
    Given a project subject whose accountable seat is held by a member
    When raci.assign is invoked with letter R on another seat held by the same member
    Then the call is refused with 422 dual_control_same_holder
    And no responsible assignment row is written
```

## Verification

| @verify | Verify |
|---|---|
| `svc-17.1` | `cargo test -p conveyor-actions --test integration raci::raci_letters_round_trip_and_matrix_reports_completeness` |
| `svc-17.2` | `cargo test -p conveyor-actions --test integration raci::a_second_accountable_is_refused` |
| `svc-17.3` | `cargo test -p conveyor-actions --test integration raci::a_responsible_without_an_accountable_is_refused` |
| `svc-17.4` | `cargo test -p conveyor-actions --test integration raci::one_holder_as_accountable_and_responsible_is_refused` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | `raci_assignment` rows are owned here; a position is referenced by pinned id and no other service's row is copied or edited |
| **Negotiable** | the outcome (one accountable, at least one responsible, a complete matrix) is fixed; matrix presentation settles at delivery |
| **Valuable** | realises C-06 and closes BS-06's RACI obligation; queues, collaboration and every gate resolve the accountable seat from it |
| **Estimable** | the `raci.*` family (4 actions) is in `actions.json`; `crates/actions/tests/raci.rs` and `crates/store/tests/raci_graph.rs` already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands in `crates/actions/tests/raci.rs` |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-17.1` | four rows listed; matrix row complete with four cells; revoke 204 and replay 404 | `cargo test -p conveyor-actions --test integration raci::raci_letters_round_trip_and_matrix_reports_completeness` |
| `svc-17.2` | 409 `accountable_exists`, no second accountable row | `cargo test -p conveyor-actions --test integration raci::a_second_accountable_is_refused` |
| `svc-17.3` | 422 `responsible_required`, no row written | `cargo test -p conveyor-actions --test integration raci::a_responsible_without_an_accountable_is_refused` |
| `svc-17.4` | 422 `dual_control_same_holder`; the sole-holder D77 exception is cited only for a one-human tenant on distinct seats | `cargo test -p conveyor-actions --test integration raci::one_holder_as_accountable_and_responsible_is_refused` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-3** (tenant scope) and
**INV-SVC-7** (the executor never approves its own work; the D77 sole-holder exception only).

## Source references

- [`capability-model.md`](../capability-model.md) §5.1 and §6 (INV-SVC-1–8).
- [`service-catalogue.md`](../service-catalogue.md) §3.2 and §5 (rules A1, A2, D2, D6).
- `docs/design/data/actions.json`: `raci.*` (4 actions).
- `crates/actions/tests/raci.rs`: round-trip, matrix, duplicate-accountable, responsible-required,
  same-holder and one-human D77 exception tests.
- `crates/store/tests/raci_graph.rs`: store refusals, revoked/version contract, descendant matrix,
  tenant isolation and FORCE RLS on `raci_assignment`.
