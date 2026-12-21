#![forbid(unsafe_code)]
//! M5V — the timeline document: `studio.timeline/1` and its six actions.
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
//! tenant document whose hash equals `media_hash`) runs on every `studio.timeline_apply` write
//! and dry run.
//!
//! W1 actions: `studio.timeline_create` and `studio.timeline_get`.
//! W2 actions: `studio.timeline_apply`, `studio.timeline_revert`, `studio.timeline_revisions`
//! and `studio.timeline_restore` — the operation patches, history, undo/redo, named versions
//! and the conflict diff of §4.6/§4.7. History is forward-only: undo, redo and restore copy an
//! old post-image into a new version through the one document revision writer; nothing is
//! deleted or rewritten.

use std::collections::{BTreeMap, HashSet};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::Version;
use conveyor_domain::compare::{canonical_json, content_hash};
use conveyor_store as store;
use conveyor_store::document::{DocumentFilter, DocumentPage, DocumentRecord, NewDocument};

use schemars::JsonSchema;

use crate::control::{invalid, store_error};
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

// ── W2 — the operation engine (§4.6, §4.7) ───────────────────────────────────────────────

/// The most operations one apply may carry (§4.6).
pub const MAX_PATCH_OPS: usize = 64;

/// The largest canonical patch one apply may carry: 256 KiB of canonical JSON (§4.6).
pub const MAX_PATCH_BYTES: usize = 256 * 1024;

/// The conflict body's schema discriminator (§4.7).
pub const CONFLICT_SCHEMA: &str = "studio.conflict/1";

/// One operation of the closed RFC 6902 subset (§4.6): `add`, `remove`, `replace`, `move`,
/// `copy`, `test`. Paths are rooted at the timeline body and are JSON Pointers (RFC 6901).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum TimelinePatchOp {
    /// Insert or replace an object member, or insert an array element (index `-` appends).
    Add {
        /// The JSON Pointer to write.
        path: String,
        /// The value to insert.
        value: Value,
    },
    /// Remove an object member or an array element.
    Remove {
        /// The JSON Pointer to remove.
        path: String,
    },
    /// Replace an existing object member or array element.
    Replace {
        /// The JSON Pointer to replace.
        path: String,
        /// The new value.
        value: Value,
    },
    /// Move the value at `from` to `path`; the source is removed first (RFC 6902 §4.4).
    Move {
        /// The destination JSON Pointer.
        path: String,
        /// The source JSON Pointer.
        from: String,
    },
    /// Copy the value at `from` to `path`.
    Copy {
        /// The destination JSON Pointer.
        path: String,
        /// The source JSON Pointer.
        from: String,
    },
    /// Guard rail: refuse the whole apply unless the stored value equals `value` (§4.6).
    Test {
        /// The JSON Pointer to check.
        path: String,
        /// The value the path must hold.
        value: Value,
    },
}

impl TimelinePatchOp {
    /// The operation's JSON Pointer.
    fn path(&self) -> &str {
        match self {
            Self::Add { path, .. }
            | Self::Remove { path }
            | Self::Replace { path, .. }
            | Self::Move { path, .. }
            | Self::Copy { path, .. }
            | Self::Test { path, .. } => path,
        }
    }

    /// The operation's source pointer, for `move` and `copy`.
    fn from(&self) -> Option<&str> {
        match self {
            Self::Move { from, .. } | Self::Copy { from, .. } => Some(from),
            _ => None,
        }
    }

    /// Whether the operation mutates the body; `test` never does.
    fn mutates(&self) -> bool {
        !matches!(self, Self::Test { .. })
    }
}

/// Parse an RFC 6901 JSON Pointer into its unescaped tokens. The empty pointer is the root.
fn parse_pointer(path: &str) -> Result<Vec<String>, String> {
    if path.is_empty() {
        return Ok(Vec::new());
    }
    let Some(rest) = path.strip_prefix('/') else {
        return Err(format!("the path {path:?} is not a JSON Pointer"));
    };
    rest.split('/')
        .map(|token| {
            let mut out = String::with_capacity(token.len());
            let mut chars = token.chars();
            while let Some(character) = chars.next() {
                match character {
                    '~' => match chars.next() {
                        Some('0') => out.push('~'),
                        Some('1') => out.push('/'),
                        _ => return Err(format!("the path {path:?} has a bad ~ escape")),
                    },
                    other => out.push(other),
                }
            }
            Ok(out)
        })
        .collect()
}

