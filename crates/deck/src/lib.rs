#![forbid(unsafe_code)]
//! The deck model and its deterministic OOXML writer (ADR 0007 §7).
//!
//! One [`Deck`] is the authoring truth. This crate writes `.pptx` from it in pure Rust — no
//! Python and no LibreOffice — and the fixed v1 template set is exactly four layouts: title,
//! bullets, image and notes. A layout outside that set is not a silent downgrade; the model
//! refuses to deserialize it.
//!
//! # Determinism
//!
//! [`to_pptx`] writes a stored ZIP with a fixed 1980-01-01 DOS timestamp, no extra fields, no
//! random ids and no hash-map iteration, so the same deck and the same image bytes always
//! produce the same package. There is no clock and no environment read in the writer.
//!
//! # Images and the base directory
//!
//! An [`Slide::Image`] names either a **relative** path or an inline
//! `data:image/png;base64,…` / `data:image/jpeg;base64,…` URI. [`to_pptx`] resolves a path against
//! the process working directory; [`to_pptx_in`] resolves it against an explicit base and is what
//! a caller holding a project directory should use; [`validate`] runs every refusal without
//! writing anything. A path that is absolute, has a drive prefix, or contains a `..` segment is
//! refused as escaping the base rather than resolved. The check is lexical: the caller owns the
//! base directory and must not point it at a directory whose symlinks escape it.
//!
//! # Speaker notes on image slides
//!
//! A [`DeckNotes`] sidecar attaches speaker notes to slides whose model layout carries none inline
//! (an `image` slide). [`to_pptx_in_with_notes`] writes each note paragraph into that slide's own
//! notes part; the four-layout [`Deck`] JSON shape stays unchanged.
//!
//! # The JSON shape
//!
//! The model is internally tagged by layout:
//!
//! ```json
//! {"title":"Quarterly review","slides":[
//!   {"layout":"title","title":"Opening","subtitle":"Q3"},
//!   {"layout":"bullets","title":"Agenda","bullets":["One","Two"]},
//!   {"layout":"image","title":null,"image":"chart.png","caption":"Revenue"},
//!   {"layout":"notes","title":"Speaker notes","notes":["Say this"]}
//! ]}
//! ```

mod ooxml;
pub mod theme;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub use theme::{Palette, Theme, ThemeIssue};

/// The most slides one deck may carry.
pub const MAX_SLIDES: usize = 100;

/// The most characters any one text field may carry.
pub const MAX_TEXT_CHARS: usize = 1000;

/// The most animation entries one slide may carry.
pub const MAX_ANIMATIONS_PER_SLIDE: usize = 32;

/// The longest one entrance animation may run, in milliseconds.
pub const MAX_ANIMATION_DURATION_MS: u32 = 60_000;

/// The longest one click group's timeline may run, in milliseconds.
pub const MAX_ANIMATION_TIMELINE_MS: u32 = 60_000;

/// The longest a slide transition may run, in milliseconds.
pub const MAX_TRANSITION_DURATION_MS: u32 = 5_000;

pub mod svg;

/// One deck: a title and its ordered slides.
#[derive(Debug, Clone, PartialEq)]
pub struct Deck {
    /// The deck's title. Carried by the model; the v1 slides each carry their own title.
    pub title: String,
    /// The slides, in presentation order.
    pub slides: Vec<Slide>,
    /// The per-slide entrance animations and transitions. Empty for a plain deck, and omitted
    /// from the JSON when empty, so a deck written before this member existed keeps its shape.
    pub animation: AnimationMetadata,
}

/// The JSON wire form of [`Deck`]: `theme` is the optional top-level member and `animation`
/// stays omitted when empty.
#[derive(Serialize)]
struct DeckWire<'a> {
    title: &'a str,
    slides: &'a [Slide],
    #[serde(skip_serializing_if = "AnimationMetadata::is_empty")]
    animation: &'a AnimationMetadata,
    #[serde(skip_serializing_if = "Option::is_none")]
    theme: Option<&'a Theme>,
}

#[derive(Deserialize)]
struct DeckInput {
    title: String,
    slides: Vec<Slide>,
    #[serde(default)]
    animation: AnimationMetadata,
    #[serde(default)]
    theme: Option<Theme>,
}

impl Serialize for Deck {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        DeckWire {
            title: &self.title,
            slides: self.slides.as_slice(),
            animation: &self.animation,
            theme: self.theme(),
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Deck {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let input = DeckInput::deserialize(deserializer)?;
        let mut animation = input.animation;
        animation.theme = input.theme;
        Ok(Deck {
            title: input.title,
            slides: input.slides,
            animation,
        })
    }
}

impl JsonSchema for Deck {
    fn schema_name() -> Cow<'static, str> {
        "Deck".into()
    }

    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        #[allow(dead_code)]
        #[derive(JsonSchema)]
        struct DeckSchema {
            /// The deck's title. Carried by the model; the v1 slides each carry their own title.
            title: String,
            /// The slides, in presentation order.
            slides: Vec<Slide>,
            /// The per-slide entrance animations and transitions. Empty for a plain deck, and
            /// omitted from the JSON when empty, so a deck written before this member existed
            /// keeps its shape.
            #[serde(default, skip_serializing_if = "AnimationMetadata::is_empty")]
            animation: AnimationMetadata,
            /// The deck's optional theme. Omitted when the deck uses the plain conveyor theme.
            #[serde(default, skip_serializing_if = "Option::is_none")]
            theme: Option<Theme>,
        }
        let mut schema = DeckSchema::json_schema(generator);
        schema.insert(
            "title".to_owned(),
            serde_json::Value::String(Self::schema_name().into_owned()),
        );
        schema
    }
}

/// One slide. The `layout` tag is the discriminant; the four variants are the whole v1 set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "layout", rename_all = "snake_case")]
pub enum Slide {
    /// A centred title and an optional subtitle.
    Title {
        /// The slide title.
        title: String,
        /// The subtitle, when there is one.
        subtitle: Option<String>,
    },
    /// An optional title and a non-empty list of bullets.
    Bullets {
        /// The slide title, when there is one.
        title: Option<String>,
        /// At least one bullet; an empty list is refused.
        bullets: Vec<String>,
    },
    /// An optional title, one PNG or JPEG image, and an optional caption.
    Image {
        /// The slide title, when there is one.
        title: Option<String>,
        /// A PNG or JPEG path relative to the base directory.
        image: String,
        /// The caption, when there is one.
        caption: Option<String>,
    },
    /// A title whose notes are written to the slide's notes part.
    Notes {
        /// The slide title.
        title: String,
        /// The speaker notes, one paragraph each. Empty notes are allowed.
        notes: Vec<String>,
    },
}

impl Slide {
    /// The shape roles this layout can carry, whether or not they are present on this slide.
    pub fn shape_roles(&self) -> Vec<ShapeRole> {
        match self {
            Self::Title { .. } => vec![ShapeRole::Title, ShapeRole::Subtitle],
            Self::Bullets { .. } => vec![ShapeRole::Title, ShapeRole::Body],
            Self::Image { .. } => vec![ShapeRole::Title, ShapeRole::Picture, ShapeRole::Caption],
            Self::Notes { .. } => vec![ShapeRole::Title],
        }
    }

    /// Whether this slide carries `role`: the layout can carry it and it is present here.
    ///
    /// A title slide without a subtitle does not carry [`ShapeRole::Subtitle`], and a bullets
    /// slide without a title does not carry [`ShapeRole::Title`]; an animation may not target
    /// either.
    pub fn has_shape(&self, role: ShapeRole) -> bool {
        matches!(
            (self, role),
            (Self::Title { .. }, ShapeRole::Title)
                | (
                    Self::Title {
                        subtitle: Some(_),
                        ..
                    },
                    ShapeRole::Subtitle
                )
                | (Self::Bullets { title: Some(_), .. }, ShapeRole::Title)
                | (Self::Bullets { .. }, ShapeRole::Body)
                | (Self::Image { title: Some(_), .. }, ShapeRole::Title)
                | (Self::Image { .. }, ShapeRole::Picture)
                | (
                    Self::Image {
                        caption: Some(_),
                        ..
                    },
                    ShapeRole::Caption
                )
                | (Self::Notes { .. }, ShapeRole::Title)
        )
    }
}

