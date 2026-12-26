//! The typed render plan and its per-segment EDL.
//!
//! The plan is the executor's whole input: the action layer derives it from the timeline document
//! (never the executor — it may not invent a cut), the plan is stored as a document so it is
//! revisioned and downloadable, and the executor receives the JSON plus every source it names.
//!
//! One timebase: `TICKS_PER_SECOND = 90_000`, exact for 24, 25, 30, 50 and 60 fps and for
//! 30000/1001 (3003 ticks per frame), so no float drift enters a cut (video-editor-design §4.1).
//!
//! The segment cache key is the SHA-256 of the canonical JSON of the segment EDL plus the project
//! and encoder settings and the audio contract (§6.2). A changed clip changes exactly the keys of
//! the segments whose EDL changed, which is what makes a one-clip edit reuse nine segments of ten.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::preview;
use crate::common::CapabilityError;

/// The one timebase (video-editor-design §4.1).
pub const TICKS_PER_SECOND: u64 = 90_000;

/// The plan body schema this executor accepts.
pub const PLAN_SCHEMA: &str = "studio.render-plan/1";

/// The audio contract every final render is mastered to (§6.4/§6.5).
pub const MASTER_LUFS: f64 = -14.0;
/// The true-peak ceiling after mastering.
pub const MASTER_TRUE_PEAK_DB: f64 = -1.0;

/// The default project and encoder settings when the plan omits them.
pub const DEFAULT_WIDTH: u32 = 1920;
pub const DEFAULT_HEIGHT: u32 = 1080;
pub const DEFAULT_FPS: u32 = 30;
pub const DEFAULT_SAMPLE_RATE: u32 = 48_000;

fn invalid(message: impl Into<String>) -> CapabilityError {
    CapabilityError::Invalid(message.into())
}

/// How the burn-in renders a caption cue (§4).
///
/// A word-timed transcription is a `cue` by default: one subtitle for the whole phrase, so the
/// picture does not flicker one word at a time. Word timing is kept in the document and drives
/// only an explicitly selected `word` render; karaoke highlighting is refused until #2437
/// delivers it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptionMode {
    /// One subtitle per caption cue, clipped and re-timed to the segment (the default).
    #[default]
    Cue,
    /// One subtitle per word, in the word's spoken window.
    Word,
    /// Per-word highlighting; refused until #2437 delivers it.
    Karaoke,
}

/// The project and encoder settings; part of every cache key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Frame width, a positive even integer.
    #[serde(default = "default_width")]
    pub width: u32,
    /// Frame height, a positive even integer.
    #[serde(default = "default_height")]
    pub height: u32,
    /// Frames per second.
    #[serde(default = "default_fps")]
    pub fps: u32,
    /// Audio sample rate.
    #[serde(default = "default_sample_rate")]
    pub sample_rate: u32,
    /// The output name of a final timeline render; `render.mp4` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// How captions burn into the picture; `cue` when absent, so a plan written before the field
    /// existed renders readable phrases rather than a failure.
    #[serde(default)]
    pub caption_mode: CaptionMode,
    /// Integrated loudness target in LUFS the final audio master is normalised to; defaults to
    /// -14.0 LUFS and is omitted when default so old plan cache keys stay byte-compatible.
    #[serde(
        default = "default_master_lufs",
        skip_serializing_if = "is_default_master_lufs"
    )]
    pub master_lufs: f64,
    /// True-peak ceiling in dBTP the final audio master enforces; defaults to -1.0 dBTP and is
    /// omitted when default.
    #[serde(
        default = "default_true_peak_db",
        skip_serializing_if = "is_default_true_peak_db"
    )]
    pub true_peak_db: f64,
}

fn default_master_lufs() -> f64 {
    MASTER_LUFS
}

fn default_true_peak_db() -> f64 {
    MASTER_TRUE_PEAK_DB
}

fn is_default_master_lufs(value: &f64) -> bool {
    (*value - MASTER_LUFS).abs() < 1e-9
}

fn is_default_true_peak_db(value: &f64) -> bool {
    (*value - MASTER_TRUE_PEAK_DB).abs() < 1e-9
}

