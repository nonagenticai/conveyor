#![forbid(unsafe_code)]
//! `produce.demo_film` — the composed demo-film action (#2711 U2, P2).
//!
//! One detached invocation composes an ordered chapter list (animated slides, recorded video
//! clips and held stills) into a single film with per-chapter narration, captions (soft
//! `mov_text` subtitles or burned into the picture), SRT/VTT sidecar documents, aligned marks, a
//! chapters summary and — when a deck is supplied — a standalone `.pptx` + `.pdf` deck.
//!
//! ## The chain
//!
//! 1. validate the whole input before any side effect: chapters non-empty, each kind known, each
//!    source present and resolvable, each duration valid, each narration naming exactly one of
//!    `text` and `audio_document`, the output shape within the timeline executor's bounds;
//! 2. preflight every named document (clip/still sources, supplied narration audio documents,
//!    deck image documents) so a missing or wrong-typed document is a typed field-scoped refusal
//!    before any synthesis, job or object is written; clip sources are probed against their
//!    decoded length so an impossible trim window is refused and a short clip is conformed to
//!    the declared duration (the timeline renderer freeze-pads the last frame);
//! 3. synthesise each text narration through the registered `produce.speech` action (supplied
//!    `audio_document` narrations skip synthesis entirely);
//! 4. measure each narration audio document (WAV by header, MP3/OGG/FLAC by `ffprobe`) and
//!    stretch its chapter to the narration when the narration runs longer than the chapter's
//!    declared `seconds`; the stretch factor aligns chapter marks and caption cues to the final
//!    timeline;
//! 5. render every `slide` chapter through the registered `decks.animate` action (`assemble:
//!    false`) into one motion clip per chapter;
//! 6. build one `studio.render-plan/1` document with one segment per chapter — the chapter's
//!    picture on the video track and its narration (when present) on the audio track — and
//!    enqueue `media.render_timeline` at final quality, then store its film artefact;
//! 7. when any chapter carries caption text, export `srt` and `vtt` sidecar documents through
//!    `media.export_captions` and add the soft `mov_text` subtitle stream through
//!    `media.mux_video` (which now accepts a subtitle-only mux and preserves the rendered
//!    film's audio);
//! 8. store the marks JSON document and, for a `deck` block, store the standalone `.pptx` and
//!    `.pdf` documents through the registered `media.generate_deck` action.
//!
//! The composer never builds an ffmpeg invocation or a deck package itself: every leg is the
//! registered action's own enqueue/validation path, exactly as `produce.walkthrough` and
//! `decks.animate` do.
//!
//! ## Simplified in this slice
//!
//! - The timeline renderer's encoder contract is fixed at H.264 CRF 18 / 48 kHz stereo AAC, so
//!   `output.codec` must be `h264` and `output.crf` must be `18`; any other value is refused by
//!   field rather than silently ignored.
//! - A `slide` chapter names a `deck` slide (0-based index or exact title) with a text layout
//!   (`title`, `bullets`, `notes`); an `image` deck slide is refused for a film chapter (it is
//!   emitted in the standalone deck instead) while a `still` chapter holds an image document.
//! - `trim` on a `clip` chapter is either a source window (`start_seconds` / `end_seconds`) or
//!   an idle-span removal between two of the chapter's marks (`from_mark` / `to_mark`). Mark
//!   trim removes the span from the rendered clip, shortens the chapter by its duration and
//!   shifts later marks, captions and chapters on the final timeline by the removed duration.
//! - Per-chapter `transition` drives the cross-segment video transition into the chapter:
//!   `cut` (no overlap), `fade`, `wipe` (ffmpeg `wipeleft`) and `dissolve` overlap consecutive
//!   segments by a fixed 500 ms (45 000 ticks at 90 000/s), shortening the film by the overlap;
//!   `push`, `cover` and `uncover` are refused for video (`chapters.N.transition`,
//!   `invalid_value`), and a non-cut transition on chapter 0 has no previous chapter to enter
//!   from. A slide chapter carries the supported transition into its slide animation metadata
//!   (`transitions["slide_1"]`, 500 ms for non-cut).
//! - Per-chapter `animation` is validated against the chapter's single-slide deck (`slide_1`)
//!   and reaches the animated clip's motion plan/page as per-shape entrances and a slide
//!   transition; the same metadata is re-keyed onto the chapter's deck slide in the standalone
//!   `.pptx`/`.pdf`, so both outputs agree. A chapter animation that conflicts with
//!   `deck.animation` for the same slide is a typed `animation_conflict` refusal.
//! - A resolved `deck.theme` profile reaches the animated slide page complete (all palette
//!   roles, surface, border, font family and radius) as well as the standalone deck.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use base64::Engine as _;
use conveyor_domain::TenantId;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, FieldError, HandlerOutput,
    HandlerRef, SchemaRef, Scope, Tenancy,
};

/// The action's name: the composed demo-film verb.
pub const ACTION: &str = "produce.demo_film";

/// The action's budget; every job wait is bounded strictly inside it.
///
/// The real 77-chapter v2 film has nine animated slides rendered one at a time on a 500m browser
/// runner; measured 2026-12-24, a 17.9 s slide took over five minutes, and the 2,827 slide frames
/// alone need roughly 43 minutes before the render, captions and mux legs. 100 minutes leaves
/// headroom for the whole chain.
pub const TIMEOUT_MS: u32 = 6_000_000;

/// The chain stops this long before the engine's own deadline.
const SAFETY_MARGIN_MS: u64 = 30_000;

/// Per-leg wait ceilings (each capped by the chain deadline).
const SPEECH_BUDGET_MS: u64 = 600_000;
const SLIDE_BUDGET_MS: u64 = 900_000;
const RENDER_BUDGET_MS: u64 = 2_400_000;
const CAPTIONS_BUDGET_MS: u64 = 600_000;
const MUX_BUDGET_MS: u64 = 1_200_000;

/// The chain ceiling followed by the speech, slide, render, captions and mux legs, in ms.
pub fn chain_budgets_ms() -> [u64; 6] {
    [
        u64::from(TIMEOUT_MS),
        SPEECH_BUDGET_MS,
        SLIDE_BUDGET_MS,
        RENDER_BUDGET_MS,
        CAPTIONS_BUDGET_MS,
        MUX_BUDGET_MS,
    ]
}

/// How often the job store is read while waiting.
const POLL_INTERVAL_MS: u64 = 500;

/// The registered actions this composer dispatches.
const SPEECH_ACTION: &str = "produce.speech";
const DECKS_ANIMATE: &str = "decks.animate";
const RENDER_TIMELINE: &str = "media.render_timeline";
const EXPORT_CAPTIONS: &str = "media.export_captions";
const MUX_VIDEO: &str = "media.mux_video";
const GENERATE_DECK: &str = "media.generate_deck";

/// The timeline executor's one timebase (90 000 ticks per second).
const TICKS_PER_SECOND: f64 = 90_000.0;
/// The fixed overlap of a cross-segment video transition: 500 ms at 90 000 ticks/s.
const TRANSITION_OVERLAP_TICKS: u64 = 45_000;
/// The shortest adjacent chapter a 500 ms transition can overlap without taking more than half of
/// either side (2 × 45 000 ticks = 90 000 ticks = 1.0 s).
const MIN_TRANSITION_CHAPTER_SECONDS: f64 = 1.0;
/// The timeline renderer's audio contract.
const SAMPLE_RATE: u32 = 48_000;
/// The default integrated loudness target (LUFS) of the timeline audio contract.
const MASTER_LUFS: f64 = -14.0;
/// The default true-peak ceiling (dBTP) of the timeline audio contract.
const MASTER_TRUE_PEAK_DB: f64 = -1.0;
/// The rendered (pre-subtitle) film artefact name.
const FILM_RENDER_NAME: &str = "demo-film-render.mp4";
/// The final film (soft-subtitled when captions exist) artefact name.
const FILM_NAME: &str = "demo-film.mp4";
/// The chapter duration when the caller names none.
const DEFAULT_CHAPTER_SECONDS: f64 = 5.0;
/// The slide duration bounds `decks.animate` enforces.
const MIN_SLIDE_MS: f64 = 100.0;
const MAX_SLIDE_MS: f64 = 120_000.0;
/// The narration cap `produce.speech`'s route enforces.
const NARRATION_MAX_CHARS: usize = 10_000;
/// The speaking rates the speech route accepts.
const SPEECH_SPEEDS: std::ops::RangeInclusive<f64> = 0.5..=2.0;
/// The deck text caps (`conveyor-deck`).
const MAX_DECK_TEXT_CHARS: usize = 1000;
const MAX_DECK_SLIDES: usize = 100;

const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
const JPEG_MAGIC: [u8; 3] = [0xff, 0xd8, 0xff];

// ── the input ─────────────────────────────────────────────────────────────────────────────

/// `produce.demo_film` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DemoFilmIn {
    /// The ordered chapters the film plays, in timeline order; at least one. Pass exactly one of
    /// `chapters` (non-empty) and `timeline_document`.
    #[serde(default)]
    pub chapters: Vec<ChapterIn>,
    /// A stored `produce.film_timeline` document (`film.timeline/1`): its resolved chapters are
    /// mapped to the film's chapters. Pass exactly one of `chapters` and `timeline_document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeline_document: Option<Uuid>,
    /// The management deck: its slides are referenced by `slide` chapters and it is emitted as a
    /// standalone `.pptx` + `.pdf` when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<DeckIn>,
    /// The film's geometry, cadence and encoder shape; every member has a default.
    #[serde(default)]
    pub output: OutputIn,
}

/// One chapter of the film.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChapterIn {
    /// `slide`, `clip` or `still`.
    pub kind: String,
    /// The chapter's source: a deck slide index/title (`slide`), or a stored document id
    /// (`clip` video, `still` image).
    pub source: String,
    /// The chapter's declared duration in seconds; absent defaults to 5 (or a clip's trimmed
    /// length). A longer narration stretches the chapter to the narration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
    /// The chapter's narration: text to synthesise through `produce.speech`, or a supplied
    /// `audio/wav`, `audio/mpeg`, `audio/ogg` or `audio/flac` document. Pass exactly one of
    /// `text` and `audio_document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narration: Option<NarrationIn>,
    /// The slide's entrance animation/transition metadata (slide chapters only), keyed to the
    /// chapter's single-slide deck (`slide_1`). It drives the animated clip's motion page and is
    /// re-keyed onto the chapter's slide in the standalone deck.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<conveyor_deck::AnimationMetadata>,
    /// The cross-segment transition into this chapter: `cut`, `fade`, `wipe` or `dissolve`. A
    /// non-cut transition overlaps the previous chapter by 500 ms; chapter 0 cannot carry one.
    /// `push`, `cover` and `uncover` are refused for video. On a slide chapter the supported
    /// transition is also carried into the slide's animation metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition: Option<String>,
    /// The caption cue text for this chapter; absent means the chapter carries no cue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions: Option<String>,
    /// Chapter-local marks, in declared-chapter seconds; the composer stretches them with the
    /// chapter and offsets them onto the final timeline.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<MarkIn>,
    /// A source trim on a `clip` chapter: seconds skipped at the head and/or the source end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trim: Option<TrimIn>,
}

/// The narration block: `produce.speech`'s fields, or a supplied audio document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NarrationIn {
    /// What the narration says. Pass exactly one of `text` and `audio_document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// A stored audio document (`audio/wav`, `audio/mpeg`, `audio/ogg` or `audio/flac`) to use as
    /// the narration instead of synthesising speech. Pass exactly one of `text` and
    /// `audio_document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_document: Option<Uuid>,
    /// A voice pack of the served checkpoint; absent means the service's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// Speaking rate in `[0.5, 2.0]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    /// The language to speak as a BCP-47 tag (e.g. `en-US`, `nl-NL`); validated against the
    /// tenant's registered speech provider (when any) or the voice catalogue before any
    /// synthesis call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// One chapter-local mark.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarkIn {
    /// The mark's chapter key.
    pub key: String,
    /// Seconds from the start of the declared chapter.
    pub at_seconds: f64,
}

/// A `clip` chapter's source trim: either a source window in seconds (`start_seconds` /
/// `end_seconds`) or an idle-span removal between two of the chapter's marks (`from_mark` /
/// `to_mark`). The two forms cannot be combined.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TrimIn {
    /// Seconds skipped at the head of the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_seconds: Option<f64>,
    /// The source end in seconds; must exceed `start_seconds`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_seconds: Option<f64>,
    /// The chapter mark key where the removed idle span starts (in declared-chapter seconds).
    /// Requires `to_mark` and cannot be combined with `start_seconds`/`end_seconds`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_mark: Option<String>,
    /// The chapter mark key where the removed idle span ends (in declared-chapter seconds).
    /// Requires `from_mark` and must name a mark after `from_mark`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_mark: Option<String>,
}

/// A validated mark-key trim: the span `[from_seconds, to_seconds)` of the declared chapter the
/// composer removes, in declared-chapter seconds.
#[derive(Clone, Debug)]
struct MarkTrim {
    from_seconds: f64,
    to_seconds: f64,
}

/// The management deck block.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeckIn {
    /// The deck's title.
    pub title: String,
    /// The deck's theme: a name (`conveyor` or `default`), an inline theme profile, or a stored
    /// design-theme document (`{"document_id": "…"}`). Omit for the writer's fixed theme.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<crate::deck::ThemeInput>,
    /// The slides in presentation order; at least one.
    pub slides: Vec<DeckSlideIn>,
    /// Entrance animations and transitions carried into the standalone deck.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<conveyor_deck::AnimationMetadata>,
}

/// One slide of the deck block.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DeckSlideIn {
    /// `title`, `bullets`, `notes` or `image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// The slide's title; must not be empty.
    pub title: String,
    /// The optional subtitle, for the `title` layout only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// The bullet lines, for the `bullets` layout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bullets: Vec<String>,
    /// Speaker notes, one paragraph per line; carried by every layout (`notes` inline, the
    /// others through the deck's notes sidecar).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// The image caption (`image` layout).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// A stored PNG/JPEG document, for the `image` layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_document: Option<Uuid>,
    /// Inline standard-base64 PNG/JPEG bytes, for the `image` layout.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_base64: Option<String>,
}

/// How the film carries its captions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CaptionModeIn {
    /// Soft `mov_text` subtitles muxed as a selectable subtitle stream (the default).
    #[default]
    Soft,
    /// Captions burned into the rendered picture by the timeline executor.
    BurnIn,
}

