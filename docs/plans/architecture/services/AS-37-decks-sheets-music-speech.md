---
document: architecture/services/AS-37-decks-sheets-music-speech
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: M5T
---

# AS-37 — Decks, sheets, music and speech

Layer: application · Capability: **C-12** Content production · Business service: **BS-12** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Catalogue status.** Delivered service id in `service-catalogue.md` §3.1 (44 delivered, 0
> deferred in §3.2); its `decks.*` (4),
> `sheets.*` (2), `music.*` (7) and `speech.*` (1) families are served in
> `docs/design/data/actions.json` (version 1), and the acceptance tests named below exist in
> `crates/actions/tests/`. Delivery project: M5T.

## Action family

| Action | Effect |
|---|---|
| `decks.render`, `decks.slide_preview`, `decks.templates`, `decks.animate` | render, preview, template catalogue and animated deck |
| `sheets.export`, `sheets.import` | XLSX workbook export and import |
| `music.upload`, `music.register`, `music.update`, `music.delete`, `music.list`, `music.content`, `music.attach` | tenant music library and attach to a run |
| `speech.voices` | the Qwen3-TTS speaker catalogue read |

## User story

As a **content tool operator (M5T accountable seat)**, I want **decks, sheets, music and speech
voices to render, export and register as tenant-scoped artefacts**, so that **each content format
is produced through one declared action family with no cross-tenant access**.

## Gherkin acceptance

```gherkin
Feature: Decks, sheets, music and speech
  # source: capability-model.md §5.3 (AS-37); action families decks.*, sheets.*, music.*, speech.*

  @verify=svc-37.1
  Scenario: an animated deck renders clips per slide and degrades a failed clip to a still
    Given a deck and a motion specification with slide durations
    When decks.animate is invoked
    Then one media.produce_video clip is stored per slide and assembled into one video document
    And a failed clip degrades to a still named in degraded_slides while the video is still produced

  @verify=svc-37.2
  Scenario: a workbook export imports and re-exports to the same bytes
    Given a workbook matrix
    When sheets.export then sheets.import are invoked
    Then an inline export returns XLSX bytes with its sha256 and re-export reproduces the same bytes
    And export as document stores one document row and one object

  @verify=svc-37.3
  Scenario: a music track needs an attestation and is tenant scoped
    Given a stored audio document and a non-empty attestation
    When music.register is invoked
    Then one tenant-scoped track row is written naming the document, attestation and acting user
    And an empty attestation is a 422 write-nothing and another tenant's attach is a 404 not_found

  @verify=svc-37.4
  Scenario: the speech voices read returns one catalogue with a closed input schema
    Given the Qwen3-TTS speaker catalogue
    When speech.voices is invoked
    Then nine speakers are returned with exactly one default and each carries its BCP-47 language code
    And an undeclared input member is refused because the schema is closed
```

## Verification

| @verify | Verify |
|---|---|
| `svc-37.1` | `cargo test -p conveyor-actions --test integration deck_animate` |
| `svc-37.2` | `cargo test -p conveyor-actions --test integration sheets` |
| `svc-37.3` | `cargo test -p conveyor-actions --test integration music_library` |
| `svc-37.4` | `cargo test -p conveyor-actions --test integration speech_voices` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | decks, sheets, music and speech own their rows and renderers; documents, runs and storage are joined by id without editing those services |
| **Negotiable** | the outcome (tenant-scoped deck, sheet, music and voice artefacts) is fixed; per-format options settle at delivery |
| **Valuable** | realises C-12's tool-estate formats (BS-12) and carries M5T's content tool catalogue |
| **Estimable** | 14 actions across the four families are in `docs/design/data/actions.json`; `crates/actions/tests/deck_animate.rs`, `sheets.rs`, `music_library.rs` and `speech_voices.rs` already exist |
| **Small** | four small families, one service document, one issue |
| **Testable** | four scenarios, each with an existing integration module |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-37.1` | one clip per slide and assembled video; failed clip degraded to still named in `degraded_slides` | `cargo test -p conveyor-actions --test integration deck_animate` |
| `svc-37.2` | XLSX export/import round-trip with equal sha256; document export stores one row and object | `cargo test -p conveyor-actions --test integration sheets` |
| `svc-37.3` | track row with document, attestation and actor; empty attestation 422; cross-tenant 404 | `cargo test -p conveyor-actions --test integration music_library` |
| `svc-37.4` | nine speakers, one default `aiden`, BCP-47 codes; closed input schema refuses unknown member | `cargo test -p conveyor-actions --test integration speech_voices` |

Invariant proved: **INV-SVC-3** (tenant scope), **INV-SVC-2** (typed actions only),
**INV-SVC-4** (fail closed without an attestation) and **INV-SVC-1** (produced bytes hashed).

## Sources

- [`capability-model.md`](../capability-model.md) §5.3 (AS-37), §6
- [`service-catalogue.md`](../service-catalogue.md) §3.1 (delivered service id AS-37; §3.2 defers 0)
- `docs/design/data/actions.json` (4 `decks.*`, 2 `sheets.*`, 7 `music.*`, 1 `speech.*` actions)
- `crates/actions/tests/deck_animate.rs`, `sheets.rs`, `music_library.rs`, `speech_voices.rs`
