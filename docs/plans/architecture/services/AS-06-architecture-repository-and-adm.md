---
document: architecture/services/AS-06-architecture-repository-and-adm
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9
---

# AS-06 — Architecture repository and ADM

Layer: application · Capability: **C-02** Architecture management (ADM) · Business service:
**BS-02** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `architecture.artifacts_create`, `_update`, `_approve`, `_supersede`, `_link`, `_get`, `_list`, `_entries`, `_links`, `_retire`, `_delete` | the typed artefact repository |
| `architecture.contracts_request`, `_get`, `_list`, `_approve`, `_supersede` | the live architecture contract |
| `architecture.phases_advance` | advance the tailored ADM phase |
| `architecture.reviews_record`, `architecture.reviews_waive` | Phase-G compliance and waiver |
| `architecture.repository_search`, `architecture.profile_get`, `architecture.profile_tailor` | reuse search and the tailored profile |

## User story

As a **programme architect**, I want **typed artefacts and one live contract per subject in one
repository**, so that **a delivery project is governed by an approved contract rather than by an
unrecorded local design**.

## Gherkin acceptance

```gherkin
Feature: Architecture repository and ADM
  # source: capability-model.md §5 (AS-06); action family architecture.*

  @verify=svc-06.1
  Scenario: an artefact is created with its type and approved
    Given an authorised programme architect in a tenant scope
    When architecture.artifacts_create is invoked with a profile-legal type and metadata
    And architecture.artifacts_approve is invoked for it
    Then exactly one artefact row is written
    And its status records the approval

  @verify=svc-06.2
  Scenario: a phase advance missing a mandatory artefact is refused
    Given the tailored ADM profile names a mandatory artefact for the phase
    When architecture.phases_advance is invoked without that artefact
    Then the call is refused with a 409
    And the phase row is not advanced

  @verify=svc-06.3
  Scenario: a contract with incomplete metadata is refused
    Given a contract request missing its purpose, scope or review date
    When architecture.contracts_request is invoked
    Then the call is refused with a 422
    And no contract row is written

  @verify=svc-06.4
  Scenario: a superseded artefact keeps its identity
    Given an approved artefact at version 1
    When a successor artefact supersedes it
    Then the successor links to the predecessor by pinned id
    And the predecessor row and version are unchanged
```

## Verification

| @verify | Verify |
|---|---|
| `svc-06.1` | `cargo test -p conveyor-actions --test integration architecture_artifacts` |
| `svc-06.2` | `cargo test -p conveyor-actions --test integration togaf_phase_g` |
| `svc-06.3` | `cargo test -p conveyor-actions --test integration architecture_contracts` |
| `svc-06.4` | `cargo test -p conveyor-actions --test integration architecture_supersede_entries` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | artefacts and contracts live in their own rows; the change touches `crates/actions` architecture tests and no delivery-project files |
| **Negotiable** | the outcome (a typed artefact, one live contract) is fixed; the artefact fields settle at delivery |
| **Valuable** | realises C-02 and is the gate AS-08 needs before a delivery project passes design |
| **Estimable** | the `architecture.*` family is in `actions.json`; four matching test files exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-06.1` | one artefact row with approved status | `cargo test -p conveyor-actions --test integration architecture_artifacts` |
| `svc-06.2` | 409, phase unchanged | `cargo test -p conveyor-actions --test integration togaf_phase_g` |
| `svc-06.3` | 422, no contract row | `cargo test -p conveyor-actions --test integration architecture_contracts` |
| `svc-06.4` | successor pins predecessor; predecessor unchanged | `cargo test -p conveyor-actions --test integration architecture_supersede_entries` |

Invariant proved: **INV-SVC-1** (pinned reference, not copy) and **INV-SVC-2** (registry-only
transition).
