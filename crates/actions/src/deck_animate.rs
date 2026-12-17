#![forbid(unsafe_code)]
//! `decks.animate` — one invocation turns an animated deck into timed clips and, when asked, one
//! assembled video (#1976 DS4).
//!
//! ## Why this handler is detached
//!
//! Every clip is a `media.produce_video` job, and a job enqueued from the invocation transaction is
//! invisible to the runner's worker — which claims it on another connection — until that
//! transaction commits. This action must observe the jobs finish, so it uses the engine's
//! **detached** arm (#1735 P3): it holds the pool, never the invocation transaction; every enqueue
//! is its own short transaction; and the poll sleeps holding nothing. The trade is the detached
//! arm's reach: only the engine (`Authority::Internal` — a workflow node's own dispatch) may invoke
//! it, never a direct HTTP or MCP caller.
//!
//! ## The chain
//!
//! 1. validate the whole request before anything is enqueued: the base confinement `decks.render`
//!    uses, the deck model's own refusals ([`conveyor_deck::validate`]), the 24-slide cap, the
//!    motion vocabulary, the per-slide durations, and every slide's rendered page against the page
//!    cap;
//! 2. plan the deck (`conveyor_motion::plan_deck`) and render one animated page per slide
//!    (`conveyor_motion::slide_page`);
//! 3. enqueue one registered `media.produce_video` animation job per slide, in slide order —
//!    all of them before the first poll, so the slides render concurrently rather than serially;
//! 4. poll every job against the one chain deadline and store each succeeded `video/mp4` artefact
//!    as an active tenant document (the runner already wrote the bytes; the row names them);
//! 5. a failed clip follows `fallback`: `fail` is the typed 502 naming the slide and the job;
//!    `still` enqueues the same slide's settled-still page (`conveyor_motion::still_page`) for the
//!    same duration, records the slide in `degraded_slides`, and never a silently missing clip;
//! 6. when `assemble` is true, join the clips with the registered `media.compile_video` action and
//!    store the assembled `video/mp4`; when `narration` is present, hand the assembled video and
//!    the caller's stored audio to the registered `media.mux_video` action and return the muxed
//!    document instead. A build without `media.mux_video` refuses the narration up front with the
//!    typed 422 `mux_unavailable` — it never silently returns the silent video.
//!
//! Every leg is the registered action's own enqueue, never a second copy of it. The composer adds
//! ordering and waiting, nothing else.
//!
//! ## Images and the base directory
//!
//! The page writer does no IO, so this module resolves an image slide's relative path against
//! `base` and hands the bytes to `conveyor_motion::PageImage`. The base rule is `decks.render`'s,
//! copied rather than shared because that handler's rule is private: `.` or `./…`, or an absolute
//! directory inside the server's working directory, and no `..` segment in either separator.
//!
//! ## Brand colours
//!
//! The motion page's palette is fixed by DS3 (four literal colours). A caller-supplied `brand`
//! overrides those four slots in the generated document, so the colours are honoured rather than
//! accepted and ignored: background, text, accent and muted. The substitution is exact-string and
//! deterministic, and it happens on both the animated and the still page.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use conveyor_deck::{Deck, DeckError, Slide, Theme, ThemeIssue};
use conveyor_domain::TenantId;
use conveyor_motion::{
    DeckPlan, MotionError, PageImage, PageOptions, Style, plan_deck, plan_hash, slide_page,
    stable_seed, still_page,
};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, HandlerCtx, InvokeRequest};
use crate::registry::ActionRegistration;
use crate::spec::{
    ActionKind, ActionSpec, AgentHints, Confirm, DetachedFuture, Effect, FieldError, HandlerOutput,
    HandlerRef, SchemaRef, Scope, Tenancy,
};

/// The action's name: the deck family's composing verb.
pub const DECKS_ANIMATE: &str = "decks.animate";

/// The most slides one invocation animates. Past it the caller chunks the deck itself; a
/// queue-backed action kind is deliberately out of scope (#1976).
pub const MAX_MOTION_SLIDES: usize = 24;

/// The largest one motion page may be, in characters. The page writer refuses past this; the
/// action carries the same cap because a 24-slide request multiplies it by 24.
pub const MAX_MOTION_HTML_CHARS: usize = 4_800_000;

/// The shortest one slide's clip may be, in milliseconds.
pub const MIN_SLIDE_MS: u32 = 100;

/// The longest one slide's clip may be, in milliseconds.
pub const MAX_SLIDE_MS: u32 = 120_000;

/// The action's budget. It covers every leg of the chain, not one job.
pub const TIMEOUT_MS: u32 = 900_000;

/// The chain stops this long before the engine's own deadline, so the typed timeout refusal fires
/// before the detached wrapper's whole-action timeout does.
const SAFETY_MARGIN_MS: u64 = 30_000;

/// How often the job store is read while waiting. Between reads the poll holds nothing.
const POLL_INTERVAL_MS: u64 = 500;

/// The default capture cadence.
pub const DEFAULT_FPS: u32 = 30;
/// The default canvas width.
pub const DEFAULT_WIDTH: u32 = 1920;
/// The default canvas height.
pub const DEFAULT_HEIGHT: u32 = 1080;
/// The default per-slide duration, in milliseconds.
pub const DEFAULT_SLIDE_MS: u32 = 4_000;
/// The assembled video's name when the caller names none.
pub const DEFAULT_OUTPUT_NAME: &str = "deck.mp4";

/// The frame-rate bounds the executor accepts.
const FPS_RANGE: std::ops::RangeInclusive<u32> = 1..=60;
/// The width bounds the executor accepts (even, 64..=7680).
const WIDTH_RANGE: std::ops::RangeInclusive<u32> = 64..=7_680;
/// The height bounds the executor accepts (even, 64..=4320).
const HEIGHT_RANGE: std::ops::RangeInclusive<u32> = 64..=4_320;

/// The clip job kind, exactly the action name it is invoked as.
const PRODUCE_VIDEO: &str = "media.produce_video";
/// The assemble action.
const COMPILE_VIDEO: &str = "media.compile_video";
/// The narration mux action. Absent from this build's registry today (#1802's lane registers it);
/// the action runtime-gates the leg and lands without it.
const MUX_VIDEO: &str = "media.mux_video";

// ── the input ─────────────────────────────────────────────────────────────────────────────

