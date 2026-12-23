//! Merged integration-test binary: every direct tests/*.rs file is a module (issue #1893).

#[path = "analysis_refusals.rs"]
mod analysis_refusals;
#[path = "artefact_write.rs"]
mod artefact_write;
#[path = "audio_layers.rs"]
mod audio_layers;
#[path = "browser_e2e.rs"]
mod browser_e2e;
#[path = "browser_job.rs"]
mod browser_job;
#[path = "browser_produce.rs"]
mod browser_produce;
#[path = "browser_record.rs"]
mod browser_record;
#[path = "caption_overlay.rs"]
mod caption_overlay;
#[path = "chrome_mock.rs"]
mod chrome_mock;
#[path = "compile_fidelity.rs"]
mod compile_fidelity;
#[path = "composition.rs"]
mod composition;
#[path = "drawn_text.rs"]
mod drawn_text;
#[path = "film_robustness.rs"]
mod film_robustness;
#[path = "gherkin_refusals.rs"]
mod gherkin_refusals;
#[path = "inspect.rs"]
mod inspect;
#[path = "keybind_gap_media.rs"]
mod keybind_gap_media;
#[path = "keybind_gap_media_mux.rs"]
mod keybind_gap_media_mux;
#[path = "keybind_gap_media_record.rs"]
mod keybind_gap_media_record;
#[path = "loudness_captions.rs"]
mod loudness_captions;
#[path = "media_residuals.rs"]
mod media_residuals;
#[path = "music_bed.rs"]
mod music_bed;
#[path = "parity.rs"]
mod parity;
#[path = "render_frame.rs"]
mod render_frame;
#[path = "render_timeline.rs"]
mod render_timeline;
#[path = "selector_probe.rs"]
mod selector_probe;
#[path = "steps_poll.rs"]
mod steps_poll;
#[path = "timeline_threads.rs"]
mod timeline_threads;
