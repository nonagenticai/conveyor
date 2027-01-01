#![forbid(unsafe_code)]
//! M5V — the tenant-service transports behind `studio.media_generate`, URL ingest and
//! `studio.caption_transcribe`.
//!
//! **Why these are transports and not `HandlerRef::External` actions.** The studio picks one of
//! three existing capabilities (`media.generate_image`, `media.generate_video`, `produce.speech`)
//! from a `kind`, then has to link the stored document into the project's media bin (its
//! `card_id`, role and provenance). The selector and the bin link are local, transactional legs
//! beside the remote one, which no passthrough action can express — the same shape as
//! `captions.rs` and `integrations/video.rs`. The video leg **is** that transport:
//! [`crate::integrations::video::generate_studio_video`] is called directly, so the submit → poll →
//! result contract exists exactly once.
//!
//! **Destination resolution** is the canonical v2 registry row alone (`conveyor#3209`): the
//! tenant's `tenant_service_endpoint` row supplies the destination, top-level model and closed
//! settings; there is no deployment environment fallback. The store never invents a host.
//!
//! **Credential order** is the engine's, minus the run's `credential_alias` (which only the
//! broker can set, and only for a declared external action): the tenant's sealed canonical
//! `<service>.token` (`tts.token`, `asr.token`, `image_gen.token`), then — where the service
//! gates nothing — no bearer at all. The legacy shared `licence.token` is not a fallback. No
//! credential is ever formatted into a response, an event or a log; a provider's error body is
//! redacted of the bearer before it is logged.
//!
//! **The caption transcription leg** drives the tenant's ASR destination's async job surface
//! (`POST /v1/jobs`, kind `transcription`), polling inside the 600 s action budget and reading
//! the stored `/api/transcribe` `TranscriptionResponse`'s word-timed segments. A destination
//! with no job surface (a BYO vendor, or a host answering `503 jobs_not_configured`) falls back
//! to the word-timing sync route `POST {base}/api/transcribe` with `word_timestamps`. The estate
//! host's OpenAI-compatible `/v1/audio/transcriptions` deliberately carries no word timings
//! (`asr_backend`'s `models.rs`: "Word timings are the w2v contract (`/api/transcribe`), not
//! this one"), so §5.2 row 16's `word_timing` input would be a silent no-op on that route. The
//! service key (`asr`), the destination order and the credential order are the same ones
//! `media.transcribe` declares.
//!
//! **Every leg is metered.** A [`Meter`] is opened once the destination and the credential are
//! resolved and closed on the outcome, so whichever action composes a leg, its purchase is
//! ledgered. Such an action declares `captures_usage`: the run budget then gates it, and counts
//! the ledger row instead of the tool's own cost.
//!
//! **URL ingest** fetches one caller-supplied URL for `studio.media_import`. It is a bounded GET
//! (20 s, the document upload cap) that never follows a redirect and refuses the addresses an
//! outbound fetch has no business reaching: loopback (unless a test/local build opens the hatch),
//! link-local/metadata, multicast, broadcast and the unspecified address. Private targets stay
//! allowed — the product's own media lives there — exactly as the webhook transport's policy
//! states. The request goes through the shared destination-guarded, address-pinned client
//! (`service_endpoint::probe::guarded_client`), so the resolved addresses are checked and pinned
//! to the dial (the request URL itself may carry a signed query string).

use std::net::IpAddr;
use std::time::Duration;

use base64::Engine as _;
use rust_decimal::Decimal;
use serde::Deserialize;
use sqlx::PgConnection;

use conveyor_store as store;

use crate::documents::MAX_UPLOAD_BYTES;
use crate::integrations::audio::{
    SPEECH_SERVICE, SPEECH_TOKEN_SECRET, SpeechIn, TRANSCRIBE_SERVICE, TRANSCRIBE_TOKEN_SECRET,
};
use crate::integrations::imagegen::{
    GenerateImageIn, SERVICE as IMAGE_SERVICE, TOKEN_SECRET as IMAGE_TOKEN_SECRET,
};
use crate::integrations::jobs::{self, JobAttempt, JobCall};
use crate::invoke::{ActionError, HandlerCtx, licence_refusal_marker, registration_settings};
use crate::service_endpoint::gateway::join_endpoint;
use crate::service_endpoint::probe::{ClientError, guarded_client};
use crate::service_endpoint::registry;
use crate::service_endpoint::service::normalise;

use super::metering::{Meter, Purchase};

/// The generation legs run inside the 1,500 s studio action budget; the image host's worst case
/// is 120 s GPU lock wait + 300 s idle-park wake + 900 s engine = 1320 s, so this client waits
/// 1380 s (1320 + 60 s margin) and the action keeps 120 s above it.
pub(crate) const TIMEOUT_MS: u32 = 1_380_000;

/// The image host's OpenAI-compatible route (see `integrations/imagegen.rs`).
const IMAGES_PATH: &str = "/v1/images/generations";

/// The narration route the speech host mounts (see `integrations/audio.rs`).
const SPEECH_PATH: &str = "/api/tts/synthesize";

