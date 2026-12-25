---
document: architecture/services/AS-40-publication-seam
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: W1
---

# AS-40 — Publication seam

Layer: application · Capability: **C-15** Web presence · Business service: **BS-15** · Provider:
`apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

## Action family

| Action | Effect |
|---|---|
| `publish.start` | start a versioned publish of a reviewed page spec into the shared harness |
| `publish.status` | report the publish's state and served revision |

## User story

As a **website content owner (W1)**, I want **a reviewed page spec to publish as a new versioned
revision the shared harness serves**, so that **a content change is gated, versioned and
reversible without the conveyor owning the harness or its hosting**.

## Gherkin acceptance

```gherkin
Feature: Publication seam
  # source: capability-model.md §5 (AS-40); action family publish.start, publish.status

  @verify=svc-40.1
  Scenario: a reviewed page spec publishes as a new version
    Given a page spec that has passed its review gate
    When publish.start is invoked by an authorised owner
    Then a publish is started with its own version
    And publish.status reports the served revision

  @verify=svc-40.2
  Scenario: an unreviewed page spec is refused
    Given a page spec with no review approval
    When publish.start is invoked
    Then the call is refused with a 409
    And no publish is started

  @verify=svc-40.3
  Scenario: a harness failure is reported, not half-published
    Given the shared harness is unreachable
    When publish.start is invoked
    Then the publish reports failure through publish.status
    And no partial revision is reported as served

  @verify=svc-40.4
  Scenario: republishing keeps the prior version
    Given a page that already has a served version
    When a corrected spec is published
    Then a new version is served
    And the prior version remains retrievable
```

## Verification

| @verify | Verify |
|---|---|
| `svc-40.1` | `cargo test -p conveyor-actions --test integration w1::w1_publish_is_gated_and_versioned` |
| `svc-40.2` | `cargo test -p conveyor-actions --test integration w1::w1_publish_is_gated_and_versioned` |
| `svc-40.3` | `cargo test -p conveyor-api --test integration publish_action::a_harness_failure_is_reported_not_half_published` |
| `svc-40.4` | `cargo test -p conveyor-actions --test integration w1::w1_publish_is_gated_and_versioned` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the seam is two actions; the harness stays external (R-E02), so the change does not enter the harness repo |
| **Negotiable** | the outcome (a versioned, gated publish) is fixed; the harness call shape settles with W1 |
| **Valuable** | realises C-15; W1 (unit #2457) has no service-level BDD today |
| **Estimable** | `publish.start` and `publish.status` are in `actions.json`; `crates/api/tests/publish_action.rs` exists |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios: svc-40.1/2/4 have named tests in `crates/actions/tests/w1.rs` (`w1::w1_publish_is_gated_and_versioned`) and svc-40.3 in `crates/api/tests/publish_action.rs` (`publish_action::a_harness_failure_is_reported_not_half_published`), both modules of their crate's `integration` test target |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-40.1` | a new version served | `cargo test -p conveyor-actions --test integration w1::w1_publish_is_gated_and_versioned` |
| `svc-40.2` | 409, no publish | `cargo test -p conveyor-actions --test integration w1::w1_publish_is_gated_and_versioned` |
| `svc-40.3` | failure reported, no served partial revision | `cargo test -p conveyor-api --test integration publish_action::a_harness_failure_is_reported_not_half_published` |
| `svc-40.4` | new version served, prior retrievable | `cargo test -p conveyor-actions --test integration w1::w1_publish_is_gated_and_versioned` |

Invariant proved: **INV-SVC-6** (evidence behind the publish) and **INV-SVC-1** (versions by
pinned reference).