fn default_width() -> u32 {
    DEFAULT_WIDTH
}
fn default_height() -> u32 {
    DEFAULT_HEIGHT
}
fn default_fps() -> u32 {
    DEFAULT_FPS
}
fn default_sample_rate() -> u32 {
    DEFAULT_SAMPLE_RATE
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            fps: DEFAULT_FPS,
            sample_rate: DEFAULT_SAMPLE_RATE,
            name: None,
            caption_mode: CaptionMode::Cue,
            master_lufs: default_master_lufs(),
            true_peak_db: default_true_peak_db(),
        }
    }
}

impl Settings {
    /// Validate the project and encoder settings.
    pub fn validate(&self) -> Result<(), CapabilityError> {
        if self.width == 0 || !self.width.is_multiple_of(2) {
            return Err(invalid("settings.width must be a positive even integer"));
        }
        if self.height == 0 || !self.height.is_multiple_of(2) {
            return Err(invalid("settings.height must be a positive even integer"));
        }
        if self.fps == 0 || self.fps > 240 {
            return Err(invalid("settings.fps must be in [1, 240]"));
        }
        if !(8_000..=192_000).contains(&self.sample_rate) {
            return Err(invalid("settings.sample_rate must be in [8000, 192000]"));
        }
        if !self.master_lufs.is_finite() || !(-70.0..=-5.0).contains(&self.master_lufs) {
            return Err(invalid(
                "settings.master_lufs must be a finite loudness target in [-70, -5] LUFS",
            ));
        }
        if !self.true_peak_db.is_finite() || !(-9.0..=0.0).contains(&self.true_peak_db) {
            return Err(invalid(
                "settings.true_peak_db must be a finite true-peak ceiling in [-9, 0] dBTP",
            ));
        }
        if self.true_peak_db <= self.master_lufs {
            return Err(invalid(
                "settings.true_peak_db must be above settings.master_lufs",
            ));
        }
        Ok(())
    }
}

/// One source document the plan renders from. `name` is the work-directory input name the EDL's
/// clips reference; `sha256` is the exact bytes the EDL was built from, checked by the runner's
/// input download before dispatch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceRef {
    /// The work-dir input name.
    pub name: String,
    /// The source document id, when the source is a stored document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_id: Option<String>,
    /// The SHA-256 of the bytes the EDL was built from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

/// The partial range a render was asked for, in timeline ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub start_ticks: u64,
    pub end_ticks: u64,
}

impl Range {
    pub fn intersects(&self, segment: &Segment) -> bool {
        segment.start_ticks < self.end_ticks && segment.end_ticks > self.start_ticks
    }
}

/// One render plan: settings, the sources it consumes, and the ordered segment EDLs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// `studio.render-plan/1`; validated when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    /// Project and encoder settings.
    #[serde(default)]
    pub settings: Settings,
    /// Every source the EDLs name.
    #[serde(default)]
    pub sources: Vec<SourceRef>,
    /// The segments in timeline order; `index` is their position and concatenation order.
    pub segments: Vec<Segment>,
}

impl Plan {
    /// Parse and validate one plan.
    pub fn parse(bytes: &[u8]) -> Result<Self, CapabilityError> {
        let plan: Plan = serde_json::from_slice(bytes).map_err(|error| {
            invalid(format!(
                "the render plan is not studio.render-plan/1: {error}"
            ))
        })?;
        plan.validate()?;
        Ok(plan)
    }