/// What the caller asks for: one deck, its motion, and optionally narration and assembly.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DecksAnimateIn {
    /// The deck model, exactly as `conveyor-deck` deserializes it.
    pub deck: Deck,
    /// An optional theme: a name (`conveyor`/`default`), an inline theme profile, or a stored
    /// design-theme document (`{"document_id": "…"}`). Overrides a theme carried inside `deck`,
    /// matching the standalone deck writer's resolution (`decks.render`/`media.generate_deck`).
    #[serde(
        default,
        alias = "design_theme",
        skip_serializing_if = "Option::is_none"
    )]
    pub theme: Option<crate::deck::ThemeInput>,
    /// The directory an image slide's relative path resolves against.
    #[serde(default = "default_base")]
    pub base: String,
    /// The motion vocabulary and its deterministic seed.
    #[serde(default)]
    pub motion: MotionIn,
    /// Each slide's real narration duration: one per slide, or one default spread over every
    /// slide. Defaults to `[4000]`.
    #[serde(default)]
    pub slide_durations_ms: Option<Vec<u32>>,
    /// Join the clips into one video with `media.compile_video`. Defaults to true.
    #[serde(default = "default_true")]
    pub assemble: bool,
    /// The assembled video's bare file name. Defaults to `deck.mp4`; refused when `assemble` is
    /// false.
    #[serde(default)]
    pub output_name: Option<String>,
    /// Mux the caller's stored audio onto the assembled video. Refused when `assemble` is false.
    #[serde(default)]
    pub narration: Option<NarrationIn>,
    /// What a failed clip does: `still` replaces it with the slide's settled still; `fail` (the
    /// default) is a typed 502 naming the slide and the job.
    #[serde(default)]
    pub fallback: SlideFallback,
}

/// `.` — the process working directory, which is the job's work directory in the server.
fn default_base() -> String {
    ".".to_owned()
}

/// `true` — assembly is the action's purpose; only an explicit false skips it.
fn default_true() -> bool {
    true
}

/// The motion vocabulary and the render shape.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct MotionIn {
    /// The director style; defaults to `editorial`.
    pub style: Style,
    /// The deterministic seed. Pass exactly one of `seed` and `project_id`; neither means seed 0.
    pub seed: Option<u64>,
    /// A project id, hashed to a stable seed with `conveyor_motion::stable_seed`. Pass exactly one
    /// of `seed` and `project_id`.
    pub project_id: Option<String>,
    /// The capture cadence, in `[1, 60]`; defaults to 30.
    pub fps: u32,
    /// The canvas width: even, in `[64, 7680]`; defaults to 1920.
    pub width: u32,
    /// The canvas height: even, in `[64, 4320]`; defaults to 1080.
    pub height: u32,
    /// Optional brand colours overriding the page's four palette slots.
    pub brand: Option<BrandIn>,
}

// `MotionIn`'s member defaults are the action's contract; written by hand so a partial `motion`
// object fills each member from the same constants the no-motion request uses.
impl Default for MotionIn {
    fn default() -> Self {
        Self {
            style: Style::Editorial,
            seed: None,
            project_id: None,
            fps: DEFAULT_FPS,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            brand: None,
        }
    }
}

/// The page palette's four overridable slots, each `#rrggbb`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct BrandIn {
    /// The stage and body background.
    pub background: Option<String>,
    /// The primary text colour.
    pub text: Option<String>,
    /// The accent colour (bullet markers, the glow, the accent disc).
    pub accent: Option<String>,
    /// The secondary text colour (subtitles and captions).
    pub muted: Option<String>,
}

/// The stored audio a narrated deck muxes onto its assembled video.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NarrationIn {
    /// The tenant's stored `audio/*` document.
    pub audio_document: Uuid,
}

/// What a failed clip does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SlideFallback {
    /// Replace the failed clip with the slide's settled still, held for the same duration.
    Still,
    /// Refuse the whole invocation with a typed 502 naming the slide and the job.
    #[default]
    Fail,
}

/// What the composer returns.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct DecksAnimateOut {
    /// One stored `video/mp4` document per slide, in slide order.
    pub clip_document_ids: Vec<Uuid>,
    /// The assembled `video/mp4` document (the muxed one when `narration` was asked for); absent
    /// when `assemble` is false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_document_id: Option<Uuid>,
    /// The motion plan's deterministic identity (`conveyor_motion::plan_hash`).
    pub plan_hash: String,
    /// The 1-based slide numbers a `still` fallback replaced, in slide order.
    #[serde(default)]
    pub degraded_slides: Vec<usize>,
}

// ── validation and defaults ───────────────────────────────────────────────────────────────

fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// The validated motion request.
struct Optics {
    style: Style,
    seed: u64,
    fps: u32,
    width: u32,
    height: u32,
    brand: Option<BrandIn>,
}

impl Optics {
    fn parse(input: MotionIn) -> Result<Optics, ActionError> {
        let seed = match (input.seed, input.project_id.as_deref()) {
            (Some(seed), None) => seed,
            (None, Some(project_id)) => {
                if project_id.trim().is_empty() {
                    return Err(invalid(
                        "motion.project_id",
                        "invalid_value",
                        "must not be empty; use motion.seed to name a literal seed",
                    ));
                }
                stable_seed(project_id)
            }
            (Some(_), Some(_)) => {
                return Err(invalid(
                    "motion.seed",
                    "one_of",
                    "pass exactly one of motion.seed and motion.project_id, not both",
                ));
            }
            // No seed source is the plain editorial plan: seed 0, deterministic and documented.
            (None, None) => 0,
        };
        if !FPS_RANGE.contains(&input.fps) {
            return Err(invalid(
                "motion.fps",
                "invalid_value",
                format!("must be in [{}, {}]", FPS_RANGE.start(), FPS_RANGE.end()),
            ));
        }
        check_dimension("motion.width", input.width, &WIDTH_RANGE)?;
        check_dimension("motion.height", input.height, &HEIGHT_RANGE)?;
        if let Some(brand) = &input.brand {
            check_brand(brand)?;
        }
        Ok(Optics {
            style: input.style,
            seed,
            fps: input.fps,
            width: input.width,
            height: input.height,
            brand: input.brand,
        })
    }
}

/// An even dimension inside the executor's range.
fn check_dimension(
    field: &str,
    value: u32,
    range: &std::ops::RangeInclusive<u32>,
) -> Result<(), ActionError> {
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
    Ok(())
}

