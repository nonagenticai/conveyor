#![forbid(unsafe_code)]
//! M5V W6 — the composed preview and the render status (video-editor-design §5.2, §6.3–§6.4,
//! §7.6).
//!
//! `studio.preview_render` is one action over the existing `media.render_segment` executor kind:
//! the action layer is the only place that reads the timeline, checks the caller's version and
//! derives the segment EDL (§6.1's "the executor may not invent a cut"), and it enqueues the
//! segment at `quality:"preview"`. The window is the frame at `at_ticks` widened by the declared
//! ±1 frame tolerance, so the composed window always contains a frame at the requested instant.
//!
//! A proxy is preferred per source (§7.6): when the media document has an active `proxy`
//! attachment the executor downloads that instead of the original, and when it does not the
//! preview falls back to the original and says so in the output — it never blocks the edit.
//!
//! `studio.render_status` reads the durable job ledger (`jobs.get`'s transaction-scoped read) and
//! projects it as the panel's state: queued, rendering, succeeded or failed. Preview jobs create
//! no `export` document (only a final render does, §6.4), so `output_document_id` stays absent;
//! the frame is the job's declared artefact.
//!
//! W8 adds the export half (§5.2 actions 13/15, §6.1, §6.6). `studio.render_start` derives the
//! whole `studio.render-plan/1` plan in the action layer — segments bounded by the project's
//! `segment_max_ticks`, each segment's EDL and canonical cache key — stores the plan as a
//! document the executor downloads by id, and enqueues `media.render_timeline` at
//! `quality:"final"`. `studio.render_finalize` verifies the attempt's declared artefact against
//! the plan and the result, then in one transaction creates the segment attachments, the
//! `export` render document, the `studio.render-report/1` report and the `conveyor.delivery/1`
//! manifest, and records `meta.studio.last_render` on the timeline as a new revision.

use std::collections::{BTreeMap, BTreeSet};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::compare::{canonical_json, content_hash};
use conveyor_store as store;
use conveyor_store::document::{DocumentFilter, DocumentPage, DocumentRecord, NewDocument};
use schemars::JsonSchema;

use crate::invoke::ActionError;
use crate::invoke::HandlerCtx;
use crate::spec::HandlerOutput;

use super::project::{ProjectSettings, settings_from_card};
use super::timeline::{
    Clip, Cue, CueStyle, Effect, Fit, TICKS_PER_SECOND, TimelineBody, Track, TrackKind, Transition,
    TransitionKind, body_value_of, timeline_record_tx,
};

/// The preview document schema an attachment would carry, if a later slice stores one.
pub const PREVIEW_SCHEMA: &str = "studio.preview/1";

/// The declared frame tolerance (§6.4): the composed frame lands within one frame.
pub const FRAME_TOLERANCE: u64 = 1;
/// The longest scrubbing window (§7.6): a longer range is a preview timeline render.
pub const MAX_WINDOW_TICKS: u64 = 5 * TICKS_PER_SECOND as u64;
/// The preview encoder cap (§6.4): a composed preview is at most 960×540.
const PREVIEW_MAX_WIDTH: u32 = 960;

fn invalid(field: &str, detail: impl Into<String>) -> ActionError {
    crate::control::invalid(field, "invalid_value", detail)
}

