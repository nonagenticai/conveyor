---
document: architecture/services/AS-41-knowledge-query
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T8, T16
---

# AS-41 — Knowledge query

Layer: application · Capability: **C-16** Knowledge and memory · Business service: **BS-16** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

## Action family

| Action | Effect |
|---|---|
| `knowledge.query` | query domain knowledge through a capability's pinned pack binding |
| `retrieval.query` | query a retrieval leaf directly, for an authorised caller |

## User story

As a **knowledge owner**, I want **a query that resolves a capability's pinned knowledge pack and
returns hits carrying their pack and layer**, so that **a caller gets the domain bytes it is bound
to, with strata owning the embeddings and the conveyor owning the binding**.

## Gherkin acceptance

```gherkin
Feature: Knowledge query
  # source: capability-model.md §5 (AS-41); action family knowledge.query, retrieval.query

  @verify=svc-41.1
  Scenario: a bound capability returns a hit carrying its pack and layer
    Given a capability bound to a published knowledge pack
    When knowledge.query is invoked for that capability
    Then the hit carries the pack and layer metadata
    And the upstream hit is returned unchanged

  @verify=svc-41.2
  Scenario: an unbound capability is refused
    Given a capability with no published pack binding
    When knowledge.query is invoked
    Then the call is refused
    And no query reaches the knowledge service

  @verify=svc-41.3
  Scenario: an unavailable knowledge service fails closed
    Given strata is unreachable or its credential alias is missing
    When knowledge.query is invoked
    Then the call fails before returning a hit
    And the error names the missing endpoint or credential

  @verify=svc-41.4
  Scenario: another tenant's pack is not reachable
    Given a pack owned by a different tenant
    When a caller in this tenant queries it
    Then the call is refused
    And no bytes from that pack are returned
```

## Verification

| @verify | Verify |
|---|---|
| `svc-41.1` | `cargo test -p conveyor-actions --test integration knowledge_binding` |
| `svc-41.2` | `cargo test -p conveyor-actions --test integration knowledge_binding` |
| `svc-41.3` | `cargo test -p conveyor-actions --test integration strata_live_action` |
| `svc-41.4` | `cargo test -p conveyor-store --test integration capability` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the binding rows are the conveyor's; strata owns the bytes, so the change is in the query action and its tests |
| **Negotiable** | the hit contract (pack + layer) is fixed; the retrieval parameters settle at delivery |
| **Valuable** | realises C-16; T8/T16 have pinned-leaf reads but no service-level BDD |
| **Estimable** | `knowledge.query` and `retrieval.query` are in `actions.json`; `knowledge_binding.rs` exists |
| **Small** | one capability slice, one issue, one PR |
| **Testable** | four scenarios, each with an existing command |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-41.1` | hit carries pack and layer | `cargo test -p conveyor-actions --test integration knowledge_binding` |
| `svc-41.2` | `409 knowledge_not_ready`, no upstream query | `cargo test -p conveyor-actions --test integration knowledge_binding` |
| `svc-41.3` | config refusal naming the endpoint | `cargo test -p conveyor-actions --test integration strata_live_action` |
| `svc-41.4` | cross-tenant refusal, no bytes | `cargo test -p conveyor-store --test integration capability` |

Invariant proved: **INV-SVC-3** (tenant scope) and **INV-SVC-1** (strata owns the bytes; the
conveyor joins by pack reference). The live half stays the ignored `strata_live` target.
