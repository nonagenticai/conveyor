//! The motion vocabulary, the seeded signature and the per-slide timeline plan.
//!
//! This is a deterministic port of the w2v motion planner: a [`Style`] names the easing
//! family and the bands the seed may vary within, [`stable_seed`] derives the seed from a
//! project id, and [`plan_deck`] turns a [`Deck`] plus its real narration durations into the
//! [`DeckPlan`] that the HTML writer renders.
//!
//! There is no clock, no randomness and no environment read here. The seed is the only
//! source of variation, so the same deck, style, seed and durations always plan identically
//! and hash identically.

use std::fmt::Write as _;

use conveyor_deck::{Deck, Slide};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::MotionError;

/// The shortest slide duration the planner accepts, in milliseconds.
pub const MIN_DURATION_MS: u32 = 100;

/// The longest slide duration the planner accepts, in milliseconds.
pub const MAX_DURATION_MS: u32 = 120_000;

/// Entrance's fractional share of a clip, exactly as the w2v planner splits it.
const ENTRANCE_FRACTION: f64 = 0.22;

/// Exit's fractional share of a clip, exactly as the w2v planner splits it.
const EXIT_FRACTION: f64 = 0.14;

/// A director style. The style fixes the easing family and the band every seeded choice
/// must stay inside, so a calm deck always reads calm while two calm decks still differ.
///
/// `JsonSchema` is derived because the action layer's input embeds this vocabulary directly
/// (#1976 DS4): the style list in the OpenAPI operation and the MCP tool is this enum, never a
/// second copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Slow quintic ease, long stagger, gentle depth.
    Calm,
    /// Cubic ease, the reference default.
    Editorial,
    /// Back ease with overshoot, short stagger, decisive depth.
    Punchy,
    /// Exponential ease, the shortest stagger, the deepest parallax.
    Energetic,
}

impl Style {
    /// Every style, in the reference's order.
    pub const ALL: [Style; 4] = [
        Style::Calm,
        Style::Editorial,
        Style::Punchy,
        Style::Energetic,
    ];

    /// The style's vocabulary name, which is also its serde name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Calm => "calm",
            Self::Editorial => "editorial",
            Self::Punchy => "punchy",
            Self::Energetic => "energetic",
        }
    }
}

/// One easing family, implemented exactly by the page's `easeOut*` functions.
///
/// The serde name is snake_case (`ease_out_quint`) per the model contract; the page's
/// `window.MOTION.easing` carries the w2v vocabulary spelling (`easeOutQuint`) that the
/// render script's lookup table is keyed by. [`Easing::as_str`] returns the latter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Easing {
    /// `1 - (1 - t)^5`.
    EaseOutQuint,
    /// `1 - (1 - t)^3`.
    EaseOutCubic,
    /// Overshoot with `c1 = 1.70158`.
    EaseOutBack,
    /// `1 - 2^(-10t)`, exactly 1 at `t = 1`.
    EaseOutExpo,
}

impl Easing {
    /// The w2v vocabulary name (`easeOutQuint`), used by the page's easing lookup.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EaseOutQuint => "easeOutQuint",
            Self::EaseOutCubic => "easeOutCubic",
            Self::EaseOutBack => "easeOutBack",
            Self::EaseOutExpo => "easeOutExpo",
        }
    }
}

/// How a layer enters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Entrance {
    /// A vertical rise with a fade.
    Rise,
    /// A fade only.
    Fade,
    /// A left-to-right wipe.
    Wipe,
    /// A wipe declared as the mask alias.
    Mask,
}

impl Entrance {
    /// The vocabulary name, which is also its serde name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rise => "rise",
            Self::Fade => "fade",
            Self::Wipe => "wipe",
            Self::Mask => "mask",
        }
    }
}

/// How a layer leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Exit {
    /// A downward fall with a fade.
    Fall,
    /// A fade only.
    Fade,
    /// A wipe away to the left.
    Wipe,
}

impl Exit {
    /// The vocabulary name, which is also its serde name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fall => "fall",
            Self::Fade => "fade",
            Self::Wipe => "wipe",
        }
    }
}