/// Every supplied brand colour is `#rrggbb`.
fn check_brand(brand: &BrandIn) -> Result<(), ActionError> {
    for (field, value) in [
        ("motion.brand.background", &brand.background),
        ("motion.brand.text", &brand.text),
        ("motion.brand.accent", &brand.accent),
        ("motion.brand.muted", &brand.muted),
    ] {
        if let Some(value) = value
            && !is_hex_colour(value)
        {
            return Err(invalid(
                field,
                "invalid_value",
                "must be a #rrggbb colour, e.g. #0b0f14",
            ));
        }
    }
    Ok(())
}

/// `#` plus exactly six ASCII hex digits.
fn is_hex_colour(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value[1..]
            .chars()
            .all(|character| character.is_ascii_hexdigit())
}

/// The base refusal: a shape check plus confinement to the server's working directory.
///
/// Copied from `crates/actions/src/deck.rs` (`decks.render`'s private rule) rather than shared:
/// the two actions must refuse a base identically, and `decks.render` is another unit's file.
fn resolve_base(raw: &str) -> Result<PathBuf, ActionError> {
    let raw = raw.trim();
    let refuse = |detail: &str| invalid("base", "invalid_value", detail);
    if raw.is_empty() {
        return Err(refuse(
            "must not be empty; use `.` for the job's work directory",
        ));
    }
    if raw.split(['/', '\\']).any(|segment| segment == "..") {
        return Err(refuse(
            "must not contain a `..` segment; image paths resolve inside the base",
        ));
    }

    let path = Path::new(raw);
    if path.is_absolute() {
        let working_directory = std::env::current_dir().map_err(|_| ActionError::internal())?;
        if !path.starts_with(&working_directory) {
            return Err(refuse(
                "an absolute base must be inside the server's working directory; use `.` or a \
                 `./…` path for the job's work directory",
            ));
        }
        return Ok(path.to_path_buf());
    }
    if raw == "." || raw.starts_with("./") || raw.starts_with(".\\") {
        return Ok(path.to_path_buf());
    }
    Err(refuse(
        "must be `.`, a `./…` path, or an absolute directory inside the server's working \
         directory",
    ))
}

/// The deck model's typed refusal, on the `deck` field, with the model's own slug.
fn deck_error(error: DeckError) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: "deck".to_owned(),
        code: error.code().to_owned(),
        detail: error.to_string(),
    }])
}

/// A deck-level refusal raised here rather than by the model.
fn deck_refusal(code: &str, detail: impl Into<String>) -> ActionError {
    invalid("deck", code, detail)
}

/// How the caller's `theme` input was resolved before the deck and its pages are validated.
enum ThemeResolution {
    /// No `theme` input: the deck's own embedded theme (validated by the deck model) applies.
    DeckDefault,
    /// Named `conveyor`/`default`: the writer's fixed palette and font, clearing any deck theme.
    Plain,
    /// An explicit inline or stored design-theme profile.
    Profile(Box<Theme>),
}

/// Resolve the action's `theme` input exactly as the standalone deck writer does: a named theme
/// is `conveyor`/`default` or refused as unsupported; an inline profile is validated; a stored
/// design-theme document is fetched as `application/json`, parsed and validated before any job
/// is enqueued.
async fn resolve_theme(
    pool: &PgPool,
    tenant: TenantId,
    input: Option<&crate::deck::ThemeInput>,
) -> Result<ThemeResolution, ActionError> {
    let Some(input) = input else {
        return Ok(ThemeResolution::DeckDefault);
    };
    match input {
        crate::deck::ThemeInput::Named(name) => match name.trim() {
            "conveyor" | "default" => Ok(ThemeResolution::Plain),
            other => Err(invalid(
                "theme",
                "unsupported",
                format!(
                    "{other:?} is not a theme this writer can apply; name `conveyor` or \
                     `default`, supply an inline theme profile, or name a stored design-theme \
                     document"
                ),
            )),
        },
        crate::deck::ThemeInput::Inline(theme) => {
            theme.validate().map_err(theme_refusal)?;
            Ok(ThemeResolution::Profile(Box::new(theme.clone())))
        }
        crate::deck::ThemeInput::Document(reference) => {
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
                tracing::error!(%error, "decks.animate: scope the theme document read");
                ActionError::internal()
            })?;
            let loaded = crate::documents::actions::fetch_bytes(
                &mut tx,
                tenant,
                reference.document_id,
                DECKS_ANIMATE,
            )
            .await;
            let _ = tx.rollback().await;
            let loaded = loaded.map_err(|error| {
                invalid(
                    "theme",
                    "not_a_theme",
                    format!(
                        "the theme document `{}`: {}",
                        reference.document_id, error.detail
                    ),
                )
            })?;
            if loaded.content_type != "application/json" {
                return Err(invalid(
                    "theme",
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
                        "theme",
                        "not_a_theme",
                        format!(
                            "the document `{}` is not a theme profile: {reason}",
                            reference.document_id
                        ),
                    )
                })?;
            theme.validate().map_err(theme_refusal)?;
            Ok(ThemeResolution::Profile(Box::new(theme)))
        }
    }
}

/// The theme's palette mapped onto the motion page's four overridable colour slots.
fn theme_brand(theme: &Theme) -> BrandIn {
    let colour = |value: &str| {
        let value = value.trim();
        if value.is_empty() {
            None
        } else {
            Some(value.to_owned())
        }
    };
    BrandIn {
        background: colour(&theme.palette.background),
        text: colour(&theme.palette.text),
        accent: colour(&theme.palette.accent),
        muted: colour(&theme.palette.muted),
    }
}

/// Merge an explicit `motion.brand` over a theme-derived brand slot by slot.
fn merge_brand(base: Option<BrandIn>, over: Option<BrandIn>) -> Option<BrandIn> {
    match (base, over) {
        (None, over) => over,
        (base, None) => base,
        (Some(base), Some(over)) => Some(BrandIn {
            background: over.background.or(base.background),
            text: over.text.or(base.text),
            accent: over.accent.or(base.accent),
            muted: over.muted.or(base.muted),
        }),
    }
}

fn theme_refusal(issue: ThemeIssue) -> ActionError {
    invalid(
        "theme",
        "invalid_theme",
        format!("theme field `{}`: {}", issue.field, issue.reason),
    )
}