/// The film geometry and encoder shape.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OutputIn {
    /// Frame width, an even integer in `[64, 7680]`; defaults to 1920.
    #[serde(default = "default_width")]
    pub width: u32,
    /// Frame height, an even integer in `[64, 4320]`; defaults to 1080.
    #[serde(default = "default_height")]
    pub height: u32,
    /// Frames per second in `[1, 60]`; defaults to 30.
    #[serde(default = "default_fps")]
    pub fps: u32,
    /// `h264` only; defaults to `h264`.
    #[serde(default = "default_codec")]
    pub codec: String,
    /// `18` only; defaults to 18 (the timeline renderer's fixed encoder contract).
    #[serde(default = "default_crf")]
    pub crf: u32,
    /// The soft subtitle stream's language tag (e.g. `nld`, `nl-NL`): non-empty, at most 64
    /// characters, ASCII alphanumeric plus `-` and `_`. Forwarded to `media.mux_video` when the
    /// film carries captions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle_language: Option<String>,
    /// How the film carries captions: `soft` (muxed `mov_text`, the default) or `burn_in`
    /// (rendered into the video by the timeline executor).
    #[serde(default)]
    pub caption_mode: CaptionModeIn,
    /// The integrated loudness target in LUFS the render audio contract masters to; defaults to
    /// -14.0 LUFS.
    #[serde(
        default = "default_loudness_lufs",
        alias = "master_lufs",
        alias = "loudness_target_lufs"
    )]
    pub loudness_lufs: f64,
    /// The true-peak ceiling in dBTP the render audio contract enforces; defaults to -1.0 dBTP.
    #[serde(default = "default_true_peak_db")]
    pub true_peak_db: f64,
}

impl Default for OutputIn {
    fn default() -> Self {
        Self {
            width: default_width(),
            height: default_height(),
            fps: default_fps(),
            codec: default_codec(),
            crf: default_crf(),
            subtitle_language: None,
            caption_mode: CaptionModeIn::Soft,
            loudness_lufs: default_loudness_lufs(),
            true_peak_db: default_true_peak_db(),
        }
    }
}

fn default_loudness_lufs() -> f64 {
    MASTER_LUFS
}
fn default_true_peak_db() -> f64 {
    MASTER_TRUE_PEAK_DB
}

fn default_width() -> u32 {
    1920
}
fn default_height() -> u32 {
    1080
}
fn default_fps() -> u32 {
    30
}
fn default_codec() -> String {
    "h264".to_owned()
}
fn default_crf() -> u32 {
    18
}

// ── the output ────────────────────────────────────────────────────────────────────────────

/// One aligned mark on the final timeline.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FilmMarkOut {
    /// The 0-based chapter the mark belongs to.
    pub chapter: u32,
    /// The mark's key.
    pub key: String,
    /// Seconds from the start of the final film.
    pub at_seconds: f64,
}

/// One chapter's summary in the result.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct FilmChapterOut {
    /// The 0-based chapter index.
    pub index: u32,
    /// `slide`, `clip` or `still`.
    pub kind: String,
    /// The chapter's caller-named source.
    pub source: String,
    /// Seconds from the start of the final film.
    pub start_s: f64,
    /// The chapter's final duration in seconds.
    pub duration_s: f64,
    /// Whether a longer narration stretched this chapter beyond its declared duration.
    pub stretched: bool,
    /// The narration audio document, when the chapter has narration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narration_document: Option<Uuid>,
    /// The chapter's stored visual document (slide clip, recorded clip or still).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visual_document: Option<Uuid>,
}

/// `produce.demo_film` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct DemoFilmOut {
    /// The final film document (`video/mp4`, soft-subtitled when captions exist).
    pub film_document_id: Uuid,
    /// The stored SRT caption sidecar, when any chapter carried captions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions_srt_document_id: Option<Uuid>,
    /// The stored WebVTT caption sidecar, when any chapter carried captions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions_vtt_document_id: Option<Uuid>,
    /// The stored marks JSON document.
    pub marks_document_id: Uuid,
    /// The aligned marks on the final timeline, in chapter then mark order.
    #[serde(default)]
    pub marks: Vec<FilmMarkOut>,
    /// The stored `.pptx` deck document, when the input carried a `deck`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_pptx_document_id: Option<Uuid>,
    /// The stored `.pdf` deck document, when the input carried a `deck`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck_pdf_document_id: Option<Uuid>,
    /// One summary per chapter, in timeline order.
    pub chapters: Vec<FilmChapterOut>,
    /// The final film's duration in seconds.
    pub duration_s: f64,
}

// ── validation and planning ───────────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChapterKind {
    Slide,
    Clip,
    Still,
}

impl ChapterKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Slide => "slide",
            Self::Clip => "clip",
            Self::Still => "still",
        }
    }
}

/// A cross-segment video transition supported by the film composer: `fade`, `wipe` (ffmpeg
/// `wipeleft`) or `dissolve`. A `cut` or absent transition is `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChapterTransition {
    Fade,
    WipeLeft,
    Dissolve,
}

impl ChapterTransition {
    /// The `studio.render-plan/1` `transition_in.kind` value.
    fn plan_kind(self) -> &'static str {
        match self {
            Self::Fade => "fade",
            Self::WipeLeft => "wipeleft",
            Self::Dissolve => "dissolve",
        }
    }
}

enum PlannedNarration {
    /// The already-planned `produce.speech` request body: the validated canonical language and
    /// the voice selected against the static catalogue or the tenant's speech provider.
    Speech {
        body: Value,
    },
    Supplied {
        audio_document: Uuid,
    },
}

struct PlannedChapter {
    kind: ChapterKind,
    source: String,
    slide_index: Option<usize>,
    source_document: Option<Uuid>,
    declared_seconds: f64,
    narration: Option<PlannedNarration>,
    animation: Option<conveyor_deck::AnimationMetadata>,
    transition: Option<ChapterTransition>,
    captions: Option<String>,
    marks: Vec<MarkIn>,
    trim: Option<TrimIn>,
    mark_trim: Option<MarkTrim>,
}

struct Plan {
    chapters: Vec<PlannedChapter>,
    deck: Option<DeckIn>,
    output: OutputIn,
}

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn parse_kind(raw: &str, at: &str) -> Result<ChapterKind, ActionError> {
    match raw.trim() {
        "slide" => Ok(ChapterKind::Slide),
        "clip" => Ok(ChapterKind::Clip),
        "still" => Ok(ChapterKind::Still),
        other => Err(invalid(
            &format!("{at}.kind"),
            "invalid_value",
            format!("must be one of slide, clip, still; found {other:?}"),
        )),
    }
}

fn deck_slide_layout(slide: &DeckSlideIn) -> &str {
    match slide
        .layout
        .as_deref()
        .map(str::trim)
        .filter(|layout| !layout.is_empty())
    {
        Some(layout) => layout,
        None if !slide.bullets.is_empty() => "bullets",
        None if slide.notes.is_some() => "notes",
        None if slide.image_document.is_some() || slide.image_base64.is_some() => "image",
        None => "title",
    }
}

fn validate_output(output: &OutputIn) -> Result<(), ActionError> {
    if output.codec != "h264" {
        return Err(invalid(
            "output.codec",
            "invalid_value",
            format!("must be `h264`; found {:?}", output.codec),
        ));
    }
    if output.crf != 18 {
        return Err(invalid(
            "output.crf",
            "invalid_value",
            "must be 18; the timeline renderer's encoder contract fixes H.264 CRF 18",
        ));
    }
    if !(1..=60).contains(&output.fps) {
        return Err(invalid("output.fps", "invalid_value", "must be in [1, 60]"));
    }
    for (field, value, range) in [
        ("output.width", output.width, 64..=7_680),
        ("output.height", output.height, 64..=4_320),
    ] {
        if !range.contains(&value) || !value.is_multiple_of(2) {
            return Err(invalid(
                field,
                "invalid_value",
                format!(
                    "must be an even integer in [{}, {}]",
                    range.start(),
                    range.end()
                ),
            ));
        }
    }
    if let Some(tag) = &output.subtitle_language
        && (tag.is_empty()
            || tag.len() > 64
            || !tag.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
            }))
    {
        return Err(invalid(
            "output.subtitle_language",
            "invalid_value",
            "must be a non-empty ASCII language tag (letters, digits, '-' or '_') of at most 64 characters",
        ));
    }
    if !output.loudness_lufs.is_finite() || !(-70.0..=-5.0).contains(&output.loudness_lufs) {
        return Err(invalid(
            "output.loudness_lufs",
            "out_of_range",
            "must be a finite loudness target in [-70, -5] LUFS",
        ));
    }
    if !output.true_peak_db.is_finite() || !(-9.0..=0.0).contains(&output.true_peak_db) {
        return Err(invalid(
            "output.true_peak_db",
            "out_of_range",
            "must be a finite true-peak ceiling in [-9, 0] dBTP",
        ));
    }
    if output.true_peak_db <= output.loudness_lufs {
        return Err(invalid(
            "output.true_peak_db",
            "out_of_range",
            "must be above the loudness target (a true-peak ceiling below the integrated target cannot be met)",
        ));
    }
    Ok(())
}

fn validate_base64_image(encoded: &str, field: &str) -> Result<(), ActionError> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .map_err(|error| {
            invalid(
                field,
                "invalid_base64",
                format!("must be standard padded base64: {error}"),
            )
        })?;
    if !(bytes.starts_with(&PNG_MAGIC) || bytes.starts_with(&JPEG_MAGIC)) {
        return Err(invalid(
            field,
            "image_unsupported",
            "the image bytes are neither PNG nor JPEG",
        ));
    }
    Ok(())
}

/// The deck model's slide for one `DeckSlideIn`, used to validate animation keys and shape
/// roles against the same layout rules the standalone deck writer applies.
fn deck_slide_model(slide: &DeckSlideIn) -> Result<conveyor_deck::Slide, ActionError> {
    match deck_slide_layout(slide) {
        "title" => Ok(conveyor_deck::Slide::Title {
            title: slide.title.clone(),
            subtitle: slide
                .subtitle
                .as_deref()
                .map(str::trim)
                .filter(|subtitle| !subtitle.is_empty())
                .map(str::to_owned),
        }),
        "bullets" => Ok(conveyor_deck::Slide::Bullets {
            title: Some(slide.title.clone()),
            bullets: slide.bullets.clone(),
        }),
        "notes" => Ok(conveyor_deck::Slide::Notes {
            title: slide.title.clone(),
            notes: slide
                .notes
                .as_deref()
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect(),
        }),
        "image" => Ok(conveyor_deck::Slide::Image {
            title: Some(slide.title.clone()),
            image: "placeholder.png".to_owned(),
            caption: slide.caption.clone(),
        }),
        other => Err(invalid(
            "deck.slides",
            "unknown_layout",
            format!("{other:?} is not a deck layout"),
        )),
    }
}

/// Validate the deck's theme shape: a name must be `conveyor` or `default`, an inline profile
/// must pass the deck model's theme validation, and a stored design-theme document reference is
/// resolved asynchronously in [`resolve_deck_theme`] before any synthesis or job is started.
fn validate_deck_theme(theme: &crate::deck::ThemeInput) -> Result<(), ActionError> {
    match theme {
        crate::deck::ThemeInput::Named(name) => {
            let name = name.trim();
            if !matches!(name, "conveyor" | "default") {
                return Err(invalid(
                    "deck.theme",
                    "unsupported",
                    format!(
                        "{name:?} is not a theme this writer can apply; name `conveyor` or \
                         `default`, supply an inline theme profile, or name a stored \
                         design-theme document"
                    ),
                ));
            }
            Ok(())
        }
        crate::deck::ThemeInput::Inline(theme) => {
            theme.validate().map_err(theme_refusal)?;
            Ok(())
        }
        crate::deck::ThemeInput::Document(_) => Ok(()),
    }
}

fn theme_refusal(issue: conveyor_deck::ThemeIssue) -> ActionError {
    invalid(
        "deck.theme",
        "invalid_theme",
        format!("theme field `{}`: {}", issue.field, issue.reason),
    )
}

fn validate_deck(deck: &DeckIn) -> Result<(), ActionError> {
    let title = deck.title.trim();
    if title.is_empty() {
        return Err(invalid("deck.title", "required", "must not be empty"));
    }
    if deck.title.chars().count() > MAX_DECK_TEXT_CHARS {
        return Err(invalid(
            "deck.title",
            "too_long",
            format!("must be at most {MAX_DECK_TEXT_CHARS} characters"),
        ));
    }
    if deck.slides.is_empty() {
        return Err(invalid(
            "deck.slides",
            "empty",
            "must contain at least 1 slide",
        ));
    }
    if deck.slides.len() > MAX_DECK_SLIDES {
        return Err(invalid(
            "deck.slides",
            "too_many",
            format!("must contain at most {MAX_DECK_SLIDES} slides"),
        ));
    }
    if let Some(theme) = &deck.theme {
        validate_deck_theme(theme)?;
    }
    for (index, slide) in deck.slides.iter().enumerate() {
        let at = format!("deck.slides.{index}");
        if slide.title.trim().is_empty() {
            return Err(invalid(
                &format!("{at}.title"),
                "required",
                "must not be empty",
            ));
        }
        if slide.title.chars().count() > MAX_DECK_TEXT_CHARS {
            return Err(invalid(
                &format!("{at}.title"),
                "too_long",
                format!("must be at most {MAX_DECK_TEXT_CHARS} characters"),
            ));
        }
        let layout = deck_slide_layout(slide);
        let caption_present = slide
            .caption
            .as_deref()
            .is_some_and(|caption| !caption.trim().is_empty());
        let refuse_image_fields = |slide: &DeckSlideIn| -> Result<(), ActionError> {
            if slide.image_document.is_some() {
                return Err(invalid(
                    &format!("{at}.image_document"),
                    "invalid_value",
                    "only the `image` layout carries an image",
                ));
            }
            if slide.image_base64.is_some() {
                return Err(invalid(
                    &format!("{at}.image_base64"),
                    "invalid_value",
                    "only the `image` layout carries an image",
                ));
            }
            if caption_present {
                return Err(invalid(
                    &format!("{at}.caption"),
                    "invalid_value",
                    "only the `image` layout carries a caption",
                ));
            }
            Ok(())
        };
        match layout {
            "title" => {
                if !slide.bullets.is_empty() {
                    return Err(invalid(
                        &format!("{at}.bullets"),
                        "invalid_value",
                        "the `title` layout carries no bullets",
                    ));
                }
                if let Some(subtitle) = &slide.subtitle
                    && subtitle.chars().count() > MAX_DECK_TEXT_CHARS
                {
                    return Err(invalid(
                        &format!("{at}.subtitle"),
                        "too_long",
                        format!("must be at most {MAX_DECK_TEXT_CHARS} characters"),
                    ));
                }
                refuse_image_fields(slide)?;
            }
            "bullets" => {
                if slide.bullets.is_empty() {
                    return Err(invalid(
                        &format!("{at}.bullets"),
                        "too_short",
                        "the `bullets` layout needs at least 1 bullet",
                    ));
                }
                if slide
                    .subtitle
                    .as_deref()
                    .is_some_and(|subtitle| !subtitle.trim().is_empty())
                {
                    return Err(invalid(
                        &format!("{at}.subtitle"),
                        "invalid_value",
                        "only the `title` layout carries a subtitle",
                    ));
                }
                refuse_image_fields(slide)?;
            }
            "notes" => {
                if !slide.bullets.is_empty() {
                    return Err(invalid(
                        &format!("{at}.bullets"),
                        "invalid_value",
                        "the `notes` layout carries no bullets",
                    ));
                }
                if slide
                    .subtitle
                    .as_deref()
                    .is_some_and(|subtitle| !subtitle.trim().is_empty())
                {
                    return Err(invalid(
                        &format!("{at}.subtitle"),
                        "invalid_value",
                        "only the `title` layout carries a subtitle",
                    ));
                }
                refuse_image_fields(slide)?;
            }
            "image" => {
                if !slide.bullets.is_empty() {
                    return Err(invalid(
                        &format!("{at}.bullets"),
                        "invalid_value",
                        "the `image` layout carries no bullets",
                    ));
                }
                if slide
                    .subtitle
                    .as_deref()
                    .is_some_and(|subtitle| !subtitle.trim().is_empty())
                {
                    return Err(invalid(
                        &format!("{at}.subtitle"),
                        "invalid_value",
                        "only the `title` layout carries a subtitle",
                    ));
                }
                match (&slide.image_document, &slide.image_base64) {
                    (Some(_), Some(_)) => {
                        return Err(invalid(
                            &format!("{at}.image_document"),
                            "invalid_value",
                            "supply exactly one of `image_document` and `image_base64`",
                        ));
                    }
                    (None, None) => {
                        return Err(invalid(
                            &format!("{at}.image_document"),
                            "required",
                            "the `image` layout needs `image_document` or `image_base64`",
                        ));
                    }
                    (None, Some(encoded)) => {
                        validate_base64_image(encoded, &format!("{at}.image_base64"))?;
                    }
                    (Some(_), None) => {}
                }
            }
            other => {
                return Err(invalid(
                    &format!("{at}.layout"),
                    "unknown_layout",
                    format!(
                        "{other:?} is not a deck layout; use `title`, `bullets`, `notes` or `image`"
                    ),
                ));
            }
        }
    }
    // Validate the deck-level animation metadata against the model's own rules before any
    // synthesis or job starts: an unknown slide key, role or timeline is refused by field.
    let slides: Vec<conveyor_deck::Slide> = deck
        .slides
        .iter()
        .map(deck_slide_model)
        .collect::<Result<_, _>>()?;
    let model = conveyor_deck::Deck {
        title: deck.title.clone(),
        slides,
        animation: deck.animation.clone().unwrap_or_default(),
    };
    conveyor_deck::check_animation(&model)
        .map_err(|error| invalid("deck.animation", error.code(), error.to_string()))?;
    Ok(())
}

