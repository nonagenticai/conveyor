---
document: architecture/services/AS-20-metrics-and-metering
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T11
---

# AS-20 — Metrics and metering

Layer: application · Capability: **C-07** Measurement and improvement · Business service:
**BS-07** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `metrics.flow`, `metrics.job`, `metrics.programme`, `metrics.maturity`, `metrics.predictability` | computed process metrics |
| `metrics.usage`, `billing.rollup`, `billing.summary` | metering roll-ups and billing reads |
| `metrics.reconcile`, `metrics.reconciliation` | reconciliation with the billing service |
| `metrics.threshold_get`, `metrics.threshold_update` | C0–C5 thresholds as configuration |

## User story

As a **quality manager**, I want **process metrics and metering that recompute from the run and
approval rows, reconciled with billing**, so that **a threshold or an adoption decision rests on
measured evidence rather than on a stored aggregate**.

## Gherkin acceptance

```gherkin
Feature: Metrics and metering
  # source: capability-model.md §5 (AS-20); action family metrics.*, billing.*

  @verify=svc-20.1
  Scenario: a flow metric recomputes from rows
    Given a set of cards, runs and approvals in a tenant scope
    When metrics.flow is invoked for the period
    Then the returned figures equal a fresh computation over those rows
    And no aggregate row is written

  @verify=svc-20.2
  Scenario: a threshold change without measured evidence is refused
    Given a C0–C5 threshold with no crossing measurement
    When metrics.threshold_update is invoked to change the level
    Then the call is refused
    And the stored threshold is unchanged

  @verify=svc-20.3
  Scenario: a billing mismatch opens an incident
    Given a metering total that differs from the billing service's total
    When metrics.reconcile is invoked
    Then the mismatch is reported as non-exact
    And an incident is opened rather than silently adjusted

  @verify=svc-20.4
  Scenario: a usage read is tenant-scoped
    Given metering rows for two tenants
    When a caller scoped to one tenant reads metrics.usage
    Then only that tenant's rows are counted
```

## Verification

| @verify | Verify |
|---|---|
| `svc-20.1` | `cargo test -p conveyor-actions --test integration metrics` |
| `svc-20.2` | `cargo test -p conveyor-actions --test integration metrics` |
| `svc-20.3` | `cargo test -p conveyor-actions --test integration metrics` |
| `svc-20.4` | `cargo test -p conveyor-store --test integration metrics_` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | metrics are reads over existing rows; the change touches the metrics module and its tests, not the run writer |
| **Negotiable** | the figures and their source rows are fixed; the report shape settles at delivery |
| **Valuable** | realises C-07; T11 and every C0–C5 gate read it |
| **Estimable** | `metrics.*` and `billing.*` are in `actions.json`; `crates/actions/tests/metrics.rs` is the baseline |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-20.1` | figures equal a fresh computation; no aggregate row | `cargo test -p conveyor-actions --test integration metrics` |
| `svc-20.2` | refusal, threshold unchanged | `cargo test -p conveyor-actions --test integration metrics` |
| `svc-20.3` | non-exact result and one incident | `cargo test -p conveyor-actions --test integration metrics` |
| `svc-20.4` | one tenant's rows only | `cargo test -p conveyor-store --test integration metrics_` |

Invariant proved: **INV-SVC-3** and **INV-SVC-5** (no speculative aggregate store).
