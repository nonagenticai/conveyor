#![forbid(unsafe_code)]
//! M5V W1 — the timeline document: `studio.timeline/1` and its two W1 actions.
//!
//! The edit is one `document` row (`kind = 'document'`, `category = 'timeline'`) whose body is
//! the canonical JSON of [`TimelineBody`] and whose revision history is the document revision
//! writer's (§3.2–§3.4 of `docs/plans/merqi/M5V/video-editor-design.md`). The body is stored as
//! [`conveyor_domain::compare::canonical_json`] text, so `content_hash` is stable and a later
//! patch diff is exact; `document.version` is the revision seq.
//!
//! [`TimelineBody::validate`] is the structural half of §4.6: ids unique, non-negative starts,
//! track order, single-clip-track overlap, transition/fade bounds, keyframe paths, cue order and
//! the derived duration floor. The media-resolvable half (every `media_document_id` is an active
//! tenant document whose hash equals `media_hash`) belongs to the write path of W2/W3, because
//! W1 has no action that can put a clip into the body.
//!
//! W1 actions: `studio.timeline_create` and `studio.timeline_get`. Patches, revisions and revert
//! are W2 and are deliberately absent.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::compare::{canonical_json, content_hash};
use conveyor_store as store;
use conveyor_store::document::{DocumentFilter, DocumentPage, DocumentRecord, NewDocument};

use schemars::JsonSchema;

use crate::control::store_error;
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::project::ProjectSettings;

/// The one timebase every timeline uses (§4.1): exact for 24, 25, 30, 50, 60 and 30000/1001 fps.
pub const TICKS_PER_SECOND: u32 = 90000;

/// The timeline body's schema discriminator.
pub const TIMELINE_SCHEMA: &str = "studio.timeline/1";

/// The `document.category` of a timeline row.
pub const TIMELINE_CATEGORY: &str = "timeline";

/// The track preset a `studio.timeline_create` call may name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TimelinePreset {
    /// The five empty default tracks: video, overlay, audio, music, caption (§4.2).
    #[default]
    Standard,
    /// No tracks; the editor adds them.
    Empty,
}

/// One integer timebase (§4.1).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Timebase {
    /// Ticks per second; always [`TICKS_PER_SECOND`].
    pub ticks_per_second: u32,
    /// The frame rate as an exact rational `[num, den]` (e.g. `[30000, 1001]`).
    pub frame_rate: [u32; 2],
    /// The audio sample rate in hertz.
    pub sample_rate: u32,
}

/// A track's composition rule (§4.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    /// Base picture; one clip visible at a time.
    Video,
    /// Composited above video; overlap allowed.
    Overlay,
    /// Narration/VO.
    Audio,
    /// Music beds.
    Music,
    /// A cue list.
    Caption,
}

/// A rational speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Speed {
    /// Numerator; positive.
    pub num: u32,
    /// Denominator; positive.
    pub den: u32,
}

/// How the source aspect maps into the project frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// Whole source visible.
    Contain,
    /// Fill the frame, cropping the overflow.
    Cover,
    /// Stretch to the frame.
    Stretch,
    /// No mapping (stills and title cards positioned by `transform`).
    None,
}

/// Normalised clip placement and scale (§4.3).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Transform {
    /// Horizontal offset, normalised to the frame.
    pub x: f64,
    /// Vertical offset, normalised to the frame.
    pub y: f64,
    /// Uniform scale.
    pub scale: f64,
    /// Rotation in degrees.
    pub rotation_deg: f64,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            rotation_deg: 0.0,
        }
    }
}

/// Visual/audio fade lengths.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fade {
    /// Fade-in length in ticks.
    pub in_ticks: u64,
    /// Fade-out length in ticks.
    pub out_ticks: u64,
}

/// A transition's shape (§4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    /// No transition.
    Cut,
    /// Cross-fade.
    Fade,
    /// Wipe.
    Wipe,
    /// Slide.
    Slide,
    /// Dip through black.
    DipToBlack,
}

/// Where a transition sits over the cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TransitionAlignment {
    /// Begin at the cut.
    Start,
    /// Centred on the cut.
    Center,
    /// End at the cut.
    End,
}

