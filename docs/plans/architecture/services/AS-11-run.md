---
document: architecture/services/AS-11-run
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T0
---

# AS-11 — Run

Layer: application · Capability: **C-04** Work-package completion · Business service: **BS-04** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `runs.create`, `runs.get`, `runs.list`, `runs.start` | create, read and start a run pinned to its executor binding |
| `runs.finish`, `runs.cancel`, `runs.pause`, `runs.resume`, `runs.abandon`, `runs.nudge`, `runs.regenerate` | the run lifecycle, stop and pause-inject-resume nudge |
| `runs.restart_plan`, `runs.ancestors` | the read-only restart preview and the lineage read |
| `runs.context_get`, `runs.checkpoints_get`, `runs.checkpoints_edit` | the run context and versioned checkpoints |

## User story

As a **bound job executor**, I want **a run created with its executor binding pinned, advanced
through typed lifecycle actions and inspected through its checkpoints and job link**, so that
**a run's history is one immutable record and a finished run accepts no steering**.

## Gherkin acceptance

```gherkin
Feature: Run
  # source: capability-model.md §5 (AS-11); action family runs.*

  @verify=svc-11.1
  Scenario: a run records its executor and binding pin at creation
    Given a card in an active lane and a seeded job binding
    When runs.create is invoked with the job_binding_id and release_hash
    Then the run carries executor_kind, job_binding_id and release_hash in runs.get and runs.list
    And a later binding edit does not rewrite the stored pin

  @verify=svc-11.2
  Scenario: a finished run refuses a nudge and writes no nudge row
    Given a run that has been started and finished as succeeded
    When runs.nudge is invoked for that run
    Then the call is refused with a 409 run_not_live naming the state
    And no run_nudge row is written

  @verify=svc-11.3
  Scenario: runs.get names the driving job or returns null
    Given a run whose run.execute job has been claimed
    When runs.get is invoked for the run
    Then the job field names the job id, kind, status, attempts and lease_until
    And a run with no driving job returns null and still renders the run and steps

  @verify=svc-11.4
  Scenario: a checkpoint edit is versioned and a stale edit writes nothing
    Given a run checkpoint at version 3
    When runs.checkpoints_edit is invoked with If-Match 3 and then again with the stale version 3
    Then the first edit lands at version 4
    And the stale edit is refused with a 412 precondition-failed
    And runs.restart_plan returns a preview without mutating the run
```

## Verification

| @verify | Verify |
|---|---|
| `svc-11.1` | `cargo test -p conveyor-actions --test integration runs` |
| `svc-11.2` | `cargo test -p conveyor-actions --test integration runs_nudge` |
| `svc-11.3` | `cargo test -p conveyor-actions --test integration runs_job_link` |
| `svc-11.4` | `cargo test -p conveyor-actions --test integration runs` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | run, step, nudge and checkpoint rows are owned here; the run pins its job binding and release by id and joins the job row by pinned reference |
| **Negotiable** | the outcome (one pinned run record with a typed lifecycle and versioned checkpoints) is fixed; the checkpoint editable-field whitelist settles at delivery |
| **Valuable** | realises C-04's run half; AS-10 cards and AS-29 development execution start and observe runs |
| **Estimable** | the `runs.*` family (16 actions) is in `actions.json`; `runs`, `runs_nudge`, `runs_job_link` and `run_capability` tests already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing integration test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-11.1` | `executor_kind`, `job_binding_id` and `release_hash` equal in create, get and list; the kind is copied at creation | `cargo test -p conveyor-actions --test integration runs` |
| `svc-11.2` | 409 `run_not_live` naming `succeeded` and the run id; zero `run_nudge` rows | `cargo test -p conveyor-actions --test integration runs_nudge` |
| `svc-11.3` | job names id, kind `run.execute`, status, attempts and `lease_until`; a missing job is null with run and steps rendered | `cargo test -p conveyor-actions --test integration runs_job_link` |
| `svc-11.4` | first edit lands at version 4; stale edit 412 `precondition-failed`; `restart_plan` previews without mutating the row snapshot | `cargo test -p conveyor-actions --test integration runs` |

Invariant proved: **INV-SVC-1** (pinned reference, never copied), **INV-SVC-2** (typed actions
only) and **INV-SVC-3** (tenant scope).
