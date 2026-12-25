---
document: architecture/services/AS-08-project-lifecycle-and-pm
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T3, T6
---

# AS-08 — Project lifecycle and PM

Layer: application · Capability: **C-03** Project delivery · Business service: **BS-03** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `projects.create`, `_charter`, `_baseline`, `_activate`, `_pause`, `_close_request`, `_close`, `_reopen`, `_archive`, `_update`, `_get`, `_list` | the project lifecycle |
| `projects.execute` | task-level execution, consumed by AS-43 |
| `pm.charter`, `pm.plan`, `pm.status`, `pm.route_gate`, `pm.close`, `pm.get` | the PM job's verbs |

## User story

As a **project manager**, I want **one project row and a PM job that advances it through charter,
plan, baseline, gates and closure**, so that **the lifecycle is a sequence of typed transitions
with one record, not a set of documents**.

## Gherkin acceptance

```gherkin
Feature: Project lifecycle and PM
  # source: capability-model.md §5 (AS-08); action family projects.*, pm.*

  @verify=svc-08.1
  Scenario: a project is chartered once
    Given an authorised project manager in a tenant scope
    When pm.charter is invoked with a valid request and sponsor seat
    Then exactly one project row is written
    And its charter artefact is linked by pinned id

  @verify=svc-08.2
  Scenario: the executor cannot approve its own gate
    Given a PM job that produced the plan for a gate
    When that same job attempts to approve the gate
    Then the call is refused with a 403 or 409
    And no approval row is written

  @verify=svc-08.3
  Scenario: a baseline change needs a change request
    Given an approved project baseline
    When a baseline change is attempted without a change request
    Then the call is refused with a 409
    And the baseline row is unchanged

  @verify=svc-08.4
  Scenario: closure with an open item is refused
    Given a project whose closure review records an open item
    When projects.close is invoked
    Then the call is refused with 409 closure_open_items_present
    And the project stays open
```

## Verification

| @verify | Verify |
|---|---|
| `svc-08.1` | `cargo test -p conveyor-actions --test integration project_types` |
| `svc-08.2` | `cargo test -p conveyor-actions --test integration pm_gate_proof` |
| `svc-08.3` | `cargo test -p conveyor-actions --test integration pm_gate_unit_proof` |
| `svc-08.4` | `cargo test -p conveyor-actions --test integration close_gate` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | project and PM rows are distinct from the WBS and card services; the change lands in the project/PM action modules |
| **Negotiable** | the lifecycle outcome is fixed; the gate routing details settle at delivery |
| **Valuable** | realises C-03; every delivery project (T6) and the unit protocol depend on it |
| **Estimable** | `projects.*` and `pm.*` are in `actions.json`; four matching tests exist |
| **Small** | one action family pair, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-08.1` | one project row and a linked charter artefact | `cargo test -p conveyor-actions --test integration project_types` |
| `svc-08.2` | 403/409, no approval row | `cargo test -p conveyor-actions --test integration pm_gate_proof` |
| `svc-08.3` | 409, baseline unchanged | `cargo test -p conveyor-actions --test integration pm_gate_unit_proof` |
| `svc-08.4` | 409 closure_open_items_present | `cargo test -p conveyor-actions --test integration close_gate` |

Invariant proved: **INV-SVC-7** (the executor never approves its own work) and **INV-SVC-2**.