/// The canonical shape id for `role`: title 2; subtitle, body and picture 3; caption 4.
///
/// That is the id when every shape before it on the slide is present. A slide whose optional
/// title is absent numbers the following shapes one lower; the OOXML writer computes the emitted
/// id from the slide itself, so the animation always targets the shape it names.
pub fn shape_id(role: ShapeRole) -> usize {
    match role {
        ShapeRole::Title => 2,
        ShapeRole::Subtitle | ShapeRole::Body | ShapeRole::Picture => 3,
        ShapeRole::Caption => 4,
    }
}

/// The shape role an entrance animation targets within a slide's fixed layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ShapeRole {
    /// The slide title.
    Title,
    /// A title slide's subtitle.
    Subtitle,
    /// A bullets slide's body.
    Body,
    /// An image slide's picture.
    Picture,
    /// An image slide's caption.
    Caption,
}

/// One entrance effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EntranceEffect {
    /// The shape is made visible with no transition.
    Appear,
    /// The shape fades in.
    Fade,
    /// The shape rises while it fades in.
    Rise,
    /// A wipe reveals the shape.
    Wipe,
    /// A wipe, declared as the mask alias.
    Mask,
}

/// What advances one entrance effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AnimationTrigger {
    /// The effect starts on the presenter's click and opens a new click group.
    OnClick,
    /// The effect starts when the previous effect finishes.
    AfterPrevious,
    /// The effect starts with the previous effect.
    WithPrevious,
}

/// A direction, for the effects and transitions that carry one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    /// Towards the left.
    Left,
    /// Towards the right.
    Right,
    /// Upwards.
    Up,
    /// Downwards.
    Down,
}

/// A slide transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransitionType {
    /// An instant cut.
    Cut,
    /// A cross-fade.
    Fade,
    /// A wipe between the slides.
    Wipe,
    /// The new slide pushes the old one out.
    Push,
    /// The new slide covers the old one.
    Cover,
    /// The old slide uncovers the new one.
    Uncover,
    /// A dissolve.
    Dissolve,
}

/// One entrance animation: which shape, what effect, when it starts and what triggers it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AnimationEntry {
    /// The shape the effect animates.
    pub shape: ShapeRole,
    /// The entrance effect.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub effect: EntranceEffect,
    /// What advances the effect.
    pub trigger: AnimationTrigger,
    /// How long the effect runs, in milliseconds; 1 to [`MAX_ANIMATION_DURATION_MS`].
    pub duration_ms: u32,
    /// The delay after the trigger, in milliseconds.
    #[serde(default)]
    pub delay_ms: u32,
    /// The effect's position within the slide; strictly increasing in the array.
    pub order: u16,
    /// The direction, for the effects that use one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,
}

/// The transition out of one slide.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Transition {
    /// The transition kind.
    #[serde(rename = "type")]
    #[schemars(rename = "type")]
    pub kind: TransitionType,
    /// How long the transition runs, in milliseconds. Cut is 0; the rest at most
    /// [`MAX_TRANSITION_DURATION_MS`].
    pub duration_ms: u32,
    /// The direction, for the kinds that use one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<Direction>,
}

/// A deck's animations and transitions, keyed by canonical slide key `slide_<n>` (1-based, no
/// leading zeros).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct AnimationMetadata {
    /// The entrance animations, one ordered list per slide.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub animations: BTreeMap<String, Vec<AnimationEntry>>,
    /// One transition per slide.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub transitions: BTreeMap<String, Transition>,
    /// The deck-level theme, kept beside the animation metadata so `Deck`'s public fields stay
    /// unchanged for existing struct literals; serialised by `Deck`'s top-level `theme` member.
    #[serde(skip)]
    pub(crate) theme: Option<Theme>,
}

impl AnimationMetadata {
    /// Whether the deck carries no animation and no transition.
    pub fn is_empty(&self) -> bool {
        self.animations.is_empty() && self.transitions.is_empty()
    }

    /// The canonical key for 1-based slide number `slide`.
    pub fn slide_key(slide: usize) -> String {
        format!("slide_{slide}")
    }

    /// Parse a canonical slide key. `slide_0`, `slide_01` and any non-numeric key are not
    /// canonical and return `None`.
    pub fn parse_slide_key(key: &str) -> Option<usize> {
        let digits = key.strip_prefix("slide_")?;
        if digits.is_empty()
            || digits.starts_with('0')
            || !digits.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        digits.parse().ok()
    }
}

/// Speaker notes attached to slides whose model layout carries none inline (an `image` slide).
///
/// Keyed by canonical slide key `slide_<n>` (1-based, no leading zeros), exactly like
/// [`AnimationMetadata`]. A sidecar notes entry is refused on a `notes` slide, which already
/// carries its notes inline, and on any key outside the deck.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct DeckNotes {
    /// The speaker notes, one ordered list of paragraphs per slide.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub notes: BTreeMap<String, Vec<String>>,
}

impl DeckNotes {
    /// Whether the deck carries no sidecar notes.
    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }

    /// The canonical key for 1-based slide number `slide`.
    pub fn slide_key(slide: usize) -> String {
        AnimationMetadata::slide_key(slide)
    }

    /// Attach `notes` to 1-based slide number `slide`.
    pub fn insert(&mut self, slide: usize, notes: Vec<String>) {
        self.notes.insert(Self::slide_key(slide), notes);
    }

    /// The sidecar notes for 1-based slide number `slide`, when it carries any.
    pub fn notes_for(&self, slide: usize) -> Option<&[String]> {
        self.notes.get(&Self::slide_key(slide)).map(Vec::as_slice)
    }
}

impl Deck {
    /// The deck's optional theme, when it carries one.
    pub fn theme(&self) -> Option<&Theme> {
        self.animation.theme.as_ref()
    }

    /// Attach (or clear) the deck's theme in place.
    pub fn set_theme(&mut self, theme: Option<Theme>) {
        self.animation.theme = theme;
    }

    /// Attach `theme`, returning the deck for chaining.
    pub fn with_theme(mut self, theme: Theme) -> Self {
        self.animation.theme = Some(theme);
        self
    }