/// The word-timing transcription route the ASR host mounts (see `integrations/audio.rs`; its
/// OpenAI shape, `/v1/audio/transcriptions`, never carries word timings on this host).
const TRANSCRIBE_PATH: &str = "/api/transcribe";

/// The caption transcription leg's budget: the same 600 s `media.transcribe` declares, and the
/// overall deadline for polling the host's async transcription job (its own ceiling is 480 s).
pub(crate) const TRANSCRIBE_TIMEOUT_MS: u32 = 600_000;

/// URL ingest is a bounded fetch, not a media job; the document upload cap is its ceiling.
const URL_TIMEOUT_MS: u32 = 20_000;

/// The service key URL ingest reports an upstream failure under; there is no registered service
/// (the caller supplied the URL), so the name says exactly that.
const URL_INGEST: &str = "url_ingest";

/// The image host's response: only the artefact member this transport reads.
#[derive(Debug, Deserialize)]
struct ImageAnswer {
    #[serde(default)]
    data: Vec<ImageDatum>,
}

/// One entry of the image answer.
#[derive(Debug, Deserialize)]
struct ImageDatum {
    #[serde(default)]
    b64_json: Option<String>,
}

/// The narration host's JSON envelope.
#[derive(Debug, Deserialize)]
struct SpeechAnswer {
    #[serde(default)]
    audio_base64: Option<String>,
}

/// The ASR host's `/api/transcribe` answer, read only for its timestamped segments.
#[derive(Debug, Deserialize)]
struct TranscriptAnswer {
    /// Absent in a body that carries no transcript at all; read as "no speech".
    #[serde(default)]
    segments: Vec<TranscriptSegmentAnswer>,
}

/// One segment of the ASR answer. The envelope carries more members (`backend`, `model`,
/// `duration`, `srt`, `usage`, per-word `probability`, …); they are deliberately not modelled,
/// so they can never leak into the action's output.
#[derive(Debug, Deserialize)]
struct TranscriptSegmentAnswer {
    /// Seconds from the start of the audio.
    #[serde(default)]
    start: f64,
    /// Seconds from the start of the audio.
    #[serde(default)]
    end: f64,
    /// What was said.
    #[serde(default)]
    text: String,
    /// Word timings, present when the caller asked for them.
    #[serde(default)]
    words: Vec<TranscriptWordAnswer>,
}

/// One word's timing in the ASR answer. The host names the text `word`; OpenAI's verbose_json
/// uses the same member, so a BYO host shaped either way is read.
#[derive(Debug, Deserialize)]
struct TranscriptWordAnswer {
    /// The word as the model tokenised it (often with a leading space).
    #[serde(alias = "text")]
    word: String,
    /// Seconds from the start of the audio.
    #[serde(default)]
    start: f64,
    /// Seconds from the start of the audio.
    #[serde(default)]
    end: f64,
}

/// One word of the transcription, as the caption handler times it.
pub(crate) struct TranscribedWord {
    /// The word's text, untrimmed (the host may carry a leading space).
    pub text: String,
    /// Seconds from the start of the audio.
    pub start: f64,
    /// Seconds from the start of the audio.
    pub end: f64,
}

/// One timestamped segment of the transcription.
pub(crate) struct TranscribedSegment {
    /// Seconds from the start of the audio.
    pub start: f64,
    /// Seconds from the start of the audio.
    pub end: f64,
    /// The segment's text.
    pub text: String,
    /// Word timings, empty when the caller did not ask for them.
    pub words: Vec<TranscribedWord>,
}

/// What one generation leg produced: the bytes and the facts the media document records.
pub(crate) struct GeneratedBytes {
    /// The decoded artefact.
    pub bytes: Vec<u8>,
    /// The stored MIME type (`image/png`, `audio/wav`).
    pub content_type: &'static str,
    /// Milliseconds the provider call took, for the media document's provenance.
    pub duration_ms: u64,
    /// The effective image canvas (caller size or registered default), for image provenance.
    pub image_size: Option<crate::integrations::imagegen::ImageSize>,
}

/// Read the tenant's canonical v2 registration row for `service`; a missing row is the typed
/// `unconfigured` refusal.
async fn endpoint_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    service: &str,
) -> Result<registry::EndpointRecord, ActionError> {
    let service = normalise(service);
    registry::read_row(&mut *tx, ctx.tenant, service)
        .await
        .map_err(|error| {
            tracing::error!(%error, %service, "studio.media_generate: read the tenant registration");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::tenant_service_unconfigured(service))
}

/// The registered destination of a canonical row, or the typed `unconfigured` refusal.
fn destination_of<'a>(
    record: &'a registry::EndpointRecord,
    service: &str,
) -> Result<&'a str, ActionError> {
    let service = normalise(service);
    record
        .destination_url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .ok_or_else(|| ActionError::tenant_service_unconfigured(service))
}

