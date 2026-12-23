---
document: architecture/services/AS-18-collaboration-and-messaging
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T20
---

# AS-18 — Collaboration and messaging

Layer: application · Capability: **C-06** Accountability assignment (RACI) · Business service:
**BS-06** Accountability (RACI) · Provider: `apps/server` (R-A01), `crates/actions` (R-A05).
Source: [`capability-model.md`](../capability-model.md) §5.1,
[`service-catalogue.md`](../service-catalogue.md) §3.2.

## Action family

| Action | Effect |
|---|---|
| `collaboration.request` | open a structured review, consultation or handoff request between seats |
| `collaboration.answer` | record the addressee's one verdict on a request |
| `collaboration.list` | list requests filtered by seat or subject with a cursor |
| `messages.open_thread` | open a message thread on a card or approval |
| `messages.post` | post a note to a seat, user or thread |
| `messages.list` | read the thread list or one thread's notes with a cursor |
| `messages.resolve` | settle a thread into its card or approval |
| `messages.send` | send a note through the message surface |

The `collaboration.*` family is 3 actions and `messages.*` is 5 actions in
`docs/design/data/actions.json` (1412 actions, version 1).

## User story

As a **seat holder**, I want **structured collaboration requests and message threads attached to
a card or approval, with one recorded verdict and a resolution into the subject**, so that
**collaboration leaves durable rows on the subject rather than a decision row or a private
message**.

## Gherkin acceptance

```gherkin
Feature: Collaboration and messaging
  # source: capability-model.md §5.1 (AS-18); action families collaboration.*, messages.*

  @verify=svc-18.1
  Scenario: a review request round-trips and records one verdict
    Given two held seats and a card in a tenant scope
    When collaboration.request is invoked for a review and collaboration.answer records accept
    Then the request carries the verdict accept and no approval_decision row is written
    And a replay returns the same version and a different verdict is refused with 409 collaboration_already_answered

  @verify=svc-18.2
  Scenario: a consultation writes the addressee's C row and a non-RACI subject is refused
    Given two held seats and a RACI-capable project subject
    When collaboration.request is invoked for a consultation
    Then the addressee holds the C letter on the subject in raci.list
    And a consultation on a card subject is refused with 422 and rolls the request back

  @verify=svc-18.3
  Scenario: a thread log lists its notes and resolves into its card
    Given an open thread on a card and two posted notes
    When messages.list is read for the thread and messages.resolve settles it
    Then the notes are listed in posting order with no decision row written
    And the thread resolves to its card and refuses a later note with 409 thread_closed

  @verify=svc-18.4
  Scenario: a note to a vacant seat and an invalid thread subject or resolution are refused
    Given a vacant seat and a sender seat in a tenant scope
    When messages.post is invoked to the vacant seat
    And messages.open_thread is invoked with subject_kind decision
    Then the vacant-seat note is refused with 409 position_vacant and writes no message
    And the invalid subject is refused with 422 collaboration_invalid_subject
```

## Verification

| @verify | Verify |
|---|---|
| `svc-18.1` | `cargo test -p conveyor-actions --test integration collaboration::a_request_round_trips_and_one_verdict_is_recorded` |
| `svc-18.2` | `cargo test -p conveyor-actions --test integration collaboration::a_consultation_writes_the_c_row_and_a_non_raci_subject_is_refused` |
| `svc-18.3` | `cargo test -p conveyor-actions --test integration messages::a_thread_log_lists_its_notes_and_resolves_into_its_card` |
| `svc-18.4` | `cargo test -p conveyor-actions --test integration messages::messages_refuse_a_vacant_seat_a_bad_subject_and_a_bad_resolution` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | collaboration requests, threads and notes are owned here; cards, approvals, positions and RACI letters are referenced by pinned id and composed without editing their files |
| **Negotiable** | the outcome (one verdict per request, one thread per subject, no decision store) is fixed; intent labels and page sizes settle at delivery |
| **Valuable** | realises C-06 and closes BS-06's collaboration obligation; a handoff or consultation stays on its card or approval and never becomes a second decision store |
| **Estimable** | the `collaboration.*` (3) and `messages.*` (5) families are in `actions.json`; `crates/actions/tests/collaboration.rs`, `crates/actions/tests/messages.rs` and `crates/store/tests/collaboration_graph.rs` already exist |
| **Small** | two action families in one service slice, one issue, one PR |
| **Testable** | four scenarios with existing commands in the existing action test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-18.1` | one verdict recorded, replay same version, conflicting verdict 409 `collaboration_already_answered`, zero `approval_decision` rows; a handoff names its card | `cargo test -p conveyor-actions --test integration collaboration::a_request_round_trips_and_one_verdict_is_recorded` |
| `svc-18.2` | addressee's C row in `raci.list`; non-RACI subject 422 naming `subject_kind` and no request left | `cargo test -p conveyor-actions --test integration collaboration::a_consultation_writes_the_c_row_and_a_non_raci_subject_is_refused` |
| `svc-18.3` | notes in posting order, zero decision rows, thread resolves to card, later note 409 `thread_closed`, card unchanged | `cargo test -p conveyor-actions --test integration messages::a_thread_log_lists_its_notes_and_resolves_into_its_card` |
| `svc-18.4` | vacant seat 409 `position_vacant` with zero messages; `decision` subject 422 `collaboration_invalid_subject`; unpaired or missing resolution refused | `cargo test -p conveyor-actions --test integration messages::messages_refuse_a_vacant_seat_a_bad_subject_and_a_bad_resolution` |

Invariant proved: **INV-SVC-1** (joined by pinned reference, no decision copy),
**INV-SVC-2** (typed actions only), **INV-SVC-3** (tenant scope) and **INV-SVC-5** (no second
decision or message store).

## Source references

- [`capability-model.md`](../capability-model.md) §5.1 and §6 (INV-SVC-1–8).
- [`service-catalogue.md`](../service-catalogue.md) §3.2 and §5 (rules A1, A2, D2, D5).
- `docs/design/data/actions.json`: `collaboration.*` (3 actions), `messages.*` (5 actions).
- `crates/actions/tests/collaboration.rs`: request/verdict, vacant-seat refusal, consultation C row
  and cursor paging tests.
- `crates/actions/tests/messages.rs`: thread log/resolution, vacant-seat/bad-subject/bad-resolution
  refusals and paging tests.
- `crates/store/tests/collaboration_graph.rs`: store refusals, one-predicate queues, cross-tenant
  isolation and FORCE RLS on `collaboration_request` and `message_thread`.