    /// The entrance animations for 1-based slide number `slide`; empty when it carries none.
    pub fn animations_for(&self, slide: usize) -> &[AnimationEntry] {
        self.animation
            .animations
            .get(&AnimationMetadata::slide_key(slide))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    /// The transition for 1-based slide number `slide`.
    pub fn transition_for(&self, slide: usize) -> Option<&Transition> {
        self.animation
            .transitions
            .get(&AnimationMetadata::slide_key(slide))
    }
}

/// Why a deck was refused. Every variant has a stable [`DeckError::code`] for logs and rows.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DeckError {
    /// The deck has no slides.
    #[error("the deck is empty: it has no slides")]
    EmptyDeck,
    /// The deck has more slides than the fixed v1 template set allows.
    #[error("the deck has {count} slides; the limit is {MAX_SLIDES}")]
    TooManySlides {
        /// How many slides the deck carries.
        count: usize,
    },
    /// A bullets layout with no bullets.
    #[error("slide {slide} field `{field}`: the bullet list is empty")]
    EmptyBullets {
        /// The 1-based slide number.
        slide: usize,
        /// The offending field.
        field: String,
    },
    /// A text field over [`MAX_TEXT_CHARS`] characters.
    #[error("{location}: {chars} characters; the limit is {MAX_TEXT_CHARS} per field")]
    TextTooLong {
        /// The slide number and field, or `deck field `title``.
        location: String,
        /// How many characters the value carries.
        chars: usize,
    },
    /// An image path that is absolute or contains `..`.
    #[error(
        "slide {slide} field `{field}`: image path `{path}` is absolute or contains `..`, so it \
         escapes the base directory"
    )]
    ImageEscapesBase {
        /// The 1-based slide number.
        slide: usize,
        /// The offending field.
        field: String,
        /// The path as the deck wrote it.
        path: String,
    },
    /// An image that does not exist under the base directory.
    #[error(
        "slide {slide} field `{field}`: image `{path}` does not exist under the base directory"
    )]
    ImageMissing {
        /// The 1-based slide number.
        slide: usize,
        /// The offending field.
        field: String,
        /// The path as the deck wrote it.
        path: String,
    },
    /// An image whose magic bytes are neither PNG nor JPEG.
    #[error(
        "slide {slide} field `{field}`: image `{path}` is {detected}, but only PNG and JPEG are \
         supported"
    )]
    ImageUnsupported {
        /// The 1-based slide number.
        slide: usize,
        /// The offending field.
        field: String,
        /// The path as the deck wrote it.
        path: String,
        /// What the magic bytes say the file is.
        detected: &'static str,
    },
    /// An image that exists but could not be read.
    #[error("slide {slide} field `{field}`: image `{path}` could not be read: {reason}")]
    ImageUnreadable {
        /// The 1-based slide number.
        slide: usize,
        /// The offending field.
        field: String,
        /// The path as the deck wrote it.
        path: String,
        /// The operating-system error.
        reason: String,
    },
    /// The renderer refused or could not complete the page layout.
    #[error("the deck could not be rendered: {reason}")]
    Render {
        /// The renderer's own message.
        reason: String,
    },
    /// A package part that does not fit ZIP32's 4 GiB limit.
    #[error("part `{part}` exceeds the 4 GiB limit of the ZIP32 format")]
    PackageTooLarge {
        /// The part that did not fit.
        part: String,
    },
    /// An animation or transition key that is not a canonical slide key for this deck.
    #[error(
        "animation key `{key}` is not a canonical slide key (`slide_1`..=`slide_{slides}`, no \
         leading zeros)"
    )]
    AnimationSlideKey {
        /// The key as the deck wrote it.
        key: String,
        /// How many slides the deck carries.
        slides: usize,
    },
    /// More animations on one slide than the model carries.
    #[error("slide {slide} carries {count} animations; the limit is {MAX_ANIMATIONS_PER_SLIDE}")]
    AnimationTooMany {
        /// The 1-based slide number.
        slide: usize,
        /// How many entries the slide carries.
        count: usize,
    },
    /// An animation targeting a role the slide's layout cannot carry.
    #[error("slide {slide}: the layout does not carry shape role {role:?}")]
    AnimationRoleNotCarried {
        /// The 1-based slide number.
        slide: usize,
        /// The role the animation names.
        role: ShapeRole,
    },
    /// An animation targeting a role the layout carries but this slide does not (a null
    /// subtitle, title or caption).
    #[error("slide {slide}: shape role {role:?} is carried by the layout but absent on this slide")]
    AnimationRoleAbsent {
        /// The 1-based slide number.
        slide: usize,
        /// The role the animation names.
        role: ShapeRole,
    },
    /// Entries whose `order` does not strictly increase in array order.
    #[error("slide {slide}: order {order} does not increase past {previous}")]
    AnimationOrder {
        /// The 1-based slide number.
        slide: usize,
        /// The offending entry's order.
        order: u16,
        /// The previous entry's order.
        previous: u16,
    },
    /// A slide whose first animation is not triggered on click.
    #[error("slide {slide}: the first animation must be triggered on click, not {trigger:?}")]
    AnimationFirstTrigger {
        /// The 1-based slide number.
        slide: usize,
        /// The offending trigger.
        trigger: AnimationTrigger,
    },
    /// A duration of zero or over [`MAX_ANIMATION_DURATION_MS`].
    #[error(
        "slide {slide}: {shape:?} animation duration {duration_ms} ms must be \
         1..={MAX_ANIMATION_DURATION_MS}"
    )]
    AnimationDuration {
        /// The 1-based slide number.
        slide: usize,
        /// The animated role.
        shape: ShapeRole,
        /// The offending duration.
        duration_ms: u32,
    },
    /// A click group whose cumulative timeline runs past [`MAX_ANIMATION_TIMELINE_MS`].
    #[error(
        "slide {slide}: the click group's timeline runs to {timeline_ms} ms; the limit is \
         {MAX_ANIMATION_TIMELINE_MS}"
    )]
    AnimationTimeline {
        /// The 1-based slide number.
        slide: usize,
        /// The offending end of the group's timeline.
        timeline_ms: u32,
    },
    /// A direction on an effect that does not use one, or a rise that is not upwards.
    #[error("slide {slide}: effect {effect:?} does not allow direction {direction:?}")]
    AnimationDirection {
        /// The 1-based slide number.
        slide: usize,
        /// The offending effect.
        effect: EntranceEffect,
        /// The offending direction.
        direction: Direction,
    },
    /// A transition over [`MAX_TRANSITION_DURATION_MS`], or a cut that is not instant.
    #[error(
        "slide {slide}: transition duration {duration_ms} ms must be 0 for cut and at most \
         {MAX_TRANSITION_DURATION_MS} otherwise"
    )]
    TransitionDuration {
        /// The 1-based slide number.
        slide: usize,
        /// The offending duration.
        duration_ms: u32,
    },
    /// A direction on a transition kind that does not use one.
    #[error("slide {slide}: transition {kind:?} does not allow direction {direction:?}")]
    TransitionDirection {
        /// The 1-based slide number.
        slide: usize,
        /// The offending kind.
        kind: TransitionType,
        /// The offending direction.
        direction: Direction,
    },
    /// A sidecar notes key that is not a canonical slide key for this deck.
    #[error(
        "notes key `{key}` is not a canonical slide key (`slide_1`..=`slide_{slides}`, no \
         leading zeros)"
    )]
    NotesSlideKey {
        /// The key as the deck wrote it.
        key: String,
        /// How many slides the deck carries.
        slides: usize,
    },
    /// Sidecar notes on a `notes` slide, which already carries its notes inline.
    #[error("slide {slide}: the `notes` layout already carries its speaker notes inline")]
    NotesDuplicate {
        /// The 1-based slide number.
        slide: usize,
    },
    /// An incomplete or malformed theme profile.
    #[error("theme field `{field}`: {reason}")]
    InvalidTheme {
        /// The offending theme field path, e.g. `palette.text`.
        field: String,
        /// What is wrong with it.
        reason: String,
    },
    /// A text field carries a character XML 1.0 cannot represent, so every XML writer would
    /// emit an invalid document.
    #[error("{location}: character U+{codepoint:04X} is not allowed in XML")]
    TextControlCharacter {
        /// The slide number and field, or `deck field `title``.
        location: String,
        /// The offending code point.
        codepoint: u32,
    },
    /// A text field carries a character the embedded face cannot draw.
    ///
    /// The renderer embeds one face (DejaVu Sans). Drawing a missing glyph as tofu or dropping
    /// it silently would make the PDF/PNG lie about the deck's text, so validation refuses it.
    #[error("{location}: the embedded font has no glyph for {character:?}")]
    MissingGlyph {
        /// The slide number and field, or `deck field `title``.
        location: String,
        /// The offending character.
        character: char,
    },
    /// A slide's text cannot fit the slide canvas even at the minimum type size.
    #[error("slide {slide} field `{field}` does not fit the slide canvas")]
    LayoutOverflow {
        /// The 1-based slide number.
        slide: usize,
        /// The offending field.
        field: String,
    },
}

impl DeckError {
    /// The stable slug for logs and rows.
    pub fn code(&self) -> &'static str {
        match self {
            Self::EmptyDeck => "empty_deck",
            Self::TooManySlides { .. } => "too_many_slides",
            Self::EmptyBullets { .. } => "empty_bullets",
            Self::TextTooLong { .. } => "text_too_long",
            Self::ImageEscapesBase { .. } => "image_escapes_base",
            Self::ImageMissing { .. } => "image_missing",
            Self::ImageUnsupported { .. } => "image_unsupported",
            Self::ImageUnreadable { .. } => "image_unreadable",
            Self::Render { .. } => "render_failed",
            Self::PackageTooLarge { .. } => "package_too_large",
            Self::AnimationSlideKey { .. } => "animation_slide_key",
            Self::AnimationTooMany { .. } => "animation_too_many",
            Self::AnimationRoleNotCarried { .. } => "animation_role_not_carried",
            Self::AnimationRoleAbsent { .. } => "animation_role_absent",
            Self::AnimationOrder { .. } => "animation_order",
            Self::AnimationFirstTrigger { .. } => "animation_first_trigger",
            Self::AnimationDuration { .. } => "animation_duration",
            Self::AnimationTimeline { .. } => "animation_timeline",
            Self::AnimationDirection { .. } => "animation_direction",
            Self::TransitionDuration { .. } => "transition_duration",
            Self::TransitionDirection { .. } => "transition_direction",
            Self::NotesSlideKey { .. } => "notes_slide_key",
            Self::NotesDuplicate { .. } => "notes_duplicate",
            Self::InvalidTheme { .. } => "invalid_theme",
            Self::TextControlCharacter { .. } => "text_control_character",
            Self::MissingGlyph { .. } => "missing_glyph",
            Self::LayoutOverflow { .. } => "layout_overflow",
        }
    }
}

