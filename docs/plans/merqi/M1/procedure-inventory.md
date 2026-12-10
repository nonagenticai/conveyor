---
document: merqi/M1-procedure-inventory
version: 1
status: draft
project: M1
category: architecture-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# M1 — the w2v orchestrator procedure set, for conversion

D2 (owner, 2026-12-04): every w2v analysis or content-creation job is a conveyor project or work
package; the orchestrator's procedures convert to database-resident conveyor procedures,
knowledge and other artefacts. No orchestrator service, scheduler or Studio SPA is a target.
This inventory is the migration source: every production definition with its source path and its
conveyor home, or `dropped` with a reason.

Sources are relative paths inside the read-only w2v orchestrator input (D4), cited as
`w2v-orchestrator:<path>`; the repository is named by public role. The source of truth for the
project-type set is `w2v-orchestrator:src/services/blueprints/registry.py`; the stage definitions
are the `StageSpec` lists in `w2v-orchestrator:src/services/blueprints/*.py`.

## 1. Project types (17 rows)

| ID | Definition | Source | Conveyor conversion target |
|---|---|---|---|
| PR-P01 | project type `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:DAGBlueprint` | blueprint `action_reel` (4 phases: brief, source_ingest, asset_search, render) |
| PR-P02 | project type `app_review` | `w2v-orchestrator:src/services/blueprints/app_review.py:DAGBlueprint` | blueprint `app_review` (4 phases: capture, inspect, analyse, report) |
| PR-P03 | project type `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:DAGBlueprint` | blueprint `audiobook` (3 phases: script, narration, compile) |
| PR-P04 | project type `audit_video` (conveyor-only) | `crates/produce/blueprints/audit_video.json` | blueprint `audit_video` (4 phases: extract_frames, ocr, vision_verification, report); no orchestrator project type measured |
| PR-P05 | project type `course` | `w2v-orchestrator:src/services/blueprints/course.py:DAGBlueprint` | blueprint `course` (4 phases: outline, per_lesson_compilation, stitch, thumbnail) |
| PR-P06 | project type `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` | blueprint `cro_audit` (3 phases: crawl, analyse, report) |
| PR-P07 | project type `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:DAGBlueprint` | blueprint `demo_video` (5 phases: brief, screen_capture, narration, render, publish) |
| PR-P08 | project type `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:DAGBlueprint` | blueprint `generic` (11 phases) |
| PR-P09 | project type `growth_bundle` | `w2v-orchestrator:src/services/blueprints/growth_bundle.py:DAGBlueprint` | blueprint `growth_bundle` (4 phases: crawl, analyse, score, report) |
| PR-P10 | project type `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:DAGBlueprint` | blueprint `lesson` (6 phases) |
| PR-P11 | project type `marketing_scorecard` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` | blueprint `marketing_scorecard` (3 phases: gather, score, report) |
| PR-P12 | project type `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:DAGBlueprint` | blueprint `promo` (5 phases: brief, script, source_ingest, asset_search, render) |
| PR-P13 | project type `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` | blueprint `seo_audit` (3 phases: crawl, analyse, report) |
| PR-P14 | project type `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:DAGBlueprint` | refactor onto blueprint `demo_video` (authored lines/package as brief parameters) |
| PR-P15 | project type `web_design` | `w2v-orchestrator:src/services/blueprints/web_design.py:DAGBlueprint` | blueprint `web_design` (4 phases: capture, redesign, screenshot, deliver) |
| PR-P16 | project type `web_design_v2` | `w2v-orchestrator:src/services/blueprints/web_design_v2.py:DAGBlueprint` | blueprint `web_design_v2` (4 phases: capture, redesign, screenshot, deliver) |
| PR-P17 | project type `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:DAGBlueprint` | blueprint `website_review` (3 phases: capture, analyse, report) |

The measured comparison: **16** orchestrator project types and **16** conveyor blueprints;
**15** are common. The orchestrator has `showcase` (authored demo payloads) with no conveyor
blueprint — it refactors onto `demo_video`. Conveyor has `audit_video` with no orchestrator
project type — the orchestrator's `src/services/stages/audit_video/` directory holds shared base
classes for the seo/cro video chain, not a registered project type.

## 2. Stage/step definitions (140 rows)

| ID | Definition | Source | Conveyor conversion target |
|---|---|---|---|
| PR-P18 | stage `source_ingest` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="source_ingest")` | blueprint `action_reel` phase source_ingest (`webscraper.scrape_bulk`) |
| PR-P19 | stage `footage_probe` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="footage_probe")` | procedure row (M2 storage): probe the supplied footage; calls `media.probe_video` |
| PR-P20 | stage `shot_analysis` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="shot_analysis")` | procedure row (M2 storage): analyse each shot for selection; calls `analyse.video` |
| PR-P21 | stage `segment_select` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="segment_select")` | procedure/knowledge row (M2 storage): select the segments from the analysis |
| PR-P22 | stage `music_select` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="music_select")` | procedure row (M2 storage): select the music from the tenant library; calls `music.list` |
| PR-P23 | stage `cut_plan` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="cut_plan")` | procedure/knowledge row (M2 storage): the cut plan over the selected segments |
| PR-P24 | stage `graphics_design` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="graphics_design")` | procedure row (M2 storage): the overlay graphics design and render; calls `media.record_browser` |
| PR-P25 | stage `narrate` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="narrate")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `produce.speech` |
| PR-P26 | stage `compile` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="compile")` | blueprint `action_reel` phase render (`media.compile_video`) |
| PR-P27 | stage `render_manifest` in `action_reel` | `w2v-orchestrator:src/services/blueprints/action_reel.py:StageSpec(name="render_manifest")` | procedure row (M2 storage): the render/delivery manifest; calls `produce.deliver` |
| PR-P28 | stage `app_inspect` in `app_review` | `w2v-orchestrator:src/services/blueprints/app_review.py:StageSpec(name="app_inspect")` | blueprint `app_review` phase inspect (`analyse.inspect`) |
| PR-P29 | stage `app_critique` in `app_review` | `w2v-orchestrator:src/services/blueprints/app_review.py:StageSpec(name="app_critique")` | blueprint `app_review` phase analyse (`analyse.assess`) |
| PR-P30 | stage `app_review_script` in `app_review` | `w2v-orchestrator:src/services/blueprints/app_review.py:StageSpec(name="app_review_script")` | procedure row (M2 storage): write the review narration; calls `produce.script` |
| PR-P31 | stage `app_review_record` in `app_review` | `w2v-orchestrator:src/services/blueprints/app_review.py:StageSpec(name="app_review_record")` | procedure row (M2 storage): record the app walkthrough; calls `media.record_browser` |
| PR-P32 | stage `app_review_compile` in `app_review` | `w2v-orchestrator:src/services/blueprints/app_review.py:StageSpec(name="app_review_compile")` | procedure row (M2 storage): compile the review video; calls `media.compile_video` |
| PR-P33 | stage `growth_bundle` in `app_review` | `w2v-orchestrator:src/services/blueprints/app_review.py:StageSpec(name="growth_bundle")` | procedure/knowledge row (M2 storage): compose the typed snippet pack from analyse/script outputs |
| PR-P34 | stage `audiobook_ingest` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_ingest")` | procedure row (M2 storage): ingest the manuscript and split it into chapters; calls `documents.ingest` |
| PR-P35 | stage `audiobook_plan` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_plan")` | procedure row (M2 storage): plan chapters, pacing and pronunciation; calls `produce.script` |
| PR-P36 | stage `audiobook_segment` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_segment")` | procedure/knowledge row (M2 storage): segment the manuscript for synthesis |
| PR-P37 | stage `audiobook_cast` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_cast")` | procedure/knowledge row (M2 storage): cast the voices |
| PR-P38 | stage `audiobook_direct` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_direct")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `produce.speech` |
| PR-P39 | stage `audiobook_narrate` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_narrate")` | blueprint `audiobook` phase narration (`produce.speech`) |
| PR-P40 | stage `audiobook_qa` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_qa")` | procedure row (M2 storage): QA the narration against the text; calls `produce.qc` |
| PR-P41 | stage `audiobook_stitch` in `audiobook` | `w2v-orchestrator:src/services/blueprints/audiobook.py:StageSpec(name="audiobook_stitch")` | blueprint `audiobook` phase compile (`media.concat_audio`) |
| PR-P42 | stage `course_outline` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="course_outline")` | blueprint `course` phase outline (`produce.script`) |
| PR-P43 | stage `source_ingest` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="source_ingest")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P44 | stage `media_discovery` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="media_discovery")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media_discovery.search` |
| PR-P45 | stage `course_compile_lessons` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="course_compile_lessons")` | blueprint `course` phase per_lesson_compilation (`media.compile_video`) |
| PR-P46 | stage `course_stitch` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="course_stitch")` | blueprint `course` phase stitch (`media.compile_video`) |
| PR-P47 | stage `growth_bundle` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="growth_bundle")` | procedure/knowledge row (M2 storage): compose the typed snippet pack from analyse/script outputs |
| PR-P48 | stage `ai_image_gen` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="ai_image_gen")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.generate_image` |
| PR-P49 | stage `course_thumbnail` in `course` | `w2v-orchestrator:src/services/blueprints/course.py:StageSpec(name="course_thumbnail")` | blueprint `course` phase thumbnail (`media.thumbnail`) |
| PR-P50 | stage `source_ingest` in `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `source_ingest` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P51 | stage `cro_audit_scan` in `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `cro_audit_scan` generated in the factory) | blueprint `cro_audit` phase crawl (`analyse.site`) |
| PR-P52 | stage `cro_audit_script` in `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `cro_audit_script` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `produce.script` |
| PR-P53 | stage `cro_audit_slides` in `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `cro_audit_slides` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `decks.render` |
| PR-P54 | stage `cro_audit_narrate` in `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `cro_audit_narrate` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `produce.speech` |
| PR-P55 | stage `cro_audit_record` in `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `cro_audit_record` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.record_browser` |
| PR-P56 | stage `cro_audit_compile` in `cro_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `cro_audit_compile` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.compile_video` |
| PR-P57 | stage `demo_video_gen` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="demo_video_gen")` | procedure row (M2 storage): generate the BDD demo suite and narration spine; calls `media.run_gherkin` |
| PR-P58 | stage `script_doctor` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="script_doctor")` | procedure row (M2 storage): the script quality loop (evaluator over the line spine); calls `produce.script` |
| PR-P59 | stage `source_ingest` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="source_ingest")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P60 | stage `claim_finish` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="claim_finish")` | procedure/knowledge row (M2 storage): the claim-softening loop before publish |
| PR-P61 | stage `retention_plan` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="retention_plan")` | procedure/knowledge row (M2 storage): the hook/retention evaluator and its knowledge |
| PR-P62 | stage `reconcile_timeline` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="reconcile_timeline")` | procedure/knowledge row (M2 storage): the timeline reconciliation between script, narration and footage |
| PR-P63 | stage `voice_director` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="voice_director")` | procedure/knowledge row (M2 storage): the narration performance direction (voice, pace, emphasis) |
| PR-P64 | stage `demo_video_narrate` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="demo_video_narrate")` | blueprint `demo_video` phase narration (`produce.speech`) |
| PR-P65 | stage `demo_video_record` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="demo_video_record")` | blueprint `demo_video` phase screen_capture (`media.record_browser`) |
| PR-P66 | stage `demo_video_footage_direction` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="demo_video_footage_direction")` | procedure/knowledge row (M2 storage): the footage direction brief |
| PR-P67 | stage `demo_video_compile` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="demo_video_compile")` | blueprint `demo_video` phase render (`media.compile_video`) |
| PR-P68 | stage `demo_video_footage_critique` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="demo_video_footage_critique")` | procedure row (M2 storage): the footage quality read; calls `analyse.video` |
| PR-P69 | stage `demo_video_encode_master` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="demo_video_encode_master")` | procedure row (M2 storage): the encode-to-master step; calls `media.compile_video` |
| PR-P70 | stage `final_critique` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="final_critique")` | procedure row (M2 storage): the final deliverable quality read; calls `produce.qc` |
| PR-P71 | stage `growth_bundle` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="growth_bundle")` | procedure/knowledge row (M2 storage): compose the typed snippet pack from analyse/script outputs |
| PR-P72 | stage `render_manifest` in `demo_video` | `w2v-orchestrator:src/services/blueprints/demo_video.py:StageSpec(name="render_manifest")` | procedure row (M2 storage): the render/delivery manifest; calls `produce.deliver` |
| PR-P73 | stage `brief_intake` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="brief_intake")` | blueprint `generic` phase brief (`produce.brief`) |
| PR-P74 | stage `script_draft` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="script_draft")` | blueprint `generic` phase script (`produce.script`) |
| PR-P75 | stage `storyboard_draft` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="storyboard_draft")` | blueprint `generic` phase storyboard (`produce.storyboard`) |
| PR-P76 | stage `narrate` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="narrate")` | blueprint `generic` phase narration (`produce.speech`) |
| PR-P77 | stage `video_render` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="video_render")` | blueprint `generic` phase render (`media.compile_video`) |
| PR-P78 | stage `ai_image_gen` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="ai_image_gen")` | blueprint `generic` phase stills (`media.generate_image`) |
| PR-P79 | stage `ai_video_gen` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="ai_video_gen")` | blueprint `generic` phase generated_video (`media.produce_video`) consumed after `media.generate_video` |
| PR-P80 | stage `motion_graphics_gen` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="motion_graphics_gen")` | blueprint `generic` phase motion_graphics (`media.record_browser`) |
| PR-P81 | stage `source_ingest` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="source_ingest")` | blueprint `generic` phase source_ingest (`webscraper.scrape_bulk`) |
| PR-P82 | stage `media_discovery` in `generic` | `w2v-orchestrator:src/services/blueprints/generic.py:StageSpec(name="media_discovery")` | blueprint `generic` phase asset_search (`media_discovery.search`) |
| PR-P83 | stage `growth_bundle` in `growth_bundle` | `w2v-orchestrator:src/services/blueprints/growth_bundle.py:StageSpec(name="growth_bundle")` | procedure/knowledge row (M2 storage): compose the typed snippet pack from analyse/script outputs |
| PR-P84 | stage `lesson_script` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="lesson_script")` | blueprint `lesson` phase script (`produce.script`) |
| PR-P85 | stage `lesson_slides` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="lesson_slides")` | blueprint `lesson` phase slides (`decks.render`) |
| PR-P86 | stage `lesson_narrate` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="lesson_narrate")` | blueprint `lesson` phase narration (`produce.speech`) |
| PR-P87 | stage `ai_image_gen` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="ai_image_gen")` | blueprint `lesson` phase stills (`media.generate_image`) |
| PR-P88 | stage `lesson_record` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="lesson_record")` | blueprint `lesson` phase record (`media.record_browser`) |
| PR-P89 | stage `lesson_compile` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="lesson_compile")` | blueprint `lesson` phase compile (`media.compile_video`) |
| PR-P90 | stage `ai_video_gen` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="ai_video_gen")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.generate_video` |
| PR-P91 | stage `source_ingest` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="source_ingest")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P92 | stage `media_discovery` in `lesson` | `w2v-orchestrator:src/services/blueprints/lesson.py:StageSpec(name="media_discovery")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media_discovery.search` |
| PR-P93 | stage `source_ingest` in `marketing_scorecard` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `source_ingest` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P94 | stage `marketing_scorecard_scan` in `marketing_scorecard` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `marketing_scorecard_scan` generated in the factory) | blueprint `marketing_scorecard` phase gather (`analyse.brand`) and score (`analyse.content`) |
| PR-P95 | stage `promo_analyze` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_analyze")` | procedure row (M2 storage): extract the typed insights from the brief; calls `analyse.content` |
| PR-P96 | stage `promo_script` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_script")` | blueprint `promo` phase script (`produce.script`) |
| PR-P97 | stage `promo_storyboard` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_storyboard")` | procedure/knowledge row (M2 storage): draft the promo storyboard |
| PR-P98 | stage `promo_narrate` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_narrate")` | procedure row (M2 storage): narrate the promo; calls `produce.speech` |
| PR-P99 | stage `promo_render` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_render")` | blueprint `promo` phase render (`media.compile_video`) |
| PR-P100 | stage `promo_footage_critique` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_footage_critique")` | procedure row (M2 storage): read the footage quality; calls `analyse.video` |
| PR-P101 | stage `promo_review` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_review")` | procedure row (M2 storage): review the assembled promo; calls `analyse.assess` |
| PR-P102 | stage `growth_bundle` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="growth_bundle")` | procedure/knowledge row (M2 storage): compose the typed snippet pack from analyse/script outputs |
| PR-P103 | stage `promo_image_prompts` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_image_prompts")` | procedure row (M2 storage): write the per-shot image prompts; calls `media.generate_image` |
| PR-P104 | stage `ai_image_gen` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="ai_image_gen")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.generate_image` |
| PR-P105 | stage `promo_visual_director` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_visual_director")` | procedure/knowledge row (M2 storage): direct the visuals |
| PR-P106 | stage `promo_slides` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_slides")` | procedure row (M2 storage): render the per-line slides; calls `decks.render` |
| PR-P107 | stage `promo_footage_direction` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_footage_direction")` | procedure/knowledge row (M2 storage): direct the footage |
| PR-P108 | stage `promo_sound_director` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_sound_director")` | procedure/knowledge row (M2 storage): direct the sound |
| PR-P109 | stage `promo_html` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_html")` | procedure row (M2 storage): render the HTML segments; calls `media.render_html` |
| PR-P110 | stage `ai_video_gen` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="ai_video_gen")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.generate_video` |
| PR-P111 | stage `promo_motion_brief` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="promo_motion_brief")` | procedure row (M2 storage): write the motion brief; calls `media.record_browser` |
| PR-P112 | stage `motion_graphics_gen` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="motion_graphics_gen")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.record_browser` |
| PR-P113 | stage `site_capture` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="site_capture")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `analyse.site` |
| PR-P114 | stage `source_ingest` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="source_ingest")` | blueprint `promo` phase source_ingest (`webscraper.scrape_bulk`) |
| PR-P115 | stage `media_discovery` in `promo` | `w2v-orchestrator:src/services/blueprints/promo.py:StageSpec(name="media_discovery")` | blueprint `promo` phase asset_search (`media_discovery.search`) |
| PR-P116 | stage `source_ingest` in `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `source_ingest` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P117 | stage `seo_audit_scan` in `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `seo_audit_scan` generated in the factory) | blueprint `seo_audit` phase crawl (`analyse.site`) |
| PR-P118 | stage `seo_audit_script` in `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `seo_audit_script` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `produce.script` |
| PR-P119 | stage `seo_audit_slides` in `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `seo_audit_slides` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `decks.render` |
| PR-P120 | stage `seo_audit_narrate` in `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `seo_audit_narrate` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `produce.speech` |
| PR-P121 | stage `seo_audit_record` in `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `seo_audit_record` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.record_browser` |
| PR-P122 | stage `seo_audit_compile` in `seo_audit` | `w2v-orchestrator:src/services/blueprints/audit_family.py:build_audit_blueprint` (stage `seo_audit_compile` generated in the factory) | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.compile_video` |
| PR-P123 | stage `demo_video_gen` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_gen")` | procedure row (M2 storage): generate the BDD demo suite and narration spine; calls `media.run_gherkin` |
| PR-P124 | stage `script_doctor` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="script_doctor")` | procedure row (M2 storage): the script quality loop (evaluator over the line spine); calls `produce.script` |
| PR-P125 | stage `source_ingest` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="source_ingest")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P126 | stage `claim_finish` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="claim_finish")` | procedure/knowledge row (M2 storage): the claim-softening loop before publish |
| PR-P127 | stage `retention_plan` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="retention_plan")` | procedure/knowledge row (M2 storage): the hook/retention evaluator and its knowledge |
| PR-P128 | stage `reconcile_timeline` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="reconcile_timeline")` | procedure/knowledge row (M2 storage): the timeline reconciliation between script, narration and footage |
| PR-P129 | stage `voice_director` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="voice_director")` | procedure/knowledge row (M2 storage): the narration performance direction (voice, pace, emphasis) |
| PR-P130 | stage `demo_video_narrate` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_narrate")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `produce.speech` |
| PR-P131 | stage `demo_video_record` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_record")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.record_browser` |
| PR-P132 | stage `showcase_slides` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="showcase_slides")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `decks.render` |
| PR-P133 | stage `demo_video_sound_director` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_sound_director")` | procedure/knowledge row (M2 storage): the sound direction brief |
| PR-P134 | stage `demo_video_footage_direction` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_footage_direction")` | procedure/knowledge row (M2 storage): the footage direction brief |
| PR-P135 | stage `demo_video_compile` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_compile")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media.compile_video` |
| PR-P136 | stage `demo_video_footage_critique` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_footage_critique")` | procedure row (M2 storage): the footage quality read; calls `analyse.video` |
| PR-P137 | stage `demo_video_encode_master` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="demo_video_encode_master")` | procedure row (M2 storage): the encode-to-master step; calls `media.compile_video` |
| PR-P138 | stage `final_critique` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="final_critique")` | procedure row (M2 storage): the final deliverable quality read; calls `produce.qc` |
| PR-P139 | stage `growth_bundle` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="growth_bundle")` | procedure/knowledge row (M2 storage): compose the typed snippet pack from analyse/script outputs |
| PR-P140 | stage `render_manifest` in `showcase` | `w2v-orchestrator:src/services/blueprints/showcase.py:StageSpec(name="render_manifest")` | procedure row (M2 storage): the render/delivery manifest; calls `produce.deliver` |
| PR-P141 | stage `web_design` in `web_design` | `w2v-orchestrator:src/services/blueprints/web_design.py:StageSpec(name="web_design")` | blueprint `web_design` phase redesign (`produce.redesign`) and screenshot (`media.render_html`) in one stage |
| PR-P142 | stage `brand_extract` in `web_design_v2` | `w2v-orchestrator:src/services/blueprints/web_design_v2.py:StageSpec(name="brand_extract")` | procedure row (M2 storage): extract the brand from the site; calls `analyse.brand` |
| PR-P143 | stage `design` in `web_design_v2` | `w2v-orchestrator:src/services/blueprints/web_design_v2.py:StageSpec(name="design")` | blueprint `web_design_v2` phase redesign (`produce.redesign`) |
| PR-P144 | stage `verify` in `web_design_v2` | `w2v-orchestrator:src/services/blueprints/web_design_v2.py:StageSpec(name="verify")` | procedure row (M2 storage): verify the design against the brief; calls `produce.qc` |
| PR-P145 | stage `assemble` in `web_design_v2` | `w2v-orchestrator:src/services/blueprints/web_design_v2.py:StageSpec(name="assemble")` | blueprint `web_design_v2` phase deliver (`produce.deliver`) |
| PR-P146 | stage `website_critique` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_critique")` | blueprint `website_review` phase analyse (`analyse.assess`) |
| PR-P147 | stage `website_redesign` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_redesign")` | procedure row (M2 storage): design the site redesign; calls `produce.redesign` |
| PR-P148 | stage `website_review_script` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_review_script")` | procedure row (M2 storage): write the review narration; calls `produce.script` |
| PR-P149 | stage `website_review_record` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_review_record")` | procedure row (M2 storage): record the review; calls `media.record_browser` |
| PR-P150 | stage `site_capture` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="site_capture")` | blueprint `website_review` phase capture (`analyse.site`) |
| PR-P151 | stage `source_ingest` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="source_ingest")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `webscraper.scrape_bulk` |
| PR-P152 | stage `media_discovery` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="media_discovery")` | procedure row (M2 storage): convert the stage ordering and parameters; calls `media_discovery.search` |
| PR-P153 | stage `website_review_visual_director` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_review_visual_director")` | procedure row (M2 storage): direct the visuals; calls `analyse.assess` |
| PR-P154 | stage `website_review_slide_plan` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_review_slide_plan")` | procedure row (M2 storage): plan the slides; calls `analyse.assess` |
| PR-P155 | stage `website_review_slides` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_review_slides")` | procedure row (M2 storage): render the slides; calls `decks.render` |
| PR-P156 | stage `website_review_compile` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="website_review_compile")` | procedure row (M2 storage): compile the review video; calls `media.compile_video` |
| PR-P157 | stage `growth_bundle` in `website_review` | `w2v-orchestrator:src/services/blueprints/website_review.py:StageSpec(name="growth_bundle")` | procedure/knowledge row (M2 storage): compose the typed snippet pack from analyse/script outputs |

## 3. Authoring presets — the deliverable style templates (5 rows)

| ID | Definition | Source | Conveyor conversion target |
|---|---|---|---|
| PR-P158 | authoring preset `default` | `w2v-orchestrator:src/services/planning/presets.py:Preset(name="default")` + `src/services/planning/presets/default.yaml` | knowledge row (M2 storage): the `default` style knobs (150 wpm, −16 LUFS, neutral, 2 voices, dialogue on, cut, autopilot); no conveyor preset exists today |
| PR-P159 | authoring preset `launch_film_punchy` | `w2v-orchestrator:src/services/planning/presets.py:Preset(name="launch_film_punchy")` + `src/services/planning/presets/launch_film_punchy.yaml` | knowledge row (M2 storage): the `launch_film_punchy` style knobs (165 wpm, −14 LUFS, energetic, 2 voices, dialogue on, cut, autopilot); no conveyor preset exists today |
| PR-P160 | authoring preset `explainer_calm` | `w2v-orchestrator:src/services/planning/presets.py:Preset(name="explainer_calm")` + `src/services/planning/presets/explainer_calm.yaml` | knowledge row (M2 storage): the `explainer_calm` style knobs (135 wpm, −16 LUFS, calm, 1 voice, dialogue off, dissolve, preview); no conveyor preset exists today |
| PR-P161 | authoring preset `demo_forward` | `w2v-orchestrator:src/services/planning/presets.py:Preset(name="demo_forward")` + `src/services/planning/presets/demo_forward.yaml` | knowledge row (M2 storage): the `demo_forward` style knobs (155 wpm, −15 LUFS, confident, 2 voices, dialogue on, cut, preview); no conveyor preset exists today |
| PR-P162 | authoring preset `founder_story` | `w2v-orchestrator:src/services/planning/presets.py:Preset(name="founder_story")` + `src/services/planning/presets/founder_story.yaml` | knowledge row (M2 storage): the `founder_story` style knobs (145 wpm, −16 LUFS, warm, 1 voice, dialogue off, dissolve, careful); no conveyor preset exists today |

## 4. Prompt templates (21 rows)

| ID | Definition | Source | Conveyor conversion target |
|---|---|---|---|
| PR-P163 | prompt template `analysis/site_analysis.md` | `w2v-orchestrator:templates/analysis/site_analysis.md` | knowledge row (M2 storage): the site-analysis prompt; a template in a repository file is out of contract (D2) |
| PR-P164 | prompt template `editing/video_edit_plan.md` | `w2v-orchestrator:templates/editing/video_edit_plan.md` | knowledge row (M2 storage): the video edit-plan prompt; a template in a repository file is out of contract (D2) |
| PR-P165 | prompt template `scripts/base_prompt.md` | `w2v-orchestrator:templates/scripts/base_prompt.md` | knowledge row (M2 storage): the shared script prompt; a template in a repository file is out of contract (D2) |
| PR-P166 | prompt template `scripts/about.md` | `w2v-orchestrator:templates/scripts/about.md` | knowledge row (M2 storage): the about-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P167 | prompt template `scripts/blog_index.md` | `w2v-orchestrator:templates/scripts/blog_index.md` | knowledge row (M2 storage): the blog-index script prompt; a template in a repository file is out of contract (D2) |
| PR-P168 | prompt template `scripts/blog_post.md` | `w2v-orchestrator:templates/scripts/blog_post.md` | knowledge row (M2 storage): the blog-post script prompt; a template in a repository file is out of contract (D2) |
| PR-P169 | prompt template `scripts/contact.md` | `w2v-orchestrator:templates/scripts/contact.md` | knowledge row (M2 storage): the contact-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P170 | prompt template `scripts/dashboard.md` | `w2v-orchestrator:templates/scripts/dashboard.md` | knowledge row (M2 storage): the dashboard script prompt; a template in a repository file is out of contract (D2) |
| PR-P171 | prompt template `scripts/documentation.md` | `w2v-orchestrator:templates/scripts/documentation.md` | knowledge row (M2 storage): the documentation script prompt; a template in a repository file is out of contract (D2) |
| PR-P172 | prompt template `scripts/faq.md` | `w2v-orchestrator:templates/scripts/faq.md` | knowledge row (M2 storage): the FAQ script prompt; a template in a repository file is out of contract (D2) |
| PR-P173 | prompt template `scripts/form_page.md` | `w2v-orchestrator:templates/scripts/form_page.md` | knowledge row (M2 storage): the form-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P174 | prompt template `scripts/gallery.md` | `w2v-orchestrator:templates/scripts/gallery.md` | knowledge row (M2 storage): the gallery script prompt; a template in a repository file is out of contract (D2) |
| PR-P175 | prompt template `scripts/generic.md` | `w2v-orchestrator:templates/scripts/generic.md` | knowledge row (M2 storage): the generic-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P176 | prompt template `scripts/homepage.md` | `w2v-orchestrator:templates/scripts/homepage.md` | knowledge row (M2 storage): the homepage script prompt; a template in a repository file is out of contract (D2) |
| PR-P177 | prompt template `scripts/landing.md` | `w2v-orchestrator:templates/scripts/landing.md` | knowledge row (M2 storage): the landing-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P178 | prompt template `scripts/login.md` | `w2v-orchestrator:templates/scripts/login.md` | knowledge row (M2 storage): the login-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P179 | prompt template `scripts/pricing.md` | `w2v-orchestrator:templates/scripts/pricing.md` | knowledge row (M2 storage): the pricing-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P180 | prompt template `scripts/product_listing.md` | `w2v-orchestrator:templates/scripts/product_listing.md` | knowledge row (M2 storage): the product-listing script prompt; a template in a repository file is out of contract (D2) |
| PR-P181 | prompt template `scripts/product_page.md` | `w2v-orchestrator:templates/scripts/product_page.md` | knowledge row (M2 storage): the product-page script prompt; a template in a repository file is out of contract (D2) |
| PR-P182 | prompt template `storyline/chapter_structure.md` | `w2v-orchestrator:templates/storyline/chapter_structure.md` | knowledge row (M2 storage): the chapter-structure prompt; a template in a repository file is out of contract (D2) |
| PR-P183 | prompt template `storyline/storyline_development.md` | `w2v-orchestrator:templates/storyline/storyline_development.md` | knowledge row (M2 storage): the storyline-development prompt; a template in a repository file is out of contract (D2) |

## 5. Summary

| Fact | Measured value |
|---|---|
| orchestrator project types | 16 |
| conveyor blueprints | 16 (15 common, 1 conveyor-only `audit_video`) |
| orchestrator-only project type | 1 (`showcase`, refactored onto `demo_video`) |
| `StageSpec` definitions | 140 |
| stage directories / `.py` files in the 16 blueprint dirs | 18 / 141 |
| stage files carrying the 9 shared primitive names | 46 |
| authoring presets | 5 |
| prompt templates | 21 |
| rows with a `dropped` target | 0 — every definition has a named conveyor home or conversion step |

The conversion rule: a stage whose operation is a registered action targets the blueprint phase
that binds it; a stage with no phase targets a procedure row (M2 storage) that calls the action;
pure direction/selection/planning stages target a procedure or knowledge row. No stage is ported
as code.