/// Resolve a pointer against a value, cloning the target.
fn pointer_get<'a>(mut current: &'a Value, tokens: &[String]) -> Option<&'a Value> {
    for token in tokens {
        current = match current {
            Value::Object(map) => map.get(token)?,
            Value::Array(items) => items.get(token.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

/// Parse an array index; `-` is the append position an `add` may use.
fn array_index(token: &str, len: usize, allow_end: bool) -> Result<usize, String> {
    if token == "-" {
        return if allow_end {
            Ok(len)
        } else {
            Err("the append marker '-' is only valid as an add path".to_owned())
        };
    }
    let index: usize = token
        .parse()
        .map_err(|_| format!("the array index {token:?} is not a number"))?;
    if index > len || (!allow_end && index == len) {
        return Err(format!(
            "the array index {index} is out of bounds (the array has {len} elements)"
        ));
    }
    Ok(index)
}

fn add_at(value: &mut Value, tokens: &[String], new: Value) -> Result<(), String> {
    let Some((head, tail)) = tokens.split_first() else {
        *value = new;
        return Ok(());
    };
    match value {
        Value::Object(map) => {
            if tail.is_empty() {
                map.insert(head.clone(), new);
                Ok(())
            } else {
                let child = map
                    .get_mut(head.as_str())
                    .ok_or_else(|| format!("the member {head:?} does not exist"))?;
                add_at(child, tail, new)
            }
        }
        Value::Array(items) => {
            let index = array_index(head, items.len(), true)?;
            if tail.is_empty() {
                items.insert(index, new);
                Ok(())
            } else {
                let child = items
                    .get_mut(index)
                    .ok_or_else(|| format!("the array index {index} does not exist"))?;
                add_at(child, tail, new)
            }
        }
        _ => Err(format!(
            "the path cannot descend through a scalar at {head:?}"
        )),
    }
}

fn remove_at(value: &mut Value, tokens: &[String]) -> Result<Value, String> {
    let Some((head, tail)) = tokens.split_first() else {
        return Err("the patch cannot remove the timeline root".to_owned());
    };
    match value {
        Value::Object(map) => {
            if tail.is_empty() {
                map.remove(head)
                    .ok_or_else(|| format!("the member {head:?} does not exist"))
            } else {
                let child = map
                    .get_mut(head.as_str())
                    .ok_or_else(|| format!("the member {head:?} does not exist"))?;
                remove_at(child, tail)
            }
        }
        Value::Array(items) => {
            let index = array_index(head, items.len(), false)?;
            if tail.is_empty() {
                Ok(items.remove(index))
            } else {
                let child = items
                    .get_mut(index)
                    .ok_or_else(|| format!("the array index {index} does not exist"))?;
                remove_at(child, tail)
            }
        }
        _ => Err(format!(
            "the path cannot descend through a scalar at {head:?}"
        )),
    }
}

fn replace_at(value: &mut Value, tokens: &[String], new: Value) -> Result<(), String> {
    let Some((head, tail)) = tokens.split_first() else {
        *value = new;
        return Ok(());
    };
    match value {
        Value::Object(map) => {
            if tail.is_empty() {
                if map.contains_key(head.as_str()) {
                    map.insert(head.clone(), new);
                    Ok(())
                } else {
                    Err(format!("the member {head:?} does not exist"))
                }
            } else {
                let child = map
                    .get_mut(head.as_str())
                    .ok_or_else(|| format!("the member {head:?} does not exist"))?;
                replace_at(child, tail, new)
            }
        }
        Value::Array(items) => {
            let index = array_index(head, items.len(), false)?;
            if tail.is_empty() {
                items[index] = new;
                Ok(())
            } else {
                replace_at(&mut items[index], tail, new)
            }
        }
        _ => Err(format!(
            "the path cannot descend through a scalar at {head:?}"
        )),
    }
}

/// One failed operation: which op, which path, why, and whether it was a `test` (a conflict)
/// rather than a malformed patch.
struct PatchFailure {
    index: usize,
    path: String,
    detail: String,
    test: bool,
}

/// Every element id carried by a value an operation takes out of the document. A `remove`
/// names its target and a `move`'s source is removed first (RFC 6902 §4.4), so the ids of the
/// removed value are the explicitly removed ids — not renames.
fn collect_removed_ids(value: &Value, removed: &mut HashSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(id) = map.get("id").and_then(Value::as_str) {
                removed.insert(id.to_owned());
            }
            for child in map.values() {
                collect_removed_ids(child, removed);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_removed_ids(item, removed);
            }
        }
        _ => {}
    }
}

fn apply_one(
    value: &mut Value,
    op: &TimelinePatchOp,
    removed: &mut HashSet<String>,
) -> Result<(), String> {
    match op {
        TimelinePatchOp::Add { path, value: new } => {
            add_at(value, &parse_pointer(path)?, new.clone())
        }
        TimelinePatchOp::Remove { path } => {
            let taken = remove_at(value, &parse_pointer(path)?)?;
            collect_removed_ids(&taken, removed);
            Ok(())
        }
        TimelinePatchOp::Replace { path, value: new } => {
            replace_at(value, &parse_pointer(path)?, new.clone())
        }
        TimelinePatchOp::Move { path, from } => {
            let from_tokens = parse_pointer(from)?;
            let path_tokens = parse_pointer(path)?;
            if path_tokens.len() > from_tokens.len()
                && path_tokens[..from_tokens.len()] == from_tokens[..]
            {
                return Err(format!(
                    "the move from {from:?} into its own child {path:?} is refused"
                ));
            }
            let moved = remove_at(value, &from_tokens)?;
            collect_removed_ids(&moved, removed);
            add_at(value, &path_tokens, moved)
        }
        TimelinePatchOp::Copy { path, from } => {
            let from_tokens = parse_pointer(from)?;
            let copied = pointer_get(value, &from_tokens)
                .cloned()
                .ok_or_else(|| format!("the copy source {from:?} does not exist"))?;
            add_at(value, &parse_pointer(path)?, copied)
        }
        TimelinePatchOp::Test {
            path,
            value: expected,
        } => {
            let tokens = parse_pointer(path)?;
            match pointer_get(value, &tokens) {
                Some(actual) if actual == expected => Ok(()),
                Some(actual) => Err(format!(
                    "the test at {path:?} failed: the stored value is {actual}, not {expected}"
                )),
                None => Err(format!(
                    "the test at {path:?} failed: no value is stored there"
                )),
            }
        }
    }
}

/// Apply every operation in order; the first failure aborts the whole apply (§4.6). The
/// returned set is every id an explicitly removed value carried (`remove` targets and `move`
/// sources), which the post-image id-stability guard sanctions.
fn apply_patch(
    value: &mut Value,
    ops: &[TimelinePatchOp],
) -> Result<HashSet<String>, PatchFailure> {
    let mut removed = HashSet::new();
    for (index, op) in ops.iter().enumerate() {
        if let Err(detail) = apply_one(value, op, &mut removed) {
            return Err(PatchFailure {
                index,
                path: op.path().to_owned(),
                detail,
                test: matches!(op, TimelinePatchOp::Test { .. }),
            });
        }
    }
    Ok(removed)
}

/// The locked track an operation addresses, when the head body has it locked (§4.2).
fn locked_track_at(head: &Value, path: &str) -> Option<String> {
    let tokens = parse_pointer(path).ok()?;
    if tokens.first().map(String::as_str) != Some("tracks") {
        return None;
    }
    let index: usize = tokens.get(1)?.parse().ok()?;
    // The lock flag itself stays settable — otherwise a locked track could never be unlocked.
    // §4.2 scopes the refusal to the track's clips.
    if tokens.len() == 3 && tokens[2] == "locked" {
        return None;
    }
    if head.pointer(&format!("/tracks/{index}/locked"))?.as_bool() != Some(true) {
        return None;
    }
    head.pointer(&format!("/tracks/{index}/id"))?
        .as_str()
        .map(str::to_owned)
}

/// The locked track a patch's post-image changes (§4.2), matched by its stable id. The check is
/// on the result rather than the path, so a whole-`/tracks` replace, a root replace or an `add`
/// that rewrites a locked track's `clips`/`captions` is refused like a direct edit. The track's
/// own `locked` flag is not compared, so a track stays unlockable.
fn locked_track_changed(pre: &Value, post: &Value) -> Option<String> {
    let pre_tracks = pre.get("tracks")?.as_array()?;
    let post_tracks = post.get("tracks").and_then(Value::as_array);
    for track in pre_tracks {
        if track.get("locked").and_then(Value::as_bool) != Some(true) {
            continue;
        }
        let id = track.get("id").and_then(Value::as_str).unwrap_or_default();
        let post_track = post_tracks.and_then(|tracks| {
            tracks
                .iter()
                .find(|candidate| candidate.get("id").and_then(Value::as_str) == Some(id))
        });
        let unchanged = post_track.is_some_and(|post_track| {
            post_track.get("clips") == track.get("clips")
                && post_track.get("captions") == track.get("captions")
        });
        if !unchanged {
            return Some(id.to_owned());
        }
    }
    None
}

/// The track whose `locked` flag a post-image changes, matched by its stable id. §8.3 forbids a
/// **proposal** from locking or unlocking a track; the human apply path does not call this.
fn locked_flag_changed(pre: &Value, post: &Value) -> Option<String> {
    let pre_tracks = pre.get("tracks")?.as_array()?;
    let post_tracks = post.get("tracks").and_then(Value::as_array)?;
    for track in pre_tracks {
        let id = track.get("id").and_then(Value::as_str).unwrap_or_default();
        let was = track
            .get("locked")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let now = post_tracks
            .iter()
            .find(|candidate| candidate.get("id").and_then(Value::as_str) == Some(id))
            .and_then(|candidate| candidate.get("locked").and_then(Value::as_bool))
            .unwrap_or(false);
        if was != now {
            return Some(id.to_owned());
        }
    }
    // A newly added track that arrives already locked is the same act.
    for track in post_tracks {
        let id = track.get("id").and_then(Value::as_str).unwrap_or_default();
        let known = pre_tracks
            .iter()
            .any(|candidate| candidate.get("id").and_then(Value::as_str) == Some(id));
        let locked = track
            .get("locked")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if !known && locked {
            return Some(id.to_owned());
        }
    }
    None
}

/// The clip id a patch's post-image renames (§4.6): with every track present in both the pre-
/// and post-image matched by its own id, a base clip id must either still exist in the result
/// track or have been taken out by an explicit `remove`/`move` source. A broad replace —
/// whole-`/tracks`, a root replace or a replaced clip object — cannot swap an old id for a new
/// one and call it a removal. A track absent from the result has been removed with its clips,
/// which is its own operation.
fn renamed_clip_id(
    pre: &Value,
    post: &Value,
    removed: &HashSet<String>,
) -> Option<(String, String)> {
    let pre_tracks = pre.get("tracks")?.as_array()?;
    let post_tracks = post.get("tracks")?.as_array()?;
    for track in pre_tracks {
        let Some(track_id) = track.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(post_track) = post_tracks
            .iter()
            .find(|candidate| candidate.get("id").and_then(Value::as_str) == Some(track_id))
        else {
            continue;
        };
        let result_ids: HashSet<&str> = post_track
            .get("clips")
            .and_then(Value::as_array)
            .map(|clips| {
                clips
                    .iter()
                    .filter_map(|clip| clip.get("id").and_then(Value::as_str))
                    .collect()
            })
            .unwrap_or_default();
        let Some(clips) = track.get("clips").and_then(Value::as_array) else {
            continue;
        };
        for clip in clips {
            let Some(clip_id) = clip.get("id").and_then(Value::as_str) else {
                continue;
            };
            if !result_ids.contains(clip_id) && !removed.contains(clip_id) {
                return Some((track_id.to_owned(), clip_id.to_owned()));
            }
        }
    }
    None
}

/// Whether [RFC 6902][rfc] pointer `path` addresses the `id` field of an element in a `clips` or
/// `captions` array. A clip/cue id is stable for its lifetime (§4.6): no operation may rename it,
/// whatever the op kind, so a path of the shape `…/clips/<index|->/id` is refused.
///
/// [rfc]: https://www.rfc-editor.org/rfc/rfc6902
fn targets_element_id(path: &str) -> bool {
    let Ok(tokens) = parse_pointer(path) else {
        return false;
    };
    let [.., collection, index, id] = tokens.as_slice() else {
        return false;
    };
    (collection == "clips" || collection == "captions")
        && id == "id"
        && (index == "-" || index.parse::<usize>().is_ok())
}

/// The value at a path in a snapshot, for the conflict diff.
fn diff_value(body: Option<&Value>, path: &str) -> Value {
    body.and_then(|value| {
        parse_pointer(path)
            .ok()
            .and_then(|tokens| pointer_get(value, &tokens))
            .cloned()
    })
    .unwrap_or(Value::Null)
}

/// One conflict row per path an operation touches: base, head and incoming values (§4.7).
fn conflict_paths(op: &TimelinePatchOp, base: Option<&Value>, head: &Value) -> Vec<Value> {
    let mut rows = Vec::new();
    let row = |path: &str, incoming: Value| {
        json!({
            "path": path,
            "base": diff_value(base, path),
            "head": diff_value(Some(head), path),
            "incoming": incoming,
        })
    };
    match op {
        TimelinePatchOp::Add { path, value }
        | TimelinePatchOp::Replace { path, value }
        | TimelinePatchOp::Test { path, value } => rows.push(row(path, value.clone())),
        TimelinePatchOp::Remove { path } => rows.push(row(path, Value::Null)),
        TimelinePatchOp::Move { path, from } | TimelinePatchOp::Copy { path, from } => {
            let moved = diff_value(Some(head), from);
            rows.push(row(from, moved.clone()));
            rows.push(row(path, moved));
        }
    }
    rows
}

/// The `studio.conflict/1` body a stale version carries (§4.7): base and head versions, the
/// submitted operations and the per-path base/head/incoming values.
pub(crate) fn version_conflict(
    document_id: Uuid,
    base_version: u64,
    head_version: u64,
    ops: &[TimelinePatchOp],
    base: Option<&Value>,
    head: &Value,
) -> Value {
    let paths: Vec<Value> = ops
        .iter()
        .flat_map(|op| conflict_paths(op, base, head))
        .collect();
    json!({
        "schema": CONFLICT_SCHEMA,
        "document_id": document_id,
        "base_version": base_version,
        "head_version": head_version,
        "ops": serde_json::to_value(ops).unwrap_or(Value::Array(Vec::new())),
        "paths": paths,
    })
}

/// A `409 version_mismatch` carrying the conflict body as its `current` member.
fn version_mismatch(conflict: Value) -> ActionError {
    let mut error = ActionError::new(
        409,
        "version_mismatch",
        "the timeline moved under the caller; re-read the head and rebase the patch against it",
    );
    error.current = Some(conflict);
    error
}

/// Validate a proposal's operation patch against the head body (§8.2): the same closed RFC 6902
/// subset, id stability, lock, schema and structural rules as an apply, refused with the
/// proposal's own `422 proposal_invalid` code. The media-resolvable half is async and lives in
/// [`validate_media_tx`]; the caller runs it on the returned body before writing.
pub(crate) fn proposal_candidate(
    head_value: &Value,
    patch: &[TimelinePatchOp],
    document_id: Uuid,
) -> Result<TimelineBody, ActionError> {
    let refuse = |detail: String| ActionError::new(422, "proposal_invalid", detail);
    if patch.is_empty() {
        return Err(refuse(
            "the proposal carries at least one operation".to_owned(),
        ));
    }
    if patch.len() > MAX_PATCH_OPS {
        return Err(refuse(format!(
            "one proposal carries at most {MAX_PATCH_OPS} operations"
        )));
    }
    let patch_value = serde_json::to_value(patch).map_err(|_| ActionError::internal())?;
    let patch_size = canonical_json(&patch_value).len();
    if patch_size > MAX_PATCH_BYTES {
        return Err(refuse(format!(
            "the canonical patch is {patch_size} bytes; the cap is {MAX_PATCH_BYTES}"
        )));
    }
    for op in patch.iter().filter(|op| op.mutates()) {
        for path in std::iter::once(op.path()).chain(op.from()) {
            if targets_element_id(path) {
                return Err(refuse(format!(
                    "the path {path:?} targets a clip or cue id; an id is stable and a proposal may not rename it"
                )));
            }
            if let Some(track) = locked_track_at(head_value, path) {
                return Err(refuse(format!(
                    "the track {track} is locked; unlock it before its clips change"
                )));
            }
        }
    }
    let mut candidate = head_value.clone();
    let removed_ids =
        apply_patch(&mut candidate, patch).map_err(|failure| refuse(failure.detail))?;
    // §8.3: a proposal cannot lock a track (a person may; the human apply path keeps its unlock
    // affordance). Compared over the post-image by stable id, so a broad replace that rewrites a
    // track is refused like a direct path edit.
    if let Some(track) = locked_flag_changed(head_value, &candidate) {
        return Err(refuse(format!(
            "the track {track:?} would change its locked flag; a proposal cannot lock or unlock a track"
        )));
    }
    if let Some(track) = locked_track_changed(head_value, &candidate) {
        return Err(refuse(format!(
            "the track {track} is locked; unlock it before its clips change"
        )));
    }
    if let Some((track, clip_id)) = renamed_clip_id(head_value, &candidate, &removed_ids) {
        return Err(refuse(format!(
            "the clip id {clip_id:?} disappears from the track {track} without an explicit remove; an id is stable and a proposal may not rename it"
        )));
    }
    let mut body = serde_json::from_value::<TimelineBody>(candidate).map_err(|error| {
        tracing::warn!(%error, %document_id, "studio.propose: the proposed body is out of schema");
        refuse(format!(
            "the proposed body does not match studio.timeline/1: {error}"
        ))
    })?;
    derive_duration(&mut body).map_err(refuse)?;
    body.validate().map_err(refuse)?;
    Ok(body)
}

/// The derived duration floor (§4.1): the maximum clip/cue end, rounded up to a whole frame.
fn derive_duration(body: &mut TimelineBody) -> Result<(), String> {
    let mut max_end: u64 = 0;
    for track in &body.tracks {
        for clip in &track.clips {
            let duration = timeline_duration(clip)?;
            let end = clip
                .start_ticks
                .checked_add(duration)
                .ok_or_else(|| format!("clip {} ends past u64 ticks", clip.id))?;
            max_end = max_end.max(end);
        }
        for cue in &track.captions {
            max_end = max_end.max(cue.end_ticks);
        }
    }
    let [frame_num, frame_den] = body.timebase.frame_rate;
    if frame_num == 0 || frame_den == 0 {
        return Ok(()); // `validate` names the malformed timebase
    }
    let frame =
        u128::from(body.timebase.ticks_per_second) * u128::from(frame_den) / u128::from(frame_num);
    if frame == 0 {
        return Ok(());
    }
    let rounded = u128::from(max_end).div_ceil(frame) * frame;
    let derived = u64::try_from(rounded).unwrap_or(u64::MAX);
    if body.duration_ticks < derived {
        body.duration_ticks = derived;
    }
    Ok(())
}

/// Load one active timeline row, refusing any other document with the same id.
pub(crate) async fn timeline_record_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    document_id: Uuid,
) -> Result<DocumentRecord, ActionError> {
    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, "studio"))?
        .ok_or_else(|| ActionError::resource_not_found("such timeline"))?;
    if record.category.as_deref() != Some(TIMELINE_CATEGORY) || record.status != "active" {
        return Err(ActionError::resource_not_found("such timeline"));
    }
    Ok(record)
}

