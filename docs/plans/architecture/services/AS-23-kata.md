---
document: architecture/services/AS-23-kata
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T5
---

# AS-23 — Kata

Layer: application · Capability: **C-07** Measurement and improvement · Business service:
**BS-07** Measurement and improvement · Provider: `apps/server` (R-A01), `crates/actions`
(R-A05). Source: [`capability-model.md`](../capability-model.md) §5.2,
[`service-catalogue.md`](../service-catalogue.md) §3.2.

## Action family

| Action | Effect |
|---|---|
| `kata.open` | open a measured kata with a named instrument, threshold and pinned target tenant |
| `kata.get` | read a kata, its Gets and its measurement |
| `kata.list` | list the tenant's katas |
| `kata.observe` | record the observe Get |
| `kata.analyse` | record the analyse Get |
| `kata.hypothesise` | pre-register the prediction and locked instrument version |
| `kata.propose` | propose the candidate version to measure |
| `kata.measure` | measure the candidate against the baseline on the held-out split |
| `kata.adopt` | adopt the measured change through a human approval decision |
| `kata.propagate` | record a pending propagation of the change to a target |
| `kata.standardise` | standardise an adopted change |
| `kata.stretch` | record a stretch target on the kata |
| `kata.sustain` | record the sustain Get |
| `kata.close` | close the kata with a kept or reverted outcome |

The `kata.*` family is 14 actions in `docs/design/data/actions.json` (1419 actions, version 1).

## User story

As a **kata owner**, I want **a systemic improvement opened only with a named instrument and
success threshold, pre-registered in the six Gets, measured on the held-out split and adopted only
by a human decision**, so that **a configuration change is an evidence-backed improvement rather
than a patch or a self-approval**.

## Gherkin acceptance

```gherkin
Feature: Kata
  # source: capability-model.md §5.2 (AS-23); action family kata.*

  @verify=svc-23.1
  Scenario: an unmeasurable kata is not opened and a second open signature is refused
    Given a kata tenant and an instrument but no success threshold
    When kata.open is invoked without an instrument or without a threshold
    Then the call is refused with 422 kata_not_measurable and writes no kata
    And a second kata for a signature that already owns an open kata is refused with 409 kata_signature_open

  @verify=svc-23.2
  Scenario: the prediction is recorded before the measurement
    Given an open kata with a named instrument
    When kata.measure is invoked before kata.observe, kata.analyse and kata.hypothesise
    Then the measurement is refused with 409 prediction_missing and writes no row
    And the hypothesise Get records the prediction and instrument version and a second hypothesis is refused with 409 get_out_of_order

  @verify=svc-23.3
  Scenario: a procedure change is measured on the held-out split
    Given a proposed candidate and a pre-registered instrument version
    When kata.measure is invoked with the candidate and baseline runs
    Then the measurement names the test split and pre-registered instrument version
    And the returned scores, cases and delta are the held-out numbers stored on the kata

  @verify=svc-23.4
  Scenario: the kata cannot approve its own adoption
    Given a measured adoptable kata and a kata reviewer
    When kata.adopt is invoked without an approval gate or with a decision made by the kata itself
    Then the call is refused with 403 approval_required or 403 kata_self_approval
    And the kata stays unadopted until a different human's approval decision adopts it
```

## Verification

| @verify | Verify |
|---|---|
| `svc-23.1` | `cargo test -p conveyor-actions --test integration kata_open::a_kata_without_an_instrument_is_not_opened` |
| `svc-23.2` | `cargo test -p conveyor-actions --test integration kata_gets::the_prediction_is_recorded_before_the_measurement` |
| `svc-23.3` | `cargo test -p conveyor-actions --test integration kata_measure::a_procedure_change_is_measured_on_the_held_out_split` |
| `svc-23.4` | `cargo test -p conveyor-actions --test integration kata_adopt::the_kata_cannot_approve_its_own_adoption` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | kata, Gets, measurement, adoption, propagation and revert rows are owned here; a job binding, procedure version, eval instrument and approval gate are pinned by id |
| **Negotiable** | the outcome (measured, pre-registered, human-adopted change) is fixed; Get narrative fields and propagation targets settle at delivery |
| **Valuable** | realises C-07 and is the measured improvement path BS-07 names; a systemic coach finding and a lessons candidate both hand over to it |
| **Estimable** | the `kata.*` family (14 actions) is in `actions.json`; the `kata_*.rs` action tests and `kata_role` API test already exist |
| **Small** | one action family, one issue, one PR |
| **Testable** | four scenarios with existing commands in the `kata_*` action test modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-23.1` | 422 `kata_not_measurable` naming the missing instrument or threshold with zero katas; second open 409 `kata_signature_open` naming the existing kata | `cargo test -p conveyor-actions --test integration kata_open::a_kata_without_an_instrument_is_not_opened` |
| `svc-23.2` | 409 `prediction_missing`, zero measurements, Gets in observe/analyse/hypothesis order, second hypothesise 409 `get_out_of_order` | `cargo test -p conveyor-actions --test integration kata_gets::the_prediction_is_recorded_before_the_measurement` |
| `svc-23.3` | split `test`, pre-registered `instrument_version_id`, candidate 1.0, baseline 0.5, delta 0.5, stored measurement matches | `cargo test -p conveyor-actions --test integration kata_measure::a_procedure_change_is_measured_on_the_held_out_split` |
| `svc-23.4` | 403 `approval_required` without a gate; 403 `kata_self_approval` for the kata's own or a non-human decision; a different human's decision adopts | `cargo test -p conveyor-actions --test integration kata_adopt::the_kata_cannot_approve_its_own_adoption` |

Invariant proved: **INV-SVC-3** (tenant scope, kata row under the kata tenant),
**INV-SVC-5** (no second measurement store), **INV-SVC-6** (no adoption without measurement
evidence) and **INV-SVC-7** (the executor never approves its own adoption).

## Source references

- [`capability-model.md`](../capability-model.md) §5.2 and §6 (INV-SVC-1–8).
- [`service-catalogue.md`](../service-catalogue.md) §3.2 and §5 (rules A1, A2, D2, D5, D6).
- `docs/design/data/actions.json`: `kata.*` (14 actions).
- `crates/actions/tests/kata_open.rs`, `kata_gets.rs`, `kata_measure.rs`, `kata_adopt.rs`:
  measurable-open, pre-registration, held-out measurement and adoption tests.
- `crates/actions/tests/kata_revert.rs`, `kata_tenant.rs`, `kata_union.rs`, `kata_topic.rs`: revert
  on measured regression, kata tenant, propagation/close and event-topic tests; `kata_revert`
  proves a regression restores the baseline version.
- `crates/api/tests/kata_role.rs`: `kata_executor` is a machine-only tenant-admin role.