impl Plan {
    fn parse(
        input: DemoFilmIn,
        provider: Option<&crate::integrations::audio::SpeechProvider>,
    ) -> Result<Plan, ActionError> {
        validate_output(&input.output)?;
        if let Some(deck) = &input.deck {
            validate_deck(deck)?;
        }
        if input.chapters.is_empty() {
            return Err(invalid(
                "chapters",
                "empty",
                "must contain at least 1 chapter",
            ));
        }
        let deck = input.deck;
        let mut chapters = Vec::with_capacity(input.chapters.len());
        let mut previous_base_ticks: Option<u64> = None;
        for (index, chapter) in input.chapters.into_iter().enumerate() {
            let at = format!("chapters.{index}");
            let ChapterIn {
                kind,
                source,
                seconds,
                narration,
                animation,
                transition,
                captions,
                marks,
                trim,
            } = chapter;
            let kind = parse_kind(&kind, &at)?;
            let source = source.trim().to_owned();
            if source.is_empty() {
                return Err(invalid(
                    &format!("{at}.source"),
                    "missing",
                    "must name the chapter's source",
                ));
            }
            if kind != ChapterKind::Slide && animation.is_some() {
                return Err(invalid(
                    &format!("{at}.animation"),
                    "invalid_value",
                    "animation applies to a slide chapter",
                ));
            }
            let trim = match trim {
                Some(trim) => {
                    if kind != ChapterKind::Clip {
                        return Err(invalid(
                            &format!("{at}.trim"),
                            "invalid_value",
                            "trim applies to a clip chapter",
                        ));
                    }
                    if let Some(start) = trim.start_seconds
                        && (!start.is_finite() || start < 0.0)
                    {
                        return Err(invalid(
                            &format!("{at}.trim.start_seconds"),
                            "invalid_value",
                            "must be a non-negative number of seconds",
                        ));
                    }
                    if let Some(end) = trim.end_seconds
                        && (!end.is_finite() || end <= 0.0)
                    {
                        return Err(invalid(
                            &format!("{at}.trim.end_seconds"),
                            "invalid_value",
                            "must be a positive number of seconds",
                        ));
                    }
                    if let (Some(start), Some(end)) = (trim.start_seconds, trim.end_seconds)
                        && end <= start
                    {
                        return Err(invalid(
                            &format!("{at}.trim.end_seconds"),
                            "invalid_value",
                            "must be greater than trim.start_seconds",
                        ));
                    }
                    let has_mark_trim = trim.from_mark.is_some() || trim.to_mark.is_some();
                    if has_mark_trim {
                        if trim.start_seconds.is_some() || trim.end_seconds.is_some() {
                            return Err(invalid(
                                &format!("{at}.trim.from_mark"),
                                "invalid_value",
                                "cannot combine seconds trim with mark trim; pass either start_seconds/end_seconds or from_mark/to_mark",
                            ));
                        }
                        if trim
                            .from_mark
                            .as_deref()
                            .map(str::trim)
                            .unwrap_or("")
                            .is_empty()
                        {
                            return Err(invalid(
                                &format!("{at}.trim.from_mark"),
                                if trim.from_mark.is_some() {
                                    "invalid_value"
                                } else {
                                    "required"
                                },
                                "trim.from_mark and trim.to_mark must both name chapter marks",
                            ));
                        }
                        if trim
                            .to_mark
                            .as_deref()
                            .map(str::trim)
                            .unwrap_or("")
                            .is_empty()
                        {
                            return Err(invalid(
                                &format!("{at}.trim.to_mark"),
                                if trim.to_mark.is_some() {
                                    "invalid_value"
                                } else {
                                    "required"
                                },
                                "trim.from_mark and trim.to_mark must both name chapter marks",
                            ));
                        }
                    }
                    Some(trim)
                }
                None => None,
            };
            let declared_seconds = match seconds {
                Some(seconds) => {
                    if !seconds.is_finite() || seconds <= 0.0 {
                        return Err(invalid(
                            &format!("{at}.seconds"),
                            "invalid_value",
                            "must be a positive number of seconds",
                        ));
                    }
                    if seconds > 3600.0 {
                        return Err(invalid(
                            &format!("{at}.seconds"),
                            "out_of_range",
                            "must be at most 3600 seconds",
                        ));
                    }
                    if kind == ChapterKind::Slide && seconds < 0.1 {
                        return Err(invalid(
                            &format!("{at}.seconds"),
                            "out_of_range",
                            "a slide chapter needs at least 0.1 seconds (100 ms)",
                        ));
                    }
                    if kind == ChapterKind::Slide && seconds > 120.0 {
                        return Err(invalid(
                            &format!("{at}.seconds"),
                            "out_of_range",
                            "a slide chapter must be at most 120 seconds",
                        ));
                    }
                    seconds
                }
                None => match (&kind, &trim) {
                    (ChapterKind::Clip, Some(trim))
                        if trim.start_seconds.is_some() && trim.end_seconds.is_some() =>
                    {
                        trim.end_seconds.unwrap_or_default()
                            - trim.start_seconds.unwrap_or_default()
                    }
                    _ => DEFAULT_CHAPTER_SECONDS,
                },
            };
            let narration = match narration {
                None => None,
                Some(narration) => {
                    let NarrationIn {
                        text,
                        audio_document,
                        voice,
                        speed,
                        language,
                    } = narration;
                    match (text, audio_document) {
                        (Some(text), None) => {
                            let text = text.trim().to_owned();
                            if text.is_empty() {
                                return Err(invalid(
                                    &format!("{at}.narration.text"),
                                    "too_short",
                                    "a narration needs at least 1 character",
                                ));
                            }
                            if text.chars().count() > NARRATION_MAX_CHARS {
                                return Err(invalid(
                                    &format!("{at}.narration.text"),
                                    "too_long",
                                    format!(
                                        "a narration is capped at {NARRATION_MAX_CHARS} characters"
                                    ),
                                ));
                            }
                            if let Some(speed) = speed
                                && !SPEECH_SPEEDS.contains(&speed)
                            {
                                return Err(invalid(
                                    &format!("{at}.narration.speed"),
                                    "invalid_value",
                                    format!(
                                        "must be in [{}, {}]",
                                        SPEECH_SPEEDS.start(),
                                        SPEECH_SPEEDS.end()
                                    ),
                                ));
                            }
                            let speech = crate::integrations::audio::SpeechIn {
                                text: text.clone(),
                                voice: voice.clone(),
                                speed,
                                voice_acting: None,
                                lexicon: None,
                                language: language.clone(),
                            };
                            let body =
                                crate::integrations::audio::speech_request_body_with_provider(
                                    &speech, provider,
                                )
                                .map_err(|error| {
                                    invalid(
                                        &format!("{at}.narration.language"),
                                        error.code,
                                        error.detail,
                                    )
                                })?;
                            Some(PlannedNarration::Speech { body })
                        }
                        (None, Some(audio_document)) => {
                            Some(PlannedNarration::Supplied { audio_document })
                        }
                        (Some(_), Some(_)) => {
                            return Err(invalid(
                                &format!("{at}.narration.audio_document"),
                                "one_of",
                                "pass exactly one of narration.text or narration.audio_document, not both",
                            ));
                        }
                        (None, None) => {
                            return Err(invalid(
                                &format!("{at}.narration.text"),
                                "one_of",
                                "pass exactly one of narration.text or narration.audio_document",
                            ));
                        }
                    }
                }
            };
            let captions = match captions {
                Some(text) => {
                    let text = text.trim().to_owned();
                    if text.is_empty() {
                        return Err(invalid(
                            &format!("{at}.captions"),
                            "too_short",
                            "a caption needs at least 1 character",
                        ));
                    }
                    Some(text)
                }
                None => None,
            };
            for (mark_index, mark) in marks.iter().enumerate() {
                if mark.key.trim().is_empty() {
                    return Err(invalid(
                        &format!("{at}.marks.{mark_index}.key"),
                        "too_short",
                        "a mark needs a non-empty key",
                    ));
                }
                if !mark.at_seconds.is_finite() || mark.at_seconds < 0.0 {
                    return Err(invalid(
                        &format!("{at}.marks.{mark_index}.at_seconds"),
                        "invalid_value",
                        "must be a non-negative number of seconds",
                    ));
                }
            }
            let mark_trim = match trim.as_ref() {
                Some(trim) if trim.from_mark.is_some() || trim.to_mark.is_some() => {
                    let from_key = trim.from_mark.as_deref().unwrap_or("").trim();
                    let to_key = trim.to_mark.as_deref().unwrap_or("").trim();
                    let from = marks
                        .iter()
                        .find(|mark| mark.key.trim() == from_key)
                        .ok_or_else(|| {
                            invalid(
                                &format!("{at}.trim.from_mark"),
                                "unknown_mark",
                                format!("names unknown chapter mark {from_key:?}"),
                            )
                        })?;
                    let to = marks
                        .iter()
                        .find(|mark| mark.key.trim() == to_key)
                        .ok_or_else(|| {
                            invalid(
                                &format!("{at}.trim.to_mark"),
                                "unknown_mark",
                                format!("names unknown chapter mark {to_key:?}"),
                            )
                        })?;
                    if to.at_seconds <= from.at_seconds {
                        return Err(invalid(
                            &format!("{at}.trim.to_mark"),
                            "invalid_value",
                            "must name a mark after trim.from_mark",
                        ));
                    }
                    if to.at_seconds > declared_seconds {
                        return Err(invalid(
                            &format!("{at}.trim.to_mark"),
                            "out_of_range",
                            format!(
                                "mark {to_key:?} is at {} s, past the chapter's declared {declared_seconds} s",
                                to.at_seconds
                            ),
                        ));
                    }
                    if declared_seconds - (to.at_seconds - from.at_seconds) <= 0.0 {
                        return Err(invalid(
                            &format!("{at}.trim.to_mark"),
                            "invalid_value",
                            "must leave a positive chapter duration",
                        ));
                    }
                    Some(MarkTrim {
                        from_seconds: from.at_seconds,
                        to_seconds: to.at_seconds,
                    })
                }
                _ => None,
            };
            let (slide_index, source_document) = match kind {
                ChapterKind::Slide => {
                    let deck_ref = deck.as_ref().ok_or_else(|| {
                        invalid(
                            &format!("{at}.source"),
                            "invalid_value",
                            "a slide chapter needs the top-level deck",
                        )
                    })?;
                    let slide_index =
                        resolve_slide_source(deck_ref, &source, &format!("{at}.source"))?;
                    let slide = &deck_ref.slides[slide_index];
                    if deck_slide_layout(slide) == "image" {
                        return Err(invalid(
                            &format!("{at}.source"),
                            "invalid_value",
                            "names an image slide; image slides are emitted in the standalone deck, not animated as a film chapter (use a still chapter)",
                        ));
                    }
                    (Some(slide_index), None)
                }
                ChapterKind::Clip | ChapterKind::Still => {
                    let document = Uuid::parse_str(&source).map_err(|_| {
                        invalid(
                            &format!("{at}.source"),
                            "invalid_value",
                            "must be a stored document id (UUID) for this chapter kind",
                        )
                    })?;
                    (None, Some(document))
                }
            };
            let mut animation = animation;
            let transition = match transition {
                Some(raw) => {
                    let trimmed = raw.trim();
                    let (video, slide_kind) = match trimmed {
                        "cut" => (None, conveyor_deck::TransitionType::Cut),
                        "fade" => (
                            Some(ChapterTransition::Fade),
                            conveyor_deck::TransitionType::Fade,
                        ),
                        "wipe" => (
                            Some(ChapterTransition::WipeLeft),
                            conveyor_deck::TransitionType::Wipe,
                        ),
                        "dissolve" => (
                            Some(ChapterTransition::Dissolve),
                            conveyor_deck::TransitionType::Dissolve,
                        ),
                        "push" | "cover" | "uncover" => {
                            return Err(invalid(
                                &format!("{at}.transition"),
                                "invalid_value",
                                format!(
                                    "transition \"{trimmed}\" is not supported as a cross-segment video transition; supported: cut, fade, wipe, dissolve"
                                ),
                            ));
                        }
                        _ => {
                            return Err(invalid(
                                &format!("{at}.transition"),
                                "invalid_value",
                                "must be one of cut, fade, wipe, push, cover, uncover, dissolve",
                            ));
                        }
                    };
                    if video.is_some() && index == 0 {
                        return Err(invalid(
                            &format!("{at}.transition"),
                            "invalid_value",
                            "the first chapter has no previous chapter to transition from",
                        ));
                    }
                    if kind == ChapterKind::Slide {
                        let duration_ms =
                            if matches!(slide_kind, conveyor_deck::TransitionType::Cut) {
                                0
                            } else {
                                500
                            };
                        let metadata =
                            animation.get_or_insert_with(conveyor_deck::AnimationMetadata::default);
                        metadata.transitions.insert(
                            "slide_1".to_owned(),
                            conveyor_deck::Transition {
                                kind: slide_kind,
                                duration_ms,
                                direction: None,
                            },
                        );
                    }
                    video
                }
                None => None,
            };
            // A slide chapter's animation metadata addresses the chapter's single-slide deck
            // (`slide_1`); validate it against the model's own rules so an invalid key, shape or
            // duration is refused by field before any side effect, and so it reaches the motion
            // plan rather than being stored and ignored.
            if let Some(animation) = &animation
                && kind == ChapterKind::Slide
            {
                let deck_ref = deck.as_ref().ok_or_else(|| {
                    invalid(
                        &format!("{at}.source"),
                        "invalid_value",
                        "a slide chapter needs the top-level deck",
                    )
                })?;
                let slide_index = slide_index.ok_or_else(ActionError::internal)?;
                let model = conveyor_deck::Deck {
                    title: deck_ref.title.clone(),
                    slides: vec![deck_slide_model(&deck_ref.slides[slide_index])?],
                    animation: animation.clone(),
                };
                conveyor_deck::check_animation(&model).map_err(|error| {
                    invalid(
                        &format!("{at}.animation"),
                        error.code(),
                        format!("chapter animation: {error}"),
                    )
                })?;
                if (animation.animations.contains_key("slide_1")
                    || animation.transitions.contains_key("slide_1"))
                    && let Some(deck_animation) = &deck_ref.animation
                {
                    let target = conveyor_deck::AnimationMetadata::slide_key(slide_index + 1);
                    if deck_animation.animations.contains_key(&target)
                        || deck_animation.transitions.contains_key(&target)
                    {
                        return Err(invalid(
                            &format!("{at}.animation"),
                            "animation_conflict",
                            format!(
                                "slide {} already carries animation in deck.animation; declare it in one place",
                                slide_index + 1
                            ),
                        ));
                    }
                }
            }
            // Refuse an adjacent chapter too short for the fixed overlap before any synthesis: the
            // declared base duration (declared seconds minus any mark-trim span) is the floor a
            // narration stretch can only raise, so this check runs in planning and the same guard
            // runs again on the stretched durations before timeline placement.
            let removed_declared = mark_trim
                .as_ref()
                .map(|span| span.to_seconds - span.from_seconds)
                .unwrap_or(0.0);
            let base_seconds = (declared_seconds - removed_declared).max(0.0);
            let base_ticks = seconds_to_ticks(base_seconds).max(1);
            if transition.is_some() && index > 0 {
                let shorter = previous_base_ticks.unwrap_or(0).min(base_ticks);
                if u128::from(TRANSITION_OVERLAP_TICKS) * 2 > u128::from(shorter) {
                    return Err(invalid(
                        &format!("{at}.transition"),
                        "invalid_value",
                        format!(
                            "a transition needs both adjacent chapters to run at least {:.1} s; the shorter adjacent chapter runs {:.3} s",
                            MIN_TRANSITION_CHAPTER_SECONDS,
                            shorter as f64 / TICKS_PER_SECOND
                        ),
                    ));
                }
            }
            previous_base_ticks = Some(base_ticks);
            chapters.push(PlannedChapter {
                kind,
                source,
                slide_index,
                source_document,
                declared_seconds,
                narration,
                animation,
                transition,
                captions,
                marks,
                trim,
                mark_trim,
            });
        }
        Ok(Plan {
            chapters,
            deck,
            output: input.output,
        })
    }
}

