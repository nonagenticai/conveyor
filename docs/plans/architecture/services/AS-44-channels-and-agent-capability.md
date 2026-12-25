---
document: architecture/services/AS-44-channels-and-agent-capability
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: A1, T19
---

# AS-44 — Channels and agent capability

Layer: application · Capability: **C-17** Agent integration · Business service: **BS-17** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.4, §6.

## Action family

| Action | Effect |
|---|---|
| `channels.kinds` | the channel-kind catalogue with config schemas and identity mode |
| `channels.bind`, `channels.unbind`, `channels.get`, `channels.list` | channel bindings whose config names sealed secrets |
| `channels.test` | queue a test delivery through a binding |
| `channels.policy_get`, `channels.policy_set`, `channels.policy_reset` | the per-kind action grant matrix and its human-sign-off floor |
| `capability_agents.create`, `capability_agents.get`, `capability_agents.list`, `capability_agents.update`, `capability_agents.usage` | capability agents, their bounded spec and their usage report |

## User story

As the **agent integration owner (A1)**, I want **channels whose inbound commands act as the
mapped human principal under a per-kind grant matrix, and capability agents bound to a capability
spec with an If-Match update**, so that **an external conversation or agent can invoke governed
actions without bypassing identity, tenant scope or the human sign-off floor**.

## Gherkin acceptance

```gherkin
Feature: Channels and agent capability
  # source: capability-model.md §5.4 (AS-44); action families channels.*, capability_agents.*

  @verify=svc-44.1
  Scenario: a channel binding refuses a missing secret and a test queues one delivery
    Given a tenant admin in a tenant scope
    When channels.kinds is invoked and channels.bind names a secret the tenant does not hold
    Then the kinds catalogue lists telegram, webhook, web and mcp with config schemas
    And the bind is refused with a 422 before a binding exists
    And a bound connector projects its url and identity and channels.test queues one delivery

  @verify=svc-44.2
  Scenario: an inbound reply is the mapped principal's decision, not the connector's
    Given a channel binding with a sender map and a pending approval
    When the connector callback receives an approve command from the mapped sender
    Then one approval decision row is written for the mapped tenant principal with the transport and sender recorded
    And an unmapped or revoked sender writes no decision
    And a replay of the same update decides once

  @verify=svc-44.3
  Scenario: the channel policy matrix never grants eval sign-off and refuses a direct write
    Given the tenant channel policy matrix
    When channels.policy_set is invoked to allow eval_signoffs.decide
    Then the matrix reports it not grantable with denial human sign-off
    And the write is refused with a 422
    And a member is refused with a 403 reading the matrix

  @verify=svc-44.4
  Scenario: a capability agent is created only within its spec and updated behind If-Match
    Given a capability in a tenant scope
    When capability_agents.create is invoked with an over-ceiling field
    Then the create is refused with a 422 naming the field
    And capability_agents.update is a patch behind If-Match, refusing a stale precondition with a 412
```

## Verification

| @verify | Verify |
|---|---|
| `svc-44.1` | `cargo test -p conveyor-api --test integration channel_policy` |
| `svc-44.2` | `cargo test -p conveyor-api --test integration channel_inbound` |
| `svc-44.3` | `cargo test -p conveyor-api --test integration channel_policy` |
| `svc-44.4` | `cargo test -p conveyor-actions --test integration capability` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | channel bindings, the policy matrix and capability agent rows are owned here; an inbound reply reuses `approvals.decide` and the action registry without editing them |
| **Negotiable** | the outcome (typed channels and capability-scoped agents) is fixed; per-kind config fields settle at delivery |
| **Valuable** | realises C-17 and BS-17; the channel path carries approvals through the mapped human identity and keeps the eval human-sign-off floor |
| **Estimable** | all `channels.*` (9) and `capability_agents.*` (5) actions are in `actions.json`; `channel_policy`, `channel_inbound`, `capability` and `capability_agents_usage` test modules already exist |
| **Small** | two action families in one capability slice, one issue, one PR |
| **Testable** | four scenarios, each with an existing command |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-44.1` | kinds catalogue with schemas; missing-secret bind 422; bound connector projects url/identity and test queues one delivery | `cargo test -p conveyor-api --test integration channel_policy` |
| `svc-44.2` | one decision row attributed to the mapped principal with transport/sender; unmapped or revoked sender writes none; replay idempotent | `cargo test -p conveyor-api --test integration channel_inbound` |
| `svc-44.3` | `eval_signoffs.decide` not grantable (human sign-off); `channels.policy_set` 422; member 403 | `cargo test -p conveyor-api --test integration channel_policy` |
| `svc-44.4` | 422 naming the over-ceiling field; patch update behind If-Match, stale 412 | `cargo test -p conveyor-actions --test integration capability` |

Invariant proved: **INV-SVC-2** (typed actions only; the inbound reply runs `approvals.decide`),
**INV-SVC-3** (tenant scope) and **INV-SVC-7** (the executor never approves its own work;
`eval_signoffs.decide` stays a human floor). Source refs: `capability-model.md` §5.4 and §6;
`service-catalogue.md` §3.2 row AS-44; `docs/design/data/actions.json`.
