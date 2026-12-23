---
document: architecture/services/AS-35-media-and-studio
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: M5V, ASSET
---

# AS-35 — Media and studio

Layer: application · Capability: **C-12** Content production · Business service: **BS-12** ·
Provider: `apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Catalogue status.** Delivered service id in `service-catalogue.md` §3.1 (44 delivered, 0
> deferred in §3.2); its `media.*` (29
> actions) and `studio.*` (24 actions) families are served in `docs/design/data/actions.json`
> (version 1), and the acceptance tests named below exist in `crates/actions/tests/`. Delivery
> projects: M5V, ASSET.

## Action family

| Action | Effect |
|---|---|
| `media.analyze_audio`, `media.analyze_video`, `media.capabilities`, `media.captions`, `media.export_captions`, `media.ocr`, `media.transcribe` | media reads, captions and transcription |
| `media.compile_video`, `media.concat_audio`, `media.mux_video`, `media.probe_video`, `media.produce_video`, `media.render_html`, `media.render_segment`, `media.render_timeline`, `media.thumbnail`, `media.capture_static_insert`, `media.render_static_insert` | render, probe, compile and mux jobs |
| `media.generate_image`, `media.generate_svg`, `media.generate_video`, `media.generate_deck`, `media.prepare_image`, `media.jeveration_text_to_image` | generated media artefacts |
| `media.inspect_app`, `media.record_browser`, `media.run_gherkin`, `media.verify_recording`, `media.verify_selectors` | browser inspection, recording and verification |
| `studio.project_create`, `studio.project_get`, `studio.media_import`, `studio.media_list`, `studio.media_generate` | studio project and media bin |
| `studio.timeline_create`, `studio.timeline_get`, `studio.timeline_apply`, `studio.timeline_restore`, `studio.timeline_revert`, `studio.timeline_revisions` | revisioned timeline editing and history |
| `studio.clip_regenerate`, `studio.clip_renarrate`, `studio.clip_voiceover`, `studio.caption_transcribe`, `studio.caption_update` | clip and caption operations |
| `studio.propose`, `studio.proposal_decide`, `studio.presence_report`, `studio.presence_list` | proposals, presence and collaboration |
| `studio.preview_render`, `studio.render_start`, `studio.render_status`, `studio.render_finalize` | preview and final render lifecycle |

## User story

As a **video editor (M5V accountable seat)**, I want **media jobs and a revisioned studio timeline
to import, probe, caption, edit and render tenant-scoped media**, so that **media production and
editing share one durable studio without leaking across tenants**.

## Gherkin acceptance

```gherkin
Feature: Media and studio
  # source: capability-model.md §5.3 (AS-35); action families media.*, studio.*

  @verify=svc-35.1
  Scenario: captions map transcript segments to shot-local cues
    Given a stored audio document, shot windows and the tenant ASR destination
    When media.captions is invoked for SRT or VTT output
    Then the transcript segments become shot-local cues and an export document is stored
    And a transcript with no segment text is refused with a 422 and writes no document

  @verify=svc-35.2
  Scenario: inspect_app enqueues one browser job and refuses bad input
    Given an absolute http or https application URL
    When media.inspect_app is invoked with a page budget
    Then one browser job is enqueued carrying the URL and budget and declaring the screenshot archive
    And an unknown member or non-http URL is refused with a 422 and enqueues no job

  @verify=svc-35.3
  Scenario: a video project opens with one revision-1 timeline and is tenant isolated
    Given a board lane and a project name
    When studio.project_create is invoked
    Then one video_project card and one revision-1 studio.timeline/1 document are written
    And a second timeline create is a 409 timeline_exists and another tenant reads neither row

  @verify=svc-35.4
  Scenario: timeline edits write revisions and refuse stale or locked patches
    Given a revisioned studio timeline with media clips
    When studio.timeline_apply applies a multi-track patch at the expected version
    Then one new revision is written and undo and redo reproduce exact bodies
    And a stale version, locked track or failed test is refused writing nothing
```

## Verification

| @verify | Verify |
|---|---|
| `svc-35.1` | `cargo test -p conveyor-actions --test integration media_captions` |
| `svc-35.2` | `cargo test -p conveyor-actions --test integration media_inspect` |
| `svc-35.3` | `cargo test -p conveyor-actions --test integration studio_media` |
| `svc-35.4` | `cargo test -p conveyor-actions --test integration studio_timeline` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the media executor actions and the studio timeline rows are owned here; document bytes and storage stay AS-36/TS-02 references |
| **Negotiable** | the outcome (tenant-scoped media jobs and a revisioned timeline) is fixed; editor UI and render settings settle at delivery |
| **Valuable** | realises C-12's media and studio half (BS-12) and carries M5V's multi-track editor |
| **Estimable** | 29 `media.*` and 24 `studio.*` actions are in `docs/design/data/actions.json`; `crates/actions/tests/media_captions.rs`, `media_inspect.rs`, `studio_media.rs` and `studio_timeline.rs` already exist |
| **Small** | two action families, one service document, one issue |
| **Testable** | four scenarios, each with an existing integration module |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-35.1` | shot-local cues and SRT/VTT export; empty transcript 422 writes nothing | `cargo test -p conveyor-actions --test integration media_captions` |
| `svc-35.2` | one `media.inspect_app` job with URL, budget and screenshots output; bad input 422 enqueues nothing | `cargo test -p conveyor-actions --test integration media_inspect` |
| `svc-35.3` | one video_project card and revision-1 timeline; second timeline 409; cross-tenant 404 | `cargo test -p conveyor-actions --test integration studio_media` |
| `svc-35.4` | one revision per patch, undo/redo exact body; stale/locked/failed test refused with no write | `cargo test -p conveyor-actions --test integration studio_timeline` |

Invariant proved: **INV-SVC-3** (tenant scope), **INV-SVC-2** (typed actions only) and
**INV-SVC-1** (revisioned documents joined by pinned id).

## Sources

- [`capability-model.md`](../capability-model.md) §5.3 (AS-35), §6
- [`service-catalogue.md`](../service-catalogue.md) §3.1 (delivered service id AS-35; §3.2 defers 0)
- `docs/design/data/actions.json` (29 `media.*`, 24 `studio.*` actions)
- `crates/actions/tests/media_captions.rs`, `media_inspect.rs`, `studio_media.rs`,
  `studio_timeline.rs`