    fn validate(&self) -> Result<(), CapabilityError> {
        if let Some(schema) = &self.schema
            && schema != PLAN_SCHEMA
        {
            return Err(invalid(format!(
                "the render plan names schema {schema:?}, not {PLAN_SCHEMA:?}"
            )));
        }
        self.settings.validate()?;
        if self.segments.is_empty() {
            return Err(invalid("the render plan carries no segments"));
        }
        let mut previous_start = 0_u64;
        let mut previous_end = 0_u64;
        for (position, segment) in self.segments.iter().enumerate() {
            let expected_index = position as u32;
            if segment.index != expected_index {
                return Err(invalid(format!(
                    "the render plan's segment indices must be 0..{} in order; found {} at position {expected_index}",
                    self.segments.len(),
                    segment.index
                )));
            }
            if segment.end_ticks <= segment.start_ticks {
                return Err(invalid(format!(
                    "segment {}: end_ticks must exceed start_ticks",
                    segment.index
                )));
            }
            if let Some(transition) = &segment.transition_in {
                if segment.index == 0 {
                    return Err(invalid(
                        "segment 0 cannot declare a transition_in: there is no previous segment",
                    ));
                }
                transition.validate(segment.index)?;
                let previous_ticks = previous_end - previous_start;
                let own_ticks = segment.end_ticks - segment.start_ticks;
                let shorter = previous_ticks.min(own_ticks);
                if u128::from(transition.duration_ticks) * 2 > u128::from(shorter) {
                    return Err(invalid(format!(
                        "segment {}: transition duration_ticks {} exceeds half the shorter adjacent segment ({shorter})",
                        segment.index, transition.duration_ticks
                    )));
                }
                let overlap_end = segment
                    .start_ticks
                    .checked_add(transition.duration_ticks)
                    .ok_or_else(|| {
                        invalid(format!(
                            "segment {}: transition_in start plus duration overflows",
                            segment.index
                        ))
                    })?;
                if overlap_end != previous_end {
                    return Err(invalid(format!(
                        "segment {}: a transition_in of {} ticks must overlap the previous segment by exactly its duration; start_ticks must be {}, not {}",
                        segment.index,
                        transition.duration_ticks,
                        previous_end.saturating_sub(transition.duration_ticks),
                        segment.start_ticks
                    )));
                }
            } else if segment.start_ticks < previous_end {
                return Err(invalid(format!(
                    "segment {} starts before the previous segment ends",
                    segment.index
                )));
            }
            previous_start = segment.start_ticks;
            previous_end = segment.end_ticks;
            segment.validate(&self.sources)?;
        }
        Ok(())
    }

    /// A render-time copy whose segment boundaries sit on whole frames of the plan's fps.
    ///
    /// The 30 fps encoder can only cut on a frame; fractional tick boundaries otherwise leave
    /// each segment's container duration rounded differently and the stream-copy concat
    /// accumulates the error. Snapping starts and ends to the nearest frame boundary keeps every
    /// segment a whole number of frames and the total within half a frame of the plan.
    pub fn frame_aligned(&self) -> Plan {
        let fps = u128::from(self.settings.fps.max(1));
        let ticks = u128::from(TICKS_PER_SECOND);
        let align = |value: u64| -> u64 {
            let frames = (u128::from(value) * fps + ticks / 2) / ticks;
            let boundary = (frames * ticks + fps / 2) / fps;
            u64::try_from(boundary).unwrap_or(u64::MAX)
        };
        let frame_ticks = u64::try_from((ticks + fps / 2) / fps).unwrap_or(1).max(1);
        let mut plan = self.clone();
        for segment in &mut plan.segments {
            let start = align(segment.start_ticks);
            let mut end = align(segment.end_ticks);
            if end <= start {
                end = start.saturating_add(frame_ticks);
            }
            segment.start_ticks = start;
            segment.end_ticks = end;
        }
        plan
    }

    /// The timeline duration in seconds: the sum of the segment durations minus every
    /// cross-segment `transition_in` overlap.
    pub fn duration_seconds(&self) -> f64 {
        let total_ticks: u64 = self
            .segments
            .iter()
            .map(|segment| segment.end_ticks - segment.start_ticks)
            .sum();
        let overlap_ticks: u64 = self
            .segments
            .iter()
            .filter_map(|segment| segment.transition_in.as_ref())
            .map(|transition| transition.duration_ticks)
            .sum();
        total_ticks.saturating_sub(overlap_ticks) as f64 / TICKS_PER_SECOND as f64
    }