fn resolve_slide_source(deck: &DeckIn, source: &str, field: &str) -> Result<usize, ActionError> {
    if let Ok(index) = source.parse::<usize>()
        && index < deck.slides.len()
    {
        return Ok(index);
    }
    if let Some(index) = deck.slides.iter().position(|slide| slide.title == source) {
        return Ok(index);
    }
    Err(invalid(
        field,
        "invalid_value",
        format!(
            "slide {source:?} is not in the deck; name a 0-based slide index or an exact slide title"
        ),
    ))
}

// ── timeline document and theme resolution ──────────────────────────────────────────────────

/// One resolved chapter row of a stored `film.timeline/1` document.
#[derive(Deserialize)]
struct TimelineChapterRow {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    slide: Option<String>,
    #[serde(default)]
    start_seconds: Option<f64>,
    #[serde(default)]
    end_seconds: Option<f64>,
    #[serde(default)]
    seconds: Option<f64>,
    #[serde(default)]
    image: Option<String>,
    #[serde(default)]
    clip_document: Option<String>,
    #[serde(default)]
    narration_document: Option<String>,
    #[serde(default)]
    marks: Vec<MarkIn>,
    #[serde(default)]
    captions: Option<String>,
}

/// The subset of a stored `film.timeline/1` document `produce.demo_film` consumes.
#[derive(Deserialize)]
struct TimelineDocumentRows {
    #[serde(default)]
    chapters: Vec<TimelineChapterRow>,
}

/// Resolve the input's chapters: exactly one of direct non-empty `chapters` or a stored
/// `produce.film_timeline` document named by `timeline_document`.
async fn resolve_timeline_input(
    pool: &PgPool,
    ctx: &HandlerCtx,
    mut input: DemoFilmIn,
) -> Result<DemoFilmIn, ActionError> {
    let timeline = input.timeline_document;
    match (timeline, input.chapters.is_empty()) {
        (Some(_), false) => Err(invalid(
            "timeline_document",
            "one_of",
            "pass exactly one of chapters and timeline_document, not both",
        )),
        (None, true) => Err(invalid(
            "chapters",
            "empty",
            "must contain at least 1 chapter, or pass timeline_document",
        )),
        (None, false) => Ok(input),
        (Some(document_id), true) => {
            input.chapters = load_timeline_chapters(pool, ctx.tenant, document_id).await?;
            Ok(input)
        }
    }
}

/// Load a stored `film.timeline/1` document and map each resolved chapter to the film's
/// `ChapterIn`: slide -> its slide key and duration, clip -> the take's `clip_document` with the
/// timeline range as its source trim and duration, still -> its image document and duration.
async fn load_timeline_chapters(
    pool: &PgPool,
    tenant: TenantId,
    document_id: Uuid,
) -> Result<Vec<ChapterIn>, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "demo_film: scope the timeline document read");
        ActionError::internal()
    })?;
    let loaded = crate::documents::actions::fetch_bytes(&mut tx, tenant, document_id, ACTION).await;
    let _ = tx.rollback().await;
    let loaded = loaded.map_err(|error| {
        invalid(
            "timeline_document",
            "invalid_value",
            format!("timeline document: {}", error.detail),
        )
    })?;
    let parsed: TimelineDocumentRows = serde_json::from_slice(&loaded.bytes).map_err(|error| {
        invalid(
            "timeline_document",
            "not_a_timeline",
            format!("the timeline document is not a film.timeline/1 document: {error}"),
        )
    })?;
    if parsed.chapters.is_empty() {
        return Err(invalid(
            "timeline_document",
            "empty",
            "the timeline document carries no chapters",
        ));
    }
    let mut chapters = Vec::with_capacity(parsed.chapters.len());
    for (index, row) in parsed.chapters.into_iter().enumerate() {
        let key = row.key.trim().to_owned();
        let at = format!("timeline_document.chapters[{index}]");
        let kind = row.kind.trim();
        // A resolved narration document on the timeline row becomes the chapter's supplied
        // narration (`narration.audio_document`); marks and captions are carried through.
        let narration = match row
            .narration_document
            .as_deref()
            .map(str::trim)
            .filter(|document| !document.is_empty())
        {
            Some(document) => {
                let audio_document = Uuid::parse_str(document).map_err(|_| {
                    invalid(
                        &format!("{at}.narration_document"),
                        "invalid_value",
                        format!(
                            "timeline chapter {key:?} narration_document {document:?} is not a \
                             document id"
                        ),
                    )
                })?;
                Some(NarrationIn {
                    text: None,
                    audio_document: Some(audio_document),
                    voice: None,
                    speed: None,
                    language: None,
                })
            }
            None => None,
        };
        let captions = row.captions;
        let marks = row.marks;
        let chapter = match kind {
            "slide" => {
                let slide = row
                    .slide
                    .as_deref()
                    .map(str::trim)
                    .filter(|slide| !slide.is_empty())
                    .ok_or_else(|| {
                        invalid(
                            &format!("{at}.slide"),
                            "required",
                            format!("timeline slide chapter {key:?} has no slide key"),
                        )
                    })?;
                let seconds = row.seconds.ok_or_else(|| {
                    invalid(
                        &format!("{at}.seconds"),
                        "required",
                        format!(
                            "timeline slide chapter {key:?} has no seconds; its timeline \
                             document must carry the chapter duration"
                        ),
                    )
                })?;
                ChapterIn {
                    kind: "slide".to_owned(),
                    source: slide.to_owned(),
                    seconds: Some(seconds),
                    narration: narration.clone(),
                    animation: None,
                    transition: None,
                    captions: captions.clone(),
                    marks: marks.clone(),
                    trim: None,
                }
            }
            "clip" => {
                let clip_document = row
                    .clip_document
                    .as_deref()
                    .map(str::trim)
                    .filter(|document| !document.is_empty())
                    .ok_or_else(|| {
                        invalid(
                            &format!("{at}.clip_document"),
                            "required",
                            format!(
                                "timeline clip chapter {key:?} has no clip_document; name the \
                                 take's document on the timeline"
                            ),
                        )
                    })?;
                let start = row.start_seconds.ok_or_else(|| {
                    invalid(
                        &format!("{at}.start_seconds"),
                        "required",
                        format!("timeline clip chapter {key:?} has no start_seconds"),
                    )
                })?;
                let end = row.end_seconds.ok_or_else(|| {
                    invalid(
                        &format!("{at}.end_seconds"),
                        "required",
                        format!("timeline clip chapter {key:?} has no end_seconds"),
                    )
                })?;
                let range_seconds = end - start;
                let seconds = row.seconds.unwrap_or(range_seconds);
                ChapterIn {
                    kind: "clip".to_owned(),
                    source: clip_document.to_owned(),
                    seconds: Some(seconds),
                    narration: narration.clone(),
                    animation: None,
                    transition: None,
                    captions: captions.clone(),
                    marks: marks.clone(),
                    // The clip's source window is [start_seconds, end_seconds); the declared
                    // duration equals its length, so the composed segment plays exactly the
                    // timeline's clip range.
                    trim: Some(TrimIn {
                        start_seconds: Some(start),
                        end_seconds: Some(end),
                        from_mark: None,
                        to_mark: None,
                    }),
                }
            }
            "still" => {
                let image = row
                    .image
                    .as_deref()
                    .map(str::trim)
                    .filter(|image| !image.is_empty())
                    .ok_or_else(|| {
                        invalid(
                            &format!("{at}.image"),
                            "required",
                            format!("timeline still chapter {key:?} has no image document"),
                        )
                    })?;
                let seconds = row.seconds.ok_or_else(|| {
                    invalid(
                        &format!("{at}.seconds"),
                        "required",
                        format!(
                            "timeline still chapter {key:?} has no seconds; its timeline \
                             document must carry the chapter duration"
                        ),
                    )
                })?;
                ChapterIn {
                    kind: "still".to_owned(),
                    source: image.to_owned(),
                    seconds: Some(seconds),
                    narration: narration.clone(),
                    animation: None,
                    transition: None,
                    captions: captions.clone(),
                    marks: marks.clone(),
                    trim: None,
                }
            }
            other => {
                return Err(invalid(
                    &format!("{at}.kind"),
                    "invalid_value",
                    format!(
                        "timeline chapter {key:?} has kind {other:?}; expected slide, clip or still"
                    ),
                ));
            }
        };
        chapters.push(chapter);
    }
    Ok(chapters)
}

/// Resolve the deck's theme to the concrete profile used to map the animated slide brand:
/// named themes (`conveyor`/`default`) keep the writer's fixed palette (`None`), an inline
/// profile is validated, and a stored design-theme document is fetched and validated before any
/// synthesis or job is started.
async fn resolve_deck_theme(
    pool: &PgPool,
    tenant: TenantId,
    theme: Option<&crate::deck::ThemeInput>,
) -> Result<Option<conveyor_deck::Theme>, ActionError> {
    let Some(theme) = theme else {
        return Ok(None);
    };
    match theme {
        crate::deck::ThemeInput::Named(_) => Ok(None),
        crate::deck::ThemeInput::Inline(theme) => {
            theme.validate().map_err(theme_refusal)?;
            Ok(Some(theme.clone()))
        }
        crate::deck::ThemeInput::Document(reference) => {
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
                tracing::error!(%error, "demo_film: scope the deck theme document read");
                ActionError::internal()
            })?;
            let loaded = crate::documents::actions::fetch_bytes(
                &mut tx,
                tenant,
                reference.document_id,
                ACTION,
            )
            .await;
            let _ = tx.rollback().await;
            let loaded = loaded.map_err(|error| {
                invalid(
                    "deck.theme",
                    "not_a_theme",
                    format!(
                        "deck theme document `{}`: {}",
                        reference.document_id, error.detail
                    ),
                )
            })?;
            if loaded.content_type != "application/json" {
                return Err(invalid(
                    "deck.theme",
                    "not_a_theme",
                    format!(
                        "the document `{}` is {}, not a design-theme JSON profile",
                        reference.document_id, loaded.content_type
                    ),
                ));
            }
            let theme =
                conveyor_deck::theme::from_document_bytes(&loaded.bytes).map_err(|reason| {
                    invalid(
                        "deck.theme",
                        "not_a_theme",
                        format!(
                            "the document `{}` is not a theme profile: {reason}",
                            reference.document_id
                        ),
                    )
                })?;
            theme.validate().map_err(theme_refusal)?;
            Ok(Some(theme))
        }
    }
}

// ── the handler ───────────────────────────────────────────────────────────────────────────

fn demo_film_handler(pool: &PgPool, ctx: HandlerCtx, input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        let input: DemoFilmIn = serde_json::from_value(input).map_err(ActionError::from_serde)?;
        let outcome = compose(pool, &ctx, input).await?;
        let value = serde_json::to_value(outcome).map_err(ActionError::serialize)?;
        Ok(HandlerOutput::ok(value))
    })
}

// ── the runtime of each chapter ───────────────────────────────────────────────────────────

