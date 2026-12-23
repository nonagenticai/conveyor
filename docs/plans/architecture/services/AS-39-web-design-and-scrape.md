---
document: architecture/services/AS-39-web-design-and-scrape
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: M5C, W1
---

# AS-39 — Web design and scrape

Layer: application · Capability: **C-14** Website review and redesign · Business service:
**BS-14** · Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Catalogue status.** Delivered service id in `service-catalogue.md` §3.1 (44 delivered, 0
> deferred in §3.2); its `webdesign.*`
> (2 actions) and `webscraper.*` (2 actions) families are served in
> `docs/design/data/actions.json` (version 1), and the acceptance tests named below exist in
> `crates/actions/tests/`. Delivery projects: M5C, W1.

## Action family

| Action | Effect |
|---|---|
| `webdesign.redesign`, `webdesign.refine` | produce a new HTML redesign or refinement document from a stored page |
| `webscraper.scrape_url`, `webscraper.scrape_bulk` | fetch one URL or a list through the declared scraper endpoints |

## User story

As a **website reviewer (M5C/W1 accountable seat)**, I want **a stored page to produce a redesign
or refinement HTML document and the scraper to fetch pages through declared endpoints**, so that
**website review produces a new governed document while the runtime stays external**.

## Gherkin acceptance

```gherkin
Feature: Web design and scrape
  # source: capability-model.md §5.3 (AS-39); action families webdesign.*, webscraper.*

  @verify=svc-39.1
  Scenario: a redesign stores a new HTML document
    Given a stored text/html source page
    When webdesign.redesign is invoked with a brief
    Then a new text/html document is stored with the model's HTML and a positive byte count
    And the new document is readable through documents.get and documents.download

  @verify=svc-39.2
  Scenario: an unusable redesign answer is refused
    Given a stored source page
    When webdesign.redesign receives an answer with no html, carrying script or malformed JSON
    Then each answer is refused with a 422 naming html-invalid

  @verify=svc-39.3
  Scenario: scraper actions reach their declared paths and refuse unknown fields
    Given the configured webscraper destination
    When webscraper.scrape_url and webscraper.scrape_bulk are invoked
    Then the calls reach /api/scrape/url and /api/scrape/bulk once each
    And an unknown field is refused with a 422 before any backend call

  @verify=svc-39.4
  Scenario: an unset scraper destination is a typed refusal
    Given no webscraper destination is configured
    When webscraper.scrape_url is invoked
    Then the call fails with a 503 action-service-unconfigured
    And no HTTP call leaves the process
```

## Verification

| @verify | Verify |
|---|---|
| `svc-39.1` | `cargo test -p conveyor-actions --test integration webdesign` |
| `svc-39.2` | `cargo test -p conveyor-actions --test integration webdesign` |
| `svc-39.3` | `cargo test -p conveyor-actions --test integration research_tools` |
| `svc-39.4` | `cargo test -p conveyor-actions --test integration research_tools` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | web design produces a new document and the scraper calls an external destination; the runtime stays external (R-E02) and no source page is edited |
| **Negotiable** | the outcome (a new redesign document and declared scrape paths) is fixed; brief and feedback fields settle at delivery |
| **Valuable** | realises C-14 and BS-14's redesign-produced and runtime-external boundary |
| **Estimable** | 4 actions are in `docs/design/data/actions.json`; `crates/actions/tests/webdesign.rs` and `research_tools.rs` already exist |
| **Small** | two small families, one service document, one issue |
| **Testable** | four scenarios, all with existing integration modules |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-39.1` | new text/html document with title and bytes; readable by get and download | `cargo test -p conveyor-actions --test integration webdesign` |
| `svc-39.2` | 422 `html-invalid` for each unusable answer | `cargo test -p conveyor-actions --test integration webdesign` |
| `svc-39.3` | declared paths hit once each; unknown field 422 with zero backend hits | `cargo test -p conveyor-actions --test integration research_tools` |
| `svc-39.4` | 503 `action-service-unconfigured`; zero backend hits | `cargo test -p conveyor-actions --test integration research_tools` |

Invariant proved: **INV-SVC-4** (fail closed on unset configuration), **INV-SVC-2** (typed
actions only) and **INV-SVC-1** (the redesign is a new document joined by id; source untouched).

## Sources

- [`capability-model.md`](../capability-model.md) §5.3 (AS-39), §6
- [`service-catalogue.md`](../service-catalogue.md) §3.1 (delivered service id AS-39; §3.2 defers 0)
- `docs/design/data/actions.json` (2 `webdesign.*`, 2 `webscraper.*` actions)
- `crates/actions/tests/webdesign.rs`, `research_tools.rs`