/// Parse a timeline row's canonical body.
pub(crate) fn body_value_of(record: &DocumentRecord, action: &str) -> Result<Value, ActionError> {
    let Some(text) = record.body.as_deref() else {
        tracing::error!(document = %record.id, action, "studio: the timeline has no body");
        return Err(ActionError::internal());
    };
    serde_json::from_str(text).map_err(|error| {
        tracing::error!(%error, document = %record.id, action, "studio: the stored timeline body does not parse");
        ActionError::internal()
    })
}

/// A timeline revision's stored body, when the seq exists; used to diff a proposal against the
/// version its proposer read.
pub(crate) async fn revision_body_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    document_id: Uuid,
    seq: u64,
) -> Result<Option<Value>, ActionError> {
    let Ok(seq) = i32::try_from(seq) else {
        return Ok(None);
    };
    let revision = store::document::get_revision_tx(&mut *tx, ctx.tenant, document_id, seq)
        .await
        .map_err(|error| crate::documents::document_error(error, "studio.proposal_decide"))?;
    Ok(revision.and_then(|revision| {
        revision
            .content
            .get("body")
            .and_then(Value::as_str)
            .and_then(|text| serde_json::from_str::<Value>(text).ok())
    }))
}

/// The typed body of a timeline value, refusing a body outside `studio.timeline/1`.
fn typed_body(value: Value, document: Uuid, action: &str) -> Result<TimelineBody, ActionError> {
    serde_json::from_value(value).map_err(|error| {
        tracing::error!(%error, %document, action, "studio: the timeline body is out of schema");
        ActionError::new(
            422,
            "timeline_invalid",
            format!("the body does not match studio.timeline/1: {error}"),
        )
    })
}

