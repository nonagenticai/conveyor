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
//! W8 owns `studio.render_start`/`render_finalize`; this module deliberately does not anticipate
//! them. The final render remains authoritative.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_domain::compare::canonical_json;
use conveyor_store as store;
use conveyor_store::document::{DocumentFilter, DocumentPage};
use schemars::JsonSchema;

use crate::invoke::ActionError;
use crate::invoke::HandlerCtx;
use crate::spec::HandlerOutput;

use super::project::{ProjectSettings, settings_from_card};
use super::timeline::{
    Clip, TICKS_PER_SECOND, TimelineBody, TrackKind, body_value_of, timeline_record_tx,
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
fn picture_clips<'a>(body: &'a TimelineBody, start: u64, end: u64) -> Vec<(&'a Clip, bool)> {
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
    let card_id = record.card_id.ok_or_else(|| {
        ActionError::new(
            422,
            "timeline_unlinked",
            "the timeline is not linked to a project card",
        )
    })?;
    let card = super::timeline::project_card_tx(&mut *tx, &ctx, card_id).await?;
    let settings = settings_from_card(&card)?;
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
    let state = match job.status.as_str() {
        "pending" => "queued",
        "running" => "rendering",
        "succeeded" => "succeeded",
        _ => "failed",
    }
    .to_owned();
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
        assert!(error.detail.contains("cap"), "{}", error.detail);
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
