//! Typed reads and tick helpers for the M5V editor (video-editor-design §3–§4, §7).
//!
//! The panel reads `studio.project_get` and `studio.timeline_get` verbatim. The timeline body
//! stays a [`serde_json::Value`]: a patch is a path into that document, and round-tripping the
//! value preserves every field the panels do not edit (keyframes, effects, unknown members)
//! instead of dropping them on the next save.

use serde::Deserialize;
use serde_json::Value;

/// The one integer timebase (§4.1).
pub const TICKS_PER_SECOND: u64 = 90_000;

/// One video project as `studio.project_get` returns it.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProjectView {
    #[serde(default)]
    pub card: ProjectCard,
    #[serde(default)]
    pub timeline: Option<TimelinePointer>,
    #[serde(default)]
    pub media: Vec<MediaRow>,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub last_render: Option<Value>,
}

/// The `video_project` card and its `meta.studio` settings (§3.1).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ProjectCard {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: i64,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub settings: Value,
}

/// The one active timeline pointer. `studio.timeline_get` is the version authority; the
/// pointer's `version` is not read here.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TimelinePointer {
    #[serde(default)]
    pub id: String,
}

/// One media-bin document from `studio.project_get.media` (§3.3).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct MediaRow {
    #[serde(default)]
    pub document_id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub role: String,
    #[serde(default)]
    pub content_hash: Option<String>,
    #[serde(default)]
    pub version: i64,
}

/// The loaded timeline: the canonical body, its version (also the revision seq) and the named
/// versions (§4.7).
#[derive(Clone, Debug, Default)]
pub struct TimelineState {
    pub document_id: String,
    pub version: u64,
    pub body: Value,
    pub named_versions: Vec<Value>,
}

/// A selected clip, as its position in the body's `tracks` and `clips` arrays. The body is the
/// authority; a reload clamps a selection that no longer exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Selection {
    pub track: usize,
    pub clip: usize,
}

/// One present member from `studio.presence_list` (§9.3): the interval's heartbeat, not a
/// stored presence row.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct PresenceMember {
    #[serde(default)]
    pub user_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub last_seen: String,
}

/// One message thread from `messages.list`, anchored to the project card (§9.4).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ThreadRow {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub position_id: String,
}

/// One note in the project card's thread. A studio comment carries
/// `meta.studio = {"document_id","timecode_ticks","clip_id","track_id"}`; every other note is
/// still shown, just without a timecode.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct CommentRow {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub meta: Value,
    #[serde(default)]
    pub created_at: String,
}

impl CommentRow {
    /// The timeline tick the comment points at, when it is a studio comment.
    pub fn timecode_ticks(&self) -> Option<u64> {
        self.meta
            .pointer("/studio/timecode_ticks")
            .and_then(Value::as_u64)
    }

    /// The timeline document the comment names, when it is a studio comment.
    pub fn document_id(&self) -> Option<&str> {
        self.meta
            .pointer("/studio/document_id")
            .and_then(Value::as_str)
    }
}

/// The `studio.conflict/1` per-path diff a stale save carries (§4.7).
#[derive(Clone, Debug, Default)]
pub struct Conflict {
    pub base_version: u64,
    pub head_version: u64,
    pub paths: Vec<Value>,
    pub detail: String,
}

/// A timeline body's tracks, in explicit `index` order, with the original array position so a
/// patch path can still address the member the server holds.
pub fn ordered_tracks(body: &Value) -> Vec<(usize, Value)> {
    let mut tracks: Vec<(usize, Value)> = body
        .get("tracks")
        .and_then(Value::as_array)
        .map(|tracks| {
            tracks
                .iter()
                .enumerate()
                .map(|(position, track)| (position, track.clone()))
                .collect()
        })
        .unwrap_or_default();
    tracks.sort_by_key(|(position, track)| {
        (
            track.get("index").and_then(Value::as_u64).unwrap_or(0),
            *position,
        )
    });
    tracks
}

pub fn track_kind(track: &Value) -> &str {
    track.get("kind").and_then(Value::as_str).unwrap_or("")
}

pub fn track_name(track: &Value) -> &str {
    track.get("name").and_then(Value::as_str).unwrap_or("")
}