/// The structural check of §4.6, as a typed refusal.
fn validate_structural(body: &TimelineBody) -> Result<(), ActionError> {
    body.validate()
        .map_err(|detail| ActionError::new(422, "timeline_invalid", detail))
}

/// The media-resolvable half of §4.6: every clip's media document is active in this tenant and
/// its `content_hash` equals the clip's `media_hash`.
pub(crate) async fn validate_media_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    body: &TimelineBody,
) -> Result<(), ActionError> {
    let mut required: BTreeMap<Uuid, String> = BTreeMap::new();
    for clip in body.tracks.iter().flat_map(|track| track.clips.iter()) {
        match required.get(&clip.media_document_id) {
            Some(hash) if hash != &clip.media_hash => {
                return Err(ActionError::new(
                    422,
                    "media_unresolved",
                    format!(
                        "clip {:?} names two different media hashes for one document",
                        clip.id
                    ),
                ));
            }
            Some(_) => {}
            None => {
                required.insert(clip.media_document_id, clip.media_hash.clone());
            }
        }
    }
    for (document_id, hash) in required {
        let document = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| crate::documents::document_error(error, "studio.timeline_apply"))?;
        let resolved = document.as_ref().is_some_and(|record| {
            record.status == "active" && record.content_hash.as_deref() == Some(hash.as_str())
        });
        if !resolved {
            return Err(ActionError::new(
                422,
                "media_unresolved",
                format!(
                    "media document {document_id} is not an active document in this tenant \
                     whose content_hash is {hash}"
                ),
            ));
        }
    }
    Ok(())
}

