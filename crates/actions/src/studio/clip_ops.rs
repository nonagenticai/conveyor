#![forbid(unsafe_code)]
//! M5V — the three per-clip operations (#2418): regenerate one clip, re-narrate one clip and
//! replace one shot's TTS with an imported voice-over.
//!
//! The source is `docs/plans/merqi/M5V/video-editor-design.md` §4.3 (clip fields), §5.2 (the
//! `studio.*` family), §5.4 (the full mirror set) and §6.5 (the audio contract), and
//! `docs/plans/merqi/M2/orchestration-design.md` §2 (the regenerate-clip / renarrate-clip row).
//! w2v's `POST /api/runs/{id}/regenerate-clip` and `POST /api/runs/{id}/renarrate-clip` are the
//! behavioural reference; `ClipEdit.audio_url` with its probed `audio_seconds` is the voice-over
//! reference. The studio realises them over the one revisioned timeline document, so fixing a
//! defective shot does not re-run the whole production.
//!
//! **One revision per operation, through the one writer.** Every handler reads the timeline at
//! the caller's expected version, checks the version before spending anything, mutates exactly
//! one clip, validates the resulting body structurally and against the tenant's media rows, and
//! writes one new version through [`write_timeline_version_tx`]. The operation record
//! (`meta.studio.last_operation`) names the kind and the clip id, and rides the revision's
//! snapshot. Every other clip and track is left byte-identical.
//!
//! **Generation reuses the declared transports.** A regenerate selects the capability the
//! clip's media document was produced by (`meta.studio.source`: `image_gen`, `video_gen` or
//! `tts`) and calls the same transport `studio.media_generate` calls — `providers::generate_image`
//! / `generate_studio_video` / `providers::generate_speech` — under the tenant's registered destination
//! and sealed credential. The request carries that clip's generation parameters (a prompt, or the
//! narration text/voice/speed) and exactly one generation call is made; the replacement document
//! is stored and bound in the same revision. No new provider, credential or executor kind is
//! introduced.
//!
//! **The voice-over reads the probe the import already recorded.** `studio.media_import`
//! enqueues `media.probe_video`; when that job succeeds the runner records the probe document on
//! the job's `payload.result` (`store::runner::record_result`). The voice-over reads the newest
//! succeeded probe for the uploaded document, requires an audio stream and a measured duration,
//! and carries that `audio_seconds` on the revision's operation record. A source with no audio
//! stream, or a placement longer than the shot's slot, is refused before any write.
//!
//! The clip's narration is the clip on the audio/narration track, addressed by `clip_id`
//! (delivery decision on the issue's open question 3): `Clip` keeps its declared fields and no
//! schema field is added.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use rust_decimal::prelude::ToPrimitive;

use conveyor_domain::compare::{canonical_json, content_hash};
use conveyor_store as store;
use conveyor_store::document::{DocumentPatch, DocumentRecord};

use crate::control::invalid;
use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::integrations::audio::{SpeechIn, wav_duration_secs};
use crate::integrations::imagegen::GenerateImageIn;
use crate::integrations::video::{GenerateVideoIn, generate_studio_video};
use crate::invoke::{ActionError, HandlerCtx};
use crate::media::PROBE_VIDEO;
use crate::spec::HandlerOutput;

use super::media::MEDIA_CATEGORY;
use super::providers::GeneratedBytes;
use super::timeline::{
    Clip, TICKS_PER_SECOND, TimelineBody, TrackKind, body_value_of, expected_version_of,
    named_versions_of, studio_meta, timeline_record_tx, validate_media_tx,
    write_timeline_version_tx,
};

/// `produce.speech`'s own narration cap (`crates/actions/src/integrations/audio.rs`).
const MAX_NARRATION_CHARS: usize = 10_000;

/// The stored title a replacement image or re-narrated audio gets.
const REGENERATED_IMAGE_TITLE: &str = "Regenerated clip";
const REGENERATED_SPEECH_TITLE: &str = "Re-narrated clip";

// ── inputs and outputs ────────────────────────────────────────────────────────────────────

/// `studio.clip_regenerate` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClipRegenerateIn {
    /// The timeline document.
    pub document_id: Uuid,
    /// The version the caller read.
    pub expected_version: u64,
    /// The clip to regenerate; it must carry a generated media document.
    pub clip_id: String,
    /// The prompt for an image or video clip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// The narration text for a speech clip.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The selected capability's own closed knobs (`image`: size/seed/steps; `video`:
    /// duration_seconds/aspect_ratio/model; `speech`: voice/speed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