/// One image loaded and classified, ready to be stored as a media part.
pub(crate) struct PreparedImage {
    /// The file's bytes, stored verbatim.
    pub(crate) bytes: Vec<u8>,
    /// `png` or `jpeg`, from the magic bytes, never from the file name.
    pub(crate) extension: &'static str,
    /// The source pixel width, when the bytes carry readable dimensions. `None` for a truncated
    /// fixture; the writer then fits the image at its natural box aspect.
    pub(crate) width: Option<u32>,
    /// The source pixel height, alongside [`PreparedImage::width`].
    pub(crate) height: Option<u32>,
}

/// Write `deck` as an OOXML `.pptx`, resolving image paths against `base`.
///
/// This is the base-aware entry point. [`to_pptx`] is the same writer with the process working
/// directory as the base.
pub fn to_pptx_in(deck: &Deck, base: &Path) -> Result<Vec<u8>, DeckError> {
    let images = prepare(deck, base)?;
    ooxml::package(deck, &images).map_err(|part| DeckError::PackageTooLarge { part })
}

/// Write `deck` as an OOXML `.pptx` with sidecar speaker notes on its slides.
///
/// Identical to [`to_pptx_in`] for a deck without notes; each [`DeckNotes`] entry becomes that
/// slide's own notes part and relationship, so an `image` slide can carry speaker notes without
/// changing the four-layout model.
pub fn to_pptx_in_with_notes(
    deck: &Deck,
    base: &Path,
    notes: &DeckNotes,
) -> Result<Vec<u8>, DeckError> {
    let images = prepare_with_notes(deck, base, notes)?;
    let package =
        ooxml::package(deck, &images).map_err(|part| DeckError::PackageTooLarge { part })?;
    if notes.is_empty() {
        return Ok(package);
    }
    attach_notes(deck, &package, notes)
}

/// Write `deck` as an OOXML `.pptx`, resolving image paths against the process working
/// directory.
pub fn to_pptx(deck: &Deck) -> Result<Vec<u8>, DeckError> {
    to_pptx_in(deck, Path::new("."))
}

/// Write `deck` as a PowerPoint `.potx` template: the `.pptx` package with its presentation
/// main part declared as `presentationml.template.main+xml`.
pub fn to_potx_in(deck: &Deck, base: &Path) -> Result<Vec<u8>, DeckError> {
    let package = to_pptx_in(deck, base)?;
    to_potx_package(&package)
}

/// [`to_potx_in`] with sidecar speaker notes on image slides.
pub fn to_potx_in_with_notes(
    deck: &Deck,
    base: &Path,
    notes: &DeckNotes,
) -> Result<Vec<u8>, DeckError> {
    let package = to_pptx_in_with_notes(deck, base, notes)?;
    to_potx_package(&package)
}

/// The presentation content type a `.pptx` package declares.
const CT_PRESENTATION: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml";
/// The presentation content type a `.potx` template declares.
const CT_TEMPLATE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.template.main+xml";

/// Rewrite `[Content_Types].xml` so the main presentation part is a template.
fn to_potx_package(package: &[u8]) -> Result<Vec<u8>, DeckError> {
    let mut parts = zip_entries(package)?;
    let Some(content) = parts
        .iter_mut()
        .find(|(name, _)| name == "[Content_Types].xml")
    else {
        return Err(DeckError::Render {
            reason: "the package has no content types part".to_owned(),
        });
    };
    let text = String::from_utf8_lossy(&content.1).into_owned();
    if !text.contains(CT_PRESENTATION) {
        return Err(DeckError::Render {
            reason: "the package does not declare a presentation main part".to_owned(),
        });
    }
    content.1 = text.replace(CT_PRESENTATION, CT_TEMPLATE).into_bytes();
    let refs: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|(name, data)| (name.as_str(), data.as_slice()))
        .collect();
    zip_parts(&refs)
}

/// Write a theme profile as an Office `.thmx` theme package.
///
/// `None` packages the conveyor default theme. The package carries `[Content_Types].xml`,
/// `_rels/.rels` and `theme/theme1.xml`, deterministic and timestamp-free like every package
/// this crate writes.
pub fn to_thmx(theme: Option<&Theme>) -> Result<Vec<u8>, DeckError> {
    theme::thmx_package(theme)
}

/// Render `deck` as one PDF, one page per slide, through `crates/render`.
///
/// The PDF and the PNGs come from the same SVG layout pass, which is why they cannot disagree
/// about the text (ADR 0007 §7). Image paths resolve against `base`, exactly as in
/// [`to_pptx_in`].
pub fn to_pdf(deck: &Deck, base: &Path) -> Result<Vec<u8>, DeckError> {
    let prepared = prepare(deck, base)?;
    render_pdf(deck, &prepared)
}

/// Render `deck` as one PDF, refusing the same sidecar notes a full validation would.
///
/// PDF pages are pictures of the slide face, so speaker notes are not drawn; `notes` is
/// validated (keys, layout, paragraph length) so a deck refused from one format is refused from
/// every format.
pub fn to_pdf_with_notes(
    deck: &Deck,
    base: &Path,
    notes: &DeckNotes,
) -> Result<Vec<u8>, DeckError> {
    let prepared = prepare_with_notes(deck, base, notes)?;
    render_pdf(deck, &prepared)
}

/// The SVG → PDF pass shared by [`to_pdf`] and [`to_pdf_with_notes`].
fn render_pdf(deck: &Deck, prepared: &[Option<PreparedImage>]) -> Result<Vec<u8>, DeckError> {
    let images = media(prepared);
    let pages = svg::slides(deck, &images);
    let refs: Vec<&[u8]> = pages.iter().map(|page| page.as_bytes()).collect();
    conveyor_render::pdf_from_svgs(&refs).map_err(|error| DeckError::Render {
        reason: error.to_string(),
    })
}

/// Render `deck` as one PNG per slide, in presentation order.
pub fn to_pngs(deck: &Deck, base: &Path) -> Result<Vec<Vec<u8>>, DeckError> {
    let prepared = prepare(deck, base)?;
    let images = media(&prepared);
    svg::slides(deck, &images)
        .into_iter()
        .map(|page| {
            conveyor_render::svg_to_png(page.as_bytes()).map_err(|error| DeckError::Render {
                reason: error.to_string(),
            })
        })
        .collect()
}

/// Write `parts` — names and stored bytes, in the given order — as one deterministic ZIP.
///
/// This is the same stored-ZIP writer [`to_pptx_in`] emits, exposed so a caller that has several
/// artefacts of one deck (the PNG-per-slide form) packages them without a second writer and
/// without a second determinism contract. A part that does not fit ZIP32 is refused by name.
pub fn zip_parts(parts: &[(&str, &[u8])]) -> Result<Vec<u8>, DeckError> {
    conveyor_zipstore::archive(parts).map_err(|part| DeckError::PackageTooLarge { part })
}

/// The prepared images as `(media type, bytes)` — the shape the SVG layout embeds as a data URI.
fn media(prepared: &[Option<PreparedImage>]) -> Vec<Option<(String, Vec<u8>)>> {
    prepared
        .iter()
        .map(|image| {
            image
                .as_ref()
                .map(|image| (format!("image/{}", image.extension), image.bytes.clone()))
        })
        .collect()
}

/// Check every refusal without writing a package.
///
/// `base` is the directory relative image paths are resolved against, exactly as in
/// [`to_pptx_in`].
pub fn validate(deck: &Deck, base: &Path) -> Result<(), DeckError> {
    prepare(deck, base).map(|_| ())
}