/// The timeline's named versions out of `meta.studio.named_versions` (§4.7).
pub(crate) fn named_versions_of(
    meta: &Value,
    document: Uuid,
) -> Result<Vec<NamedVersion>, ActionError> {
    meta.pointer("/studio/named_versions")
        .cloned()
        .map(serde_json::from_value::<Vec<NamedVersion>>)
        .transpose()
        .map_err(|error| {
            tracing::error!(%error, %document, "studio: the stored named_versions do not parse");
            ActionError::internal()
        })
        .map(Option::unwrap_or_default)
}

/// Rebuild `meta.studio`, preserving the other members (`last_render`, future keys), with the
/// given named versions and operation record.
pub(crate) fn studio_meta(
    meta: &Value,
    named_versions: &[NamedVersion],
    last_operation: Value,
) -> Result<Value, ActionError> {
    let mut object = match meta {
        Value::Object(map) => map.clone(),
        _ => serde_json::Map::new(),
    };
    let mut studio = match object.get("studio") {
        Some(Value::Object(map)) => map.clone(),
        _ => serde_json::Map::new(),
    };
    studio.insert("schema".into(), Value::String(TIMELINE_SCHEMA.to_owned()));
    studio.insert(
        "named_versions".into(),
        serde_json::to_value(named_versions).map_err(|_| ActionError::internal())?,
    );
    studio.insert("last_operation".into(), last_operation);
    object.insert("studio".into(), Value::Object(studio));
    Ok(Value::Object(object))
}

/// The expected-version input as a [`Version`], refusing `0`.
pub(crate) fn expected_version_of(input: u64) -> Result<Version, ActionError> {
    Version::new(input).map_err(|_| {
        invalid(
            "expected_version",
            "invalid_value",
            "a version is a positive integer",
        )
    })
}

/// Write one new timeline version through the document revision writer, mapping a race to the
/// typed conflict.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn write_timeline_version_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &DocumentRecord,
    expected: Version,
    body_text: String,
    body_hash: String,
    meta: Value,
    label: &str,
    action: &str,
    conflict: impl FnOnce(u64) -> Value,
) -> Result<DocumentRecord, ActionError> {
    let patch = store::document::DocumentPatch {
        title: None,
        meta: Some(meta),
        body: Some(body_text),
        content_hash: Some(body_hash),
        card_id: None,
        // A timeline is never published; leaving the bit alone keeps it `false`.
        publishable: None,
        category: None,
        unit: None,
        status: None,
        updated_by: Some(ctx.actor_id),
    };
    match store::document::update_document_revisioned_tx(
        &mut *tx,
        ctx.tenant,
        record.id,
        expected,
        &patch,
        label,
        Some(ctx.actor_id),
    )
    .await
    {
        Ok(updated) => Ok(updated),
        Err(store::document::DocumentStoreError::VersionMismatch { current }) => {
            Err(version_mismatch(conflict(current.get())))
        }
        Err(error) => Err(crate::documents::document_error(error, action)),
    }
}