    /// The segment cache key for one EDL under these settings (§6.2).
    pub fn segment_key(settings: &Settings, edl: &Edl) -> Result<String, CapabilityError> {
        let mut settings = settings.clone();
        settings.name = None; // the output name never changes the pixels
        let canonical = serde_json::json!({
            "audio_contract": {
                "master_lufs": settings.master_lufs,
                "true_peak_db": settings.true_peak_db,
                "sample_rate": settings.sample_rate,
            },
            "edl": edl,
            "encoder": {
                "video_codec": "h264",
                "crf": 18,
                "pix_fmt": "yuv420p",
                "audio_codec": "aac",
                "audio_bitrate": "192k",
            },
            "settings": settings,
        });
        let bytes = serde_json::to_vec(&canonical).map_err(|_| {
            CapabilityError::Failed("the segment cache key does not serialise".to_string())
        })?;
        Ok(hex(&Sha256::digest(&bytes)))
    }
}

/// One segment of the render, with its own EDL and cache key.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Segment {
    /// Position in the plan; also the concat order.
    pub index: u32,
    /// Timeline start tick.
    pub start_ticks: u64,
    /// Timeline end tick.
    pub end_ticks: u64,
    /// The cache key: SHA-256 of the canonical EDL + settings + audio contract.
    pub key: String,
    /// The work-dir input name of a cached segment artefact for this key, when one is offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_input: Option<String>,
    /// A visual crossfade INTO this segment from the previous one; the two segments overlap by
    /// `duration_ticks` on the timeline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_in: Option<Transition>,
    /// The segment's own EDL.
    pub edl: Edl,
}

impl Segment {
    /// Seconds the segment occupies.
    pub fn seconds(&self) -> f64 {
        (self.end_ticks - self.start_ticks) as f64 / TICKS_PER_SECOND as f64
    }

    /// Validate one segment against the plan's source list.
    pub fn validate(&self, sources: &[SourceRef]) -> Result<(), CapabilityError> {
        if self.key.len() != 64 || !self.key.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(invalid(format!(
                "segment {}: key must be a 64-character SHA-256 hex string",
                self.index
            )));
        }
        let known: Vec<&str> = sources.iter().map(|source| source.name.as_str()).collect();
        self.edl.validate(self.index, &known)
    }
}

/// One segment's EDL: its tracks and its caption cues, times relative to the timeline.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edl {
    /// Tracks in composition order: `video`, `overlay`, `audio`, `music`, `caption`.
    #[serde(default)]
    pub tracks: Vec<Track>,
    /// Caption cues (the `caption` track's cue list; a flat list is the v1 shape).
    #[serde(default)]
    pub captions: Vec<Cue>,
}

impl Edl {
    fn validate(&self, index: u32, sources: &[&str]) -> Result<(), CapabilityError> {
        let mut video = 0;
        for track in &self.tracks {
            match track.kind {
                TrackKind::Video => video += 1,
                TrackKind::Overlay | TrackKind::Audio | TrackKind::Music | TrackKind::Caption => {}
            }
            for clip in &track.clips {
                clip.validate(index, track.kind, sources)?;
            }
        }
        if self
            .tracks
            .iter()
            .any(|track| track.kind == TrackKind::Video)
            && video > 1
        {
            return Err(invalid(format!(
                "segment {index}: a render segment carries at most one video track"
            )));
        }
        let mut previous_end = 0_u64;
        for cue in &self.captions {
            cue.validate(index)?;
            if cue.start_ticks < previous_end {
                return Err(invalid(format!(
                    "segment {index}: caption cues must be sorted and non-overlapping"
                )));
            }
            previous_end = cue.end_ticks;
        }
        Ok(())
    }

    /// The video track's clips, in order.
    pub fn video_clips(&self) -> &[Clip] {
        self.tracks
            .iter()
            .find(|track| track.kind == TrackKind::Video)
            .map(|track| track.clips.as_slice())
            .unwrap_or(&[])
    }

    /// The first unmuted clip of a track kind (v1: one narration and one music clip per segment).
    pub fn single_clip(&self, kind: TrackKind) -> Option<&Clip> {
        self.tracks
            .iter()
            .filter(|track| track.kind == kind && !track.muted)
            .flat_map(|track| track.clips.iter())
            .next()
    }
}

