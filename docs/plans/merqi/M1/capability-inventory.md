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

Baseline: `main@8eb0b4ddbb`, measured 2026-12-10. Authority for what is registered is the
compiled registry dump `docs/design/data/actions.json` (version 1); authority for what is applied
is the committed blueprint data `crates/produce/blueprints/` with its manifest type in
`crates/produce/src/manifest.rs`. The w2v orchestrator is a read-only input (D4); its sources are
cited as `w2v-orchestrator:<relative path>`, the repository named by public role per
`docs/plans/05-W2V-ABSORPTION.md`'s convention. No count below is quoted from a plan.

## 1. Scope and measured baseline

- The dump lists **856** actions; **50** are in the six content and production families:
  `produce.*` 9, `media.*` 19, `analyse.*` 9, `decks.*` 1, `youtube.*` 10, `webscraper.*` 2.
- `crates/produce/src/manifest.rs` embeds the **sixteen** blueprints (`BLUEPRINT_JSON: [&str; 16]`);
  `crates/produce/blueprints/unresolved.json` is measured `[]` — every blueprint phase names a
  registered action.
- The sixteen blueprints carry **70** phases binding **27** distinct actions: 26 of the six
  families plus `media_discovery.search` (outside the six).
- **24** six-family actions are registered but bound by no blueprint phase. The measured state
  column says `applied` with the binding phases, or `no blueprint phase binds it`.
- Row kinds: `action`, `blueprint`, `unresolved-ledger`, `licensing`, `metering`,
  `w2v-reference`. Dispositions are in `docs/plans/merqi/M1/disposition-register.md`; each row
  below has exactly one.

## 2. Actions — the six content and production families (50 rows)

