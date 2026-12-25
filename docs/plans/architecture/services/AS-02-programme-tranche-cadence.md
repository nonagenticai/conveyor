---
document: architecture/services/AS-02-programme-tranche-cadence
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T1, T10
---

# AS-02 — Programme, tranche and cadence

Layer: application · Capability: **C-01** Portfolio and programme management · Business service:
**BS-01** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `programmes.create`, `programmes.get`, `programmes.list`, `programmes.update`, `programmes.refresh` | the programme row and its refresh |
| `programmes.stream_create`, `programmes.stream_list`, `programmes.stream_matrix`, `programmes.stream_retire`, `programmes.project_assign`, `programmes.project_unassign` | value streams, the stream × tranche matrix and project membership |
| `programmes.baseline`, `programmes.baseline_approve`, `programmes.baselines_list` | the programme baseline trio and its distinct approver |
| `tranches.create`, `tranches.update`, `tranches.delete`, `tranches.list`, `tranches.authorise`, `tranches.review`, `tranches.review_list`, `tranches.resume`, `tranches.retire` | the tranche plan, authorisation, review and governed retirement |
| `programme_config.get`, `programme_config.set` | the shared programme configuration document |
| `cadences.create`, `cadences.update`, `cadences.delete`, `cadences.list`, `cadences.plan`, `cadences.approve_plan`, `cadences.materialise`, `cadences.demo`, `cadences.credit_demo`, `cadences.credit_list`, `cadences.retro`, `cadences.refine` | PI/backlog cadences, materialisation, demo credit, retro and refinement |

## User story

As a **programme manager**, I want **one programme with its tranche plan, shared configuration
and cadence cycle**, so that **tranches are governed by typed actions, projects carry an explicit
stream and tranche membership, and cadence ceremonies write their evidence rather than a second
schedule**.

## Gherkin acceptance

```gherkin
Feature: Programme, tranche and cadence
  # source: capability-model.md §5 (AS-02); action family programmes.*, tranches.*, programme_config.*, cadences.*

  @verify=svc-02.1
  Scenario: a stream is created, assigned and read back on the stream × tranche matrix
    Given an authorised programme manager in a tenant scope
    When programmes.stream_create and programmes.project_assign are invoked
    Then a duplicate stream code is refused with a 409
    And a stream from another programme is refused with a 422 naming programme_id
    And programmes.stream_matrix reports every stream × tranche cell and the unassigned projects

  @verify=svc-02.2
  Scenario: a tranche retires only with a reason and never while under review
    Given a planned tranche in a programme
    When tranches.retire is invoked while the tranche is under review
    Then the call is refused with a 409 tranche_under_review and the state is unchanged
    And once the review ends the same call sets state retired with its reason and leaves the plan view

  @verify=svc-02.3
  Scenario: the shared programme configuration is written under its version precondition
    Given a programme at version 1
    When programme_config.set is invoked with an If-Match, then again with a stale version or a malformed document
    Then the write advances the version once and a stale If-Match is refused with a 412
    And a malformed document is refused with a 422 shared_config_invalid
    And programme_config.get returns the document to its own tenant only

  @verify=svc-02.4
  Scenario: a cadence demo writes one approval record and a retro writes evidenced lessons
    Given a cadence with an accepted, evidenced deliverable
    When cadences.demo is invoked twice and cadences.retro is invoked with findings
    Then the repeat demo returns the same approval_id and exactly one approval row exists
    And an evidenceless deliverable or finding is refused with a 422
    And cadences.refine rescores WSJF and records the prior score
```

## Verification

| @verify | Verify |
|---|---|
| `svc-02.1` | `cargo test -p conveyor-actions --test integration programme_streams` |
| `svc-02.2` | `cargo test -p conveyor-actions --test integration tranche_retire` |
| `svc-02.3` | `cargo test -p conveyor-actions --test integration named_verbs` |
| `svc-02.4` | `cargo test -p conveyor-actions --test integration cadence_execution` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | programme, tranche, stream, config and cadence rows are owned here; the stream matrix joins project rows by pinned id without changing them |
| **Negotiable** | the outcome (a governed tranche lifecycle and an evidenced cadence cycle) is fixed; cadence timebox fields settle at delivery |
| **Valuable** | realises C-01 and gives AS-01, AS-03 and AS-08 the programme, tranche and cadence rows they read |
| **Estimable** | the four families are in `actions.json`; programme, tranche, config and cadence integration tests already exist |
| **Small** | one service, one issue, one PR |
| **Testable** | four scenarios with existing integration test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-02.1` | duplicate stream 409, foreign stream 422 `stream_programme_mismatch`, four matrix cells and the unassigned list, one active membership row | `cargo test -p conveyor-actions --test integration programme_streams` |
| `svc-02.2` | 409 `tranche_under_review` leaves the state; `retired` with reason, listed only with `include_retired` | `cargo test -p conveyor-actions --test integration tranche_retire` |
| `svc-02.3` | version advances to 2, stale 412, malformed 422 `shared_config_invalid`, cross-tenant 404 | `cargo test -p conveyor-actions --test integration named_verbs` |
| `svc-02.4` | one `cadences.demo` approval row on repeat, 422 on evidenceless deliverable and finding, `prior_score` kept | `cargo test -p conveyor-actions --test integration cadence_execution` |

Invariant proved: **INV-SVC-1** (joined by pinned reference, never copied), **INV-SVC-2** (typed
actions only) and **INV-SVC-3** (tenant scope).
