#![forbid(unsafe_code)]
//! `media.mux_video` — the narration mux (#1802 P4).
//!
//! The walkthrough composer records a page, compiles the recording into a stored video, speaks
//! its narration through `produce.speech`, and hands both documents here. This action validates
//! the pair, declares them as the job's `runner/v1` inputs and enqueues exactly one
//! `media.mux_video` job; `apps/media/src/ffmpeg/mux.rs` stream-copies the picture and encodes the
//! narration to AAC, ending the deliverable with `-shortest`.
//!
//! ## Why this is its own file rather than another arm of `media.rs`
//!
//! `media.rs` owns the media group's one-action-per-kind catalogue, and the task that added this
//! kind (#1802) was delivered alongside a second agent editing that file for the authenticated
//! recording. The enqueue shape is deliberately the same as `media.rs`'s private `enqueue_job` —
//! documents resolved to hashed inputs, a closed output set, and a dedupe key over the exact
//! payload the dispatcher will read — because two different payloads for one kind would be the
//! drift `JobEnvelope` exists to prevent. A later cleanup may fold this module into `media.rs`
//! once the concurrent edit has landed; nothing here re-implements the executor.
//!
//! ## The input
//!
//! `{video_document, audio_document?, subtitle_document?, subtitle_language?, output_name?}` —
//! stored, active documents and the one bare file name the executor will write. The documents
//! ride the job's declared `inputs` map under fixed work-directory names; the action's parameters
//! reference them as `inputs/<name>`, never as a path or a URL. `subtitle_language` is only valid
//! with `subtitle_document` and is forwarded to the executor as the soft stream's language tag.

use std::collections::BTreeMap;

use conveyor_domain::runner::{Input, JobEnvelope, Output};
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::invoke::{ActionError, HandlerCtx};
use crate::media::MediaJobOut;
use crate::spec::{FieldError, sha256_hex};

/// The action's name, and the job kind the executor dispatches.
pub const MUX_VIDEO: &str = "media.mux_video";

/// The work-directory name of the video input (the runner downloads it to `inputs/<name>`).
const VIDEO_INPUT: &str = "video.mp4";
/// The work-directory name of the narration input.
const AUDIO_INPUT: &str = "narration.wav";
/// The work-directory name of an SRT subtitle input.
const SUBTITLE_SRT_INPUT: &str = "subtitles.srt";
/// The work-directory name of a WebVTT subtitle input.
const SUBTITLE_VTT_INPUT: &str = "subtitles.vtt";
/// The output name when the caller names none.
const DEFAULT_OUTPUT: &str = "muxed.mp4";

/// One dispatch plus the single infrastructure retry the runner ledger allows (media.rs).
const MAX_ATTEMPTS: i32 = 2;

/// The largest body this kind accepts (media.rs's `MAX_ARTEFACT_BYTES`).
const MAX_ARTEFACT_BYTES: i64 = 256 * 1024 * 1024;

/// `media.mux_video` input.
///
/// At least one of `audio_document` and `subtitle_document` is required. With no
/// `subtitle_document` the job is the original narration mux. With a `subtitle_document` the job
/// adds a soft `mov_text` subtitle stream; when `audio_document` is absent the video's own audio
/// track is kept unchanged (the composer's timeline render already carries the per-chapter
/// narration).
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MuxVideoIn {
    /// The stored `video/mp4` the picture comes from; the job stream-copies it, never re-encodes.
    pub video_document: Uuid,
    /// The stored narration audio the mux encodes as the deliverable's AAC track. When absent the
    /// video's existing audio track is kept and the job only adds a soft subtitle track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio_document: Option<Uuid>,
    /// A stored `application/x-subrip` or `text/vtt` subtitle document to add as a soft
    /// `mov_text` subtitle stream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle_document: Option<Uuid>,
    /// The subtitle stream's language tag (e.g. `nld`, `nl-NL`): non-empty, at most 64 characters,
    /// ASCII alphanumeric plus `-` and `_`. Only valid with `subtitle_document`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle_language: Option<String>,
    /// The output file name; a bare name, at most 128 characters. Defaults to `muxed.mp4`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_name: Option<String>,
    /// The integrated loudness target in LUFS for the narration audio; absent keeps the mux's
    /// historical encode unchanged. When `audio_document` is absent the rendered video's own
    /// (already mastered) track is copied and the target is recorded as the contract it met.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loudness_lufs: Option<f64>,
    /// The true-peak ceiling in dBTP for the narration audio; absent keeps the historical encode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub true_peak_db: Option<f64>,
}