/// Build the guarded, redirect-disabled, address-pinned client for a catalogued service
/// destination, mapping a policy refusal to the contract's `destination_not_allowed` refusal.
async fn guarded(
    base: &str,
    timeout_ms: u32,
    service: &str,
    action: &'static str,
) -> Result<reqwest::Client, ActionError> {
    match guarded_client(base, Some(Duration::from_millis(u64::from(timeout_ms)))).await {
        Ok(client) => Ok(client),
        Err(ClientError::Refused(refusal)) => {
            tracing::warn!(
                service,
                %action,
                reason = refusal.reason_code,
                "the service destination was refused by policy"
            );
            Err(crate::service_endpoint::probe::refusal_action_error(
                &refusal,
            ))
        }
        Err(ClientError::Unreachable(detail)) => {
            tracing::warn!(service, %action, %detail, "the service destination is unreachable");
            Err(ActionError::upstream_unreachable(service))
        }
    }
}

/// The bearer the engine would send for `service`, by the same order it uses.
///
/// The tenant's sealed `<service>.token` wins; then the action's declared secret, when it names
/// one. A required credential that no leg supplies is the typed refusal — `licence_unconfigured`
/// for the speech host (its gate rejects an anonymous call), the generic `unconfigured`
/// otherwise. An optional credential that no leg supplies is simply no bearer.
pub(crate) async fn bearer_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    service: &str,
    destination: &str,
    declared: Option<&'static str>,
) -> Result<Option<String>, ActionError> {
    let service = normalise(service);
    let tenant_secret = format!("{service}.token");
    let mut candidates: Vec<&str> = vec![&tenant_secret];
    if let Some(name) = declared
        && name != tenant_secret.as_str()
    {
        candidates.push(name);
    }
    for name in candidates {
        match store::secret::open_named_tx(&mut *tx, ctx.tenant, name).await {
            Ok(bytes) => {
                if let Some(token) = crate::service_endpoint::service::bearer_for_destination(
                    service,
                    destination,
                    bytes,
                )
                .map_err(|detail| ActionError::new(422, "token_required", detail))?
                {
                    return Ok(Some(token));
                }
            }
            Err(store::secret::SecretError::NotFound) => {}
            Err(error) => {
                // A read failure is logged and treated as absent, exactly as `invoke_external`
                // treats it; the refusal below is what the caller acts on.
                tracing::warn!(%error, %name, "studio.media_generate: open the service credential");
            }
        }
    }
    match declared {
        Some(name)
            if name == SPEECH_TOKEN_SECRET
                || name == TRANSCRIBE_TOKEN_SECRET
                || name == IMAGE_TOKEN_SECRET =>
        {
            Err(ActionError::licence_unconfigured_for(service, ctx.tenant))
        }
        Some(_) => Err(ActionError::tenant_credential_unconfigured(service)),
        None => Ok(None),
    }
}

/// The licence gate's two header pairs, for the async job legs (submit, poll, cancel).
fn licence_header_pairs(token: &str) -> Vec<(String, String)> {
    let bearer = format!("Bearer {token}");
    vec![
        (
            reqwest::header::AUTHORIZATION.as_str().to_owned(),
            bearer.clone(),
        ),
        ("X-Tenant-Id".to_owned(), bearer),
    ]
}

/// Both headers the licence gates read: `X-Tenant-Id: Bearer <token>` first, then
/// `Authorization` (measured #410, 2026-11-19). The bare tenant id is not a token.
fn licence_headers(builder: reqwest::RequestBuilder, token: &str) -> reqwest::RequestBuilder {
    let bearer = format!("Bearer {token}");
    builder
        .header(reqwest::header::AUTHORIZATION, bearer.clone())
        .header("X-Tenant-Id", bearer)
}

