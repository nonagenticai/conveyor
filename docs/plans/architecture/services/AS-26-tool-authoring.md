---
document: architecture/services/AS-26-tool-authoring
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T15
---

# AS-26 — Tool authoring

Layer: application · Capability: **C-08** Tool governance · Business service: **BS-08** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

## Action family

| Action | Effect |
|---|---|
| `tool_authoring.draft` | create or refresh a tool draft for an operation set |
| `tool_authoring.validate` | validate the draft and report its operations and effect ceiling |
| `tool_authoring.test` | record a replay result per operation, bound to the draft content hash |
| `tool_authoring.review` | record the human review decision and its named approver |
| `tool_authoring.promote` | request promotion of a published tenant toolkit beyond the tenant |

## User story

As a **toolkit owner**, I want **a tool draft to be validated, replayed, reviewed and promoted
only through its gates**, so that **a published tool proves its contract before any run calls it
and the authoring job cannot widen its own authority**.

## Gherkin acceptance

```gherkin
Feature: Tool authoring
  # source: capability-model.md §5.2 (AS-26); action family tool_authoring.*

  @verify=svc-26.1
  Scenario: a tool draft from a spec is validated and replayed before publication
    Given an OpenAPI spec imported as a tool draft in a tenant scope
    When tool_authoring.validate is invoked and a passing tool_authoring.test replay is recorded for every operation
    Then the draft validates with its effect ceiling
    And publication writes one immutable toolkit version only after a human approval
    And a bound run calls the published tool once with one tool_call row and one event

  @verify=svc-26.2
  Scenario: publication refuses a draft with no passing recorded replay
    Given a validated tool draft with no recorded tool_authoring.test replay
    When publication of the draft is requested
    Then the call is refused with 422 contract_test_required
    And no toolkit version is written and no approval gate is opened

  @verify=svc-26.3
  Scenario: a write-bound publishing job cannot publish a destructive tool
    Given a destructive tool draft reviewed by a named approver and replayed
    When publication is requested under a binding whose effect ceiling is write
    Then the call is refused with 403 effect_ceiling
    And no toolkit version is written, and omitting the binding is refused with 422 binding_required

  @verify=svc-26.4
  Scenario: promotion of a tenant toolkit needs platform review
    Given a published tenant toolkit
    When tool_authoring.promote is invoked by the tenant admin alone
    Then the call is refused with 403 platform_review_required
    And no promotion is recorded
```

## Verification

| @verify | Verify |
|---|---|
| `svc-26.1` | `cargo test -p conveyor-actions --test integration tool_authoring` |
| `svc-26.2` | `cargo test -p conveyor-actions --test integration tool_authoring` |
| `svc-26.3` | `cargo test -p conveyor-actions --test integration tool_authoring` |
| `svc-26.4` | `cargo test -p conveyor-actions --test integration tool_authoring` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | tool draft and review rows are owned here; publication reads the `tools.publish` gate of AS-25 without changing the broker |
| **Negotiable** | the outcome (a validated, replayed, reviewed draft) is fixed; the draft document shape settles at delivery |
| **Valuable** | realises C-08; AS-25's broker only publishes tools that passed this authoring path |
| **Estimable** | the `tool_authoring.*` family is in `actions.json`; `crates/actions/tests/tool_authoring.rs` exists and names every scenario |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands in `crates/actions/tests/tool_authoring.rs` |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-26.1` | valid draft, one passing replay per operation, one toolkit version after approval, one `tool_call` row | `cargo test -p conveyor-actions --test integration tool_authoring` |
| `svc-26.2` | 422 `contract_test_required`, no version, no approval gate | `cargo test -p conveyor-actions --test integration tool_authoring` |
| `svc-26.3` | 403 `effect_ceiling`, no version; missing binding 422 `binding_required` | `cargo test -p conveyor-actions --test integration tool_authoring` |
| `svc-26.4` | 403 `platform_review_required`, no promotion | `cargo test -p conveyor-actions --test integration tool_authoring` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-6** (no completion without
evidence — a passing recorded replay before publication) and **INV-SVC-7** (the publishing job
cannot approve or widen its own work).