/// One style's fixed easing and the bands the seed picks within.
///
/// Depths are integer permille: `0.20` is `200`. Integers keep the signature exact and make
/// the seeded band arithmetic independent of floating-point rounding.
struct StyleProfile {
    easing: Easing,
    stagger_base_ms: u32,
    stagger_span_ms: u32,
    entrances: [Entrance; 2],
    exits: [Exit; 2],
    parallax_base_permille: u32,
    parallax_span_permille: u32,
    glow_base_permille: u32,
    glow_span_permille: u32,
}

const CALM: StyleProfile = StyleProfile {
    easing: Easing::EaseOutQuint,
    stagger_base_ms: 140,
    stagger_span_ms: 40,
    entrances: [Entrance::Fade, Entrance::Rise],
    exits: [Exit::Fade, Exit::Fall],
    parallax_base_permille: 200,
    parallax_span_permille: 150,
    glow_base_permille: 100,
    glow_span_permille: 100,
};

const EDITORIAL: StyleProfile = StyleProfile {
    easing: Easing::EaseOutCubic,
    stagger_base_ms: 100,
    stagger_span_ms: 40,
    entrances: [Entrance::Rise, Entrance::Mask],
    exits: [Exit::Fade, Exit::Wipe],
    parallax_base_permille: 350,
    parallax_span_permille: 200,
    glow_base_permille: 200,
    glow_span_permille: 150,
};

const PUNCHY: StyleProfile = StyleProfile {
    easing: Easing::EaseOutBack,
    stagger_base_ms: 70,
    stagger_span_ms: 30,
    entrances: [Entrance::Wipe, Entrance::Mask],
    exits: [Exit::Wipe, Exit::Fall],
    parallax_base_permille: 550,
    parallax_span_permille: 250,
    glow_base_permille: 350,
    glow_span_permille: 200,
};

const ENERGETIC: StyleProfile = StyleProfile {
    easing: Easing::EaseOutExpo,
    stagger_base_ms: 50,
    stagger_span_ms: 30,
    entrances: [Entrance::Mask, Entrance::Wipe],
    exits: [Exit::Wipe, Exit::Fall],
    parallax_base_permille: 700,
    parallax_span_permille: 250,
    glow_base_permille: 500,
    glow_span_permille: 250,
};

fn profile(style: Style) -> &'static StyleProfile {
    match style {
        Style::Calm => &CALM,
        Style::Editorial => &EDITORIAL,
        Style::Punchy => &PUNCHY,
        Style::Energetic => &ENERGETIC,
    }
}

/// One video's motion signature. Every slide in the deck shares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MotionSignature {
    /// The easing family, fixed by the style.
    pub easing: Easing,
    /// The base stagger rhythm, in milliseconds, within the style's band.
    pub stagger_ms: u32,
    /// The seeded entrance effect.
    pub entrance: Entrance,
    /// The seeded exit effect.
    pub exit: Exit,
    /// The seeded parallax depth, in permille of the reference depth.
    pub parallax_permille: u32,
    /// The seeded glow depth, in permille.
    pub glow_permille: u32,
}

/// Deterministic per-project seed: the first 8 bytes of `sha256(project_id)`, big-endian.
///
/// The same project id yields the same seed across resumes and retries; distinct ids yield
/// distinct seeds with overwhelming probability. There is no randomness and no clock.
pub fn stable_seed(project_id: &str) -> u64 {
    let digest = Sha256::digest(project_id.as_bytes());
    let mut head = [0u8; 8];
    head.copy_from_slice(&digest[..8]);
    u64::from_be_bytes(head)
}

/// The sha256 stream keyed by `"{style}|{seed}"`; its bytes choose within each band.
fn seeded_stream(style: Style, seed: u64) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(style.as_str().as_bytes());
    hasher.update(b"|");
    hasher.update(seed.to_string().as_bytes());
    let digest = hasher.finalize();
    let mut stream = [0u8; 32];
    stream.copy_from_slice(digest.as_slice());
    stream
}

/// Map one stream byte onto `[base, base + span]`.
///
/// This is the integer form of the reference's `round(base + byte/255 * span, 3)` with the
/// result expressed in permille. The bands in use never land exactly on a half, so this is
/// the same value the reference computes.
fn within_band(base: u32, span: u32, byte: u8) -> u32 {
    base + (u32::from(byte) * span + 127) / 255
}