/// `media.generate_image`: `POST {base}/v1/images/generations`, JSON answer with `data[].b64_json`.
///
/// `action` is the composing action's name (`studio.media_generate` or
/// `storyboards.panel_image`): the transport is shared, so the error a caller sees must name
/// the action it actually invoked.
pub(crate) async fn generate_image(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    action: &'static str,
    input: GenerateImageIn,
) -> Result<GeneratedBytes, ActionError> {
    let record = endpoint_tx(&mut *tx, ctx, IMAGE_SERVICE).await?;
    let base = destination_of(&record, IMAGE_SERVICE)?.to_owned();
    let token = bearer_tx(
        &mut *tx,
        ctx,
        IMAGE_SERVICE,
        &base,
        Some(IMAGE_TOKEN_SECRET),
    )
    .await?
    .ok_or_else(|| ActionError::tenant_credential_unconfigured(IMAGE_SERVICE))?;
    // Fold the v2 top-level model into the closed settings object the image request builder
    // reads; the registered size stays the default canvas.
    let settings = registration_settings(Some(&record));
    let body = crate::integrations::imagegen::request_body(&input, settings.as_ref())?;
    let image_size = input.size.or_else(|| {
        settings
            .as_ref()
            .and_then(|value| value.get("size"))
            .and_then(serde_json::Value::as_str)
            .and_then(crate::integrations::imagegen::ImageSize::parse)
    });
    let client = guarded(&base, TIMEOUT_MS, IMAGE_SERVICE, action).await?;
    let meter = Meter::open(&mut *tx, ctx, Purchase::image()).await?;
    let outcome: Result<GeneratedBytes, ActionError> = async {
    let started = std::time::Instant::now();
    let headers = licence_header_pairs(&token);
    let (status, body) = match jobs::run_metered(JobCall {
        client: &client,
        base: &base,
        headers: &headers,
        kind: "image",
        input: &body,
        timeout_ms: TIMEOUT_MS,
        poll_interval: None,
        service: IMAGE_SERVICE,
        action,
    }, Some(&meter))
    .await
    {
        JobAttempt::Answer { status, body, .. } => (status, bytes::Bytes::from(body)),
        // A destination with no /v1/jobs surface (BYO vendor): the sync route.
        JobAttempt::Unsupported => {
            let response = licence_headers(
                client
                    .post(join_endpoint(&base, IMAGES_PATH))
                    // A declared artefact is carried in the JSON answer; ask for it explicitly.
                    .header(reqwest::header::ACCEPT, "application/json")
                    .json(&body),
                &token,
            )
            .send()
            .await
            .map_err(|error| {
                meter.interrupted(!error.is_connect());
                if error.is_timeout() {
                    ActionError::timeout(action, TIMEOUT_MS)
                } else {
                    tracing::warn!(%error, service = IMAGE_SERVICE, %action, "the image transport failed");
                    ActionError::upstream_unreachable(IMAGE_SERVICE)
                }
            })?;
            let status = response.status();
            if status.is_redirection() {
                return Err(crate::service_endpoint::probe::redirect_action_error());
            }
            if status.is_success() {
                meter.delivered();
            }
            let body = response
                .bytes()
                .await
                .map_err(|_| ActionError::upstream_failed(IMAGE_SERVICE, status.as_u16()))?;
            (status, body)
        }
        JobAttempt::Timeout => return Err(ActionError::timeout(action, TIMEOUT_MS)),
        JobAttempt::Unreachable => return Err(ActionError::upstream_unreachable(IMAGE_SERVICE)),
    };
    if status.is_redirection() {
        return Err(crate::service_endpoint::probe::redirect_action_error());
    }
    if !status.is_success() {
        meter.refused(status.as_u16());
        let upstream = redact(&String::from_utf8_lossy(&body), Some(&token));
        if let Some(marker) =
            licence_refusal_marker(Some(IMAGE_TOKEN_SECRET), status.as_u16(), &body)
        {
            tracing::warn!(
                service = IMAGE_SERVICE,
                status = status.as_u16(),
                marker,
                upstream,
                "studio.media_generate: the image licence gate did not admit the tenant's credential"
            );
            return Err(ActionError::licence_refused(
                IMAGE_SERVICE,
                ctx.tenant,
                marker,
            ));
        }
        tracing::warn!(
            service = IMAGE_SERVICE,
            status = status.as_u16(),
            upstream,
            %action,
            "the image host refused the call"
        );
        return Err(ActionError::upstream_failed(IMAGE_SERVICE, status.as_u16()));
    }
    meter.delivered();
    let answer: ImageAnswer = serde_json::from_slice(&body).map_err(|error| {
        tracing::warn!(%error, service = IMAGE_SERVICE, %action, "the image answer is not a document");
        ActionError::upstream_failed(IMAGE_SERVICE, 502)
    })?;
    let encoded = answer
        .data
        .into_iter()
        .find_map(|datum| datum.b64_json)
        .ok_or_else(|| {
            tracing::warn!(
                service = IMAGE_SERVICE,
                %action,
                "the image answer carries no data.0.b64_json"
            );
            ActionError::upstream_failed(IMAGE_SERVICE, 502)
        })?;
    let bytes = decode(&encoded, IMAGE_SERVICE)?;
    Ok(GeneratedBytes {
        bytes,
        content_type: "image/png",
        duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        image_size,
    })
    }
    .await;
    meter.close(&mut *tx, outcome.as_ref().err()).await;
    outcome
}

