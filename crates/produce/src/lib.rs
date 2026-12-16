#![forbid(unsafe_code)]
//! The production family (issue #163, ADR 0007 §Decision).
//!
//! P1 is the contract: the content service the estate calls "content-service" served narrative
//! and script operations over HTTP. That service is at zero replicas and is not coming back as a
//! service — its capabilities become `produce.script`, one action. This crate holds the captured
//! document and the classification of every operation it serves, so the absorption is checked
//! against evidence rather than against a description of the service.
//!
//! The document is committed at `docs/evidence/produce-openapi-2026-11-16.json`, captured from
//! the pinned image by `contract/capture.sh`. [`capture`] exposes it and its digest; the parity
//! test refuses an operation that has no disposition.
//!
//! P2 and P4 add [`manifest`]: the sixteen deliverable blueprints are committed data under
//! `blueprints/`, each an ordered phase list. Loading validates every phase's action against the
//! registered action names and reports, by name and never by dropping, the phases whose action
//! this build does not have yet.

pub mod capture;
pub mod manifest;
pub mod script;
// #2064 (P5): the pure phase→workflow-definition compiler. The action in `conveyor-actions` owns
// the transaction, the publish facts and the run start; this module owns the document shape.
pub mod define;
// #1725 P7 (S8): the production core — the brief, the storyboard and the composed still. Pure
// modules: the actions in `conveyor-actions` own the model and the render queue.
pub mod brief;
pub mod still;
pub mod storyboard;

// #1725 S9: QC and delivery. Pure modules: the actions in `conveyor-actions` collect evidence and
// entries; these modules decide the verdict and the manifest.
pub mod deliver;
pub mod qc;

// #2481 (M5T U5): critique and QA gates. Pure module: judges a critique against its authored
// thresholds and typed gate code so a failing critique is never a silent pass.
pub mod critique;

// #2483: the delivery and publish handoffs. Pure: the delivery phase binds the manifest to the
// project's deliverable record and the publish phase hands a publishable deliverable to
// `youtube.upload`.
pub mod handoff;

// #1725 S11: the model-backed redesign. Pure: the prompt, the answer shape and its validation;
// the action in `conveyor-actions` owns the transport.
pub mod redesign;

// #2347: the model-backed web design. Pure: the prompt, the self-contained HTML answer shape and
// its validation; the actions in `conveyor-actions` own the transport and the stored document.
pub mod webdesign;

// #2775: the Qwen3-TTS speech catalogue — the nine served speaker ids and their display facts. Pure data;
// the action in `conveyor-actions` owns the registration and the wire schema.
pub mod speech;

// #2738 F1: scene-level film storyboards, chapter timelines and the persona-film plan. Pure
// modules: the actions in `conveyor-actions` own the model call and the document store.
pub mod film_plan;
pub mod film_storyboard;
pub mod film_timeline;

// #2748 (F10): the demo package manifest — pure derivation, drift checks, scanning and the
// deterministic archive entry spec; the action in `conveyor-actions` owns persistence.
pub mod package;

// #2746: `produce.scene_plan` — scene list validation, Gherkin feature rendering, readiness matrix
// and deterministic document bytes. Pure; the action in `conveyor-actions` owns document storage.
pub mod scene_plan;

// #2740: the sanitized static-insert contract — pure sanitizer, provenance and stripped counts;
// the actions in `conveyor-actions` own the stored document and the render job.
pub mod static_insert;

// #2739: the scene-keyed voice-over pack — validation, timing math and storyboard alignment.
// Pure: the action in `conveyor-actions` owns synthesis, WAV measurement and document storage.
pub mod vo_pack;

// #2935 P4: the generalised verify-recording judge — ffprobe shape, marks, duration, typed
// findings, secret/private-reference scan and cleanup checks. Pure: the action in
// `conveyor-actions` owns document loading, ffprobe and the stored report.
pub mod verify_recording;