/// A transition on a clip edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    /// The transition's shape.
    pub kind: TransitionKind,
    /// Its length in ticks.
    pub duration_ticks: u64,
    /// Where it sits over the cut.
    pub alignment: TransitionAlignment,
}

/// A keyframe easing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Easing {
    /// Linear.
    Linear,
    /// Smooth in and out.
    EaseInOut,
}

/// One keyframe on a clip property (§4.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Keyframe {
    /// A dotted path inside the clip (`transform.scale`, `opacity`, `volume`, …).
    pub property: String,
    /// When it applies, in ticks from the clip's timeline start.
    pub at_ticks: u64,
    /// The property's value.
    pub value: f64,
    /// The interpolation into this keyframe.
    pub easing: Easing,
}

/// One closed clip effect (§4.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Effect {
    /// Colour grade.
    Grade {
        /// The LUT name (`neutral` for none).
        lut: String,
        /// Exposure adjustment.
        exposure: f64,
        /// Contrast multiplier.
        contrast: f64,
        /// Saturation multiplier.
        saturation: f64,
        /// Colour temperature adjustment.
        temperature: f64,
    },
    /// Ken Burns movement between two transform states.
    KenBurns {
        /// The start state.
        from: Transform,
        /// The end state.
        to: Transform,
    },
    /// A title card.
    Title {
        /// The title text.
        text: String,
        /// The font family.
        font: String,
        /// The text colour.
        colour: String,
    },
}

/// One clip (§4.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    /// Stable clip id (`clip_<uuid>`); a patch never renames it.
    pub id: String,
    /// The source media document.
    pub media_document_id: Uuid,
    /// The source bytes' sha256; a mismatch fails the render.
    pub media_hash: String,
    /// Trim start inside the source.
    pub source_in_ticks: u64,
    /// Trim end inside the source.
    pub source_out_ticks: u64,
    /// Timeline placement.
    pub start_ticks: u64,
    /// Rational speed; timeline duration is `(out - in) * den / num`.
    pub speed: Speed,
    /// Source-aspect mapping.
    pub fit: Fit,
    /// Normalised placement and scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<Transform>,
    /// Opacity, `0.0..=1.0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    /// Linear gain, `0.0..=2.0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,
    /// Fade lengths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Fade>,
    /// The transition entering this clip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_in: Option<Transition>,
    /// The transition leaving this clip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_out: Option<Transition>,
    /// Ducking source: the track that lowers this one while it has signal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duck_under: Option<String>,
    /// Ducking depth in dB (default −12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duck_db: Option<f64>,
    /// Ducking attack in ticks (default 200 ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duck_attack_ticks: Option<u64>,
    /// Ducking release in ticks (default 400 ms).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duck_release_ticks: Option<u64>,
    /// Closed effects.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Keyframes.
    #[serde(default)]
    pub keyframes: Vec<Keyframe>,
}

/// One cue's styling (§4.4).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CueStyle {
    /// The font family.
    pub font: String,
    /// The font size in points.
    pub size_pt: f64,
    /// The text colour.
    pub color: String,
    /// The background colour (with optional alpha).
    pub background: String,
    /// The safe-area position (`bottom`, …).
    pub position: String,
    /// The line-length cap.
    pub max_chars_per_line: u32,
}

/// One word's timing inside a cue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptionWord {
    /// The word.
    pub text: String,
    /// Its start.
    pub start_ticks: u64,
    /// Its end.
    pub end_ticks: u64,
}

/// One caption cue (§4.4).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Cue {
    /// Stable cue id (`cue_<uuid>`).
    pub id: String,
    /// Cue start.
    pub start_ticks: u64,
    /// Cue end.
    pub end_ticks: u64,
    /// The cue text.
    pub text: String,
    /// Optional word timing for karaoke burn-in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<CaptionWord>,
    /// The cue's styling.
    pub style: CueStyle,
}