| ID | Capability | Kind | Source | Measured state |
|---|---|---|---|---|
| CI-A01 | `analyse.app` | action | `crates/actions/src/analysis/app.rs:20` | registered (dump); applied by 1 blueprint phase(s): app_review/capture |
| CI-A02 | `analyse.assess` | action | `crates/actions/src/analysis/assess.rs:27` | registered (dump); applied by 5 blueprint phase(s): app_review/analyse, cro_audit/analyse, growth_bundle/analyse, seo_audit/analyse, website_review/analyse |
| CI-A03 | `analyse.brand` | action | `crates/actions/src/analysis/brand.rs:19` | registered (dump); applied by 1 blueprint phase(s): marketing_scorecard/gather |
| CI-A04 | `analyse.content` | action | `crates/actions/src/analysis/content.rs:19` | registered (dump); applied by 2 blueprint phase(s): growth_bundle/score, marketing_scorecard/score |
| CI-A05 | `analyse.extract_frames` | action | `crates/actions/src/analysis/frames.rs:38` | registered (dump); applied by 1 blueprint phase(s): audit_video/extract_frames |
| CI-A06 | `analyse.inspect` | action | `crates/actions/src/analysis/inspect.rs:43` | registered (dump); applied by 1 blueprint phase(s): app_review/inspect |
| CI-A07 | `analyse.report` | action | `crates/actions/src/analysis/report.rs:19` | registered (dump); applied by 7 blueprint phase(s): app_review/report, audit_video/report, cro_audit/report, growth_bundle/report, marketing_scorecard/report, seo_audit/report, website_review/report |
| CI-A08 | `analyse.site` | action | `crates/actions/src/analysis/actions.rs:16` | registered (dump); applied by 6 blueprint phase(s): cro_audit/crawl, growth_bundle/crawl, seo_audit/crawl, web_design/capture, web_design_v2/capture, website_review/capture |
| CI-A09 | `analyse.video` | action | `crates/actions/src/analysis/video.rs:16` | registered (dump); applied by 1 blueprint phase(s): audit_video/vision_verification |
| CI-A10 | `decks.render` | action | `crates/actions/src/deck.rs:51` | registered (dump); applied by 1 blueprint phase(s): lesson/slides |
| CI-A11 | `media.analyze_audio` | action | `crates/actions/src/media.rs:61` | registered (dump); no blueprint phase binds it |
| CI-A12 | `media.analyze_video` | action | `crates/actions/src/media.rs:59` | registered (dump); no blueprint phase binds it |
| CI-A13 | `media.capabilities` | action | `crates/actions/src/media.rs:41` | registered (dump); no blueprint phase binds it |
| CI-A14 | `media.captions` | action | `crates/actions/src/captions.rs:40` | registered (dump); no blueprint phase binds it |
| CI-A15 | `media.compile_video` | action | `crates/actions/src/media.rs:51` | registered (dump); applied by 7 blueprint phase(s): action_reel/render, course/per_lesson_compilation, course/stitch, demo_video/render, generic/render, lesson/compile, promo/render |
| CI-A16 | `media.concat_audio` | action | `crates/actions/src/media.rs:55` | registered (dump); applied by 1 blueprint phase(s): audiobook/compile |
| CI-A17 | `media.generate_deck` | action | `crates/actions/src/deck.rs:54` | registered (dump); no blueprint phase binds it |
| CI-A18 | `media.generate_image` | action | `crates/actions/src/media.rs:118` | registered (dump); applied by 2 blueprint phase(s): generic/stills, lesson/stills |
| CI-A19 | `media.generate_svg` | action | `crates/actions/src/media.rs:122` | registered (dump); no blueprint phase binds it |
| CI-A20 | `media.generate_video` | action | `crates/actions/src/media.rs:127` | registered (dump); no blueprint phase binds it |
| CI-A21 | `media.mux_video` | action | `crates/actions/src/media_mux.rs:42` | registered (dump); no blueprint phase binds it |
| CI-A22 | `media.ocr` | action | `crates/actions/src/media.rs:63` | registered (dump); applied by 1 blueprint phase(s): audit_video/ocr |
| CI-A23 | `media.probe_video` | action | `crates/actions/src/media.rs:57` | registered (dump); no blueprint phase binds it |
| CI-A24 | `media.produce_video` | action | `crates/actions/src/media.rs:65` | registered (dump); applied by 1 blueprint phase(s): generic/generated_video |
| CI-A25 | `media.record_browser` | action | `crates/actions/src/media.rs:67` | registered (dump); applied by 4 blueprint phase(s): demo_video/screen_capture, generic/site_capture, generic/motion_graphics, lesson/record |
| CI-A26 | `media.render_html` | action | `crates/actions/src/media.rs:49` | registered (dump); applied by 2 blueprint phase(s): web_design/screenshot, web_design_v2/screenshot |
| CI-A27 | `media.run_gherkin` | action | `crates/actions/src/media.rs:85` | registered (dump); no blueprint phase binds it |
| CI-A28 | `media.thumbnail` | action | `crates/actions/src/media.rs:53` | registered (dump); applied by 1 blueprint phase(s): course/thumbnail |
| CI-A29 | `media.transcribe` | action | `crates/actions/src/integrations/audio.rs:251` | registered (dump); no blueprint phase binds it |
| CI-A30 | `produce.brief` | action | `crates/actions/src/produce/brief.rs:65` | registered (dump); applied by 4 blueprint phase(s): action_reel/brief, demo_video/brief, generic/brief, promo/brief |
| CI-A31 | `produce.deliver` | action | `crates/actions/src/produce/deliver.rs:86` | registered (dump); applied by 2 blueprint phase(s): web_design/deliver, web_design_v2/deliver |
| CI-A32 | `produce.qc` | action | `crates/actions/src/produce/qc.rs:177` | registered (dump); no blueprint phase binds it |
| CI-A33 | `produce.redesign` | action | `crates/actions/src/produce/redesign.rs:97` | registered (dump); applied by 2 blueprint phase(s): web_design/redesign, web_design_v2/redesign |
| CI-A34 | `produce.script` | action | `crates/actions/src/produce/script.rs:82` | registered (dump); applied by 5 blueprint phase(s): audiobook/script, course/outline, generic/script, lesson/script, promo/script |
| CI-A35 | `produce.speech` | action | `crates/actions/src/integrations/audio.rs:205` | registered (dump); applied by 4 blueprint phase(s): audiobook/narration, demo_video/narration, generic/narration, lesson/narration |
| CI-A36 | `produce.still` | action | `crates/actions/src/produce/still.rs:89` | registered (dump); no blueprint phase binds it |
| CI-A37 | `produce.storyboard` | action | `crates/actions/src/produce/storyboard.rs:86` | registered (dump); applied by 1 blueprint phase(s): generic/storyboard |
| CI-A38 | `produce.walkthrough` | action | `crates/actions/src/produce/walkthrough.rs:62` | registered (dump); no blueprint phase binds it |
| CI-A39 | `webscraper.scrape_bulk` | action | `crates/actions/src/integrations/research.rs:247` | registered (dump); applied by 3 blueprint phase(s): action_reel/source_ingest, generic/source_ingest, promo/source_ingest |
| CI-A40 | `webscraper.scrape_url` | action | `crates/actions/src/integrations/research.rs:236` | registered (dump); no blueprint phase binds it |
| CI-A41 | `youtube.client_get` | action | `crates/actions/src/youtube.rs:86` | registered (dump); no blueprint phase binds it |
| CI-A42 | `youtube.client_set` | action | `crates/actions/src/youtube.rs:84` | registered (dump); no blueprint phase binds it |
| CI-A43 | `youtube.connect` | action | `crates/actions/src/youtube.rs:92` | registered (dump); no blueprint phase binds it |
| CI-A44 | `youtube.consent_url` | action | `crates/actions/src/youtube.rs:90` | registered (dump); no blueprint phase binds it |
| CI-A45 | `youtube.disconnect` | action | `crates/actions/src/youtube.rs:96` | registered (dump); no blueprint phase binds it |
| CI-A46 | `youtube.privacy` | action | `crates/actions/src/youtube.rs:100` | registered (dump); no blueprint phase binds it |
| CI-A47 | `youtube.retract` | action | `crates/actions/src/youtube.rs:102` | registered (dump); no blueprint phase binds it |
| CI-A48 | `youtube.status` | action | `crates/actions/src/youtube.rs:94` | registered (dump); no blueprint phase binds it |
| CI-A49 | `youtube.token_import` | action | `crates/actions/src/youtube.rs:88` | registered (dump); no blueprint phase binds it |
| CI-A50 | `youtube.upload` | action | `crates/actions/src/youtube.rs:98` | registered (dump); applied by 1 blueprint phase(s): demo_video/publish |

