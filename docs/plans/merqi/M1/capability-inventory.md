---
document: merqi/M1-capability-inventory
version: 1
status: draft
project: M1
category: architecture-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# M1 — content and production capability inventory

Baseline: `main@8eb0b4ddbb`, measured 2026-12-10; registry and blueprint counts refreshed
2026-12-22 against the current dump and committed blueprints. Authority for what is registered is the
compiled registry dump `docs/design/data/actions.json` (version 1); authority for what is applied
is the committed blueprint data `crates/produce/blueprints/` with its manifest type in
`crates/produce/src/manifest.rs`. The w2v orchestrator is a read-only input (D4); its sources are
cited as `w2v-orchestrator:<relative path>`, the repository named by public role per
`docs/plans/05-W2V-ABSORPTION.md`'s convention. No count below is quoted from a plan.

## 1. Scope and measured baseline

- The dump lists **1382** actions at session-24 HEAD (2026-12-23; 1327 at 2026-12-22); **90** are in the six content and production families:
  `produce.*` 22, `media.*` 29, `analyse.*` 18, `decks.*` 4, `youtube.*` 15, `webscraper.*` 2.
  (The issue baseline listed 856 actions and 50 family actions; rows CI-A51–CI-A90 record the later
  registrations and keep the earlier IDs stable.)
- `crates/produce/src/manifest.rs` embeds the **sixteen** blueprints (`BLUEPRINT_JSON: [&str; 16]`);
  `crates/produce/blueprints/unresolved.json` is measured `[]` — every blueprint phase names a
  registered action.
- The sixteen blueprints carry **143** phases binding **38** distinct actions: 36 of the six
  families plus `media_discovery.search` and `documents.compose` (outside the six).
- **54** six-family actions are registered but bound by no blueprint phase. The measured state
  column says `applied` with the binding phases, or `no blueprint phase binds it`.
- Row kinds: `action`, `blueprint`, `unresolved-ledger`, `licensing`, `metering`,
  `w2v-reference`. Dispositions are in `docs/plans/merqi/M1/disposition-register.md`; each row
  below has exactly one.

## 2. Actions — the six content and production families (90 rows)