// ── W2 — the four actions (§4.6, §4.7) ───────────────────────────────────────────────────

/// `studio.timeline_apply` input (§4.6).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineApplyIn {
    /// The timeline document.
    pub document_id: Uuid,
    /// The version the caller edited from.
    pub expected_version: u64,
    /// The operations: at most 64, at most 256 KiB of canonical JSON.
    pub patch: Vec<TimelinePatchOp>,
    /// A human label for the revision's operation record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Name the new revision; a name is unique per timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name_version: Option<String>,
    /// Replay the operations against the head and write nothing (§4.7 conflict rebase).
    #[serde(default)]
    pub dry_run: bool,
}

/// `studio.timeline_apply` output: the new version and its operation record, or — on a dry
/// run — the would-be body/version or the per-op conflict.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelineApplyOut {
    /// The new version; on a successful dry run, the version the apply would write.
    pub version: u64,
    /// The revision seq; equal to `version`.
    pub revision_seq: u64,
    /// The revision's operation record (`kind`, `label`, `ops`).
    pub operation: Value,
    /// Whether the call was a dry run.
    pub dry_run: bool,
    /// The would-be body, on a successful dry run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<TimelineBody>,
    /// The `studio.conflict/1` per-op conflict, on a dry run whose ops do not replay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub conflict: Option<Value>,
}

