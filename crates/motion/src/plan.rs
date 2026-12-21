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

use std::collections::BTreeMap;
use std::fmt::Write as _;

use conveyor_deck::{
    AnimationEntry, AnimationMetadata, AnimationTrigger, Deck, Direction, EntranceEffect,
    ShapeRole, Slide, TransitionType,
};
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

    /// The deck animation resolved for this slide.
    pub fn animation(&self) -> &SlideAnimation {
        match self {
            Self::AnimatedSlide(slide) => &slide.animation,
            Self::AnimatedTitleCard(slide) => &slide.animation,
        }
    }
}

fn shape_name(shape: ShapeRole) -> &'static str {
    match shape {
        ShapeRole::Title => "title",
        ShapeRole::Subtitle => "subtitle",
        ShapeRole::Body => "body",
        ShapeRole::Picture => "picture",
        ShapeRole::Caption => "caption",
    }
}

fn effect_name(effect: EntranceEffect) -> &'static str {
    match effect {
        EntranceEffect::Appear => "appear",
        EntranceEffect::Fade => "fade",
        EntranceEffect::Rise => "rise",
        EntranceEffect::Wipe => "wipe",
        EntranceEffect::Mask => "mask",
    }
}

fn trigger_name(trigger: AnimationTrigger) -> &'static str {
    match trigger {
        AnimationTrigger::OnClick => "on_click",
        AnimationTrigger::AfterPrevious => "after_previous",
        AnimationTrigger::WithPrevious => "with_previous",
    }
}

fn direction_name(direction: Direction) -> &'static str {
    match direction {
        Direction::Left => "left",
        Direction::Right => "right",
        Direction::Up => "up",
        Direction::Down => "down",
    }
}

fn transition_kind_name(kind: TransitionType) -> &'static str {
    match kind {
        TransitionType::Cut => "cut",
        TransitionType::Fade => "fade",
        TransitionType::Wipe => "wipe",
        TransitionType::Push => "push",
        TransitionType::Cover => "cover",
        TransitionType::Uncover => "uncover",
        TransitionType::Dissolve => "dissolve",
    }
}

/// The start of every entry, with the deck model's trigger arithmetic.
fn entry_starts(entries: &[AnimationEntry]) -> Vec<u32> {
    let mut starts = Vec::with_capacity(entries.len());
    let mut previous_start: u32 = 0;
    let mut previous_end: u32 = 0;
    for entry in entries {
        let start = match entry.trigger {
            AnimationTrigger::OnClick => entry.delay_ms,
            AnimationTrigger::WithPrevious => previous_start.saturating_add(entry.delay_ms),
            AnimationTrigger::AfterPrevious => previous_end.saturating_add(entry.delay_ms),
        };
        starts.push(start);
        previous_start = start;
        previous_end = start.saturating_add(entry.duration_ms);
    }
    starts
}