struct ChapterRuntime {
    kind: ChapterKind,
    source: String,
    slide_index: Option<usize>,
    source_document: Option<Uuid>,
    animation: Option<conveyor_deck::AnimationMetadata>,
    transition: Option<ChapterTransition>,
    captions: Option<String>,
    marks: Vec<MarkIn>,
    trim: Option<TrimIn>,
    mark_trim: Option<MarkTrim>,
    declared_seconds: f64,
    narration_speech: Option<Value>,
    narration_supplied: Option<Uuid>,
    narration_document: Option<Uuid>,
    narration_content_type: Option<String>,
    narration_content_hash: Option<String>,
    narration_extension: Option<&'static str>,
    narration_duration: Option<f64>,
    visual_document: Uuid,
    visual_content_hash: String,
    visual_extension: &'static str,
    duration_seconds: f64,
    stretch: f64,
    stretched: bool,
    start_ticks: u64,
    end_ticks: u64,
}

impl ChapterRuntime {
    fn new(planned: PlannedChapter) -> Self {
        let (narration_speech, narration_supplied) = match planned.narration {
            Some(PlannedNarration::Speech { body }) => (Some(body), None),
            Some(PlannedNarration::Supplied { audio_document }) => (None, Some(audio_document)),
            None => (None, None),
        };
        Self {
            kind: planned.kind,
            source: planned.source,
            slide_index: planned.slide_index,
            source_document: planned.source_document,
            animation: planned.animation,
            transition: planned.transition,
            captions: planned.captions,
            marks: planned.marks,
            trim: planned.trim,
            mark_trim: planned.mark_trim,
            declared_seconds: planned.declared_seconds,
            narration_speech,
            narration_supplied,
            narration_document: None,
            narration_content_type: None,
            narration_content_hash: None,
            narration_extension: None,
            narration_duration: None,
            visual_document: Uuid::nil(),
            visual_content_hash: String::new(),
            visual_extension: "mp4",
            duration_seconds: 0.0,
            stretch: 1.0,
            stretched: false,
            start_ticks: 0,
            end_ticks: 0,
        }
    }
}

// ── compose ────────────────────────────────────────────────────────────────────────────────

