---
document: architecture/services/AS-25-tool-estate-and-broker
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T13, T14, T15
---

# AS-25 — Tool estate and broker

Layer: application · Capability: **C-08** Tool governance · Business service: **BS-08** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `tools.list`, `_get`, `_probe`, `_call`, `_publish`, `_retire`, `_dispatch`, `_resume`, `_usage`, `_contract_check` | the tool estate and the broker call |
| `toolkits.list`, `_publish`, `_import_openapi`, `_register_mcp`, `_discover_mcp` | toolkit versions |
| `tool_bindings.create`, `_update`, `_retire`, `_list` | the job's pinned binding |
| `tool_calls.list` | the call ledger |
| `tools.progress` | the ordered progress frames of a run's long calls |
| `tools.caller_matrix`, `tools.absence_probe`, `tools.drop_register`, `tools.drop_sign` | retirement: who still calls a tool, the proof that nobody does, and the signed drop |

| Effect | Actions |
|---|---|
| `read` | `tool_bindings.list`, `tool_calls.list`, `toolkits.list`, `tools.call`, `tools.caller_matrix`, `tools.contract_check`, `tools.dispatch`, `tools.drop_register`, `tools.get`, `tools.list`, `tools.probe`, `tools.progress`, `tools.resume`, `tools.usage` |
| `write` | `tool_bindings.create`, `tool_bindings.retire`, `tool_bindings.update`, `toolkits.discover_mcp`, `toolkits.import_openapi`, `toolkits.publish`, `toolkits.register_mcp`, `tools.absence_probe`, `tools.drop_sign`, `tools.publish`, `tools.retire` |

`tools.call`, `tools.dispatch` and `tools.resume` forward to a bound tool. The registry lists the
forwarder as `read`; the bound tool's own effect is checked against the binding's ceiling per call.

## User story

As a **toolkit owner**, I want **one broker that resolves a pinned binding, checks effect and
budget, validates the schema and records the call**, so that **no run reaches a backend except
through the governed path**.

## Gherkin acceptance

```gherkin
Feature: Tool estate and broker
  # source: capability-model.md §5 (AS-25); action family tools.*, tool_bindings.*

  @verify=svc-25.1
  Scenario: a governed call resolves, validates and is ledgered
    Given a published toolkit with a pinned binding and a closed input schema
    When tools.call is invoked with valid input by an authorised run
    Then the backend alias is called once
    And exactly one tool_call row and one event are recorded

  @verify=svc-25.2
  Scenario: schema-invalid input is refused before the backend
    Given a call whose input violates the closed schema
    When tools.call is invoked
    Then the call is refused with a 422
    And no backend call and no tool_call row occur

  @verify=svc-25.3
  Scenario: a destructive call without approval is refused
    Given a tool whose effect class is destructive
    And no matching approval exists
    When tools.call is invoked
    Then the call is refused
    And no backend call is made

  @verify=svc-25.4
  Scenario: a missing credential alias fails closed
    Given a binding whose credential alias is not configured
    When tools.call is invoked
    Then the call fails before any backend call
    And the error names the missing alias
```

## Verification

| @verify | Verify |
|---|---|
| `svc-25.1` | `cargo test -p conveyor-actions --test integration tool_platform` |
| `svc-25.2` | `cargo test -p conveyor-actions --test integration tool_input_schema` |
| `svc-25.3` | `cargo test -p conveyor-actions --test integration tool_execution_destructive` |
| `svc-25.4` | `cargo test -p conveyor-actions --test integration tool_credentials` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the broker is in-process; the change touches the tool modules and their tests, not the run path |
| **Negotiable** | the broker sequence is fixed; the effect-class names settle at delivery |
| **Valuable** | realises C-08; AS-29 and AS-30 cannot reach a backend without it |
| **Estimable** | the `tools.*`, `toolkits.*`, `tool_bindings.*` families are in `actions.json`; four matching tests exist |
| **Small** | one capability slice, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-25.1` | one backend call, one `tool_call`, one event | `cargo test -p conveyor-actions --test integration tool_platform` |
| `svc-25.2` | 422, no backend call | `cargo test -p conveyor-actions --test integration tool_input_schema` |
| `svc-25.3` | refusal, no backend call | `cargo test -p conveyor-actions --test integration tool_execution_destructive` |
| `svc-25.4` | refusal naming the alias | `cargo test -p conveyor-actions --test integration tool_credentials` |

Invariant proved: **INV-SVC-2**, **INV-SVC-4** and the §11.3 broker sequence.