/// `studio.clip_regenerate` output: the revision and the replacement binding.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClipRegenerateOut {
    /// The new version (and revision seq).
    pub version: u64,
    /// Equal to `version`.
    pub revision_seq: u64,
    /// The regenerated clip.
    pub clip_id: String,
    /// The replacement media document.
    pub media_document_id: Uuid,
    /// The replacement bytes' sha256.
    pub media_hash: String,
    /// The provider's own job id, for a video generation; absent for image/speech.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_job_id: Option<String>,
    /// The revision's operation record.
    pub operation: Value,
}

/// `studio.clip_renarrate` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClipRenarrateIn {
    /// The timeline document.
    pub document_id: Uuid,
    /// The version the caller read.
    pub expected_version: u64,
    /// The narration clip on the audio track.
    pub clip_id: String,
    /// The narration text to synthesise; absent or empty is the typed `422`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The voice pack; absent means the service's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    /// The speaking rate; the declared bounds are 0.5–2.0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

/// `studio.clip_renarrate` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClipRenarrateOut {
    /// The new version (and revision seq).
    pub version: u64,
    /// Equal to `version`.
    pub revision_seq: u64,
    /// The re-narrated clip.
    pub clip_id: String,
    /// The new narration audio document.
    pub media_document_id: Uuid,
    /// The new bytes' sha256.
    pub media_hash: String,
    /// The synthesised WAV's measured length in seconds.
    pub audio_seconds: f64,
    /// The revision's operation record.
    pub operation: Value,
}

/// `studio.clip_voiceover` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClipVoiceoverIn {
    /// The timeline document.
    pub document_id: Uuid,
    /// The version the caller read.
    pub expected_version: u64,
    /// The narration clip on the audio track.
    pub clip_id: String,
    /// The imported audio document whose probe measured it.
    pub audio_document_id: Uuid,
}

/// `studio.clip_voiceover` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct ClipVoiceoverOut {
    /// The new version (and revision seq).
    pub version: u64,
    /// Equal to `version`.
    pub revision_seq: u64,
    /// The narrated clip.
    pub clip_id: String,
    /// The uploaded voice-over document now bound to the clip.
    pub media_document_id: Uuid,
    /// Its bytes' sha256.
    pub media_hash: String,
    /// The probe's measured audio length in seconds.
    pub audio_seconds: f64,
    /// The revision's operation record.
    pub operation: Value,
}

// ── shared read/mutate/write helpers ─────────────────────────────────────────────────────

/// The clip's position and kind on the timeline, refusing an unknown id with the timeline's own
/// typed invalid error before any spend.
fn clip_position(body: &TimelineBody, clip_id: &str) -> Result<(usize, usize), ActionError> {
    for (track_index, track) in body.tracks.iter().enumerate() {
        for (clip_index, clip) in track.clips.iter().enumerate() {
            if clip.id == clip_id {
                return Ok((track_index, clip_index));
            }
        }
    }
    Err(ActionError::new(
        422,
        "timeline_invalid",
        format!("no clip {clip_id:?} exists on the timeline"),
    ))
}

/// The optimistic-concurrency check, before anything is spent or written.
fn check_expected_version(
    record: &DocumentRecord,
    expected_version: u64,
) -> Result<(), ActionError> {
    let head = record.version.get();
    if head != expected_version {
        return Err(ActionError::new(
            409,
            "version_mismatch",
            format!(
                "the timeline is at version {head}, not {expected_version}; reload the head and \
                 retry"
            ),
        ));
    }
    Ok(())
}

/// A track this operation may edit: unlocked and of the addressed kind.
fn refusable_track(
    body: &TimelineBody,
    track_index: usize,
) -> Result<&super::timeline::Track, ActionError> {
    let track = &body.tracks[track_index];
    if track.locked {
        return Err(ActionError::new(
            409,
            "track_locked",
            format!(
                "the track {:?} is locked; unlock it before its clips change",
                track.id
            ),
        ));
    }
    Ok(track)
}

/// A clip's timeline duration in ticks (`(out - in) * den / num`); `None` when the speed or
/// range is malformed, which [`TimelineBody::validate`] names precisely afterwards.
fn clip_duration(clip: &Clip) -> Option<u64> {
    if clip.speed.num == 0 || clip.speed.den == 0 || clip.source_out_ticks <= clip.source_in_ticks {
        return None;
    }
    let ticks = u128::from(clip.source_out_ticks - clip.source_in_ticks)
        * u128::from(clip.speed.den)
        / u128::from(clip.speed.num);
    u64::try_from(ticks).ok()
}