impl MuxVideoIn {
    /// A bare file name: what the executor may place directly in its output directory.
    fn output_name(&self) -> Result<String, ActionError> {
        let name = self.output_name.as_deref().unwrap_or(DEFAULT_OUTPUT);
        if name.is_empty()
            || name.len() > 128
            || name == "."
            || name == ".."
            || !name.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '_' | '.' | '-')
            })
        {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "output_name".to_owned(),
                code: "invalid_value".to_owned(),
                detail: "must match ^[A-Za-z0-9_.-]+$ and be at most 128 characters".to_owned(),
            }]));
        }
        if !conveyor_domain::runner::artefact_name_is_well_formed(name) {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "output_name".to_owned(),
                code: "invalid_value".to_owned(),
                detail: format!(
                    "must match {} (the runner_artefact name format)",
                    conveyor_domain::runner::ARTEFACT_NAME_RULE
                ),
            }]));
        }
        Ok(name.to_owned())
    }
}

/// Check a subtitle language tag: non-empty, at most 64 characters, ASCII alphanumeric plus `-`
/// and `_`.
fn validate_subtitle_language(tag: &str) -> Result<(), ActionError> {
    if tag.is_empty()
        || tag.len() > 64
        || !tag
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
    {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "subtitle_language".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "must be a non-empty ASCII language tag (letters, digits, '-' or '_') of at \
                     most 64 characters"
                .to_owned(),
        }]));
    }
    Ok(())
}

/// Mux a stored video with its narration.
#[crate::action(
    name = "media.mux_video",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn media_mux_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: MuxVideoIn,
) -> Result<MediaJobOut, ActionError> {
    let name = input.output_name()?;
    if input.audio_document.is_none() && input.subtitle_document.is_none() {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "audio_document".to_owned(),
            code: "one_of".to_owned(),
            detail: "pass at least one of audio_document and subtitle_document".to_owned(),
        }]));
    }
    if let Some(tag) = &input.subtitle_language {
        validate_subtitle_language(tag)?;
        if input.subtitle_document.is_none() {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "subtitle_language".to_owned(),
                code: "invalid_value".to_owned(),
                detail: "subtitle_language requires subtitle_document".to_owned(),
            }]));
        }
    }
    if let Some(loudness_lufs) = input.loudness_lufs
        && (!loudness_lufs.is_finite() || !(-70.0..=-5.0).contains(&loudness_lufs))
    {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "loudness_lufs".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "must be a finite loudness target in [-70, -5] LUFS".to_owned(),
        }]));
    }
    if let Some(true_peak_db) = input.true_peak_db
        && (!true_peak_db.is_finite() || !(-9.0..=0.0).contains(&true_peak_db))
    {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "true_peak_db".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "must be a finite true-peak ceiling in [-9, 0] dBTP".to_owned(),
        }]));
    }
    if let (Some(loudness_lufs), Some(true_peak_db)) = (input.loudness_lufs, input.true_peak_db)
        && true_peak_db <= loudness_lufs
    {
        return Err(ActionError::invalid_input(vec![FieldError {
            field: "true_peak_db".to_owned(),
            code: "invalid_value".to_owned(),
            detail: "must be above loudness_lufs".to_owned(),
        }]));
    }
    let mut documents = BTreeMap::new();
    documents.insert(VIDEO_INPUT.to_owned(), input.video_document);
    if let Some(audio_document) = input.audio_document {
        documents.insert(AUDIO_INPUT.to_owned(), audio_document);
    }
    let mut subtitle_input = None;
    if let Some(subtitle_document) = input.subtitle_document {
        let record = store::document::get_document_tx(&mut *tx, ctx.tenant, subtitle_document)
            .await
            .map_err(|error| {
                tracing::error!(%error, %subtitle_document, "media.mux_video: read the subtitle document");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                ActionError::invalid_input(vec![FieldError {
                    field: "subtitle_document".to_owned(),
                    code: "not_found".to_owned(),
                    detail: "names a document this tenant does not have".to_owned(),
                }])
            })?;
        if record.status != "active" || record.object_key.is_none() {
            return Err(ActionError::invalid_input(vec![FieldError {
                field: "subtitle_document".to_owned(),
                code: "not_active".to_owned(),
                detail: "the subtitle document is not active or has no stored bytes".to_owned(),
            }]));
        }
        let content_type = record
            .meta
            .get("content_type")
            .and_then(Value::as_str)
            .unwrap_or("application/octet-stream");
        let input_name = match content_type {
            "application/x-subrip" => SUBTITLE_SRT_INPUT,
            "text/vtt" => SUBTITLE_VTT_INPUT,
            other => {
                return Err(ActionError::invalid_input(vec![FieldError {
                    field: "subtitle_document".to_owned(),
                    code: "invalid_value".to_owned(),
                    detail: format!("must be application/x-subrip or text/vtt, not {other:?}"),
                }]));
            }
        };
        documents.insert(input_name.to_owned(), subtitle_document);
        subtitle_input = Some(input_name);
    }
    enqueue_job(
        tx,
        &ctx,
        &name,
        documents,
        input.audio_document.is_some(),
        subtitle_input,
        input.subtitle_language.as_deref(),
        input.loudness_lufs,
        input.true_peak_db,
    )
    .await
}

