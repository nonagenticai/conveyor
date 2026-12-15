# Demo-film work package — multi-session plan (issue #2711)

**Work package issue:** #2711 · **Branch:** `issue/2711-demo-film` · **Worktree:**
`.worktrees/issue-2711` · **One PR** closing #2711, #2438 and the ten demo-package follow-ups
(#2738, #2739, #2740, #2742, #2743, #2744, #2745, #2746, #2747, #2748).

This file is self-contained: a fresh session or agent reads this plus
[`STATUS.md`](STATUS.md) and starts on the next unblocked slice without re-deriving the plan.
The source finding report is [`REPORT-2026-12-15.md`](REPORT-2026-12-15.md).

## Context

The 2026-12-15 OpenPlanner demo recording exposed eight conveyor gaps (report §2): no interactive
`media.record_browser` steps/marks, no composer mixing animated slides + recorded chapters +
narration + captions, no standalone screenshot deck, no language-aware or supplied-audio
narration, no role/text/label locators or session reuse in `media.run_gherkin`, no TOTP login or
trim of idle waits, no HTTP-poll or `wait_until` steps, and no `/version`/capability discovery.
The owner wants all of it delivered over multiple Claude Code sessions and agents, on one branch,
one worktree and one PR, plus improved Dutch TTS narration quality (companion U9).

## Ground truth (baseline `origin/main@7761b2b79e`, measured 2026-12-15)

- The shared root checkout may be stale; always work from this worktree and re-measure with
  `git show origin/main:<path>` when citing a fact.
- **Delivery contract** (`docs/plans/03-DELIVERY.md`): one issue = one branch = one PR. Work
  package issues absorb 2–10 units as checklist items; the PR body's first `Closes #N` is #2711
  and it also carries `Closes #2438`. Every issue `@verify` id must resolve to a test in a file
  the PR changes that literally tags `@verify=<id>` and passes (`scripts/ci/pr_contract.py`,
  `scenario-attest`).
- **Hooks:** never `git commit` in the shared root; PR head must match `issue/<n>-<slug>` and the
  body must carry `Closes #<n>`.
- **Compile rule:** no bare local `cargo` (hook `block-local-cargo.py`). Push the branch and read
  `preflight.yml` once, bounded ≤10 min. The full local gate
  (`~/.claude/scripts/conveyor-pr-gate.sh 2711`, which uses `cargo-guard.py` and the shared
  `target/claude`) runs once at final integration, never two suites at once on this box.
- **Action/schema mirrors** (after any action addition or input/output schema change):
  `crates/actions/tests/registry.rs` EXPECTED/lengths, `crates/actions/tests/parity_http_mcp.rs`
  via `bash scripts/ci/tests/registry_gen.sh --write`, `crates/api/src/lib.rs` action-count
  literal, `docs/design/data/actions.json`, `served-spec.lock.json` (`--print-openapi
  --write-lock`), `docs/SPEC_V2.md` §10.4 action table, `crates/actions/tests/schema_contract.rs`,
  walk census (`python3 scripts/build-walk-coverage.py --freeze`), `docs/evidence/walk-exemptions.json`
  and the pinned literals in `scripts/ci/tests/walk_coverage.sh` / `walk_grounding.sh`, plus
  `python3 scripts/check-registry-invariants.py` at a committed HEAD. The INT slice owns these;
  do not hand-merge them per slice.
- **Docs:** new tracked `docs/**/*.md` must pass `bash scripts/ci/no-private-refs.sh` (no
  private hostnames, tailnet IPs, estate node names, home-directory paths); design-pack pages are generated build
  output (gitignored) and `check-docs` runs in the gate.
- **Related work already on main:** overlay tracks + still clips (#2514), caption burn-in (#2587),
  `speech.voices`, `decks.animate` (`NarrationIn{audio_document}`), studio timeline/render,
  `media.render_timeline`/`mux_video`, `produce.walkthrough`.
- **Related issues:** #2438 absorbed into P1 (Closes in PR); #1923 claimed, consumes `gherkin.rs`;
  #2475/#2476 merged; #2478/#2479/#2480/#2482 ready and own M5T blueprint phase params — check
  live branches before editing `crates/produce/blueprints/*.json`.

## Slices at a glance

| Slice | Scope | Owned files (exclusive) | Deps | Wave | `@verify` ids |
|---|---|---|---|---|---|
| U1 | `record_browser` interactive steps, marks, MP4 quality, #2438 capture options; shared step/locator engine | `apps/media/src/browser/record.rs`, new `apps/media/src/browser/steps.rs`, `apps/media/tests/browser_record.rs` (to create), `crates/actions/src/media.rs` (`RecordBrowserIn`, `capabilities()`, `declared_outputs`), `crates/actions/tests/{browser_auth,walkthrough_chain,media_runner_payload}.rs`, `apps/media/src/contract.rs` + `contract/*/capabilities.txt` if kinds change | — | 1 | DF-U1.1–U1.4 |
| U3 | Standalone deck from screenshot documents with notes + animations (pptx/pdf) | `crates/actions/src/deck.rs`, `crates/deck/src/lib.rs`, `crates/actions/tests/{generate_deck,deck_render_base,decks_templates_preview}.rs` | — | 1 | DF-U3.1–U3.2 |
| U4 | Language/voice discovery, `produce.speech` `language` + `voice_language_unsupported`, supplied `audio_document` narration, docs | `crates/actions/src/integrations/audio.rs`, `crates/actions/src/produce/speech_voices.rs`, `crates/produce/src/speech.rs`, `crates/actions/src/produce/walkthrough.rs` (narration block only), `crates/actions/tests/{speech_voices,walkthrough_chain}.rs`, voice-catalogue docs | — | 1 | DF-U4.1–U4.2 |
| U8 | `GET /version` (build identity + actions), licence error names app key, README operator token/invocation docs | `crates/api/src/lib.rs`, `crates/api/src/actions.rs`, new `crates/api/src/routes/version.rs`, `crates/actions/src/invoke.rs` (error body), `crates/api/tests/version.rs` (to create), `README.md`/docs | — | 1 | DF-U8.1–U8.2 |
| U2 | `produce.demo_film` composer (slides + clips + stills + narration + captions + marks + deck) | new `crates/actions/src/produce/demo_film.rs`, `crates/actions/src/produce/mod.rs`, `crates/actions/src/deck_animate.rs`, `crates/actions/src/media_mux.rs`, `apps/media/src/ffmpeg/mux.rs`, `crates/actions/src/captions.rs`, `crates/produce/blueprints/demo_video.json`, new `crates/actions/tests/demo_film.rs` | U1, U3, U4 | 2 | DF-U2.1–U2.3 |
| U5 | `run_gherkin` locators (`role=`, `text=`, `label=`, `testid=`), new keywords, session reuse + `login`, optional video/marks | `apps/media/src/browser/gherkin.rs`, `apps/media/src/browser/steps.rs` (locator additions), `crates/actions/src/media.rs` (`RunGherkinIn`), `apps/media/tests/gherkin_refusals.rs`, new gherkin fixture test | U1 | 2 | DF-U5.1–U5.3 |
| U6 | TOTP sealed secret login (no approval gate), optional gate, marks-based trim of idle wait with caption shift | `crates/actions/src/media.rs` (login/OTP), `apps/media/src/browser/record.rs` (login/OTP + marks), `crates/actions/src/produce/demo_film.rs` (trim), `crates/actions/src/produce/walkthrough.rs`, `crates/actions/tests/browser_auth.rs`, new TOTP fixture test | U1, U2 | 3 | DF-U6.1–U6.2 |
| U7 | `poll_http`, `extract_regex`, variable `goto`, `capture_document`, `wait_until` + `run_after` scheduler | `apps/media/src/browser/steps.rs` + new poll module, `crates/actions/src/media.rs` enqueue `run_after` if needed, new `apps/media/tests/steps_poll.rs`, `crates/actions/tests/media_runner_payload.rs` | U1, U5 | 3 | DF-U7.1–U7.2 |
| INT | Mirrors/locks/census, docs build, full gate, DoD evidence, PR body, single PR | generated/mirror files, `docs/plans/demo-film/*` | U1–U8 | 4 | — |
| U9 | Dutch narration quality companion (separate service repo; not in this PR) | `nonagenticai/mlx-inference-server` or a new Dutch TTS service + its launchd unit on the TTS host | U4 contract | parallel | — |

Waves: **W1** U1, U3, U4, U8 → **W2** U2, U5 → **W3** U6, U7 → **W4** INT. U9 runs in parallel
in its own repo.

## Session protocol (read this before touching anything)

1. `cd .worktrees/issue-2711`; `git fetch origin`; ensure `git status` is clean; `git pull --ff-only`.
2. Read `STATUS.md`; pick the first `todo` slice whose dependencies are `done`.
3. Claim it: edit its STATUS row to `claimed` + your session/agent id, commit and push
   (`git commit -s -m "claim: U<k> ..." && git push`; use `~/.claude/scripts/commit-with-retry.sh`
   for non-empty commits if a commit is OOM-killed). Never claim two slices.
4. Edit **only** your slice's owned files. Need another slice's file? Record the need in STATUS and
   stop — do not edit it.
5. Commit often with `Signed-off-by` (`git commit -s`; `Co-Authored-By: Claude Code
   <noreply@anthropic.com>`). Push after coherent milestones; read `preflight.yml` conclusion once
   (bounded ≤10 min, no loops). Update the issue Claim HEAD after pushes.
6. **Done** = every `@verify=DF-U<k>.<n>` test for the slice lives in a file the PR changes, carries
   the literal `@verify=DF-U<k>.<n>` tag, and passes; preflight is green; the STATUS row is `done`
   with commit SHA + test names. Mark the row, commit, push.
7. Parallel sessions/agents: either the orchestrating session dispatches subagents on
   file-disjoint slices and commits for them in order, or a session uses a temporary slice
   worktree off the lane branch (`git worktree add -b slice/2711-<slice> ...`), then
   `git fetch && git merge origin/issue/2711-demo-film` locally and pushes
   `HEAD:issue/2711-demo-film`. Slices never get their own branch on origin beyond a temporary
   one and never a PR. The canonical worktree remains `.worktrees/issue-2711`.
8. Never force-push, never open a PR, never run two build/test suites at once, never edit another
   slice's files.

## Slice briefs

### U1 — interactive recording steps, marks, MP4 quality, #2438 capture options

Acceptance: issue #2711 P1, `@verify=DF-U1.1–U1.4`; tests
`apps/media/tests/browser_record.rs::scripted_steps_record_one_flow`,
`::recording_is_h264_mp4_with_marks`, `::capture_options_and_origins_apply`,
`crates/actions/src/media.rs::an_unknown_record_step_kind_is_refused`.

Reuse: `apps/media/src/browser/cdp.rs` `Session` (`click`, `type_text`, `scroll`, `hover`,
`upload`, `dump_dom`, `screenshot`, `evaluate`, `wait_for`); `record.rs` `Plan::parse` closed-key
refusals (`code::INTERACTION`, `SCROLL`, `SCREENS`, `SESSION_ORIGINS`, `HEADFUL`, `CAPTURE_SCALE`,
`COLOUR_SCHEME`, `SLOW_MO`, `WAIT_SELECTOR`, `TIMEOUT`), `Login`/`Otp`, `record()` (already encodes
mp4 H.264 with fixed `-preset veryfast -crf 23`); `crates/actions/src/media.rs` `RecordBrowserIn`,
`capabilities()`, `declared_outputs`, `invalid(field, detail)`.

Steps: extract a shared `apps/media/src/browser/steps.rs` (step model, selector/locator parser +
resolver, execution loop, marks recording) so U5/U6/U7 extend it instead of editing `record.rs`
internals. Step kinds: `goto`, `click`, `fill`/`type` (delay), `press`, `select`, `scroll`,
`hover`, `wait_for_selector`, `wait_for_text`, `wait_ms`, `screenshot` (named), `mark` (chapter
key), `set_viewport`. Locators: `#id`, `.class`, CSS, and `role=<role>[name="<text>"]`,
`text="<text>"`, `label="<text>"` (resolved via `cdp::Session::evaluate`). Recording: live-time
capture when steps are present (virtual-time path preserved for existing tests), configurable
`fps`/width/height/codec/`crf` with even-dimension validation, marks artefact
`[{key, at_seconds}]` in the result, longer max / per-chapter clips. #2438 P3: `record_clips`,
`clip_dwell_ms`, `scroll_config`, session `origins` (bootstrap page seeding localStorage),
`capture_scale`, `color_scheme`, `headful`, `slow_mo`, `timeout_ms`, `quality_preset`, non-mp4
`output_format`, `webhook_url`, CSP `bypass_csp`/hide-CSS option; kept refusal: inline
`auth_config`/`auth_info` stays `auth_not_supported` without secrets. Advertise the new fields in
`media.capabilities` (or document the chosen shape) and keep `apps/media/src/contract.rs` parity
files in sync if kinds change.

### U3 — standalone deck export with screenshot documents, notes and animations

Acceptance: issue #2711 P3, `@verify=DF-U3.1–U3.2`; tests
`crates/actions/tests/generate_deck.rs::image_slides_embed_documents_and_notes`,
`crates/deck/src/lib.rs::image_slides_keep_animation_metadata`.

Reuse: `crates/deck/src/lib.rs` `Deck`/`Slide::Image{title,image,caption}`/`AnimationMetadata`/
`to_pptx_in`/`to_pdf`; `crates/actions/src/deck.rs` `GenerateDeckSlide` (layouts
title|bullets|notes; `image` refused ~690), `GenerateDeckIn`, `media_generate_deck`, `render_pptx`,
`deck_from`, `notes_content`; documents byte path (`create_from_bytes` in
`crates/actions/src/documents/actions.rs`, `store_artefact` pattern in `walkthrough.rs`).
Extend `GenerateDeckIn`/`GenerateDeckSlide` with image documents, speaker notes on image slides,
optional `animation: AnimationMetadata`, and pdf output stored as a tenant document; validation
must prove slide count, embedded images, notes and animation XML. Schema change ⇒ mirrors at INT.

### U4 — language-aware speech and supplied-audio narration

Acceptance: issue #2711 P4, `@verify=DF-U4.1–U4.2`; tests
`crates/actions/tests/speech_voices.rs::language_selects_a_voice_and_refuses_unsupported`,
`crates/actions/tests/walkthrough_chain.rs::supplied_audio_document_is_muxed`.

Reuse: `crates/actions/src/produce/speech_voices.rs` (`speech.voices`, `VoicesIn`,
`VoicesOut`, pure catalogue in `conveyor_produce::speech`), `crates/actions/src/integrations/audio.rs`
(`SpeechIn`, `speech_input()` closed JSON schema, `speech()` ActionSpec, licence gate in
`invoke.rs`), `crates/actions/src/produce/walkthrough.rs` `NarrationIn` (text/voice/speed),
`crates/actions/src/deck_animate.rs` `NarrationIn{audio_document: Uuid}` (existing pattern),
`apps/media/src/ffmpeg/mux.rs` (AAC 48 kHz stereo already; add resample/normalisation if needed).
Add language codes to voices, a `language` input on `produce.speech` selecting a configured
provider/voice and failing fast `voice_language_unsupported` (e.g. `nl-NL` on kokoro), the
supplied `audio_document` narration alternative, and docs on registering a tenant TTS endpoint
(and the estate Dutch endpoint once U9 lands). External `ActionSpec` constraints: see
`audio.rs`/`transcribe()` upload pattern if a document input needs the engine.

### U8 — `/version`, licence app-key detail and operator docs

Acceptance: issue #2711 P8, `@verify=DF-U8.1–U8.2`; tests
`crates/api/tests/version.rs::version_reports_build_identity_and_actions`,
`crates/actions/tests/media_captions.rs::licence_refusal_names_the_app_key`.

Reuse: `crates/api/src/routes/health.rs` (`health`/`live`/`ready` handlers, public route
pattern), `crates/api/src/lib.rs` (`api_router()`, `ApiDoc`, route tests), `crates/api/src/config.rs`
(`git_sha`, `build_time`, `build_identity`), `crates/actions/src/build.rs` `BuildIdentity`,
`crates/api/src/actions.rs` `manifest()`, `crates/actions/src/invoke.rs` `licence_unconfigured`/
`licence_refused`. Add unauthenticated `GET /version` returning `git_sha`, build time and the
registered action names (+ versions/schemas where available); name the required app key in
licence-refusal detail; document token creation and the HTTP invocation path for a non-internal
action in `README.md`/docs; expose a scoped operator path for `produce.walkthrough`/
`produce.demo_film` (or a concrete workflow trigger example with the `gate` parent).

### U2 — the `produce.demo_film` composer

Acceptance: issue #2711 P2, `@verify=DF-U2.1–U2.3`; tests
`crates/actions/tests/demo_film.rs::slides_and_clips_compose_one_film`,
`::narration_subtitles_and_marks_align`, `::the_deck_is_emitted_and_capabilities_advertise`.

Reuse: `crates/actions/src/produce/walkthrough.rs` (detached handler pattern, `WalkthroughIn`,
`invoke_step`, `store_artefact`, `walkthrough_spec`), `crates/actions/src/deck_animate.rs`
(`DecksAnimateIn`, `compose`, `enqueue_slide`, `assemble`, `mux`), `crates/actions/src/media_mux.rs`
(`MuxVideoIn`), `apps/media/src/ffmpeg/mux.rs` (add soft subtitle stream support),
`crates/actions/src/captions.rs` + `apps/media/src/timeline/` (tick EDL, captions, loudness),
`crates/actions/src/media.rs` (`RenderTimelineIn`, `CompileVideoIn`, `MuxVideoIn`,
`ExportCaptionsIn`, `capabilities()`). Input: ordered `chapters[]` (`slide|clip|still`, source,
seconds, narration `{text, voice, speed, language?, audio_document?}`, animation, transition,
captions, marks, trim), `deck`, `output {width,height,fps,codec,crf}`. Output: document ids for
film, captions (srt/vtt), marks, deck pptx/pdf, chapters, duration. Soft `mov_text` subtitle
stream, aligned marks (stretch factor from narration duration), deck emitted via U3.
`crates/produce/blueprints/demo_video.json`: edit only after confirming #2478/#2479/#2480/#2482
are unclaimed (`git ls-remote --heads origin`); otherwise ship the action and note it.

### U5 — gherkin locator grammar and session reuse

Acceptance: issue #2711 P5, `@verify=DF-U5.1–U5.3`; tests
`apps/media/tests/gherkin_refusals.rs::role_and_text_locators_click_labelled_controls`,
`::ambiguous_and_compound_selectors_are_refused`,
`crates/actions/tests/media_runner_payload.rs::gherkin_session_reuse_and_step_keywords`.

Reuse: `apps/media/src/browser/gherkin.rs` (`Options::parse`, `Feature`/`Scenario`/`Step`,
`Action`, `compile_step`, `assertion_step`, `require_selector`, `parse_selector` (currently only
`#id`/`.class`/`tag`/`[attr=value]`), `selector_matches`, `Browser::next_profile`,
`run_scenario`, `Page`/`Live`), shared `steps.rs` locator engine from U1, `cdp::Session`;
`crates/actions/src/media.rs` `RunGherkinIn` (add session/login/viewport/video fields with
validation). Extend locator grammar (`role=<role>[name="…"]`, `text="…"`, `label="…"`,
`testid=<id>`), one-selector-form rule, stable refusal codes for ambiguous/compound selectors,
keywords `select`, `upload`, `set_viewport`, `wait_for`, one shared browser context per feature
with `Background` login, optional video+marks. Keep all existing grammar tests green (#1923 uses
this file; re-measure before editing).

### U6 — TOTP login and trimming idle waits

Acceptance: issue #2711 P6, `@verify=DF-U6.1–U6.2`; tests
`crates/actions/tests/browser_auth.rs::sealed_totp_login_skips_the_approval_gate`,
`crates/actions/tests/demo_film.rs::trim_between_marks_removes_the_idle_span`.

Reuse: `apps/media/src/browser/record.rs` `Login`/`Otp`/`answer_otp`/`wait_for_otp_document`
(`OTP_PENDING_FILE`), `crates/actions/src/media.rs` `OTP_SECRET_PREFIX`, `OTP_WAIT_MAX_MS`,
`login_otp`, `media_record_browser` (job secret plumbing), `crates/actions/src/produce/walkthrough.rs`
`GateParent`, `open_otp_gate`, `seal_otp_answer`, `wait_for_record`; trim vocabulary in
`apps/media/src/browser/produce.rs` `Edit{trim_start,trim_end}` and the timeline tick model;
U2's composer trim contract. No TOTP exists anywhere yet: add RFC 6238 generation (dependency or
small implementation) from a sealed job/tenant secret at submit time, skipping the approvals gate;
keep the gate for push/SMS; make `gate` optional/documented when no human UI exists; trim between
marks removes the idle span and shifts captions.

### U7 — HTTP polling and scheduled waits

Acceptance: issue #2711 P7, `@verify=DF-U7.1–U7.2`; tests
`apps/media/tests/steps_poll.rs::poll_http_extract_and_capture_document`,
`crates/actions/tests/media_runner_payload.rs::wait_until_sets_run_after_for_the_window`.

Reuse: shared `steps.rs` from U1 and `Action`/`compile_step` in `gherkin.rs`; `record.rs`
`Plan::parse` + `allow_network` gating; `cdp::Session::evaluate`; `crates/store/src/jobs.rs`
`enqueue`/`enqueue_tx` (`run_after`), claim query honours `run_after`; `apps/server/src/worker.rs`
tick; local HTTP fixture pattern (`spawn_server` in `apps/media/tests/browser_e2e.rs`,
`inspect.rs`). Add `poll_http {url, until_jsonpath?, until_text?, interval_ms, timeout_ms}`,
`extract_regex` into variables, variable URL in `goto`, `capture_document` storing response HTML
as a document, and `wait_until=<iso time>` setting `run_after` (mockable clock in tests).

### INT — integration and the single PR (one session, serial)

1. `git fetch origin && git merge origin/main`; resolve generated files by re-running generators.
2. Regenerate all schema mirrors/locks/census listed in Ground truth; run
   `bash scripts/ci/tests/registry_gen.sh`, `python3 scripts/check-registry-invariants.py`,
   `python3 scripts/build-walk-coverage.py --freeze`, `bash scripts/ci/tests/walk_coverage.sh`,
   `bash scripts/ci/tests/walk_grounding.sh`, served-spec lock (`--print-openapi --write-lock` and
   `--check-lock` via `scripts/ci/served-spec-lock.sh`), `docs/design/data/actions.json`
   (`conveyor admin actions dump --json --out …`). Check new actions have walk grounding or a
   signed `docs/evidence/walk-exemptions.json` row.
3. Run `docs/design/scripts/build-docs.py --check` if docs changed; `bash scripts/ci/no-private-refs.sh`.
4. Run `~/.claude/scripts/conveyor-pr-gate.sh 2711` (full local gate at the merged-current-main
   head; `--fast` for a first pass); fix any red locally.
5. Fill the issue DoD table (one row per `@verify`, command/test + passing result + head SHA);
   fill `## Evidence at completion`; write the PR body from the issue with `Closes #2711`,
   `Closes #2438`, the story, Gherkin, INVEST rows, filled DoD table, and
   `🤖 Generated with Claude Code`. Preview offline with
   `python3 scripts/ci/pr_contract.py --pr-body … --issue-body … --issue-created …`.
6. `gh pr create --head issue/2711-demo-film` once, non-draft. One bounded check (≤10 min) after
   opening, then stop — never wait on CI. Later fixes are commits on the same branch/PR.

### U9 — Dutch narration quality companion (not in this PR)

See issue #2711 "Companion delivery". In short: benchmark corpus from the demo's 19 Dutch
chapters; bake-off of Piper Dutch (`nl_NL-mls-medium`/`nl_BE-*`, MIT, CPU), Chatterbox
Multilingual (MIT; verify Dutch + MPS/MLX), XTTS-v2 (`nl`, CPML non-commercial — owner decision),
Qwen3-TTS only if it ships Dutch, optional cloud BYO endpoint; record WER (ASR back-transcription),
RTF/memory fit, licence, loudness and an owner listening verdict; deploy the winner on the TTS
host behind `/api/tts/synthesize` + `/api/tts/voices` (`{id, language, provider}`) on its own
port/launchd unit (never port 8000), register via tenant `service_endpoint.set` / TTS endpoint;
prove `produce.speech` with `language: "nl-NL"` and record the live probe. Code lives in
`nonagenticai/mlx-inference-server` (or a new Dutch TTS service) on its own branch/PR; the agent
prepares evidence and the owner signs the verdict.

## Follow-up slices F1–F10 + INT2 (same branch, same PR)

Owner direction 2026-12-15: the ten demo-package follow-up issues land in this same lane branch
and the same single PR (no extra lanes or PRs). Each follow-up remains the acceptance source for
its own `@verify` ids; #2711's body remains the PR contract. Slice agents work in temporary
slice worktrees (`slice/2711-f<n>`, pushed claims, preflight only) and the orchestrator merges
them into this lane and owns `STATUS.md`, shared registration files and generated mirrors.

| Slice | Issue | Scope / actions | Owned files (exclusive) | Tests (`@verify`) | Deps | Wave |
|---|---|---|---|---|---|---|
| F1 | #2738 | `produce.film_storyboard`, `produce.film_timeline`, `produce.film_plan` | new `crates/produce/src/film_{storyboard,timeline,plan}.rs`, new `crates/actions/src/produce/film_{storyboard,timeline,plan}.rs`, tests `crates/{produce,actions}/tests/film_{storyboard,timeline,plan}.rs` | FST-1.1–3.2 (8) | — | A |
| F2 | #2739 | `produce.vo_pack` (scene WAVs, timing manifest, alignment) | new `crates/produce/src/vo_pack.rs`, new `crates/actions/src/produce/vo_pack.rs`, tests `crates/{produce,actions}/tests/vo_pack.rs` | VOP-1.1–3.2 (8) | U4 | A |
| F3 | #2740 | `media.capture_static_insert`, `media.render_static_insert` | new `crates/produce/src/static_insert.rs`, new `crates/actions/src/produce/static_insert.rs`, tests `crates/{produce,actions}/tests/static_insert.rs` | INS-1.1–2.2 (5) | — | A |
| F4 | #2742 | deck theme model, themed renders, `.thmx`/`.potx`, theme input, persisted render | `crates/deck/src/{lib,ooxml,svg,theme}.rs`, `crates/actions/src/deck.rs`, new `crates/deck/tests/theme.rs`, new `crates/actions/tests/deck_theme.rs` | DECK-TH.1.1–5.1 (12) | U3 | B |
| F5 | #2743 | `analyse.design_tokens` (CSS tokens → theme profile) | new `crates/analysis/src/design_tokens.rs`, new `crates/actions/src/analysis/design_tokens.rs`, tests `crates/{analysis,actions}/tests/design_tokens.rs` | DT.P1.1–P3.2 (8) | F4 | C |
| F6 | #2744 | `media.prepare_image` (crop/split/downscale) | new `crates/actions/src/media_image.rs`, new `apps/media` image module, tests `crates/actions/tests/image_prepare.rs` | IMG-PREP.1.1–3.2 (8) | — | A |
| F7 | #2745 | `media.verify_selectors` (selector probe) | new `apps/media/src/browser/selector_probe.rs`, new `crates/actions/src/media_selectors.rs`, tests `crates/actions/tests/media_selectors.rs`, `apps/media/tests/selector_probe.rs` | SEL.1–6 (6) | U5 | B |
| F8 | #2746 | `produce.scene_plan` (manifests, Gherkin, readiness) | new `crates/produce/src/scene_plan.rs`, new `crates/actions/src/produce/scene_plan.rs`, tests `crates/actions/tests/scene_plan.rs` | SPL.1–6 (6) | — | A |
| F9 | #2747 | `analyse.environment` (probe, Mailpit, windows) | new `crates/analysis/src/environment.rs`, new `crates/actions/src/analysis/environment.rs`, tests `crates/actions/tests/analyse_environment.rs` | ENV.1–6 (6) | F3 | B |
| F10 | #2748 | `produce.package` (manifest, scan, ZIP) | new `crates/produce/src/package.rs`, new `crates/actions/src/produce/package.rs`, tests `crates/actions/tests/produce_package.rs` | PKG.1–6 (6) | — | A |
| INT2 | — | merge slices/main, regenerate all mirrors for 12 new actions, full gate, fill #2711 + follow-up DoD, single PR (first line `Closes #2711`, then `Closes #2438`, then one `Closes #<n>` per follow-up) | generated mirrors, `docs/plans/demo-film/*` | — | F1–F10 | D |

Waves: **A** F1, F2, F3, F6, F8, F10 (parallel) → **B** F4, F7, F9 → **C** F5 → **INT2**.
Slices append only their own files and `mod` declaration lines in the crate `lib.rs`/family
`mod.rs`; the orchestrator resolves mod-line unions and owns every generated mirror. INT2-only
files: `crates/actions/tests/{registry,parity_http_mcp}.rs`, `crates/api/src/lib.rs` count,
`docs/design/data/actions.json`, `served-spec.lock.json`, `docs/SPEC_V2.md` §10.4,
`docs/evidence/walk-census.json`, `docs/evidence/walk-exemptions.json`, pinned walk literals,
media contract/capabilities parity files.

## Verification

- Per slice: every `@verify` id for the slice is literally tagged in an owned test file that the
  PR changes; preflight conclusion `success` on the pushed branch; `STATUS.md` row updated.
- End: `conveyor-pr-gate.sh 2711` exit 0 at the PR head; `board.py --contract 2711` and
  `--dor 2711` exit 0; offline `pr_contract.py` check exit 0; `git diff --check` clean; one open
  PR whose first `Closes` is `#2711` and which also carries `Closes #2438` and one `Closes` line
  per follow-up.
- Browser-driven tests need Chrome and the machine-wide browser lease (`browser-testing` skill);
  media executor tests skip honestly when Chrome/ffmpeg/ffprobe are absent.

## Risks

- #1923 is claimed and touches `gherkin.rs`; U5 rebases onto current main and keeps all existing
  grammar tests passing.
- Blueprint `demo_video.json` may be owned by M5T flow units; check live branches before editing.
- New action `produce.demo_film` + changed input schemas trip registry/parity/OpenAPI/walk
  mirrors; INT owns them.
- Report claims measured on the deployed pod (e.g. VP9 WebM) may lag `origin/main`; re-measure at
  the branch HEAD and record reality in STATUS.