async fn compose(
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: DemoFilmIn,
) -> Result<DemoFilmOut, ActionError> {
    let input = resolve_timeline_input(pool, ctx, input).await?;
    let provider = crate::integrations::audio::tenant_speech_provider(pool, ctx.tenant).await;
    let plan = Plan::parse(input, provider.as_ref())?;
    let deck_theme = match plan.deck.as_ref() {
        Some(deck) => resolve_deck_theme(pool, ctx.tenant, deck.theme.as_ref()).await?,
        None => None,
    };
    let deadline = Instant::now() + Duration::from_millis(u64::from(TIMEOUT_MS) - SAFETY_MARGIN_MS);
    let output = plan.output;
    let deck = plan.deck;
    let mut chapters: Vec<ChapterRuntime> =
        plan.chapters.into_iter().map(ChapterRuntime::new).collect();

    // 1. Preflight every named document before any synthesis, job or object write.
    for (index, chapter) in chapters.iter_mut().enumerate() {
        let at = format!("chapters.{index}.source");
        match chapter.kind {
            ChapterKind::Slide => {}
            ChapterKind::Clip => {
                let document = chapter.source_document.ok_or_else(ActionError::internal)?;
                let info = load_document(pool, ctx.tenant, document, &at).await?;
                let extension = video_extension(&info.content_type).ok_or_else(|| {
                    invalid(
                        &at,
                        "invalid_value",
                        format!(
                            "must be a video/mp4, video/quicktime or video/webm document, not {:?}",
                            info.content_type
                        ),
                    )
                })?;
                // Measure the decoded clip before planning the render. A trim start beyond the
                // decoded end can never produce a frame and is refused; a declared duration longer
                // than the clip is conformed by the renderer's freeze-pad (last-frame hold).
                if let Some(decoded_seconds) =
                    probe_clip_duration(pool, ctx.tenant, document, extension, &at).await?
                {
                    validate_clip_bounds(chapter, index, decoded_seconds)?;
                }
                chapter.visual_document = document;
                chapter.visual_content_hash = info.content_hash;
                chapter.visual_extension = extension;
            }
            ChapterKind::Still => {
                let document = chapter.source_document.ok_or_else(ActionError::internal)?;
                let info = load_document(pool, ctx.tenant, document, &at).await?;
                let extension = image_extension(&info.content_type).ok_or_else(|| {
                    invalid(
                        &at,
                        "invalid_value",
                        format!(
                            "must be an image/png, image/jpeg or image/gif document, not {:?}",
                            info.content_type
                        ),
                    )
                })?;
                chapter.visual_document = document;
                chapter.visual_content_hash = info.content_hash;
                chapter.visual_extension = extension;
            }
        }
    }
    for (index, chapter) in chapters.iter_mut().enumerate() {
        let Some(document) = chapter.narration_supplied else {
            continue;
        };
        let field = format!("chapters.{index}.narration.audio_document");
        let info = load_document(pool, ctx.tenant, document, &field).await?;
        let extension = audio_extension(&info.content_type).ok_or_else(|| {
            invalid(
                &field,
                "invalid_value",
                format!(
                    "must be an audio document (wav, mp3, ogg, flac), not {:?}",
                    info.content_type
                ),
            )
        })?;
        chapter.narration_document = Some(document);
        chapter.narration_content_type = Some(info.content_type);
        chapter.narration_content_hash = Some(info.content_hash);
        chapter.narration_extension = Some(extension);
    }
    if let Some(deck_ref) = &deck {
        for (slide_index, slide) in deck_ref.slides.iter().enumerate() {
            if deck_slide_layout(slide) == "image"
                && let Some(document) = slide.image_document
            {
                let field = format!("deck.slides.{slide_index}.image_document");
                let info = load_document(pool, ctx.tenant, document, &field).await?;
                if image_extension(&info.content_type).is_none() {
                    return Err(invalid(
                        &field,
                        "invalid_value",
                        format!(
                            "must be an image/png or image/jpeg document, not {:?}",
                            info.content_type
                        ),
                    ));
                }
            }
        }
    }

    // 2. Synthesise each text narration through the registered `produce.speech` action.
    for (index, chapter) in chapters.iter_mut().enumerate() {
        let Some(speech) = chapter.narration_speech.take() else {
            continue;
        };
        let speech_deadline = step_deadline(deadline, SPEECH_BUDGET_MS);
        let speech_output = invoke_step_before(
            pool,
            ctx,
            "narration",
            SPEECH_ACTION,
            speech,
            speech_deadline,
        )
        .await?;
        let document = output_document_id("narration", &speech_output)?;
        let field = format!("chapters.{index}.narration");
        let info = load_document(pool, ctx.tenant, document, &field).await?;
        let extension = audio_extension(&info.content_type).ok_or_else(|| {
            ActionError::new(
                502,
                "demo-film-narration-missing",
                format!(
                    "narration: produce.speech stored {:?}, not an audio document",
                    info.content_type
                ),
            )
        })?;
        chapter.narration_document = Some(document);
        chapter.narration_content_type = Some(info.content_type);
        chapter.narration_content_hash = Some(info.content_hash);
        chapter.narration_extension = Some(extension);
    }

    // 3. Measure every narration document and align the chapter durations (stretch on longer
    // narration). WAV is measured from its header; MP3/OGG/FLAC are measured with ffprobe and
    // refused rather than silently unaligned if the format cannot be measured.
    for (index, chapter) in chapters.iter_mut().enumerate() {
        let Some(document) = chapter.narration_document else {
            continue;
        };
        let content_type = chapter
            .narration_content_type
            .clone()
            .ok_or_else(ActionError::internal)?;
        let extension = chapter
            .narration_extension
            .ok_or_else(ActionError::internal)?;
        let field = format!("chapters.{index}.narration");
        let duration =
            narration_duration(pool, ctx.tenant, document, &content_type, extension, &field)
                .await?;
        chapter.narration_duration = Some(duration);
    }
    let mut duration_ticks_by_chapter: Vec<u64> = Vec::with_capacity(chapters.len());
    for (index, chapter) in chapters.iter_mut().enumerate() {
        let declared = chapter.declared_seconds;
        // A mark trim removes an idle span from the chapter's declared timeline before the
        // narration stretch is applied: the trimmed base is what a narration must exceed to
        // stretch the chapter, and the removed duration shifts later marks, captions and chapters.
        let removed_declared = chapter
            .mark_trim
            .as_ref()
            .map(|span| span.to_seconds - span.from_seconds)
            .unwrap_or(0.0);
        let base_seconds = (declared - removed_declared).max(0.0);
        let narration_seconds = chapter.narration_duration.unwrap_or(0.0);
        let stretched = narration_seconds > base_seconds;
        let final_seconds = if stretched {
            narration_seconds
        } else {
            base_seconds
        };
        if chapter.kind == ChapterKind::Slide {
            let millis = (final_seconds * 1000.0).round();
            if !(MIN_SLIDE_MS..=MAX_SLIDE_MS).contains(&millis) {
                return Err(invalid(
                    &format!("chapters.{index}.narration"),
                    "out_of_range",
                    format!(
                        "the chapter runs {final_seconds:.3} s, outside the 0.1..=120 second slide range"
                    ),
                ));
            }
        }
        if final_seconds > 3600.0 {
            return Err(invalid(
                &format!("chapters.{index}.seconds"),
                "out_of_range",
                "the chapter must run at most 3600 seconds",
            ));
        }
        duration_ticks_by_chapter.push(seconds_to_ticks(final_seconds).max(1));
        chapter.duration_seconds = final_seconds;
        chapter.stretch = if base_seconds > 0.0 {
            final_seconds / base_seconds
        } else {
            1.0
        };
        chapter.stretched = stretched;
    }
    // Place each chapter on the final timeline: a cross-segment transition overlaps the previous
    // chapter by the fixed 500 ms, so this chapter starts 45 000 ticks before the previous
    // chapter's end. A cut (or no transition) starts exactly at the previous end.
    let mut previous_end: u64 = 0;
    let mut previous_duration: u64 = 0;
    for (index, chapter) in chapters.iter_mut().enumerate() {
        let duration_ticks = duration_ticks_by_chapter[index];
        let overlap_ticks = match chapter.transition {
            Some(_) => {
                let shorter = previous_duration.min(duration_ticks);
                if u128::from(TRANSITION_OVERLAP_TICKS) * 2 > u128::from(shorter) {
                    return Err(invalid(
                        &format!("chapters.{index}.transition"),
                        "invalid_value",
                        format!(
                            "a transition needs both adjacent chapters to run at least {:.1} s; the shorter adjacent chapter runs {:.3} s",
                            MIN_TRANSITION_CHAPTER_SECONDS,
                            shorter as f64 / TICKS_PER_SECOND
                        ),
                    ));
                }
                TRANSITION_OVERLAP_TICKS
            }
            None => 0,
        };
        let start_ticks = if index == 0 {
            0
        } else {
            previous_end.saturating_sub(overlap_ticks)
        };
        let end_ticks = start_ticks.saturating_add(duration_ticks);
        chapter.start_ticks = start_ticks;
        chapter.end_ticks = end_ticks;
        previous_end = end_ticks;
        previous_duration = duration_ticks;
    }
    let total_ticks = previous_end;

    // 4. Render every slide chapter through `decks.animate` (one motion clip per chapter).
    for (index, chapter) in chapters.iter_mut().enumerate() {
        if chapter.kind != ChapterKind::Slide {
            continue;
        }
        let deck_ref = deck.as_ref().ok_or_else(|| {
            invalid(
                &format!("chapters.{index}.source"),
                "invalid_value",
                "a slide chapter needs the top-level deck",
            )
        })?;
        let slide_index = chapter.slide_index.ok_or_else(ActionError::internal)?;
        let slide = deck_ref
            .slides
            .get(slide_index)
            .ok_or_else(ActionError::internal)?;
        let slide_model = film_slide_json(slide)?;
        let mut deck_map = Map::new();
        deck_map.insert("title".to_owned(), json!(deck_ref.title.clone()));
        deck_map.insert("slides".to_owned(), Value::Array(vec![slide_model]));
        if let Some(animation) = &chapter.animation {
            deck_map.insert(
                "animation".to_owned(),
                serde_json::to_value(animation).map_err(ActionError::serialize)?,
            );
        }
        let mut motion = Map::new();
        motion.insert("fps".to_owned(), json!(output.fps));
        motion.insert("width".to_owned(), json!(output.width));
        motion.insert("height".to_owned(), json!(output.height));
        // The resolved theme profile reaches the animated page as the complete deck theme
        // (palette roles, surface, border, font family and radius), matching the standalone
        // deck emitted below through `media.generate_deck`.
        let duration_ms = (chapter.duration_seconds * 1000.0).round() as u32;
        let mut animate_input = Map::new();
        animate_input.insert("deck".to_owned(), Value::Object(deck_map));
        animate_input.insert("motion".to_owned(), Value::Object(motion));
        animate_input.insert("slide_durations_ms".to_owned(), json!([duration_ms]));
        animate_input.insert("assemble".to_owned(), json!(false));
        if let Some(theme) = &deck_theme {
            animate_input.insert(
                "theme".to_owned(),
                serde_json::to_value(theme).map_err(ActionError::serialize)?,
            );
        }
        let slide_deadline = step_deadline(deadline, SLIDE_BUDGET_MS);
        let slide_output = invoke_step_before(
            pool,
            ctx,
            "slide",
            DECKS_ANIMATE,
            Value::Object(animate_input),
            slide_deadline,
        )
        .await?;
        let clip_document = output_clip_document_id("slide", &slide_output)?;
        let field = format!("chapters.{index}.source");
        let info = load_document(pool, ctx.tenant, clip_document, &field).await?;
        let extension = video_extension(&info.content_type).ok_or_else(|| {
            ActionError::new(
                502,
                "demo-film-slide-missing",
                format!(
                    "slide: decks.animate stored {:?}, not a video document",
                    info.content_type
                ),
            )
        })?;
        chapter.visual_document = clip_document;
        chapter.visual_content_hash = info.content_hash;
        chapter.visual_extension = extension;
    }

    // 5. Build the render plan: one segment per chapter, picture + narration tracks.
    // The loudness contract is carried only when it differs from the defaults so the canonical
    // segment key stays byte-compatible with `Plan::segment_key`'s skip-default serialisation.
    let mut settings_key = json!({
        "width": output.width,
        "height": output.height,
        "fps": output.fps,
        "sample_rate": SAMPLE_RATE,
        "caption_mode": "cue",
    });
    if (output.loudness_lufs - MASTER_LUFS).abs() > 1e-9 {
        settings_key["master_lufs"] = json!(output.loudness_lufs);
    }
    if (output.true_peak_db - MASTER_TRUE_PEAK_DB).abs() > 1e-9 {
        settings_key["true_peak_db"] = json!(output.true_peak_db);
    }
    let mut sources: Vec<Value> = Vec::new();
    let mut documents: BTreeMap<String, Uuid> = BTreeMap::new();
    let mut segments: Vec<Value> = Vec::new();
    let mut cues: Vec<Value> = Vec::new();
    let mut marks_out: Vec<FilmMarkOut> = Vec::new();
    for (index, chapter) in chapters.iter().enumerate() {
        let number = index + 1;
        let duration_ticks = chapter.end_ticks - chapter.start_ticks;
        let visual_declared = format!("chapter-{number:04}.{}", chapter.visual_extension);
        let visual_input = format!("inputs/{visual_declared}");
        sources.push(json!({
            "name": visual_input.clone(),
            "document_id": chapter.visual_document.to_string(),
            "sha256": chapter.visual_content_hash.clone(),
        }));
        documents.insert(visual_declared, chapter.visual_document);
        let trim_start = chapter
            .trim
            .as_ref()
            .and_then(|trim| trim.start_seconds)
            .unwrap_or(0.0);
        let source_in_ticks = seconds_to_ticks(trim_start);
        let source_out_ticks = (match chapter.trim.as_ref().and_then(|trim| trim.end_seconds) {
            Some(end) => seconds_to_ticks(end),
            None => source_in_ticks.saturating_add(duration_ticks),
        })
        .max(source_in_ticks.saturating_add(1));
        let single_clip = json!({
            "source": visual_input.clone(),
            "source_in_ticks": source_in_ticks,
            "source_out_ticks": source_out_ticks,
            "start_ticks": 0,
            "volume": 1.0,
            "fade_in_ticks": 0,
            "fade_out_ticks": 0,
        });
        // A mark trim removes an interior span: the source is split into the part before the
        // trimmed span and the part after it, laid end to end so the rendered segment's total
        // length is the shortened chapter. The later part's source window starts at the to_mark
        // and covers the remaining timeline; both halves keep the chapter's single source input.
        let video_clips: Vec<Value> = match &chapter.mark_trim {
            Some(span) => {
                let timeline_a =
                    seconds_to_ticks(span.from_seconds * chapter.stretch).min(duration_ticks);
                let to_ticks = seconds_to_ticks(span.to_seconds);
                let clip_b_len = duration_ticks.saturating_sub(timeline_a);
                let clip_b_in = source_in_ticks.saturating_add(to_ticks);
                let clip_b_out = clip_b_in
                    .saturating_add(clip_b_len)
                    .max(clip_b_in.saturating_add(1));
                let clip_b = json!({
                    "source": visual_input.clone(),
                    "source_in_ticks": clip_b_in,
                    "source_out_ticks": clip_b_out,
                    "start_ticks": timeline_a,
                    "volume": 1.0,
                    "fade_in_ticks": 0,
                    "fade_out_ticks": 0,
                });
                if timeline_a == 0 {
                    vec![clip_b]
                } else {
                    let clip_a = json!({
                        "source": visual_input.clone(),
                        "source_in_ticks": source_in_ticks,
                        "source_out_ticks": source_in_ticks.saturating_add(timeline_a),
                        "start_ticks": 0,
                        "volume": 1.0,
                        "fade_in_ticks": 0,
                        "fade_out_ticks": 0,
                    });
                    vec![clip_a, clip_b]
                }
            }
            None => vec![single_clip],
        };
        let mut tracks: Vec<Value> = vec![json!({
            "kind": "video",
            "muted": false,
            "hidden": false,
            "clips": video_clips,
        })];
        if let Some(narration_document) = chapter.narration_document {
            let extension = chapter
                .narration_extension
                .ok_or_else(ActionError::internal)?;
            let hash = chapter
                .narration_content_hash
                .clone()
                .ok_or_else(ActionError::internal)?;
            let narration_declared = format!("narration-{number:04}.{extension}");
            let narration_input = format!("inputs/{narration_declared}");
            sources.push(json!({
                "name": narration_input.clone(),
                "document_id": narration_document.to_string(),
                "sha256": hash,
            }));
            documents.insert(narration_declared, narration_document);
            let audio_clip = json!({
                "source": narration_input,
                "source_in_ticks": 0,
                "source_out_ticks": duration_ticks,
                "start_ticks": 0,
                "volume": 1.0,
                "fade_in_ticks": 0,
                "fade_out_ticks": 0,
            });
            tracks.push(json!({
                "kind": "audio",
                "muted": false,
                "hidden": false,
                "clips": [audio_clip],
            }));
        }
        // A chapter's caption cue ends where the next chapter's transition begins, so the cue
        // does not outlive the chapter's own picture into the overlap.
        let cue_end_ticks = chapters
            .get(index + 1)
            .map(|next| chapter.end_ticks.min(next.start_ticks))
            .unwrap_or(chapter.end_ticks);
        // Burn-in captions ride on the segment's own EDL captions (absolute timeline ticks; the
        // executor clips them to the segment window); soft captions stay out of the picture and
        // are muxed as a `mov_text` subtitle stream instead.
        let mut edl_captions: Vec<Value> = Vec::new();
        if output.caption_mode == CaptionModeIn::BurnIn
            && let Some(text) = &chapter.captions
        {
            edl_captions.push(json!({
                "start_ticks": chapter.start_ticks,
                "end_ticks": cue_end_ticks,
                "text": text.clone(),
                // The plan's Cue always serialises `words` (defaulted empty), so the segment
                // cache key must carry it too or the executor's canonical key will disagree.
                "words": [],
            }));
        }
        let edl = json!({"tracks": tracks, "captions": edl_captions});
        let key = segment_key(&settings_key, &edl)?;
        let mut segment = json!({
            "index": index as u32,
            "start_ticks": chapter.start_ticks,
            "end_ticks": chapter.end_ticks,
            "key": key,
            "edl": edl,
        });
        if let Some(transition) = chapter.transition {
            segment["transition_in"] = json!({
                "kind": transition.plan_kind(),
                "duration_ticks": TRANSITION_OVERLAP_TICKS,
            });
        }
        segments.push(segment);
        if let Some(text) = &chapter.captions {
            cues.push(json!({
                "start_ticks": chapter.start_ticks,
                "end_ticks": cue_end_ticks,
                "text": text.clone(),
            }));
        }
        let chapter_start_s = chapter.start_ticks as f64 / TICKS_PER_SECOND;
        for mark in &chapter.marks {
            // A trimmed idle span shifts marks at or after its end earlier by the removed
            // duration; the two boundary marks stay and marks strictly inside the removed span
            // have no frame left to point at.
            let local_seconds = match &chapter.mark_trim {
                Some(span) => {
                    let removed = span.to_seconds - span.from_seconds;
                    if mark.at_seconds <= span.from_seconds {
                        mark.at_seconds * chapter.stretch
                    } else if mark.at_seconds >= span.to_seconds {
                        (mark.at_seconds - removed) * chapter.stretch
                    } else {
                        continue;
                    }
                }
                None => mark.at_seconds * chapter.stretch,
            };
            marks_out.push(FilmMarkOut {
                chapter: index as u32,
                key: mark.key.clone(),
                at_seconds: round_seconds(chapter_start_s + local_seconds),
            });
        }
    }
    let mut settings_plan = settings_key.clone();
    settings_plan["name"] = json!(FILM_RENDER_NAME);
    let plan_value = json!({
        "schema": "studio.render-plan/1",
        "settings": settings_plan,
        "sources": sources,
        "segments": segments,
    });
    let plan_bytes = serde_json::to_vec(&plan_value).map_err(ActionError::serialize)?;
    let plan_sha = crate::spec::sha256_hex(&plan_bytes);
    let plan_document = store_bytes_document(
        pool,
        ctx,
        "Demo film render plan",
        "application/json",
        plan_bytes,
        "plan",
    )
    .await?;
    documents.insert("plan".to_owned(), plan_document);

    // 6. Render the timeline and store the film artefact.
    let render_input = json!({
        "documents": documents,
        "plan": {"document_id": plan_document, "sha256": plan_sha},
        "settings": {
            "width": output.width,
            "height": output.height,
            "fps": output.fps,
            "sample_rate": SAMPLE_RATE,
            "name": FILM_RENDER_NAME,
            "master_lufs": output.loudness_lufs,
            "true_peak_db": output.true_peak_db,
        },
        "quality": "final",
    });
    let render_output = invoke_step(pool, ctx, "render", RENDER_TIMELINE, render_input).await?;
    let render_job = output_job_id("render", &render_output)?;
    wait_for_job(
        pool,
        ctx.tenant,
        render_job,
        "render",
        step_deadline(deadline, RENDER_BUDGET_MS),
    )
    .await?;
    let mut film_document = store_artefact(
        pool,
        ctx,
        render_job,
        FILM_RENDER_NAME,
        "video/mp4",
        "Demo film",
        "render",
    )
    .await?;

    // 7. Sidecar captions and the soft subtitle mux when any chapter carries caption text.
    let mut captions_srt_document_id = None;
    let mut captions_vtt_document_id = None;
    if !cues.is_empty() {
        let srt_job = enqueue_export_captions(pool, ctx, &cues, "srt").await?;
        wait_for_job(
            pool,
            ctx.tenant,
            srt_job,
            "captions-srt",
            step_deadline(deadline, CAPTIONS_BUDGET_MS),
        )
        .await?;
        let srt_document = store_artefact(
            pool,
            ctx,
            srt_job,
            "captions.srt",
            "application/x-subrip",
            "Demo film captions (SRT)",
            "captions-srt",
        )
        .await?;
        let vtt_job = enqueue_export_captions(pool, ctx, &cues, "vtt").await?;
        wait_for_job(
            pool,
            ctx.tenant,
            vtt_job,
            "captions-vtt",
            step_deadline(deadline, CAPTIONS_BUDGET_MS),
        )
        .await?;
        let vtt_document = store_artefact(
            pool,
            ctx,
            vtt_job,
            "captions.vtt",
            "text/vtt",
            "Demo film captions (VTT)",
            "captions-vtt",
        )
        .await?;
        if output.caption_mode == CaptionModeIn::Soft {
            let mut mux_input = Map::new();
            mux_input.insert("video_document".to_owned(), json!(film_document));
            mux_input.insert("subtitle_document".to_owned(), json!(srt_document));
            mux_input.insert("output_name".to_owned(), json!(FILM_NAME));
            mux_input.insert("loudness_lufs".to_owned(), json!(output.loudness_lufs));
            mux_input.insert("true_peak_db".to_owned(), json!(output.true_peak_db));
            if let Some(language) = &output.subtitle_language {
                mux_input.insert("subtitle_language".to_owned(), json!(language));
            }
            let mux_output =
                invoke_step(pool, ctx, "mux", MUX_VIDEO, Value::Object(mux_input)).await?;
            let mux_job = output_job_id("mux", &mux_output)?;
            wait_for_job(
                pool,
                ctx.tenant,
                mux_job,
                "mux",
                step_deadline(deadline, MUX_BUDGET_MS),
            )
            .await?;
            film_document = store_artefact(
                pool,
                ctx,
                mux_job,
                FILM_NAME,
                "video/mp4",
                "Demo film",
                "mux",
            )
            .await?;
        }
        captions_srt_document_id = Some(srt_document);
        captions_vtt_document_id = Some(vtt_document);
    }

    // 8. Store the aligned marks document.
    let marks_bytes = serde_json::to_vec(&marks_out).map_err(ActionError::serialize)?;
    let marks_document = store_bytes_document(
        pool,
        ctx,
        "Demo film marks",
        "application/json",
        marks_bytes,
        "marks",
    )
    .await?;

    // 9. Emit the standalone deck through `media.generate_deck` when a deck block was supplied.
    let mut deck_pptx_document_id = None;
    let mut deck_pdf_document_id = None;
    if let Some(deck_ref) = &deck {
        let mut slides: Vec<Value> = Vec::with_capacity(deck_ref.slides.len());
        for slide in &deck_ref.slides {
            slides.push(generate_deck_slide_json(slide)?);
        }
        let mut deck_input = Map::new();
        deck_input.insert("title".to_owned(), json!(deck_ref.title.clone()));
        deck_input.insert("slides".to_owned(), Value::Array(slides));
        deck_input.insert("formats".to_owned(), json!(["pptx", "pdf"]));
        if let Some(theme) = &deck_ref.theme {
            deck_input.insert(
                "theme".to_owned(),
                serde_json::to_value(theme).map_err(ActionError::serialize)?,
            );
        }
        // The standalone deck carries the deck-level animation AND each slide chapter's own
        // animation/transition re-keyed onto that chapter's deck slide, so the two outputs
        // agree about a slide's animation instead of only the film clip seeing it.
        let mut deck_animation = deck_ref.animation.clone().unwrap_or_default();
        for (chapter_index, chapter) in chapters.iter().enumerate() {
            if chapter.kind != ChapterKind::Slide {
                continue;
            }
            let Some(animation) = &chapter.animation else {
                continue;
            };
            let slide_index = chapter.slide_index.ok_or_else(ActionError::internal)?;
            for key in animation
                .animations
                .keys()
                .chain(animation.transitions.keys())
            {
                if key != "slide_1" {
                    return Err(invalid(
                        &format!("chapters.{chapter_index}.animation"),
                        "animation_slide_key",
                        format!(
                            "chapter animation key {key:?} must be `slide_1` (the chapter's single slide)"
                        ),
                    ));
                }
            }
            let target = conveyor_deck::AnimationMetadata::slide_key(slide_index + 1);
            if let Some(entries) = animation.animations.get("slide_1") {
                if deck_animation.animations.contains_key(&target) {
                    return Err(invalid(
                        &format!("chapters.{chapter_index}.animation"),
                        "animation_conflict",
                        format!(
                            "slide {} already carries animations from deck.animation; declare them in one place",
                            slide_index + 1
                        ),
                    ));
                }
                deck_animation
                    .animations
                    .insert(target.clone(), entries.clone());
            }
            if let Some(transition) = animation.transitions.get("slide_1") {
                if deck_animation.transitions.contains_key(&target) {
                    return Err(invalid(
                        &format!("chapters.{chapter_index}.animation"),
                        "animation_conflict",
                        format!(
                            "slide {} already carries a transition from deck.animation; declare it in one place",
                            slide_index + 1
                        ),
                    ));
                }
                deck_animation
                    .transitions
                    .insert(target.clone(), *transition);
            }
        }
        if !deck_animation.is_empty() {
            deck_input.insert(
                "animation".to_owned(),
                serde_json::to_value(&deck_animation).map_err(ActionError::serialize)?,
            );
        }
        let deck_output =
            invoke_step(pool, ctx, "deck", GENERATE_DECK, Value::Object(deck_input)).await?;
        deck_pptx_document_id = deck_output
            .get("pptx_document_id")
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok());
        deck_pdf_document_id = deck_output
            .get("pdf_document_id")
            .and_then(Value::as_str)
            .and_then(|id| Uuid::parse_str(id).ok());
        if deck_pptx_document_id.is_none() || deck_pdf_document_id.is_none() {
            return Err(ActionError::new(
                502,
                "demo-film-deck-missing",
                "deck: media.generate_deck returned no pptx/pdf document id",
            ));
        }
    }

    let chapters_out: Vec<FilmChapterOut> = chapters
        .iter()
        .enumerate()
        .map(|(index, chapter)| FilmChapterOut {
            index: index as u32,
            kind: chapter.kind.as_str().to_owned(),
            source: chapter.source.clone(),
            start_s: round_seconds(chapter.start_ticks as f64 / TICKS_PER_SECOND),
            duration_s: round_seconds(
                (chapter.end_ticks - chapter.start_ticks) as f64 / TICKS_PER_SECOND,
            ),
            stretched: chapter.stretched,
            narration_document: chapter.narration_document,
            visual_document: Some(chapter.visual_document),
        })
        .collect();
    Ok(DemoFilmOut {
        film_document_id: film_document,
        captions_srt_document_id,
        captions_vtt_document_id,
        marks_document_id: marks_document,
        marks: marks_out,
        deck_pptx_document_id,
        deck_pdf_document_id,
        chapters: chapters_out,
        duration_s: round_seconds(total_ticks as f64 / TICKS_PER_SECOND),
    })
}

