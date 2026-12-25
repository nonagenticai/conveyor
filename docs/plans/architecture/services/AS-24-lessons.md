---
document: architecture/services/AS-24-lessons
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T8
---

# AS-24 — Lessons

Layer: application · Capability: **C-07** Measurement and improvement · Business service:
**BS-07** Measurement and improvement · Provider: `apps/server` (R-A01), `crates/actions`
(R-A05). Source: [`capability-model.md`](../capability-model.md) §5.2,
[`service-catalogue.md`](../service-catalogue.md) §3.2.

## Action family

| Action | Effect |
|---|---|
| `lessons.propose` | propose a lesson with independent evidence references |
| `lessons.review` | a person reviews a proposed lesson as approve or reject |
| `lessons.promote` | promote a reviewed lesson into a governed source draft |
| `lessons.get` | read one lesson with its evidence and version |
| `lessons.list` | list the tenant's lessons filtered by state |
| `programme_lessons.propose` | propose a programme-scoped lesson |
| `programme_lessons.list` | list programme lessons, hiding excluded rows |

The `lessons.*` family is 5 actions and `programme_lessons.*` is 2 actions in
`docs/design/data/actions.json` (1419 actions, version 1).

## User story

As a **knowledge owner**, I want **a lesson proposed with at least two independent evidence
references, reviewed by a person other than the proposer and promoted into a reviewed source
draft, with a rejection reopened only by new evidence**, so that **organisational memory is
evidenced doctrine rather than a failed run's opinion**.

## Gherkin acceptance

```gherkin
Feature: Lessons
  # source: capability-model.md §5.2 (AS-24); action families lessons.*, programme_lessons.*

  @verify=svc-24.1
  Scenario: a lesson needs two independent evidence references
    Given an authorised proposer in a tenant scope
    When lessons.propose is invoked with one evidence reference
    Then the call is refused with 422 lesson_evidence_insufficient
    And no lesson row is stored

  @verify=svc-24.2
  Scenario: two independent references and a human review promote a source draft
    Given a proposed lesson with two independent evidence references
    When lessons.review approves it and lessons.promote runs
    Then the lesson state is promoted and it projects as a reviewed source draft
    And no capability_knowledge pin moves and promotion calls no model

  @verify=svc-24.3
  Scenario: the proposing job cannot review its own lesson
    Given a lesson proposed by a machine executor principal
    When lessons.review is invoked by that same principal
    Then the call is refused with 403 action-forbidden
    And a person may still review the lesson and promote it

  @verify=svc-24.4
  Scenario: a rejected lesson needs new independent evidence to reopen
    Given a lesson rejected after proposal
    When lessons.propose is invoked again with the same evidence
    Then the call is refused with 409 lesson_rejected and no second row is written
    And one new independent reference reopens the same lesson row as proposed
```

## Verification

| @verify | Verify |
|---|---|
| `svc-24.1` | `cargo test -p conveyor-actions --test integration lessons::one_evidence_ref_is_refused` |
| `svc-24.2` | `cargo test -p conveyor-actions --test integration lessons::two_independent_refs_and_a_human_review_promote_a_source_draft` |
| `svc-24.3` | `cargo test -p conveyor-actions --test integration lessons::the_proposing_job_cannot_review_its_own_lesson` |
| `svc-24.4` | `cargo test -p conveyor-actions --test integration lessons::a_rejected_lesson_needs_new_independent_evidence` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | lesson rows, evidence references and source-draft promotion are owned here; a card, run, programme or governed asset is referenced by pinned id and no knowledge pin is copied or moved |
| **Negotiable** | the outcome (two independent references, a human review, a reviewed source draft, no model call) is fixed; statement wording and review note settle at delivery |
| **Valuable** | realises C-07 and BS-07's improvement memory; a failed run records a proposal that cannot become doctrine without independent evidence and a person's review |
| **Estimable** | the `lessons.*` (5) and `programme_lessons.*` (2) families are in `actions.json`; `crates/actions/tests/lessons.rs`, `crates/actions/tests/lessons_read.rs` and `crates/store/tests/lesson.rs` already exist |
| **Small** | two action families in one service slice, one issue, one PR |
| **Testable** | four scenarios with existing commands in `crates/actions/tests/lessons.rs` |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-24.1` | 422 `lesson_evidence_insufficient` naming the counted total, zero lesson rows; two refs to one run still count as one | `cargo test -p conveyor-actions --test integration lessons::one_evidence_ref_is_refused` |
| `svc-24.2` | state `promoted`, source draft status draft, capability knowledge pins unchanged, zero model calls and no embedding | `cargo test -p conveyor-actions --test integration lessons::two_independent_refs_and_a_human_review_promote_a_source_draft` |
| `svc-24.3` | 403 `action-forbidden` for the proposing machine principal, row stays proposed, a person's review promotes it | `cargo test -p conveyor-actions --test integration lessons::the_proposing_job_cannot_review_its_own_lesson` |
| `svc-24.4` | identical re-proposal 409 `lesson_rejected`, still one row; one new independent ref reopens the same row | `cargo test -p conveyor-actions --test integration lessons::a_rejected_lesson_needs_new_independent_evidence` |

Invariant proved: **INV-SVC-1** (pinned evidence references, no copied run),
**INV-SVC-3** (tenant scope), **INV-SVC-5** (one lesson table, no second store),
**INV-SVC-6** (no promotion without evidence) and **INV-SVC-7** (the proposer never reviews its
own lesson).

## Source references

- [`capability-model.md`](../capability-model.md) §5.2 and §6 (INV-SVC-1–8).
- [`service-catalogue.md`](../service-catalogue.md) §3.2 and §5 (rules A1, A2, D2, D4, D5, D6).
- `docs/design/data/actions.json`: `lessons.*` (5 actions), `programme_lessons.*` (2 actions).
- `crates/actions/tests/lessons.rs`: independent-evidence refusal, promotion, self-review refusal,
  failed-run proposal and rejected-lesson reopen tests.
- `crates/actions/tests/lessons_read.rs`: state-filtered list/get and cross-tenant/scope refusals.
- `crates/store/tests/lesson.rs`: database-level two-independent-ref constraint, fingerprint
  uniqueness, idempotent promotion and rollback tests.
