//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "brief.rs"]
mod brief;
#[path = "capture_stages.rs"]
mod capture_stages;
#[path = "content_flows_capture.rs"]
mod content_flows_capture;
#[path = "content_flows_critique.rs"]
mod content_flows_critique;
#[path = "content_flows_delivery.rs"]
mod content_flows_delivery;
#[path = "content_flows_narration.rs"]
mod content_flows_narration;
#[path = "content_flows_render.rs"]
mod content_flows_render;
#[path = "content_flows_script_direction.rs"]
mod content_flows_script_direction;
#[path = "content_flows_slides.rs"]
mod content_flows_slides;
#[path = "deck_stages.rs"]
mod deck_stages;
#[path = "define.rs"]
mod define;
#[path = "deliver.rs"]
mod deliver;
#[path = "family_video_action_reel.rs"]
mod family_video_action_reel;
#[path = "family_video_audiobook.rs"]
mod family_video_audiobook;
#[path = "family_video_course.rs"]
mod family_video_course;
#[path = "family_video_demo_video.rs"]
mod family_video_demo_video;
#[path = "family_video_generic.rs"]
mod family_video_generic;
#[path = "family_video_lesson.rs"]
mod family_video_lesson;
#[path = "family_video_live_chain.rs"]
mod family_video_live_chain;
#[path = "family_video_promo.rs"]
mod family_video_promo;
#[path = "family_video_showcase.rs"]
mod family_video_showcase;
#[path = "family_video_smoke.rs"]
mod family_video_smoke;
#[path = "family_video_voice.rs"]
mod family_video_voice;
#[path = "film_plan.rs"]
mod film_plan;
#[path = "film_storyboard.rs"]
mod film_storyboard;
#[path = "film_timeline.rs"]
mod film_timeline;
#[path = "manifest.rs"]
mod manifest;
#[path = "parity.rs"]
mod parity;
#[path = "procedure_rows.rs"]
mod procedure_rows;
#[path = "qc.rs"]
mod qc;
#[path = "script.rs"]
mod script;
#[path = "speech_catalogue.rs"]
mod speech_catalogue;
#[path = "static_insert.rs"]
mod static_insert;
#[path = "still.rs"]
mod still;
#[path = "storyboard.rs"]
mod storyboard;
#[path = "vo_pack.rs"]
mod vo_pack;

#[path = "family_support/mod.rs"]
mod family_support;