// ── documents ──────────────────────────────────────────────────────────────────────────────

struct DocInfo {
    content_type: String,
    content_hash: String,
}

async fn load_document(
    pool: &PgPool,
    tenant: TenantId,
    document_id: Uuid,
    field: &str,
) -> Result<DocInfo, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "demo_film: scope a document read");
        ActionError::internal()
    })?;
    let record = store::document::get_document_tx(&mut tx, tenant, document_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %document_id, "demo_film: read a document");
            ActionError::internal()
        })?;
    let _ = tx.rollback().await;
    let record = record.ok_or_else(|| {
        invalid(
            field,
            "not_found",
            "names a document this tenant does not have",
        )
    })?;
    if record.status != "active" || record.object_key.is_none() {
        return Err(invalid(
            field,
            "not_active",
            "the document is not active or has no stored bytes",
        ));
    }
    let content_type = record
        .meta
        .get("content_type")
        .and_then(Value::as_str)
        .unwrap_or("application/octet-stream")
        .to_owned();
    let content_hash = record.content_hash.ok_or_else(ActionError::internal)?;
    Ok(DocInfo {
        content_type,
        content_hash,
    })
}

/// The ffprobe wall-clock ceiling for measuring one stored clip or narration document.
const PROBE_TIMEOUT: Duration = Duration::from_secs(15);

/// What `ffprobe -print_format json -show_format -show_streams` reported for one media document.
#[derive(Clone, Copy, Debug)]
struct MediaProbe {
    duration_seconds: f64,
    has_video: bool,
    has_audio: bool,
}

enum DurationProbe {
    Measured(MediaProbe),
    ToolMissing,
    Invalid(String),
}

/// Where ffprobe lives: the explicit override, the standard absolute locations (including the
/// Homebrew prefix used on developer machines) and finally `PATH`.
fn ffprobe_binary() -> Option<String> {
    if let Ok(configured) = std::env::var("CONVEYOR_FFPROBE_BIN") {
        let trimmed = configured.trim();
        if !trimmed.is_empty() && Path::new(trimmed).is_file() {
            return Some(trimmed.to_owned());
        }
    }
    for candidate in [
        "/usr/bin/ffprobe",
        "/usr/local/bin/ffprobe",
        "/opt/homebrew/bin/ffprobe",
        "/opt/homebrew/opt/ffmpeg-full/bin/ffprobe",
    ] {
        if Path::new(candidate).is_file() {
            return Some(candidate.to_owned());
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for directory in std::env::split_paths(&paths) {
            let candidate = directory.join("ffprobe");
            if candidate.is_file() {
                return Some(candidate.display().to_string());
            }
        }
    }
    None
}

fn probe_seconds(value: &Value) -> Option<f64> {
    let parsed = if let Some(number) = value.as_f64() {
        number
    } else {
        value.as_str()?.trim().parse::<f64>().ok()?
    };
    (parsed.is_finite() && parsed > 0.0).then_some(parsed)
}

fn probe_duration_from_json(value: &Value) -> Option<f64> {
    value
        .get("format")
        .and_then(|format| format.get("duration"))
        .and_then(probe_seconds)
        .or_else(|| {
            value
                .get("streams")
                .and_then(Value::as_array)
                .and_then(|streams| {
                    streams
                        .iter()
                        .filter_map(|stream| stream.get("duration").and_then(probe_seconds))
                        .next()
                })
        })
}

async fn probe_media_bytes(bytes: &[u8], extension: &str) -> DurationProbe {
    let Some(tool) = ffprobe_binary() else {
        return DurationProbe::ToolMissing;
    };
    let path = std::env::temp_dir().join(format!(
        "conveyor-demo-film-probe-{}.{}",
        Uuid::now_v7(),
        extension
    ));
    if let Err(error) = std::fs::write(&path, bytes) {
        return DurationProbe::Invalid(format!("cannot write the probe temp file: {error}"));
    }
    let args = vec![
        "-v".to_owned(),
        "error".to_owned(),
        "-print_format".to_owned(),
        "json".to_owned(),
        "-show_format".to_owned(),
        "-show_streams".to_owned(),
        path.display().to_string(),
    ];
    let outcome = tokio::time::timeout(
        PROBE_TIMEOUT,
        conveyor_media::common::process::run(&tool, &args),
    )
    .await;
    let _ = std::fs::remove_file(&path);
    let finished = match outcome {
        Ok(Ok(finished)) => finished,
        Ok(Err(conveyor_media::common::CapabilityError::ToolMissing { .. })) => {
            return DurationProbe::ToolMissing;
        }
        Ok(Err(error)) => {
            return DurationProbe::Invalid(format!("ffprobe could not run: {error}"));
        }
        Err(_) => {
            return DurationProbe::Invalid(format!(
                "ffprobe exceeded its {} s measurement ceiling",
                PROBE_TIMEOUT.as_secs()
            ));
        }
    };
    if !finished.ok() {
        return DurationProbe::Invalid(format!(
            "ffprobe could not read the media: {}",
            finished.tail()
        ));
    }
    let value: Value = match serde_json::from_slice(&finished.stdout) {
        Ok(value) => value,
        Err(error) => {
            return DurationProbe::Invalid(format!("ffprobe emitted unreadable JSON: {error}"));
        }
    };
    let streams = value
        .get("streams")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let has_video = streams
        .iter()
        .any(|stream| stream.get("codec_type").and_then(Value::as_str) == Some("video"));
    let has_audio = streams
        .iter()
        .any(|stream| stream.get("codec_type").and_then(Value::as_str) == Some("audio"));
    match probe_duration_from_json(&value) {
        Some(duration_seconds) => DurationProbe::Measured(MediaProbe {
            duration_seconds,
            has_video,
            has_audio,
        }),
        None => DurationProbe::Invalid("ffprobe reported no positive duration".to_owned()),
    }
}

async fn fetch_document_bytes(
    pool: &PgPool,
    tenant: TenantId,
    document_id: Uuid,
    field: &str,
) -> Result<Vec<u8>, ActionError> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        tracing::error!(%error, "demo_film: scope the media document read");
        ActionError::internal()
    })?;
    let loaded = crate::documents::actions::fetch_bytes(&mut tx, tenant, document_id, ACTION).await;
    let _ = tx.rollback().await;
    loaded.map(|loaded| loaded.bytes).map_err(|error| {
        invalid(
            field,
            "unreadable_media",
            format!("cannot read the document's bytes: {}", error.detail),
        )
    })
}

/// Measure a clip chapter's decoded length. `Ok(None)` means ffprobe is not installed on this
/// host, so validation defers to the renderer's own conform pass.
async fn probe_clip_duration(
    pool: &PgPool,
    tenant: TenantId,
    document_id: Uuid,
    extension: &str,
    field: &str,
) -> Result<Option<f64>, ActionError> {
    let bytes = fetch_document_bytes(pool, tenant, document_id, field).await?;
    match probe_media_bytes(&bytes, extension).await {
        DurationProbe::Measured(probe) if probe.has_video => Ok(Some(probe.duration_seconds)),
        DurationProbe::Measured(_) => Err(invalid(
            field,
            "unreadable_media",
            "the clip document carries no video stream",
        )),
        DurationProbe::ToolMissing => {
            tracing::warn!(
                field,
                "demo_film: ffprobe is not available; clip duration validation deferred to the renderer"
            );
            Ok(None)
        }
        DurationProbe::Invalid(detail) => Err(invalid(field, "unreadable_media", detail)),
    }
}

/// Validate a clip chapter's source window against its decoded length. A trim or mark-trim
/// window that starts at or past the decoded clip end can never produce a frame and is refused;
/// a declared duration beyond the clip end is freeze-padded by the renderer instead.
fn validate_clip_bounds(
    chapter: &ChapterRuntime,
    index: usize,
    decoded_seconds: f64,
) -> Result<(), ActionError> {
    let Some(trim) = &chapter.trim else {
        return Ok(());
    };
    if let Some(start) = trim.start_seconds
        && start >= decoded_seconds
    {
        return Err(invalid(
            &format!("chapters.{index}.trim.start_seconds"),
            "out_of_range",
            format!(
                "trim starts at {start:.3} s, at or past the clip's decoded end {decoded_seconds:.3} s"
            ),
        ));
    }
    if let Some(span) = &chapter.mark_trim {
        let source_start = trim.start_seconds.unwrap_or(0.0) + span.to_seconds;
        if source_start >= decoded_seconds {
            return Err(invalid(
                &format!("chapters.{index}.trim.to_mark"),
                "out_of_range",
                format!(
                    "the clip's remaining source starts at {source_start:.3} s, at or past the clip's decoded end {decoded_seconds:.3} s"
                ),
            ));
        }
    }
    Ok(())
}

/// Measure one narration document: WAV from its header (fast and pure), every accepted format via
/// ffprobe, with a typed refusal when the document cannot be measured.
async fn narration_duration(
    pool: &PgPool,
    tenant: TenantId,
    document_id: Uuid,
    content_type: &str,
    extension: &str,
    field: &str,
) -> Result<f64, ActionError> {
    let bytes = fetch_document_bytes(pool, tenant, document_id, field).await?;
    if content_type == "audio/wav"
        && let Some(seconds) = crate::integrations::audio::wav_duration_secs(&bytes)
            .and_then(|duration| duration.to_string().parse::<f64>().ok())
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
    {
        return Ok(seconds);
    }
    match probe_media_bytes(&bytes, extension).await {
        DurationProbe::Measured(probe) if probe.has_audio => Ok(probe.duration_seconds),
        DurationProbe::Measured(_) => Err(invalid(
            field,
            "unreadable_media",
            format!("the {content_type} narration document carries no audio stream"),
        )),
        DurationProbe::ToolMissing => Err(invalid(
            field,
            "unmeasurable_audio",
            format!(
                "ffprobe is required to measure a {content_type} narration; supply a WAV narration or ensure ffprobe is available"
            ),
        )),
        DurationProbe::Invalid(detail) => Err(invalid(field, "unreadable_media", detail)),
    }
}

async fn store_bytes_document(
    pool: &PgPool,
    ctx: &HandlerCtx,
    title: &str,
    content_type: &str,
    bytes: Vec<u8>,
    step: &str,
) -> Result<Uuid, ActionError> {
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, step, "demo_film: scope a document write");
            ActionError::internal()
        })?;
    let (document, _size) = crate::documents::actions::create_from_bytes(
        &mut tx,
        &ctx.call(),
        crate::documents::actions::NewBytesDocument {
            action: ACTION,
            title,
            content_type,
            kind: "document",
            project_id: None,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(json!({"action": ACTION, "step": step})),
        },
        bytes,
    )
    .await?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, step, "demo_film: commit the document");
        ActionError::internal()
    })?;
    Uuid::parse_str(&document.id).map_err(|error| {
        tracing::error!(%error, step, "demo_film: the stored document id is not a UUID");
        ActionError::internal()
    })
}

/// Derive a succeeded job's artefact and store it as an active tenant document.
#[allow(clippy::too_many_arguments)]
async fn store_artefact(
    pool: &PgPool,
    ctx: &HandlerCtx,
    job_id: Uuid,
    expected_name: &str,
    expected_content_type: &str,
    title: &str,
    step: &str,
) -> Result<Uuid, ActionError> {
    let run = store::runner::latest(pool, ctx.tenant, job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "demo_film: read the job's attempt");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let artefacts = store::runner::artefacts(pool, ctx.tenant, run.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "demo_film: read the attempt's artefacts");
            ActionError::internal()
        })?;
    let artefact = artefacts
        .iter()
        .find(|artefact| {
            artefact.name == expected_name && artefact.content_type == expected_content_type
        })
        .or_else(|| {
            artefacts
                .iter()
                .find(|artefact| artefact.name == expected_name)
        })
        .or_else(|| {
            artefacts
                .iter()
                .find(|artefact| artefact.content_type == expected_content_type)
        })
        .or_else(|| artefacts.first())
        .ok_or_else(|| {
            tracing::error!(%job_id, step, "demo_film: the job succeeded but stored no artefact");
            ActionError::new(
                502,
                "demo-film-artefact-missing",
                format!("{step}: job {job_id} succeeded but stored no artefact"),
            )
        })?;

    let document_id = Uuid::now_v7();
    let created_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "demo_film: scope the document write");
            ActionError::internal()
        })?;
    store::document::create_document_tx(
        &mut tx,
        ctx.tenant,
        &store::document::NewDocument {
            id: document_id,
            project_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: Some(artefact.object_key.clone()),
            content_hash: Some(artefact.sha256.clone()),
            card_id: None,
            parent_document_id: None,
            body: None,
            external_ref: None,
            meta: json!({
                "content_type": artefact.content_type.clone(),
                "size_bytes": artefact.bytes,
                "sha256": artefact.sha256.clone(),
                "job_id": job_id,
                "action": ACTION,
                "step": step,
            }),
            publishable: false,
            category: None,
            unit: None,
            created_by,
            updated_by: created_by,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, %job_id, step, "demo_film: write the stored document");
        ActionError::internal()
    })?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, %document_id, "demo_film: commit the stored document");
        ActionError::internal()
    })?;
    Ok(document_id)
}

// ── media helpers ─────────────────────────────────────────────────────────────────────────

fn video_extension(content_type: &str) -> Option<&'static str> {
    match content_type {
        "video/mp4" => Some("mp4"),
        "video/quicktime" => Some("mov"),
        "video/webm" => Some("webm"),
        _ => None,
    }
}

fn image_extension(content_type: &str) -> Option<&'static str> {
    match content_type {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/gif" => Some("gif"),
        _ => None,
    }
}