/// Validate the whole deck, including sidecar notes, without writing a package.
pub fn validate_with_notes(deck: &Deck, base: &Path, notes: &DeckNotes) -> Result<(), DeckError> {
    prepare_with_notes(deck, base, notes).map(|_| ())
}

/// Validate the whole deck and load every image once, so [`to_pptx_in`] neither reads a file
/// twice nor can disagree with [`validate`] about what is acceptable.
fn prepare(deck: &Deck, base: &Path) -> Result<Vec<Option<PreparedImage>>, DeckError> {
    prepare_with_notes(deck, base, &DeckNotes::default())
}

/// [`prepare`] with the sidecar speaker notes checked alongside the deck.
fn prepare_with_notes(
    deck: &Deck,
    base: &Path,
    notes: &DeckNotes,
) -> Result<Vec<Option<PreparedImage>>, DeckError> {
    if deck.slides.is_empty() {
        return Err(DeckError::EmptyDeck);
    }
    if deck.slides.len() > MAX_SLIDES {
        return Err(DeckError::TooManySlides {
            count: deck.slides.len(),
        });
    }
    check_display_text("deck field `title`".to_string(), &deck.title)?;
    // The animation and sidecar checks run before any image IO, so a refusal never depends on
    // the base directory's contents.
    check_animation(deck)?;
    check_notes(deck, notes)?;
    if let Some(theme) = deck.theme() {
        theme.validate().map_err(|issue| DeckError::InvalidTheme {
            field: issue.field,
            reason: issue.reason,
        })?;
    }

    let mut images = Vec::with_capacity(deck.slides.len());
    for (index, slide) in deck.slides.iter().enumerate() {
        let number = index + 1;
        let mut image = None;
        match slide {
            Slide::Title { title, subtitle } => {
                check_slide_display_text(number, "title", title)?;
                if let Some(subtitle) = subtitle {
                    check_slide_display_text(number, "subtitle", subtitle)?;
                }
            }
            Slide::Bullets { title, bullets } => {
                if let Some(title) = title {
                    check_slide_display_text(number, "title", title)?;
                }
                if bullets.is_empty() {
                    return Err(DeckError::EmptyBullets {
                        slide: number,
                        field: "bullets".to_string(),
                    });
                }
                for (position, bullet) in bullets.iter().enumerate() {
                    check_slide_display_text(number, &format!("bullets[{position}]"), bullet)?;
                }
            }
            Slide::Image {
                title,
                image: path,
                caption,
            } => {
                if let Some(title) = title {
                    check_slide_display_text(number, "title", title)?;
                }
                if let Some(caption) = caption {
                    check_slide_display_text(number, "caption", caption)?;
                }
                if !path.starts_with("data:") {
                    check_slide_text(number, "image", path)?;
                }
                image = Some(load_image(number, "image", path, base)?);
            }
            Slide::Notes { title, notes } => {
                check_slide_display_text(number, "title", title)?;
                for (position, note) in notes.iter().enumerate() {
                    check_slide_display_text(number, &format!("notes[{position}]"), note)?;
                }
            }
        }
        images.push(image);
    }
    // The PDF/PNG layout must be able to place every slide's text without dropping or clipping
    // it, and the PPTX writer consumes the same model. A slide that cannot fit is refused here,
    // before any writer runs, so every format agrees.
    crate::svg::check_layout(deck)?;
    Ok(images)
}

/// Check every sidecar notes refusal without writing anything.
///
/// Keys are canonical `slide_<n>` within the deck; a `notes` slide refuses a sidecar entry
/// because it already carries its notes inline; every paragraph obeys [`MAX_TEXT_CHARS`].
pub fn check_notes(deck: &Deck, notes: &DeckNotes) -> Result<(), DeckError> {
    let slides = deck.slides.len();
    for (key, paragraphs) in &notes.notes {
        let number = match AnimationMetadata::parse_slide_key(key) {
            Some(number) if number <= slides => number,
            _ => {
                return Err(DeckError::NotesSlideKey {
                    key: key.clone(),
                    slides,
                });
            }
        };
        if matches!(deck.slides[number - 1], Slide::Notes { .. }) {
            return Err(DeckError::NotesDuplicate { slide: number });
        }
        for (position, paragraph) in paragraphs.iter().enumerate() {
            check_slide_text(number, &format!("notes[{position}]"), paragraph)?;
        }
    }
    Ok(())
}

/// Check every animation and transition refusal without writing anything.
///
/// [`validate`] and every writer reach this through [`prepare`], so the model cannot disagree
/// with what it emits. Keys are canonical `slide_<n>` (1-based, no leading zeros); a refusal
/// names its stable [`DeckError::code`].
pub fn check_animation(deck: &Deck) -> Result<(), DeckError> {
    let slides = deck.slides.len();
    for (key, entries) in &deck.animation.animations {
        let number = canonical_slide(key, slides)?;
        let slide = &deck.slides[number - 1];
        if entries.len() > MAX_ANIMATIONS_PER_SLIDE {
            return Err(DeckError::AnimationTooMany {
                slide: number,
                count: entries.len(),
            });
        }
        check_entries(number, slide, entries)?;
    }
    for (key, transition) in &deck.animation.transitions {
        let number = canonical_slide(key, slides)?;
        check_transition(number, transition)?;
    }
    Ok(())
}

/// Resolve one `slide_<n>` key against the deck's slide count.
fn canonical_slide(key: &str, slides: usize) -> Result<usize, DeckError> {
    match AnimationMetadata::parse_slide_key(key) {
        Some(number) if number <= slides => Ok(number),
        _ => Err(DeckError::AnimationSlideKey {
            key: key.to_string(),
            slides,
        }),
    }
}

/// Check one slide's ordered entrance animations, including its click-group timelines.
fn check_entries(
    slide_number: usize,
    slide: &Slide,
    entries: &[AnimationEntry],
) -> Result<(), DeckError> {
    let starts = entry_starts(entries);
    let mut previous_order = None;
    for (index, entry) in entries.iter().enumerate() {
        if index == 0 && entry.trigger != AnimationTrigger::OnClick {
            return Err(DeckError::AnimationFirstTrigger {
                slide: slide_number,
                trigger: entry.trigger,
            });
        }
        if !slide.shape_roles().contains(&entry.shape) {
            return Err(DeckError::AnimationRoleNotCarried {
                slide: slide_number,
                role: entry.shape,
            });
        }
        if !slide.has_shape(entry.shape) {
            return Err(DeckError::AnimationRoleAbsent {
                slide: slide_number,
                role: entry.shape,
            });
        }
        if let Some(previous) = previous_order
            && entry.order <= previous
        {
            return Err(DeckError::AnimationOrder {
                slide: slide_number,
                order: entry.order,
                previous,
            });
        }
        previous_order = Some(entry.order);
        if entry.duration_ms == 0 || entry.duration_ms > MAX_ANIMATION_DURATION_MS {
            return Err(DeckError::AnimationDuration {
                slide: slide_number,
                shape: entry.shape,
                duration_ms: entry.duration_ms,
            });
        }
        match entry.effect {
            EntranceEffect::Appear | EntranceEffect::Fade => {
                if let Some(direction) = entry.direction {
                    return Err(DeckError::AnimationDirection {
                        slide: slide_number,
                        effect: entry.effect,
                        direction,
                    });
                }
            }
            EntranceEffect::Rise => {
                if let Some(direction) = entry
                    .direction
                    .filter(|direction| *direction != Direction::Up)
                {
                    return Err(DeckError::AnimationDirection {
                        slide: slide_number,
                        effect: entry.effect,
                        direction,
                    });
                }
            }
            EntranceEffect::Wipe | EntranceEffect::Mask => {}
        }
        let end = starts[index].saturating_add(entry.duration_ms);
        if end > MAX_ANIMATION_TIMELINE_MS {
            return Err(DeckError::AnimationTimeline {
                slide: slide_number,
                timeline_ms: end,
            });
        }
    }
    Ok(())
}