/// Apply one operation patch as exactly one revision (§4.6).
#[crate::action(
    name = "studio.timeline_apply",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_timeline_apply(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TimelineApplyIn,
) -> Result<HandlerOutput<TimelineApplyOut>, ActionError> {
    let action = "studio.timeline_apply";
    // §8.3: the timeline is a person's edit. A job binding holds `studio:propose` (never
    // `studio:write` by default), and the handler refuses a machine principal too, so a tenant
    // policy that widened the write scope still cannot let an AI actor self-apply.
    if ctx.actor_kind != "user" {
        return Err(ActionError::new(
            403,
            "timeline_apply_requires_human",
            format!(
                "studio.timeline_apply: the timeline is a person's edit, not a {} principal's; \
                 an AI actor proposes through studio.propose",
                ctx.actor_kind
            ),
        ));
    }
    if input.patch.is_empty() {
        return Err(invalid(
            "patch",
            "required",
            "the patch carries at least one operation",
        ));
    }
    if input.patch.len() > MAX_PATCH_OPS {
        return Err(invalid(
            "patch",
            "too_many_ops",
            format!("one apply carries at most {MAX_PATCH_OPS} operations"),
        ));
    }
    let patch_value = serde_json::to_value(&input.patch).map_err(|_| ActionError::internal())?;
    let patch_size = canonical_json(&patch_value).len();
    if patch_size > MAX_PATCH_BYTES {
        return Err(invalid(
            "patch",
            "too_large",
            format!("the canonical patch is {patch_size} bytes; the cap is {MAX_PATCH_BYTES}"),
        ));
    }

    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let head_version = record.version.get();
    let head_value = body_value_of(&record, action)?;
    let base_value = if input.expected_version >= 1 {
        match i32::try_from(input.expected_version) {
            Ok(seq) => store::document::get_revision_tx(&mut *tx, ctx.tenant, record.id, seq)
                .await
                .map_err(|error| crate::documents::document_error(error, action))?
                .and_then(|revision| {
                    revision
                        .content
                        .get("body")
                        .and_then(Value::as_str)
                        .and_then(|text| serde_json::from_str::<Value>(text).ok())
                }),
            Err(_) => None,
        }
    } else {
        None
    };
    // Optimistic concurrency (§4.7): a stale save is refused with the conflict diff. A dry run
    // is the rebase path and replays against the head instead.
    if head_version != input.expected_version && !input.dry_run {
        return Err(version_mismatch(version_conflict(
            input.document_id,
            input.expected_version,
            head_version,
            &input.patch,
            base_value.as_ref(),
            &head_value,
        )));
    }
    for op in input.patch.iter().filter(|op| op.mutates()) {
        for path in std::iter::once(op.path()).chain(op.from()) {
            if targets_element_id(path) {
                return Err(ActionError::new(
                    422,
                    "id_not_assignable",
                    format!(
                        "the path {path:?} targets a clip or cue id; an id is stable and a patch may not rename it"
                    ),
                ));
            }
            if let Some(track) = locked_track_at(&head_value, path) {
                return Err(ActionError::new(
                    409,
                    "track_locked",
                    format!("the track {track} is locked; unlock it before its clips change"),
                ));
            }
        }
    }

    let mut candidate = head_value.clone();
    let removed_ids = match apply_patch(&mut candidate, &input.patch) {
        Ok(removed_ids) => removed_ids,
        Err(failure) => {
            if input.dry_run {
                let conflict = json!({
                    "schema": CONFLICT_SCHEMA,
                    "document_id": input.document_id,
                    "base_version": input.expected_version,
                    "head_version": head_version,
                    "ops": patch_value,
                    "failed_op": failure.index,
                    "path": failure.path,
                    "detail": failure.detail,
                    "paths": conflict_paths(
                        &input.patch[failure.index],
                        base_value.as_ref(),
                        &head_value,
                    ),
                });
                return Ok(HandlerOutput::ok(TimelineApplyOut {
                    version: head_version,
                    revision_seq: head_version,
                    operation: json!({"kind": "dry_run", "ops": input.patch.len()}),
                    dry_run: true,
                    body: None,
                    conflict: Some(conflict),
                }));
            }
            let (status, code) = if failure.test {
                (409, "patch_test_failed")
            } else {
                (422, "invalid_patch")
            };
            return Err(ActionError::new(status, code, failure.detail));
        }
    };
    // The path checks above catch a direct edit; this post-image check catches a rewrite that
    // reaches a locked track through a broader path (a whole-`/tracks`, an `add` that replaces
    // the tracks member, or a root replace).
    if let Some(track) = locked_track_changed(&head_value, &candidate) {
        return Err(ActionError::new(
            409,
            "track_locked",
            format!("the track {track} is locked; unlock it before its clips change"),
        ));
    }
    // Id stability is a post-image property too: a broad replace that renames a clip id on an
    // unlocked track is refused like a direct id edit (§4.6).
    if let Some((track, clip_id)) = renamed_clip_id(&head_value, &candidate, &removed_ids) {
        return Err(ActionError::new(
            422,
            "id_not_assignable",
            format!(
                "the clip id {clip_id:?} disappears from the track {track} without an explicit remove; an id is stable and a patch may not rename it"
            ),
        ));
    }

    let mut body = typed_body(candidate, record.id, action)?;
    derive_duration(&mut body)
        .map_err(|detail| ActionError::new(422, "timeline_invalid", detail))?;
    validate_structural(&body)?;
    super::render::check_edit_supported(&body)?;
    validate_media_tx(&mut *tx, &ctx, &body).await?;

    let mut named_versions = named_versions_of(&record.meta, record.id)?;
    let new_seq = head_version + 1;
    if let Some(raw) = input.name_version.as_deref() {
        let name = raw.trim();
        if name.is_empty() {
            return Err(invalid(
                "name_version",
                "invalid_value",
                "a named version needs a name",
            ));
        }
        if named_versions.iter().any(|version| version.name == name) {
            return Err(ActionError::new(
                409,
                "name_exists",
                format!("the timeline already has a named version {name:?}"),
            ));
        }
        named_versions.push(NamedVersion {
            name: name.to_owned(),
            revision_seq: new_seq,
            created_by: ctx.actor_id.to_string(),
            created_at: Utc::now().to_rfc3339(),
        });
    }

    if input.dry_run {
        return Ok(HandlerOutput::ok(TimelineApplyOut {
            version: new_seq,
            revision_seq: new_seq,
            operation: json!({"kind": "dry_run", "ops": input.patch.len()}),
            dry_run: true,
            body: Some(body),
            conflict: None,
        }));
    }

    let operation = json!({"kind": "apply", "label": input.label, "ops": patch_value});
    let meta = studio_meta(&record.meta, &named_versions, operation.clone())?;
    let body_value = serde_json::to_value(&body).map_err(|_| ActionError::internal())?;
    let expected = expected_version_of(input.expected_version)?;
    let updated = write_timeline_version_tx(
        &mut *tx,
        &ctx,
        &record,
        expected,
        canonical_json(&body_value),
        content_hash(&body_value),
        meta,
        "updated",
        action,
        |current| {
            version_conflict(
                input.document_id,
                input.expected_version,
                current,
                &input.patch,
                base_value.as_ref(),
                &head_value,
            )
        },
    )
    .await?;
    let version = updated.version.get();
    Ok(HandlerOutput::ok(TimelineApplyOut {
        version,
        revision_seq: version,
        operation,
        dry_run: false,
        body: None,
        conflict: None,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

/// `studio.timeline_revert` input (§4.7).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineRevertIn {
    /// The timeline document.
    pub document_id: Uuid,
    /// The version the caller edited from; a revert still honours optimistic concurrency.
    pub expected_version: u64,
    /// The revision to copy; absent reverts to `head_seq − 1` (undo). A revert to the seq named
    /// by the head's `redo_seq` is a redo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_seq: Option<u64>,
    /// A human label for the revision's operation record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// `studio.timeline_revert` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelineRevertOut {
    /// The new version.
    pub version: u64,
    /// The new revision seq; equal to `version`.
    pub revision_seq: u64,
    /// The revision whose post-image was copied.
    pub restored_from_seq: u64,
}

/// Undo, or redo, by copying an earlier revision's post-image into a new version (§4.7).
#[crate::action(
    name = "studio.timeline_revert",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_timeline_revert(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TimelineRevertIn,
) -> Result<HandlerOutput<TimelineRevertOut>, ActionError> {
    let action = "studio.timeline_revert";
    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let head_version = record.version.get();
    let head_value = body_value_of(&record, action)?;
    if head_version != input.expected_version {
        return Err(version_mismatch(version_conflict(
            input.document_id,
            input.expected_version,
            head_version,
            &[],
            None,
            &head_value,
        )));
    }
    if head_version <= 1 {
        return Err(ActionError::new(
            409,
            "nothing_to_revert",
            "the timeline has no earlier revision to revert to",
        ));
    }
    let target = input.target_seq.unwrap_or(head_version - 1);
    if target == 0 || target >= head_version {
        return Err(invalid(
            "target_seq",
            "invalid_value",
            "the target must be an earlier revision seq",
        ));
    }
    let target_i32 = i32::try_from(target).map_err(|_| {
        invalid(
            "target_seq",
            "invalid_value",
            "the target is outside the revision range",
        )
    })?;
    let revision = store::document::get_revision_tx(&mut *tx, ctx.tenant, record.id, target_i32)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such revision"))?;
    let Some(body_text) = revision.content.get("body").and_then(Value::as_str) else {
        tracing::error!(document = %record.id, seq = target, "studio.timeline_revert: the revision has no body");
        return Err(ActionError::internal());
    };
    let body_text = body_text.to_owned();
    let body_value: Value = serde_json::from_str(&body_text).map_err(|error| {
        tracing::error!(%error, document = %record.id, seq = target, "studio.timeline_revert: the revision body does not parse");
        ActionError::internal()
    })?;
    let body_hash = content_hash(&body_value);
    let body = typed_body(body_value, record.id, action)?;
    validate_structural(&body)?;

    let redo = record
        .meta
        .pointer("/studio/last_operation/redo_seq")
        .and_then(Value::as_u64);
    let kind = if redo == Some(target) { "redo" } else { "undo" };
    let operation = if kind == "undo" {
        json!({"kind": "undo", "redo_seq": head_version, "label": input.label})
    } else {
        json!({"kind": "redo", "label": input.label})
    };
    let named_versions = named_versions_of(&record.meta, record.id)?;
    let meta = studio_meta(&record.meta, &named_versions, operation)?;
    let expected = expected_version_of(input.expected_version)?;
    let updated = write_timeline_version_tx(
        &mut *tx,
        &ctx,
        &record,
        expected,
        body_text,
        body_hash,
        meta,
        "restored",
        action,
        |current| {
            version_conflict(
                input.document_id,
                input.expected_version,
                current,
                &[],
                None,
                &head_value,
            )
        },
    )
    .await?;
    let version = updated.version.get();
    Ok(HandlerOutput::ok(TimelineRevertOut {
        version,
        revision_seq: version,
        restored_from_seq: target,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

/// `studio.timeline_revisions` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineRevisionsIn {
    /// The timeline document.
    pub document_id: Uuid,
    /// The page size; defaults to 50 and is clamped to 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

/// One entry in the timeline's history.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelineRevisionOut {
    /// The revision seq.
    pub seq: u64,
    /// The document version; equal to `seq`.
    pub version: u64,
    /// The revision writer's label (`created`, `updated`, `restored`).
    pub label: String,
    /// The operation record stored in the post-image (`meta.studio.last_operation`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub operation: Option<Value>,
    /// Who produced the version, when recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<String>,
    /// When the version was written (RFC 3339).
    pub created_at: String,
}

/// `studio.timeline_revisions` output: the history, newest first.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelineRevisionsOut {
    /// The timeline's revisions, newest version first.
    pub revisions: Vec<TimelineRevisionOut>,
}

/// List a timeline's revisions, newest first (§4.7: history is never deleted).
#[crate::action(
    name = "studio.timeline_revisions",
    version = 1,
    kind = "internal",
    scopes = ["studio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_timeline_revisions(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TimelineRevisionsIn,
) -> Result<HandlerOutput<TimelineRevisionsOut>, ActionError> {
    let action = "studio.timeline_revisions";
    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let limit = input.limit.unwrap_or(50).clamp(1, 200);
    let revisions =
        store::document::list_revisions_tx(&mut *tx, ctx.tenant, record.id, limit as i64)
            .await
            .map_err(|error| crate::documents::document_error(error, action))?;
    let revisions = revisions
        .into_iter()
        .map(|revision| TimelineRevisionOut {
            seq: u64::try_from(revision.seq).unwrap_or_default(),
            version: u64::try_from(revision.seq).unwrap_or_default(),
            label: revision.label,
            operation: revision
                .content
                .pointer("/meta/studio/last_operation")
                .cloned(),
            created_by: revision.author_id.map(|id| id.to_string()),
            created_at: revision.created_at.to_rfc3339(),
        })
        .collect();
    Ok(HandlerOutput::ok(TimelineRevisionsOut { revisions }))
}

/// `studio.timeline_restore` input (§4.7).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TimelineRestoreIn {
    /// The timeline document.
    pub document_id: Uuid,
    /// The version the caller edited from.
    pub expected_version: u64,
    /// The named version to copy.
    pub name: String,
    /// Move the name to the new revision; without it the name keeps its original seq.
    #[serde(default)]
    pub replace: bool,
}

/// `studio.timeline_restore` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct TimelineRestoreOut {
    /// The new version.
    pub version: u64,
    /// The new revision seq; equal to `version`.
    pub revision_seq: u64,
    /// The revision whose post-image was copied.
    pub restored_from_seq: u64,
}

/// Restore a named version by copying its post-image into a new version (§4.7).
#[crate::action(
    name = "studio.timeline_restore",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_timeline_restore(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: TimelineRestoreIn,
) -> Result<HandlerOutput<TimelineRestoreOut>, ActionError> {
    let action = "studio.timeline_restore";
    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let head_version = record.version.get();
    let head_value = body_value_of(&record, action)?;
    if head_version != input.expected_version {
        return Err(version_mismatch(version_conflict(
            input.document_id,
            input.expected_version,
            head_version,
            &[],
            None,
            &head_value,
        )));
    }
    let name = input.name.trim();
    if name.is_empty() {
        return Err(invalid(
            "name",
            "invalid_value",
            "a named version needs a name",
        ));
    }
    let mut named_versions = named_versions_of(&record.meta, record.id)?;
    let Some(position) = named_versions
        .iter()
        .position(|version| version.name == name)
    else {
        return Err(ActionError::resource_not_found("named version"));
    };
    let source_seq = named_versions[position].revision_seq;
    let source_i32 = i32::try_from(source_seq).map_err(|_| {
        tracing::error!(document = %record.id, %source_seq, "studio.timeline_restore: the named version points outside the revision range");
        ActionError::internal()
    })?;
    let revision = store::document::get_revision_tx(&mut *tx, ctx.tenant, record.id, source_i32)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| {
            tracing::error!(document = %record.id, %source_seq, "studio.timeline_restore: the named version's revision is gone");
            ActionError::internal()
        })?;
    let Some(body_text) = revision.content.get("body").and_then(Value::as_str) else {
        tracing::error!(document = %record.id, seq = source_seq, "studio.timeline_restore: the revision has no body");
        return Err(ActionError::internal());
    };
    let body_text = body_text.to_owned();
    let body_value: Value = serde_json::from_str(&body_text).map_err(|error| {
        tracing::error!(%error, document = %record.id, seq = source_seq, "studio.timeline_restore: the revision body does not parse");
        ActionError::internal()
    })?;
    let body_hash = content_hash(&body_value);
    let body = typed_body(body_value, record.id, action)?;
    validate_structural(&body)?;

    let new_seq = head_version + 1;
    if input.replace {
        named_versions[position].revision_seq = new_seq;
        named_versions[position].created_by = ctx.actor_id.to_string();
        named_versions[position].created_at = Utc::now().to_rfc3339();
    }
    let operation = json!({
        "kind": "restore",
        "name": name,
        "restored_from_seq": source_seq,
        "replace": input.replace,
    });
    let meta = studio_meta(&record.meta, &named_versions, operation)?;
    let expected = expected_version_of(input.expected_version)?;
    let updated = write_timeline_version_tx(
        &mut *tx,
        &ctx,
        &record,
        expected,
        body_text,
        body_hash,
        meta,
        "restored",
        action,
        |current| {
            version_conflict(
                input.document_id,
                input.expected_version,
                current,
                &[],
                None,
                &head_value,
            )
        },
    )
    .await?;
    let version = updated.version.get();
    Ok(HandlerOutput::ok(TimelineRestoreOut {
        version,
        revision_seq: version,
        restored_from_seq: source_seq,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}
