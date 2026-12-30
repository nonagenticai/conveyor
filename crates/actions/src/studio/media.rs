#![forbid(unsafe_code)]
//! M5V W3 — the media bin: import, list and tenant-service generation
//! (`docs/plans/merqi/M5V/video-editor-design.md` §3.3, §5.2 actions 9–11, §6.6, §11 W3).
//!
//! The bin is not a catalogue: it is the card's `document` rows whose `meta.studio.role` is
//! `media` (§3.3). Import copies a stored document's or a web URL's bytes into one such row
//! through the one byte writer (`create_from_bytes`), links it to the project card and enqueues
//! the executor kinds §6.3/§7.6 name: `media.probe_video` always, `media.proxy` for video and
//! `media.waveform` for video or audio. The jobs are ledger rows; the W6 executors consume them.
//!
//! Generation selects the existing capability the caller's `kind` names
//! (`media.generate_image`, `media.generate_video`, `produce.speech`), calls it through the
//! tenant's registered destination and sealed credential (see [`super::providers`]) and links the
//! stored document into the bin, so no credential — and no provider dialect — reaches the caller.
//! A tenant that registered no destination or sealed no credential gets the typed contract
//! `unconfigured` refusal.

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_store as store;
use conveyor_store::document::{DocumentPatch, DocumentRecord};

use crate::control::store_error;
use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::integrations::audio::SpeechIn;
use crate::integrations::imagegen::{GenerateImageIn, ImageSize};
use crate::integrations::video::{GenerateVideoIn, generate_video};
use crate::invoke::{ActionError, HandlerCtx};
use crate::media::{PROBE_VIDEO, enqueue_job};
use crate::spec::HandlerOutput;

use super::timeline::{TICKS_PER_SECOND, project_card_tx};

/// The promoted `document.category` a media-bin document carries.
pub(crate) const MEDIA_CATEGORY: &str = "media";

/// The one document role an import or a generation writes (§3.3's `media` row). Render
/// artefacts — proxies, waveforms, segments, renders — carry their own roles and are never
/// import targets, so the vocabulary is closed to what this slice can honestly produce.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MediaBinRole {
    /// An imported or generated asset in the media bin.
    Media,
}

impl MediaBinRole {
    /// The stored role string.
    fn as_str(self) -> &'static str {
        match self {
            Self::Media => "media",
        }
    }
}

/// The source of an import: an existing document or a web URL.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum MediaSourceIn {
    /// The bytes of a stored document this tenant owns.
    Document(MediaSourceDocument),
    /// A web URL fetched into the bin.
    Url(MediaSourceUrl),
}

/// A stored-document source.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaSourceDocument {
    /// The document whose bytes become the media asset.
    pub document_id: Uuid,
}

/// A web-URL source.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaSourceUrl {
    /// An absolute `http`/`https` URL.
    pub url: String,
}

/// `studio.media_import` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaImportIn {
    /// The `video_project` card.
    pub card_id: Uuid,
    /// The bytes' origin.
    pub source: MediaSourceIn,
    /// The media document's title.
    pub title: String,
    /// The document's role in the bin; `media` is the only bin role this slice writes.
    pub role: MediaBinRole,
}

/// The probe job an import enqueued.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MediaProbeOut {
    /// The `media.probe_video` job row.
    pub job_id: Uuid,
    /// The executor kind, exactly `media.probe_video`.
    pub kind: String,
}

/// `studio.media_import` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MediaImportOut {
    /// The media document the bin now carries.
    pub document_id: String,
    /// The probe job that measures it.
    pub probe: MediaProbeOut,
    /// The `media.proxy` job, when the asset is video.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_job_id: Option<Uuid>,
}