| ID | Capability | Kind | Source | Measured state |
|---|---|---|---|---|
| CI-A01 | `analyse.app` | action | `crates/actions/src/analysis/app.rs:23` | registered (dump); applied by 1 blueprint phase(s): app_review/capture |
| CI-A02 | `analyse.assess` | action | `crates/actions/src/analysis/assess.rs:46` | registered (dump); applied by 10 blueprint phase(s): action_reel/cut_plan, action_reel/segment_select, app_review/analyse, cro_audit/analyse, demo_video/reconcile_timeline, growth_bundle/analyse, seo_audit/analyse, website_review/analyse, website_review/critique, website_review/slide_plan |
| CI-A03 | `analyse.brand` | action | `crates/actions/src/analysis/brand.rs:19` | registered (dump); applied by 1 blueprint phase(s): marketing_scorecard/gather |
| CI-A04 | `analyse.content` | action | `crates/actions/src/analysis/content.rs:19` | registered (dump); applied by 3 blueprint phase(s): growth_bundle/score, marketing_scorecard/score, promo/promo_analyze |
| CI-A05 | `analyse.extract_frames` | action | `crates/actions/src/analysis/frames.rs:38` | registered (dump); applied by 1 blueprint phase(s): audit_video/extract_frames |
| CI-A06 | `analyse.inspect` | action | `crates/actions/src/analysis/inspect.rs:43` | registered (dump); applied by 1 blueprint phase(s): app_review/inspect |
| CI-A07 | `analyse.report` | action | `crates/actions/src/analysis/report.rs:27` | registered (dump); applied by 7 blueprint phase(s): app_review/report, audit_video/report, cro_audit/report, growth_bundle/report, marketing_scorecard/report, seo_audit/report, website_review/report |
| CI-A08 | `analyse.site` | action | `crates/actions/src/analysis/actions.rs:29` | registered (dump); applied by 6 blueprint phase(s): cro_audit/crawl, growth_bundle/crawl, seo_audit/crawl, web_design/capture, web_design_v2/capture, website_review/capture |
| CI-A09 | `analyse.video` | action | `crates/actions/src/analysis/video.rs:16` | registered (dump); applied by 2 blueprint phase(s): action_reel/shot_analysis, audit_video/vision_verification |
| CI-A10 | `decks.render` | action | `crates/actions/src/deck.rs:52` | registered (dump); applied by 6 blueprint phase(s): cro_audit/slides, demo_video/slides, lesson/slides, promo/slides, seo_audit/slides, website_review/slides |
| CI-A11 | `media.analyze_audio` | action | `crates/actions/src/media.rs:61` | registered (dump); no blueprint phase binds it |
| CI-A12 | `media.analyze_video` | action | `crates/actions/src/media.rs:59` | registered (dump); no blueprint phase binds it |
| CI-A13 | `media.capabilities` | action | `crates/actions/src/media.rs:41` | registered (dump); no blueprint phase binds it |
| CI-A14 | `media.captions` | action | `crates/actions/src/captions.rs:46` | registered (dump); no blueprint phase binds it |
| CI-A15 | `media.compile_video` | action | `crates/actions/src/media.rs:51` | registered (dump); applied by 10 blueprint phase(s): action_reel/render, course/per_lesson_compilation, course/stitch, cro_audit/compile, demo_video/render, generic/render, lesson/compile, promo/render, seo_audit/compile, website_review/compile |
| CI-A16 | `media.concat_audio` | action | `crates/actions/src/media.rs:55` | registered (dump); applied by 1 blueprint phase(s): audiobook/compile |
| CI-A17 | `media.generate_deck` | action | `crates/actions/src/deck.rs:58` | registered (dump); no blueprint phase binds it |
| CI-A18 | `media.generate_image` | action | `crates/actions/src/media.rs:229` | registered (dump); applied by 3 blueprint phase(s): generic/stills, lesson/stills, promo/promo_image_prompts |
| CI-A19 | `media.generate_svg` | action | `crates/actions/src/media.rs:233` | registered (dump); no blueprint phase binds it |
| CI-A20 | `media.generate_video` | action | `crates/actions/src/media.rs:238` | registered (dump); applied by 1 blueprint phase(s): generic/generated_video |
| CI-A21 | `media.mux_video` | action | `crates/actions/src/media_mux.rs:43` | registered (dump); no blueprint phase binds it |
| CI-A22 | `media.ocr` | action | `crates/actions/src/media.rs:63` | registered (dump); applied by 1 blueprint phase(s): audit_video/ocr |
| CI-A23 | `media.probe_video` | action | `crates/actions/src/media.rs:57` | registered (dump); applied by 1 blueprint phase(s): action_reel/footage_probe |
| CI-A24 | `media.produce_video` | action | `crates/actions/src/media.rs:65` | registered (dump); no blueprint phase binds it |
| CI-A25 | `media.record_browser` | action | `crates/actions/src/media.rs:67` | registered (dump); applied by 10 blueprint phase(s): action_reel/graphics_design, app_review/app_review_record, cro_audit/record, demo_video/screen_capture, generic/motion_graphics, generic/site_capture, lesson/record, promo/promo_motion_brief, seo_audit/record, website_review/record |
| CI-A26 | `media.render_html` | action | `crates/actions/src/media.rs:49` | registered (dump); applied by 3 blueprint phase(s): marketing_scorecard/pdf, web_design/screenshot, web_design_v2/screenshot |
| CI-A27 | `media.run_gherkin` | action | `crates/actions/src/media.rs:170` | registered (dump); applied by 1 blueprint phase(s): demo_video/demo_video_gen |
| CI-A28 | `media.thumbnail` | action | `crates/actions/src/media.rs:53` | registered (dump); applied by 1 blueprint phase(s): course/thumbnail |
| CI-A29 | `media.transcribe` | action | `crates/actions/src/integrations/audio.rs:581` | registered (dump); no blueprint phase binds it |
| CI-A30 | `produce.brief` | action | `crates/actions/src/produce/brief.rs:65` | registered (dump); applied by 4 blueprint phase(s): action_reel/brief, demo_video/brief, generic/brief, promo/brief |
| CI-A31 | `produce.deliver` | action | `crates/actions/src/produce/deliver.rs:92` | registered (dump); applied by 5 blueprint phase(s): cro_audit/deliver, seo_audit/deliver, web_design/deliver, web_design_v2/deliver, website_review/deliver |
| CI-A32 | `produce.qc` | action | `crates/actions/src/produce/qc.rs:276` | registered (dump); no blueprint phase binds it |
| CI-A33 | `produce.redesign` | action | `crates/actions/src/produce/redesign.rs:97` | registered (dump); applied by 3 blueprint phase(s): web_design/redesign, web_design_v2/redesign, website_review/redesign |
| CI-A34 | `produce.script` | action | `crates/actions/src/produce/script.rs:90` | registered (dump); applied by 19 blueprint phase(s): app_review/app_review_script, audiobook/audiobook_plan, audiobook/audiobook_segment, audiobook/script, course/outline, cro_audit/script, demo_video/claim_finish, demo_video/demo_video_footage_direction, demo_video/demo_video_sound_director, demo_video/retention_plan, demo_video/script_doctor, generic/script, lesson/script, promo/promo_footage_direction, promo/promo_sound_director, promo/promo_visual_director, promo/script, seo_audit/script, website_review/script |
| CI-A35 | `produce.speech` | action | `crates/actions/src/integrations/audio.rs:535` | registered (dump); applied by 9 blueprint phase(s): action_reel/narrate, audiobook/narration, cro_audit/narrate, demo_video/narration, generic/narration, lesson/narration, promo/promo_narrate, seo_audit/narrate, website_review/narrate |
| CI-A36 | `produce.still` | action | `crates/actions/src/produce/still.rs:89` | registered (dump); no blueprint phase binds it |
| CI-A37 | `produce.storyboard` | action | `crates/actions/src/produce/storyboard.rs:86` | registered (dump); applied by 1 blueprint phase(s): generic/storyboard |
| CI-A38 | `produce.walkthrough` | action | `crates/actions/src/produce/walkthrough.rs:67` | registered (dump); no blueprint phase binds it |
| CI-A39 | `webscraper.scrape_bulk` | action | `crates/actions/src/integrations/research.rs:259` | registered (dump); applied by 3 blueprint phase(s): action_reel/source_ingest, generic/source_ingest, promo/source_ingest |
| CI-A40 | `webscraper.scrape_url` | action | `crates/actions/src/integrations/research.rs:248` | registered (dump); no blueprint phase binds it |
| CI-A41 | `youtube.client_get` | action | `crates/actions/src/youtube.rs:88` | registered (dump); no blueprint phase binds it |
| CI-A42 | `youtube.client_set` | action | `crates/actions/src/youtube.rs:86` | registered (dump); no blueprint phase binds it |
| CI-A43 | `youtube.connect` | action | `crates/actions/src/youtube.rs:94` | registered (dump); no blueprint phase binds it |
| CI-A44 | `youtube.consent_url` | action | `crates/actions/src/youtube.rs:92` | registered (dump); no blueprint phase binds it |
| CI-A45 | `youtube.disconnect` | action | `crates/actions/src/youtube.rs:98` | registered (dump); no blueprint phase binds it |
| CI-A46 | `youtube.privacy` | action | `crates/actions/src/youtube.rs:102` | registered (dump); no blueprint phase binds it |
| CI-A47 | `youtube.retract` | action | `crates/actions/src/youtube.rs:104` | registered (dump); no blueprint phase binds it |
| CI-A48 | `youtube.status` | action | `crates/actions/src/youtube.rs:96` | registered (dump); no blueprint phase binds it |
| CI-A49 | `youtube.token_import` | action | `crates/actions/src/youtube.rs:90` | registered (dump); no blueprint phase binds it |
| CI-A50 | `youtube.upload` | action | `crates/actions/src/youtube.rs:100` | registered (dump); applied by 1 blueprint phase(s): demo_video/publish |
| CI-A51 | `analyse.brand_extract` | action | `crates/actions/src/analysis/brand_extract.rs:246` | registered (dump); no blueprint phase binds it |
| CI-A52 | `analyse.compare` | action | `crates/actions/src/analysis/critique.rs:222` | registered (dump); no blueprint phase binds it |
| CI-A53 | `analyse.design_tokens` | action | `crates/actions/src/analysis/design_tokens.rs:100` | registered (dump); no blueprint phase binds it |
| CI-A54 | `analyse.environment` | action | `crates/actions/src/analysis/environment.rs:444` | registered (dump); no blueprint phase binds it |
| CI-A55 | `analyse.fixes_rank` | action | `crates/actions/src/analysis/critique.rs:789` | registered (dump); no blueprint phase binds it |
| CI-A56 | `analyse.icp` | action | `crates/actions/src/analysis/icp.rs:50` | registered (dump); no blueprint phase binds it |
| CI-A57 | `analyse.ocr` | action | `crates/actions/src/analysis/ocr.rs:108` | registered (dump); no blueprint phase binds it |
| CI-A58 | `analyse.report_pdf` | action | `crates/actions/src/analysis/critique.rs:496` | registered (dump); no blueprint phase binds it |
| CI-A59 | `analyse.vision` | action | `crates/actions/src/analysis/vision.rs:106` | registered (dump); no blueprint phase binds it |
| CI-A60 | `decks.animate` | action | `crates/actions/src/deck_animate.rs:85` | registered (dump); applied by 3 blueprint phase(s): lesson/animate, web_design/animate, web_design_v2/animate |
| CI-A61 | `decks.slide_preview` | action | `crates/actions/src/deck.rs:64` | registered (dump); no blueprint phase binds it |
| CI-A62 | `decks.templates` | action | `crates/actions/src/deck.rs:61` | registered (dump); no blueprint phase binds it |
| CI-A63 | `media.capture_static_insert` | action | `crates/actions/src/produce/static_insert.rs:101` | registered (dump); applied by 1 blueprint phase(s): demo_video/static_insert |
| CI-A64 | `media.export_captions` | action | `crates/actions/src/media.rs:4119` | registered (dump); no blueprint phase binds it |
| CI-A65 | `media.inspect_app` | action | `crates/actions/src/media.rs:4001` | registered (dump); no blueprint phase binds it |
| CI-A66 | `media.jeveration_text_to_image` | action | `crates/actions/src/integrations/jeveration.rs:139` | registered (dump); no blueprint phase binds it |
| CI-A67 | `media.prepare_image` | action | `crates/actions/src/media_image.rs:185` | registered (dump); no blueprint phase binds it |
| CI-A68 | `media.render_segment` | action | `crates/actions/src/media.rs:4098` | registered (dump); no blueprint phase binds it |
| CI-A69 | `media.render_static_insert` | action | `crates/actions/src/produce/static_insert.rs:248` | registered (dump); no blueprint phase binds it |
| CI-A70 | `media.render_timeline` | action | `crates/actions/src/media.rs:4077` | registered (dump); no blueprint phase binds it |
| CI-A71 | `media.verify_recording` | action | `crates/actions/src/media_verify_recording.rs:405` | registered (dump); applied by 1 blueprint phase(s): demo_video/verify_recording |
| CI-A72 | `media.verify_selectors` | action | `crates/actions/src/media_selectors.rs:45` | registered (dump); no blueprint phase binds it |
| CI-A73 | `produce.asset` | action | `crates/actions/src/integrations/media_discovery.rs:251` | registered (dump); no blueprint phase binds it |
| CI-A74 | `produce.blueprints` | action | `crates/actions/src/produce/blueprint.rs:90` | registered (dump); no blueprint phase binds it |
| CI-A75 | `produce.deck` | action | `crates/actions/src/deck.rs:263` | registered (dump); no blueprint phase binds it |
| CI-A76 | `produce.demo_film` | action | `crates/actions/src/produce/demo_film.rs:90` | registered (dump); applied by 1 blueprint phase(s): demo_video/demo_film |
| CI-A77 | `produce.film_plan` | action | `crates/actions/src/produce/film_plan.rs:65` | registered (dump); no blueprint phase binds it |
| CI-A78 | `produce.film_storyboard` | action | `crates/actions/src/produce/film_storyboard.rs:111` | registered (dump); applied by 1 blueprint phase(s): demo_video/film_storyboard |
| CI-A79 | `produce.film_timeline` | action | `crates/actions/src/produce/film_timeline.rs:186` | registered (dump); applied by 1 blueprint phase(s): demo_video/film_timeline |
| CI-A80 | `produce.package` | action | `crates/actions/src/produce/package.rs:222` | registered (dump); applied by 1 blueprint phase(s): demo_video/package |
| CI-A81 | `produce.publish_youtube` | action | `crates/actions/src/youtube.rs:2172` | registered (dump); no blueprint phase binds it |
| CI-A82 | `produce.render` | action | `crates/actions/src/media.rs:3761` | registered (dump); no blueprint phase binds it |
| CI-A83 | `produce.run` | action | `crates/actions/src/produce/run.rs:203` | registered (dump); no blueprint phase binds it |
| CI-A84 | `produce.scene_plan` | action | `crates/actions/src/produce/scene_plan.rs:302` | registered (dump); no blueprint phase binds it |
| CI-A85 | `produce.vo_pack` | action | `crates/actions/src/produce/vo_pack.rs:48` | registered (dump); applied by 1 blueprint phase(s): demo_video/vo_pack |
| CI-A86 | `youtube.caption` | action | `crates/actions/src/youtube.rs:2326` | registered (dump); no blueprint phase binds it |
| CI-A87 | `youtube.playlist_add` | action | `crates/actions/src/youtube.rs:2408` | registered (dump); no blueprint phase binds it |
| CI-A88 | `youtube.thumbnail` | action | `crates/actions/src/youtube.rs:2265` | registered (dump); no blueprint phase binds it |
| CI-A89 | `youtube.video_status` | action | `crates/actions/src/youtube.rs:2522` | registered (dump); no blueprint phase binds it |
| CI-A90 | `youtube.video_update` | action | `crates/actions/src/youtube.rs:2440` | registered (dump); no blueprint phase binds it |
| CI-A91 | `media.render_mermaid` | action | `crates/actions/src/media.rs:3883` | registered (dump); no blueprint phase binds it |