/// The motion planner's typed refusal.
fn motion_error(error: MotionError) -> ActionError {
    match error {
        MotionError::DurationCount { .. } => {
            invalid("slide_durations_ms", "duration_count", error.to_string())
        }
        MotionError::DurationRange { .. } => {
            invalid("slide_durations_ms", "invalid_value", error.to_string())
        }
        MotionError::PageTooLarge { .. } => invalid("deck", "page_too_large", error.to_string()),
        MotionError::MissingImage { .. }
        | MotionError::UnexpectedImage { .. }
        | MotionError::UnsupportedImageType { .. } => {
            invalid("deck", "invalid_image", error.to_string())
        }
        // The composer always plans the deck it renders, index for index; these cannot come from
        // a caller's input.
        MotionError::SlideIndex { .. }
        | MotionError::PlanLength { .. }
        | MotionError::PlanMismatch { .. } => {
            tracing::error!(%error, "decks.animate: the plan and the deck disagree");
            ActionError::internal()
        }
    }
}

/// A bare output name, the shape `media.compile_video` itself accepts.
fn validate_output_name(name: &str) -> Result<(), ActionError> {
    if name.is_empty()
        || name.len() > 128
        || name == "."
        || name == ".."
        || !name.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
        })
    {
        return Err(invalid(
            "output_name",
            "invalid_value",
            "must match ^[A-Za-z0-9_.-]+$ and be at most 128 characters",
        ));
    }
    Ok(())
}

// ── images ───────────────────────────────────────────────────────────────────────────────

/// One image slide's bytes and their media type, from the magic bytes (never the file name).
struct LoadedImage {
    media_type: &'static str,
    bytes: Vec<u8>,
}

/// The model's own escape rule: absolute, a drive prefix, or a `..` segment on either separator.
fn escapes(path: &str) -> bool {
    if path.starts_with('/') || path.starts_with('\\') {
        return true;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return true;
    }
    path.split(['/', '\\']).any(|segment| segment == "..")
}

/// Resolve every image slide's path against `base` and read its bytes.
///
/// `conveyor_deck::validate` has already run and refused a missing, escaping or unsupported
/// image with the model's own slug; this read is the page writer's input, and repeats the lexical
/// checks so the refusal cannot depend on the model's internal order.
fn load_images(deck: &Deck, base: &Path) -> Result<Vec<Option<LoadedImage>>, ActionError> {
    deck.slides
        .iter()
        .enumerate()
        .map(|(index, slide)| {
            let Slide::Image { image, .. } = slide else {
                return Ok(None);
            };
            let number = index + 1;
            if image.trim().is_empty() {
                return Err(deck_refusal(
                    "image_missing",
                    format!("slide {number}: the image path is empty"),
                ));
            }
            if escapes(image) {
                return Err(deck_refusal(
                    "image_escapes_base",
                    format!("slide {number}: image path {image:?} escapes the base directory"),
                ));
            }
            let bytes = std::fs::read(base.join(image)).map_err(|error| {
                let (code, what) = if error.kind() == std::io::ErrorKind::NotFound {
                    ("image_missing", "does not exist")
                } else {
                    ("image_unreadable", "cannot be read")
                };
                deck_refusal(
                    code,
                    format!("slide {number}: image {image:?} {what}: {error}"),
                )
            })?;
            let media_type = image_media_type(&bytes).ok_or_else(|| {
                deck_refusal(
                    "image_unsupported",
                    format!("slide {number}: image {image:?} is neither a PNG nor a JPEG"),
                )
            })?;
            Ok(Some(LoadedImage { media_type, bytes }))
        })
        .collect()
}

/// The two media types the deck model allows, detected from the magic bytes.
fn image_media_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("image/png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("image/jpeg")
    } else {
        None
    }
}

// ── brand colours ────────────────────────────────────────────────────────────────────────

/// Override the page writer's four fixed palette slots in one generated document.
///
/// DS3's page carries a literal palette; a brand override is an exact, deterministic substitution
/// of those literals, applied identically to the animated and the still page. The accent's
/// translucent glow (`rgba(89,194,255,0.32)`) is re-rendered from the accent's own channels.
fn apply_brand(page: String, brand: &BrandIn) -> String {
    let mut page = page;
    if let Some(background) = &brand.background {
        page = page.replace("#070a0e", background);
        page = page.replace("#0b0f14", background);
    }
    if let Some(text) = &brand.text {
        page = page.replace("#f2f6fb", text);
    }
    if let Some(muted) = &brand.muted {
        page = page.replace("#a9b8c8", muted);
    }
    if let Some(accent) = &brand.accent {
        page = page.replace("#59c2ff", accent);
        if let Some((red, green, blue)) = rgb(accent) {
            page = page.replace(
                "rgba(89,194,255,0.32)",
                &format!("rgba({red},{green},{blue},0.32)"),
            );
        }
    }
    page
}

/// The page writer's default font stack, replaced when a theme names a font family.
const DEFAULT_FONT_STACK: &str = "font-family:system-ui,-apple-system,\"Segoe UI\",sans-serif";

/// Apply a theme's `font_family` to one generated motion page, exactly where the standalone
/// deck writer uses the same family. The value is CSS-quoted and escaped, so a theme profile
/// cannot break out of the page's `<style>` block.
fn apply_font(page: String, font_family: &str) -> String {
    if !page.contains(DEFAULT_FONT_STACK) {
        return page;
    }
    let family = css_font_family(font_family);
    page.replace(
        DEFAULT_FONT_STACK,
        &format!("font-family:{family},sans-serif"),
    )
}

/// A CSS double-quoted string for a font family name, escaping quotes, backslashes and the
/// characters that could close the `<style>` element or terminate the declaration.
fn css_font_family(font_family: &str) -> String {
    use std::fmt::Write as _;

    let mut escaped = String::with_capacity(font_family.len() + 2);
    escaped.push('"');
    for character in font_family.trim().chars() {
        match character {
            '\\' | '"' => {
                escaped.push('\\');
                escaped.push(character);
            }
            '<' | '>' | '{' | '}' | ';' | '\n' | '\r' => {
                let _ = write!(escaped, "\\{:x} ", character as u32);
            }
            other => escaped.push(other),
        }
    }
    escaped.push('"');
    escaped
}

