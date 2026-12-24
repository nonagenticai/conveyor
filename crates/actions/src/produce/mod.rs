#![forbid(unsafe_code)]
//! The production family's compose actions — the w2v production capabilities as conveyor actions
//! (D2, D10; #1725 P7).
//!
//! | Action | What it is |
//! |---|---|
//! | [`script`] | `produce.script` — a storyline and a shot list bound to stable ids and a duration budget |
//! | [`brief`] | `produce.brief` — the production brief a piece is made against |
//! | [`storyboard`] | `produce.storyboard` — per-shot visual direction bound to the script's ids |
//! | [`still`] | `produce.still` — a composed title card, slide or thumbnail rendered to PNG |
//! | [`qc`] | `produce.qc` — judges produced media's measurements against the caller's requirements |
//! | [`deliver`] | `produce.deliver` — assembles a delivery manifest from its active documents |
//! | [`redesign`] | `produce.redesign` — a typed redesign proposal for a captured site |
//! | [`walkthrough`] | `produce.walkthrough` — the detached one-run composer (#1802): record, compile, narrate/mux, upload |
//! | [`demo_film`] | `produce.demo_film` — the detached composed demo film (#2711 U2): slides, clips, stills, narration, captions, marks, deck |
//! | [`blueprint`] | `produce.blueprints` — the sixteen committed production blueprints, served for a client (#2064) |
//! | [`run`] | `produce.run` — compile a committed blueprint into a published workflow and start a run (#2064) |
//! | [`speech_voices`] | `speech.voices` — the Qwen3-TTS speaker catalogue (#2775) |
//! | [`vo_pack`] | `produce.vo_pack` — scene-keyed voice-over WAVs, measured timing manifest and storyboard alignment (#2739) |
//!
//! The four model-backed actions share [`compose`], the one transport in this family. That file is
//! the only one here that speaks HTTP, and it is the one named in
//! `crates/api/tests/externals_declared.rs`: speaking HTTP from a handler bypasses the engine's
//! timeout, breaker, idempotency claim and audit row, so the exemption is a decision, not a detail.
//! The pure half of every action lives in `conveyor-produce` and is tested without a model or a
//! database.
//!
//! ## What the model is and is not trusted with
//!
//! Across the family the rule is the same: the model writes prose. It does not decide identity,
//! order, duration or structure — those are decided locally and bound to the answer by id — and a
//! missing or malformed answer is refused rather than repaired.

mod blueprint;
mod brief;
pub(crate) mod compose;
mod deliver;
mod demo_film;
mod qc;
mod redesign;
mod run;
pub use run::{load_blueprint, procedure_requires_card, stage_action_unknown, unresolved_refusal};
mod script;
// #2416: the script prompt's verbatim-phrase assembly, proved from the integration test.
pub use script::script_system_prompt;
mod still;
mod storyboard;
mod walkthrough;
// #2347: the model-backed web design — a stored, self-contained HTML page.
mod webdesign;

// #2775: the Qwen3-TTS speaker catalogue — registration and the wire schema.
mod speech_voices;
// #2740: the sanitized static-insert capture and still-render actions.
pub mod static_insert;
pub use speech_voices::{VoicesIn, VoicesOut};
// #3554: the demo-film chain and per-leg budgets, proved from the integration test.
pub use demo_film::chain_budgets_ms;

// #2738 F1: scene-level film storyboards, chapter timelines and the persona-film plan.
mod film_plan;
mod film_storyboard;
mod film_timeline;
// #2748 (F10): the demo package manifest, secret scan and deterministic ZIP export.
mod package;
// #2746: `produce.scene_plan` — validated scene and action manifests, Gherkin features, readiness.
mod scene_plan;
// #2739: scene-keyed voice-over synthesis, timing manifest and storyboard alignment.
mod vo_pack;