/// One track of a segment EDL.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Track {
    pub kind: TrackKind,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub clips: Vec<Clip>,
}

/// The track kinds the segment graph composes (§4.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrackKind {
    Video,
    Overlay,
    Audio,
    Music,
    Caption,
}

/// A rational speed (§4.3): the timeline duration is the source window times `den / num`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Speed {
    /// Numerator; positive.
    pub num: u32,
    /// Denominator; positive.
    pub den: u32,
}

impl Default for Speed {
    fn default() -> Self {
        Self { num: 1, den: 1 }
    }
}

impl Speed {
    /// The source ticks one timeline span advances; `None` for a zero speed or an overflow.
    pub fn source_per_timeline(&self, timeline_ticks: u64) -> Option<u64> {
        if self.num == 0 {
            return None;
        }
        let ticks = u128::from(timeline_ticks) * u128::from(self.den) / u128::from(self.num);
        u64::try_from(ticks).ok()
    }
}

/// How a source aspect maps into its target frame (§4.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// Whole source visible.
    Contain,
    /// Fill the frame, cropping the overflow.
    #[default]
    Cover,
    /// Stretch to the frame.
    Stretch,
    /// No mapping (stills and title cards positioned by `transform`).
    None,
}

/// Normalised placement and scale (§4.3). `x`/`y` are offsets from the frame centre, in frame
/// widths/heights; `scale` multiplies the frame size the source is fitted into.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform {
    /// Horizontal offset from the centre, normalised to the frame width.
    #[serde(default)]
    pub x: f64,
    /// Vertical offset from the centre, normalised to the frame height.
    #[serde(default)]
    pub y: f64,
    /// Uniform scale; `1.0` is the frame size.
    #[serde(default = "default_scale")]
    pub scale: f64,
    /// Rotation in degrees (reserved; the preview compositor refuses a non-zero rotation).
    #[serde(default)]
    pub rotation_deg: f64,
}

fn default_scale() -> f64 {
    1.0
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

/// One clip: a source window placed on the timeline, with gain, fades and an optional transition.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clip {
    /// The work-dir input name of the clip's source.
    pub source: String,
    /// Trim inside the source.
    #[serde(default)]
    pub source_in_ticks: u64,
    /// Trim end inside the source; the source's own length when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_out_ticks: Option<u64>,
    /// Timeline placement.
    #[serde(default)]
    pub start_ticks: u64,
    /// Rational speed; absent means 1:1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<Speed>,
    /// Source-aspect mapping for picture tracks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,
    /// Picture placement for overlay tracks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<Transform>,
    /// Picture opacity, `0.0..=1.0`, for overlay tracks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    /// Linear gain for audio tracks.
    #[serde(default = "default_volume")]
    pub volume: f64,
    /// Gain fade-in at the clip head.
    #[serde(default)]
    pub fade_in_ticks: u64,
    /// Gain fade-out at the clip tail.
    #[serde(default)]
    pub fade_out_ticks: u64,
    /// A visual crossfade INTO this clip from the previous one (video tracks).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transition_in: Option<Transition>,
    /// For music tracks: the track kind whose signal ducks this clip (v1: `"audio"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duck_under: Option<String>,
    /// The duck depth in dB (negative); −12 dB by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duck_db: Option<f64>,
}

fn default_volume() -> f64 {
    1.0
}