/// Resolve one slide's animation metadata into the motion plan's form, refusing what the
/// single-slide motion page cannot honor rather than ignoring it.
fn plan_slide_animation(
    slide_number: usize,
    slide: &Slide,
    metadata: &AnimationMetadata,
) -> Result<SlideAnimation, MotionError> {
    let key = AnimationMetadata::slide_key(slide_number);
    let entries = metadata
        .animations
        .get(&key)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let starts = entry_starts(entries);
    let mut animation = SlideAnimation::default();
    let mut previous_order: Option<u16> = None;
    for (index, (entry, start_ms)) in entries.iter().zip(starts).enumerate() {
        if index == 0 && entry.trigger != AnimationTrigger::OnClick {
            return Err(MotionError::AnimationUnsupported {
                slide: slide_number,
                detail: "the first animation entry must be triggered on_click".to_owned(),
            });
        }
        if let Some(previous) = previous_order
            && entry.order <= previous
        {
            return Err(MotionError::AnimationUnsupported {
                slide: slide_number,
                detail: format!(
                    "animation order {} does not ascend after {previous}",
                    entry.order
                ),
            });
        }
        previous_order = Some(entry.order);
        let shape = shape_name(entry.shape);
        if !slide.shape_roles().contains(&entry.shape) || !slide.has_shape(entry.shape) {
            return Err(MotionError::AnimationUnsupported {
                slide: slide_number,
                detail: format!(
                    "the slide does not carry shape `{shape}` for its `{}` animation",
                    effect_name(entry.effect)
                ),
            });
        }
        if entry.duration_ms == 0 {
            return Err(MotionError::AnimationUnsupported {
                slide: slide_number,
                detail: format!("shape `{shape}` has animation duration_ms 0"),
            });
        }
        match entry.effect {
            EntranceEffect::Appear | EntranceEffect::Fade => {
                if entry.direction.is_some() {
                    return Err(MotionError::AnimationUnsupported {
                        slide: slide_number,
                        detail: format!(
                            "effect `{}` does not take a direction",
                            effect_name(entry.effect)
                        ),
                    });
                }
            }
            EntranceEffect::Rise => {
                if let Some(direction) = entry.direction
                    && direction != Direction::Up
                {
                    return Err(MotionError::AnimationUnsupported {
                        slide: slide_number,
                        detail: format!(
                            "the motion page cannot rise in direction `{}`",
                            direction_name(direction)
                        ),
                    });
                }
            }
            EntranceEffect::Wipe | EntranceEffect::Mask => {}
        }
        if animation.entrances.contains_key(shape) {
            return Err(MotionError::AnimationUnsupported {
                slide: slide_number,
                detail: format!(
                    "multiple animation entries target shape `{shape}`; the motion page animates each shape once"
                ),
            });
        }
        animation.entrances.insert(
            shape.to_owned(),
            PlannedEntrance {
                shape: shape.to_owned(),
                effect: effect_name(entry.effect).to_owned(),
                trigger: trigger_name(entry.trigger).to_owned(),
                order: entry.order,
                start_ms,
                duration_ms: entry.duration_ms,
                direction: entry.direction.map(direction_name).map(str::to_owned),
            },
        );
    }
    if let Some(transition) = metadata.transitions.get(&key) {
        let kind = transition_kind_name(transition.kind);
        if matches!(
            transition.kind,
            TransitionType::Push | TransitionType::Cover | TransitionType::Uncover
        ) {
            return Err(MotionError::TransitionUnsupported {
                slide: slide_number,
                kind: kind.to_owned(),
                detail: "a single-slide motion page cannot render a slide-to-slide push, cover or uncover"
                    .to_owned(),
            });
        }
        if matches!(
            transition.kind,
            TransitionType::Cut | TransitionType::Fade | TransitionType::Dissolve
        ) && transition.direction.is_some()
        {
            return Err(MotionError::TransitionUnsupported {
                slide: slide_number,
                kind: kind.to_owned(),
                detail: format!("transition `{kind}` does not take a direction"),
            });
        }
        if transition.kind == TransitionType::Cut && transition.duration_ms != 0 {
            return Err(MotionError::TransitionUnsupported {
                slide: slide_number,
                kind: kind.to_owned(),
                detail: "a cut transition must have duration_ms 0".to_owned(),
            });
        }
        animation.transition = Some(PlannedTransition {
            kind: kind.to_owned(),
            duration_ms: transition.duration_ms,
            direction: transition.direction.map(direction_name).map(str::to_owned),
        });
    }
    Ok(animation)
}