/// One track (§4.2).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Track {
    /// Stable track id (`trk_<uuid>`).
    pub id: String,
    /// The track's composition rule.
    pub kind: TrackKind,
    /// Explicit order; lower renders below.
    pub index: u32,
    /// Display name.
    pub name: String,
    /// A locked track refuses patches that touch its clips.
    pub locked: bool,
    /// Muted audio.
    pub muted: bool,
    /// Hidden picture.
    pub hidden: bool,
    /// Picture/audio clips (empty on a caption track).
    #[serde(default)]
    pub clips: Vec<Clip>,
    /// Caption cues (a caption track only).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub captions: Vec<Cue>,
}

/// The canonical `studio.timeline/1` body (§4.5).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineBody {
    /// The schema discriminator; always [`TIMELINE_SCHEMA`].
    pub schema: String,
    /// The timeline's exact timebase.
    pub timebase: Timebase,
    /// Derived as the maximum clip/cue end; a caller may not set it shorter.
    pub duration_ticks: u64,
    /// Tracks in explicit index order.
    pub tracks: Vec<Track>,
}

/// The keyframeable dotted paths of §4.3. A path exists when its field is a defined clip field;
/// the `effects.grade.*` paths additionally require a grade effect on the clip.
const KEYFRAME_PATHS: [&str; 10] = [
    "transform.x",
    "transform.y",
    "transform.scale",
    "transform.rotation_deg",
    "opacity",
    "volume",
    "effects.grade.exposure",
    "effects.grade.contrast",
    "effects.grade.saturation",
    "effects.grade.temperature",
];

fn timeline_duration(clip: &Clip) -> Result<u64, String> {
    if clip.speed.num == 0 || clip.speed.den == 0 {
        return Err(format!("clip {} has a zero speed component", clip.id));
    }
    if clip.source_out_ticks <= clip.source_in_ticks {
        return Err(format!("clip {} has a non-positive source range", clip.id));
    }
    let ticks = u128::from(clip.source_out_ticks - clip.source_in_ticks)
        * u128::from(clip.speed.den)
        / u128::from(clip.speed.num);
    u64::try_from(ticks).map_err(|_| format!("clip {} is longer than u64 ticks", clip.id))
}

fn has_grade(clip: &Clip) -> bool {
    clip.effects
        .iter()
        .any(|effect| matches!(effect, Effect::Grade { .. }))
}

fn finite(label: &str, value: f64) -> Result<(), String> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(format!("{label} is not a finite number"))
    }
}

fn check_transition(
    label: &str,
    transition: Option<&Transition>,
    own: u64,
    neighbour: Option<u64>,
) -> Result<(), String> {
    let Some(transition) = transition else {
        return Ok(());
    };
    if transition.kind == TransitionKind::Cut && transition.duration_ticks != 0 {
        return Err(format!("{label}: a cut transition cannot have a duration"));
    }
    let shorter = neighbour.map_or(own, |other| own.min(other));
    if u128::from(transition.duration_ticks) * 2 > u128::from(shorter) {
        return Err(format!(
            "{label}: transition {} ticks exceeds half the shorter adjacent clip ({shorter})",
            transition.duration_ticks
        ));
    }
    Ok(())
}

impl TimelineBody {
    /// The structural validity of §4.6. Media resolution is the write path's (W2/W3).
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != TIMELINE_SCHEMA {
            return Err(format!(
                "schema must be {TIMELINE_SCHEMA:?}, not {:?}",
                self.schema
            ));
        }
        if self.timebase.ticks_per_second != TICKS_PER_SECOND {
            return Err(format!(
                "ticks_per_second must be {TICKS_PER_SECOND}, not {}",
                self.timebase.ticks_per_second
            ));
        }
        let [frame_num, frame_den] = self.timebase.frame_rate;
        if frame_num == 0 || frame_den == 0 {
            return Err("frame_rate components must be positive".to_owned());
        }
        if self.timebase.sample_rate == 0 {
            return Err("sample_rate must be positive".to_owned());
        }