/// `produce.speech`: `POST {base}/api/tts/synthesize`, JSON envelope with `audio_base64`.
pub(crate) async fn generate_speech(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: SpeechIn,
) -> Result<GeneratedBytes, ActionError> {
    let record = endpoint_tx(&mut *tx, ctx, SPEECH_SERVICE).await?;
    let base = destination_of(&record, SPEECH_SERVICE)?.to_owned();
    let token = bearer_tx(
        &mut *tx,
        ctx,
        SPEECH_SERVICE,
        &base,
        Some(SPEECH_TOKEN_SECRET),
    )
    .await?
    .ok_or_else(|| ActionError::licence_unconfigured_for(SPEECH_SERVICE, ctx.tenant))?;
    let settings = registration_settings(Some(&record));
    let body = crate::integrations::audio::speech_body_from_settings(&input, settings.as_ref())?;
    let client = guarded(&base, TIMEOUT_MS, SPEECH_SERVICE, "studio.media_generate").await?;
    let meter = Meter::open(&mut *tx, ctx, Purchase::speech(&input.text)).await?;
    let outcome: Result<GeneratedBytes, ActionError> = async {
    let started = std::time::Instant::now();
    let headers = licence_header_pairs(&token);
    let (status, body) = match jobs::run_metered(JobCall {
        client: &client,
        base: &base,
        headers: &headers,
        kind: "speech",
        input: &body,
        timeout_ms: TIMEOUT_MS,
        poll_interval: None,
        service: SPEECH_SERVICE,
        action: "studio.media_generate",
    }, Some(&meter))
    .await
    {
        // The host answers the legacy narration body with the JSON envelope carrying
        // `audio_base64` (the same body the sync route returns).
        JobAttempt::Answer { status, body, .. } => (status, bytes::Bytes::from(body)),
        JobAttempt::Unsupported => {
            let response = licence_headers(
                client
                    .post(join_endpoint(&base, SPEECH_PATH))
                    .header(reqwest::header::ACCEPT, "application/json")
                    .json(&body),
                &token,
            )
            .send()
            .await
            .map_err(|error| {
                meter.interrupted(!error.is_connect());
                if error.is_timeout() {
                    ActionError::timeout("studio.media_generate", TIMEOUT_MS)
                } else {
                    tracing::warn!(%error, service = SPEECH_SERVICE, "studio.media_generate: the speech transport failed");
                    ActionError::upstream_unreachable(SPEECH_SERVICE)
                }
            })?;
            let status = response.status();
            if status.is_redirection() {
                return Err(crate::service_endpoint::probe::redirect_action_error());
            }
            if status.is_success() {
                meter.delivered();
            }
            let body = response
                .bytes()
                .await
                .map_err(|_| ActionError::upstream_failed(SPEECH_SERVICE, status.as_u16()))?;
            (status, body)
        }
        JobAttempt::Timeout => {
            return Err(ActionError::timeout("studio.media_generate", TIMEOUT_MS));
        }
        JobAttempt::Unreachable => {
            return Err(ActionError::upstream_unreachable(SPEECH_SERVICE));
        }
    };
    if status.is_redirection() {
        return Err(crate::service_endpoint::probe::redirect_action_error());
    }
    if !status.is_success() {
        meter.refused(status.as_u16());
        let upstream = redact(&String::from_utf8_lossy(&body), Some(&token));
        if let Some(marker) =
            licence_refusal_marker(Some(SPEECH_TOKEN_SECRET), status.as_u16(), &body)
        {
            tracing::warn!(
                service = SPEECH_SERVICE,
                status = status.as_u16(),
                marker,
                upstream,
                "studio.media_generate: the licence gate did not admit the tenant's credential"
            );
            return Err(ActionError::licence_refused(
                SPEECH_SERVICE,
                ctx.tenant,
                marker,
            ));
        }
        tracing::warn!(
            service = SPEECH_SERVICE,
            status = status.as_u16(),
            upstream,
            "studio.media_generate: the narration host refused the call"
        );
        return Err(ActionError::upstream_failed(
            SPEECH_SERVICE,
            status.as_u16(),
        ));
    }
    meter.delivered();
    let answer: SpeechAnswer = serde_json::from_slice(&body).map_err(|error| {
        tracing::warn!(%error, service = SPEECH_SERVICE, "studio.media_generate: the speech answer is not a document");
        ActionError::upstream_failed(SPEECH_SERVICE, 502)
    })?;
    let encoded = answer.audio_base64.ok_or_else(|| {
        tracing::warn!(
            service = SPEECH_SERVICE,
            "studio.media_generate: the speech answer carries no audio_base64"
        );
        ActionError::upstream_failed(SPEECH_SERVICE, 502)
    })?;
    let bytes = decode(&encoded, SPEECH_SERVICE)?;
    Ok(GeneratedBytes {
        bytes,
        content_type: "audio/wav",
        duration_ms: u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX),
        image_size: None,
    })
    }
    .await;
    meter.close(&mut *tx, outcome.as_ref().err()).await;
    outcome
}

