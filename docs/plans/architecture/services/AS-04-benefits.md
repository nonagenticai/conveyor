---
document: architecture/services/AS-04-benefits
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T1, T10
---

# AS-04 — Benefits

Layer: application · Capability: **C-01** Portfolio and programme management · Business service:
**BS-01** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `benefits.create`, `benefits.get`, `benefits.list`, `benefits.update`, `benefits.delete`, `benefits.close`, `benefits.retire` | the benefit profile lifecycle |
| `benefits.link`, `benefits.unlink`, `benefits.link_list`, `benefits.dependency_add`, `benefits.dependency_list` | the benefits map links and dependency edges |
| `benefits.baseline`, `benefits.measure`, `benefits.measurement_list`, `benefits.transition`, `benefits.transition_upsert`, `benefits.transition_list` | baseline, measurement and transition readings |
| `benefits.accountable_seat`, `benefits.realization_plan`, `benefits.strategy`, `benefits.report` | accountability, realization plan, strategy map and report |
| `benefits.trace` | the linked-outcome trace read over the model graph and campaigns |

## User story

As a **benefits manager**, I want **a benefit profile with baselines, measurements, transitions
and a read-only trace over the model graph and campaigns**, so that **realization is a measured
claim backed by readings and evidence rather than a status flag**.

## Gherkin acceptance

```gherkin
Feature: Benefits
  # source: capability-model.md §5 (AS-04); action family benefits.*

  @verify=svc-04.1
  Scenario: a benefit profile is created with its capabilities and a baseline
    Given an authorised benefits manager in a tenant scope
    When benefits.create is invoked with a capability link and a baseline reading
    Then exactly one benefit_profile row is written
    And the created profile is not realized

  @verify=svc-04.2
  Scenario: a realized status needs readings and evidence
    Given a benefit profile with a baseline reading and a transition
    When benefits.update is invoked to set the status realized
    Then the call is refused with a 422
    And the profile keeps its state

  @verify=svc-04.3
  Scenario: a benefit profile with no linked outcome returns unlinked
    Given a benefit profile with no linked outcome element
    When benefits.trace is invoked for that profile
    Then the response reports the status unlinked with an empty paths array
    And no path is invented

  @verify=svc-04.4
  Scenario: a benefit dependency cycle is refused
    Given a programme with benefit B5 depending on B1
    When benefits.dependency_add is invoked to make B1 depend on B5
    Then the call is refused with a 422
    And no dependency edge is written
```

## Verification

| @verify | Verify |
|---|---|
| `svc-04.1` | `cargo test -p conveyor-actions --test integration benefit_lifecycle` |
| `svc-04.2` | `cargo test -p conveyor-actions --test integration benefit_evaluation` |
| `svc-04.3` | `bash scripts/ci/tests/arch_benefits_trace.sh CU5.2` |
| `svc-04.4` | `cargo test -p conveyor-actions --test integration benefit_structures` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | benefit rows, measurements and dependencies are owned here; the trace read joins model, campaign and capability rows by pinned id without changing them |
| **Negotiable** | the outcome (a measured, evidenced realization claim) is fixed; measurement fields settle at delivery |
| **Valuable** | realises C-01 and closes BS-01's benefits obligation; the programme report and portfolio read depend on it |
| **Estimable** | the `benefits.*` family is in `actions.json`; lifecycle, evaluation, structure and trace test files already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-04.1` | one profile row with capabilities and a baseline, not realized on create | `cargo test -p conveyor-actions --test integration benefit_lifecycle` |
| `svc-04.2` | 422 `benefit_baseline_missing` / `benefit_post_measurement_missing`, row unchanged | `cargo test -p conveyor-actions --test integration benefit_evaluation` |
| `svc-04.3` | status `unlinked`, empty `paths`, no path invented | `bash scripts/ci/tests/arch_benefits_trace.sh CU5.2` |
| `svc-04.4` | 422 `benefit_dependency_cycle`, no edge written | `cargo test -p conveyor-actions --test integration benefit_structures` |

Invariant proved: **INV-SVC-1** (no copied fact; trace joins by pinned id), **INV-SVC-3**
(tenant scope) and **INV-SVC-6** (no completion without evidence).