        let mut ids = std::collections::BTreeSet::new();
        let mut last_index: Option<u32> = None;
        let mut max_end: u64 = 0;
        for track in &self.tracks {
            if !ids.insert(track.id.as_str()) {
                return Err(format!("duplicate id {:?}", track.id));
            }
            if let Some(previous) = last_index
                && track.index <= previous
            {
                return Err(format!(
                    "track {:?} index {} does not ascend after {previous}",
                    track.id, track.index
                ));
            }
            last_index = Some(track.index);

            match track.kind {
                TrackKind::Caption => {
                    if !track.clips.is_empty() {
                        return Err(format!(
                            "caption track {:?} carries picture/audio clips",
                            track.id
                        ));
                    }
                    let mut last_end: Option<u64> = None;
                    for cue in &track.captions {
                        if !ids.insert(cue.id.as_str()) {
                            return Err(format!("duplicate id {:?}", cue.id));
                        }
                        if cue.end_ticks <= cue.start_ticks {
                            return Err(format!("cue {:?} has a non-positive range", cue.id));
                        }
                        if let Some(end) = last_end
                            && cue.start_ticks < end
                        {
                            return Err(format!(
                                "caption cues on {:?} overlap or are unsorted",
                                track.id
                            ));
                        }
                        last_end = Some(cue.end_ticks);
                        max_end = max_end.max(cue.end_ticks);
                        if !cue.style.size_pt.is_finite() || cue.style.size_pt <= 0.0 {
                            return Err(format!("cue {:?} has an invalid font size", cue.id));
                        }
                        let mut last_word_end: Option<u64> = None;
                        for word in &cue.words {
                            if word.end_ticks <= word.start_ticks {
                                return Err(format!(
                                    "word {:?} in cue {:?} has a non-positive range",
                                    word.text, cue.id
                                ));
                            }
                            if word.start_ticks < cue.start_ticks || word.end_ticks > cue.end_ticks
                            {
                                return Err(format!("word timing escapes cue {:?}", cue.id));
                            }
                            if let Some(end) = last_word_end
                                && word.start_ticks < end
                            {
                                return Err(format!("words in cue {:?} overlap", cue.id));
                            }
                            last_word_end = Some(word.end_ticks);
                        }
                    }
                }
                kind => {
                    if !track.captions.is_empty() {
                        return Err(format!(
                            "only a caption track carries cues; {:?} is {kind:?}",
                            track.id
                        ));
                    }
                    let mut spans: Vec<(u64, u64, u64)> = Vec::with_capacity(track.clips.len());
                    for clip in &track.clips {
                        if !ids.insert(clip.id.as_str()) {
                            return Err(format!("duplicate id {:?}", clip.id));
                        }
                        let duration = timeline_duration(clip)?;
                        let end = clip
                            .start_ticks
                            .checked_add(duration)
                            .ok_or_else(|| format!("clip {} ends past u64 ticks", clip.id))?;
                        spans.push((clip.start_ticks, end, duration));
                        max_end = max_end.max(end);
                        if let Some(fade) = &clip.fade
                            && (fade.in_ticks > duration || fade.out_ticks > duration)
                        {
                            return Err(format!(
                                "clip {} has a fade longer than the clip",
                                clip.id
                            ));
                        }
                        if let Some(opacity) = clip.opacity
                            && !(0.0..=1.0).contains(&opacity)
                        {
                            return Err(format!(
                                "clip {} has an opacity outside 0.0..=1.0",
                                clip.id
                            ));
                        }
                        if let Some(volume) = clip.volume
                            && !(0.0..=2.0).contains(&volume)
                        {
                            return Err(format!("clip {} has a volume outside 0.0..=2.0", clip.id));
                        }
                        if let Some(transform) = &clip.transform {
                            finite("transform.x", transform.x)?;
                            finite("transform.y", transform.y)?;
                            finite("transform.scale", transform.scale)?;
                            finite("transform.rotation_deg", transform.rotation_deg)?;
                        }
                        for effect in &clip.effects {
                            match effect {
                                Effect::Grade {
                                    exposure,
                                    contrast,
                                    saturation,
                                    temperature,
                                    ..
                                } => {
                                    finite("grade.exposure", *exposure)?;
                                    finite("grade.contrast", *contrast)?;
                                    finite("grade.saturation", *saturation)?;
                                    finite("grade.temperature", *temperature)?;
                                }
                                Effect::KenBurns { from, to } => {
                                    finite("ken_burns.from.scale", from.scale)?;
                                    finite("ken_burns.to.scale", to.scale)?;
                                }
                                Effect::Title { text, .. } => {
                                    if text.trim().is_empty() {
                                        return Err(format!(
                                            "clip {} has an empty title effect",
                                            clip.id
                                        ));
                                    }
                                }
                            }
                        }
                        for keyframe in &clip.keyframes {
                            if !KEYFRAME_PATHS.contains(&keyframe.property.as_str()) {
                                return Err(format!(
                                    "clip {} keyframes an unknown property {:?}",
                                    clip.id, keyframe.property
                                ));
                            }
                            if keyframe.property.starts_with("effects.grade.") && !has_grade(clip) {
                                return Err(format!(
                                    "clip {} keyframes {:?} but has no grade effect",
                                    clip.id, keyframe.property
                                ));
                            }
                            if keyframe.at_ticks > duration {
                                return Err(format!(
                                    "clip {} has a keyframe past the clip",
                                    clip.id
                                ));
                            }
                            finite("keyframe.value", keyframe.value)?;
                        }
                        if let Some(duck) = &clip.duck_under
                            && duck == &track.id
                        {
                            return Err(format!("clip {} ducks under its own track", clip.id));
                        }
                        if let Some(db) = clip.duck_db {
                            finite("duck_db", db)?;
                        }
                    }
                    // One clip at a time on video/audio/music; overlay composits (§4.2).
                    if matches!(kind, TrackKind::Video | TrackKind::Audio | TrackKind::Music) {
                        let mut ordered = spans.clone();
                        ordered.sort_unstable();
                        for pair in ordered.windows(2) {
                            if pair[1].0 < pair[0].1 {
                                return Err(format!(
                                    "clips on {:?} overlap and its kind refuses it",
                                    track.id
                                ));
                            }
                        }
                    }
                    // A transition's bound is half the shorter adjacent clip; clips touching at
                    // an edge are adjacent, a gap means the clip's own duration is the floor.
                    let mut with_clips: Vec<(u64, u64, u64, &Clip)> = track
                        .clips
                        .iter()
                        .map(|clip| {
                            let duration = timeline_duration(clip)?;
                            Ok((
                                clip.start_ticks,
                                clip.start_ticks + duration,
                                duration,
                                clip,
                            ))
                        })
                        .collect::<Result<_, String>>()?;
                    with_clips.sort_unstable_by_key(|(start, end, _, _)| (*start, *end));
                    for (position, (start, end, duration, clip)) in with_clips.iter().enumerate() {
                        let previous = position
                            .checked_sub(1)
                            .and_then(|index| with_clips.get(index))
                            .filter(|(_, prev_end, _, _)| prev_end == start)
                            .map(|(_, _, prev_duration, _)| *prev_duration);
                        let next = with_clips
                            .get(position + 1)
                            .filter(|(next_start, _, _, _)| next_start == end)
                            .map(|(_, _, next_duration, _)| *next_duration);
                        check_transition(
                            &format!("clip {} transition_in", clip.id),
                            clip.transition_in.as_ref(),
                            *duration,
                            previous,
                        )?;
                        check_transition(
                            &format!("clip {} transition_out", clip.id),
                            clip.transition_out.as_ref(),
                            *duration,
                            next,
                        )?;
                    }
                }
            }
        }
        if self.duration_ticks < max_end {
            return Err(format!(
                "duration_ticks {} is shorter than the derived {max_end}",
                self.duration_ticks
            ));
        }
        Ok(())
    }
}