/// The three channels of a validated `#rrggbb` colour.
fn rgb(value: &str) -> Option<(u8, u8, u8)> {
    if !is_hex_colour(value) {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&value[range], 16).ok();
    Some((channel(1..3)?, channel(3..5)?, channel(5..7)?))
}

// ── the prepared request ────────────────────────────────────────────────────────────────

/// The validated request: everything the chain needs, with every default applied and every page
/// already rendered, so a refusal leaves no job and no document.
struct Prepared {
    deck: Deck,
    plan: DeckPlan,
    images: Vec<Option<LoadedImage>>,
    options: PageOptions,
    brand: Option<BrandIn>,
    font_family: Option<String>,
    pages: Vec<String>,
    durations: Vec<u32>,
    fps: u32,
    width: u32,
    height: u32,
    assemble: bool,
    output_name: String,
    narration: Option<Uuid>,
    fallback: SlideFallback,
}

impl Prepared {
    fn parse(input: DecksAnimateIn, resolution: ThemeResolution) -> Result<Prepared, ActionError> {
        let base = resolve_base(&input.base)?;
        // The effective theme resolves like the standalone deck writer: an explicit action theme
        // overrides the deck's own; an omitted action theme keeps the deck's own theme.
        let mut deck = input.deck;
        let theme: Option<Theme> = match resolution {
            ThemeResolution::DeckDefault => deck.theme().cloned(),
            ThemeResolution::Plain => {
                deck.set_theme(None);
                None
            }
            ThemeResolution::Profile(theme) => {
                deck.set_theme(Some((*theme).clone()));
                Some(*theme)
            }
        };

        if !input.assemble {
            if input.narration.is_some() {
                return Err(invalid(
                    "narration",
                    "invalid_value",
                    "narration requires assemble: true — a muxed video is an assembled deliverable",
                ));
            }
            if input.output_name.is_some() {
                return Err(invalid(
                    "output_name",
                    "invalid_value",
                    "output_name requires assemble: true — there is no video to name",
                ));
            }
        }
        let output_name = match input.output_name {
            Some(name) => {
                validate_output_name(&name)?;
                name
            }
            None => DEFAULT_OUTPUT_NAME.to_owned(),
        };

        let slides = deck.slides.len();
        if slides == 0 {
            return Err(deck_refusal("empty_deck", "the deck has no slides"));
        }
        if slides > MAX_MOTION_SLIDES {
            return Err(deck_refusal(
                "too_many_slides",
                format!(
                    "the deck has {slides} slides; this action animates at most {MAX_MOTION_SLIDES}"
                ),
            ));
        }
        conveyor_deck::validate(&deck, &base).map_err(deck_error)?;

        let optics = Optics::parse(input.motion)?;
        // A resolved theme contributes its four palette slots and font family; an explicit
        // `motion.brand` still overrides the colour slots slot by slot.
        let brand = merge_brand(theme.as_ref().map(theme_brand), optics.brand.clone());
        if let Some(brand) = &brand {
            check_brand(brand)?;
        }
        let font_family = theme
            .as_ref()
            .map(|theme| theme.font_family.trim().to_owned())
            .filter(|font| !font.is_empty());
        let durations_input = input
            .slide_durations_ms
            .unwrap_or_else(|| vec![DEFAULT_SLIDE_MS]);
        // The action's own duration bounds (the planner's are the same numbers); refusing here
        // keeps the constant the contract names load-bearing.
        let one_default = durations_input.len() == 1;
        for (index, duration_ms) in durations_input.iter().enumerate() {
            if !(MIN_SLIDE_MS..=MAX_SLIDE_MS).contains(duration_ms) {
                let slide = if one_default { 1 } else { index + 1 };
                return Err(invalid(
                    "slide_durations_ms",
                    "invalid_value",
                    format!(
                        "slide {slide} duration {duration_ms} ms is outside {MIN_SLIDE_MS}..={MAX_SLIDE_MS} ms"
                    ),
                ));
            }
        }
        let plan =
            plan_deck(&deck, optics.style, optics.seed, &durations_input).map_err(motion_error)?;
        let durations: Vec<u32> = plan
            .slides
            .iter()
            .map(|slide| slide.duration_ms())
            .collect();

        // #1802 owns `media.mux_video`; a build without it refuses the narration before anything
        // is enqueued, so a caller never receives the silent video it did not ask for.
        if input.narration.is_some() && crate::registry::registry().get(MUX_VIDEO).is_none() {
            return Err(invalid(
                "narration",
                "mux_unavailable",
                format!(
                    "narration needs the {MUX_VIDEO} action, which this build does not register; \
                     omit narration or use a build that carries it"
                ),
            ));
        }

        let images = load_images(&deck, &base)?;
        let options = PageOptions {
            width: optics.width,
            height: optics.height,
        };
        let mut pages = Vec::with_capacity(slides);
        for (index, image) in images.iter().enumerate() {
            let page = slide_page(
                &deck,
                index,
                image.as_ref().map(page_image),
                &plan,
                &options,
            )
            .map_err(motion_error)?;
            let page = match &brand {
                Some(brand) => apply_brand(page, brand),
                None => page,
            };
            let page = match &font_family {
                Some(font) => apply_font(page, font),
                None => page,
            };
            check_page_size(index, &page)?;
            pages.push(page);
        }

        Ok(Prepared {
            deck,
            plan,
            images,
            options,
            brand,
            font_family,
            pages,
            durations,
            fps: optics.fps,
            width: optics.width,
            height: optics.height,
            assemble: input.assemble,
            output_name,
            narration: input.narration.map(|narration| narration.audio_document),
            fallback: input.fallback,
        })
    }

    /// The slide's settled still, rendered on demand for a `still` fallback.
    fn still(&self, index: usize) -> Result<String, ActionError> {
        let page = still_page(
            &self.deck,
            index,
            self.images[index].as_ref().map(page_image),
            &self.plan,
            &self.options,
        )
        .map_err(motion_error)?;
        let page = match &self.brand {
            Some(brand) => apply_brand(page, brand),
            None => page,
        };
        let page = match &self.font_family {
            Some(font) => apply_font(page, font),
            None => page,
        };
        check_page_size(index, &page)?;
        Ok(page)
    }
}

/// Borrow one loaded image as the page writer's input.
fn page_image(image: &LoadedImage) -> PageImage<'_> {
    PageImage {
        media_type: image.media_type,
        bytes: &image.bytes,
    }
}