/// A typed field-scoped refusal for a timeline construct the final render executor's segment
/// EDL cannot represent. It is refused rather than dropped from the EDL and cache key.
fn unsupported_render_field(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![crate::spec::FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

/// The standard §4.4 cue style `studio.caption_transcribe` mints and the executor's fixed
/// burn-in contract renders: white bottom captions wrapped at 42 characters. The executor's
/// segment EDL `Cue` carries no style member, so any other style is refused by field instead
/// of being silently dropped.
fn is_supported_cue_style(style: &CueStyle) -> bool {
    style.font.eq_ignore_ascii_case("Inter")
        && style.size_pt == 48.0
        && style.color.eq_ignore_ascii_case("#FFFFFF")
        && style.background.eq_ignore_ascii_case("#00000099")
        && style.position.eq_ignore_ascii_case("bottom")
        && style.max_chars_per_line == 42
}

/// Refuse clip effects, keyframes, duck envelopes and non-standard cue styles the final render
/// executor cannot apply. With `require_transition_adjacency`, also prove every
/// `clip.transition_out` has an adjacent next clip that can receive it as the executor's
/// `transition_in` (the edit-time check leaves adjacency to the render, because a later patch
/// may still add the next clip).
fn check_supported_fields(
    body: &TimelineBody,
    require_transition_adjacency: bool,
) -> Result<(), ActionError> {
    for (track_index, track) in body.tracks.iter().enumerate() {
        for (cue_index, cue) in track.captions.iter().enumerate() {
            if !is_supported_cue_style(&cue.style) {
                return Err(unsupported_render_field(
                    &format!("tracks[{track_index}].captions[{cue_index}].style"),
                    "caption_style_unsupported",
                    format!(
                        "cue {:?} requests a caption style the final executor cannot apply \
                         (font {:?}, size_pt {}, color {:?}, background {:?}, position {:?}, \
                         max_chars_per_line {}); the executor burn-in renders the standard style \
                         (Inter 48pt #FFFFFF on #00000099, bottom, 42 chars)",
                        cue.id,
                        cue.style.font,
                        cue.style.size_pt,
                        cue.style.color,
                        cue.style.background,
                        cue.style.position,
                        cue.style.max_chars_per_line
                    ),
                ));
            }
        }
        for (clip_index, clip) in track.clips.iter().enumerate() {
            if !clip.effects.is_empty() {
                let kinds: Vec<&str> = clip
                    .effects
                    .iter()
                    .map(|effect| match effect {
                        Effect::Grade { .. } => "grade",
                        Effect::KenBurns { .. } => "ken_burns",
                        Effect::Title { .. } => "title",
                    })
                    .collect();
                return Err(unsupported_render_field(
                    &format!("tracks[{track_index}].clips[{clip_index}].effects"),
                    "effects_unsupported",
                    format!(
                        "clip {:?} carries effects [{}]; the final render executor's segment EDL \
                         has no effects member and cannot apply them",
                        clip.id,
                        kinds.join(", ")
                    ),
                ));
            }
            if !clip.keyframes.is_empty() {
                return Err(unsupported_render_field(
                    &format!("tracks[{track_index}].clips[{clip_index}].keyframes"),
                    "keyframes_unsupported",
                    format!(
                        "clip {:?} carries {} keyframe(s); the final render executor's segment \
                         EDL has no keyframes member and cannot apply them",
                        clip.id,
                        clip.keyframes.len()
                    ),
                ));
            }
            if clip.duck_attack_ticks.is_some() || clip.duck_release_ticks.is_some() {
                return Err(unsupported_render_field(
                    &format!("tracks[{track_index}].clips[{clip_index}]"),
                    "duck_envelope_unsupported",
                    format!(
                        "clip {:?} declares duck_attack_ticks/duck_release_ticks; the final \
                         render executor's EDL carries only duck_under and duck_db",
                        clip.id
                    ),
                ));
            }
        }
        if require_transition_adjacency {
            for (clip_index, clip) in track.clips.iter().enumerate() {
                let Some(out) = &clip.transition_out else {
                    continue;
                };
                if out.kind == TransitionKind::Cut {
                    // A cut is the default no-op edge; there is nothing to render or carry.
                    continue;
                }
                let field = format!("tracks[{track_index}].clips[{clip_index}].transition_out");
                if out.kind == TransitionKind::DipToBlack {
                    return Err(unsupported_render_field(
                        &field,
                        "transition_unsupported",
                        "the final executor cannot render a dip-to-black transition",
                    ));
                }
                let Some((_, end)) = clip_span(clip) else {
                    return Err(unsupported_render_field(
                        &field,
                        "transition_out_unsupported",
                        format!(
                            "clip {:?} has no positive timeline span for its transition_out",
                            clip.id
                        ),
                    ));
                };
                let next = track.clips.iter().enumerate().find(|(other_index, other)| {
                    *other_index != clip_index
                        && clip_span(other).is_some_and(|(start, _)| start == end)
                });
                let Some((_, next_clip)) = next else {
                    return Err(unsupported_render_field(
                        &field,
                        "transition_out_unsupported",
                        format!(
                            "clip {:?} carries a transition_out but no adjacent next clip on its \
                             track can receive it as the executor's transition_in",
                            clip.id
                        ),
                    ));
                };
                if next_clip.transition_in.is_some() {
                    return Err(unsupported_render_field(
                        &field,
                        "transition_conflict",
                        format!(
                            "clip {:?} carries a transition_out while the adjacent next clip \
                             {:?} also declares transition_in; the executor renders one \
                             transition at that cut",
                            clip.id, next_clip.id
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

/// The render-time gate: everything in the timeline the final EDL can render must be carried,
/// and anything else is refused by field before a plan or job exists.
pub(crate) fn check_render_supported(body: &TimelineBody) -> Result<(), ActionError> {
    check_supported_fields(body, true)
}

/// The edit-time gate (`studio.timeline_apply`): refuse unsupported effect/keyframe/style
/// values up front; transition_out adjacency is checked at render time so a clip may be added
/// before the adjacent clip that receives its transition.
pub(crate) fn check_edit_supported(body: &TimelineBody) -> Result<(), ActionError> {
    check_supported_fields(body, false)
}

/// `studio.preview_render` input (§5.2 action 12).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PreviewRenderIn {
    /// The `timeline` document.
    pub document_id: Uuid,
    /// The version the panel loaded; a stale request is refused before a job exists.
    pub expected_version: u64,
    /// The playhead, in 90 kHz ticks.
    pub at_ticks: u64,
    /// The window length; absent means one frame. Capped at five seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_ticks: Option<u64>,
}

/// `studio.preview_render` output (§5.2 action 12).
///
/// `frame_document_id` is absent for the preview path: a preview is a job artefact, never an
/// `export` document (§6.4). `proxied` and `fell_back` are the §7.6 fallback the panel must be
/// able to state.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct PreviewRenderOut {
    /// The `media.render_segment` job the runner executes.
    pub job_id: Uuid,
    /// The stored frame document, when a later slice stores one instead of an artefact.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_document_id: Option<Uuid>,
    /// The requested instant.
    pub at_ticks: u64,
    /// The composed window, with its tolerance frames.
    pub start_ticks: u64,
    /// The window's exclusive end.
    pub end_ticks: u64,
    /// Whether every video source was served from its proxy.
    pub proxied: bool,
    /// Whether at least one video source had no proxy and used the original.
    pub fell_back: bool,
}

/// `studio.render_status` input (§5.2 action 14).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderStatusIn {
    /// The job ledger row.
    pub job_id: Uuid,
}

/// `studio.render_status` output (§5.2 action 14).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RenderStatusOut {
    /// `queued`, `rendering`, `succeeded` or `failed`.
    pub state: String,
    /// Segments the executed attempt has finished; `0` while the job is queued.
    pub segments_done: u32,
    /// Segments the attempt was asked to render.
    pub segments_total: u32,
    /// The render output document, when a finalize wrote one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_document_id: Option<Uuid>,
    /// The executor's last error, when the attempt failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// One source a preview will download: the media document and whether its proxy was chosen.
#[derive(Clone, Debug)]
struct Source {
    document_id: Uuid,
    content_type: String,
    /// The EDL's reference: `inputs/<leaf>`, where the runner downloads a declared input.
    input: String,
    /// The declared input name: one plain file name, the route's own path segment.
    declared: String,
    proxied: bool,
}

/// The extension a work-dir input needs so ffmpeg recognises the container.
fn extension(content_type: &str) -> Option<&'static str> {
    match content_type {
        "video/mp4" => Some("mp4"),
        "video/quicktime" => Some("mov"),
        "video/webm" => Some("webm"),
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/gif" => Some("gif"),
        // Audio containers the final render mixes into its output.
        "audio/wav" => Some("wav"),
        "audio/mpeg" => Some("mp3"),
        "audio/aac" => Some("aac"),
        "audio/mp4" => Some("m4a"),
        "audio/x-m4a" => Some("m4a"),
        "audio/flac" => Some("flac"),
        _ => None,
    }
}

/// The picture source a clip names, resolved to its document and (when present) its proxy.
async fn resolve_source(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    media_id: Uuid,
    action: &str,
) -> Result<(Uuid, String, bool), ActionError> {
    let media = store::document::get_document_tx(&mut *tx, ctx.tenant, media_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such media document"))?;
    if media.status != "active" || media.object_key.is_none() {
        return Err(ActionError::new(
            422,
            "media_unavailable",
            format!("media document {media_id} is not active or has no stored bytes"),
        ));
    }
    let content_type = media
        .meta
        .get("content_type")
        .and_then(Value::as_str)
        .unwrap_or("application/octet-stream")
        .to_owned();
    if !(content_type.starts_with("video/") || content_type.starts_with("image/")) {
        return Err(ActionError::new(
            422,
            "media_not_picture",
            format!("media document {media_id} is {content_type}, not a picture source"),
        ));
    }

    // §7.6: a video source prefers its proxy; an image has none and uses the original.
    let proxy = if content_type.starts_with("video/") {
        let (rows, _) = store::document::list_documents_tx(
            &mut *tx,
            ctx.tenant,
            &DocumentFilter {
                parent_document_id: Some(media_id),
                ..DocumentFilter::default()
            },
            &DocumentPage::new(50),
        )
        .await
        .map_err(|error| crate::documents::document_error(error, action))?;
        rows.into_iter().find(|row| {
            row.status == "active"
                && row.object_key.is_some()
                && row.meta.pointer("/studio/role").and_then(Value::as_str) == Some("proxy")
        })
    } else {
        None
    };
    if let Some(proxy) = proxy {
        let proxy_type = proxy
            .meta
            .get("content_type")
            .and_then(Value::as_str)
            .unwrap_or("video/mp4")
            .to_owned();
        return Ok((proxy.id, proxy_type, true));
    }
    Ok((media_id, content_type, false))
}

/// The canonical segment key: preview is never cached, but the executor validates the field as a
/// SHA-256 and the key still names exactly what this action derived.
fn segment_key(edl: &Value, settings: &Value) -> String {
    let canonical = canonical_json(&json!({"edl": edl, "settings": settings}));
    crate::spec::sha256_hex(canonical.as_bytes())
}

/// The preview encoder's integer cadence from the project's rational frame rate.
fn integer_fps(fps: [u32; 2]) -> u32 {
    if fps[0] == 0 || fps[1] == 0 {
        return 30;
    }
    ((u64::from(fps[0]) + u64::from(fps[1]) / 2) / u64::from(fps[1])).clamp(1, 240) as u32
}

/// The ticks in one frame at the project's rational cadence.
fn frame_ticks(fps: [u32; 2]) -> u64 {
    if fps[0] == 0 {
        return TICKS_PER_SECOND as u64 / 30;
    }
    (TICKS_PER_SECOND as u64 * u64::from(fps[1]) / u64::from(fps[0])).max(1)
}

/// The frame-aligned window with the declared tolerance frames (§6.4).
fn preview_window(
    at_ticks: u64,
    window_ticks: Option<u64>,
    duration_ticks: u64,
    fps: [u32; 2],
) -> Result<(u64, u64), ActionError> {
    let frame = frame_ticks(fps);
    let requested = window_ticks.unwrap_or(frame);
    if requested == 0 {
        return Err(invalid("window_ticks", "must be positive"));
    }
    if requested > MAX_WINDOW_TICKS {
        return Err(invalid(
            "window_ticks",
            format!("{requested} exceeds the {MAX_WINDOW_TICKS}-tick scrubbing cap"),
        ));
    }
    if duration_ticks == 0 || at_ticks >= duration_ticks {
        return Err(ActionError::new(
            422,
            "preview_empty",
            "the timeline has no picture at this time",
        ));
    }
    let centre = at_ticks - at_ticks % frame;
    let half = requested / 2;
    let aligned = centre.saturating_sub(half - half % frame);
    let start = aligned.saturating_sub(frame * FRAME_TOLERANCE);
    let end = (aligned + requested + frame * FRAME_TOLERANCE)
        .min(duration_ticks.saturating_add(frame * FRAME_TOLERANCE));
    Ok((start, end))
}

/// A clip's timeline span: the source window times `den / num` from the clip's start.
fn clip_span(clip: &Clip) -> Option<(u64, u64)> {
    if clip.speed.num == 0 || clip.speed.den == 0 {
        return None;
    }
    let source = clip.source_out_ticks.saturating_sub(clip.source_in_ticks);
    let timeline = (u128::from(source) * u128::from(clip.speed.den) / u128::from(clip.speed.num))
        .try_into()
        .ok()?;
    Some((clip.start_ticks, clip.start_ticks.saturating_add(timeline)))
}

/// The picture clips a window intersects, in track order, with their resolved sources.
fn picture_clips(body: &TimelineBody, start: u64, end: u64) -> Vec<(&Clip, bool)> {
    let mut tracks: Vec<_> = body.tracks.iter().collect();
    tracks.sort_by_key(|track| track.index);
    let mut out = Vec::new();
    for track in tracks {
        if track.hidden {
            continue;
        }
        let overlay = match track.kind {
            TrackKind::Video => false,
            TrackKind::Overlay => true,
            _ => continue,
        };
        for clip in &track.clips {
            if clip_span(clip)
                .is_some_and(|(clip_start, clip_end)| clip_end > start && clip_start < end)
            {
                out.push((clip, overlay));
            }
        }
    }
    out
}

/// The segment a preview request renders, its declared inputs and the proxy outcome.
struct PreviewSegment {
    /// The closed `media.render_segment` params.
    params: Value,
    /// The declared input name → document id map the runner fetches.
    documents: BTreeMap<String, Uuid>,
    /// Every video source was served from its proxy.
    proxied: bool,
    /// At least one video source had no proxy and used the original.
    fell_back: bool,
}

/// Build the `media.render_segment` params and its input map.
async fn preview_segment(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    body: &TimelineBody,
    settings: &ProjectSettings,
    start: u64,
    end: u64,
    action: &str,
) -> Result<PreviewSegment, ActionError> {
    let clips = picture_clips(body, start, end);
    if clips.is_empty() {
        return Err(ActionError::new(
            422,
            "preview_empty",
            "the timeline has no picture at this time",
        ));
    }

    // Resolve each distinct media document once, then name its work-dir input.
    let mut sources: BTreeMap<Uuid, Source> = BTreeMap::new();
    for (clip, _) in &clips {
        if sources.contains_key(&clip.media_document_id) {
            continue;
        }
        let (document_id, content_type, proxied) =
            resolve_source(&mut *tx, ctx, clip.media_document_id, action).await?;
        let extension = extension(&content_type).ok_or_else(|| {
            ActionError::new(
                422,
                "media_unsupported",
                format!(
                    "media document {document_id} is {content_type}, which the preview cannot read"
                ),
            )
        })?;
        let declared = format!("preview-{}.{}", sources.len(), extension);
        sources.insert(
            clip.media_document_id,
            Source {
                document_id,
                content_type,
                input: format!("inputs/{declared}"),
                declared,
                proxied,
            },
        );
    }

    let mut video_sources = 0usize;
    let mut proxied_sources = 0usize;
    let mut edl_tracks: Vec<Value> = Vec::new();
    let mut documents: BTreeMap<String, Uuid> = BTreeMap::new();
    for kind in [TrackKind::Video, TrackKind::Overlay] {
        let kind_clips: Vec<&Clip> = clips
            .iter()
            .filter(|(_, overlay)| *overlay == (kind == TrackKind::Overlay))
            .map(|(clip, _)| *clip)
            .collect();
        if kind_clips.is_empty() {
            continue;
        }
        let mut serialised = Vec::with_capacity(kind_clips.len());
        for clip in kind_clips {
            let source = sources
                .get(&clip.media_document_id)
                .expect("every clip's source was resolved");
            documents
                .entry(source.declared.clone())
                .or_insert(source.document_id);
            if source.content_type.starts_with("video/") {
                video_sources += 1;
                if source.proxied {
                    proxied_sources += 1;
                }
            }
            let fit = clip.fit;
            serialised.push(json!({
                "source": source.input.clone(),
                "source_in_ticks": clip.source_in_ticks,
                "source_out_ticks": clip.source_out_ticks,
                "start_ticks": clip.start_ticks,
                "speed": clip.speed,
                "fit": fit,
                "transform": clip.transform,
                "opacity": clip.opacity,
                "volume": clip.volume.unwrap_or(1.0),
                "fade_in_ticks": clip.fade.map(|fade| fade.in_ticks).unwrap_or(0),
                "fade_out_ticks": clip.fade.map(|fade| fade.out_ticks).unwrap_or(0),
            }));
        }
        edl_tracks.push(json!({
            "kind": match kind {
                TrackKind::Video => "video",
                TrackKind::Overlay => "overlay",
                _ => unreachable!("only picture tracks are serialised"),
            },
            "muted": false,
            "hidden": false,
            "clips": serialised,
        }));
    }

    // §6.4: a preview is at most 960 wide and 540 high, whichever side is the short one.
    let long = f64::from(settings.width.max(settings.height)).max(1.0);
    let short = f64::from(settings.width.min(settings.height)).max(1.0);
    let scale = (f64::from(PREVIEW_MAX_WIDTH) / long)
        .min(540.0 / short)
        .min(1.0);
    let even = |value: f64| ((value.round() as u32).max(2) / 2 * 2).max(2);
    let width = even(f64::from(settings.width) * scale);
    let height = even(f64::from(settings.height) * scale);
    let settings_value = json!({
        "width": width,
        "height": height,
        "fps": integer_fps(settings.fps),
        "sample_rate": settings.sample_rate,
    });
    let edl = json!({"tracks": edl_tracks, "captions": []});
    let key = segment_key(&edl, &settings_value);
    let params = json!({
        "segment": {
            "index": 0,
            "start_ticks": start,
            "end_ticks": end,
            "key": key,
            "edl": edl,
        },
        "settings": settings_value,
        "quality": "preview",
    });
    let proxied = video_sources > 0 && proxied_sources == video_sources;
    let fell_back = proxied_sources < video_sources;
    Ok(PreviewSegment {
        params,
        documents,
        proxied,
        fell_back,
    })
}

/// Enqueue the composed preview window (§5.2 action 12).
#[crate::action(
    name = "studio.preview_render",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_preview_render(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: PreviewRenderIn,
) -> Result<HandlerOutput<PreviewRenderOut>, ActionError> {
    let action = "studio.preview_render";
    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let head = record.version.get();
    if head != input.expected_version {
        return Err(ActionError::new(
            409,
            "version_mismatch",
            format!(
                "the timeline is at version {head}, not {}; reload the head before previewing",
                input.expected_version
            ),
        ));
    }
    let value = body_value_of(&record, action)?;
    let body: TimelineBody = serde_json::from_value(value).map_err(|error| {
        ActionError::new(
            422,
            "timeline_invalid",
            format!("the body does not match studio.timeline/1: {error}"),
        )
    })?;
    check_render_supported(&body)?;
    let card_id = record.card_id.ok_or_else(|| {
        ActionError::new(
            422,
            "timeline_unlinked",
            "the timeline is not linked to a project card",
        )
    })?;
    let card = super::timeline::project_card_tx(&mut *tx, &ctx, card_id).await?;
    let settings = project_settings_from_card(&card)?;
    let (start, end) = preview_window(
        input.at_ticks,
        input.window_ticks,
        body.duration_ticks,
        settings.fps,
    )?;
    let segment = preview_segment(&mut *tx, &ctx, &body, &settings, start, end, action).await?;
    let job = crate::media::enqueue_job(
        &mut *tx,
        &ctx,
        crate::media::RENDER_SEGMENT,
        segment.params,
        Some(segment.documents),
    )
    .await?;
    Ok(HandlerOutput::ok(PreviewRenderOut {
        job_id: job.job_id,
        frame_document_id: None,
        at_ticks: input.at_ticks,
        start_ticks: start,
        end_ticks: end,
        proxied: segment.proxied,
        fell_back: segment.fell_back,
    }))
}

/// The panel's render state for a durable job status.
///
/// `render_status` and the finalize refusal speak these names; the raw ledger column (`pending`)
/// is an implementation detail and must not leak into either the status action or a problem body.
fn render_state(status: &str) -> &'static str {
    match status {
        "pending" => "queued",
        "running" => "rendering",
        "succeeded" => "succeeded",
        _ => "failed",
    }
}

/// Project a job row as the panel's render state (§5.2 action 14).
#[crate::action(
    name = "studio.render_status",
    version = 1,
    kind = "internal",
    scopes = ["studio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_render_status(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderStatusIn,
) -> Result<HandlerOutput<RenderStatusOut>, ActionError> {
    let job = store::jobs::get_tx(&mut *tx, ctx.tenant, input.job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, job = %input.job_id, "studio.render_status: read the job");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such job"))?;
    let state = render_state(&job.status).to_owned();
    let result = job.payload.get("result");
    let total = result
        .and_then(|result| result.get("segments"))
        .and_then(Value::as_array)
        .map(|segments| segments.len() as u32)
        .unwrap_or(1);
    let done = if state == "succeeded" { total } else { 0 };
    Ok(HandlerOutput::ok(RenderStatusOut {
        state,
        segments_done: done,
        segments_total: total,
        output_document_id: None,
        error: job.last_error.clone(),
    }))
}

// ── W8 — the final render: plan, enqueue, finalize (§5.2 actions 13/15, §6.1, §6.6) ───────

/// The render plan body schema; the executor's authority is `apps/media/src/timeline/plan.rs`.
pub const PLAN_SCHEMA: &str = "studio.render-plan/1";

/// The render report body schema `studio.render_finalize` stores (§6.6 step 4).
pub const REPORT_SCHEMA: &str = "studio.render-report/1";

/// The executor's default output name when the plan names none.
const DEFAULT_RENDER_NAME: &str = "render.mp4";
/// The mastered audio contract the plan's cache keys are computed with (§6.4/§6.5).
const MASTER_LUFS: f64 = -14.0;
const MASTER_TRUE_PEAK_DB: f64 = -1.0;
/// The final quality marker the job params carry (§6.4).
const FINAL_QUALITY: &str = "final";
/// The category slots the finalize documents carry.
const RENDER_CATEGORY: &str = "render";
const SEGMENT_CATEGORY: &str = "render-segment";
const REPORT_CATEGORY: &str = "render-report";
const MANIFEST_CATEGORY: &str = "delivery-manifest";
/// The longest output name one plain file name may carry.
const MAX_OUTPUT_NAME_CHARS: usize = 200;
/// One page of the §6.2 cache lookup, and how many pages it reads before it accepts a miss.
///
/// Each finished render writes one segment document per segment, newest first in the listing, so
/// the artefacts a repeat render wants are on the first page. A miss is safe — the segment is
/// re-rendered and finalize replaces its document — so the lookup is bounded rather than an
/// unbounded scan of a project's whole render history.
const CACHE_LOOKUP_PAGE: i64 = 200;
const CACHE_LOOKUP_PAGES: usize = 25;

fn render_incomplete(detail: impl Into<String>) -> ActionError {
    ActionError::new(409, "render_incomplete", detail)
}

fn render_not_ready(detail: impl Into<String>) -> ActionError {
    ActionError::new(409, "render_not_ready", detail)
}

/// `studio.render_start` input (§5.2 action 13).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderStartIn {
    /// The `timeline` document the plan is derived from.
    pub document_id: Uuid,
    /// The version the caller rendered from; a stale request is refused before a plan exists.
    pub expected_version: u64,
    /// A partial render; the plan still covers the whole timeline (§6.2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<RenderRangeIn>,
    /// Project-settings overrides for this render; the plan's canonical settings govern.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings_override: Option<RenderSettingsOverride>,
}

/// A tick range on the timeline (90 000 ticks per second).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderRangeIn {
    /// The first rendered tick.
    pub start_ticks: u64,
    /// The exclusive end tick.
    pub end_ticks: u64,
}

/// The closed project-settings override `studio.render_start` accepts. Every member is optional;
/// an absent member keeps the project card's value.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderSettingsOverride {
    /// Frame width, a positive even integer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Frame height, a positive even integer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Frames per second, in `1..=240`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fps: Option<u32>,
    /// Audio sample rate, in `8000..=192000`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sample_rate: Option<u32>,
    /// The output file name; `render.mp4` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// `studio.render_start` output (§5.2 action 13).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RenderStartOut {
    /// The `media.render_timeline` job the runner executes.
    pub job_id: Uuid,
    /// The stored `studio.render-plan/1` document the job carries as the `plan` input.
    pub plan_document_id: Uuid,
}

/// `studio.render_finalize` input (§5.2 action 15).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RenderFinalizeIn {
    /// The succeeded `media.render_timeline` job.
    pub job_id: Uuid,
}

/// `studio.render_finalize` output (§5.2 action 15).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RenderFinalizeOut {
    /// The `export` render document over the job's output artefact.
    pub output_document_id: Uuid,
    /// The `conveyor.delivery/1` manifest over the output and segment documents.
    pub manifest_document_id: Uuid,
}

/// The canonical plan settings one final render is derived with.
#[derive(Clone, Debug)]
struct RenderSettings {
    width: u32,
    height: u32,
    fps: u32,
    sample_rate: u32,
    name: Option<String>,
    /// The burn-in mode the plan carries: `cue`, `word` or `karaoke` (the executor refuses
    /// `karaoke` by name until #2437 delivers it).
    caption_mode: &'static str,
}

/// The caption mode a project card's studio meta selects (`card.meta.studio.captions.mode`);
/// `cue` when absent.
fn card_caption_mode(card: &store::card::CardRecord) -> &'static str {
    match card
        .meta
        .pointer("/studio/captions/mode")
        .and_then(Value::as_str)
    {
        Some("word") => "word",
        Some("karaoke") => "karaoke",
        _ => "cue",
    }
}