/// Import a stored document or a web URL into the project's media bin.
#[crate::action(
    name = "studio.media_import",
    version = 1,
    kind = "internal",
    scopes = ["studio:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_media_import(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MediaImportIn,
) -> Result<HandlerOutput<MediaImportOut>, ActionError> {
    let action = "studio.media_import";
    let title = input.title.trim();
    if title.is_empty() {
        return Err(invalid("title", "required", "must not be empty"));
    }
    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(
            "title",
            "too_long",
            format!("a media title is capped at {MAX_TITLE_CHARS} characters"),
        ));
    }
    let card = project_card_tx(&mut *tx, &ctx, input.card_id).await?;

    // The bytes and their declared type, from the source the caller named.
    let (bytes, content_type, source) = match input.source {
        MediaSourceIn::Document(source) => {
            let loaded = crate::documents::actions::fetch_bytes(
                &mut *tx,
                ctx.tenant,
                source.document_id,
                action,
            )
            .await
            .map_err(|error| {
                if error.status == 404 {
                    invalid(
                        "source.document_id",
                        "not_found",
                        "no active document with bytes this tenant has",
                    )
                } else {
                    error
                }
            })?;
            (loaded.bytes, loaded.content_type, "upload")
        }
        MediaSourceIn::Url(source) => {
            let (bytes, content_type) = super::providers::fetch_url(&source.url).await?;
            (bytes, content_type, "url_ingest")
        }
    };
    let group = media_group(&content_type).ok_or_else(|| {
        invalid(
            "source",
            "not_media",
            format!(
                "a media asset is video/mp4, audio/wav, audio/mpeg, image/png or image/jpeg, \
                 not {content_type:?}"
            ),
        )
    })?;

    let project_id = store::document::card_project_tx(&mut *tx, ctx.tenant, card.card.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let (created, _version) = create_from_bytes(
        &mut *tx,
        &ctx.call(),
        NewBytesDocument {
            action,
            title,
            content_type: &content_type,
            kind: "document",
            project_id,
            card_id: None,
            parent_document_id: None,
            category: Some(MEDIA_CATEGORY.to_owned()),
            unit: None,
            meta: Some(json!({
                "studio": studio_meta(source, json!({})),
            })),
        },
        bytes,
    )
    .await?;
    let document_id: Uuid = created.id.parse().map_err(|error| {
        tracing::error!(%error, "studio.media_import: the stored document id is not a UUID");
        ActionError::internal()
    })?;
    link_into_bin_tx(
        &mut *tx,
        &ctx,
        action,
        document_id,
        card.card.id,
        &studio_meta(source, json!({})),
    )
    .await?;

    // The executor kinds §6.3/§7.6 name. The probe measures the asset; a video also gets its
    // editing proxy, and video/audio their scrubbing peaks. The W6 executors run these rows.
    let name = input_name(group, &content_type);
    let probe = enqueue_job(
        &mut *tx,
        &ctx,
        PROBE_VIDEO,
        json!({"input": name}),
        Some(BTreeMap::from([(name.clone(), document_id)])),
    )
    .await?;
    let proxy_job_id = if group == MediaGroup::Video {
        Some(
            enqueue_job(
                &mut *tx,
                &ctx,
                PROXY_KIND,
                json!({
                    "source": name,
                    "height": PROXY_HEIGHT,
                    "codec": "h264",
                    "bitrate": PROXY_BITRATE,
                    "gop_ticks": PROXY_GOP_TICKS,
                }),
                Some(BTreeMap::from([(name.clone(), document_id)])),
            )
            .await?
            .job_id,
        )
    } else {
        None
    };
    if group != MediaGroup::Image {
        enqueue_job(
            &mut *tx,
            &ctx,
            WAVEFORM_KIND,
            json!({
                "source": name,
                "samples_per_second": WAVEFORM_SAMPLES_PER_SECOND,
                "channels": WAVEFORM_CHANNELS,
            }),
            Some(BTreeMap::from([(name, document_id)])),
        )
        .await?;
    }

    Ok(HandlerOutput::created(MediaImportOut {
        document_id: document_id.to_string(),
        probe: MediaProbeOut {
            job_id: probe.job_id,
            kind: probe.kind,
        },
        proxy_job_id,
    }))
}

