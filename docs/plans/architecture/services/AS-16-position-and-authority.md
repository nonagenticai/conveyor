---
document: architecture/services/AS-16-position-and-authority
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T20
---

# AS-16 — Position and authority

Layer: application · Capability: **C-06** Accountability assignment (RACI) · Business service:
**BS-06** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `positions.create`, `_update`, `_close`, `_get`, `_list` | the seat |
| `positions.chart`, `positions.chain` | the graph at one scope and the chain of command |
| `positions.escalate_for`, `positions.delegate`, `positions.revoke_delegation` | the resolver and delegation |
| `authority.grant`, `_revoke`, `_list`, `_resolve` | `position_authority` reads and writes |

## User story

As an **accountable seat holder**, I want **one position graph and an authority resolver that
answers who may decide**, so that **a gate can resolve its approver from the organisation instead
of from a role name**.

## Gherkin acceptance

```gherkin
Feature: Position and authority
  # source: capability-model.md §5 (AS-16); action family positions.*, authority.*

  @verify=svc-16.1
  Scenario: a position is created and charted once
    Given an authorised administrator in a tenant scope
    When positions.create is invoked with a title and a parent
    Then exactly one position row is written
    And positions.chart returns it in the graph at that scope

  @verify=svc-16.2
  Scenario: an escalation with no holder in the chain is refused
    Given a decision class held by no ancestor of the seat
    When positions.escalate_for is invoked
    Then the call is refused with 409 no_authority_in_chain
    And no delegation or approval row is written

  @verify=svc-16.3
  Scenario: a lapsed delegation stops resolving on its date
    Given a delegation that expires today
    When authority.resolve is invoked after its expiry
    Then the delegate no longer resolves for that decision class
    And the expiry is not silently extended

  @verify=svc-16.4
  Scenario: authority resolves to the lowest ancestor holding it
    Given two ancestors that both hold a decision class
    When positions.escalate_for is invoked for a descendant
    Then the lower holder is returned
    And no copy of the authority is written
```

## Verification

| @verify | Verify |
|---|---|
| `svc-16.1` | `cargo test -p conveyor-actions --test integration positions` |
| `svc-16.2` | `cargo test -p conveyor-actions --test integration positions` |
| `svc-16.3` | `cargo test -p conveyor-actions --test integration job_authority` |
| `svc-16.4` | `cargo test -p conveyor-actions --test integration positions` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | position and authority rows are its own; RACI (AS-17) consumes the graph without changing it |
| **Negotiable** | the resolver outcome is fixed; the chart projection shape settles at delivery |
| **Valuable** | realises C-06; every gate's approver and AS-08/AS-14 depend on it |
| **Estimable** | the `positions.*` and `authority.*` families are in `actions.json`; `positions.rs` and `job_authority.rs` exist |
| **Small** | one capability slice, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-16.1` | one position row and one chart node | `cargo test -p conveyor-actions --test integration positions` |
| `svc-16.2` | 409 no_authority_in_chain | `cargo test -p conveyor-actions --test integration positions` |
| `svc-16.3` | lapsed delegation no longer resolves | `cargo test -p conveyor-actions --test integration job_authority` |
| `svc-16.4` | lowest holder returned, no copy | `cargo test -p conveyor-actions --test integration positions` |

Invariant proved: **INV-SVC-1** and the §4.7 resolver rule (one holder, pinned).
