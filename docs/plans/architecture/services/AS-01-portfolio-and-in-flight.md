---
document: architecture/services/AS-01-portfolio-and-in-flight
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T1, T10
---

# AS-01 — Portfolio and in-flight read

Layer: application · Capability: **C-01** Portfolio and programme management · Business service:
**BS-01** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `portfolios.create` | create one portfolio row |
| `portfolios.get`, `portfolios.list` | read a portfolio or the tenant's portfolios |
| `portfolios.update` | update with an `If-Match` precondition |
| `portfolio.in_flight` | the scoped in-flight set: one portfolio's programmes and solo projects |

## User story

As a **programme manager**, I want **one portfolio record and one in-flight read over programmes
and solo projects**, so that **the portfolio view is computed from the registered rows rather than
maintained as a second copy**.

## Gherkin acceptance

```gherkin
Feature: Portfolio and in-flight read
  # source: capability-model.md §5 (AS-01); action family portfolios.*, portfolio.in_flight

  @verify=svc-01.1
  Scenario: a portfolio is created once
    Given an authorised programme manager in a tenant scope
    When portfolios.create is invoked with a valid name and owner
    Then exactly one portfolio row is written
    And exactly one event is recorded for the creation

  @verify=svc-01.2
  Scenario: a duplicate portfolio is refused
    Given a portfolio already exists in the tenant scope
    When portfolios.create is invoked with the same key
    Then the call is refused with a 409
    And no second row is written

  @verify=svc-01.3
  Scenario: an update without its precondition is refused
    Given an existing portfolio with version 3
    When portfolios.update is invoked without a matching If-Match
    Then the call is refused with a 409
    And the stored row keeps version 3

  @verify=svc-01.4
  Scenario: the in-flight set is one scoped read
    Given one portfolio with two programmes and one solo project
    When portfolio.in_flight is invoked for that portfolio
    Then the response names both programmes and the solo project
    And no row is copied; each item carries its pinned id

  @verify=svc-01.5
  Scenario: a cross-tenant read is refused
    Given a caller scoped to tenant B
    When the caller reads a portfolio that belongs to tenant A
    Then the call is refused and returns no row
```

## Verification

| @verify | Verify |
|---|---|
| `svc-01.1` | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.2` | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.3` | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.4` | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.5` | `cargo test -p conveyor-store --test integration portfolio` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | touches `crates/actions` portfolio surface, `crates/store` portfolio rows and the web Portfolio destination; no other service's files |
| **Negotiable** | the outcome (one portfolio row, one computed in-flight set) is fixed; the response shape is settled at delivery |
| **Valuable** | realises C-01 and gives T1/T10 the in-flight set the programme view reads |
| **Estimable** | 4 actions; the `portfolios.*` and `portfolio.in_flight` rows are in `actions.json`; `crates/actions/tests/portfolio.rs` is the baseline |
| **Small** | one action family, one issue, one PR |
| **Testable** | five scenarios, each with a `@verify` and an existing command |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-01.1` | one portfolio row and one event | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.2` | 409 and row count unchanged | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.3` | 409 and version unchanged | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.4` | response names two programmes and one solo project | `cargo test -p conveyor-actions --test integration portfolio` |
| `svc-01.5` | cross-tenant refusal, no row | `cargo test -p conveyor-store --test integration portfolio` |

Invariant proved: **INV-SVC-3** (tenant scope) and **INV-SVC-1** (no copied fact).