/// Enqueue one `media.mux_video` job and return its id, or the live job this call joined.
///
/// The dedupe key is the SHA-256 of the exact payload the dispatcher will read, so two identical
/// calls made while the first is live coalesce and two calls differing in one parameter do not.
#[allow(clippy::too_many_arguments)]
async fn enqueue_job(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    output_name: &str,
    documents: BTreeMap<String, Uuid>,
    with_audio: bool,
    subtitle_input: Option<&str>,
    subtitle_language: Option<&str>,
    loudness_lufs: Option<f64>,
    true_peak_db: Option<f64>,
) -> Result<MediaJobOut, ActionError> {
    let inputs = declared_inputs(tx, ctx, documents).await?;
    let mut params = json!({
        // The executor resolves these inside its work directory; the runner downloads the
        // declared documents to `inputs/<name>` before dispatch.
        "video_url": format!("inputs/{VIDEO_INPUT}"),
        "name": output_name,
    });
    if with_audio {
        params["audio_url"] = json!(format!("inputs/{AUDIO_INPUT}"));
    }
    if let Some(subtitle_input) = subtitle_input {
        params["subtitle_url"] = json!(format!("inputs/{subtitle_input}"));
        if let Some(language) = subtitle_language {
            params["subtitle_language"] = json!(language);
        }
    }
    if let Some(loudness_lufs) = loudness_lufs {
        params["loudness_lufs"] = json!(loudness_lufs);
    }
    if let Some(true_peak_db) = true_peak_db {
        params["true_peak_db"] = json!(true_peak_db);
    }
    let outputs = vec![Output {
        name: output_name.to_owned(),
        content_type: "video/mp4".to_owned(),
        max_bytes: MAX_ARTEFACT_BYTES,
    }];
    let payload = serde_json::to_value(JobEnvelope {
        params: Some(params),
        inputs,
        outputs,
        limits: None,
        correlation_id: None,
    })
    .map_err(|error| {
        tracing::error!(%error, "media.mux_video: the job payload does not serialise");
        ActionError::internal()
    })?;
    let encoded = serde_json::to_vec(&payload).map_err(|error| {
        tracing::error!(%error, "media.mux_video: the job payload does not serialise");
        ActionError::internal()
    })?;
    let dedupe = sha256_hex(&encoded);
    let enqueued = store::jobs::enqueue_tx(
        &mut *tx,
        ctx.tenant,
        MUX_VIDEO,
        &dedupe,
        payload,
        None,
        MAX_ATTEMPTS,
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "media.mux_video: enqueue");
        ActionError::internal()
    })?;
    let job_id = match enqueued {
        Some(job_id) => job_id,
        // A live job already holds this key; the store's partial unique index is what makes this
        // a read rather than a race.
        None => store::jobs::by_dedupe(&mut *tx, ctx.tenant, MUX_VIDEO, &dedupe)
            .await
            .map_err(|error| {
                tracing::error!(%error, "media.mux_video: read the live job");
                ActionError::internal()
            })?
            .into_iter()
            .next()
            .map(|job| job.id)
            .ok_or_else(ActionError::internal)?,
    };
    Ok(MediaJobOut {
        job_id,
        kind: MUX_VIDEO.to_owned(),
    })
}

/// Resolve the caller's documents into `runner/v1` inputs.
///
/// A document must be `active` and carry bytes — the same conditions `media.rs` enforces — so a
/// job never starts only to fail its first download. The hash is the document's own, so the
/// executor can refuse a download that does not match before it renders anything.
async fn declared_inputs(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    documents: BTreeMap<String, Uuid>,
) -> Result<Vec<Input>, ActionError> {
    let mut inputs = Vec::with_capacity(documents.len());
    for (name, document_id) in documents {
        let record = store::document::get_document_tx(&mut *tx, ctx.tenant, document_id)
            .await
            .map_err(|error| {
                tracing::error!(%error, %document_id, "media.mux_video: read the input document");
                ActionError::internal()
            })?
            .ok_or_else(|| {
                ActionError::invalid_input(vec![FieldError {
                    field: "documents".to_owned(),
                    code: "invalid_value".to_owned(),
                    detail: "names a document this tenant does not have".to_owned(),
                }])
            })?;
        let (hash, content_type) = match (record.status.as_str(), record.object_key.as_deref()) {
            ("active", Some(_)) => (
                record
                    .content_hash
                    .clone()
                    .ok_or_else(ActionError::internal)?,
                record
                    .meta
                    .get("content_type")
                    .and_then(Value::as_str)
                    .unwrap_or("application/octet-stream")
                    .to_owned(),
            ),
            _ => {
                return Err(ActionError::invalid_input(vec![FieldError {
                    field: "documents".to_owned(),
                    code: "invalid_value".to_owned(),
                    detail: "names a document that is not active or has no stored bytes".to_owned(),
                }]));
            }
        };
        let bytes = record
            .meta
            .get("size_bytes")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        inputs.push(Input {
            name,
            document_id,
            sha256: hash,
            content_type,
            bytes,
        });
    }
    Ok(inputs)
}