/// The page cap, checked after any brand substitution.
fn check_page_size(index: usize, page: &str) -> Result<(), ActionError> {
    let chars = page.chars().count();
    if chars > MAX_MOTION_HTML_CHARS {
        return Err(deck_refusal(
            "page_too_large",
            format!(
                "slide {} renders to {chars} characters; the cap is {MAX_MOTION_HTML_CHARS}",
                index + 1
            ),
        ));
    }
    Ok(())
}

// ── the handler ─────────────────────────────────────────────────────────────────────────

fn decks_animate_handler(pool: &PgPool, ctx: HandlerCtx, input: Value) -> DetachedFuture<'_> {
    Box::pin(async move {
        let input: DecksAnimateIn =
            serde_json::from_value(input).map_err(ActionError::from_serde)?;
        let outcome = compose(pool, &ctx, input).await?;
        let value = serde_json::to_value(outcome).map_err(ActionError::serialize)?;
        Ok(HandlerOutput::ok(value))
    })
}

/// Run the chain: clips in slide order, then optionally the assembled (and muxed) video.
async fn compose(
    pool: &PgPool,
    ctx: &HandlerCtx,
    input: DecksAnimateIn,
) -> Result<DecksAnimateOut, ActionError> {
    let resolution = resolve_theme(pool, ctx.tenant, input.theme.as_ref()).await?;
    let prepared = Prepared::parse(input, resolution)?;
    // One deadline for the whole chain, strictly inside the action's declared budget.
    let deadline = Instant::now() + Duration::from_millis(u64::from(TIMEOUT_MS) - SAFETY_MARGIN_MS);

    // Enqueue every slide before the first poll: the clips render concurrently.
    let mut jobs = Vec::with_capacity(prepared.pages.len());
    for (index, page) in prepared.pages.iter().enumerate() {
        let number = index + 1;
        let job = enqueue_slide(pool, ctx, number, page, false, &prepared)
            .await
            .map_err(|error| with_slide(number, error))?;
        jobs.push(job);
    }

    // Poll every job against the one chain deadline, holding nothing between reads.
    let mut clip_document_ids = Vec::with_capacity(jobs.len());
    let mut degraded_slides = Vec::new();
    for (index, job) in jobs.iter().enumerate() {
        let number = index + 1;
        let (job, degraded) = match poll_job(pool, ctx.tenant, *job, deadline).await? {
            Terminal::Succeeded => (*job, false),
            Terminal::Failed { status, detail } => match prepared.fallback {
                SlideFallback::Fail => {
                    return Err(slide_failed(number, *job, &status, &detail));
                }
                SlideFallback::Still => {
                    tracing::warn!(
                        slide = number,
                        job = %job,
                        status,
                        detail,
                        "decks.animate: the animated clip failed; enqueuing the still"
                    );
                    let page = prepared.still(index)?;
                    let still = enqueue_slide(pool, ctx, number, &page, true, &prepared)
                        .await
                        .map_err(|error| with_slide(number, error))?;
                    match poll_job(pool, ctx.tenant, still, deadline).await? {
                        Terminal::Succeeded => (still, true),
                        Terminal::Failed { status, detail } => {
                            return Err(slide_failed(number, still, &status, &detail));
                        }
                    }
                }
            },
        };
        if degraded {
            degraded_slides.push(number);
        }
        let title = if degraded {
            format!("deck slide {number} (still)")
        } else {
            format!("deck slide {number}")
        };
        let step = format!("slide-{number:04}");
        let clip = store_artefact(pool, ctx, job, &title, &step).await?;
        clip_document_ids.push(clip);
    }

    let video_document_id = if prepared.assemble {
        let compiled = assemble(pool, ctx, &prepared, &clip_document_ids, deadline).await?;
        Some(match prepared.narration {
            None => compiled,
            Some(audio) => mux(pool, ctx, &prepared, compiled, audio, deadline).await?,
        })
    } else {
        None
    };

    Ok(DecksAnimateOut {
        clip_document_ids,
        video_document_id,
        plan_hash: plan_hash(&prepared.plan),
        degraded_slides,
    })
}

// ── enqueue ─────────────────────────────────────────────────────────────────────────────

/// Invoke the registered `media.produce_video` animation mode for one slide.
///
/// `still` names the fallback job: its part id carries the `-still` suffix so the two jobs for one
/// slide are distinguishable in the runner's own record.
async fn enqueue_slide(
    pool: &PgPool,
    ctx: &HandlerCtx,
    number: usize,
    html: &str,
    still: bool,
    prepared: &Prepared,
) -> Result<Uuid, ActionError> {
    let part_id = if still {
        format!("slide-{number:04}-still")
    } else {
        format!("slide-{number:04}")
    };
    let output = invoke_step(
        pool,
        ctx,
        "clip",
        PRODUCE_VIDEO,
        json!({
            "part_id": part_id,
            "html": html,
            "duration_ms": prepared.durations[number - 1],
            "fps": prepared.fps,
            "width": prepared.width,
            "height": prepared.height,
        }),
    )
    .await?;
    output_job_id("clip", &output)
}

/// Invoke the registered `media.compile_video` action with the clips as its shots, in slide order.
async fn assemble(
    pool: &PgPool,
    ctx: &HandlerCtx,
    prepared: &Prepared,
    clips: &[Uuid],
    deadline: Instant,
) -> Result<Uuid, ActionError> {
    let mut documents = BTreeMap::new();
    let mut shots = Vec::with_capacity(clips.len());
    for (index, document) in clips.iter().enumerate() {
        let number = index + 1;
        let name = format!("clip-{number:04}.mp4");
        documents.insert(name.clone(), *document);
        shots.push(json!({
            "id": format!("clip-{number:04}"),
            "seconds": f64::from(prepared.durations[index]) / 1000.0,
            // The runner downloads the declared document to `inputs/<name>`; the executor
            // resolves the shot's source inside its own work directory.
            "video_url": format!("inputs/{name}"),
        }));
    }
    let output = invoke_step(
        pool,
        ctx,
        "assemble",
        COMPILE_VIDEO,
        json!({
            "documents": documents,
            "shots": shots,
            "cadence": prepared.fps,
            "width": prepared.width,
            "height": prepared.height,
            "name": prepared.output_name,
        }),
    )
    .await?;
    let job = output_job_id("assemble", &output)?;
    match poll_job(pool, ctx.tenant, job, deadline).await? {
        Terminal::Succeeded => {}
        Terminal::Failed { status, detail } => {
            return Err(ActionError::new(
                502,
                "deck-animate-assemble-failed",
                format!("assemble: job {job} ended {status} without a result: {detail}"),
            ));
        }
    }
    store_artefact(pool, ctx, job, "deck video", "assemble").await
}