/// Parse a project card's `studio.project/1` settings.
///
/// `studio.captions` is part of the settings schema, so a card that selects a caption mode parses
/// on every studio action, not only this one.
fn project_settings_from_card(
    card: &store::card::CardRecord,
) -> Result<ProjectSettings, ActionError> {
    settings_from_card(card)
}

impl RenderSettings {
    /// Resolve the project settings with the caller's closed override (§5.2 action 13).
    fn resolve(
        project: &ProjectSettings,
        over: Option<&RenderSettingsOverride>,
        caption_mode: &'static str,
    ) -> Result<Self, ActionError> {
        let width = over.and_then(|over| over.width).unwrap_or(project.width);
        let height = over.and_then(|over| over.height).unwrap_or(project.height);
        let fps = over
            .and_then(|over| over.fps)
            .unwrap_or_else(|| integer_fps(project.fps));
        let sample_rate = over
            .and_then(|over| over.sample_rate)
            .unwrap_or(project.sample_rate);
        let name = over.and_then(|over| over.name.clone());
        if width == 0 || !width.is_multiple_of(2) {
            return Err(invalid(
                "settings_override.width",
                "the width must be a positive even integer",
            ));
        }
        if height == 0 || !height.is_multiple_of(2) {
            return Err(invalid(
                "settings_override.height",
                "the height must be a positive even integer",
            ));
        }
        if !(1..=240).contains(&fps) {
            return Err(invalid(
                "settings_override.fps",
                "the frame rate must be in [1, 240]",
            ));
        }
        if !(8_000..=192_000).contains(&sample_rate) {
            return Err(invalid(
                "settings_override.sample_rate",
                "the sample rate must be in [8000, 192000]",
            ));
        }
        if let Some(name) = &name {
            require_output_name(name)?;
        }
        Ok(Self {
            width,
            height,
            fps,
            sample_rate,
            name,
            caption_mode,
        })
    }

