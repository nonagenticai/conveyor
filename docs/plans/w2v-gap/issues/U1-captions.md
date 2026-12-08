## Goal

After this lands, a run's per-shot or transcribed text can become a timed caption document, be
exported as SRT/VTT, and be rendered or burned into the video produced by `media.compile_video`,
so a conveyor-produced video is captioned end to end.

## Plan / audit source

- `docs/plans/08-W2V-GAP-REGISTER.md` (to create), row **U1 — captions/subtitles**.
- Session input `/tmp/w2v-gap-input.md` (measured 2026-12-07), § "Unowned units this artifact set
  must specify", U1, and § "Conveyor coverage" gap 2.
- `docs/plans/05-W2V-ABSORPTION.md` — the absorption frame this unit sits in.

## Programme

| Field | Value |
|---|---|
| Tranche | 15 |
| Brief | pending #1725 |
| ADM phase/plateau | — (no ADM phase change; UI + action additions only) |
| Benefits | enabling — no direct benefit: captions unblock publish/accessibility work measured at the T15 review |

## References

| Kind | Reference | Resolves at |
|---|---|---|
| Spec | `docs/plans/03-DELIVERY.md` § "Issue content contract" | lane/studio-tools@62dd11e2 |
| Plan | `docs/plans/08-W2V-GAP-REGISTER.md` row U1 | to create |
| Plan | `/tmp/w2v-gap-input.md` § U1 (session input, measured 2026-12-07) | measured |
| Code | `apps/media/src/ffmpeg/compile.rs:56` `code::CAPTIONS = "captions_not_supported"` | lane/studio-tools@62dd11e2 |
| Code | `apps/media/src/ffmpeg/compile.rs:224-247` caption/karaoke refusal branches | lane/studio-tools@62dd11e2 |
| Code | `apps/media/src/contract.rs` media action contract | lane/studio-tools@62dd11e2 |
| Code | `apps/media/contract/video_compiler_service/openapi.lock.json` compile request schema | lane/studio-tools@62dd11e2 |
| Code | `apps/web/src/status.rs:147` `media.transcribe` action name (text only) | lane/studio-tools@62dd11e2 |
| Code | `apps/web/src/screens/studio/transcribe.rs` transcript pane | lane/studio-tools@62dd11e2 |
| Registry | `actions.json`, `served-spec.lock.json`, `parity_http_mcp` and the design-pack index (the action-addition mirrors named by the DoD) | to edit |
| Issue | #1804 | open |
| Issue | #1749 | open |
| Test | `apps/media/src/ffmpeg/captions.rs::tests` | to create |
| Test | `apps/media/tests/captions_api.rs` | to create |

## Baseline

- Code baseline: `origin/main@e76813ff05`, measured 2026-12-07; the lane-measured files are cited as `lane/studio-tools@62dd11e2915572eda48955234b52cdb76341f503`.
- Docs: `docs/plans/08-W2V-GAP-REGISTER.md` is to create; the session input `/tmp/w2v-gap-input.md`
  is not a tracked blob and is dated 2026-12-07.

## Current state (measured)

| Part | State | Evidence |
|---|---|---|
| P1 timed caption document | ABSENT | no caption action in `apps/web/src/status.rs`; `media.transcribe` returns text only (`apps/web/src/screens/studio/transcribe.rs`); the ASR host returns text with no word timing (input § gap 2) |
| P2 SRT/VTT export | ABSENT | no export action or route in the action surface; the compile refusal is the only captions mention |
| P3 overlay / burn-in in `media.compile_video` | ABSENT | `apps/media/src/ffmpeg/compile.rs:56` defines `code::CAPTIONS`; `captions_render`/`captions_karaoke` refuse at `:224-247` |
| Per-shot text source | PARTIAL | storyboard panels/scenes are carried by #1804 on its lane; not merged at this baseline, so the text source is not assumed |

## User story

As a tenant producing a narrated video, I want timed captions built from the run's per-shot text and exported or burned in, so that the video is accessible and publishable without depending on word-level ASR timing that the ASR host does not return.

## Parts and acceptance criteria

### P1 — Timed caption document from per-shot or transcribed text

