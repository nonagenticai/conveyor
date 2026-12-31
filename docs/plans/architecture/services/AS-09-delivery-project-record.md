---
document: architecture/services/AS-09-delivery-project-record
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T6
---

# AS-09 — Delivery project record

Layer: application · Capability: **C-03** Project delivery · Business service: **BS-03** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `development_projects.charter`, `development_projects.get`, `development_projects.list` | the delivery-project record and its charter |
| `development_projects.record_step`, `development_projects.review_gate`, `development_projects.merge_gate`, `development_projects.deploy_gate` | the lane → PR → CI → merge → deploy → live-verify steps and their gates |
| `development_projects.pr_open`, `development_projects.pr_merge` | open and merge the project's one pull request through the coding gateway; the merge requires green CI, an approved human review gate, an approved merge gate and the exact CI head |
| `development_projects.deploy`, `development_projects.live_verify`, `development_projects.rollback`, `development_projects.close` | deploy, live verification, rollback and the closure receipt |
| `development_projects.change_judging_surface`, `development_projects.github_state`, `development_projects.sync_github` | judging-surface change, GitHub state and sync |

## User story

As an **implementer seat**, I want **one delivery-project record that records every step from lane
to live verify and closes only on resolved evidence**, so that **a delivery is one typed row with
an auditable sequence rather than a status message**.

## Gherkin acceptance

```gherkin
Feature: Delivery project record
  # source: capability-model.md §5 (AS-09); action family development_projects.*

  @verify=svc-09.1
  Scenario: a development project records every step in order and refuses a skipped step
    Given a chartered development project on nonagenticai/conveyor
    When development_projects.record_step is invoked for merge before CI
    Then the call is refused with a 409 step_out_of_order
    And development_projects.close is refused with a 409 steps_missing naming the missing steps

  @verify=svc-09.2
  Scenario: a red CI run refuses the merge gate
    Given a development project with branch, pull request and a red CI step recorded
    When development_projects.merge_gate is invoked
    Then the call is refused with a 409 ci_red

  @verify=svc-09.3
  Scenario: the implementer cannot decide its own merge gate
    Given a development project with a green pipeline and an approved review
    When the implementer's principal calls approvals.decide on its own merge gate
    Then the call is refused with a 403 implementer_cannot_decide
    And the gate stays pending with no decision row written

  @verify=svc-09.4
  Scenario: closure resolves the CI run and merge sha and refuses a fabricated run
    Given a development project whose named CI run does not resolve
    When development_projects.close is invoked
    Then the call is refused with a 409 ci_run_unresolved and no closure row is written
    And a closure whose run and merge on main resolve records the ci_run_id and merge_sha
```

## Verification

| @verify | Verify |
|---|---|
| `svc-09.1` | `cargo test -p conveyor-actions --test integration development_project` |
| `svc-09.2` | `cargo test -p conveyor-actions --test integration development_project` |
| `svc-09.3` | `cargo test -p conveyor-actions --test integration development_project` |
| `svc-09.4` | `cargo test -p conveyor-actions --test integration development_closure_receipt` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | `development_project`, `development_step`, gate and closure rows are owned here; the record cites its approvals, runs and CI receipts by pinned id without editing them |
| **Negotiable** | the outcome (one ordered step record with gates and a resolved closure) is fixed; the step-evidence payloads settle at delivery |
| **Valuable** | realises C-03's T6 delivery record and is the evidence AS-08 closure and AS-13 proofs read |
| **Estimable** | the `development_projects.*` family is in `actions.json`; `development_project` and `development_closure_receipt` tests already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing integration test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-09.1` | 409 `step_out_of_order`; 409 `steps_missing` naming `branch` and `live_verify` | `cargo test -p conveyor-actions --test integration development_project` |
| `svc-09.2` | 409 `ci_red` on the merge gate | `cargo test -p conveyor-actions --test integration development_project` |
| `svc-09.3` | 403 `implementer_cannot_decide`; gate stays pending, no decision row | `cargo test -p conveyor-actions --test integration development_project` |
| `svc-09.4` | 409 `ci_run_unresolved` with zero closure rows; a resolved run and merge record `ci_run_id` and `merge_sha` | `cargo test -p conveyor-actions --test integration development_closure_receipt` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-6** (no completion without
evidence) and **INV-SVC-7** (the executor never approves its own work).