/// `studio.caption_transcribe`: upload one media document to the tenant's ASR destination and
/// read back its timestamped segments.
///
/// The destination and the credential are resolved by [`endpoint_tx`] and [`bearer_tx`] — the
/// same BYO order `studio.media_generate` uses, under the same `asr` service key
/// `media.transcribe` declares; there is no second resolution path. The leg runs as an async
/// `transcription` job ([`jobs::run`]) whose stored rich `TranscriptionResponse` is read for its
/// word-timed segments; a destination with no job surface falls back to the sync word-timing
/// route ([`TRANSCRIBE_PATH`]) with `word_timestamps`. `seconds` is the media's length, which is
/// what the host charges for.
pub(crate) async fn transcribe(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    bytes: Vec<u8>,
    content_type: &str,
    language: &str,
    word_timing: bool,
    seconds: Option<Decimal>,
) -> Result<Vec<TranscribedSegment>, ActionError> {
    let record = endpoint_tx(&mut *tx, ctx, TRANSCRIBE_SERVICE).await?;
    let base = destination_of(&record, TRANSCRIBE_SERVICE)?.to_owned();
    let model = record
        .model
        .as_deref()
        .map(str::trim)
        .filter(|model| !model.is_empty())
        .map(str::to_owned);
    let token = bearer_tx(
        &mut *tx,
        ctx,
        TRANSCRIBE_SERVICE,
        &base,
        Some(TRANSCRIBE_TOKEN_SECRET),
    )
    .await?
    .ok_or_else(|| ActionError::licence_unconfigured_for(TRANSCRIBE_SERVICE, ctx.tenant))?;
    let headers = licence_header_pairs(&token);
    let job_input = serde_json::json!({
        "audio_base64": jobs::encode_base64(&bytes),
        "filename": jobs::upload_filename(content_type),
        "language": language,
        "word_timestamps": word_timing,
        "return_srt": false,
    });
    let client = guarded(
        &base,
        TRANSCRIBE_TIMEOUT_MS,
        TRANSCRIBE_SERVICE,
        "studio.caption_transcribe",
    )
    .await?;
    let meter = Meter::open(&mut *tx, ctx, Purchase::transcription(seconds)).await?;
    let outcome: Result<Vec<TranscribedSegment>, ActionError> = async {
    let (status, body) = match jobs::run_metered(JobCall {
        client: &client,
        base: &base,
        headers: &headers,
        kind: "transcription",
        input: &job_input,
        timeout_ms: TRANSCRIBE_TIMEOUT_MS,
        poll_interval: None,
        service: TRANSCRIBE_SERVICE,
        action: "studio.caption_transcribe",
    }, Some(&meter))
    .await
    {
        // The ASR job stores the TranscriptionResponse JSON: `segments[].{start,end,text,words}`
        // is the same shape this transport reads from `/api/transcribe`.
        JobAttempt::Answer { status, body, .. } => (status, bytes::Bytes::from(body)),
        JobAttempt::Unsupported => {
            let part = reqwest::multipart::Part::bytes(bytes)
                .file_name("upload")
                .mime_str(content_type)
                .map_err(|_| ActionError::internal())?;
            let mut form = reqwest::multipart::Form::new()
                .part("file", part)
                .text("language", language.to_owned())
                .text(
                    "word_timestamps",
                    if word_timing { "true" } else { "false" },
                );
            if let Some(model) = model {
                form = form.text("model", model);
            }
            let response = licence_headers(
                client
                    .post(join_endpoint(&base, TRANSCRIBE_PATH))
                    .header(reqwest::header::ACCEPT, "application/json")
                    .multipart(form),
                &token,
            )
            .send()
            .await
            .map_err(|error| {
                meter.interrupted(!error.is_connect());
                if error.is_timeout() {
                    ActionError::timeout("studio.caption_transcribe", TRANSCRIBE_TIMEOUT_MS)
                } else {
                    tracing::warn!(%error, service = TRANSCRIBE_SERVICE, "studio.caption_transcribe: the ASR transport failed");
                    ActionError::upstream_unreachable(TRANSCRIBE_SERVICE)
                }
            })?;
            let status = response.status();
            if status.is_redirection() {
                return Err(crate::service_endpoint::probe::redirect_action_error());
            }
            if status.is_success() {
                meter.delivered();
            }
            let body = response
                .bytes()
                .await
                .map_err(|_| ActionError::upstream_failed(TRANSCRIBE_SERVICE, status.as_u16()))?;
            (status, body)
        }
        JobAttempt::Timeout => {
            return Err(ActionError::timeout(
                "studio.caption_transcribe",
                TRANSCRIBE_TIMEOUT_MS,
            ));
        }
        JobAttempt::Unreachable => {
            return Err(ActionError::upstream_unreachable(TRANSCRIBE_SERVICE));
        }
    };
    if status.is_redirection() {
        return Err(crate::service_endpoint::probe::redirect_action_error());
    }
    if !status.is_success() {
        meter.refused(status.as_u16());
        let upstream = redact(&String::from_utf8_lossy(&body), Some(&token));
        if let Some(marker) =
            licence_refusal_marker(Some(TRANSCRIBE_TOKEN_SECRET), status.as_u16(), &body)
        {
            tracing::warn!(
                service = TRANSCRIBE_SERVICE,
                status = status.as_u16(),
                marker,
                upstream,
                "studio.caption_transcribe: the licence gate did not admit the tenant's credential"
            );
            return Err(ActionError::licence_refused(
                TRANSCRIBE_SERVICE,
                ctx.tenant,
                marker,
            ));
        }
        tracing::warn!(
            service = TRANSCRIBE_SERVICE,
            status = status.as_u16(),
            upstream,
            "studio.caption_transcribe: the ASR host refused the call"
        );
        return Err(ActionError::upstream_failed(
            TRANSCRIBE_SERVICE,
            status.as_u16(),
        ));
    }
    meter.delivered();
    let answer: TranscriptAnswer = serde_json::from_slice(&body).map_err(|error| {
        tracing::warn!(%error, service = TRANSCRIBE_SERVICE, "studio.caption_transcribe: the ASR answer is not a transcript");
        ActionError::upstream_failed(TRANSCRIBE_SERVICE, 502)
    })?;
    Ok(answer
        .segments
        .into_iter()
        .map(|segment| TranscribedSegment {
            start: segment.start,
            end: segment.end,
            text: segment.text,
            words: segment
                .words
                .into_iter()
                .map(|word| TranscribedWord {
                    text: word.word,
                    start: word.start,
                    end: word.end,
                })
                .collect(),
        })
        .collect())
    }
    .await;
    meter.close(&mut *tx, outcome.as_ref().err()).await;
    outcome
}