`08-W2V-GAP-REGISTER.md` U1 · input § U1.
Requirement: build a caption document whose cues carry the run's per-shot/per-scene text and shot
boundaries, never invented word timing.

```gherkin
Feature: Timed caption documents from per-shot text

  @verify=P1.1
  Scenario: Per-shot text becomes a timed caption document
    Given a completed run whose shots carry narration text and start/end times
    When the operator requests the timed caption document
    Then the document lists one cue per shot carrying that shot's text and time range
    And no cue claims word-level timing

  @verify=P1.2
  Scenario: A run without per-shot text is refused, not fabricated
    Given a completed run whose shots carry no text
    When the operator requests the timed caption document
    Then the action returns a typed refusal naming the missing text source
    And no empty or invented caption text is written
```

Verify: `apps/media/src/ffmpeg/captions.rs::tests::document_from_shot_text` (to create; run in preflight/CI) — P1.1
Verify: `apps/media/tests/captions_api.rs::missing_shot_text_refused` (to create) — P1.2

### P2 — SRT and VTT export

`08-W2V-GAP-REGISTER.md` U1 · input § U1.
Requirement: export the caption document as valid SRT and WebVTT, byte-stable and timestamp-correct.

```gherkin
Feature: Caption export

  @verify=P2.1
  Scenario: SRT export matches the caption document
    Given a timed caption document with known cues
    When the operator exports it as SRT
    Then the file is valid SRT whose cue order, text and timestamps match the document

  @verify=P2.2
  Scenario: VTT export carries the WebVTT header and cue settings
    Given a timed caption document with known cues
    When the operator exports it as VTT
    Then the file starts with the WebVTT header and every cue timestamp is valid VTT form
```

Verify: `apps/media/tests/captions_api.rs::srt_export_matches_document` (to create) — P2.1
Verify: `apps/media/tests/captions_api.rs::vtt_export_header_and_timestamps` (to create) — P2.2

### P3 — Overlay and burn-in in `media.compile_video`

`08-W2V-GAP-REGISTER.md` U1 · `apps/media/src/ffmpeg/compile.rs:56`.
Requirement: replace the caption refusal with an implemented overlay/burn-in path, or leave the
refusal only for the variants this unit does not implement.

```gherkin
Feature: Caption burn-in during compile

  @verify=P3.1
  Scenario: A run with captions compiles with burned-in text
    Given a run with a timed caption document and a caption render request
    When media.compile_video compiles the video
    Then the output video carries the caption text at the document's cue times
    And the action no longer returns captions_not_supported for that variant

  @verify=P3.2
  Scenario: A compile without captions is unchanged
    Given a run with no caption document
    When media.compile_video compiles the video
    Then the output is the same video the baseline compiler produces
    And the caption parameters are rejected with a typed reason, not silently ignored
```

Verify: `apps/media/src/ffmpeg/compile.rs::caption_tests::burns_in_cues` (to create) — P3.1
Verify: `apps/media/src/ffmpeg/compile.rs::caption_tests::absent_captions_rejected` (to create) — P3.2 (live burn-in probe after merge; deployment-gated)

## Dependencies

| Relation | Issue | Why (source) | State |
|---|---|---|---|
| related | #1804 | storyboard panels/scenes are the viable per-shot text source; no ordering — captions read text the run already has | open |
| related | #1749 | the multi-track editor owns timeline editing; captions must not depend on it and no editor file is touched | open |
| related | #1725 | supplies the governing brief (`pending #1725`) and the produce.* surface; no file overlap | open |
| related | #1802 | authenticated browser recording is a separate capture unit; caption text does not come from it | open |

## Definition of ready

