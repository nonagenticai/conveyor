#![forbid(unsafe_code)]
//! The deck's motion vocabulary and its pure HTML page (DECKMOTION).
//!
//! This crate is the deterministic port of the w2v motion planner onto a [`Deck`]:
//!
//! - [`plan`] resolves a director style and a per-project seed into one
//!   [`MotionSignature`] (easing family, stagger rhythm, entrance/exit pair, parallax and
//!   glow depth), splits each slide's real duration into an entrance/hold/exit timeline, and
//!   produces the [`DeckPlan`] that the rest of the pipeline hashes and renders.
//! - [`html`] turns one slide of that plan into one self-contained HTML document whose
//!   animation is a pure function of `t_ms` — no clock, no randomness, no timers, no CSS
//!   animations, no network.
//!
//! # The purity contract
//!
//! Nothing in this crate reads the clock, the environment, the filesystem or a random source.
//! The only variation is the caller's seed, and the only rendering input is the frozen plan.
//! The same deck, style, seed and durations therefore produce the same plan, the same
//! [`plan_hash`] and byte-identical HTML.
//!
//! [`Deck`]: conveyor_deck::Deck

pub mod html;
pub mod plan;

pub use html::{
    DEFAULT_HEIGHT, DEFAULT_WIDTH, MAX_PAGE_CHARS, PageImage, PageOptions, PageTheme, slide_page,
    still_page,
};
pub use plan::{
    AnimatedSlide, AnimatedTitleCard, DeckPlan, Easing, Entrance, Exit, MAX_DURATION_MS,
    MIN_DURATION_MS, MotionSignature, PlannedEntrance, PlannedTransition, SlideAnimation,
    SlidePlan, Style, Timeline, motion_signature, plan_card_timing, plan_deck, plan_hash,
    round_ties_even, stable_seed,
};

/// Why the motion planner or the page writer refused.
///
/// Every variant is a typed refusal rather than an empty or silently clipped result; the
/// action layer maps the variant to its own refusal code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MotionError {
    /// The supplied durations are neither one per slide nor exactly one default.
    #[error(
        "the deck has {slides} slides but {durations} durations were supplied; give one per slide or one default"
    )]
    DurationCount {
        /// How many slides the deck carries.
        slides: usize,
        /// How many durations the caller supplied.
        durations: usize,
    },
    /// A duration outside the supported 100..=120 000 ms range.
    #[error("slide {slide} duration {duration_ms} ms is outside 100..=120000 ms")]
    DurationRange {
        /// The 1-based slide number the offending duration applies to.
        slide: usize,
        /// The refused duration.
        duration_ms: u32,
    },
    /// The requested slide index does not exist in the deck.
    #[error("slide index {index} is out of range: the deck has {slides} slides")]
    SlideIndex {
        /// The requested 0-based index.
        index: usize,
        /// How many slides the deck carries.
        slides: usize,
    },
    /// The plan and the deck disagree on how many slides there are.
    #[error(
        "the plan carries {plans} slides but the deck has {slides}; plan the deck it belongs to"
    )]
    PlanLength {
        /// How many slides the plan carries.
        plans: usize,
        /// How many slides the deck carries.
        slides: usize,
    },
    /// The plan's template at an index does not match that slide's layout.
    #[error("the slide plan at index {index} does not match the deck layout")]
    PlanMismatch {
        /// The 0-based index whose template differs.
        index: usize,
    },
    /// An image slide was rendered without its bytes.
    #[error("slide {index} is an image layout but no image bytes were supplied")]
    MissingImage {
        /// The 0-based slide index.
        index: usize,
    },
    /// Image bytes were supplied for a slide that is not an image layout.
    #[error("slide {index} is not an image layout but image bytes were supplied")]
    UnexpectedImage {
        /// The 0-based slide index.
        index: usize,
    },
    /// The image media type is not one the deck model allows.
    #[error("image media type `{media_type}` is not supported; use image/png or image/jpeg")]
    UnsupportedImageType {
        /// The refused media type.
        media_type: String,
    },
    /// The rendered page is larger than the writer's hard limit.
    #[error("the page is {chars} characters; the limit is {max}")]
    PageTooLarge {
        /// The page's character count.
        chars: usize,
        /// The enforced limit.
        max: usize,
    },
    /// A theme profile field the motion page cannot render.
    #[error("theme field `{field}`: {reason}")]
    InvalidTheme {
        /// The offending field path inside the resolved theme.
        field: String,
        /// What is wrong with it.
        reason: String,
    },
    /// An animation key that does not name a slide of this deck.
    #[error("animation key `{key}` is not a canonical slide key for this {slides}-slide deck")]
    AnimationKey {
        /// The offending key.
        key: String,
        /// How many slides the deck carries.
        slides: usize,
    },
    /// A slide animation entry the motion page cannot honor.
    #[error("slide {slide}: {detail}")]
    AnimationUnsupported {
        /// The 1-based slide number.
        slide: usize,
        /// What is unsupported.
        detail: String,
    },
    /// A slide transition the motion page cannot honor.
    #[error("slide {slide}: transition `{kind}` is not supported by the motion page: {detail}")]
    TransitionUnsupported {
        /// The 1-based slide number.
        slide: usize,
        /// The transition kind's wire name.
        kind: String,
        /// Why it cannot be rendered.
        detail: String,
    },
}