/// The canonical empty timeline for a project (§4.5). The preset's tracks carry no clips; the
/// timebase follows the project settings.
pub fn default_timeline_body(settings: &ProjectSettings, preset: TimelinePreset) -> TimelineBody {
    let tracks = match preset {
        TimelinePreset::Empty => Vec::new(),
        TimelinePreset::Standard => ["video", "overlay", "audio", "music", "caption"]
            .into_iter()
            .enumerate()
            .map(|(index, kind)| Track {
                id: format!("trk_{kind}_1"),
                kind: match kind {
                    "video" => TrackKind::Video,
                    "overlay" => TrackKind::Overlay,
                    "audio" => TrackKind::Audio,
                    "music" => TrackKind::Music,
                    _ => TrackKind::Caption,
                },
                index: index as u32,
                name: match kind {
                    "video" => "A-roll",
                    "overlay" => "Titles",
                    "audio" => "Narration",
                    "music" => "Bed",
                    _ => "Captions",
                }
                .to_owned(),
                locked: false,
                muted: false,
                hidden: false,
                clips: Vec::new(),
                captions: Vec::new(),
            })
            .collect(),
    };
    TimelineBody {
        schema: TIMELINE_SCHEMA.to_owned(),
        timebase: Timebase {
            ticks_per_second: TICKS_PER_SECOND,
            frame_rate: settings.fps,
            sample_rate: settings.sample_rate,
        },
        duration_ticks: 0,
        tracks,
    }
}