impl Clip {
    fn validate(
        &self,
        index: u32,
        kind: TrackKind,
        sources: &[&str],
    ) -> Result<(), CapabilityError> {
        if self.source.is_empty() {
            return Err(invalid(format!(
                "segment {index}: a clip names no source input"
            )));
        }
        // A plan with no `sources` list is the work-dir contract: the clip names a file the job
        // was given. When the plan does list its sources, a clip may only name one of them.
        if !sources.is_empty() && !sources.contains(&self.source.as_str()) {
            return Err(invalid(format!(
                "segment {index}: clip source {:?} is not in the plan's sources",
                self.source
            )));
        }
        if let Some(out) = self.source_out_ticks
            && out <= self.source_in_ticks
        {
            // A still image is held for its declared source window, so a zero window renders
            // nothing at all. Refuse it by name rather than let the renderer silently drop it.
            if preview::is_still(&self.source) {
                return Err(CapabilityError::refused(
                    "still_clip_duration_required",
                    format!(
                        "segment {index}: still image {:?} declares no visible duration; an image clip needs a positive source window",
                        self.source
                    ),
                ));
            }
            return Err(invalid(format!(
                "segment {index}: clip {:?} has source_out_ticks at or before source_in_ticks",
                self.source
            )));
        }
        if !(0.0..=2.0).contains(&self.volume) {
            return Err(invalid(format!(
                "segment {index}: clip {:?} volume must be in [0.0, 2.0]",
                self.source
            )));
        }
        if let Some(speed) = &self.speed
            && (speed.num == 0 || speed.den == 0)
        {
            return Err(invalid(format!(
                "segment {index}: clip {:?} has a zero speed component",
                self.source
            )));
        }
        if let Some(opacity) = self.opacity
            && !(0.0..=1.0).contains(&opacity)
        {
            return Err(invalid(format!(
                "segment {index}: clip {:?} opacity must be in [0.0, 1.0]",
                self.source
            )));
        }
        if let Some(transform) = &self.transform {
            if !transform.x.is_finite()
                || !transform.y.is_finite()
                || !transform.scale.is_finite()
                || !transform.rotation_deg.is_finite()
            {
                return Err(invalid(format!(
                    "segment {index}: clip {:?} transform must be finite",
                    self.source
                )));
            }
            if transform.scale <= 0.0 {
                return Err(invalid(format!(
                    "segment {index}: clip {:?} transform.scale must be positive",
                    self.source
                )));
            }
            if kind == TrackKind::Video && transform.rotation_deg != 0.0 {
                // The final video-track compositor has no rotation pass; refuse it by name rather
                // than render the unrotated source.
                return Err(CapabilityError::refused(
                    "video_rotation_unsupported",
                    format!(
                        "segment {index}: video clip {:?} declares a rotation; the final compositor may not silently drop it",
                        self.source
                    ),
                ));
            }
        }
        if let Some(transition) = &self.transition_in {
            transition.validate(index)?;
        }
        Ok(())
    }
}

/// A crossfade INTO a clip from the previous one; types map to ffmpeg `xfade` transitions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transition {
    /// `fade` (or `dissolve`), `wipeleft` or `slideright`.
    #[serde(default = "default_transition_kind")]
    pub kind: String,
    /// The overlap length in ticks.
    pub duration_ticks: u64,
}

fn default_transition_kind() -> String {
    "fade".to_string()
}

impl Transition {
    fn validate(&self, index: u32) -> Result<(), CapabilityError> {
        match self.kind.as_str() {
            "fade" | "dissolve" | "wipeleft" | "slideright" => {}
            other => {
                return Err(CapabilityError::refused(
                    "transition_not_supported",
                    format!(
                        "segment {index}: transition type {other:?} is not one of fade, dissolve, wipeleft, slideright"
                    ),
                ));
            }
        }
        if self.duration_ticks == 0 {
            return Err(invalid(format!(
                "segment {index}: a transition needs a positive duration_ticks"
            )));
        }
        Ok(())
    }

    /// The ffmpeg `xfade` transition name.
    pub fn xfade_name(&self) -> &'static str {
        match self.kind.as_str() {
            "dissolve" => "fade",
            "wipeleft" => "wipeleft",
            "slideright" => "slideright",
            _ => "fade",
        }
    }
}

/// One caption cue with optional word timing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cue {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub start_ticks: u64,
    pub end_ticks: u64,
    pub text: String,
    /// Word-level timing; an explicit `caption_mode: word` burns these as per-word cues, while
    /// the default `cue` mode burns the whole phrase and keeps these timings unused.
    #[serde(default)]
    pub words: Vec<Word>,
}