/// Check one slide's transition.
fn check_transition(slide_number: usize, transition: &Transition) -> Result<(), DeckError> {
    let over_cap = transition.duration_ms > MAX_TRANSITION_DURATION_MS;
    let cut_not_instant = transition.kind == TransitionType::Cut && transition.duration_ms != 0;
    if over_cap || cut_not_instant {
        return Err(DeckError::TransitionDuration {
            slide: slide_number,
            duration_ms: transition.duration_ms,
        });
    }
    let directionless = matches!(
        transition.kind,
        TransitionType::Cut | TransitionType::Fade | TransitionType::Dissolve
    );
    if directionless && let Some(direction) = transition.direction {
        return Err(DeckError::TransitionDirection {
            slide: slide_number,
            kind: transition.kind,
            direction,
        });
    }
    Ok(())
}

/// The start and end of every entry, in array order, with the documented trigger arithmetic.
///
/// An on-click entry starts at its delay and opens a new click group; a with-previous entry
/// starts with the previous entry's start; an after-previous entry starts at the previous
/// entry's end. Saturating arithmetic keeps an absurd delay a refusal, never an overflow.
pub(crate) fn entry_starts(entries: &[AnimationEntry]) -> Vec<u32> {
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

/// Whether `character` is part of XML 1.0's `Char` production.
///
/// Anything outside it (the C0 controls other than tab/LF/CR, `U+FFFE`, `U+FFFF`, …) cannot be
/// carried by an XML encoder at all, so a deck containing one would produce invalid SVG/OOXML.
pub(crate) fn is_xml_char(character: char) -> bool {
    matches!(character, '\t' | '\n' | '\r')
        || ('\u{20}'..='\u{D7FF}').contains(&character)
        || ('\u{E000}'..='\u{FFFD}').contains(&character)
        || ('\u{10000}'..='\u{10FFFF}').contains(&character)
}

/// Refuse a text value over [`MAX_TEXT_CHARS`] characters or carrying an XML-invalid character.
fn check_text(location: String, value: &str) -> Result<(), DeckError> {
    let chars = value.chars().count();
    if chars > MAX_TEXT_CHARS {
        return Err(DeckError::TextTooLong { location, chars });
    }
    if let Some(character) = value.chars().find(|character| !is_xml_char(*character)) {
        return Err(DeckError::TextControlCharacter {
            location,
            codepoint: character as u32,
        });
    }
    Ok(())
}

/// [`check_text`] plus embedded-face coverage for text a slide or the PDF/PNG layout draws.
fn check_display_text(location: String, value: &str) -> Result<(), DeckError> {
    check_text(location.clone(), value)?;
    if let Some(character) = conveyor_render::first_missing_glyph(value) {
        return Err(DeckError::MissingGlyph {
            location,
            character,
        });
    }
    Ok(())
}

/// [`check_text`] with the slide number and field already formatted.
fn check_slide_text(slide: usize, field: &str, value: &str) -> Result<(), DeckError> {
    check_text(format!("slide {slide} field `{field}`"), value)
}

/// [`check_display_text`] with the slide number and field already formatted.
fn check_slide_display_text(slide: usize, field: &str, value: &str) -> Result<(), DeckError> {
    check_display_text(format!("slide {slide} field `{field}`"), value)
}

/// Resolve and read one image, refusing what the v1 template set cannot carry.
///
/// A `data:image/png;base64,…` or `data:image/jpeg;base64,…` URI is decoded in memory, so a
/// caller holding a tenant document's bytes needs no file on disk; any other value is a path
/// resolved under `base` with the lexical escape rule.
fn load_image(
    slide: usize,
    field: &str,
    path: &str,
    base: &Path,
) -> Result<PreparedImage, DeckError> {
    if path.trim().is_empty() {
        return Err(DeckError::ImageMissing {
            slide,
            field: field.to_string(),
            path: path.to_string(),
        });
    }
    let bytes = if path.starts_with("data:") {
        decode_image_data_uri(path).map_err(|reason| DeckError::ImageUnreadable {
            slide,
            field: field.to_string(),
            path: error_path(path),
            reason: reason.to_string(),
        })?
    } else {
        if escapes(path) {
            return Err(DeckError::ImageEscapesBase {
                slide,
                field: field.to_string(),
                path: path.to_string(),
            });
        }
        match fs::read(base.join(path)) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err(DeckError::ImageMissing {
                    slide,
                    field: field.to_string(),
                    path: path.to_string(),
                });
            }
            Err(error) => {
                return Err(DeckError::ImageUnreadable {
                    slide,
                    field: field.to_string(),
                    path: path.to_string(),
                    reason: error.to_string(),
                });
            }
        }
    };
    match image_extension(&bytes) {
        Some(extension) => {
            let (width, height) = image_dimensions(&bytes, extension);
            Ok(PreparedImage {
                bytes,
                extension,
                width,
                height,
            })
        }
        None => Err(DeckError::ImageUnsupported {
            slide,
            field: field.to_string(),
            path: error_path(path),
            detected: detected_format(&bytes),
        }),
    }
}

/// A short label for a refusal's `path` field when the value is an inline data URI.
fn error_path(path: &str) -> String {
    if path.starts_with("data:") && path.chars().count() > 120 {
        let mut label: String = path.chars().take(120).collect();
        label.push('…');
        label
    } else {
        path.to_string()
    }
}

/// Decode an inline `data:image/png;base64,…` / `data:image/jpeg;base64,…` image URI.
///
/// Only the two formats the template set carries are accepted, and the payload is strict
/// standard padded base64 — no URL alphabet and no missing padding. Public so a composing
/// action (`decks.animate`) resolves an image slide's data URI through the same rule the deck
/// model validates.
pub fn decode_image_data_uri(uri: &str) -> Result<Vec<u8>, &'static str> {
    let Some((header, payload)) = uri.split_once(',') else {
        return Err("the data URI has no `;base64,` payload");
    };
    let mime = header
        .strip_prefix("data:")
        .and_then(|meta| meta.strip_suffix(";base64"))
        .ok_or(
            "an image data URI must be `data:image/png;base64,…` or `data:image/jpeg;base64,…`",
        )?;
    if !matches!(mime, "image/png" | "image/jpeg") {
        return Err("an image data URI must declare image/png or image/jpeg");
    }
    decode_base64(payload).ok_or("the data URI payload is not standard padded base64")
}

/// Standard-alphabet, padded base64 decoding; `None` on any malformed input.
fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Some(Vec::new());
    }
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let chunks = bytes.len() / 4;
    let mut out = Vec::with_capacity(chunks * 3);
    for (index, chunk) in bytes.chunks(4).enumerate() {
        let last = index + 1 == chunks;
        let mut values = [0u8; 4];
        let mut padding = 0usize;
        for (slot, &byte) in chunk.iter().enumerate() {
            if byte == b'=' {
                if !last || slot < 2 {
                    return None;
                }
                padding += 1;
            } else if padding > 0 {
                return None;
            } else {
                values[slot] = match byte {
                    b'A'..=b'Z' => byte - b'A',
                    b'a'..=b'z' => byte - b'a' + 26,
                    b'0'..=b'9' => byte - b'0' + 52,
                    b'+' => 62,
                    b'/' => 63,
                    _ => return None,
                };
            }
        }
        if padding > 2 {
            return None;
        }
        let triple = (u32::from(values[0]) << 18)
            | (u32::from(values[1]) << 12)
            | (u32::from(values[2]) << 6)
            | u32::from(values[3]);
        out.push((triple >> 16) as u8);
        if padding < 2 {
            out.push((triple >> 8) as u8);
        }
        if padding < 1 {
            out.push(triple as u8);
        }
    }
    Some(out)
}

/// The lexical `../`-and-absolute rule. Both separators are checked: a path is refused if it
/// would escape on any platform this service may run on, not only on the one reading it now.
fn escapes(path: &str) -> bool {
    if path.starts_with('/') || path.starts_with('\\') {
        return true;
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return true; // a Windows drive prefix
    }
    path.split(['/', '\\']).any(|segment| segment == "..")
}

/// Read a PNG's or JPEG's pixel dimensions from its header; `None` when the bytes are truncated
/// or use a shape this small reader does not parse.
fn image_dimensions(bytes: &[u8], extension: &str) -> (Option<u32>, Option<u32>) {
    let found = match extension {
        "png" => png_dimensions(bytes),
        "jpeg" => jpeg_dimensions(bytes),
        _ => None,
    };
    match found {
        Some((width, height)) => (Some(width), Some(height)),
        None => (None, None),
    }
}