/// Resolve the project's `video_project` card, refusing a row that is not one in this tenant.
pub(crate) async fn project_card_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
) -> Result<store::card::CardRecord, ActionError> {
    let card = store::card::get_card_record_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, "studio"))?
        .ok_or_else(|| ActionError::resource_not_found("such video project"))?;
    if card.card_type_code != store::board::VIDEO_PROJECT_CARD_TYPE_CODE {
        return Err(ActionError::resource_not_found("such video project"));
    }
    Ok(card)
}

/// The default track preset the `video_project` card type declares (`definition.studio`).
pub(crate) async fn default_preset_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card: &store::card::CardRecord,
) -> Result<TimelinePreset, ActionError> {
    let card_type = store::board::get_card_type_tx(&mut *tx, ctx.tenant, card.card.card_type_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, "studio: read the video_project card type");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such video project type"))?;
    let preset = card_type
        .definition
        .pointer("/studio/default_track_preset")
        .and_then(Value::as_str);
    Ok(match preset {
        Some("empty") => TimelinePreset::Empty,
        _ => TimelinePreset::Standard,
    })
}

/// The card's one active timeline, if it has one.
pub(crate) async fn active_timeline_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
) -> Result<Option<DocumentRecord>, ActionError> {
    let (rows, _) = store::document::list_documents_tx(
        &mut *tx,
        ctx.tenant,
        &DocumentFilter {
            card_id: Some(card_id),
            category: Some(TIMELINE_CATEGORY.to_owned()),
            ..DocumentFilter::default()
        },
        &DocumentPage::new(50),
    )
    .await
    .map_err(|error| crate::documents::document_error(error, "studio"))?;
    Ok(rows.into_iter().find(|row| row.status == "active"))
}

/// Create the timeline document and its first revision, inside the caller's transaction.
pub(crate) async fn create_timeline_document_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    project_title: &str,
    settings: &ProjectSettings,
    preset: TimelinePreset,
    operation: &str,
) -> Result<DocumentRecord, ActionError> {
    let body = default_timeline_body(settings, preset);
    body.validate().map_err(|detail| {
        tracing::error!(%detail, "studio: the generated timeline body is invalid");
        ActionError::internal()
    })?;
    let body_value = serde_json::to_value(&body).map_err(|_| ActionError::internal())?;
    let body_text = canonical_json(&body_value);
    let hash = content_hash(&body_value);
    let project_id = store::document::card_project_tx(&mut *tx, ctx.tenant, card_id)
        .await
        .map_err(|error| store_error(error, "studio.timeline_create"))?;
    let created = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &NewDocument {
            id: Uuid::now_v7(),
            project_id,
            card_id: Some(card_id),
            parent_document_id: None,
            kind: "document".to_owned(),
            title: format!("{project_title} — timeline"),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(hash),
            body: Some(body_text),
            external_ref: None,
            meta: json!({
                "studio": {
                    "schema": TIMELINE_SCHEMA,
                    "named_versions": [],
                    "last_operation": {"kind": operation},
                }
            }),
            publishable: false,
            category: Some(TIMELINE_CATEGORY.to_owned()),
            unit: None,
            created_by: Some(ctx.actor_id),
            updated_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| crate::documents::document_error(error, "studio.timeline_create"))?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &created,
        "created",
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| crate::documents::document_error(error, "studio.timeline_create"))?;
    Ok(created)
}

/// One named version (§4.7). W1 writes none; the read returns the stored list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct NamedVersion {
    /// The version's name.
    pub name: String,
    /// The revision seq it copies.
    pub revision_seq: u64,
    /// Who named it.
    pub created_by: String,
    /// When.
    pub created_at: String,
}