/// Resolve a style and seed into the deck-wide motion signature.
///
/// The style fixes the easing family, so two styles always differ; the seed picks the
/// stagger, the entrance and exit effects, and the parallax and glow depths within the
/// style's bands, so two videos of the same style still differ. Fully deterministic.
pub fn motion_signature(style: Style, seed: u64) -> MotionSignature {
    let profile = profile(style);
    let stream = seeded_stream(style, seed);
    MotionSignature {
        easing: profile.easing,
        stagger_ms: profile.stagger_base_ms + u32::from(stream[0]) % (profile.stagger_span_ms + 1),
        entrance: profile.entrances[usize::from(stream[1]) % 2],
        exit: profile.exits[usize::from(stream[2]) % 2],
        parallax_permille: within_band(
            profile.parallax_base_permille,
            profile.parallax_span_permille,
            stream[3],
        ),
        glow_permille: within_band(
            profile.glow_base_permille,
            profile.glow_span_permille,
            stream[4],
        ),
    }
}

/// One slide's computed timeline, in absolute milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timeline {
    /// The entrance budget. Together with the other two budgets it equals the duration.
    pub entrance_ms: u32,
    /// The hold budget.
    pub hold_ms: u32,
    /// The exit budget.
    pub exit_ms: u32,
    /// The per-element stagger, capped so every mark fits inside the entrance budget.
    pub stagger_ms: u32,
    /// Each element's absolute entrance start, `0, stagger, 2 * stagger, ...`.
    pub marks: Vec<u32>,
}

/// Round a non-negative value to the nearest integer, ties to even.
///
/// The tie rule is part of the timeline contract: `0.5 -> 0`, `1.5 -> 2`, `2.5 -> 2`.
/// The value is assumed non-negative; a negative input would be a caller bug, so the
/// conversion saturates at zero rather than wrapping.
pub fn round_ties_even(value: f64) -> u32 {
    value.round_ties_even().max(0.0) as u32
}

/// Split a slide's real duration into entrance/hold/exit plus the per-element stagger.
///
/// `entrance = round_ties_even(d * 0.22)`, `exit = round_ties_even(d * 0.14)`, and
/// `hold = d - entrance - exit`, so the three integer budgets sum EXACTLY to the duration
/// and the clip never freezes at the end. The stagger is capped to `entrance / n_elements`
/// (integer division) so every element's mark fits inside the entrance budget.
pub fn plan_card_timing(
    duration_ms: u32,
    n_elements: usize,
    signature: &MotionSignature,
) -> Timeline {
    let entrance_ms = round_ties_even(f64::from(duration_ms) * ENTRANCE_FRACTION);
    let exit_ms = round_ties_even(f64::from(duration_ms) * EXIT_FRACTION);
    let hold_ms = duration_ms - entrance_ms - exit_ms;
    let (stagger_ms, marks) = if n_elements == 0 {
        (0, Vec::new())
    } else {
        let stagger_ms = signature.stagger_ms.min(entrance_ms / n_elements as u32);
        let marks = (0..n_elements)
            .map(|index| index as u32 * stagger_ms)
            .collect();
        (stagger_ms, marks)
    };
    Timeline {
        entrance_ms,
        hold_ms,
        exit_ms,
        stagger_ms,
        marks,
    }
}

/// One slide's planned template and timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "template", rename_all = "snake_case")]
pub enum SlidePlan {
    /// A bullets slide on the `animated_slide` template.
    AnimatedSlide(AnimatedSlide),
    /// A title, image or notes slide on the `animated_title_card` template.
    AnimatedTitleCard(AnimatedTitleCard),
}

impl SlidePlan {
    /// The slide's duration, in milliseconds.
    pub fn duration_ms(&self) -> u32 {
        match self {
            Self::AnimatedSlide(slide) => slide.duration_ms,
            Self::AnimatedTitleCard(slide) => slide.duration_ms,
        }
    }

    /// The slide's timeline.
    pub fn timeline(&self) -> &Timeline {
        match self {
            Self::AnimatedSlide(slide) => &slide.timeline,
            Self::AnimatedTitleCard(slide) => &slide.timeline,
        }
    }

    /// The template id the page carries: `animated_slide` or `animated_title_card`.
    pub fn template(&self) -> &'static str {
        match self {
            Self::AnimatedSlide(_) => "animated_slide",
            Self::AnimatedTitleCard(_) => "animated_title_card",
        }
    }
}

