---
document: architecture/services/AS-34-production
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: M5A, M5T
---

# AS-34 — Production

Layer: application · Capability: **C-12** Content production · Business service: **BS-12** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Catalogue status.** Delivered service id in `service-catalogue.md` §3.1 (44 delivered, 0
> deferred in §3.2); its `produce.*`
> family (22 actions) is served in `docs/design/data/actions.json` (version 1), and the acceptance
> tests named below exist in `crates/actions/tests/`. Delivery projects: M5A, M5T.

## Action family

| Action | Effect |
|---|---|
| `produce.blueprints`, `produce.run`, `produce.brief`, `produce.script`, `produce.storyboard` | load blueprints, start a blueprint run and author the brief and script |
| `produce.scene_plan`, `produce.film_plan`, `produce.film_storyboard`, `produce.film_timeline`, `produce.walkthrough` | scene and film planning |
| `produce.deck`, `produce.still`, `produce.speech`, `produce.vo_pack`, `produce.demo_film` | content artefacts: deck, still, speech, voice-over pack and demo film |
| `produce.render`, `produce.asset`, `produce.redesign`, `produce.qc`, `produce.deliver` | render, asset, redesign, QC gate and delivery |
| `produce.package`, `produce.publish_youtube` | production package with manifest and scan; YouTube publication |

## User story

As a **content producer (M5A/M5T accountable seat)**, I want **a committed production blueprint to
run as a published workflow that produces stills, decks, speech and a verified package**, so that
**every content output is a phase-ordered run with QC evidence and a hashed package**.

## Gherkin acceptance

```gherkin
Feature: Production
  # source: capability-model.md §5.3 (AS-34); action family produce.*

  @verify=svc-34.1
  Scenario: a blueprint starts a run whose steps follow the blueprint
    Given a project and a committed blueprint with all phase inputs
    When produce.run is invoked for the blueprint
    Then one published workflow and one running run are created in blueprint order
    And an unknown blueprint or missing phase input is a 422 that writes no run

  @verify=svc-34.2
  Scenario: a QC fail verdict fails the step and the run
    Given a completed probe job below the required duration floor
    When the QC gate step runs in a production procedure
    Then produce.qc records a fail verdict with the finding duration_below_min
    And the run fails without reaching the delivery step

  @verify=svc-34.3
  Scenario: a drifted or secret-bearing package is refused
    Given a package input with file map, selector totals and readiness reasons
    When produce.package is invoked with a drifted count or a secret in a document
    Then the call is refused with a typed 422 naming the field or scan finding
    And no manifest, package document or archive is written

  @verify=svc-34.4
  Scenario: a still enqueues a PNG render and refuses a non-image background
    Given a stored PNG background and a title
    When produce.still is invoked
    Then one media.render_html job is enqueued in PNG format with the composed HTML and background input
    And a non-image background is refused with a 422 and enqueues no job
```

## Verification

| @verify | Verify |
|---|---|
| `svc-34.1` | `cargo test -p conveyor-actions --test integration produce_run` |
| `svc-34.2` | `cargo test -p conveyor-actions --test integration produce_procedures` |
| `svc-34.3` | `cargo test -p conveyor-actions --test integration produce_package` |
| `svc-34.4` | `cargo test -p conveyor-actions --test integration produce_still` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | production owns its blueprints, procedures and package manifest; it composes documents, workflows and media jobs without changing those services |
| **Negotiable** | the outcome (a phase-ordered run with QC evidence and a scanned package) is fixed; individual blueprint phases settle at delivery |
| **Valuable** | realises C-12 and BS-12's produced artefact plus content hash |
| **Estimable** | 22 `produce.*` actions are in `docs/design/data/actions.json`; `crates/actions/tests/produce_run.rs`, `produce_procedures.rs`, `produce_package.rs` and `produce_still.rs` already exist |
| **Small** | one action family, one service document, one issue |
| **Testable** | four scenarios, each with an existing integration module |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-34.1` | one published workflow, one run, blueprint-ordered steps; typed 422 refusals write no run | `cargo test -p conveyor-actions --test integration produce_run` |
| `svc-34.2` | fail verdict `duration_below_min`, failed run, delivery skipped | `cargo test -p conveyor-actions --test integration produce_procedures` |
| `svc-34.3` | 422 with named field/finding; no document or archive written | `cargo test -p conveyor-actions --test integration produce_package` |
| `svc-34.4` | one `media.render_html` PNG job with background input; non-image background 422 with no job | `cargo test -p conveyor-actions --test integration produce_still` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-6** (no completion without
evidence) and **INV-SVC-1** (produced artefacts joined by id and content hash).

## Sources

- [`capability-model.md`](../capability-model.md) §5.3 (AS-34), §6
- [`service-catalogue.md`](../service-catalogue.md) §3.1 (delivered service id AS-34; §3.2 defers 0)
- `docs/design/data/actions.json` (22 `produce.*` actions)
- `crates/actions/tests/produce_run.rs`, `produce_procedures.rs`, `produce_package.rs`,
  `produce_still.rs`