/// The audio MIME types the document store accepts (`crate::documents::ALLOWED_CONTENT_TYPES`):
/// WAV, MP3, OGG and FLAC. The extension list stays identical to the upload allowlist so a
/// narration this action accepts can always be stored and a stored audio document can be used.
fn audio_extension(content_type: &str) -> Option<&'static str> {
    match content_type {
        "audio/wav" => Some("wav"),
        "audio/mpeg" => Some("mp3"),
        "audio/ogg" => Some("ogg"),
        "audio/flac" => Some("flac"),
        _ => None,
    }
}

fn seconds_to_ticks(seconds: f64) -> u64 {
    (seconds.max(0.0) * TICKS_PER_SECOND).round() as u64
}

fn round_seconds(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

/// The segment cache key, byte-compatible with `Plan::segment_key` in
/// `apps/media/src/timeline/plan.rs` and `studio.render_start`'s `final_segment_key`.
fn segment_key(settings_key: &Value, edl: &Value) -> Result<String, ActionError> {
    let master_lufs = settings_key
        .get("master_lufs")
        .and_then(Value::as_f64)
        .unwrap_or(MASTER_LUFS);
    let true_peak_db = settings_key
        .get("true_peak_db")
        .and_then(Value::as_f64)
        .unwrap_or(MASTER_TRUE_PEAK_DB);
    let canonical = json!({
        "audio_contract": {
            "master_lufs": master_lufs,
            "true_peak_db": true_peak_db,
            "sample_rate": SAMPLE_RATE,
        },
        "edl": edl,
        "encoder": {
            "video_codec": "h264",
            "crf": 18,
            "pix_fmt": "yuv420p",
            "audio_codec": "aac",
            "audio_bitrate": "192k",
        },
        "settings": settings_key,
    });
    let bytes = serde_json::to_vec(&canonical).map_err(|error| {
        tracing::error!(%error, "demo_film: the segment key does not serialise");
        ActionError::internal()
    })?;
    Ok(crate::spec::sha256_hex(&bytes))
}

fn film_slide_json(slide: &DeckSlideIn) -> Result<Value, ActionError> {
    let layout = deck_slide_layout(slide);
    let mut map = Map::new();
    map.insert("layout".to_owned(), json!(layout));
    match layout {
        "title" => {
            map.insert("title".to_owned(), json!(slide.title.clone()));
            match slide
                .subtitle
                .as_deref()
                .map(str::trim)
                .filter(|subtitle| !subtitle.is_empty())
            {
                Some(subtitle) => {
                    map.insert("subtitle".to_owned(), json!(subtitle));
                }
                None => {
                    map.insert("subtitle".to_owned(), Value::Null);
                }
            }
        }
        "bullets" => {
            map.insert("title".to_owned(), json!(slide.title.clone()));
            map.insert("bullets".to_owned(), json!(slide.bullets.clone()));
        }
        "notes" => {
            map.insert("title".to_owned(), json!(slide.title.clone()));
            let notes: Vec<String> = slide
                .notes
                .as_deref()
                .unwrap_or_default()
                .lines()
                .map(str::to_owned)
                .collect();
            map.insert("notes".to_owned(), json!(notes));
        }
        "image" => {
            return Err(invalid(
                "deck.slides",
                "unsupported_layout",
                "an image slide cannot be animated as a film slide chapter; use a still chapter with the image document",
            ));
        }
        other => {
            return Err(invalid(
                "deck.slides",
                "unknown_layout",
                format!("{other:?} is not a deck layout"),
            ));
        }
    }
    Ok(Value::Object(map))
}

fn generate_deck_slide_json(slide: &DeckSlideIn) -> Result<Value, ActionError> {
    let layout = deck_slide_layout(slide);
    let mut map = Map::new();
    map.insert("layout".to_owned(), json!(layout));
    map.insert("title".to_owned(), json!(slide.title.clone()));
    if let Some(subtitle) = &slide.subtitle {
        map.insert("subtitle".to_owned(), json!(subtitle.clone()));
    }
    if !slide.bullets.is_empty() {
        map.insert("bullets".to_owned(), json!(slide.bullets.clone()));
    }
    if let Some(notes) = &slide.notes {
        map.insert("notes".to_owned(), json!(notes.clone()));
    }
    if let Some(caption) = &slide.caption {
        map.insert("caption".to_owned(), json!(caption.clone()));
    }
    if let Some(document) = slide.image_document {
        map.insert("image_document".to_owned(), json!(document));
    }
    if let Some(encoded) = &slide.image_base64 {
        map.insert("image_base64".to_owned(), json!(encoded.clone()));
    }
    Ok(Value::Object(map))
}

// ── enqueue and dispatch ───────────────────────────────────────────────────────────────────

async fn enqueue_export_captions(
    pool: &PgPool,
    ctx: &HandlerCtx,
    cues: &[Value],
    format: &str,
) -> Result<Uuid, ActionError> {
    let mut input = Map::new();
    input.insert("cues".to_owned(), Value::Array(cues.to_vec()));
    input.insert("format".to_owned(), json!(format));
    let output = invoke_step(pool, ctx, "captions", EXPORT_CAPTIONS, Value::Object(input)).await?;
    output_job_id("captions", &output)
}

/// Invoke one registered action through the engine and return its output value.
async fn invoke_step(
    pool: &PgPool,
    ctx: &HandlerCtx,
    step: &'static str,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    let request = InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: ctx.approval_id,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.clone(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority: Authority::Internal,
        request_id: ctx.request_id.clone(),
        trace_id: None,
        depth: ctx.depth.saturating_add(1),
        app_key: ctx.app_key.clone(),
        usage: ctx.usage.clone(),
        credential_alias: None,
    };
    let outcome = crate::invoke::invoke(pool, crate::registry::registry(), ctx.tenant, request)
        .await
        .map_err(|error| {
            tracing::warn!(
                action,
                step,
                status = error.status,
                code = error.code,
                detail = %error.detail,
                "demo_film: a composed action refused"
            );
            ActionError::new(
                error.status,
                error.code,
                format!("{step}: {}: {}", error.code, error.detail),
            )
        })?;
    outcome.body.get("output").cloned().ok_or_else(|| {
        tracing::error!(
            action,
            step,
            "demo_film: the composed action returned no output"
        );
        ActionError::internal()
    })
}

/// Invoke one registered action bounded by the step's own deadline (synchronous legs).
async fn invoke_step_before(
    pool: &PgPool,
    ctx: &HandlerCtx,
    step: &'static str,
    action: &str,
    input: Value,
    deadline: Instant,
) -> Result<Value, ActionError> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(synchronous_step_timeout(step));
    }
    match tokio::time::timeout(left, invoke_step(pool, ctx, step, action, input)).await {
        Ok(result) => result,
        Err(_) => Err(synchronous_step_timeout(step)),
    }
}

fn synchronous_step_timeout(step: &'static str) -> ActionError {
    tracing::warn!(step, "demo_film: the synchronous step's deadline elapsed");
    ActionError::new(
        504,
        "demo-film-step-timeout",
        format!(
            "{step}: the step did not finish before its deadline inside the chain's \
             {TIMEOUT_MS} ms budget"
        ),
    )
}

fn output_job_id(step: &'static str, output: &Value) -> Result<Uuid, ActionError> {
    output
        .get("job_id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(step, %output, "demo_film: the composed action named no job");
            ActionError::internal()
        })
}

fn output_document_id(step: &'static str, output: &Value) -> Result<Uuid, ActionError> {
    output
        .get("document")
        .and_then(|document| document.get("id"))
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(step, %output, "demo_film: the composed action stored no document");
            ActionError::new(
                502,
                "demo-film-document-missing",
                format!("{step}: the composed action returned no stored document"),
            )
        })
}

fn output_clip_document_id(step: &'static str, output: &Value) -> Result<Uuid, ActionError> {
    output
        .get("clip_document_ids")
        .and_then(Value::as_array)
        .and_then(|ids| ids.first())
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(step, %output, "demo_film: decks.animate returned no clip document id");
            ActionError::new(
                502,
                "demo-film-clip-missing",
                format!("{step}: decks.animate returned no clip document id"),
            )
        })
}

// ── polling ───────────────────────────────────────────────────────────────────────────────

fn step_deadline(chain: Instant, budget_ms: u64) -> Instant {
    let step = Instant::now() + Duration::from_millis(budget_ms);
    if step < chain { step } else { chain }
}

async fn wait_for_job(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    step: &'static str,
    deadline: Instant,
) -> Result<(), ActionError> {
    loop {
        let job = store::jobs::get(pool, tenant, job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, step, "demo_film: read the job");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                tracing::error!(%job_id, step, "demo_film: the enqueued job vanished");
                ActionError::internal()
            })?;
        match job.status.as_str() {
            "succeeded" => return Ok(()),
            "failed" | "dead" | "cancelled" => {
                let detail = job.last_error.as_deref().unwrap_or("no error was recorded");
                tracing::warn!(
                    %job_id,
                    step,
                    status = %job.status,
                    detail,
                    "demo_film: the step failed"
                );
                return Err(ActionError::new(
                    502,
                    "demo-film-step-failed",
                    format!(
                        "{step}: job {job_id} ended {} without a result: {detail}",
                        job.status
                    ),
                ));
            }
            _ => {}
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(step_timeout(step, job_id));
        }
        tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MS).min(left)).await;
        if Instant::now() >= deadline {
            return Err(step_timeout(step, job_id));
        }
    }
}

fn step_timeout(step: &'static str, job_id: Uuid) -> ActionError {
    tracing::warn!(%job_id, step, "demo_film: the step's deadline elapsed");
    ActionError::new(
        504,
        "demo-film-step-timeout",
        format!("{step}: job {job_id} did not finish inside the chain's {TIMEOUT_MS} ms budget"),
    )
}

// ── registration ──────────────────────────────────────────────────────────────────────────

fn demo_film_input() -> schemars::Schema {
    schemars::schema_for!(DemoFilmIn)
}
fn demo_film_output() -> schemars::Schema {
    schemars::schema_for!(DemoFilmOut)
}

fn demo_film_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(ACTION),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(demo_film_input),
        output: SchemaRef::Compiled(demo_film_output),
        // It enqueues media capability jobs, reads them back and synthesises narration.
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite, Scope::JobsRead]),
        idempotent: false,
        timeout_ms: TIMEOUT_MS,
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        // Detached: no invocation transaction is held while the chain waits (#1735 P3).
        handler: HandlerRef::Detached(demo_film_handler),
    }
}
inventory::submit! { ActionRegistration::new(demo_film_spec) }

#[cfg(test)]
mod tests {
    use super::*;

    /// The segment key must match the timeline executor's canonical JSON byte for byte.
    #[test]
    fn the_segment_key_is_a_sha256_of_the_canonical_contract() {
        let settings = json!({
            "width": 1920,
            "height": 1080,
            "fps": 30,
            "sample_rate": 48000,
            "caption_mode": "cue",
        });
        let edl = json!({"tracks": [], "captions": []});
        let key = segment_key(&settings, &edl).expect("a key");
        assert_eq!(key.len(), 64);
        assert!(key.chars().all(|c| c.is_ascii_hexdigit()));
    }

    /// The accepted narration MIME/extension pairs are exactly the document store's uploadable
    /// audio types: an accepted narration can be stored and every stored audio document has a
    /// narration extension (WAV by header, MP3/OGG/FLAC by ffprobe).
    #[test]
    fn narration_extensions_match_the_upload_allowlist() {
        let audio_types: Vec<&str> = crate::documents::ALLOWED_CONTENT_TYPES
            .iter()
            .copied()
            .filter(|content_type| content_type.starts_with("audio/"))
            .collect();
        for expected in ["audio/wav", "audio/mpeg", "audio/ogg", "audio/flac"] {
            assert!(
                audio_types.contains(&expected),
                "{expected} is the accepted narration upload set: {audio_types:?}"
            );
        }
        for content_type in &audio_types {
            assert!(
                audio_extension(content_type).is_some(),
                "{content_type} is uploadable and must have a narration extension"
            );
        }
        for content_type in ["audio/aac", "audio/mp4", "audio/x-m4a"] {
            assert!(audio_extension(content_type).is_none());
        }
    }

    /// The ffprobe measurement path reads a real non-WAV narration (MP3) and a real clip, so the
    /// accepted `audio/mpeg`/`audio/ogg`/`audio/flac` narrations are measured rather than left
    /// unaligned. Skips cleanly where ffmpeg/ffprobe are not installed.
    #[tokio::test]
    async fn ffprobe_measures_non_wav_narration_and_clip_duration() {
        use conveyor_media::common::process;
        if !(process::available("ffmpeg") && ffprobe_binary().is_some()) {
            eprintln!("ffmpeg/ffprobe not installed; skipping the probe helper case");
            return;
        }
        let dir =
            std::env::temp_dir().join(format!("conveyor-demo-film-probe-unit-{}", Uuid::now_v7()));
        std::fs::create_dir_all(&dir).expect("create the probe scratch");
        let mp3 = dir.join("voice.mp3");
        let mp4 = dir.join("clip.mp4");
        let strings = |values: &[&str]| -> Vec<String> {
            values.iter().map(|value| (*value).to_owned()).collect()
        };
        let made_mp3 = process::run(
            "ffmpeg",
            &strings(&[
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1.5:sample_rate=48000",
                "-ac",
                "2",
                &mp3.display().to_string(),
            ]),
        )
        .await
        .expect("ffmpeg runs");
        assert!(made_mp3.ok(), "generate mp3: {}", made_mp3.tail());
        let made_mp4 = process::run(
            "ffmpeg",
            &strings(&[
                "-y",
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "color=c=blue:s=64x36:d=0.5:r=30",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                &mp4.display().to_string(),
            ]),
        )
        .await
        .expect("ffmpeg runs");
        assert!(made_mp4.ok(), "generate mp4: {}", made_mp4.tail());

        let audio_bytes = std::fs::read(&mp3).expect("read the mp3");
        match probe_media_bytes(&audio_bytes, "mp3").await {
            DurationProbe::Measured(probe) => {
                assert!(probe.has_audio, "the MP3 carries audio");
                assert!(!probe.has_video);
                assert!(
                    (probe.duration_seconds - 1.5).abs() < 0.2,
                    "measured {} s",
                    probe.duration_seconds
                );
            }
            DurationProbe::ToolMissing => panic!("ffprobe was reported present"),
            DurationProbe::Invalid(error) => panic!("MP3 probe failed: {error}"),
        }
        let video_bytes = std::fs::read(&mp4).expect("read the mp4");
        match probe_media_bytes(&video_bytes, "mp4").await {
            DurationProbe::Measured(probe) => {
                assert!(probe.has_video, "the MP4 carries video");
                assert!(
                    (probe.duration_seconds - 0.5).abs() < 0.1,
                    "measured {} s",
                    probe.duration_seconds
                );
            }
            DurationProbe::ToolMissing => panic!("ffprobe was reported present"),
            DurationProbe::Invalid(error) => panic!("MP4 probe failed: {error}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