/// Invoke the registered `media.mux_video` action with the assembled video and the stored audio.
///
/// Unreachable in a build without `media.mux_video`: [`Prepared::parse`] refuses the narration up
/// front. Reaching this without the action is therefore an internal inconsistency, never a
/// silent video.
async fn mux(
    pool: &PgPool,
    ctx: &HandlerCtx,
    prepared: &Prepared,
    video: Uuid,
    audio: Uuid,
    deadline: Instant,
) -> Result<Uuid, ActionError> {
    let output = invoke_step(
        pool,
        ctx,
        "mux",
        MUX_VIDEO,
        json!({
            "video_document": video,
            "audio_document": audio,
            "output_name": narrated_name(&prepared.output_name),
        }),
    )
    .await?;
    let job = output_job_id("mux", &output)?;
    match poll_job(pool, ctx.tenant, job, deadline).await? {
        Terminal::Succeeded => {}
        Terminal::Failed { status, detail } => {
            return Err(ActionError::new(
                502,
                "deck-animate-mux-failed",
                format!("mux: job {job} ended {status} without a result: {detail}"),
            ));
        }
    }
    store_artefact(pool, ctx, job, "deck narrated video", "mux").await
}

/// `deck.mp4` → `deck-narrated.mp4`; a name over the file-name cap falls back to the fixed one.
fn narrated_name(name: &str) -> String {
    let stem = name.strip_suffix(".mp4").unwrap_or(name);
    let narrated = format!("{stem}-narrated.mp4");
    if narrated.len() <= 128 {
        narrated
    } else {
        "deck-narrated.mp4".to_owned()
    }
}

/// Invoke one registered action through the engine and return its output document.
///
/// This is the same dispatch a workflow node performs (`Authority::Internal`, one level deeper):
/// the composed action validates its own input, takes its own short transaction and enqueues its
/// own job. The detached `HandlerCtx` carries no chain depth in this build, so the nested request
/// declares depth 1; the composed legs are media actions, which cannot re-enter this composer. A
/// refusal keeps the nested action's typed status and code, with the step named in the detail so a
/// caller can tell which leg refused.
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
        depth: 1,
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
                "decks.animate: a composed action refused"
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
            "decks.animate: the composed action returned no output"
        );
        ActionError::internal()
    })
}

/// The job id a composed media action's output names.
fn output_job_id(step: &'static str, output: &Value) -> Result<Uuid, ActionError> {
    output
        .get("job_id")
        .and_then(Value::as_str)
        .and_then(|id| Uuid::parse_str(id).ok())
        .ok_or_else(|| {
            tracing::error!(step, %output, "decks.animate: the composed action named no job");
            ActionError::internal()
        })
}

/// Prefix a composed leg's refusal with the slide it belongs to.
fn with_slide(number: usize, error: ActionError) -> ActionError {
    ActionError::new(
        error.status,
        error.code,
        format!("slide {number}: {}", error.detail),
    )
}

/// The typed refusal for one failed clip: a `502` naming the slide and the job.
fn slide_failed(number: usize, job: Uuid, status: &str, detail: &str) -> ActionError {
    tracing::warn!(
        slide = number,
        job = %job,
        status,
        detail,
        "decks.animate: the slide's clip failed"
    );
    ActionError::new(
        502,
        "deck-animate-slide-failed",
        format!("slide {number}: job {job} ended {status} without a result: {detail}"),
    )
}

// ── poll ────────────────────────────────────────────────────────────────────────────────

/// How one job ended.
enum Terminal {
    /// It succeeded; the attempt's artefacts are readable.
    Succeeded,
    /// It finished without a result.
    Failed { status: String, detail: String },
}

/// Wait for one job, reading the store between sleeps and holding nothing across them.
///
/// A terminal status returns; a running job sleeps and re-reads; the one chain deadline is the
/// only bound, and reaching it is the typed 504 naming the job.
async fn poll_job(
    pool: &PgPool,
    tenant: TenantId,
    job_id: Uuid,
    deadline: Instant,
) -> Result<Terminal, ActionError> {
    loop {
        let job = store::jobs::get(pool, tenant, job_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %job_id, "decks.animate: read the job");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                tracing::error!(%job_id, "decks.animate: the enqueued job vanished");
                ActionError::internal()
            })?;
        let status = job.status;
        let last_error = job.last_error;
        match status.as_str() {
            "succeeded" => return Ok(Terminal::Succeeded),
            "failed" | "dead" | "cancelled" => {
                return Ok(Terminal::Failed {
                    status,
                    detail: last_error.unwrap_or_else(|| "no error was recorded".to_owned()),
                });
            }
            _ => {}
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(step_timeout(job_id));
        }
        tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MS).min(left)).await;
        if Instant::now() >= deadline {
            return Err(step_timeout(job_id));
        }
    }
}

/// The typed timeout for one job: a `504` naming the chain and the job it was waiting on.
fn step_timeout(job_id: Uuid) -> ActionError {
    tracing::warn!(%job_id, "decks.animate: the chain's deadline elapsed");
    ActionError::new(
        504,
        "deck-animate-step-timeout",
        format!("job {job_id} did not finish inside the chain's {TIMEOUT_MS} ms budget"),
    )
}

// ── the stored artefact ─────────────────────────────────────────────────────────────────