pub fn track_locked(track: &Value) -> bool {
    track
        .get("locked")
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

pub fn track_muted(track: &Value) -> bool {
    track.get("muted").and_then(Value::as_bool).unwrap_or(false)
}

pub fn clips(track: &Value) -> &[Value] {
    track
        .get("clips")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

pub fn captions(track: &Value) -> &[Value] {
    track
        .get("captions")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
}

pub fn clip_id(clip: &Value) -> &str {
    clip.get("id").and_then(Value::as_str).unwrap_or("")
}

/// The clip's timeline duration: `(source_out - source_in) * den / num` (§4.3).
pub fn clip_duration(clip: &Value) -> u64 {
    let source_in = integer(clip, "source_in_ticks");
    let source_out = integer(clip, "source_out_ticks");
    let numerator = clip
        .pointer("/speed/num")
        .and_then(Value::as_u64)
        .unwrap_or(1);
    let denominator = clip
        .pointer("/speed/den")
        .and_then(Value::as_u64)
        .unwrap_or(1);
    if source_out <= source_in || numerator == 0 || denominator == 0 {
        return 0;
    }
    let ticks =
        u128::from(source_out - source_in) * u128::from(denominator) / u128::from(numerator);
    u64::try_from(ticks).unwrap_or(u64::MAX)
}

pub fn integer(value: &Value, key: &str) -> u64 {
    value.get(key).and_then(Value::as_u64).unwrap_or(0)
}

pub fn number(value: &Value, key: &str) -> Option<f64> {
    value.get(key).and_then(Value::as_f64)
}

pub fn duration_ticks(body: &Value) -> u64 {
    body.get("duration_ticks")
        .and_then(Value::as_u64)
        .unwrap_or(0)
}

/// One frame in ticks, derived from the timeline's exact rational frame rate (§4.1).
pub fn frame_ticks(body: &Value) -> u64 {
    let numerator = body
        .pointer("/timebase/frame_rate/0")
        .and_then(Value::as_u64)
        .unwrap_or(30);
    let denominator = body
        .pointer("/timebase/frame_rate/1")
        .and_then(Value::as_u64)
        .unwrap_or(1);
    if numerator == 0 {
        return 3000;
    }
    let ticks = u128::from(TICKS_PER_SECOND) * u128::from(denominator) / u128::from(numerator);
    u64::try_from(ticks).unwrap_or(3000).max(1)
}

pub fn seconds(ticks: u64) -> f64 {
    ticks as f64 / TICKS_PER_SECOND as f64
}

/// `HH:MM:SS:FF` at the timeline's frame rate; `drop-frame` is deliberately not claimed.
pub fn timecode(body: &Value, ticks: u64) -> String {
    let numerator = body
        .pointer("/timebase/frame_rate/0")
        .and_then(Value::as_u64)
        .unwrap_or(30);
    let denominator = body
        .pointer("/timebase/frame_rate/1")
        .and_then(Value::as_u64)
        .unwrap_or(1);
    let fps = if denominator == 0 {
        30
    } else {
        numerator.div_ceil(denominator).max(1)
    };
    let total_frames = u128::from(ticks) * u128::from(numerator.max(1))
        / (u128::from(TICKS_PER_SECOND) * u128::from(denominator.max(1)));
    let total_frames = u64::try_from(total_frames).unwrap_or(u64::MAX);
    let frames = total_frames % fps;
    let total_seconds = total_frames / fps;
    let secs = total_seconds % 60;
    let minutes = (total_seconds / 60) % 60;
    let hours = total_seconds / 3600;
    format!("{hours:02}:{minutes:02}:{secs:02}:{frames:02}")
}

/// `m:ss.mmm`, the short label a lane uses.
pub fn short_time(ticks: u64) -> String {
    let total = seconds(ticks);
    let minutes = (total / 60.0).floor() as u64;
    let rest = total - minutes as f64 * 60.0;
    format!("{minutes}:{rest:06.3}")
}

pub fn short_hash(hash: Option<&String>) -> String {
    match hash {
        Some(hash) if hash.len() > 12 => format!("{}…", &hash[..12]),
        Some(hash) => hash.clone(),
        None => "—".to_owned(),
    }
}

/// A stable client-minted id (`clip_<uuid>` shape, §4.1) without a uuid dependency.
pub fn mint_id(prefix: &str) -> String {
    let now = js_sys::Date::now() as u64;
    let random = (js_sys::Math::random() * 1.0e12) as u64;
    format!("{prefix}_{now:x}{random:012x}")
}

/// The project settings' display summary (`studio.project/1`), never a guess when absent.
pub fn project_summary(settings: &Value) -> String {
    let width = settings.get("width").and_then(Value::as_u64).unwrap_or(0);
    let height = settings.get("height").and_then(Value::as_u64).unwrap_or(0);
    let fps_num = settings
        .pointer("/fps/0")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let fps_den = settings
        .pointer("/fps/1")
        .and_then(Value::as_u64)
        .unwrap_or(1);
    if width == 0 || height == 0 || fps_num == 0 {
        return "No project settings recorded.".to_owned();
    }
    let fps = fps_num as f64 / fps_den.max(1) as f64;
    format!("{width}×{height} at {fps:.3} fps")
}

/// The selected clip, with the body path prefixes the inspector patches.
pub fn selected_clip(body: &Value, selection: Selection) -> Option<Value> {
    body.get("tracks")
        .and_then(Value::as_array)
        .and_then(|tracks| tracks.get(selection.track))
        .and_then(|track| track.get("clips"))
        .and_then(Value::as_array)
        .and_then(|clips| clips.get(selection.clip))
        .cloned()
}

/// The clip under one tick on one track, if any.
pub fn clip_at(track: &Value, tick: u64) -> Option<usize> {
    clips(track).iter().position(|clip| {
        let start = integer(clip, "start_ticks");
        tick >= start && tick < start.saturating_add(clip_duration(clip))
    })
}

/// The first clip under the playhead across the tracks, in track order.
pub fn any_clip_at(body: &Value, tick: u64) -> Option<Selection> {
    for (position, track) in ordered_tracks(body) {
        if track_kind(&track) == "caption" {
            continue;
        }
        if let Some(clip) = clip_at(&track, tick) {
            return Some(Selection {
                track: position,
                clip,
            });
        }
    }
    None
}