/// A bullets slide's plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnimatedSlide {
    /// The slide's real duration, in milliseconds.
    pub duration_ms: u32,
    /// The computed timeline.
    pub timeline: Timeline,
}

/// A title, image or notes slide's plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnimatedTitleCard {
    /// The slide's real duration, in milliseconds.
    pub duration_ms: u32,
    /// The computed timeline.
    pub timeline: Timeline,
}

/// One deck's whole plan: the shared signature and one template plus timeline per slide.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckPlan {
    /// The director style.
    pub style: Style,
    /// The project seed.
    pub seed: u64,
    /// The signature every slide shares.
    pub signature: MotionSignature,
    /// One plan per slide, index-aligned with the deck.
    pub slides: Vec<SlidePlan>,
}

/// Plan every slide of `deck`.
///
/// `durations_ms` carries each slide's real narration duration: either one per slide or
/// exactly one default reused for every slide. Every duration must be in
/// [`MIN_DURATION_MS`]..=[`MAX_DURATION_MS`].
///
/// A bullets slide animates `bullets.len().max(1)` elements (the cap covers an unvalidated
/// empty list); every other layout animates one element, its title card.
pub fn plan_deck(
    deck: &Deck,
    style: Style,
    seed: u64,
    durations_ms: &[u32],
) -> Result<DeckPlan, MotionError> {
    let slides = deck.slides.len();
    let one_default = durations_ms.len() == 1;
    if durations_ms.len() != slides && !one_default {
        return Err(MotionError::DurationCount {
            slides,
            durations: durations_ms.len(),
        });
    }
    for (index, duration_ms) in durations_ms.iter().enumerate() {
        if !(MIN_DURATION_MS..=MAX_DURATION_MS).contains(duration_ms) {
            return Err(MotionError::DurationRange {
                slide: if one_default { 1 } else { index + 1 },
                duration_ms: *duration_ms,
            });
        }
    }

    let signature = motion_signature(style, seed);
    let mut planned = Vec::with_capacity(slides);
    for (index, slide) in deck.slides.iter().enumerate() {
        let duration_ms = durations_ms[if one_default { 0 } else { index }];
        let (n_elements, bullets) = match slide {
            Slide::Bullets { bullets, .. } => (bullets.len().max(1), true),
            _ => (1, false),
        };
        let timeline = plan_card_timing(duration_ms, n_elements, &signature);
        planned.push(if bullets {
            SlidePlan::AnimatedSlide(AnimatedSlide {
                duration_ms,
                timeline,
            })
        } else {
            SlidePlan::AnimatedTitleCard(AnimatedTitleCard {
                duration_ms,
                timeline,
            })
        });
    }
    Ok(DeckPlan {
        style,
        seed,
        signature,
        slides: planned,
    })
}

/// The first 16 hex characters of the SHA-256 over a fixed, map-free digest struct.
///
/// The digest carries the style, seed, signature and every slide's template, duration and
/// timeline. It is the identity a downstream media id can fold on: it changes iff the
/// resolved plan changes, and it is byte-identical for identical plans.
pub fn plan_hash(plan: &DeckPlan) -> String {
    #[derive(Serialize)]
    struct DigestSlide<'a> {
        template: &'static str,
        duration_ms: u32,
        timeline: &'a Timeline,
    }

    #[derive(Serialize)]
    struct DigestPlan<'a> {
        style: Style,
        seed: u64,
        signature: &'a MotionSignature,
        slides: Vec<DigestSlide<'a>>,
    }

    let slides = plan
        .slides
        .iter()
        .map(|slide| DigestSlide {
            template: slide.template(),
            duration_ms: slide.duration_ms(),
            timeline: slide.timeline(),
        })
        .collect();
    let payload = DigestPlan {
        style: plan.style,
        seed: plan.seed,
        signature: &plan.signature,
        slides,
    };
    let bytes = serde_json::to_vec(&payload)
        .expect("the plan digest is a fixed struct of integers and string constants");
    let digest = Sha256::digest(&bytes);
    let mut hash = String::with_capacity(16);
    for byte in &digest[..8] {
        write!(hash, "{:02x}", *byte).expect("writing to a String cannot fail");
    }
    hash
}