/// Grow `duration_ticks` to cover the body's content, rounded up to a whole frame (§4.1).
///
/// The same floor `studio.timeline_apply` derives through its own writer; kept local so this unit
/// adds a module without editing the timeline action module.
fn grow_duration_to_cover(body: &mut TimelineBody) {
    let mut max_end: u64 = 0;
    for track in &body.tracks {
        for clip in &track.clips {
            if let Some(duration) = clip_duration(clip) {
                max_end = max_end.max(clip.start_ticks.saturating_add(duration));
            }
        }
        for cue in &track.captions {
            max_end = max_end.max(cue.end_ticks);
        }
    }
    let [frame_num, frame_den] = body.timebase.frame_rate;
    let mut derived = max_end;
    if frame_num > 0 && frame_den > 0 {
        let frame = u128::from(body.timebase.ticks_per_second) * u128::from(frame_den)
            / u128::from(frame_num);
        if frame > 0 {
            derived =
                u64::try_from(u128::from(max_end).div_ceil(frame) * frame).unwrap_or(u64::MAX);
        }
    }
    if body.duration_ticks < derived {
        body.duration_ticks = derived;
    }
}

/// The structural check of §4.6, as the family's typed 422.
fn validate_body(body: &TimelineBody) -> Result<(), ActionError> {
    body.validate()
        .map_err(|detail| ActionError::new(422, "timeline_invalid", detail))
}

/// Write one new timeline version through the one revision writer, mapping a race to the typed
/// conflict. Returns the new version.
#[allow(clippy::too_many_arguments)]
async fn write_revision_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    record: &DocumentRecord,
    expected_version: u64,
    body: TimelineBody,
    operation: Value,
    label: &str,
    action: &str,
) -> Result<u64, ActionError> {
    let expected = expected_version_of(expected_version)?;
    let named_versions = named_versions_of(&record.meta, record.id)?;
    let meta = studio_meta(&record.meta, &named_versions, operation)?;
    let body_value = serde_json::to_value(&body).map_err(|_| ActionError::internal())?;
    let document_id = record.id;
    let updated = write_timeline_version_tx(
        &mut *tx,
        ctx,
        record,
        expected,
        canonical_json(&body_value),
        content_hash(&body_value),
        meta,
        label,
        action,
        |current| {
            json!({
                "schema": "studio.conflict/1",
                "document_id": document_id,
                "base_version": expected_version,
                "head_version": current,
                "ops": [],
                "paths": [],
            })
        },
    )
    .await?;
    Ok(updated.version.get())
}

/// The clip's current media document, probed and hash-pinned exactly as `studio.timeline_apply`
/// resolves one: active in this tenant and carrying the bytes the clip names.
async fn clip_media_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    clip: &Clip,
) -> Result<DocumentRecord, ActionError> {
    let document = store::document::get_document_tx(&mut *tx, ctx.tenant, clip.media_document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, "studio.clip_ops"))?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "media_unresolved",
                format!(
                    "clip {:?} names media document {} that this tenant does not have",
                    clip.id, clip.media_document_id
                ),
            )
        })?;
    if document.status != "active"
        || document.content_hash.as_deref() != Some(clip.media_hash.as_str())
    {
        return Err(ActionError::new(
            422,
            "media_unresolved",
            format!(
                "clip {:?} names media document {} whose active content does not hash to {}",
                clip.id, clip.media_document_id, clip.media_hash
            ),
        ));
    }
    Ok(document)
}

/// Link a freshly stored replacement into the project's media bin: its card, `media` category
/// and `meta.studio` provenance. The row was created in this transaction, so this is one version
/// bump and no second revision (the same link `studio.media_import` performs).
async fn link_media_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    document_id: Uuid,
    card_id: Option<Uuid>,
    studio: Value,
) -> Result<DocumentRecord, ActionError> {
    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(ActionError::internal)?;
    let mut meta = if record.meta.is_object() {
        record.meta.clone()
    } else {
        json!({})
    };
    if let Value::Object(map) = &mut meta {
        map.insert("studio".to_owned(), studio);
    }
    store::document::update_document_tx(
        &mut *tx,
        ctx.tenant,
        document_id,
        record.version,
        &DocumentPatch {
            title: None,
            meta: Some(meta),
            body: None,
            content_hash: None,
            card_id,
            publishable: None,
            category: Some(MEDIA_CATEGORY.to_owned()),
            unit: None,
            status: None,
            updated_by: Some(ctx.actor_id),
        },
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))
}