    /// The plan's canonical settings object (the output name and caption mode included; the
    /// cache key drops the name).
    fn plan_value(&self) -> Value {
        let mut value = json!({
            "width": self.width,
            "height": self.height,
            "fps": self.fps,
            "sample_rate": self.sample_rate,
            "caption_mode": self.caption_mode,
        });
        if let Some(name) = &self.name {
            value["name"] = json!(name);
        }
        value
    }

    /// The settings a `media.render_timeline` job request repeats. The executor's request schema
    /// is a closed subset of the plan settings, and the plan document is the authority for the
    /// caption mode, so the mode is not repeated here.
    fn request_value(&self) -> Value {
        let mut value = json!({
            "width": self.width,
            "height": self.height,
            "fps": self.fps,
            "sample_rate": self.sample_rate,
        });
        if let Some(name) = &self.name {
            value["name"] = json!(name);
        }
        value
    }

    /// The settings the segment cache key is computed with (§6.2): the output name never changes
    /// the pixels, so it is absent, exactly as `Plan::segment_key` drops it. The caption mode is
    /// present because it changes the burned pixels.
    fn key_value(&self) -> Value {
        json!({
            "width": self.width,
            "height": self.height,
            "fps": self.fps,
            "sample_rate": self.sample_rate,
            "caption_mode": self.caption_mode,
        })
    }
}

/// One source a final render downloads: originals only, never a proxy (§6.4).
#[derive(Clone, Debug)]
struct PlanSource {
    document_id: Uuid,
    /// The plan's source name (`inputs/<leaf>`), which every EDL clip references.
    input: String,
    /// The runner input key (the leaf), which the job's `documents` map names.
    declared: String,
    sha256: String,
}

/// A render output name must be one plain file name: no separators, no traversal.
fn require_output_name(name: &str) -> Result<(), ActionError> {
    let plain = !name.is_empty()
        && name.len() <= MAX_OUTPUT_NAME_CHARS
        && name == name.trim()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && !name.contains('\0');
    if !plain {
        return Err(invalid(
            "settings_override.name",
            "the output name must be one plain file name",
        ));
    }
    // The executor writes the final render beside one `segment-<index>.mp4` per plan segment
    // (`media.render_timeline`); a final render named like a segment would overwrite it.
    if crate::media::is_segment_artefact_name(name) {
        return Err(invalid(
            "settings_override.name",
            "must not name a per-segment artefact (segment-<index>.mp4); the executor writes \
             one segment artefact per plan segment",
        ));
    }
    Ok(())
}

/// The plan's track-kind spelling (`apps/media/src/timeline/plan.rs`).
fn track_kind_name(kind: TrackKind) -> &'static str {
    match kind {
        TrackKind::Video => "video",
        TrackKind::Overlay => "overlay",
        TrackKind::Audio => "audio",
        TrackKind::Music => "music",
        TrackKind::Caption => "caption",
    }
}

/// The plan's fit spelling (`apps/media/src/timeline/plan.rs`).
fn plan_fit_name(fit: Fit) -> &'static str {
    match fit {
        Fit::Contain => "contain",
        Fit::Cover => "cover",
        Fit::Stretch => "stretch",
        Fit::None => "none",
    }
}

/// The plan's transition half (§6.3's closed executor set). A dip-to-black has no executor
/// counterpart; refusing it is honest, never silently rendered as a cross-fade.
fn plan_transition(transition: &Transition) -> Result<Option<Value>, ActionError> {
    let kind = match transition.kind {
        TransitionKind::Cut => return Ok(None),
        TransitionKind::Fade => "fade",
        TransitionKind::Wipe => "wipeleft",
        TransitionKind::Slide => "slideright",
        TransitionKind::DipToBlack => {
            return Err(ActionError::new(
                422,
                "transition_unsupported",
                "the final executor cannot render a dip-to-black transition",
            ));
        }
    };
    Ok(Some(json!({
        "kind": kind,
        "duration_ticks": transition.duration_ticks,
    })))
}

/// The executor's `transition_in` for one clip: its own declared transition_in, or the
/// adjacent previous clip's `transition_out` mapped onto this cut (the executor has no
/// `transition_out` member; the outgoing edge of clip A is the incoming edge of adjacent B).
fn effective_clip_transition_in<'a>(track: &'a Track, clip: &'a Clip) -> Option<&'a Transition> {
    if clip.transition_in.is_some() {
        return clip.transition_in.as_ref();
    }
    let (start, _) = clip_span(clip)?;
    track
        .clips
        .iter()
        .filter(|candidate| candidate.id != clip.id)
        .find(|candidate| clip_span(candidate).is_some_and(|(_, end)| end == start))
        .and_then(|previous| previous.transition_out.as_ref())
        .filter(|transition| transition.kind != TransitionKind::Cut)
}

/// One clip in the plan's EDL shape, with only the fields the typed `Edl` reserialises.
fn plan_clip_value(
    body: &TimelineBody,
    clip: &Clip,
    source: &PlanSource,
    transition_in: Option<&Transition>,
) -> Result<Value, ActionError> {
    let mut map = serde_json::Map::new();
    map.insert("source".to_owned(), json!(source.input));
    map.insert("source_in_ticks".to_owned(), json!(clip.source_in_ticks));
    map.insert("source_out_ticks".to_owned(), json!(clip.source_out_ticks));
    map.insert("start_ticks".to_owned(), json!(clip.start_ticks));
    map.insert(
        "speed".to_owned(),
        json!({"num": clip.speed.num, "den": clip.speed.den}),
    );
    map.insert("fit".to_owned(), json!(plan_fit_name(clip.fit)));
    if let Some(transform) = &clip.transform {
        map.insert(
            "transform".to_owned(),
            json!({
                "x": transform.x,
                "y": transform.y,
                "scale": transform.scale,
                "rotation_deg": transform.rotation_deg,
            }),
        );
    }
    if let Some(opacity) = clip.opacity {
        map.insert("opacity".to_owned(), json!(opacity));
    }
    map.insert("volume".to_owned(), json!(clip.volume.unwrap_or(1.0)));
    map.insert(
        "fade_in_ticks".to_owned(),
        json!(clip.fade.map(|fade| fade.in_ticks).unwrap_or(0)),
    );
    map.insert(
        "fade_out_ticks".to_owned(),
        json!(clip.fade.map(|fade| fade.out_ticks).unwrap_or(0)),
    );
    if let Some(transition) = transition_in
        && let Some(value) = plan_transition(transition)?
    {
        map.insert("transition_in".to_owned(), value);
    }
    if let Some(duck) = &clip.duck_under {
        let kind = body
            .tracks
            .iter()
            .find(|track| track.id.as_str() == duck.as_str())
            .map(|track| track_kind_name(track.kind))
            .ok_or_else(|| {
                ActionError::new(
                    422,
                    "timeline_invalid",
                    format!("clip {:?} ducks under unknown track {duck:?}", clip.id),
                )
            })?;
        map.insert("duck_under".to_owned(), json!(kind));
    }
    if let Some(depth) = clip.duck_db {
        map.insert("duck_db".to_owned(), json!(depth));
    }
    Ok(Value::Object(map))
}

/// One caption cue in the plan's EDL shape.
fn plan_cue_value(cue: &Cue) -> Value {
    let words: Vec<Value> = cue
        .words
        .iter()
        .map(|word| {
            json!({
                "text": word.text,
                "start_ticks": word.start_ticks,
                "end_ticks": word.end_ticks,
            })
        })
        .collect();
    json!({
        "id": cue.id,
        "start_ticks": cue.start_ticks,
        "end_ticks": cue.end_ticks,
        "text": cue.text,
        "words": words,
    })
}