## 3. Blueprints and their unresolved phases (17 rows)

| ID | Capability | Kind | Source | Measured state |
|---|---|---|---|---|
| CI-B01 | blueprint `action_reel` | blueprint | `crates/produce/blueprints/action_reel.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 10 phases, all resolved: brief→produce.brief, source_ingest→webscraper.scrape_bulk, asset_search→media_discovery.search, footage_probe→media.probe_video, shot_analysis→analyse.video, segment_select→analyse.assess, cut_plan→analyse.assess, graphics_design→media.record_browser, narrate→produce.speech, render→media.compile_video |
| CI-B02 | blueprint `app_review` | blueprint | `crates/produce/blueprints/app_review.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 8 phases, all resolved: capture→analyse.app, inspect→analyse.inspect, analyse→analyse.assess, app_review_script→produce.script, app_review_record→media.record_browser, report→analyse.report, store→documents.compose, growth_bundle→documents.compose |
| CI-B03 | blueprint `audiobook` | blueprint | `crates/produce/blueprints/audiobook.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: script→produce.script, audiobook_plan→produce.script, audiobook_segment→produce.script, narration→produce.speech, compile→media.concat_audio |
| CI-B04 | blueprint `audit_video` | blueprint | `crates/produce/blueprints/audit_video.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: extract_frames→analyse.extract_frames, ocr→media.ocr, vision_verification→analyse.video, report→analyse.report, store→documents.compose |
| CI-B05 | blueprint `course` | blueprint | `crates/produce/blueprints/course.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: outline→produce.script, per_lesson_compilation→media.compile_video, stitch→media.compile_video, growth_bundle→documents.compose, thumbnail→media.thumbnail |
| CI-B06 | blueprint `cro_audit` | blueprint | `crates/produce/blueprints/cro_audit.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 10 phases, all resolved: crawl→analyse.site, analyse→analyse.assess, script→produce.script, slides→decks.render, narrate→produce.speech, record→media.record_browser, compile→media.compile_video, report→analyse.report, store→documents.compose, deliver→produce.deliver |
| CI-B07 | blueprint `demo_video` | blueprint | `crates/produce/blueprints/demo_video.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 21 phases, all resolved: brief→produce.brief, demo_video_gen→media.run_gherkin, script_doctor→produce.script, claim_finish→produce.script, retention_plan→produce.script, film_storyboard→produce.film_storyboard, vo_pack→produce.vo_pack, film_timeline→produce.film_timeline, screen_capture→media.record_browser, static_insert→media.capture_static_insert, reconcile_timeline→analyse.assess, demo_video_sound_director→produce.script, demo_video_footage_direction→produce.script, narration→produce.speech, slides→decks.render, render→media.compile_video, demo_film→produce.demo_film, verify_recording→media.verify_recording, growth_bundle→documents.compose, package→produce.package, publish→youtube.upload |
| CI-B08 | blueprint `generic` | blueprint | `crates/produce/blueprints/generic.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 11 phases, all resolved: brief→produce.brief, source_ingest→webscraper.scrape_bulk, script→produce.script, storyboard→produce.storyboard, asset_search→media_discovery.search, site_capture→media.record_browser, stills→media.generate_image, generated_video→media.generate_video, motion_graphics→media.record_browser, narration→produce.speech, render→media.compile_video |
| CI-B09 | blueprint `growth_bundle` | blueprint | `crates/produce/blueprints/growth_bundle.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 6 phases, all resolved: crawl→analyse.site, analyse→analyse.assess, score→analyse.content, report→analyse.report, store→documents.compose, growth_bundle→documents.compose |
| CI-B10 | blueprint `lesson` | blueprint | `crates/produce/blueprints/lesson.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 7 phases, all resolved: script→produce.script, slides→decks.render, stills→media.generate_image, narration→produce.speech, animate→decks.animate, record→media.record_browser, compile→media.compile_video |
| CI-B11 | blueprint `marketing_scorecard` | blueprint | `crates/produce/blueprints/marketing_scorecard.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: gather→analyse.brand, score→analyse.content, report→analyse.report, pdf→media.render_html, store→documents.compose |
| CI-B12 | blueprint `promo` | blueprint | `crates/produce/blueprints/promo.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 14 phases, all resolved: promo_analyze→analyse.content, brief→produce.brief, script→produce.script, promo_narrate→produce.speech, promo_image_prompts→media.generate_image, promo_visual_director→produce.script, promo_footage_direction→produce.script, promo_sound_director→produce.script, promo_motion_brief→media.record_browser, source_ingest→webscraper.scrape_bulk, asset_search→media_discovery.search, growth_bundle→documents.compose, slides→decks.render, render→media.compile_video |
| CI-B13 | blueprint `seo_audit` | blueprint | `crates/produce/blueprints/seo_audit.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 10 phases, all resolved: crawl→analyse.site, analyse→analyse.assess, script→produce.script, slides→decks.render, narrate→produce.speech, record→media.record_browser, compile→media.compile_video, report→analyse.report, store→documents.compose, deliver→produce.deliver |
| CI-B14 | blueprint `web_design` | blueprint | `crates/produce/blueprints/web_design.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: capture→analyse.site, redesign→produce.redesign, screenshot→media.render_html, animate→decks.animate, deliver→produce.deliver |
| CI-B15 | blueprint `web_design_v2` | blueprint | `crates/produce/blueprints/web_design_v2.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: capture→analyse.site, redesign→produce.redesign, screenshot→media.render_html, animate→decks.animate, deliver→produce.deliver |
| CI-B16 | blueprint `website_review` | blueprint | `crates/produce/blueprints/website_review.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 16 phases, all resolved: capture→analyse.site, analyse→analyse.assess, slide_plan→analyse.assess, slides→decks.render, report→analyse.report, store→documents.compose, critique→analyse.assess, critique_store→documents.compose, redesign→produce.redesign, redesign_store→documents.compose, script→produce.script, narrate→produce.speech, record→media.record_browser, compile→media.compile_video, growth_bundle→documents.compose, deliver→produce.deliver |
| CI-B17 | the unresolved-phase ledger `unresolved.json` | unresolved-ledger | `crates/produce/blueprints/unresolved.json` + `crates/produce/tests/manifest.rs:124` | measured `[]` at baseline 8eb0b4ddbb: no blueprint phase names an unregistered action |

