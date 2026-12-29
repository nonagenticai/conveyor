---
document: architecture/services/AS-05-capability-register
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T1, T16
---

# AS-05 — Capability register

Layer: application · Capability: **C-01** Portfolio and programme management · Business service:
**BS-01** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `capabilities.list`, `capabilities.get`, `capabilities.create`, `capabilities.update`, `capabilities.retire` | the database-backed capability register rows |
| `capabilities.design`, `capabilities.publish`, `capabilities.bind_knowledge` | the capability definition, its human-gated publication and its knowledge pack binding |
| `capability_domains.list`, `capability_domains.update` | the tenant's capability domains, seeded with seven defaults |
| `capabilities.portfolio` | delivery aggregation by C-ID over existing rows and trace links |

## User story

As a **capability owner**, I want **one tenant-scoped capability register with seven default
domains, a governed publish path and a delivery portfolio roll-up**, so that **capabilities are
live database rows with links and measured delivery rather than a static seed file**.

## Gherkin acceptance

```gherkin
Feature: Capability register
  # source: capability-model.md §5 (AS-05); action family capabilities.*, capability_domains.*

  @verify=svc-05.1
  Scenario: a capability is created and published through the human gate
    Given an authorised capability owner in a tenant scope
    When capabilities.create is invoked for an active catalogue capability
    And capabilities.publish is invoked with its approval
    Then exactly one capability row is written
    And the row carries its catalogue metadata

  @verify=svc-05.2
  Scenario: a tenant edit through update survives and is not overwritten
    Given a published capability owned by the tenant
    When capabilities.update is invoked to change its label
    Then the stored capability keeps the tenant edit
    And no seed path overwrites the row

  @verify=svc-05.3
  Scenario: the seven default capability domains are seeded and listed
    Given a tenant with no capability domains
    When capability_domains.list is invoked
    Then the seven default domains are returned
    And the capability rows keep their count

  @verify=svc-05.4
  Scenario: capabilities.portfolio aggregates delivery by C-ID and reports unlinked rows
    Given a tenant with delivery rows linked to capability codes
    When capabilities.portfolio is invoked
    Then the response aggregates delivery by C-ID
    And unlinked rows are reported as unlinked
```

## Verification

| @verify | Verify |
|---|---|
| `svc-05.1` | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.8` |
| `svc-05.2` | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.9` |
| `svc-05.3` | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.1` |
| `svc-05.4` | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.12` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | capability and capability_domain rows are owned here; the portfolio read aggregates other services' rows by pinned id without changing them |
| **Negotiable** | the outcome (tenant-owned capability rows with governed publish and domains) is fixed; helper shapes settle at delivery |
| **Valuable** | realises C-01 and supplies the C-ID vocabulary that AS-04, AS-06 and the portfolio reads link to |
| **Estimable** | the `capabilities.*` and `capability_domains.*` families are in `actions.json`; the catalogue harness and Rust tests exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-05.1` | 24 active catalogue rows C-01..C-24 created and published through the gate; C-11 active | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.8` |
| `svc-05.2` | tenant edit survives; no seed path overwrites the row | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.9` |
| `svc-05.3` | seven default domains seeded and listed; count unchanged | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.1` |
| `svc-05.4` | aggregation by C-ID; unlinked rows reported | `bash scripts/ci/tests/arch_capability_catalogue.sh CU1.12` |

Invariant proved: **INV-SVC-1** (aggregation by pinned C-ID), **INV-SVC-2** (publish through a
typed action) and **INV-SVC-3** (tenant scope).