/// PNG: the `IHDR` chunk's big-endian width and height.
fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    (width > 0 && height > 0).then_some((width, height))
}

/// JPEG: the first start-of-frame segment's height and width.
fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2usize;
    while at + 1 < bytes.len() {
        if bytes[at] != 0xFF {
            return None;
        }
        while at < bytes.len() && bytes[at] == 0xFF {
            at += 1;
        }
        if at >= bytes.len() {
            return None;
        }
        let marker = bytes[at];
        at += 1;
        match marker {
            0xD9 | 0xDA => return None,
            0x01 | 0xD0..=0xD7 => continue,
            _ => {}
        }
        if at + 2 > bytes.len() {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([bytes[at], bytes[at + 1]]));
        if length < 2 || at + length > bytes.len() {
            return None;
        }
        if matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        ) {
            if length < 7 {
                return None;
            }
            let height = u32::from(u16::from_be_bytes([bytes[at + 3], bytes[at + 4]]));
            let width = u32::from(u16::from_be_bytes([bytes[at + 5], bytes[at + 6]]));
            return (width > 0 && height > 0).then_some((width, height));
        }
        at += length;
    }
    None
}

/// The media extension for bytes the template set accepts, sniffed from the file's magic.
fn image_extension(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some("png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpeg")
    } else {
        None
    }
}

/// A human-readable label for a refused file, so the message names what it actually found.
fn detected_format(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        "a GIF"
    } else if bytes.starts_with(b"BM") {
        "a BMP"
    } else if bytes.starts_with(b"%PDF") {
        "a PDF"
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP" {
        "a WebP"
    } else if bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .is_some_and(|start| {
            bytes[start..].starts_with(b"<svg") || bytes[start..].starts_with(b"<?xml")
        })
    {
        "an SVG"
    } else {
        "an unrecognised format"
    }
}

// ── sidecar notes parts ─────────────────────────────────────────────────────────────────────

/// The notes content type an OOXML package declares for a notes slide part.
const CT_NOTES_SLIDE: &str =
    "application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml";
/// The notes-slide relationship type a slide part declares.
const REL_NOTES_SLIDE: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide";
/// The slide relationship type a notes part declares back to its slide.
const REL_SLIDE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide";

/// Add a notes part (and its slide relationship and content-type override) for every slide
/// carrying sidecar notes, then rewrite the deterministic stored ZIP.
///
/// The notes parts are numbered after any `notes` layout slide's own part, so a deck may carry
/// both. Every emitted XML string is fixed, so the output stays a pure function of its input.
fn attach_notes(deck: &Deck, package: &[u8], notes: &DeckNotes) -> Result<Vec<u8>, DeckError> {
    let mut parts = zip_entries(package)?;
    let mut notes_count = deck
        .slides
        .iter()
        .filter(|slide| matches!(slide, Slide::Notes { .. }))
        .count();
    let mut extra_parts: Vec<(String, Vec<u8>)> = Vec::new();
    let mut content_types = String::new();

    for (index, slide) in deck.slides.iter().enumerate() {
        let number = index + 1;
        let Some(paragraphs) = notes.notes_for(number) else {
            continue;
        };
        if paragraphs.is_empty() || matches!(slide, Slide::Notes { .. }) {
            continue;
        }
        notes_count += 1;
        let notes_number = notes_count;

        let rels_name = format!("ppt/slides/_rels/slide{number}.xml.rels");
        let Some(rels_part) = parts.iter_mut().find(|(name, _)| name == &rels_name) else {
            return Err(DeckError::Render {
                reason: format!("the package has no relationships part for slide {number}"),
            });
        };
        let rels = String::from_utf8_lossy(&rels_part.1).into_owned();
        let relationship_id = format!("rId{}", next_relationship_id(&rels));
        let target = format!("../notesSlides/notesSlide{notes_number}.xml");
        let relationship = format!(
            "<Relationship Id=\"{relationship_id}\" Type=\"{REL_NOTES_SLIDE}\" \
             Target=\"{target}\"/>"
        );
        let Some(at) = rels.rfind("</Relationships>") else {
            return Err(DeckError::Render {
                reason: format!("slide {number}'s relationships part has no closing element"),
            });
        };
        let mut updated = rels;
        updated.insert_str(at, &relationship);
        rels_part.1 = updated.into_bytes();

        content_types.push_str(&format!(
            "<Override PartName=\"/ppt/notesSlides/notesSlide{notes_number}.xml\" \
             ContentType=\"{CT_NOTES_SLIDE}\"/>"
        ));
        extra_parts.push((
            format!("ppt/notesSlides/notesSlide{notes_number}.xml"),
            notes_slide_xml(paragraphs, deck.theme()).into_bytes(),
        ));
        extra_parts.push((
            format!("ppt/notesSlides/_rels/notesSlide{notes_number}.xml.rels"),
            format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
                 <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
                 <Relationship Id=\"rId1\" Type=\"{REL_SLIDE}\" Target=\"../slides/slide{number}.xml\"/>\
                 </Relationships>"
            )
            .into_bytes(),
        ));
    }

    if extra_parts.is_empty() {
        return Ok(package.to_vec());
    }

    let Some(content_part) = parts
        .iter_mut()
        .find(|(name, _)| name == "[Content_Types].xml")
    else {
        return Err(DeckError::Render {
            reason: "the package has no content types part".to_owned(),
        });
    };
    let content = String::from_utf8_lossy(&content_part.1).into_owned();
    let Some(at) = content.rfind("</Types>") else {
        return Err(DeckError::Render {
            reason: "the content types part has no closing element".to_owned(),
        });
    };
    let mut updated = content;
    updated.insert_str(at, &content_types);
    content_part.1 = updated.into_bytes();

    parts.extend(extra_parts);
    let refs: Vec<(&str, &[u8])> = parts
        .iter()
        .map(|(name, data)| (name.as_str(), data.as_slice()))
        .collect();
    zip_parts(&refs)
}

/// The next free `rIdN` in a relationships part: one past the largest numeric id present.
fn next_relationship_id(relationships: &str) -> usize {
    let mut largest = 0usize;
    let mut rest = relationships;
    while let Some(at) = rest.find("Id=\"rId") {
        let after = &rest[at + "Id=\"rId".len()..];
        let digits: String = after
            .chars()
            .take_while(|character| character.is_ascii_digit())
            .collect();
        if let Ok(value) = digits.parse::<usize>()
            && value > largest
        {
            largest = value;
        }
        rest = after;
    }
    largest + 1
}

/// The notes slide part for one slide, in the same shape `ooxml::notes_slide` writes.
fn notes_slide_xml(paragraphs: &[String], theme: Option<&Theme>) -> String {
    let resolved = theme.and_then(|theme| theme.resolved().ok());
    let mut body = String::new();
    for paragraph in paragraphs {
        let run_props = match &resolved {
            Some(resolved) => format!(
                "<a:rPr lang=\"en-US\" sz=\"1400\" b=\"0\" dirty=\"0\"><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill><a:latin typeface=\"{}\"/></a:rPr>",
                resolved.muted,
                escape_xml(&resolved.font_family)
            ),
            None => "<a:rPr lang=\"en-US\" sz=\"1400\" b=\"0\" dirty=\"0\"/>".to_owned(),
        };
        body.push_str(&format!(
            "<a:p><a:pPr algn=\"l\"/><a:r>{run_props}<a:t xml:space=\"preserve\">{}</a:t></a:r></a:p>",
            escape_xml(paragraph)
        ));
    }
    if body.is_empty() {
        body.push_str("<a:p/>");
    }
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <p:notes xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
         xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
         xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
         <p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\
         <p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/>\
         <a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>\
         <p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Notes Placeholder 1\"/>\
         <p:cNvSpPr><a:spLocks noGrp=\"1\"/></p:cNvSpPr>\
         <p:nvPr><p:ph type=\"body\" idx=\"1\"/></p:nvPr></p:nvSpPr>\
         <p:spPr><a:xfrm><a:off x=\"685800\" y=\"685800\"/><a:ext cx=\"5486400\" cy=\"7772400\"/></a:xfrm>\
         <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr>\
         <p:txBody><a:bodyPr/><a:lstStyle/>{body}</p:txBody></p:sp></p:spTree></p:cSld>\
         <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:notes>"
    )
}

fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other if is_xml_char(other) => out.push(other),
            // Validation refuses XML-invalid characters; a defensive writer never emits one.
            _ => {}
        }
    }
    out
}

/// Read a stored ZIP's local entries, in order. The deck package is written by
/// `conveyor_zipstore`, so local headers carry the sizes and no data descriptor intervenes.
fn zip_entries(archive: &[u8]) -> Result<Vec<(String, Vec<u8>)>, DeckError> {
    const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
    let u16_at = |at: usize| u16::from_le_bytes([archive[at], archive[at + 1]]);
    let u32_at = |at: usize| {
        u32::from_le_bytes([
            archive[at],
            archive[at + 1],
            archive[at + 2],
            archive[at + 3],
        ])
    };
    let mut out = Vec::new();
    let mut at = 0usize;
    while at + 30 <= archive.len() && u32_at(at) == LOCAL_FILE_HEADER_SIGNATURE {
        let size = u32_at(at + 18) as usize;
        let name_len = usize::from(u16_at(at + 26));
        let extra = usize::from(u16_at(at + 28));
        let name_at = at + 30;
        let data_at = name_at + name_len + extra;
        if data_at + size > archive.len() {
            return Err(DeckError::Render {
                reason: "the deck package is truncated".to_owned(),
            });
        }
        let name = String::from_utf8_lossy(&archive[name_at..name_at + name_len]).into_owned();
        out.push((name, archive[data_at..data_at + size].to_vec()));
        at = data_at + size;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title_slide() -> Slide {
        Slide::Title {
            title: "Title".to_string(),
            subtitle: None,
        }
    }

    #[test]
    fn the_four_layouts_round_trip_through_json() {
        let json = r#"{"title":"D","slides":[
            {"layout":"title","title":"T","subtitle":"S"},
            {"layout":"bullets","title":null,"bullets":["b"]},
            {"layout":"image","title":null,"image":"i.png","caption":null},
            {"layout":"notes","title":"N","notes":["n"]}
        ]}"#;
        let deck: Deck = serde_json::from_str(json).expect("the documented shape deserializes");
        assert_eq!(deck.slides.len(), 4);
    }

    #[test]
    fn a_bullet_list_of_one_empty_string_is_allowed() {
        // "Empty" means no bullets at all; a deliberately blank bullet is text the author chose.
        let deck = Deck {
            title: "D".to_string(),
            slides: vec![Slide::Bullets {
                title: None,
                bullets: vec![String::new()],
            }],
            animation: AnimationMetadata::default(),
        };
        assert!(validate(&deck, Path::new(".")).is_ok());
    }

    #[test]
    fn the_limit_is_one_hundred_and_one_thousand() {
        let too_many = Deck {
            title: "D".to_string(),
            slides: (0..=MAX_SLIDES).map(|_| title_slide()).collect(),
            animation: AnimationMetadata::default(),
        };
        assert_eq!(
            validate(&too_many, Path::new(".")).unwrap_err().code(),
            "too_many_slides"
        );

        let exact = Deck {
            title: "T".repeat(MAX_TEXT_CHARS),
            slides: vec![title_slide()],
            animation: AnimationMetadata::default(),
        };
        assert!(validate(&exact, Path::new(".")).is_ok());
    }

    #[test]
    fn escape_detection_covers_absolute_and_parent_segments() {
        for path in [
            "../x.png",
            "a/../../x.png",
            "/etc/passwd",
            "\\x.png",
            "C:/x.png",
        ] {
            assert!(escapes(path), "{path} must be refused");
        }
        for path in ["x.png", "media/x.png", "./x.png", "a..b/x.png"] {
            assert!(!escapes(path), "{path} must be allowed");
        }
    }

    #[test]
    fn image_magic_is_read_rather_than_the_extension() {
        assert_eq!(
            image_extension(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0]),
            Some("png")
        );
        assert_eq!(image_extension(&[0xff, 0xd8, 0xff, 0xe0]), Some("jpeg"));
        assert_eq!(image_extension(b"GIF89a...."), None);
        assert_eq!(detected_format(b"GIF89a...."), "a GIF");
    }

    /// A valid 1x1 PNG, base64 (the fixture the other tests in the workspace share).
    const PNG_1X1_BASE64: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

    fn image_data_uri() -> String {
        format!("data:image/png;base64,{PNG_1X1_BASE64}")
    }

    #[test]
    fn xml_invalid_control_characters_are_refused_before_any_writer() {
        let deck = Deck {
            title: "Bad\u{1}title".to_string(),
            slides: vec![title_slide()],
            animation: AnimationMetadata::default(),
        };
        let error = validate(&deck, Path::new(".")).expect_err("U+0001 is not valid XML");
        assert_eq!(error.code(), "text_control_character");
        assert_eq!(error.code(), to_pptx(&deck).unwrap_err().code());
    }

    #[test]
    fn characters_the_embedded_face_cannot_draw_are_refused() {
        let deck = Deck {
            title: "Deck".to_string(),
            slides: vec![Slide::Title {
                title: "漢字".to_string(),
                subtitle: None,
            }],
            animation: AnimationMetadata::default(),
        };
        let error = validate(&deck, Path::new(".")).expect_err("DejaVu Sans has no CJK glyph");
        assert_eq!(error.code(), "missing_glyph");
        assert!(matches!(
            error,
            DeckError::MissingGlyph {
                character: '漢',
                ..
            }
        ));
    }

    #[test]
    fn overflowing_slides_are_refused_by_validation_and_every_writer() {
        let deck = Deck {
            title: "Overflow".to_string(),
            slides: vec![Slide::Bullets {
                title: None,
                bullets: (0..400).map(|index| format!("bullet {index}")).collect(),
            }],
            animation: AnimationMetadata::default(),
        };
        let error = validate(&deck, Path::new(".")).expect_err("400 bullets cannot fit");
        assert_eq!(error.code(), "layout_overflow");
        assert_eq!(to_pptx(&deck).unwrap_err().code(), "layout_overflow");
        assert_eq!(
            to_pdf(&deck, Path::new(".")).unwrap_err().code(),
            "layout_overflow"
        );
        assert_eq!(
            to_pngs(&deck, Path::new(".")).unwrap_err().code(),
            "layout_overflow"
        );
    }

    #[test]
    fn image_dimensions_are_read_from_header_bytes() {
        let png = [
            0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13, b'I', b'H', b'D', b'R', 0,
            0, 0, 4, 0, 0, 0, 2,
        ];
        assert_eq!(png_dimensions(&png), Some((4, 2)));
        let mut jpeg = vec![
            0xff, 0xd8, 0xff, 0xe0, 0x00, 0x04, 0x00, 0x00, 0xff, 0xc0, 0x00, 0x11, 0x08, 0x00,
            0x02, 0x00, 0x04,
        ];
        jpeg.resize(27, 0);
        assert_eq!(jpeg_dimensions(&jpeg), Some((4, 2)));
    }

    #[test]
    fn sidecar_notes_refuse_bad_keys_and_notes_slides() {
        let deck = Deck {
            title: "Notes".to_string(),
            slides: vec![
                Slide::Image {
                    title: None,
                    image: image_data_uri(),
                    caption: None,
                },
                Slide::Notes {
                    title: "Inline".to_string(),
                    notes: vec!["Inline note".to_string()],
                },
            ],
            animation: AnimationMetadata::default(),
        };
        let mut bad_key = DeckNotes::default();
        bad_key
            .notes
            .insert("slide_0".to_string(), vec!["x".to_string()]);
        assert_eq!(
            check_notes(&deck, &bad_key).unwrap_err().code(),
            "notes_slide_key"
        );

        let mut duplicate = DeckNotes::default();
        duplicate.insert(2, vec!["x".to_string()]);
        assert_eq!(
            check_notes(&deck, &duplicate).unwrap_err().code(),
            "notes_duplicate"
        );

        let mut ok = DeckNotes::default();
        ok.insert(1, vec!["Image note".to_string()]);
        assert!(check_notes(&deck, &ok).is_ok());
    }
}