/// Store generated bytes as one media document and link it into the project.
#[allow(clippy::too_many_arguments)]
async fn store_generated_media_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    title: &str,
    generated: GeneratedBytes,
    project_id: Option<Uuid>,
    card_id: Option<Uuid>,
    studio: Value,
) -> Result<(Uuid, String), ActionError> {
    let (created, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action,
            title,
            content_type: generated.content_type,
            kind: "document",
            project_id,
            card_id: None,
            parent_document_id: None,
            category: None,
            unit: None,
            meta: None,
        },
        generated.bytes,
    )
    .await?;
    let document_id: Uuid = created.id.parse().map_err(|error| {
        tracing::error!(
            %error,
            action,
            "studio.clip_ops: the stored media document id is not a UUID"
        );
        ActionError::internal()
    })?;
    let record = link_media_tx(&mut *tx, ctx, action, document_id, card_id, studio).await?;
    let media_hash = record.content_hash.ok_or_else(ActionError::internal)?;
    Ok((document_id, media_hash))
}

/// The successor of a revisioned body: `duration_ticks` grown to cover the content, then the
/// same structural check every timeline write runs.
fn finish_body(mut body: TimelineBody) -> Result<TimelineBody, ActionError> {
    grow_duration_to_cover(&mut body);
    validate_body(&body)?;
    Ok(body)
}

// ── the clip's generation provenance and parameters ─────────────────────────────────────

/// The capability that produced the clip's media document (`meta.studio.source`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SourceKind {
    Image,
    Video,
    Speech,
}

impl SourceKind {
    /// The `meta.studio.source` label the media bin records.
    fn label(self) -> &'static str {
        match self {
            Self::Image => "image_gen",
            Self::Video => "video_gen",
            Self::Speech => "tts",
        }
    }
}

/// Read the provenance of the clip's media document.
fn source_kind(media: &DocumentRecord, clip_id: &str) -> Result<SourceKind, ActionError> {
    match media.meta.pointer("/studio/source").and_then(Value::as_str) {
        Some("image_gen") => Ok(SourceKind::Image),
        Some("video_gen") => Ok(SourceKind::Video),
        Some("tts") => Ok(SourceKind::Speech),
        Some(other) => Err(ActionError::new(
            422,
            "not_regenerable",
            format!(
                "clip {clip_id:?} carries a {other:?} asset; only a generated clip can be \
                 regenerated"
            ),
        )),
        None => Err(ActionError::new(
            422,
            "not_regenerable",
            format!(
                "clip {clip_id:?} carries no generated-media provenance; only a generated clip \
                 can be regenerated"
            ),
        )),
    }
}

/// The image capability's closed params (`studio.media_generate` declares the same set).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImageParams {
    #[serde(default)]
    size: Option<crate::integrations::imagegen::ImageSize>,
    #[serde(default)]
    seed: Option<u64>,
    #[serde(default)]
    steps: Option<u32>,
}

/// The video capability's closed params.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct VideoParams {
    #[serde(default)]
    duration_seconds: Option<u32>,
    #[serde(default)]
    aspect_ratio: Option<String>,
    #[serde(default)]
    model: Option<String>,
}

/// The speech capability's closed params.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpeechParams {
    #[serde(default)]
    voice: Option<String>,
    #[serde(default)]
    speed: Option<f64>,
}

/// Parse a capability's closed params object; an unknown member is the caller's 422.
fn parse_params<T>(params: Option<Value>, kind: &str) -> Result<T, ActionError>
where
    T: serde::de::DeserializeOwned + Default,
{
    match params {
        None | Some(Value::Null) => Ok(T::default()),
        Some(value) => serde_json::from_value(value).map_err(|error| {
            invalid(
                "params",
                "invalid_value",
                format!("the {kind} params are not the closed set this kind accepts: {error}"),
            )
        }),
    }
}

/// The prompt an image or video regeneration requires.
fn require_prompt(prompt: Option<&str>) -> Result<String, ActionError> {
    let prompt = prompt.map(str::trim).unwrap_or_default();
    if prompt.is_empty() {
        return Err(invalid(
            "prompt",
            "required",
            "a regeneration needs the prompt for this clip",
        ));
    }
    Ok(prompt.to_owned())
}