/// `studio.media_list` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaListIn {
    /// The `video_project` card.
    pub card_id: Uuid,
    /// Only this bin role; absent lists every media document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<MediaBinRole>,
    /// Opaque cursor from the previous page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// Page size, default 50, max 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// One media-bin document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MediaDocumentOut {
    /// The document id a clip references.
    pub document_id: String,
    /// Its display title.
    pub title: String,
    /// Always `media`.
    pub role: String,
    /// `upload | url_ingest | image_gen | video_gen | tts` (§3.3).
    pub source: Option<String>,
    /// The stored MIME type.
    pub content_type: Option<String>,
    /// The stored byte length.
    pub size_bytes: Option<i64>,
    /// The bytes' sha256 — the hash a clip pins.
    pub content_hash: Option<String>,
    /// Pixel width, when the asset's producer or importer declared one.
    pub width: Option<u32>,
    /// Pixel height.
    pub height: Option<u32>,
    /// Duration in 90 kHz ticks, when known at write time (the probe fills it asynchronously).
    pub duration_ticks: Option<u64>,
    /// Audio sample rate in hertz, when known at write time.
    pub sample_rate: Option<u32>,
    /// Audio channel count, when known at write time.
    pub channels: Option<u32>,
    /// The document's optimistic version.
    pub version: u64,
    /// When the document last changed (RFC 3339).
    pub updated_at: String,
}

/// `studio.media_list` output: one page of the card's media documents.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MediaListOut {
    /// The page's rows, newest first.
    pub items: Vec<MediaDocumentOut>,
    /// The cursor for the next page, when one exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

/// Read one page of the project's media bin.
#[crate::action(
    name = "studio.media_list",
    version = 1,
    kind = "internal",
    scopes = ["studio:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn studio_media_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MediaListIn,
) -> Result<MediaListOut, ActionError> {
    let action = "studio.media_list";
    let card = project_card_tx(&mut *tx, &ctx, input.card_id).await?;
    let limit = i64::from(input.limit.unwrap_or(50).clamp(1, 200));
    let role = input.role.unwrap_or(MediaBinRole::Media).as_str();
    let (rows, next_cursor) = store::document::list_documents_tx(
        &mut *tx,
        ctx.tenant,
        &store::document::DocumentFilter {
            card_id: Some(card.card.id),
            category: Some(MEDIA_CATEGORY.to_owned()),
            ..store::document::DocumentFilter::default()
        },
        &store::document::DocumentPage {
            cursor: input.cursor.clone(),
            limit,
        },
    )
    .await
    .map_err(|error| crate::documents::document_error(error, action))?;
    let items = rows
        .into_iter()
        .filter(|record| record.status == "active")
        .filter(|record| record.meta.pointer("/studio/role").and_then(Value::as_str) == Some(role))
        .map(media_document_out)
        .collect();
    Ok(MediaListOut { items, next_cursor })
}

/// `studio.media_generate` input.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MediaGenerateIn {
    /// The `video_project` card.
    pub card_id: Uuid,
    /// Which capability to select.
    pub kind: MediaGenerateKind,
    /// What to draw or film (`image`/`video` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// What to narrate (`speech` only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The capability's own knobs, closed per kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

/// The three generation capabilities the studio selects between (§5.2 action 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum MediaGenerateKind {
    /// `media.generate_image`.
    Image,
    /// `media.generate_video`.
    Video,
    /// `produce.speech`.
    Speech,
}

/// The image capability's params (the same closed set `media.generate_image` declares).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImageParams {
    #[serde(default)]
    size: Option<ImageSize>,
    #[serde(default)]
    seed: Option<u64>,
    #[serde(default)]
    steps: Option<u32>,
}

/// The video capability's params (the same closed set `media.generate_video` declares).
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

/// The speech capability's params (the same closed set `produce.speech` declares).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpeechParams {
    #[serde(default)]
    voice: Option<String>,
    #[serde(default)]
    speed: Option<f64>,
}

/// `studio.media_generate` output.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct MediaGenerateOut {
    /// The media document the bin now carries.
    pub document_id: String,
    /// The asynchronous job a future executor may back a kind with; absent when the call was
    /// synchronous, which is every capability the studio selects today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub job_id: Option<Uuid>,
}