/// Derive a succeeded job's `video/mp4` artefact and store it as an active tenant document.
///
/// The bytes already live in conveyor's own object store — the runner wrote them and the
/// dispatcher bound them to the attempt — so the document row names that object and its hash
/// rather than copying the bytes a second time.
async fn store_artefact(
    pool: &PgPool,
    ctx: &HandlerCtx,
    job_id: Uuid,
    title: &str,
    step: &str,
) -> Result<Uuid, ActionError> {
    let run = store::runner::latest(pool, ctx.tenant, job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "decks.animate: read the job's attempt");
            ActionError::internal()
        })?
        .ok_or_else(ActionError::internal)?;
    let artefacts = store::runner::artefacts(pool, ctx.tenant, run.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "decks.animate: read the attempt's artefacts");
            ActionError::internal()
        })?;
    let artefact = artefacts
        .iter()
        .find(|artefact| artefact.content_type == "video/mp4")
        .or_else(|| artefacts.first())
        .ok_or_else(|| {
            // A succeeded job with no stored artefact is a broken step, never an empty video.
            tracing::error!(%job_id, step, "decks.animate: the job succeeded but stored no artefact");
            ActionError::new(
                502,
                "deck-animate-artefact-missing",
                format!("{step}: job {job_id} succeeded but stored no artefact"),
            )
        })?;

    let document_id = Uuid::now_v7();
    let created_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    let mut tx = store::begin_scoped(pool, ctx.tenant)
        .await
        .map_err(|error| {
            tracing::error!(%error, %job_id, step, "decks.animate: scope the document write");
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
                "action": DECKS_ANIMATE,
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
        tracing::error!(%error, %job_id, step, "decks.animate: write the stored document");
        ActionError::internal()
    })?;
    tx.commit().await.map_err(|error| {
        tracing::error!(%error, %document_id, "decks.animate: commit the stored document");
        ActionError::internal()
    })?;

    Ok(document_id)
}

// ── registration ────────────────────────────────────────────────────────────────────────

fn decks_animate_input() -> schemars::Schema {
    schemars::schema_for!(DecksAnimateIn)
}
fn decks_animate_output() -> schemars::Schema {
    schemars::schema_for!(DecksAnimateOut)
}

fn decks_animate_spec() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(DECKS_ANIMATE),
        version: 1,
        kind: ActionKind::Internal,
        input: SchemaRef::Compiled(decks_animate_input),
        output: SchemaRef::Compiled(decks_animate_output),
        // It enqueues media capability jobs and reads them back.
        scopes: Cow::Borrowed(&[Scope::CapabilitiesWrite, Scope::JobsRead]),
        // A replay renders and stores a second set of clips; the contract claims no coalescing.
        idempotent: false,
        timeout_ms: TIMEOUT_MS,
        // It starts media executor jobs that encode video, exactly as `produce.walkthrough` does.
        effect: Effect::Spend,
        confirm: Confirm::None,
        tenancy: Tenancy::Tenant,
        agent: AgentHints::default(),
        task_capable: false,
        captures_usage: false,
        artefact: None,
        approval_target: None,
        // Detached: no invocation transaction is held while the chain waits (#1735 P3).
        handler: HandlerRef::Detached(decks_animate_handler),
    }
}
inventory::submit! { ActionRegistration::new(decks_animate_spec) }

#[cfg(test)]
mod tests {
    use super::*;
    use conveyor_deck::{AnimationMetadata, Slide};
    use serde_json::json;

    fn deck() -> Deck {
        Deck {
            title: "Quarterly".to_owned(),
            slides: vec![
                Slide::Title {
                    title: "Opening".to_owned(),
                    subtitle: Some("Synthetic".to_owned()),
                },
                Slide::Bullets {
                    title: Some("Findings".to_owned()),
                    bullets: vec!["one".to_owned(), "two".to_owned()],
                },
            ],
            animation: AnimationMetadata::default(),
        }
    }

    fn input(motion: Value) -> DecksAnimateIn {
        serde_json::from_value(json!({
            "deck": serde_json::to_value(deck()).expect("the deck serialises"),
            "motion": motion,
        }))
        .expect("a valid input")
    }

    #[test]
    fn the_defaults_are_the_contract() {
        let prepared = Prepared::parse(input(json!({})), ThemeResolution::DeckDefault)
            .expect("the defaults parse");
        assert_eq!(prepared.fps, DEFAULT_FPS);
        assert_eq!(prepared.width, DEFAULT_WIDTH);
        assert_eq!(prepared.height, DEFAULT_HEIGHT);
        assert_eq!(prepared.durations, vec![DEFAULT_SLIDE_MS; 2]);
        assert_eq!(prepared.output_name, DEFAULT_OUTPUT_NAME);
        assert!(prepared.assemble);
        assert_eq!(prepared.pages.len(), 2);
        // Seed 0 is the documented no-motion default.
        assert_eq!(prepared.plan.seed, 0);
        assert_eq!(prepared.plan.style, Style::Editorial);
    }

    #[test]
    fn a_project_id_seeds_the_plan_and_a_bare_seed_passes_through() {
        let prepared = Prepared::parse(
            input(json!({"project_id": "project-7"})),
            ThemeResolution::DeckDefault,
        )
        .unwrap();
        assert_eq!(prepared.plan.seed, stable_seed("project-7"));

        let prepared =
            Prepared::parse(input(json!({"seed": 41})), ThemeResolution::DeckDefault).unwrap();
        assert_eq!(prepared.plan.seed, 41);
    }

    #[test]
    fn a_theme_input_accepts_the_design_theme_alias() {
        let parsed: DecksAnimateIn = serde_json::from_value(json!({
            "deck": serde_json::to_value(deck()).expect("the deck serialises"),
            "design_theme": "conveyor",
        }))
        .expect("the design_theme alias is accepted");
        assert!(matches!(
            parsed.theme,
            Some(crate::deck::ThemeInput::Named(_))
        ));
    }

    #[test]
    fn brand_colours_replace_the_page_palette() {
        let prepared = Prepared::parse(
            input(json!({
                "brand": {
                    "background": "#112233",
                    "text": "#eeeeee",
                    "accent": "#ff8800",
                    "muted": "#999999"
                }
            })),
            ThemeResolution::DeckDefault,
        )
        .unwrap();
        let page = &prepared.pages[0];
        assert!(page.contains("#112233"), "{page}");
        assert!(page.contains("#eeeeee"), "{page}");
        assert!(page.contains("#ff8800"), "{page}");
        assert!(page.contains("rgba(255,136,0,0.32)"), "{page}");
        assert!(page.contains("#999999"), "{page}");
        assert!(!page.contains("#0b0f14"), "the default background survived");
    }

    #[test]
    fn a_still_page_is_script_free_and_keeps_its_brand() {
        let prepared = Prepared::parse(
            input(json!({
                "brand": {"background": "#112233"}
            })),
            ThemeResolution::DeckDefault,
        )
        .unwrap();
        let still = prepared.still(0).expect("a still renders");
        assert!(!still.contains("window.render"), "{still}");
        assert!(still.contains("#112233"), "{still}");
    }
}