/// One segment's EDL: every track whose clips intersect the span, plus the cues it covers.
fn plan_segment_edl(
    body: &TimelineBody,
    sources: &BTreeMap<Uuid, PlanSource>,
    start: u64,
    end: u64,
) -> Result<Value, ActionError> {
    let mut tracks: Vec<Value> = Vec::new();
    let mut captions: Vec<Value> = Vec::new();
    for track in &body.tracks {
        if track.hidden {
            continue;
        }
        if track.kind == TrackKind::Caption {
            for cue in &track.captions {
                if cue.end_ticks > start && cue.start_ticks < end {
                    captions.push(plan_cue_value(cue));
                }
            }
            continue;
        }
        let mut clips: Vec<Value> = Vec::new();
        for clip in &track.clips {
            let intersects = clip_span(clip)
                .is_some_and(|(clip_start, clip_end)| clip_end > start && clip_start < end);
            if !intersects {
                continue;
            }
            let source = sources.get(&clip.media_document_id).ok_or_else(|| {
                tracing::error!(media = %clip.media_document_id, "studio.render_start: a clip's source was not resolved");
                ActionError::internal()
            })?;
            let transition_in = effective_clip_transition_in(track, clip);
            clips.push(plan_clip_value(body, clip, source, transition_in)?);
        }
        if clips.is_empty() {
            continue;
        }
        tracks.push(json!({
            "kind": track_kind_name(track.kind),
            "muted": track.muted,
            "hidden": false,
            "clips": clips,
        }));
    }
    Ok(json!({"tracks": tracks, "captions": captions}))
}

/// The content's last tick: the maximum clip or cue end, never the frame-rounded
/// `duration_ticks` floor (which would add an empty tail segment).
fn content_end(body: &TimelineBody) -> u64 {
    let mut end = 0;
    for track in &body.tracks {
        for clip in &track.clips {
            if let Some((_, clip_end)) = clip_span(clip) {
                end = end.max(clip_end);
            }
        }
        for cue in &track.captions {
            end = end.max(cue.end_ticks);
        }
    }
    end
}

/// The §6.2 boundary union this v1 honours: the timeline's content start/end, every clip
/// start/end and every caption cue start/end.
fn plan_boundaries(body: &TimelineBody) -> Vec<u64> {
    let end = content_end(body);
    let mut set = BTreeSet::new();
    set.insert(0);
    set.insert(end);
    for track in &body.tracks {
        for clip in &track.clips {
            if let Some((clip_start, clip_end)) = clip_span(clip) {
                set.insert(clip_start.min(end));
                set.insert(clip_end.min(end));
            }
        }
        for cue in &track.captions {
            set.insert(cue.start_ticks.min(end));
            set.insert(cue.end_ticks.min(end));
        }
    }
    set.into_iter().collect()
}

/// Collapse boundaries closer than one frame; the content end is always kept (§6.2).
fn collapse_boundaries(raw: Vec<u64>, frame: u64, end: u64) -> Vec<u64> {
    let mut kept: Vec<u64> = Vec::with_capacity(raw.len());
    for boundary in raw {
        let Some(&last) = kept.last() else {
            kept.push(boundary);
            continue;
        };
        if boundary <= last {
            continue;
        }
        if boundary != end && boundary - last < frame {
            continue;
        }
        kept.push(boundary);
    }
    kept
}

/// Split any span longer than `segment_max_ticks` at the frame grid (§6.2).
fn plan_spans(boundaries: &[u64], segment_max_ticks: u64, frame: u64) -> Vec<(u64, u64)> {
    let mut spans: Vec<(u64, u64)> = Vec::new();
    for pair in boundaries.windows(2) {
        let (mut start, end) = (pair[0], pair[1]);
        if end <= start {
            continue;
        }
        while end - start > segment_max_ticks {
            let mut cut = start + segment_max_ticks;
            if frame > 1 {
                let aligned = cut - cut % frame;
                if aligned > start {
                    cut = aligned;
                }
            }
            if cut <= start || cut >= end {
                cut = start + (end - start) / 2;
            }
            spans.push((start, cut));
            start = cut;
        }
        spans.push((start, end));
    }
    spans
}

/// The §6.2 cache key, byte-compatible with `Plan::segment_key` in
/// `apps/media/src/timeline/plan.rs`: the same canonical value and the same `serde_json` bytes.
///
/// The EDL hashed here is the complete rendered segment (every clip field the executor reads,
/// including a clip's mapped transition, and every cue's text/timing/words); constructs the
/// executor cannot render are refused by [`check_render_supported`] before a key exists, so two
/// different rendered timelines never share a segment key.
fn final_segment_key(settings: &RenderSettings, edl: &Value) -> String {
    let canonical = json!({
        "audio_contract": {
            "master_lufs": MASTER_LUFS,
            "true_peak_db": MASTER_TRUE_PEAK_DB,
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
        "settings": settings.key_value(),
    });
    crate::spec::sha256_hex(
        &serde_json::to_vec(&canonical).expect("the segment key is plain JSON and serialises"),
    )
}

/// Resolve one final-render source: an active tenant media document with stored bytes. A final
/// render uses originals, never the editing proxy (§6.4).
async fn resolve_plan_source_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    media_id: Uuid,
    action: &str,
) -> Result<(String, String), ActionError> {
    let media = store::document::get_document_tx(&mut *tx, ctx.tenant, media_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such media document"))?;
    if media.status != "active" || media.object_key.is_none() {
        return Err(ActionError::new(
            422,
            "media_unavailable",
            format!("media document {media_id} is not active or has no stored bytes"),
        ));
    }
    let content_type = media
        .meta
        .get("content_type")
        .and_then(Value::as_str)
        .unwrap_or("application/octet-stream")
        .to_owned();
    if !(content_type.starts_with("video/")
        || content_type.starts_with("audio/")
        || content_type.starts_with("image/"))
    {
        return Err(ActionError::new(
            422,
            "media_not_renderable",
            format!("media document {media_id} is {content_type}, not a renderable source"),
        ));
    }
    let sha256 = media
        .content_hash
        .clone()
        .ok_or_else(ActionError::internal)?;
    Ok((content_type, sha256))
}

/// Resolve every distinct source the timeline's clips name, in track order.
async fn plan_sources_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    body: &TimelineBody,
    action: &str,
) -> Result<BTreeMap<Uuid, PlanSource>, ActionError> {
    let mut sources: BTreeMap<Uuid, PlanSource> = BTreeMap::new();
    for clip in body.tracks.iter().flat_map(|track| track.clips.iter()) {
        if let Some(source) = sources.get(&clip.media_document_id) {
            if source.sha256 != clip.media_hash {
                return Err(ActionError::new(
                    422,
                    "media_unresolved",
                    format!(
                        "clip {:?} names media hash {}, but document {} holds {}",
                        clip.id, clip.media_hash, clip.media_document_id, source.sha256
                    ),
                ));
            }
            continue;
        }
        let (content_type, sha256) =
            resolve_plan_source_tx(&mut *tx, ctx, clip.media_document_id, action).await?;
        if sha256 != clip.media_hash {
            return Err(ActionError::new(
                422,
                "media_unresolved",
                format!(
                    "clip {:?} names media hash {}, but document {} holds {sha256}",
                    clip.id, clip.media_hash, clip.media_document_id
                ),
            ));
        }
        let extension = extension(&content_type).ok_or_else(|| {
            ActionError::new(
                422,
                "media_unsupported",
                format!(
                    "media document {} is {content_type}, which the final render cannot read",
                    clip.media_document_id
                ),
            )
        })?;
        let declared = format!("source-{}.{}", sources.len(), extension);
        sources.insert(
            clip.media_document_id,
            PlanSource {
                document_id: clip.media_document_id,
                input: format!("inputs/{declared}"),
                declared,
                sha256,
            },
        );
    }
    Ok(sources)
}

/// Build the whole-timeline `studio.render-plan/1` value (§6.1/§6.2).
fn build_render_plan(
    body: &TimelineBody,
    settings: &RenderSettings,
    segment_max_ticks: u64,
    sources: &BTreeMap<Uuid, PlanSource>,
) -> Result<Value, ActionError> {
    check_render_supported(body)?;
    let end = content_end(body);
    if end == 0 {
        return Err(ActionError::new(
            422,
            "render_empty",
            "the timeline has no picture, audio or captions to render",
        ));
    }
    let frame = frame_ticks(body.timebase.frame_rate);
    let boundaries = collapse_boundaries(plan_boundaries(body), frame, end);
    let spans = plan_spans(&boundaries, segment_max_ticks.max(1), frame);
    if spans.is_empty() {
        return Err(ActionError::new(
            422,
            "render_empty",
            "the timeline has no span to render",
        ));
    }
    let mut segments: Vec<Value> = Vec::with_capacity(spans.len());
    for (position, (start, segment_end)) in spans.iter().enumerate() {
        let edl = plan_segment_edl(body, sources, *start, *segment_end)?;
        let key = final_segment_key(settings, &edl);
        segments.push(json!({
            "index": u32::try_from(position).map_err(|_| ActionError::internal())?,
            "start_ticks": start,
            "end_ticks": segment_end,
            "key": key,
            "edl": edl,
        }));
    }
    let sources_value: Vec<Value> = sources
        .values()
        .map(|source| {
            json!({
                "name": source.input,
                "document_id": source.document_id.to_string(),
                "sha256": source.sha256,
            })
        })
        .collect();
    Ok(json!({
        "schema": PLAN_SCHEMA,
        "settings": settings.plan_value(),
        "sources": sources_value,
        "segments": segments,
    }))
}

/// The reserved work-dir input name of a cached segment artefact (§6.3, `apps/media/src/timeline`).
fn cached_input_name(key: &str) -> String {
    format!("cached-{key}.mp4")
}