/// Generate narration, a still or a clip through the tenant's registered destination.
#[crate::action(
    name = "studio.media_generate",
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
async fn studio_media_generate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MediaGenerateIn,
) -> Result<HandlerOutput<MediaGenerateOut>, ActionError> {
    let action = "studio.media_generate";
    let card = project_card_tx(&mut *tx, &ctx, input.card_id).await?;
    // The project the bin belongs to, when the card sits on a board with one.
    let project_id = store::document::card_project_tx(&mut *tx, ctx.tenant, card.card.id)
        .await
        .map_err(|error| store_error(error, action))?;
    let document_id = match input.kind {
        MediaGenerateKind::Image => {
            if input.text.is_some() {
                return Err(invalid(
                    "text",
                    "not_allowed_for_kind",
                    "a still takes a prompt, not text",
                ));
            }
            let prompt = require_prompt(input.prompt.as_deref())?;
            let params: ImageParams = parse_params(input.params, "image")?;
            let generated = super::providers::generate_image(
                &mut *tx,
                &ctx,
                "studio.media_generate",
                GenerateImageIn {
                    prompt,
                    size: params.size,
                    seed: params.seed,
                    steps: params.steps,
                },
            )
            .await?;
            ledger_generation_tx(
                &mut *tx,
                &ctx,
                "image_gen",
                "image",
                Some(Decimal::ONE),
                generated.duration_ms,
            )
            .await;
            let (width, height) = image_dimensions(generated.image_size);
            let studio = studio_meta(
                "image_gen",
                json!({"width": width, "height": height, "duration_ms": generated.duration_ms}),
            );
            let (created, _version) = create_from_bytes(
                &mut *tx,
                &ctx.call(),
                NewBytesDocument {
                    action,
                    title: IMAGE_TITLE,
                    content_type: generated.content_type,
                    kind: "document",
                    project_id,
                    card_id: None,
                    parent_document_id: None,
                    category: Some(MEDIA_CATEGORY.to_owned()),
                    unit: None,
                    meta: Some(json!({"studio": studio.clone()})),
                },
                generated.bytes,
            )
            .await?;
            let id: Uuid = created.id.parse().map_err(|error| {
                tracing::error!(%error, "studio.media_generate: the stored document id is not a UUID");
                ActionError::internal()
            })?;
            link_into_bin_tx(&mut *tx, &ctx, action, id, card.card.id, &studio).await?;
            id
        }
        MediaGenerateKind::Video => {
            if input.text.is_some() {
                return Err(invalid(
                    "text",
                    "not_allowed_for_kind",
                    "a clip takes a prompt, not text",
                ));
            }
            let prompt = require_prompt(input.prompt.as_deref())?;
            let params: VideoParams = parse_params(input.params, "video")?;
            let started = std::time::Instant::now();
            let generated = generate_video(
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
            ledger_generation_tx(
                &mut *tx,
                &ctx,
                "video_gen",
                "second",
                params.duration_seconds.map(Decimal::from),
                u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
            )
            .await;
            let studio = studio_meta(
                "video_gen",
                json!({
                    "duration_ticks": u64::from(params.duration_seconds.unwrap_or(0))
                        * u64::from(TICKS_PER_SECOND),
                    "provider_job_id": generated.provider_job_id,
                }),
            );
            link_into_bin_tx(
                &mut *tx,
                &ctx,
                action,
                generated.document_id,
                card.card.id,
                &studio,
            )
            .await?;
            generated.document_id
        }
        MediaGenerateKind::Speech => {
            if input.prompt.is_some() {
                return Err(invalid(
                    "prompt",
                    "not_allowed_for_kind",
                    "narration takes text, not a prompt",
                ));
            }
            let text = input.text.as_deref().map(str::trim).unwrap_or_default();
            if text.is_empty() {
                return Err(invalid("text", "required", "narration needs text"));
            }
            if text.chars().count() > MAX_SPEECH_CHARS {
                return Err(invalid(
                    "text",
                    "too_long",
                    format!("narration is capped at {MAX_SPEECH_CHARS} characters"),
                ));
            }
            let params: SpeechParams = parse_params(input.params, "speech")?;
            if let Some(speed) = params.speed
                && !(0.5..=2.0).contains(&speed)
            {
                return Err(invalid(
                    "params.speed",
                    "out_of_range",
                    "must be between 0.5 and 2.0",
                ));
            }
            let characters = Decimal::from(text.chars().count() as u64);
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
            ledger_generation_tx(
                &mut *tx,
                &ctx,
                "tts",
                "character",
                Some(characters),
                generated.duration_ms,
            )
            .await;
            let studio = studio_meta("tts", json!({"duration_ms": generated.duration_ms}));
            let (created, _version) = create_from_bytes(
                &mut *tx,
                &ctx.call(),
                NewBytesDocument {
                    action,
                    title: SPEECH_TITLE,
                    content_type: generated.content_type,
                    kind: "document",
                    project_id,
                    card_id: None,
                    parent_document_id: None,
                    category: Some(MEDIA_CATEGORY.to_owned()),
                    unit: None,
                    meta: Some(json!({"studio": studio.clone()})),
                },
                generated.bytes,
            )
            .await?;
            let id: Uuid = created.id.parse().map_err(|error| {
                tracing::error!(%error, "studio.media_generate: the stored document id is not a UUID");
                ActionError::internal()
            })?;
            link_into_bin_tx(&mut *tx, &ctx, action, id, card.card.id, &studio).await?;
            id
        }
    };
    Ok(HandlerOutput::created(MediaGenerateOut {
        document_id: document_id.to_string(),
        job_id: None,
    }))
}

/// Write the generation's `inference_call` row (RQ-08).
///
/// The engine captures a row only for the external calls it makes itself; this handler calls the
/// model host through [`super::providers`], so it writes the same row the engine would. Like the
/// engine's capture it never fails a call that already succeeded.
async fn ledger_generation_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    surface: &str,
    unit: &str,
    units: Option<Decimal>,
    latency_ms: u64,
) {
    let Some(usage) = ctx.usage.as_ref() else {
        return;
    };
    let call = store::inference::NewInferenceCall {
        action_invocation_id: None,
        trace_id: None,
        correlation_id: usage.correlation_id.as_deref(),
        caller_kind: usage.caller_kind.as_str(),
        run_id: usage.run_id,
        run_step_id: usage.run_step_id,
        conversation_turn_id: usage.conversation_turn_id,
        eval_run_id: usage.eval_run_id,
        prompt_ref: usage.prompt_ref.as_deref(),
        prompt_version: usage.prompt_version.as_deref(),
        prompt_sha256: usage.prompt_sha256.as_deref(),
        call_role: usage.call_role.as_deref(),
        model: surface,
        served_model: None,
        usage: None,
        cache_status: "unknown",
        usage_unit: Some(unit),
        usage_units: units,
        latency_ms: i32::try_from(latency_ms).unwrap_or(i32::MAX),
        outcome: "ok",
    };
    let captured = store::inference::capture_and_maybe_audit_tx(&mut *tx, ctx.tenant, &call).await;
    if !captured.recorded {
        tracing::warn!(error = ?captured.error, surface, "studio.media_generate: ledger capture failed");
    }
}