/// `studio.timeline_create` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineCreateIn {
    /// The `video_project` card.
    pub card_id: Uuid,
    /// The default track preset; absent uses the card type's declared default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preset: Option<TimelinePreset>,
}

/// `studio.timeline_create` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelineCreateOut {
    /// The timeline document.
    pub document_id: String,
    /// Its version (also the revision seq).
    pub version: u64,
    /// The revision's seq.
    pub revision_seq: u64,
}

/// Create a project's one active timeline at revision 1.
#[crate::action(
    name = "studio.timeline_create",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_timeline_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TimelineCreateIn,
) -> Result<HandlerOutput<TimelineCreateOut>, ActionError> {
    let card = project_card_tx(&mut *tx, &ctx, input.card_id).await?;
    if card.card.archived_at.is_some() {
        return Err(ActionError::new(
            409,
            "project_archived",
            "an archived video project takes no new timeline",
        ));
    }
    if active_timeline_tx(&mut *tx, &ctx, card.card.id)
        .await?
        .is_some()
    {
        return Err(ActionError::new(
            409,
            "timeline_exists",
            "the project already has an active timeline; open it with studio.timeline_get",
        ));
    }
    let settings = super::project::settings_from_card(&card)?;
    let preset = match input.preset {
        Some(preset) => preset,
        None => default_preset_tx(&mut *tx, &ctx, &card).await?,
    };
    let created = create_timeline_document_tx(
        &mut *tx,
        &ctx,
        card.card.id,
        &card.name,
        &settings,
        preset,
        "create",
    )
    .await
    .map_err(|error| {
        tracing::debug!(%error, "studio.timeline_create: the timeline write refused");
        error
    })?;
    let version = created.version.get();
    Ok(HandlerOutput::created(TimelineCreateOut {
        document_id: created.id.to_string(),
        version,
        revision_seq: version,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

/// `studio.timeline_get` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineGetIn {
    /// The timeline document.
    pub document_id: Uuid,
}

/// `studio.timeline_get` output: the canonical body, its version and the named versions.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelineGetOut {
    /// The canonical `studio.timeline/1` body.
    pub body: TimelineBody,
    /// The document version (also the revision seq).
    pub version: u64,
    /// The revision's seq.
    pub revision_seq: u64,
    /// The timeline's named versions.
    pub named_versions: Vec<NamedVersion>,
}

/// Read one timeline's canonical body.
#[crate::action(
    name = "studio.timeline_get",
    version = 1,
    kind = "internal",
    scopes = ["studio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_timeline_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TimelineGetIn,
) -> Result<HandlerOutput<TimelineGetOut>, ActionError> {
    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, input.document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, "studio.timeline_get"))?
        .ok_or_else(|| ActionError::resource_not_found("such timeline"))?;
    if record.category.as_deref() != Some(TIMELINE_CATEGORY) || record.status != "active" {
        return Err(ActionError::resource_not_found("such timeline"));
    }
    let Some(body_text) = record.body.as_deref() else {
        tracing::error!(document = %record.id, "studio.timeline_get: the timeline has no body");
        return Err(ActionError::internal());
    };
    let body = serde_json::from_str::<TimelineBody>(body_text).map_err(|error| {
        tracing::error!(%error, document = %record.id, "studio.timeline_get: the stored body does not parse");
        ActionError::internal()
    })?;
    body.validate().map_err(|detail| {
        tracing::error!(%detail, document = %record.id, "studio.timeline_get: the stored body is invalid");
        ActionError::internal()
    })?;
    let named_versions = record
        .meta
        .pointer("/studio/named_versions")
        .cloned()
        .map(serde_json::from_value::<Vec<NamedVersion>>)
        .transpose()
        .map_err(|error| {
            tracing::error!(%error, document = %record.id, "studio.timeline_get: named_versions do not parse");
            ActionError::internal()
        })?
        .unwrap_or_default();
    let version = record.version.get();
    Ok(HandlerOutput::ok(TimelineGetOut {
        body,
        version,
        revision_seq: version,
        named_versions,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

// W2's patch validation extends this file; `invalid` joins the import set there.