impl Cue {
    fn validate(&self, index: u32) -> Result<(), CapabilityError> {
        if self.end_ticks <= self.start_ticks {
            return Err(invalid(format!(
                "segment {index}: a caption cue must end after it starts"
            )));
        }
        if self.text.trim().is_empty() {
            return Err(invalid(format!(
                "segment {index}: a caption cue carries no text"
            )));
        }
        let mut previous_end = self.start_ticks;
        for word in &self.words {
            if word.end_ticks <= word.start_ticks
                || word.start_ticks < self.start_ticks
                || word.end_ticks > self.end_ticks
                || word.start_ticks < previous_end
            {
                return Err(invalid(format!(
                    "segment {index}: caption words must lie inside their cue, in order"
                )));
            }
            previous_end = word.end_ticks;
        }
        Ok(())
    }
}

/// One word's timing inside its cue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    pub text: String,
    pub start_ticks: u64,
    pub end_ticks: u64,
}

/// The ticks a segment-local timeline offset represents.
pub fn ticks_to_seconds(ticks: u64) -> f64 {
    ticks as f64 / TICKS_PER_SECOND as f64
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edl_with_volume(volume: f64) -> Edl {
        Edl {
            tracks: vec![Track {
                kind: TrackKind::Video,
                muted: false,
                hidden: false,
                clips: vec![Clip {
                    source: "a.mp4".to_string(),
                    source_in_ticks: 0,
                    source_out_ticks: Some(90_000),
                    start_ticks: 0,
                    speed: None,
                    fit: None,
                    transform: None,
                    opacity: None,
                    volume,
                    fade_in_ticks: 0,
                    fade_out_ticks: 0,
                    transition_in: None,
                    duck_under: None,
                    duck_db: None,
                }],
            }],
            captions: vec![],
        }
    }

    /// A changed clip changes exactly its segment's key; an unchanged EDL keeps its key.
    #[test]
    fn a_changed_edl_changes_the_key_by_itself() {
        let settings = Settings::default();
        let one = Plan::segment_key(&settings, &edl_with_volume(1.0)).expect("key");
        let same = Plan::segment_key(&settings, &edl_with_volume(1.0)).expect("key");
        let changed = Plan::segment_key(&settings, &edl_with_volume(0.5)).expect("key");
        assert_eq!(one, same, "the same EDL and settings key identically");
        assert_ne!(one, changed, "a changed clip changes the key");
        assert_eq!(one.len(), 64);
    }

    /// The audio contract accepts exactly the ranges the ffmpeg filters the executors emit
    /// support: loudnorm I in [-70, -5] and TP in [-9, 0], with the ceiling above the target.
    #[test]
    fn audio_contract_bounds_match_the_executor_filters() {
        let mut settings = Settings::default();
        assert!(
            settings.validate().is_ok(),
            "defaults are inside the ffmpeg ranges"
        );
        settings.master_lufs = -4.0;
        assert!(
            settings.validate().is_err(),
            "loudnorm rejects an integrated target above -5 LUFS"
        );
        settings.master_lufs = -14.0;
        settings.true_peak_db = -10.0;
        assert!(
            settings.validate().is_err(),
            "loudnorm rejects a true-peak target below -9 dBTP"
        );
        settings.true_peak_db = 0.5;
        assert!(
            settings.validate().is_err(),
            "a positive true-peak ceiling is refused"
        );
        settings.master_lufs = -70.0;
        settings.true_peak_db = -9.0;
        assert!(settings.validate().is_ok(), "the lower bounds are accepted");
    }

    /// The plan's segments must be indexed 0..n in order; a gap or a reordering is refused.
    #[test]
    fn segment_indices_are_checked() {
        let bytes = serde_json::to_vec(&serde_json::json!({
            "segments": [
                {"index": 1, "start_ticks": 0, "end_ticks": 90_000, "key": "a".repeat(64), "edl": {"tracks": [], "captions": []}}
            ]
        }))
        .expect("json");
        let error = Plan::parse(&bytes).expect_err("a mis-indexed plan is refused");
        assert!(error.to_string().contains("indices"), "{error}");
    }
}