/// The largest title the bin stores.
const MAX_TITLE_CHARS: usize = 500;
/// The narration route's own cap (`produce.speech`).
const MAX_SPEECH_CHARS: usize = 10_000;
/// The stored titles a generated asset gets.
const IMAGE_TITLE: &str = "Generated image";
const SPEECH_TITLE: &str = "Narration";
/// The executor kinds §6.3 names; W6 implements them, the ledger records them here.
const PROXY_KIND: &str = "media.proxy";
const WAVEFORM_KIND: &str = "media.waveform";
/// The proxy's 540p default (§7.6) and the encoder defaults §6.3's closed params name.
const PROXY_HEIGHT: u32 = 540;
const PROXY_BITRATE: u64 = 2_000_000;
const PROXY_GOP_TICKS: u64 = TICKS_PER_SECOND as u64;
/// The waveform's peak resolution and channel count.
const WAVEFORM_SAMPLES_PER_SECOND: u32 = 100;
const WAVEFORM_CHANNELS: u32 = 1;

/// What an imported media asset's content type lets the executor derive from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MediaGroup {
    Video,
    Audio,
    Image,
}

/// The group a stored media type belongs to, or `None` when it is not a media type.
fn media_group(content_type: &str) -> Option<MediaGroup> {
    match content_type {
        "video/mp4" => Some(MediaGroup::Video),
        "audio/wav" | "audio/mpeg" => Some(MediaGroup::Audio),
        "image/png" | "image/jpeg" => Some(MediaGroup::Image),
        _ => None,
    }
}

