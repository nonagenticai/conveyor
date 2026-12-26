---
document: architecture/services/AS-22-coach
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T4
---

# AS-22 — Coach

Layer: application · Capability: **C-07** Measurement and improvement · Business service:
**BS-07** Measurement and improvement · Provider: `apps/server` (R-A01), `crates/actions`
(R-A05). Source: [`capability-model.md`](../capability-model.md) §5.2,
[`service-catalogue.md`](../service-catalogue.md) §3.2.

## Action family

| Action | Effect |
|---|---|
| `coach.interrupt` | open an interruption for a failed run or board event |
| `coach.triage` | record the closed-set class, confidence and narrative for an interruption |
| `coach.remedy` | derive and apply one remedy from the triage matrix and record its effect |
| `coach.escalate` | escalate an open interruption to a human decision |
| `coach.list` | read the tenant's interruptions by state with each one's remedy |

The `coach.*` family is 5 actions in `docs/design/data/actions.json` (1420 actions, version 1).

## User story

As a **kanban coach**, I want **a failed run or board event to open one interruption with one
coach card, a closed-set triage and an applied remedy, while repeats escalate and a systemic
class opens one measured kata**, so that **a failure is diagnosed and remedied without a second
card per failure or an unmeasured configuration change**.

## Gherkin acceptance

```gherkin
Feature: Coach
  # source: capability-model.md §5.2 (AS-22); action family coach.*

  @verify=svc-22.1
  Scenario: an interruption yields one coach card, one triage and one remedy
    Given a published coach process and a failed run on an ordinary card
    When the error handler opens the interruption, coach.triage classifies it transient and coach.remedy runs
    Then exactly one coach card, one triage and one remedy row exist
    And the remedy is applied and the interruption is remedied

  @verify=svc-22.2
  Scenario: a low-confidence triage routes to ask and opens a human gate
    Given an open interruption and a triage below the confidence floor
    When coach.triage records transient at 0.2 and coach.remedy is invoked
    Then an explicit retry remedy is refused with 409 and writes no remedy
    And the derived remedy is ask, one coach.ask approval is opened and ask_fr is started

  @verify=svc-22.3
  Scenario: a repeat signature escalates instead of opening a second card
    Given a card whose failed run already opened an interruption with its signature
    When the same failure repeats and the error handler evaluates it
    Then the coach is skipped and still only one coach card exists
    And the interruption state becomes escalated with an approval and no remedy

  @verify=svc-22.4
  Scenario: a systemic class opens one measured kata
    Given a tenant policy marking a class systemic with a pinned instrument and threshold
    When a systemic triage is remedied
    Then exactly one kata row is opened naming the repeat signature and pinned instrument
    And the remedy effect records the kata id
```

## Verification

| @verify | Verify |
|---|---|
| `svc-22.1` | `cargo test -p conveyor-actions --test integration coach::an_interruption_yields_one_coach_card_one_triage_and_one_remedy` |
| `svc-22.2` | `cargo test -p conveyor-actions --test integration coach::a_low_confidence_triage_routes_to_ask` |
| `svc-22.3` | `cargo test -p conveyor-actions --test integration coach::a_repeat_signature_escalates_instead_of_a_second_card` |
| `svc-22.4` | `cargo test -p conveyor-actions --test integration coach::a_systemic_class_opens_one_measured_kata` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | interruption, triage, remedy and effect rows are owned here; cards, runs, approvals and a kata candidate are composed through their existing actions by pinned id |
| **Negotiable** | the outcome (one card, closed-set triage, one applied remedy, escalation on repeat) is fixed; triage narrative and effect payload shape settle at delivery |
| **Valuable** | realises C-07 and closes BS-07's improvement obligation; a failure is triaged in the coach loop and a systemic class reaches the measured kata path |
| **Estimable** | the `coach.*` family (5 actions) is in `actions.json`; `crates/actions/tests/coach.rs` and `crates/actions/tests/coach_queue.rs` already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands in `crates/actions/tests/coach.rs` |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-22.1` | exactly one coach card, interruption open then remedied, one triage and one remedy, remedy applied; duplicate remedy refused 409 `coach.already_remedied` | `cargo test -p conveyor-actions --test integration coach::an_interruption_yields_one_coach_card_one_triage_and_one_remedy` |
| `svc-22.2` | retry refused 409 at low confidence, derived remedy `ask`, one `coach.ask` gate and one `ask_fr` run | `cargo test -p conveyor-actions --test integration coach::a_low_confidence_triage_routes_to_ask` |
| `svc-22.3` | coach skipped, still one coach card, state `escalated`, approval present, zero remedies | `cargo test -p conveyor-actions --test integration coach::a_repeat_signature_escalates_instead_of_a_second_card` |
| `svc-22.4` | exactly one kata row naming the signature and pinned instrument, effect records `kata_id` | `cargo test -p conveyor-actions --test integration coach::a_systemic_class_opens_one_measured_kata` |

Invariant proved: **INV-SVC-1** (pinned references, no copied decision), **INV-SVC-2** (typed
actions only), **INV-SVC-3** (tenant scope), **INV-SVC-5** (no second workflow engine) and
**INV-SVC-8** (the triage/coach model calls are ledgered and budgeted).

## Source references

- [`capability-model.md`](../capability-model.md) §5.2 and §6 (INV-SVC-1–8).
- [`service-catalogue.md`](../service-catalogue.md) §3.2 and §5 (rules A1, A2, D2, D4, D7).
- `docs/design/data/actions.json`: `coach.*` (5 actions).
- `crates/actions/tests/coach.rs`: one-card/triage/remedy, low-confidence ask, repeat escalation,
  failed-coach-run recursion guard, systemic kata and applied-remedy tests.
- `crates/actions/tests/coach_queue.rs`: tenant-scoped `coach.list` reads and the `coach:read`
  scope refusal.
