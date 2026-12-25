---
document: architecture/services/AS-03-wbs-baseline-register
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T1
---

# AS-03 — WBS, baseline, register and dependency

Layer: application · Capability: **C-01** Portfolio and programme management · Business service:
**BS-01** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `wbs.create`, `wbs.get`, `wbs.list`, `wbs.update`, `wbs.delete` | the WBS tree of deliverables, work packages and accepted items |
| `baselines.take`, `baselines.get`, `baselines.list` | frozen baseline snapshots |
| `registers.create`, `registers.get`, `registers.list`, `registers.update`, `registers.delete` | project register items (risk, issue and change) |
| `project_dependencies.create`, `project_dependencies.list`, `project_dependencies.delete` | typed dependency edges between projects |

## User story

As a **project manager**, I want **a WBS under a frozen baseline, a project register whose changes
move through an approval gate, and typed dependency edges between projects**, so that **scope
changes are governed by change control and the dependency graph cannot contain a cycle**.

## Gherkin acceptance

```gherkin
Feature: WBS, baseline, register and dependency
  # source: capability-model.md §5 (AS-03); action family wbs.*, baselines.*, registers.*, project_dependencies.*

  @verify=svc-03.1
  Scenario: a WBS edit after a baseline requires an approved change
    Given a project with an approved scope baseline and one WBS node
    When wbs.update is invoked without an approved change_id
    Then the call is refused with a 409 rebaseline_requires_change
    And the row keeps its version and title

  @verify=svc-03.2
  Scenario: a second baseline lands only through an approved change request
    Given a project with one approved scope baseline
    When baselines.take is invoked again without a change_id
    Then the call is refused with a 409 change_request_required and the baseline row is unchanged
    And an approved change request with its impact block lets baselines.take record the new baseline naming the change

  @verify=svc-03.3
  Scenario: a register change cannot be born approved or written approved
    Given a project with an approved baseline and a valid open change item
    When registers.create is invoked with status approved or registers.update writes status approved
    Then each call is refused with a 422 approval_gate_only
    And a change created without an impact analysis is refused with a 422 change_impact_missing

  @verify=svc-03.4
  Scenario: a project dependency cycle is refused and leaves no edge
    Given two projects A and B with A blocks B
    When project_dependencies.create is invoked to add B blocks A
    Then the call is refused with a 409
    And no dependency edge that closes the cycle is written
```

## Verification

| @verify | Verify |
|---|---|
| `svc-03.1` | `cargo test -p conveyor-actions --test integration plan_spine` |
| `svc-03.2` | `cargo test -p conveyor-api --test integration pm_baseline_change` |
| `svc-03.3` | `cargo test -p conveyor-actions --test integration spine_gates` |
| `svc-03.4` | `cargo test -p conveyor-actions --test integration plan_spine` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | WBS, baseline, register and dependency rows are owned here; a baseline freezes the WBS snapshot and a change cites its `baseline_ref` without editing AS-02's programme rows |
| **Negotiable** | the outcome (a frozen baseline that moves only by an approved change) is fixed; the impact block fields settle at delivery |
| **Valuable** | realises C-01 and is the plan spine AS-08's project lifecycle and AS-12's approvals act on |
| **Estimable** | the four families are in `actions.json`; `plan_spine`, `pm_baseline_change` and `spine_gates` tests already exist |
| **Small** | one service, one issue, one PR |
| **Testable** | four scenarios with existing integration test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-03.1` | 409 `rebaseline_requires_change`; row unchanged at version 1; edit under an approved change succeeds | `cargo test -p conveyor-actions --test integration plan_spine` |
| `svc-03.2` | 409 `change_request_required` naming the protected baseline; approved change sets `change_id` on the baseline and `meta.baseline_id` on the change | `cargo test -p conveyor-api --test integration pm_baseline_change` |
| `svc-03.3` | 422 `approval_gate_only` on create and update; 422 `change_impact_missing` with no row written | `cargo test -p conveyor-actions --test integration spine_gates` |
| `svc-03.4` | 409 on the closing edge, dependency list unchanged | `cargo test -p conveyor-actions --test integration plan_spine` |

Invariant proved: **INV-SVC-1** (pinned snapshot and references, never copied), **INV-SVC-2**
(typed actions only) and **INV-SVC-6** (no approval without evidence).