/// The declared narration bounds (`produce.speech`'s route accepts 0.5–2.0).
fn validate_speed(speed: Option<f64>) -> Result<(), ActionError> {
    if let Some(speed) = speed
        && !(0.5..=2.0).contains(&speed)
    {
        return Err(invalid(
            "speed",
            "out_of_range",
            "must be between 0.5 and 2.0",
        ));
    }
    Ok(())
}

/// Seconds to the timeline's 90 kHz ticks, rounded to the nearest tick.
fn seconds_to_ticks(seconds: f64) -> Option<u64> {
    let ticks = seconds * f64::from(TICKS_PER_SECOND);
    if !ticks.is_finite() || ticks < 1.0 {
        return None;
    }
    Some(ticks.round() as u64)
}

// ── P1 — regenerate one clip ─────────────────────────────────────────────────────────────

/// Re-run the generation for exactly one clip and bind the replacement as one revisioned edit.
#[crate::action(
    name = "studio.clip_regenerate",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = true,
    timeout_ms = 1_500_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant",
    captures_usage = true
)]
async fn studio_clip_regenerate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClipRegenerateIn,
) -> Result<HandlerOutput<ClipRegenerateOut>, ActionError> {
    let action = "studio.clip_regenerate";
    let document_id = input.document_id;
    let expected_version = input.expected_version;
    let clip_id = input.clip_id.clone();
    // Everything that can refuse refuses BEFORE the provider is called: a malformed or stale
    // version, an unknown clip, a locked track, an imported asset, and the kind's parameters.
    expected_version_of(expected_version)?;
    let record = timeline_record_tx(&mut *tx, &ctx, document_id).await?;
    check_expected_version(&record, expected_version)?;
    let head_value = body_value_of(&record, action)?;
    let mut body: TimelineBody = serde_json::from_value(head_value).map_err(|error| {
        ActionError::new(
            422,
            "timeline_invalid",
            format!("the body does not match studio.timeline/1: {error}"),
        )
    })?;
    let (track_index, clip_index) = clip_position(&body, &clip_id)?;
    refusable_track(&body, track_index)?;
    let clip = body.tracks[track_index].clips[clip_index].clone();
    let media = clip_media_tx(&mut *tx, &ctx, &clip).await?;
    let kind = source_kind(&media, &clip_id)?;

    let (media_document_id, media_hash, provider_job_id) = match kind {
        SourceKind::Image => {
            if input.text.is_some() {
                return Err(invalid(
                    "text",
                    "not_allowed_for_source",
                    "this clip's media is an image; regenerate takes a prompt, not text",
                ));
            }
            let prompt = require_prompt(input.prompt.as_deref())?;
            let params: ImageParams = parse_params(input.params, "image")?;
            let generated = super::providers::generate_image(
                &mut *tx,
                &ctx,
                action,
                GenerateImageIn {
                    prompt,
                    size: params.size,
                    seed: params.seed,
                    steps: params.steps,
                },
            )
            .await?;
            let studio = json!({"role": "media", "source": kind.label()});
            let (id, hash) = store_generated_media_tx(
                &mut *tx,
                &ctx,
                action,
                REGENERATED_IMAGE_TITLE,
                generated,
                record.project_id,
                record.card_id,
                studio,
            )
            .await?;
            (id, hash, None)
        }
        SourceKind::Video => {
            if input.text.is_some() {
                return Err(invalid(
                    "text",
                    "not_allowed_for_source",
                    "this clip's media is a clip; regenerate takes a prompt, not text",
                ));
            }
            let prompt = require_prompt(input.prompt.as_deref())?;
            let params: VideoParams = parse_params(input.params, "video")?;
            let generated = generate_studio_video(
                &mut *tx,
                ctx.clone(),
                GenerateVideoIn {
                    prompt,
                    source_document: None,
                    duration_seconds: params.duration_seconds,
                    aspect_ratio: params.aspect_ratio,
                    model: params.model,
                },
            )
            .await?;
            let studio = json!({
                "role": "media",
                "source": kind.label(),
                "provider_job_id": generated.provider_job_id.clone(),
            });
            let linked = link_media_tx(
                &mut *tx,
                &ctx,
                action,
                generated.document_id,
                record.card_id,
                studio,
            )
            .await?;
            let hash = linked.content_hash.ok_or_else(ActionError::internal)?;
            (generated.document_id, hash, Some(generated.provider_job_id))
        }
        SourceKind::Speech => {
            if input.prompt.is_some() {
                return Err(invalid(
                    "prompt",
                    "not_allowed_for_source",
                    "this clip's media is narration; regenerate takes text, not a prompt",
                ));
            }
            let text = input.text.as_deref().map(str::trim).unwrap_or_default();
            if text.is_empty() {
                return Err(invalid(
                    "text",
                    "required",
                    "this clip's media is narration; regenerate needs the text to synthesise",
                ));
            }
            if text.chars().count() > MAX_NARRATION_CHARS {
                return Err(invalid(
                    "text",
                    "too_long",
                    format!("narration is capped at {MAX_NARRATION_CHARS} characters"),
                ));
            }
            let params: SpeechParams = parse_params(input.params, "speech")?;
            validate_speed(params.speed)?;
            let generated = super::providers::generate_speech(
                &mut *tx,
                &ctx,
                SpeechIn {
                    text: text.to_owned(),
                    voice: params.voice,
                    speed: params.speed,
                    voice_acting: None,
                    lexicon: None,
                    language: None,
                },
            )
            .await?;
            let studio = json!({"role": "media", "source": kind.label()});
            let (id, hash) = store_generated_media_tx(
                &mut *tx,
                &ctx,
                action,
                REGENERATED_SPEECH_TITLE,
                generated,
                record.project_id,
                record.card_id,
                studio,
            )
            .await?;
            (id, hash, None)
        }
    };

    // Bind ONLY the addressed clip. Every other clip id, media document and hash is untouched.
    body.tracks[track_index].clips[clip_index].media_document_id = media_document_id;
    body.tracks[track_index].clips[clip_index].media_hash = media_hash.clone();
    let body = finish_body(body)?;
    validate_media_tx(&mut *tx, &ctx, &body).await?;

    let operation = json!({
        "kind": "clip_regenerate",
        "clip_id": clip_id.clone(),
        "media_document_id": media_document_id,
        "media_hash": media_hash.clone(),
        "source": kind.label(),
        "provider_job_id": provider_job_id.clone(),
    });
    let version = write_revision_tx(
        &mut *tx,
        &ctx,
        &record,
        expected_version,
        body,
        operation.clone(),
        "regenerated clip",
        action,
    )
    .await?;
    Ok(HandlerOutput::ok(ClipRegenerateOut {
        version,
        revision_seq: version,
        clip_id,
        media_document_id,
        media_hash,
        provider_job_id,
        operation,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

// ── P2 — re-narrate one clip ─────────────────────────────────────────────────────────────

/// Re-synthesise exactly one narration clip through `produce.speech` and bind the new audio.
#[crate::action(
    name = "studio.clip_renarrate",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = true,
    timeout_ms = 1_500_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant",
    captures_usage = true
)]
async fn studio_clip_renarrate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClipRenarrateIn,
) -> Result<HandlerOutput<ClipRenarrateOut>, ActionError> {
    let action = "studio.clip_renarrate";
    let document_id = input.document_id;
    let expected_version = input.expected_version;
    let clip_id = input.clip_id.clone();
    expected_version_of(expected_version)?;
    let record = timeline_record_tx(&mut *tx, &ctx, document_id).await?;
    check_expected_version(&record, expected_version)?;
    let head_value = body_value_of(&record, action)?;
    let mut body: TimelineBody = serde_json::from_value(head_value).map_err(|error| {
        ActionError::new(
            422,
            "timeline_invalid",
            format!("the body does not match studio.timeline/1: {error}"),
        )
    })?;
    let (track_index, clip_index) = clip_position(&body, &clip_id)?;
    let track = refusable_track(&body, track_index)?;
    if track.kind != TrackKind::Audio {
        return Err(invalid(
            "clip_id",
            "not_narration",
            format!(
                "clip {clip_id:?} is on the {:?} track; re-narrate addresses a narration clip on \
                 an audio track",
                track.kind
            ),
        ));
    }
    // The typed refusal for a clip with no narration text, before any synthesis is issued.
    let text = input.text.as_deref().map(str::trim).unwrap_or_default();
    if text.is_empty() {
        return Err(invalid(
            "text",
            "required",
            format!(
                "clip {clip_id:?} carries no narration text; re-narrate needs the text it \
                 synthesises"
            ),
        ));
    }
    if text.chars().count() > MAX_NARRATION_CHARS {
        return Err(invalid(
            "text",
            "too_long",
            format!("narration is capped at {MAX_NARRATION_CHARS} characters"),
        ));
    }
    validate_speed(input.speed)?;

    // One synthesis request carrying the clip's exact text, voice and speed.
    let generated = super::providers::generate_speech(
        &mut *tx,
        &ctx,
        SpeechIn {
            text: text.to_owned(),
            voice: input.voice.clone(),
            speed: input.speed,
            voice_acting: None,
            lexicon: None,
            language: None,
        },
    )
    .await?;
    // The measured length of the WAV the host returned; never a fabricated duration.
    let audio_seconds = wav_duration_secs(&generated.bytes)
        .and_then(|seconds| seconds.to_f64())
        .ok_or_else(|| {
            ActionError::new(
                502,
                "upstream_invalid_audio",
                "the narration host returned bytes that are not a readable WAV; nothing was bound",
            )
        })?;
    let audio_ticks = seconds_to_ticks(audio_seconds).ok_or_else(|| {
        ActionError::new(
            422,
            "audio_unmeasured",
            format!("the synthesised audio measures {audio_seconds} seconds"),
        )
    })?;

    let studio = json!({
        "role": "media",
        "source": SourceKind::Speech.label(),
        "duration_ticks": audio_ticks,
    });
    let (media_document_id, media_hash) = store_generated_media_tx(
        &mut *tx,
        &ctx,
        action,
        REGENERATED_SPEECH_TITLE,
        generated,
        record.project_id,
        record.card_id,
        studio,
    )
    .await?;

    let clip = &mut body.tracks[track_index].clips[clip_index];
    clip.media_document_id = media_document_id;
    clip.media_hash = media_hash.clone();
    // The new audio is the shot: trim the clip to exactly the synthesised length.
    clip.source_in_ticks = 0;
    clip.source_out_ticks = audio_ticks;
    let body = finish_body(body)?;
    validate_media_tx(&mut *tx, &ctx, &body).await?;

    let operation = json!({
        "kind": "clip_renarrate",
        "clip_id": clip_id.clone(),
        "media_document_id": media_document_id,
        "media_hash": media_hash.clone(),
        "audio_seconds": audio_seconds,
        "voice": input.voice.clone(),
        "speed": input.speed,
    });
    let version = write_revision_tx(
        &mut *tx,
        &ctx,
        &record,
        expected_version,
        body,
        operation.clone(),
        "re-narrated clip",
        action,
    )
    .await?;
    Ok(HandlerOutput::ok(ClipRenarrateOut {
        version,
        revision_seq: version,
        clip_id,
        media_document_id,
        media_hash,
        audio_seconds,
        operation,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}

// ── P3 — uploaded voice-over ─────────────────────────────────────────────────────────────

/// The newest succeeded `media.probe_video` result for one document, as the runner recorded it on
/// the job's `payload.result` (`store::runner::record_result`).
pub(super) async fn probe_result_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    document_id: Uuid,
) -> Result<Option<Value>, ActionError> {
    let payload: Option<Value> = sqlx::query_scalar(
        "SELECT payload
           FROM job
          WHERE tenant_id = $1
            AND kind = $2
            AND status = 'succeeded'
            AND EXISTS (
                SELECT 1
                  FROM jsonb_array_elements(COALESCE(payload->'inputs', '[]'::jsonb)) AS input
                 WHERE input->>'document_id' = $3
            )
          ORDER BY updated_at DESC
          LIMIT 1",
    )
    .bind(ctx.tenant.as_uuid())
    .bind(PROBE_VIDEO)
    .bind(document_id.to_string())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| {
        tracing::error!(
            %error,
            %document_id,
            "studio.clip_voiceover: read the document's probe job"
        );
        ActionError::internal()
    })?;
    Ok(payload.and_then(|payload| payload.get("result").cloned()))
}

/// The length a probe measured, or `None` when it measured none.
pub(super) fn probed_seconds(probe: &Value) -> Option<f64> {
    probe
        .get("duration_seconds")
        .and_then(Value::as_f64)
        .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
}

/// Replace one shot's TTS with an imported, probed voice-over.
#[crate::action(
    name = "studio.clip_voiceover",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_clip_voiceover(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ClipVoiceoverIn,
) -> Result<HandlerOutput<ClipVoiceoverOut>, ActionError> {
    let action = "studio.clip_voiceover";
    let document_id = input.document_id;
    let expected_version = input.expected_version;
    let clip_id = input.clip_id.clone();
    expected_version_of(expected_version)?;
    let record = timeline_record_tx(&mut *tx, &ctx, document_id).await?;
    check_expected_version(&record, expected_version)?;
    let head_value = body_value_of(&record, action)?;
    let mut body: TimelineBody = serde_json::from_value(head_value).map_err(|error| {
        ActionError::new(
            422,
            "timeline_invalid",
            format!("the body does not match studio.timeline/1: {error}"),
        )
    })?;
    let (track_index, clip_index) = clip_position(&body, &clip_id)?;
    let track = refusable_track(&body, track_index)?;
    if track.kind != TrackKind::Audio {
        return Err(invalid(
            "clip_id",
            "not_narration",
            format!(
                "clip {clip_id:?} is on the {:?} track; a voice-over replaces a narration clip on \
                 an audio track",
                track.kind
            ),
        ));
    }

    // The uploaded document this tenant owns, hash-pinned.
    let audio = store::document::get_document_tx(&mut *tx, ctx.tenant, input.audio_document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("such audio document"))?;
    if audio.status != "active" {
        return Err(ActionError::resource_not_found(
            "such active audio document",
        ));
    }
    let media_hash = audio.content_hash.clone().ok_or_else(|| {
        ActionError::new(
            422,
            "media_unresolved",
            format!(
                "audio document {} carries no content hash to pin on the clip",
                input.audio_document_id
            ),
        )
    })?;

    // The probe the import already recorded: an audio stream and a measured duration, or a typed
    // refusal before any write.
    let probe = probe_result_tx(&mut *tx, &ctx, input.audio_document_id)
        .await?
        .ok_or_else(|| {
            ActionError::new(
                422,
                "probe_missing",
                format!(
                    "audio document {} has no succeeded media.probe_video result; import it \
                     through studio.media_import and let the probe finish",
                    input.audio_document_id
                ),
            )
        })?;
    let has_audio = probe
        .get("streams")
        .and_then(Value::as_array)
        .is_some_and(|streams| {
            streams
                .iter()
                .any(|stream| stream.get("codec_type").and_then(Value::as_str) == Some("audio"))
        });
    if !has_audio {
        return Err(ActionError::new(
            422,
            "not_audio",
            format!(
                "the probe reports no audio stream for document {}; a voice-over must be audio",
                input.audio_document_id
            ),
        ));
    }
    let audio_seconds = probed_seconds(&probe).ok_or_else(|| {
        ActionError::new(
            422,
            "probe_unmeasured",
            format!(
                "the probe for document {} reports no measured duration; an unmeasured \
                 voice-over is never trimmed or fabricated",
                input.audio_document_id
            ),
        )
    })?;
    let audio_ticks = seconds_to_ticks(audio_seconds).ok_or_else(|| {
        ActionError::new(
            422,
            "audio_unmeasured",
            format!("the uploaded audio measures {audio_seconds} seconds"),
        )
    })?;

    // Bind exactly this clip and trim it to the probed length. An over-length placement is the
    // timeline's own overlap refusal in `validate_body`; it is never trimmed silently (§4.2).
    let clip = &mut body.tracks[track_index].clips[clip_index];
    clip.media_document_id = input.audio_document_id;
    clip.media_hash = media_hash.clone();
    clip.source_in_ticks = 0;
    clip.source_out_ticks = audio_ticks;
    let body = finish_body(body)?;
    validate_media_tx(&mut *tx, &ctx, &body).await?;

    let operation = json!({
        "kind": "clip_voiceover",
        "clip_id": clip_id.clone(),
        "media_document_id": input.audio_document_id,
        "media_hash": media_hash.clone(),
        "audio_seconds": audio_seconds,
    });
    let version = write_revision_tx(
        &mut *tx,
        &ctx,
        &record,
        expected_version,
        body,
        operation.clone(),
        "voice-over attached",
        action,
    )
    .await?;
    Ok(HandlerOutput::ok(ClipVoiceoverOut {
        version,
        revision_seq: version,
        clip_id,
        media_document_id: input.audio_document_id,
        media_hash,
        audio_seconds,
        operation,
    })
    .with_etag(crate::board::etag_of(
        i64::try_from(version).unwrap_or(i64::MAX),
    )))
}
