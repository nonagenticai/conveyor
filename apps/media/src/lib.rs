//! `apps/media` — the media group of ADR 0006, one crate and **two executor images**.
//!
//! ADR 0007 §1–4 settles the shape: a browser image (Chromium) and an ffmpeg image (ffmpeg,
//! ffprobe, tesseract). Each reference service maps to exactly one image — the one whose heaviest
//! runtime it needs — so no captured route set is split across deployables. The images are **job
//! executors, not HTTP services**: each takes one `runner/v1` instruction (a `kind`, its `params`,
//! named inputs and a closed set of outputs) and exits.
//!
//! Thin operations (`tts_gateway`, `youtube_upload_service`) are not here: ADR 0007 §1 hosts them
//! in `apps/server` beside the job ledger, and `slide_service` is `crates/deck` per §7.

pub mod common;
pub mod contract;

/// Shared static SVG safety validation for the Mermaid executor and content figures.
pub mod svg_safety;

pub mod browser;
pub mod ffmpeg;

/// The timeline render executor (M5V W5): plan, segment graph, concat and the audio master.
pub mod timeline;

/// Pure PNG/JPEG screenshot preparation (crop, split, downscale, re-encode) behind
/// `media.prepare_image` (#2744). It is a library module, not an executor kind: the action runs
/// it in the server process over a stored document's bytes.
pub mod image;