/// The newest active segment document per cache key for this project's card (§6.2).
///
/// Scoped exactly as the design states: the project's own documents (`card_id`, role `segment`),
/// so a hit is a tenant-owned document. A row can only be offered when it carries stored bytes and
/// a hash — `media.render_timeline` refuses an input document without both — and the listing is
/// newest first, so the first row carrying a key is that key's latest artefact.
async fn cached_segment_documents_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    plan: &Value,
    action: &str,
) -> Result<BTreeMap<String, Uuid>, ActionError> {
    let keys: BTreeSet<String> = plan
        .get("segments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|segment| segment.get("key").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();
    let mut cached: BTreeMap<String, Uuid> = BTreeMap::new();
    if keys.is_empty() {
        return Ok(cached);
    }
    let mut cursor: Option<String> = None;
    for _ in 0..CACHE_LOOKUP_PAGES {
        let (rows, next) = store::document::list_documents_tx(
            &mut *tx,
            ctx.tenant,
            &DocumentFilter {
                card_id: Some(card_id),
                category: Some(SEGMENT_CATEGORY.to_owned()),
                ..DocumentFilter::default()
            },
            &DocumentPage {
                cursor: cursor.clone(),
                limit: CACHE_LOOKUP_PAGE,
            },
        )
        .await
        .map_err(|error| crate::documents::document_error(error, action))?;
        for row in rows {
            if row.status != "active" || row.object_key.is_none() || row.content_hash.is_none() {
                continue;
            }
            if row.meta.pointer("/studio/role").and_then(Value::as_str) != Some("segment") {
                continue;
            }
            let Some(key) = row
                .meta
                .pointer("/studio/segment_key")
                .and_then(Value::as_str)
            else {
                continue;
            };
            if keys.contains(key) {
                cached.entry(key.to_owned()).or_insert(row.id);
            }
        }
        if cached.len() == keys.len() {
            break;
        }
        match next {
            Some(value) => cursor = Some(value),
            None => break,
        }
    }
    Ok(cached)
}

/// Store the plan as a document and enqueue `media.render_timeline` at final quality.
#[crate::action(
    name = "studio.render_start",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_render_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderStartIn,
) -> Result<HandlerOutput<RenderStartOut>, ActionError> {
    let action = "studio.render_start";
    let record = timeline_record_tx(&mut *tx, &ctx, input.document_id).await?;
    let head = record.version.get();
    if head != input.expected_version {
        return Err(ActionError::new(
            409,
            "version_mismatch",
            format!(
                "the timeline is at version {head}, not {}; reload the head before rendering",
                input.expected_version
            ),
        ));
    }
    let body_value = body_value_of(&record, action)?;
    let timeline_hash = content_hash(&body_value);
    let body: TimelineBody = serde_json::from_value(body_value).map_err(|error| {
        ActionError::new(
            422,
            "timeline_invalid",
            format!("the body does not match studio.timeline/1: {error}"),
        )
    })?;
    if body.duration_ticks < content_end(&body) {
        return Err(ActionError::new(
            422,
            "timeline_invalid",
            "the body's duration_ticks is shorter than its content",
        ));
    }
    check_render_supported(&body)?;
    let card_id = record.card_id.ok_or_else(|| {
        ActionError::new(
            422,
            "timeline_unlinked",
            "the timeline is not linked to a project card",
        )
    })?;
    let card = super::timeline::project_card_tx(&mut *tx, &ctx, card_id).await?;
    let caption_mode = card_caption_mode(&card);
    let project = project_settings_from_card(&card)?;
    let settings =
        RenderSettings::resolve(&project, input.settings_override.as_ref(), caption_mode)?;
    let end = content_end(&body);
    let range = match input.range {
        None => None,
        Some(range) => {
            if range.end_ticks <= range.start_ticks {
                return Err(invalid(
                    "range.end_ticks",
                    "the range's end must exceed its start",
                ));
            }
            let range_end = range.end_ticks.min(end);
            if range.start_ticks >= range_end {
                return Err(ActionError::new(
                    422,
                    "render_empty",
                    "the requested range holds no content",
                ));
            }
            Some(RenderRangeIn {
                start_ticks: range.start_ticks,
                end_ticks: range_end,
            })
        }
    };
    let sources = plan_sources_tx(&mut *tx, &ctx, &body, action).await?;
    let mut plan_value = build_render_plan(&body, &settings, project.segment_max_ticks, &sources)?;
    // §6.2: offer the project's stored segment artefacts for the keys the plan computed. A hit
    // is an input named `cached-<key>.mp4` plus a `cached_input` entry on the plan segment; the
    // executor reuses those bytes instead of re-rendering the segment. The entry is part of the
    // plan document, so it must be recorded before the plan's bytes are hashed and stored.
    let cached = cached_segment_documents_tx(&mut *tx, &ctx, card_id, &plan_value, action).await?;
    if !cached.is_empty() {
        let segments = plan_value
            .get_mut("segments")
            .and_then(Value::as_array_mut)
            .ok_or_else(ActionError::internal)?;
        for segment in segments {
            let key = segment
                .get("key")
                .and_then(Value::as_str)
                .map(str::to_owned);
            if let Some(key) = key
                && cached.contains_key(&key)
            {
                segment["cached_input"] = json!(cached_input_name(&key));
            }
        }
    }
    let plan_text = canonical_json(&plan_value);
    let plan_hash = content_hash(&plan_value);

    let plan_title = format!("Render plan {}", record.id);
    let plan_meta = json!({
        "studio": {
            "schema": PLAN_SCHEMA,
            "timeline_document_id": record.id.to_string(),
            "timeline_version": head,
            "timeline_hash": timeline_hash,
        }
    });
    let (plan_document, _version) = crate::documents::actions::create_from_bytes(
        &mut *tx,
        &ctx.call(),
        crate::documents::actions::NewBytesDocument {
            action,
            title: &plan_title,
            content_type: "application/json",
            kind: "document",
            project_id: record.project_id,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: Some(plan_meta),
        },
        plan_text.into_bytes(),
    )
    .await?;
    let plan_document_id = plan_document.id.parse::<Uuid>().map_err(|error| {
        tracing::error!(%error, "studio.render_start: the stored plan id is not a UUID");
        ActionError::internal()
    })?;

    let mut documents: BTreeMap<String, Uuid> = BTreeMap::new();
    documents.insert("plan".to_owned(), plan_document_id);
    for source in sources.values() {
        documents.insert(source.declared.clone(), source.document_id);
    }
    // The cached segment documents are inputs of this job too, under the names the plan's
    // `cached_input` entries carry (§6.3).
    for (key, document_id) in &cached {
        documents.insert(cached_input_name(key), *document_id);
    }
    let mut params = json!({
        "plan": {"document_id": plan_document_id, "sha256": plan_hash},
        "settings": settings.request_value(),
        "quality": FINAL_QUALITY,
    });
    if let Some(range) = &range {
        params["range"] = json!({
            "start_ticks": range.start_ticks,
            "end_ticks": range.end_ticks,
        });
    }
    let job = crate::media::enqueue_job(
        &mut *tx,
        &ctx,
        crate::media::RENDER_TIMELINE,
        params,
        Some(documents),
    )
    .await?;
    Ok(HandlerOutput::ok(RenderStartOut {
        job_id: job.job_id,
        plan_document_id,
    }))
}

