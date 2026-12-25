---
document: architecture/services/AS-38-analysis
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: M5B
---

# AS-38 — Analysis

Layer: application · Capability: **C-13** Content analysis · Business service: **BS-13** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Catalogue status.** Delivered service id in `service-catalogue.md` §3.1 (44 delivered, 0
> deferred in §3.2); its `analyse.*`
> family (18 actions) is served in `docs/design/data/actions.json` (version 1), and the acceptance
> tests named below exist in `crates/actions/tests/`. Delivery project: M5B.

## Action family

| Action | Effect |
|---|---|
| `analyse.site`, `analyse.brand`, `analyse.brand_extract`, `analyse.content`, `analyse.app`, `analyse.assess`, `analyse.report`, `analyse.icp`, `analyse.design_tokens` | page and content analysis producing typed reports |
| `analyse.compare`, `analyse.fixes_rank`, `analyse.report_pdf` | compare stored analyses, rank fixes and export a PDF report |
| `analyse.inspect`, `analyse.environment`, `analyse.video`, `analyse.extract_frames` | site inspection, environment probe, video and frame analysis |
| `analyse.ocr`, `analyse.vision` | OCR and vision reads over stored documents |

## User story

As a **content analyst (M5B accountable seat)**, I want **stored pages, videos and environments to
be analysed, compared and reported as typed evidence**, so that **an analysis result is
retrievable evidence for a gate, not a score of our process**.

## Gherkin acceptance

```gherkin
Feature: Analysis
  # source: capability-model.md §5.3 (AS-38); action family analyse.*

  @verify=svc-38.1
  Scenario: page-reading analysis runs on stored evidence and writes no row
    Given a stored active page document in a tenant
    When the page-reading analyse actions such as analyse.site and analyse.assess are invoked
    Then each returns a typed report and writes no job row
    And another tenant's document id is refused with a 404

  @verify=svc-38.2
  Scenario: two stored analyses compare and incomparable ids are refused
    Given two stored analyses of the same kind
    When analyse.compare is invoked on their ids
    Then shared dimensions and findings are diffed with score deltas
    And an unknown id is a 404 not_found and differing kinds a 409, writing nothing

  @verify=svc-38.3
  Scenario: a stored critique exports a PDF and an unknown id writes nothing
    Given a stored critique analysis
    When analyse.report_pdf is invoked for its id
    Then a PDF returned with its base64, byte count and sha256 has one page per report section
    And an unknown analysis id is a 404 not_found writing nothing

  @verify=svc-38.4
  Scenario: the website_review scan runs on stored evidence and refuses an unknown stage action
    Given the committed website_review blueprint and a stored page
    When the scan runs through produce.run
    Then its capture, analyse, slide plan, slides, report and store phases complete and findings are stored
    And a stage action missing from the registry is refused with a 422 before dispatch writes a row
```

## Verification

| @verify | Verify |
|---|---|
| `svc-38.1` | `cargo test -p conveyor-actions --test integration analyse_actions` |
| `svc-38.2` | `cargo test -p conveyor-actions --test integration analyse_actions` |
| `svc-38.3` | `cargo test -p conveyor-actions --test integration analyse_actions` |
| `svc-38.4` | `cargo test -p conveyor-actions --test integration analysis_scan_run` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | analysis owns its read-only reports and comparison; it reads stored documents, media and knowledge by pinned id and writes no analysis table |
| **Negotiable** | the outcome (a typed report retrieved as gate evidence) is fixed; rubric categories and report layout settle at delivery |
| **Valuable** | realises C-13 and BS-13's evidence-for-a-gate contract |
| **Estimable** | 18 `analyse.*` actions are in `docs/design/data/actions.json`; `crates/actions/tests/analyse_actions.rs` and `analysis_scan_run.rs` already exist |
| **Small** | one action family, one service document, one issue |
| **Testable** | four scenarios, with existing integration modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-38.1` | typed report per page-reading verb, no job written, cross-tenant 404 | `cargo test -p conveyor-actions --test integration analyse_actions` |
| `svc-38.2` | shared-dimension deltas and finding counts; unknown 404, different kinds 409, nothing written | `cargo test -p conveyor-actions --test integration analyse_actions` |
| `svc-38.3` | PDF bytes with page count, byte count and sha256; unknown id 404 writes nothing | `cargo test -p conveyor-actions --test integration analyse_actions` |
| `svc-38.4` | scan phases complete with stored findings; missing stage action 422 before dispatch | `cargo test -p conveyor-actions --test integration analysis_scan_run` |

Invariant proved: **INV-SVC-2** (typed actions only), **INV-SVC-3** (tenant scope),
**INV-SVC-4** (fail closed on an unknown stage action) and **INV-SVC-6** (the report is
retrievable evidence).

## Sources

- [`capability-model.md`](../capability-model.md) §5.3 (AS-38), §6
- [`service-catalogue.md`](../service-catalogue.md) §3.1 (delivered service id AS-38; §3.2 defers 0)
- `docs/design/data/actions.json` (18 `analyse.*` actions)
- `crates/actions/tests/analyse_actions.rs`, `analysis_scan_run.rs`
