---
document: architecture/services/AS-14-meeting
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T19, T19F
---

# AS-14 — Meeting

Layer: application · Capability: **C-05** Decision forums · Business service: **BS-05** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5.

## Action family

| Action | Effect |
|---|---|
| `meetings.schedule`, `_open`, `_invite`, `_respond` | convene a meeting and collect attendance |
| `meetings.agenda_add`, `_position`, `_defer`, `_close_item` | agenda items and their outcome |
| `meetings.close`, `_minutes_publish`, `_get`, `_list`, `_type_get`, `_type_list` | closure, minutes and the type policy |

## User story

As a **meeting chair**, I want **one typed meeting whose agenda items resolve into recorded
decisions under a stated quorum and decision rule**, so that **a decision names the forum that
produced it, without a second decision store**.

## Gherkin acceptance

```gherkin
Feature: Meeting
  # source: capability-model.md §5 (AS-14); action family meetings.*

  @verify=svc-14.1
  Scenario: a qualifying item is decided by the meeting's rule
    Given an open meeting of a type with a quorum and a decision rule
    And the qualifying seats have responded
    When meetings.close_item is invoked for an agenda item
    Then one decision row is written per qualifying seat
    And the item outcome is derived by the type's rule

  @verify=svc-14.2
  Scenario: an item missing a required department is deferred
    Given a meeting type that requires a department that is absent
    When meetings.close_item is invoked
    Then the item is deferred as inquorate
    And no decision row is written

  @verify=svc-14.3
  Scenario: a meeting cannot lower a linked approval's control
    Given an agenda item linked to an approval with dual control and evidence
    When meetings.close_item is invoked to waive that evidence
    Then the call is refused
    And the approval's policy is unchanged

  @verify=svc-14.4
  Scenario: an asynchronous seat decision is recorded as the meeting's
    Given an invited seat acting over MCP instead of the web room
    When that seat responds to the item
    Then the decision row records via='meeting'
    And the item's arithmetic is recomputed
```

## Verification

| @verify | Verify |
|---|---|
| `svc-14.1` | `cargo test -p conveyor-api --test integration meetings_decision` |
| `svc-14.2` | `cargo test -p conveyor-api --test integration meetings_attendance` |
| `svc-14.3` | `cargo test -p conveyor-api --test integration meetings_policy` |
| `svc-14.4` | `cargo test -p conveyor-api --test integration meetings_human_seat` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | meeting rows and the `via='meeting'` decision path are its own; it reuses the approval primitive without changing it |
| **Negotiable** | the outcome (one decision per qualifying seat) is fixed; the type authoring route is T19F |
| **Valuable** | realises C-05; today's approvals have no record of the forum that produced them |
| **Estimable** | `meetings.*` is in `actions.json`; six meeting test files exist in `crates/api/tests` |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-14.1` | one decision row per qualifying seat | `cargo test -p conveyor-api --test integration meetings_decision` |
| `svc-14.2` | inquorate deferral, no decision row | `cargo test -p conveyor-api --test integration meetings_attendance` |
| `svc-14.3` | refusal, approval policy unchanged | `cargo test -p conveyor-api --test integration meetings_policy` |
| `svc-14.4` | `via='meeting'` and recomputed arithmetic | `cargo test -p conveyor-api --test integration meetings_human_seat` |

Invariant proved: **INV-SVC-1** (no second decision store) and **INV-SVC-7**.