/// Create one finalize document and its `created` revision.
#[allow(clippy::too_many_arguments)]
async fn create_render_document_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    project_id: Option<Uuid>,
    card_id: Uuid,
    parent_document_id: Option<Uuid>,
    kind: &str,
    title: String,
    object_key: Option<String>,
    content_hash: Option<String>,
    body: Option<String>,
    category: &str,
    meta: Value,
) -> Result<DocumentRecord, ActionError> {
    let created = store::document::create_document_tx(
        &mut *tx,
        ctx.tenant,
        &NewDocument {
            id: Uuid::now_v7(),
            project_id,
            card_id: Some(card_id),
            parent_document_id,
            kind: kind.to_owned(),
            title,
            status: "active".to_owned(),
            object_key,
            content_hash,
            body,
            external_ref: None,
            meta,
            publishable: false,
            category: Some(category.to_owned()),
            unit: None,
            created_by: Some(ctx.actor_id),
            updated_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    store::document::write_document_revision_tx(
        &mut *tx,
        ctx.tenant,
        &created,
        "created",
        Some(ctx.actor_id),
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    Ok(created)
}

/// The finalize documents already written for this job, looked up by `meta.studio`.
async fn existing_finalize_documents_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    job_id: Uuid,
    action: &str,
) -> Result<(Option<DocumentRecord>, Option<DocumentRecord>), ActionError> {
    let job = job_id.to_string();
    let find = |rows: Vec<DocumentRecord>, role: &'static str| {
        rows.into_iter().find(|row| {
            row.status == "active"
                && row.meta.pointer("/studio/role").and_then(Value::as_str) == Some(role)
                && row.meta.pointer("/studio/job_id").and_then(Value::as_str) == Some(job.as_str())
        })
    };
    let (renders, _) = store::document::list_documents_tx(
        &mut *tx,
        ctx.tenant,
        &DocumentFilter {
            card_id: Some(card_id),
            category: Some(RENDER_CATEGORY.to_owned()),
            ..DocumentFilter::default()
        },
        &DocumentPage::new(50),
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    let (manifests, _) = store::document::list_documents_tx(
        &mut *tx,
        ctx.tenant,
        &DocumentFilter {
            card_id: Some(card_id),
            category: Some(MANIFEST_CATEGORY.to_owned()),
            ..DocumentFilter::default()
        },
        &DocumentPage::new(50),
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    Ok((find(renders, "render"), find(manifests, "manifest")))
}

/// Turn a succeeded `media.render_timeline` job into the render documents (§6.6).
#[crate::action(
    name = "studio.render_finalize",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_render_finalize(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RenderFinalizeIn,
) -> Result<HandlerOutput<RenderFinalizeOut>, ActionError> {
    let action = "studio.render_finalize";
    let job = store::jobs::get_tx(&mut *tx, ctx.tenant, input.job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, job = %input.job_id, "studio.render_finalize: read the job");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::resource_not_found("such job"))?;
    if job.kind != crate::media::RENDER_TIMELINE {
        return Err(ActionError::new(
            422,
            "job_not_render",
            format!(
                "job {} is {}, not {}",
                input.job_id,
                job.kind,
                crate::media::RENDER_TIMELINE
            ),
        ));
    }
    if job.status != "succeeded" {
        return Err(render_not_ready(format!(
            "the render job is {}; finalize runs only after it succeeds",
            render_state(&job.status)
        )));
    }
    let result = job
        .payload
        .get("result")
        .filter(|value| value.is_object())
        .ok_or_else(|| render_not_ready("the succeeded render job carries no result document"))?;
    let plan_id: Uuid = job
        .payload
        .pointer("/params/plan/document_id")
        .and_then(Value::as_str)
        .ok_or_else(|| {
            ActionError::new(
                422,
                "job_not_render",
                "the job payload names no plan document",
            )
        })?
        .parse()
        .map_err(|_| {
            ActionError::new(
                422,
                "job_not_render",
                "the job's plan document id is not a UUID",
            )
        })?;
    let declared_plan_hash = job
        .payload
        .pointer("/params/plan/sha256")
        .and_then(Value::as_str)
        .ok_or_else(|| render_incomplete("the job payload declares no plan sha256"))?
        .to_owned();
    let plan_record = store::document::get_document_tx(&mut *tx, ctx.tenant, plan_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| render_incomplete("the job's plan document is gone"))?;
    if plan_record.status != "active" {
        return Err(render_incomplete(format!(
            "the plan document is {}, not active",
            plan_record.status
        )));
    }
    let loaded_plan = crate::documents::actions::fetch_bytes(&mut *tx, ctx.tenant, plan_id, action)
        .await
        .map_err(|error| {
            tracing::error!(%error, document = %plan_id, "studio.render_finalize: read the plan bytes");
            ActionError::internal()
        })?;
    if loaded_plan.content_hash != declared_plan_hash {
        return Err(render_incomplete(
            "the plan document does not hold the hash the job declared",
        ));
    }
    let plan_value: Value = serde_json::from_slice(&loaded_plan.bytes)
        .map_err(|_| render_incomplete("the plan document is not JSON"))?;
    let plan_segments = plan_value
        .get("segments")
        .and_then(Value::as_array)
        .filter(|segments| !segments.is_empty())
        .ok_or_else(|| render_incomplete("the plan carries no segments"))?;

    // The plan names the timeline version and hash its EDLs were derived from (§6.6 step 3).
    let timeline_id: Uuid = plan_record
        .meta
        .pointer("/studio/timeline_document_id")
        .and_then(Value::as_str)
        .ok_or_else(|| render_incomplete("the plan does not name its timeline"))?
        .parse()
        .map_err(|_| render_incomplete("the plan's timeline id is not a UUID"))?;
    let timeline_version = plan_record
        .meta
        .pointer("/studio/timeline_version")
        .and_then(Value::as_u64)
        .ok_or_else(|| render_incomplete("the plan does not name its timeline version"))?;
    let timeline_hash = plan_record
        .meta
        .pointer("/studio/timeline_hash")
        .and_then(Value::as_str)
        .ok_or_else(|| render_incomplete("the plan does not name its timeline hash"))?
        .to_owned();
    let record = timeline_record_tx(&mut *tx, &ctx, timeline_id).await?;
    let card_id = record.card_id.ok_or_else(|| {
        ActionError::new(
            422,
            "timeline_unlinked",
            "the timeline is not linked to a project card",
        )
    })?;

    // The attempt's artefacts and the result it reported (§6.6 step 1).
    let run = store::runner::latest_tx(&mut *tx, ctx.tenant, input.job_id)
        .await
        .map_err(|error| {
            tracing::error!(%error, job = %input.job_id, "studio.render_finalize: read the attempt");
            ActionError::internal()
        })?
        .ok_or_else(|| render_not_ready("the render job has no dispatched attempt"))?;
    let artefacts = store::runner::artefacts_tx(&mut *tx, run.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, run = %run.id, "studio.render_finalize: read the artefacts");
            ActionError::internal()
        })?;
    let expected_output = plan_value
        .pointer("/settings/name")
        .and_then(Value::as_str)
        .unwrap_or(DEFAULT_RENDER_NAME)
        .to_owned();
    let result_output = result
        .get("output")
        .and_then(Value::as_str)
        .ok_or_else(|| render_incomplete("the job result names no output"))?;
    if result_output != expected_output {
        return Err(render_incomplete(format!(
            "the job wrote {result_output:?}, but the plan declares {expected_output:?}"
        )));
    }
    let result_sha = result
        .get("sha256")
        .and_then(Value::as_str)
        .filter(|sha| sha.len() == 64 && sha.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| render_incomplete("the job result carries no output sha256"))?;
    let result_bytes = result
        .get("bytes")
        .and_then(Value::as_i64)
        .ok_or_else(|| render_incomplete("the job result carries no output size"))?;
    let artefact = artefacts
        .iter()
        .find(|artefact| artefact.name == expected_output)
        .ok_or_else(|| {
            render_incomplete(format!(
                "the plan declares output {expected_output:?}, but the attempt stored no such artefact"
            ))
        })?;
    if artefact.sha256 != result_sha || artefact.bytes != result_bytes {
        return Err(render_incomplete(format!(
            "the stored artefact {} does not match the result's hash and size",
            artefact.name
        )));
    }
    let declared_outputs = job
        .payload
        .get("outputs")
        .and_then(Value::as_array)
        .map(|outputs| {
            outputs
                .iter()
                .filter_map(|output| output.get("name").and_then(Value::as_str))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    for name in &declared_outputs {
        if !artefacts
            .iter()
            .any(|artefact| artefact.name.as_str() == *name)
        {
            return Err(render_incomplete(format!(
                "the job declared output {name:?}, but the attempt stored no such artefact"
            )));
        }
    }
    let executed = result
        .get("segments")
        .and_then(Value::as_array)
        .map(Vec::len);
    if executed != Some(plan_segments.len()) {
        return Err(render_incomplete(format!(
            "the attempt reported {executed:?} segments, but the plan carries {}",
            plan_segments.len()
        )));
    }
    let mut cue_count = 0_u64;
    for segment in plan_segments {
        cue_count += segment
            .pointer("/edl/captions")
            .and_then(Value::as_array)
            .map_or(0, |cues| cues.len() as u64);
    }
    let caption_mode = if cue_count > 0 { "burned_in" } else { "none" };

    // Idempotency (§6.6): a re-invocation returns the documents the first call wrote.
    let (existing_output, existing_manifest) =
        existing_finalize_documents_tx(&mut *tx, &ctx, card_id, input.job_id, action).await?;
    match (existing_output, existing_manifest) {
        (Some(output), Some(manifest)) => {
            return Ok(HandlerOutput::ok(RenderFinalizeOut {
                output_document_id: output.id,
                manifest_document_id: manifest.id,
            }));
        }
        (Some(_), None) | (None, Some(_)) => {
            tracing::error!(
                job = %input.job_id,
                "studio.render_finalize: only half of the finalize documents exists"
            );
            return Err(ActionError::internal());
        }
        (None, None) => {}
    }

    let project_id = record.project_id;
    let duration_seconds = result
        .get("duration_seconds")
        .cloned()
        .unwrap_or(Value::Null);
    let loudness = result.get("loudness").cloned().unwrap_or(Value::Null);
    let reused = result.get("reused").cloned().unwrap_or_else(|| json!([]));
    let rendered = result.get("rendered").cloned().unwrap_or_else(|| json!([]));

    // One attachment document per segment (§6.6 step 2), parented to the plan. The document IS
    // the segment artefact: its object key and hash are the runner's stored output, so the next
    // render of an unchanged segment downloads these bytes as its `cached-<key>.mp4` input.
    let mut segment_documents: Vec<DocumentRecord> = Vec::with_capacity(plan_segments.len());
    for (position, segment) in plan_segments.iter().enumerate() {
        let index = segment
            .get("index")
            .and_then(Value::as_u64)
            .unwrap_or(position as u64);
        let key = segment
            .get("key")
            .and_then(Value::as_str)
            .ok_or_else(|| render_incomplete("a plan segment carries no cache key"))?;
        let artefact_name = format!("segment-{index}.mp4");
        let segment_artefact = artefacts
            .iter()
            .find(|artefact| artefact.name == artefact_name)
            .ok_or_else(|| {
                render_incomplete(format!(
                    "the plan's segment {index} declares {artefact_name:?}, but the attempt \
                     stored no such artefact"
                ))
            })?;
        let start_ticks = segment
            .get("start_ticks")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let end_ticks = segment
            .get("end_ticks")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        let meta = json!({
            "content_type": segment_artefact.content_type,
            "size_bytes": segment_artefact.bytes,
            "studio": {
                "role": "segment",
                "segment_key": key,
                "index": index,
                "start_ticks": start_ticks,
                "end_ticks": end_ticks,
                "plan_document_id": plan_id.to_string(),
                "job_id": input.job_id.to_string(),
            }
        });
        segment_documents.push(
            create_render_document_tx(
                &mut *tx,
                &ctx,
                action,
                project_id,
                card_id,
                Some(plan_id),
                "attachment",
                format!("Segment {index}"),
                Some(segment_artefact.object_key.clone()),
                Some(segment_artefact.sha256.clone()),
                None,
                SEGMENT_CATEGORY,
                meta,
            )
            .await?,
        );
    }

    // The export render document over the artefact's stored bytes (§6.6 step 3).
    let export_meta = json!({
        "content_type": artefact.content_type,
        "size_bytes": artefact.bytes,
        "studio": {
            "role": "render",
            "job_id": input.job_id.to_string(),
            "plan_document_id": plan_id.to_string(),
            "plan_sha256": declared_plan_hash,
            "duration_seconds": duration_seconds,
            "loudness": loudness,
            "caption_mode": caption_mode,
            "timeline_document_id": timeline_id.to_string(),
            "timeline_version": timeline_version,
            "timeline_hash": timeline_hash,
        }
    });
    let export = create_render_document_tx(
        &mut *tx,
        &ctx,
        action,
        project_id,
        card_id,
        Some(plan_id),
        "export",
        format!("Final render {timeline_id}"),
        Some(artefact.object_key.clone()),
        Some(artefact.sha256.clone()),
        None,
        RENDER_CATEGORY,
        export_meta,
    )
    .await?;

    // The render report names the plan, the segments, the captions, the loudness and every hash.
    let segment_report: Vec<Value> = plan_segments
        .iter()
        .enumerate()
        .map(|(position, segment)| {
            json!({
                "document_id": segment_documents[position].id.to_string(),
                "index": segment.get("index").cloned().unwrap_or(json!(position)),
                "start_ticks": segment.get("start_ticks").cloned().unwrap_or(json!(0)),
                "end_ticks": segment.get("end_ticks").cloned().unwrap_or(json!(0)),
                "key": segment.get("key").cloned().unwrap_or(Value::Null),
            })
        })
        .collect();
    let report_value = json!({
        "schema": REPORT_SCHEMA,
        "job_id": input.job_id.to_string(),
        "plan": {
            "document_id": plan_id.to_string(),
            "sha256": declared_plan_hash,
            "schema": PLAN_SCHEMA,
        },
        "timeline": {
            "document_id": timeline_id.to_string(),
            "version": timeline_version,
            "content_hash": timeline_hash,
        },
        "output": {
            "document_id": export.id.to_string(),
            "name": artefact.name,
            "content_type": artefact.content_type,
            "bytes": artefact.bytes,
            "sha256": artefact.sha256,
        },
        "duration_seconds": duration_seconds,
        "loudness": loudness,
        "caption_mode": caption_mode,
        "captions": {"mode": caption_mode, "cues": cue_count},
        "segments": segment_report,
        "reused": reused,
        "rendered": rendered,
    });
    let report_body = canonical_json(&report_value);
    let report_size = report_body.len() as i64;
    let report_hash = content_hash(&report_value);
    create_render_document_tx(
        &mut *tx,
        &ctx,
        action,
        project_id,
        card_id,
        Some(plan_id),
        "report",
        format!("Render report {timeline_id}"),
        None,
        Some(report_hash),
        Some(report_body),
        REPORT_CATEGORY,
        json!({
            "content_type": "application/json",
            "size_bytes": report_size,
            "studio": {
                "role": "render-report",
                "job_id": input.job_id.to_string(),
                "plan_document_id": plan_id.to_string(),
            }
        }),
    )
    .await?;

    // The delivery manifest, built exactly as `produce.deliver` builds one (§6.6 step 4).
    let mut entries: Vec<conveyor_produce::deliver::Entry> =
        Vec::with_capacity(1 + segment_documents.len());
    for document in std::iter::once(&export).chain(segment_documents.iter()) {
        entries.push(conveyor_produce::deliver::Entry {
            document_id: document.id.to_string(),
            title: document.title.clone(),
            kind: document.kind.clone(),
            category: document.category.clone(),
            content_type: document
                .meta
                .get("content_type")
                .and_then(Value::as_str)
                .map(str::to_owned),
            size_bytes: document.meta.get("size_bytes").and_then(Value::as_i64),
            content_hash: document.content_hash.clone(),
            status: document.status.clone(),
        });
    }
    let manifest = conveyor_produce::deliver::build(
        Some(format!("Render manifest {timeline_id}")),
        None,
        Utc::now().to_rfc3339(),
        entries,
    );
    let manifest_body = conveyor_produce::deliver::body_json(&manifest);
    let manifest_size = manifest_body.len() as i64;
    let manifest_hash = crate::spec::sha256_hex(manifest_body.as_bytes());
    let manifest_document = create_render_document_tx(
        &mut *tx,
        &ctx,
        action,
        project_id,
        card_id,
        Some(plan_id),
        "export",
        "Delivery manifest".to_owned(),
        None,
        Some(manifest_hash),
        Some(manifest_body),
        MANIFEST_CATEGORY,
        json!({
            "schema": conveyor_produce::deliver::SCHEMA,
            "source_hash": manifest.source_hash,
            "entry_count": manifest.entries.len(),
            "content_type": "application/json",
            "size_bytes": manifest_size,
            "studio": {
                "role": "manifest",
                "job_id": input.job_id.to_string(),
                "plan_document_id": plan_id.to_string(),
            }
        }),
    )
    .await?;

    // Record the render on the timeline as a new revision (§6.6 step 5).
    let mut meta = match &record.meta {
        Value::Object(map) => map.clone(),
        _ => serde_json::Map::new(),
    };
    let mut studio = match meta.get("studio") {
        Some(Value::Object(map)) => map.clone(),
        _ => serde_json::Map::new(),
    };
    studio.insert(
        "last_render".to_owned(),
        json!({
            "document_id": export.id.to_string(),
            "manifest_document_id": manifest_document.id.to_string(),
            "plan_document_id": plan_id.to_string(),
            "job_id": input.job_id.to_string(),
            "duration_seconds": duration_seconds,
            "loudness": loudness,
            "caption_mode": caption_mode,
            "timeline_version": timeline_version,
            "timeline_hash": timeline_hash,
            "rendered_at": Utc::now().to_rfc3339(),
        }),
    );
    meta.insert("studio".to_owned(), Value::Object(studio));
    let body_value = body_value_of(&record, action)?;
    let body_text = record.body.clone().ok_or_else(|| {
        tracing::error!(document = %record.id, "studio.render_finalize: the timeline has no body");
        ActionError::internal()
    })?;
    let body_hash = record
        .content_hash
        .clone()
        .unwrap_or_else(|| content_hash(&body_value));
    super::timeline::write_timeline_version_tx(
        &mut *tx,
        &ctx,
        &record,
        record.version,
        body_text,
        body_hash,
        Value::Object(meta),
        "render finalize",
        action,
        |current| {
            json!({
                "schema": super::timeline::CONFLICT_SCHEMA,
                "document_id": timeline_id,
                "base_version": record.version.get(),
                "head_version": current,
            })
        },
    )
    .await?;

    Ok(HandlerOutput::ok(RenderFinalizeOut {
        output_document_id: export.id,
        manifest_document_id: manifest_document.id,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{ActionKind, Effect};

    fn spec(name: &str) -> &'static crate::spec::ActionSpec {
        crate::registry::registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is not registered"))
    }

    #[test]
    fn the_preview_window_is_frame_aligned_and_carries_the_tolerance_frame() {
        // 30000/1001 is 3003 ticks per frame; 90 000 falls inside the frame starting at 87 087.
        let fps = [30_000, 1_001];
        let frame = frame_ticks(fps);
        assert_eq!(frame, 3_003);
        let (start, end) = preview_window(90_000, None, 180_000, fps).expect("window");
        let centre = 90_000 - 90_000 % frame;
        assert_eq!(centre, 87_087);
        assert_eq!(start, centre - frame);
        assert_eq!(end, centre + 2 * frame);
        assert!(start < 90_000 && end > 90_000);
    }

    #[test]
    fn a_preview_at_or_past_the_end_is_refused_with_the_empty_code() {
        let error = preview_window(180_000, None, 180_000, [30, 1]).expect_err("past the end");
        assert_eq!(error.status, 422);
        assert_eq!(error.code, "preview_empty");
    }

    #[test]
    fn a_window_over_the_scrubbing_cap_is_refused() {
        let error = preview_window(0, Some(MAX_WINDOW_TICKS + 1), 180_000, [30, 1])
            .expect_err("over the cap");
        assert_eq!(error.status, 422);
        // The field-level reason rides `errors[]` (#2164): `detail` is the shared schema
        // refusal, so the cap is asserted where it is carried.
        assert!(
            error
                .errors
                .iter()
                .any(|failure| failure.field == "window_ticks" && failure.detail.contains("cap")),
            "the refusal names the scrubbing cap: {:?}",
            error.errors
        );
    }

    #[test]
    fn the_timeline_fps_is_projected_to_an_integer_encoder_rate() {
        assert_eq!(integer_fps([30_000, 1_001]), 30);
        assert_eq!(integer_fps([24, 1]), 24);
        assert_eq!(integer_fps([0, 1]), 30);
        assert_eq!(frame_ticks([30_000, 1_001]), 3_003);
        assert_eq!(frame_ticks([30, 1]), 3_000);
    }

    #[test]
    fn a_clip_span_honours_its_rational_speed() {
        let mut clip: Clip = serde_json::from_value(serde_json::json!({
            "id": "clip_1",
            "media_document_id": Uuid::nil(),
            "media_hash": "a".repeat(64),
            "source_in_ticks": 0,
            "source_out_ticks": 90_000,
            "start_ticks": 45_000,
            "speed": {"num": 2, "den": 1},
            "fit": "cover",
        }))
        .expect("a clip");
        assert_eq!(clip_span(&clip), Some((45_000, 90_000)));
        clip.speed = super::super::timeline::Speed { num: 1, den: 2 };
        assert_eq!(clip_span(&clip), Some((45_000, 225_000)));
        clip.speed = super::super::timeline::Speed { num: 0, den: 1 };
        assert_eq!(clip_span(&clip), None);
    }

    #[test]
    fn the_actions_declare_the_designs_kind_effect_and_scope() {
        let preview = spec("studio.preview_render");
        assert_eq!(preview.kind, ActionKind::Internal);
        assert_eq!(preview.effect, Effect::Spend);
        assert_eq!(preview.scope_names(), vec!["studio:write"]);
        assert!(preview.idempotent);

        let status = spec("studio.render_status");
        assert_eq!(status.kind, ActionKind::Internal);
        assert_eq!(status.effect, Effect::Read);
        assert_eq!(status.scope_names(), vec!["studio:read"]);
        assert!(status.idempotent);
    }
}