- [ ] **Independent** — lands in a new caption module, the media action contract and its tests; the only cross-unit edges are `related` (#1804, #1749, #1725, #1802), so no file is shared and no ordering applies.
- [ ] **Negotiable** — the outcome (timed document, SRT/VTT, burn-in) is fixed; cue-timing source, storage shape and the burn-in filter are settled at delivery.
- [ ] **Valuable** — removes gap U1 in the W2V gap register: conveyor currently cannot caption a video and the compiler refuses captions at `compile.rs:56`.
- [ ] **Estimable** — baseline `lane/studio-tools@62dd11e2` (2026-12-07); files named: `apps/media/src/ffmpeg/compile.rs`, `apps/media/src/contract.rs`, `apps/web/src/status.rs`, plus a caption module and tests to create.
- [ ] **Small** — one captions capability in three sequenced parts and six scenarios; one new action (`media.captions`) plus compile-request fields.
- [ ] **Testable** — six scenarios `@verify=P1.1`–`P3.2`; each names a test at a `to create` path or a live burn-in probe, and every part carries a `Verify:` line.
- [ ] Baseline named and the plan/audit source recorded (gap register to create; input dated).
- [ ] Every spec/plan/code/test reference resolves at its ref; every `#N` resolves open.
- [ ] Dependencies complete, typed and cited; no `Blocker:` line because nothing blocks start.
- [ ] One-PR scope; file-disjoint from the editor (#1749), recording (#1802) and storyboard (#1804) units.
- [ ] Scope corrections applied (no old-system shutdown/parity, no 348-flow retirement, no old-ledger import, no 218-item parity).

## Definition of done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| `@verify=P1.1` | to fill | `apps/media/src/ffmpeg/captions.rs::tests::document_from_shot_text` |
| `@verify=P1.2` | to fill | `apps/media/tests/captions_api.rs::missing_shot_text_refused` |
| `@verify=P2.1` | to fill | `apps/media/tests/captions_api.rs::srt_export_matches_document` |
| `@verify=P2.2` | to fill | `apps/media/tests/captions_api.rs::vtt_export_header_and_timestamps` |
| `@verify=P3.1` | to fill | `apps/media/src/ffmpeg/compile.rs::caption_tests::burns_in_cues` |
| `@verify=P3.2` | to fill | `apps/media/src/ffmpeg/compile.rs::caption_tests::absent_captions_rejected` |

- [ ] Every scenario passes at the PR head; this table carries one row per scenario.
- [ ] Repo gate green at the exact head (`preflight.yml` compile/lint; the PR's `ci-public` final).
- [ ] Tests added per part; none skipped.
- [ ] Action addition mirrors updated and run locally: `actions.json`, `served-spec.lock.json`,
      `parity_http_mcp`, the design-pack index — named in the acceptance before the PR.
- [ ] Live burn-in recorded after deployment; every CARRIED-BY part re-checked on merged main.
- [ ] One PR `Closes #N` merged; issue closed; branch deleted.

## Out of scope

- The multi-track timeline editor (trim/split/ripple/undo) — owned by #1749.
- Authenticated browser recording — owned by #1802.
- Estate internals of produce.* and provider slots — #1725.
- Timecoded annotations on run stages (separate unit) and app-review capture.
- Old-system shutdown/parity, 348-flow retirement, old-ledger import, 218-item parity.

## Deployment prerequisite

Yes for the live burn-in scenario only (P3.2's live probe and P3.1's rendered output); construction
and the unit tests are not blocked. Deployment evidence is recorded at close.

## Open questions

| # | Question | Owner | Default |
|---|---|---|---|
| 1 | Default cue-timing source: storyboard shot boundaries or a future word-timed ASR? | product | shot boundaries (ASR returns text only) |
| 2 | Are exports document bytes stored like `media.transcribe`, or generated on demand? | delivery | document bytes, same storage path as the transcript |
| 3 | Which burn-in variant lands first: overlay track or hard burn? | delivery | overlay track, hard burn as the second variant |

## Evidence at completion

| Scenario | Command / test | Result | SHA |
|---|---|---|---|
| `@verify=P1.1` | `apps/media/src/ffmpeg/captions.rs::tests::document_from_shot_text` | to fill | to fill |
| `@verify=P1.2` | `apps/media/tests/captions_api.rs::missing_shot_text_refused` | to fill | to fill |
| `@verify=P2.1` | `apps/media/tests/captions_api.rs::srt_export_matches_document` | to fill | to fill |
| `@verify=P2.2` | `apps/media/tests/captions_api.rs::vtt_export_header_and_timestamps` | to fill | to fill |
| `@verify=P3.1` | `apps/media/src/ffmpeg/compile.rs::caption_tests::burns_in_cues` | to fill | to fill |
| `@verify=P3.2` | compiled-video probe after deployment | to fill | to fill |