## 3. Blueprints and their unresolved phases (17 rows)

| ID | Capability | Kind | Source | Measured state |
|---|---|---|---|---|
| CI-B01 | blueprint `action_reel` | blueprint | `crates/produce/blueprints/action_reel.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 4 phases, all resolved: brief→produce.brief, source_ingest→webscraper.scrape_bulk, asset_search→media_discovery.search, render→media.compile_video |
| CI-B02 | blueprint `app_review` | blueprint | `crates/produce/blueprints/app_review.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 4 phases, all resolved: capture→analyse.app, inspect→analyse.inspect, analyse→analyse.assess, report→analyse.report |
| CI-B03 | blueprint `audiobook` | blueprint | `crates/produce/blueprints/audiobook.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 3 phases, all resolved: script→produce.script, narration→produce.speech, compile→media.concat_audio |
| CI-B04 | blueprint `audit_video` | blueprint | `crates/produce/blueprints/audit_video.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 4 phases, all resolved: extract_frames→analyse.extract_frames, ocr→media.ocr, vision_verification→analyse.video, report→analyse.report |
| CI-B05 | blueprint `course` | blueprint | `crates/produce/blueprints/course.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 4 phases, all resolved: outline→produce.script, per_lesson_compilation→media.compile_video, stitch→media.compile_video, thumbnail→media.thumbnail |
| CI-B06 | blueprint `cro_audit` | blueprint | `crates/produce/blueprints/cro_audit.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 3 phases, all resolved: crawl→analyse.site, analyse→analyse.assess, report→analyse.report |
| CI-B07 | blueprint `demo_video` | blueprint | `crates/produce/blueprints/demo_video.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: brief→produce.brief, screen_capture→media.record_browser, narration→produce.speech, render→media.compile_video, publish→youtube.upload |
| CI-B08 | blueprint `generic` | blueprint | `crates/produce/blueprints/generic.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 11 phases, all resolved: brief→produce.brief, source_ingest→webscraper.scrape_bulk, script→produce.script, storyboard→produce.storyboard, asset_search→media_discovery.search, site_capture→media.record_browser, stills→media.generate_image, generated_video→media.produce_video, motion_graphics→media.record_browser, narration→produce.speech, render→media.compile_video |
| CI-B09 | blueprint `growth_bundle` | blueprint | `crates/produce/blueprints/growth_bundle.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 4 phases, all resolved: crawl→analyse.site, analyse→analyse.assess, score→analyse.content, report→analyse.report |
| CI-B10 | blueprint `lesson` | blueprint | `crates/produce/blueprints/lesson.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 6 phases, all resolved: script→produce.script, slides→decks.render, stills→media.generate_image, narration→produce.speech, record→media.record_browser, compile→media.compile_video |
| CI-B11 | blueprint `marketing_scorecard` | blueprint | `crates/produce/blueprints/marketing_scorecard.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 3 phases, all resolved: gather→analyse.brand, score→analyse.content, report→analyse.report |
| CI-B12 | blueprint `promo` | blueprint | `crates/produce/blueprints/promo.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 5 phases, all resolved: brief→produce.brief, script→produce.script, source_ingest→webscraper.scrape_bulk, asset_search→media_discovery.search, render→media.compile_video |
| CI-B13 | blueprint `seo_audit` | blueprint | `crates/produce/blueprints/seo_audit.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 3 phases, all resolved: crawl→analyse.site, analyse→analyse.assess, report→analyse.report |
| CI-B14 | blueprint `web_design` | blueprint | `crates/produce/blueprints/web_design.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 4 phases, all resolved: capture→analyse.site, redesign→produce.redesign, screenshot→media.render_html, deliver→produce.deliver |
| CI-B15 | blueprint `web_design_v2` | blueprint | `crates/produce/blueprints/web_design_v2.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 4 phases, all resolved: capture→analyse.site, redesign→produce.redesign, screenshot→media.render_html, deliver→produce.deliver |
| CI-B16 | blueprint `website_review` | blueprint | `crates/produce/blueprints/website_review.json` + `crates/produce/src/manifest.rs:BLUEPRINT_JSON` | 3 phases, all resolved: capture→analyse.site, analyse→analyse.assess, report→analyse.report |
| CI-B17 | the unresolved-phase ledger `unresolved.json` | unresolved-ledger | `crates/produce/blueprints/unresolved.json` + `crates/produce/tests/manifest.rs:124` | measured `[]` at baseline 8eb0b4ddbb: no blueprint phase names an unregistered action |

The unresolved ledger is the only place a phase without an action may be declared; it is empty
at this baseline and pinned by `crates/produce/tests/manifest.rs:124` (`unresolved_phases_are_declared`).
A phase that lands or a blueprint that changes updates the ledger in the same commit.

## 4. Stills and audio: licensing and metering (10 rows)

| ID | Capability | Kind | Source | Measured state |
|---|---|---|---|---|
| CI-C01 | audio licence credential (`produce.speech`) | licensing | `crates/actions/src/integrations/audio.rs:58` (`LICENCE_TOKEN_SECRET`) | registered; the host gate resolves the tenant from the sealed `licence.token` envelope (docstring, measured #410) |
| CI-C02 | transcription licence gate (`media.transcribe`) | licensing | `crates/actions/src/integrations/audio.rs:251` | registered; the host rejects an anonymous call with `401 INVALID_TOKEN` (docstring, measured #410) |
| CI-C03 | stills credential posture (`media.generate_image`) | licensing | `crates/actions/src/integrations/imagegen.rs:16` | registered; the image host mounts no licence gate and is reachable only inside the cluster (`auth: None`) |
| CI-C04 | SVG generation metering (`media.generate_svg`) | metering | `crates/actions/src/media.rs:122` + `crates/actions/src/integrations/svggen.rs:122` | registered; declared `captures_usage: true` |
| CI-C05 | the usage-capture declaration | metering | `crates/actions/src/spec.rs:972` (`ActionSpec::captures_usage`) | measured: every `captures_usage` action adds the run budget gate before dispatch |
| CI-C06 | the run spend-budget gate | metering | `crates/actions/src/invoke.rs:1061` (`enforce_run_budget`) | measured: a capturing action is refused without a declared budget (D45) |
| CI-C07 | licence mint and read | licensing | `crates/actions/src/handlers.rs:961` (`licences.get`) | registered; the M5T mint chain is `POST /licenses/...` with the conveyor app key (`docs/plans/merqi/M5T/tool-estate-spec.md` §7) |
| CI-C08 | per-tenant service endpoint and credential order | licensing | `crates/actions/src/service_endpoint/mod.rs:231` (`service_endpoint.set`), `:329` (`get`), `:350` (`list`), `:398` (`delete`) | registered; precedence tenant row → environment → `unconfigured`; credential run alias → tenant `<service>.token` → action secret → none (`tool-estate-spec.md` §2, §5) |
| CI-C09 | metering read surfaces | metering | `crates/actions/src/inference/usage.rs:15` (`inference_usage.report`), `crates/actions/src/integrations/external.rs:276` (`billing.rollup`), `crates/actions/src/metrics/mod.rs:1144` (`billing.summary`), `:658` (`metrics.usage`) | registered (all four actions in the dump) |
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
