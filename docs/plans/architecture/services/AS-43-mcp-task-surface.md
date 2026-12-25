---
document: architecture/services/AS-43-mcp-task-surface
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: A1
---

# AS-43 — MCP task surface

Layer: application · Capability: **C-17** Agent integration · Business service: **BS-17** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

## Action family

| Action | Effect |
|---|---|
| `projects.execute` | one task-level execution request from an MCP consumer, carried by the same run path |

## User story

As the **agent integration owner (A1)**, I want **an MCP client to submit a task-level
`projects.execute` and receive progress and approvals as task input requests**, so that **the agent
platform consumes the conveyor without becoming a fourth surface or sharing its runtime**.

## Gherkin acceptance

```gherkin
Feature: MCP task surface
  # source: capability-model.md §5 (AS-43); action family projects.execute

  @verify=svc-43.1
  Scenario: a task request runs on the shared run path
    Given an MCP caller holding the task scope in a tenant
    When projects.execute is invoked with a valid task request
    Then one task/run is created on the same run path as a card-run
    And its progress is reported as task updates

  @verify=svc-43.2
  Scenario: a gate surfaces as a task input request
    Given a task request whose next step needs a human approval
    When the run reaches that gate
    Then the gate is returned as a task input request
    And the decision is recorded as one approval row

  @verify=svc-43.3
  Scenario: a caller without the task scope is refused
    Given an MCP caller with no task scope
    When projects.execute is invoked
    Then the call is refused
    And no run is created

  @verify=svc-43.4
  Scenario: an unauthenticated caller fails closed
    Given a request with no valid session or expired token
    When projects.execute is invoked
    Then the call fails before any task is created
    And the error names the identity failure
```

## Verification

| @verify | Verify |
|---|---|
| `svc-43.1` | `cargo test -p conveyor-actions --test integration mcp_tasks_contract` |
| `svc-43.2` | `cargo test -p conveyor-actions --test integration agent_run_resolved` |
| `svc-43.3` | `cargo test -p conveyor-actions --test integration mcp_meta` |
| `svc-43.4` | `cargo test -p conveyor-actions --test integration parity_http_mcp` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the MCP adapter calls the existing run path; the change does not fork the run or the approval service |
| **Negotiable** | the task contract is fixed; the task-update encoding settles at delivery |
| **Valuable** | realises C-17; the agent platform has a task contract but no action-level BDD |
| **Estimable** | `projects.execute` is in `actions.json`; `mcp_tasks_contract.rs` and `parity_http_mcp.rs` exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios, each with an existing command |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-43.1` | one run on the shared path, updates streamed | `cargo test -p conveyor-actions --test integration mcp_tasks_contract` |
| `svc-43.2` | task input request and one approval row | `cargo test -p conveyor-actions --test integration agent_run_resolved` |
| `svc-43.3` | refusal, no run | `cargo test -p conveyor-actions --test integration mcp_meta` |
| `svc-43.4` | identity refusal, no task | `cargo test -p conveyor-actions --test integration parity_http_mcp` |

Invariant proved: **INV-SVC-5** (no second run engine) and **INV-SVC-7** (an approval, never an
MCP-side decision). No fourth surface: the contract is the same registry action.