/// The work-directory name the executor reads: an extension the ffmpeg family understands.
fn input_name(group: MediaGroup, content_type: &str) -> String {
    let extension = match content_type {
        "audio/wav" => "wav",
        "audio/mpeg" => "mp3",
        "image/png" => "png",
        "image/jpeg" => "jpg",
        _ => match group {
            MediaGroup::Video => "mp4",
            MediaGroup::Audio => "wav",
            MediaGroup::Image => "png",
        },
    };
    format!("media.{extension}")
}

/// The image size's pixel dimensions; the host's default is 512×512.
fn image_dimensions(size: Option<ImageSize>) -> (u32, u32) {
    match size {
        Some(ImageSize::S768) => (768, 768),
        Some(ImageSize::S1024) => (1024, 1024),
        Some(ImageSize::S512) | None => (512, 512),
    }
}

/// `meta.studio` for a bin document: its role and provenance, plus the facts the producer knew.
fn studio_meta(source: &str, extras: Value) -> Value {
    let mut studio = json!({"role": MediaBinRole::Media.as_str(), "source": source});
    if let (Some(object), Some(extras)) = (studio.as_object_mut(), extras.as_object()) {
        for (key, value) in extras {
            object.insert(key.clone(), value.clone());
        }
    }
    studio
}

/// Link a freshly stored byte document into the project's bin: its card, its category and its
/// `meta.studio`. The row was created in this transaction and never existed outside it, so the
/// link is one version bump and no second revision.
async fn link_into_bin_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &str,
    document_id: Uuid,
    card_id: Uuid,
    studio: &Value,
) -> Result<DocumentRecord, ActionError> {
    let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
        .await
        .map_err(|error| crate::documents::document_error(error, action))?
        .ok_or_else(ActionError::internal)?;
    let mut meta = record.meta.clone();
    if !meta.is_object() {
        meta = json!({});
    }
    if let Value::Object(map) = &mut meta {
        map.insert("studio".to_owned(), studio.clone());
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
            card_id: Some(card_id),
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

/// Shape one stored row as the bin reads it.
fn media_document_out(record: DocumentRecord) -> MediaDocumentOut {
    let studio = record.meta.get("studio").cloned().unwrap_or(Value::Null);
    let text = |pointer: &str| {
        studio
            .pointer(pointer)
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    let number = |pointer: &str| studio.pointer(pointer).and_then(Value::as_u64);
    MediaDocumentOut {
        document_id: record.id.to_string(),
        title: record.title,
        role: text("/role").unwrap_or_else(|| MediaBinRole::Media.as_str().to_owned()),
        source: text("/source"),
        content_type: record
            .meta
            .get("content_type")
            .and_then(Value::as_str)
            .map(str::to_owned),
        size_bytes: record.meta.get("size_bytes").and_then(Value::as_i64),
        content_hash: record.content_hash,
        width: number("/width").and_then(|value| u32::try_from(value).ok()),
        height: number("/height").and_then(|value| u32::try_from(value).ok()),
        duration_ticks: number("/duration_ticks"),
        sample_rate: number("/sample_rate").and_then(|value| u32::try_from(value).ok()),
        channels: number("/channels").and_then(|value| u32::try_from(value).ok()),
        version: record.version.get(),
        updated_at: record.updated_at.to_rfc3339(),
    }
}

/// The prompt a still or a clip requires.
fn require_prompt(prompt: Option<&str>) -> Result<String, ActionError> {
    let prompt = prompt.map(str::trim).unwrap_or_default();
    if prompt.is_empty() {
        return Err(invalid("prompt", "required", "a generation needs a prompt"));
    }
    Ok(prompt.to_owned())
}

/// Parse the kind's closed params object; an unknown member is the caller's 422.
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

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![crate::spec::FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}
