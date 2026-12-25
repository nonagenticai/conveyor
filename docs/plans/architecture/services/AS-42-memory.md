---
document: architecture/services/AS-42-memory
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T8, T16
---

# AS-42 — Memory

Layer: application · Capability: **C-16** Knowledge and memory · Business service: **BS-16** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.4, §6.

## Action family

| Action | Effect |
|---|---|
| `memory.remember` | write a new memory row on a card, with structured metadata and optional client key |
| `memory.recall` | return the card's hot rows first, then digest cold hits |
| `memory.records_list`, `memory.record_get` | the record read model and its history with successor and exclusion reason |
| `memory.record_supersede`, `memory.record_exclude`, `memory.record_expire` | append a successor, exclude with a reason, or set the validity window |
| `memory.digest_rebuild` | rebuild the derived digest (dry run by default, explicit confirm to write) |

## User story

As a **work-package owner**, I want **memory rows on a card that keep their history through
supersede, exclusion and expiry and consolidate into a derived digest**, so that **an agent's
recalled context is bounded, evidenced and never silently rewritten**.

## Gherkin acceptance

```gherkin
Feature: Memory
  # source: capability-model.md §5.4 (AS-42); action family memory.*

  @verify=svc-42.1
  Scenario: a superseded memory keeps history and recall honours the exclusion
    Given a work-package card in a tenant scope
    When memory.remember is invoked for the card and memory.record_supersede replaces the claim
    Then the original stays in the history with its exclusion reason
    And memory.recall hides the original and returns only the successor

  @verify=svc-42.2
  Scenario: an expired memory is hidden from recall while history keeps it
    Given a memory record on a card
    When memory.record_expire is invoked with a blank reason
    Then the call is refused with a 422
    And a valid expiry sets status expired and memory.recall hides the row while the history keeps it

  @verify=svc-42.3
  Scenario: a digest rebuild is a dry run until confirmed and a repeat is a no-op
    Given a card with active memory rows
    When memory.digest_rebuild is invoked without confirm
    Then it reports changed true and written false with no digest row
    And with explicit confirm it writes one digest row and a repeated rebuild is a no-op

  @verify=svc-42.4
  Scenario: memory rows are tenant-scoped and a supersede is same-card only
    Given two tenant scopes each with a card holding a memory row
    When memory.remember is invoked on a card in the first tenant
    Then the second tenant sees none of the first tenant's rows
    And a supersede naming another card's row is refused
    And a digest covers each unconsolidated row once
```

## Verification

| @verify | Verify |
|---|---|
| `svc-42.1` | `cargo test -p conveyor-actions --test integration knowledge_read_models` |
| `svc-42.2` | `cargo test -p conveyor-actions --test integration knowledge_read_models` |
| `svc-42.3` | `cargo test -p conveyor-actions --test integration knowledge_read_models` |
| `svc-42.4` | `cargo test -p conveyor-store --test integration memory` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | memory rows are owned here on `card_id`; the digest is derived and strata owns its bytes and embeddings, so no other service's tables are edited |
| **Negotiable** | the outcome (a durable record that can be superseded, excluded, expired and digested) is fixed; recall scoring settles at delivery |
| **Valuable** | realises C-16 and BS-16; prompt selection and the knowledge workbench read the record through its bounded contract |
| **Estimable** | all eight `memory.*` actions are in `actions.json`; `knowledge_read_models` and the store `memory` test modules already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios, each with an existing command |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-42.1` | excluded original kept in history with reason; recall returns the successor only | `cargo test -p conveyor-actions --test integration knowledge_read_models` |
| `svc-42.2` | blank reason 422; expired record hidden from recall, history retained | `cargo test -p conveyor-actions --test integration knowledge_read_models` |
| `svc-42.3` | dry-run default, confirm required to write, one digest row, repeat no-op | `cargo test -p conveyor-actions --test integration knowledge_read_models` |
| `svc-42.4` | two-sided tenant isolation, same-card supersede check, row covered once by a digest | `cargo test -p conveyor-store --test integration memory` |

Invariant proved: **INV-SVC-1** (one record per fact; history and digest joined by pinned id),
**INV-SVC-2** (every mutation is a typed action) and **INV-SVC-3** (tenant scope on every read
and write). Source refs: `capability-model.md` §5.4 and §6; `service-catalogue.md` §3.2 row
AS-42; `docs/design/data/actions.json`.