The unresolved ledger is the only place a phase without an action may be declared; it is empty
at this baseline and pinned by `crates/produce/tests/manifest.rs:124` (`unresolved_phases_are_declared`).
A phase that lands or a blueprint that changes updates the ledger in the same commit.

## 4. Stills and audio: licensing and metering (10 rows)

| ID | Capability | Kind | Source | Measured state |
|---|---|---|---|---|
| CI-C01 | audio licence credential (`produce.speech`) | licensing | `crates/actions/src/integrations/audio.rs:60` (`LICENCE_TOKEN_SECRET`) | registered; the host gate resolves the tenant from the sealed `licence.token` envelope (docstring, measured #410) |
| CI-C02 | transcription licence gate (`media.transcribe`) | licensing | `crates/actions/src/integrations/audio.rs:581` | registered; the host rejects an anonymous call with `401 INVALID_TOKEN` (docstring, measured #410) |
| CI-C03 | stills credential posture (`media.generate_image`) | licensing | `crates/actions/src/integrations/imagegen.rs:16` | registered; the image host mounts no licence gate and is reachable only inside the cluster (`auth: None`) |
| CI-C04 | SVG generation metering (`media.generate_svg`) | metering | `crates/actions/src/media.rs:233` + `crates/actions/src/integrations/svggen.rs:121` | registered; declared `captures_usage: true` |
| CI-C05 | the usage-capture declaration | metering | `crates/actions/src/spec.rs:459` (`ActionSpec::captures_usage`) | measured: every `captures_usage` action adds the run budget gate before dispatch |
| CI-C06 | the run spend-budget gate | metering | `crates/actions/src/invoke.rs:1570` (`enforce_run_budget`) | measured: a capturing action is refused without a declared budget (D45) |
| CI-C07 | licence mint and read | licensing | `crates/actions/src/handlers.rs:989` (`licences.get`) | registered; the M5T mint chain is `POST /licenses/...` with the conveyor app key (`docs/plans/merqi/M5T/tool-estate-spec.md` §7) |
| CI-C08 | per-tenant service endpoint and credential order | licensing | `crates/actions/src/service_endpoint/mod.rs:901` (`service_endpoint.set`), `:934` (`get`), `:982` (`list`), `:1036` (`delete`) | registered; precedence tenant row → environment → `unconfigured`; credential run alias → tenant `<service>.token` → action secret → none (`tool-estate-spec.md` §2, §5) |
| CI-C09 | metering read surfaces | metering | `crates/actions/src/inference/usage.rs:15` (`inference_usage.report`), `crates/actions/src/integrations/external.rs:2477` (`billing.rollup`), `crates/actions/src/metrics/mod.rs:1260` (`billing.summary`), `:770` (`metrics.usage`) | registered (all four actions in the dump) |
| CI-C10 | the tts/asr/image-gen platform exposure | licensing | `docs/plans/merqi/M5T/tool-estate-spec.md:§7` | designed: `/image-gen/` bound to the conveyor app; `/tts/` and `/asr/` tuples widen; the live exposure is not re-measured in this unit |

## 5. w2v reference surfaces (30 rows)

| ID | Capability | Kind | Source | Measured state |
|---|---|---|---|---|
| CI-D01 | orchestrator project-type registry (16 project types) | w2v-reference | `w2v-orchestrator:src/services/blueprints/registry.py:BlueprintRegistry` | measured: 16 registered types — action_reel, app_review, audiobook, course, demo_video, generic, growth_bundle, lesson, promo, showcase, web_design, web_design_v2, website_review, seo_audit, cro_audit, marketing_scorecard |
| CI-D02 | orchestrator DAG blueprint and deliverable wiring | w2v-reference | `w2v-orchestrator:src/services/blueprints/base.py:DAGBlueprint` | measured: ordered StageSpec list per project type; deliverable probe OBJECT_STORE or DESIGN_JOB |
| CI-D03 | orchestrator stage implementation tree | w2v-reference | `w2v-orchestrator:src/services/stages/base.py:StageHandler` | measured: 18 stage directories; 16 are blueprint dirs holding 141 `.py` files; 46 files carry the 9 shared primitive names (narrate 9, compile 8, slides 7, script 7, record 7, scan 3, critique 2, stitch 2, thumbnail 1) |
| CI-D04 | planning presets (5 named authoring starting points) | w2v-reference | `w2v-orchestrator:src/services/planning/presets.py:_BUILTIN_BASELINE` + `presets/*.yaml` | measured: default, launch_film_punchy, explainer_calm, demo_forward, founder_story; style knobs only, no conveyor preset exists |
| CI-D05 | prompt templates (21 files) | w2v-reference | `w2v-orchestrator:templates/scripts/base_prompt.md` | measured: analysis 1, editing 1, scripts 17, storyline 2 |
| CI-D06 | runs lifecycle and SSE | w2v-reference | `w2v-orchestrator:src/api/routes/runs/` + `src/database/models.py:1025` (`runs`), `:1191` (`stage_outputs`), `:1344` (`stage_step_results`) | measured: lifecycle, events, stages and usage routes; conveyor carries runs.* (7 actions) |
| CI-D07 | usage metering (`run_usage`) | w2v-reference | `w2v-orchestrator:src/database/models.py:1415` (`run_usage`) + `src/services/llm/metering.py` | measured: one row per call with `cost_usd`; the conveyor equivalent is `captures_usage` + `inference_usage.report` |
| CI-D08 | storyboard surface | w2v-reference | `w2v-orchestrator:src/database/models.py:1615` (`storyboards`), `:1716` (`storyboard_panels`), `:2199` (`storyboard_branches`) | measured; conveyor carries `storyboards.*` (11 actions) and `produce.storyboard` |
| CI-D09 | timecoded annotations | w2v-reference | `w2v-orchestrator:src/database/models.py:1373` (`annotations`) + `src/api/routes/annotations.py` | measured; conveyor carries `annotations.*` (5 actions) |
| CI-D10 | review inbox | w2v-reference | `w2v-orchestrator:src/api/routes/review_inbox.py:router` | measured; conveyor carries `review.*` (6 actions) |
| CI-D11 | music and sound assets | w2v-reference | `w2v-orchestrator:src/database/models.py:675` (`tenant_sound_assets`) + `src/services/stages/sound_catalog.py` | measured; conveyor carries `music.*` (3 actions) |
| CI-D12 | captions | w2v-reference | `w2v-orchestrator:src/services/captions.py:build_srt` | measured; conveyor carries `media.captions` |
| CI-D13 | YouTube publish | w2v-reference | `w2v-orchestrator:src/api/routes/youtube.py:router` | measured; conveyor carries `youtube.*` (10 actions) |
| CI-D14 | deliverables | w2v-reference | `w2v-orchestrator:src/database/models.py:980` (`deliverables`) + `src/api/routes/deliverables.py` | measured; conveyor carries documents.* and `produce.deliver` |
| CI-D15 | tenancy, admin and per-tenant licensing | w2v-reference | `w2v-orchestrator:src/database/models.py:71` (`tenants`), `:425` (`tenant_api_keys`), `:488` (`tenant_connections`) | measured; conveyor carries tenants.*, `licences.get`, `service_endpoint.*` |
| CI-D16 | site-analysis service (external role) | w2v-reference | unverified | recorded as absorbed to `crates/analysis` and `analyse.*` (`docs/plans/05-W2V-ABSORPTION.md` §2); the service repository is not an input to this unit |
| CI-D17 | browser and ffmpeg producer services (external role) | w2v-reference | unverified | recorded as absorbed to `apps/media` and `media.*` (05 §2); not an input to this unit |
| CI-D18 | slide/deck service (external role) | w2v-reference | unverified | recorded as absorbed to `decks.render`/`media.generate_deck` (05 §2, §7); not an input to this unit |
| CI-D19 | content service (external role) | w2v-reference | unverified | recorded as absorbed to `produce.script` (05 §2, §7); not an input to this unit |
| CI-D20 | the Studio SPA | w2v-reference | unverified | recorded out of the programme (05 §2; `docs/plans/06-TOOL-PROVENANCE.md`); absent from the orchestrator input |
| CI-D21 | app-inspection service | w2v-reference | unverified | owner ruling 2026-11-15: deferred outright, never worked live (`docs/plans/04-TOOL-ESTATE-INVENTORY.md` §7.1; 05 §2) |
| CI-D22 | image/video generation fan-out service | w2v-reference | unverified | recorded out at the model-server boundary (05 §2, §5); the model hosts stay external HTTP |
| CI-D23 | video-publish operation (w2v) | w2v-reference | unverified | recorded out: no measured consumer (05 §2); conveyor `youtube.*` carries publish |
| CI-D24 | website-redesign service | w2v-reference | unverified | recorded out: subsumed by the site-analysis family's redesign output (05 §2); conveyor `produce.redesign` carries the capability |
| CI-D25 | six predecessor microservices | w2v-reference | unverified | archived before this programme: analyzer, brand, critique, review, narrative, script (05 §2) |
| CI-D26 | shared Python library of the w2v stack | w2v-reference | unverified | recorded dissolved: its functions land in existing crates; no destination of its own (05 §2) |
| CI-D27 | the orchestrator service itself (scheduler, run store, API) | w2v-reference | `w2v-orchestrator:src/services/blueprints/registry.py:BlueprintRegistry` + `src/api/routes/runs/_shared.py:router` | measured as a service; out per D2 and 04 §6: its role becomes procedures and project types, not a second scheduler |
| CI-D28 | thin speech fan-out service | w2v-reference | unverified | recorded out at the model-server boundary (05 §2, §5); conveyor `produce.speech` carries synthesis |
| CI-D29 | video measurement service (frame extraction, OCR, audio measurement) | w2v-reference | unverified | recorded as absorbed to `apps/media` and `media.analyze_video`/`media.analyze_audio`/`media.ocr` (05 §2); not an input to this unit |
| CI-D30 | video assembly producer (external role) | w2v-reference | unverified | recorded as absorbed to `media.produce_video` (05 §2); not an input to this unit |

## 6. What this unit did not measure

- The sales, marketing, growth and CRM sources — later M1 units (`M0/briefs/M1-as-is-analysis.md`
  §First unit). None of their surfaces is claimed here.
- The external w2v services (analysis, browser/ffmpeg producers, deck, content, SPA,
  app-inspection) — they are not inputs to this unit; their rows carry `unverified` and cite the
  absorption record only.
- Live platform exposure of `/tts/` and `/asr/` — the design is `M5T/tool-estate-spec.md` §7; the
  live binding is not re-measured here.
- Usage or row-count evidence for any surface. No runtime log or database row was read in this
  unit, so no usage claim is made and no disposition rests on one. Registered state is a registry
  fact, not a use fact.