/// One resolved entrance animation for a shape role, from the deck model's
/// [`conveyor_deck::AnimationMetadata`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedEntrance {
    /// The shape role the animation targets (`title`, `subtitle`, `body`, `picture`, `caption`).
    pub shape: String,
    /// The entrance effect (`appear`, `fade`, `rise`, `wipe`, `mask`).
    pub effect: String,
    /// The trigger (`on_click`, `after_previous`, `with_previous`).
    pub trigger: String,
    /// The effect's declared order within the slide.
    pub order: u16,
    /// When the effect starts, in milliseconds from the slide's start.
    pub start_ms: u32,
    /// How long the effect runs, in milliseconds.
    pub duration_ms: u32,
    /// The wipe direction (`left`, `right`, `up`, `down`), when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
}

/// One resolved slide transition from [`conveyor_deck::AnimationMetadata`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedTransition {
    /// The transition kind (`cut`, `fade`, `wipe`, `dissolve`).
    pub kind: String,
    /// How long the transition runs, in milliseconds.
    pub duration_ms: u32,
    /// The wipe direction, when declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<String>,
}

/// The deck-level animation metadata resolved for one slide.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlideAnimation {
    /// Per-shape entrance animations, keyed by shape role name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entrances: BTreeMap<String, PlannedEntrance>,
    /// The slide's outgoing transition, when it declares one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition: Option<PlannedTransition>,
}

impl SlideAnimation {
    /// Whether the slide carries neither an entrance animation nor a transition.
    pub fn is_default(&self) -> bool {
        self.entrances.is_empty() && self.transition.is_none()
    }
}

/// A bullets slide's plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnimatedSlide {
    /// The slide's real duration, in milliseconds.
    pub duration_ms: u32,
    /// The computed timeline.
    pub timeline: Timeline,
    /// The deck's resolved animation for this slide.
    #[serde(default, skip_serializing_if = "SlideAnimation::is_default")]
    pub animation: SlideAnimation,
}

/// A title, image or notes slide's plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnimatedTitleCard {
    /// The slide's real duration, in milliseconds.
    pub duration_ms: u32,
    /// The computed timeline.
    pub timeline: Timeline,
    /// The deck's resolved animation for this slide.
    #[serde(default, skip_serializing_if = "SlideAnimation::is_default")]
    pub animation: SlideAnimation,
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
/// empty list), a notes slide animates its title plus one element per note paragraph, and every
/// other layout animates one element, its title card.
///
/// The deck's [`conveyor_deck::AnimationMetadata`] is resolved per slide: entrances become
/// per-shape timings the page renders, and a slide transition becomes the page's outgoing
/// transition. A key outside the deck, an animation targeting an absent shape, and a trigger the
/// single-slide page cannot honor are typed refusals rather than silently ignored values.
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
    for key in deck
        .animation
        .animations
        .keys()
        .chain(deck.animation.transitions.keys())
    {
        match AnimationMetadata::parse_slide_key(key) {
            Some(number) if (1..=slides).contains(&number) => {}
            _ => {
                return Err(MotionError::AnimationKey {
                    key: key.clone(),
                    slides,
                });
            }
        }
    }

    let signature = motion_signature(style, seed);
    let mut planned = Vec::with_capacity(slides);
    for (index, slide) in deck.slides.iter().enumerate() {
        let duration_ms = durations_ms[if one_default { 0 } else { index }];
        let animation = plan_slide_animation(index + 1, slide, &deck.animation)?;
        let (n_elements, bullets) = match slide {
            Slide::Bullets { bullets, .. } => (bullets.len().max(1), true),
            Slide::Notes { notes, .. } => (notes.len() + 1, false),
            _ => (1, false),
        };
        let timeline = plan_card_timing(duration_ms, n_elements, &signature);
        planned.push(if bullets {
            SlidePlan::AnimatedSlide(AnimatedSlide {
                duration_ms,
                timeline,
                animation,
            })
        } else {
            SlidePlan::AnimatedTitleCard(AnimatedTitleCard {
                duration_ms,
                timeline,
                animation,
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
        #[serde(skip_serializing_if = "SlideAnimation::is_default")]
        animation: SlideAnimation,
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
            animation: slide.animation().clone(),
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