/// Fetch one caller-supplied URL for the media bin: bounded, no redirects, address-checked, and
/// capped at the document upload ceiling.
pub(crate) async fn fetch_url(url: &str) -> Result<(Vec<u8>, String), ActionError> {
    let parsed = reqwest::Url::parse(url.trim())
        .map_err(|_| invalid_url("the source must be an absolute http or https URL"))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(invalid_url(
            "the source must be an absolute http or https URL",
        ));
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| invalid_url("the source URL has no host"))?;
    if let Some(reason) = forbidden_host(host) {
        return Err(invalid_url(&format!(
            "the source URL targets {reason}, which an outbound media fetch must not reach"
        )));
    }
    let port = parsed.port_or_known_default().unwrap_or(0);
    // Resolve once and refuse every forbidden answer before the request is sent. The literal
    // host above covers IP literals; this covers a name that resolves where a fetch must not go.
    let resolved = tokio::net::lookup_host((host, port)).await.map_err(|_| {
        // The URL itself is never logged: a signed source URL carries its credential in
        // the query, and a reqwest error would echo it.
        tracing::warn!("studio.media_import: the source URL does not resolve");
        ActionError::upstream_unreachable(URL_INGEST)
    })?;
    let addresses: Vec<_> = resolved.collect();
    if addresses.is_empty() {
        return Err(ActionError::upstream_unreachable(URL_INGEST));
    }
    for address in &addresses {
        if let Some(reason) = address_refusal(address.ip()) {
            return Err(invalid_url(&format!(
                "the source URL resolves to {reason}, which an outbound media fetch must not reach"
            )));
        }
    }

    // Guard and pin the origin through the shared destination client; the request itself keeps
    // the full caller URL (including any signed query string). A redirect is never followed.
    let mut origin = parsed.clone();
    origin.set_path("/");
    origin.set_query(None);
    origin.set_fragment(None);
    let client = match guarded_client(
        origin.as_str(),
        Some(Duration::from_millis(u64::from(URL_TIMEOUT_MS))),
    )
    .await
    {
        Ok(client) => client,
        Err(ClientError::Refused(refusal)) => {
            return Err(invalid_url(&format!(
                "the source URL is refused by the destination policy: {}: {}",
                refusal.reason_code, refusal.detail
            )));
        }
        Err(ClientError::Unreachable(_)) => {
            tracing::warn!("studio.media_import: the source URL could not be resolved");
            return Err(ActionError::upstream_unreachable(URL_INGEST));
        }
    };
    let response = client.get(parsed).send().await.map_err(|error| {
        if error.is_timeout() {
            ActionError::timeout("studio.media_import", URL_TIMEOUT_MS)
        } else {
            // Never the error text: it would echo the signed URL's query.
            tracing::warn!("studio.media_import: the source URL fetch failed");
            ActionError::upstream_unreachable(URL_INGEST)
        }
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(ActionError::upstream_failed(URL_INGEST, status.as_u16()));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_UPLOAD_BYTES as u64)
    {
        return Err(too_large());
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(|value| {
            value
                .split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase()
        })
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            invalid_url(
                "the source URL answered without a content type; the media type cannot be verified",
            )
        })?;

    let mut bytes = Vec::new();
    let mut response = response;
    while let Some(chunk) = response.chunk().await.map_err(|_| {
        tracing::warn!("studio.media_import: reading the source URL failed");
        ActionError::upstream_unreachable(URL_INGEST)
    })? {
        if bytes.len() + chunk.len() > MAX_UPLOAD_BYTES {
            return Err(too_large());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok((bytes, content_type))
}

/// The source is the caller's input, so a refusal is a 422 naming the field.
fn invalid_url(detail: &str) -> ActionError {
    ActionError::invalid_input(vec![crate::spec::FieldError {
        field: "source.url".to_owned(),
        code: "invalid_value".to_owned(),
        detail: detail.to_owned(),
    }])
}

/// The fetch answered more than one document may hold.
fn too_large() -> ActionError {
    ActionError::new(
        413,
        "payload_too_large",
        format!("the source document exceeds the {MAX_UPLOAD_BYTES}-byte upload cap"),
    )
}

/// A base64 artefact this transport could not decode is the provider's fault, not the caller's.
fn decode(encoded: &str, service: &str) -> Result<Vec<u8>, ActionError> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|error| {
            tracing::warn!(%error, %service, "studio.media_generate: an artefact is not base64");
            ActionError::upstream_failed(service, 502)
        })
}

/// Replace every occurrence of a credential with a marker before untrusted text is logged.
pub(crate) fn redact(text: &str, secret: Option<&str>) -> String {
    let text: String = text.chars().take(512).collect();
    match secret.map(str::trim).filter(|secret| !secret.is_empty()) {
        Some(secret) => text.replace(secret, "[redacted]"),
        None => text,
    }
}

/// The test-only loopback opening, shared with the service destination guard and compiled only
/// into test/local (debug) builds: a release binary cannot open it from the environment.
fn loopback_allowed() -> bool {
    crate::service_endpoint::destination::loopback_hatch_enabled()
}

/// A literal host an outbound media fetch must not reach, with the reason named for the refusal.
fn forbidden_host(host: &str) -> Option<&'static str> {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    if host == "localhost" || host.ends_with(".localhost") {
        return (!loopback_allowed()).then_some("localhost");
    }
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    match bare.parse::<IpAddr>() {
        Ok(address) => address_refusal(address),
        // A name: the resolution check below is the answer.
        Err(_) => None,
    }
}

/// The addresses an outbound media fetch must not reach. Private targets stay allowed: the
/// product's own media lives on private hosts, exactly as the webhook policy states.
fn address_refusal(address: IpAddr) -> Option<&'static str> {
    let address = match address {
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => IpAddr::V4(v4),
            None => IpAddr::V6(v6),
        },
        other => other,
    };
    match address {
        IpAddr::V4(v4) => {
            if v4.is_loopback() {
                (!loopback_allowed()).then_some("loopback")
            } else if v4.is_link_local() {
                Some("link-local (metadata)")
            } else if v4.is_unspecified() {
                Some("unspecified")
            } else if v4.is_multicast() {
                Some("multicast")
            } else if v4.is_broadcast() {
                Some("broadcast")
            } else {
                None
            }
        }
        IpAddr::V6(v6) => {
            if v6.is_loopback() {
                (!loopback_allowed()).then_some("loopback")
            } else if v6.is_unspecified() {
                Some("unspecified")
            } else if v6.is_multicast() {
                Some("multicast")
            } else if v6.is_unicast_link_local() {
                Some("link-local")
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The in-handler provider clients keep 60 s of margin below the 1,500 s action budgets
    /// (#3563); the caption transcription leg keeps the 600 s `media.transcribe` budget.
    #[test]
    fn the_provider_clients_keep_margin_below_the_action_budgets() {
        assert_eq!(TIMEOUT_MS, 1_380_000);
        assert_eq!(TRANSCRIBE_TIMEOUT_MS, 600_000);
    }

    #[test]
    fn the_forbidden_addresses_are_refused_and_private_targets_stay_allowed() {
        assert_eq!(
            address_refusal("127.0.0.1".parse().expect("v4")),
            Some("loopback")
        );
        assert_eq!(
            address_refusal("169.254.169.254".parse().expect("v4")),
            Some("link-local (metadata)")
        );
        assert_eq!(
            address_refusal("0.0.0.0".parse().expect("v4")),
            Some("unspecified")
        );
        assert_eq!(
            address_refusal("::1".parse().expect("v6")),
            Some("loopback")
        );
        assert_eq!(
            address_refusal("::ffff:127.0.0.1".parse().expect("mapped")),
            Some("loopback")
        );
        // The estate's own media lives on private hosts.
        assert_eq!(address_refusal("10.1.2.3".parse().expect("v4")), None);
        assert_eq!(address_refusal("172.16.5.9".parse().expect("v4")), None);
        assert_eq!(address_refusal("fd00::1".parse().expect("v6")), None);
    }

    #[test]
    fn a_credential_is_redacted_before_it_can_be_logged() {
        let text = "{\"error\":\"bad token sk-live-abc123 for tenant\"}";
        let redacted = redact(text, Some("sk-live-abc123"));
        assert!(!redacted.contains("sk-live-abc123"), "{redacted}");
        assert!(redacted.contains("[redacted]"), "{redacted}");
        assert_eq!(redact(text, None), text, "no secret, no rewrite");
        assert_eq!(redact(text, Some("   ")), text, "blank is absent");
    }

    #[test]
    fn a_url_with_a_non_http_scheme_is_the_callers_error() {
        let refused = invalid_url("x");
        assert_eq!(refused.status, 422);
        assert_eq!(refused.code, "action-invalid-input");
    }

    /// The input schema the studio publishes is closed: an unknown param is refused before a
    /// provider is called.
    #[test]
    fn the_generation_input_schemas_are_closed() {
        let schema = schemars::schema_for!(GenerateImageIn);
        let refused = crate::spec::validate_input(
            &serde_json::to_value(schema).expect("schema"),
            &serde_json::json!({"prompt": "a fox", "cfg_scale": 3.0}),
        );
        assert!(
            !refused.is_empty(),
            "an unknown image param must be refused"
        );
    }
}
