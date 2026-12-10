#![forbid(unsafe_code)]
//! `media.generate_video` — the generic v1 video-provider transport (S10, #1725).
//!
//! **A transport, not a declared external action.** `HandlerRef::External` performs exactly one
//! request whose answer the engine stores as an artefact. A video provider accepts a job, answers
//! an id, and produces the bytes only after a poll — two legs whose loop no passthrough can
//! express. This file is therefore a transport exactly like `produce/compose.rs`: it resolves the
//! destination and the credential itself, owns its timeout and error mapping, and stores the bytes
//! through [`crate::documents::actions::create_from_bytes`] in the caller's transaction.
//! `crates/api/tests/externals_declared.rs` must name this file for the same reason it names
//! `compose.rs`; that allowlist is the parent unit's mirror, not this file's.
//!
//! **The destination** resolves **tenant row → `CONVEYOR_EXTERNAL_VIDEO_GEN_URL` → unconfigured**.
//! `video_gen` is a vocabulary key with no platform host (no local video service exists), so the
//! tenant registers its own provider. The bearer is the tenant's sealed [`TOKEN_SECRET`],
//! **optional**: a provider that gates nothing is called anonymously rather than refused, and a
//! sealed token is sent on both legs.
//!
//! **The wire contract is the generic v1, never a provider dialect**: submit
//! `POST {base}/v1/videos` with `{prompt, duration_seconds?, aspect_ratio?, model?,
//! source_document_id?}`, poll `GET {base}/v1/videos/{id}` for `{id, status, result_base64?,
//! result_url?}`, and treat `succeeded`, `failed` and `cancelled` as terminal. The bytes come from
//! `result_base64`, or from `result_url` only when that URL shares the provider base's origin — a
//! cross-origin URL is refused rather than fetched, so a provider cannot aim the cluster at an
//! arbitrary host. A declared content type that is not `video/mp4` is a 502, as is every poll or
//! result failure; only the submit leg reports the provider's own status.
//!
//! **The poll is bounded strictly inside the action's 1,200 s budget.** The default total poll
//! budget is 1,080 s at a 2 s interval, both overridable for tests through
//! [`POLL_BUDGET_ENV`] and [`POLL_INTERVAL_ENV`]. Exhaustion is the typed 504 timeout refusal,
//! never a request that outlives the invocation.

use std::time::{Duration, Instant};

use base64::Engine as _;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_store as store;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::invoke::{bearer_from_secret, service_url};
use crate::{ActionError, FieldError, HandlerCtx};

/// The action's own name, for the timeout refusal.
const ACTION: &str = "media.generate_video";

/// The service key: `CONVEYOR_EXTERNAL_VIDEO_GEN_URL`.
pub const SERVICE: &str = "video_gen";

/// The tenant's optional bearer for the provider; sealed per tenant, never logged.
pub const TOKEN_SECRET: &str = "video_gen.token";

/// The generic v1 path the provider serves; the job id is appended with path-segment escaping.
const VIDEOS_PATH: &str = "/v1/videos";

/// The action's declared budget (ms): the poll budget sits strictly inside it.
const TIMEOUT_MS: u32 = 1_200_000;

/// The default total poll budget (18 min), strictly inside [`TIMEOUT_MS`].
const DEFAULT_POLL_BUDGET_MS: u64 = 1_080_000;

/// The default interval between polls.
const DEFAULT_POLL_INTERVAL_MS: u64 = 2_000;

/// The total poll budget override (tests use a millisecond budget).
const POLL_BUDGET_ENV: &str = "CONVEYOR_VIDEO_POLL_BUDGET_MS";

/// The poll-interval override (tests use a millisecond cadence).
const POLL_INTERVAL_ENV: &str = "CONVEYOR_VIDEO_POLL_INTERVAL_MS";

/// What the caller asks for.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GenerateVideoIn {
    /// What the video shows. The provider caps it; an empty prompt is refused here.
    pub prompt: String,
    /// An existing document to condition the generation on (image- or video-to-video), by id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_document: Option<Uuid>,
    /// Clip length in seconds; absent means the provider's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_seconds: Option<u32>,
    /// Frame aspect, e.g. `16:9`; absent means the provider's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<String>,
    /// The provider's model id; absent means the provider's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// What the caller receives: the stored document and the job that produced it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct GenerateVideoOut {
    /// The stored `video/mp4` document.
    pub document_id: Uuid,
    /// The stored content type (`video/mp4`).
    pub content_type: String,
    /// The decoded byte length.
    pub size_bytes: i64,
    /// The provider's own job id.
    pub provider_job_id: String,
    /// How many polls it took (0 when the submit answer already carried the result).
    pub polls: u32,
    /// The terminal status (`succeeded`).
    pub status: String,
}

/// The generic v1 job document: the submit answer is `{id, status}`; a poll adds the result
/// members. Unknown members are tolerated (a provider may add its own), but the three the
/// transport reads have fixed meanings.
#[derive(Debug, Deserialize)]
struct JobView {
    id: String,
    status: String,
    #[serde(default)]
    result_base64: Option<String>,
    #[serde(default)]
    result_url: Option<String>,
    /// An optional provider declaration; when present it must be `video/mp4`.
    #[serde(default)]
    content_type: Option<String>,
}

/// `media.generate_video`.
///
/// The handler is also the studio's video leg: `studio.media_generate` calls this function
/// directly (M5V W3), so the submit → poll → result contract and the stored clip exist once.
#[crate::action(
    name = "media.generate_video",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 1_200_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
pub(crate) async fn generate_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GenerateVideoIn,
) -> Result<GenerateVideoOut, ActionError> {
    let prompt = input.prompt.trim();
    if prompt.is_empty() {
        return Err(invalid(
            "prompt",
            "required",
            "a video needs a prompt; an empty one would spend a job on nothing",
        ));
    }

    // The destination: the tenant's registered provider, then the process environment, then the
    // typed refusal. `video_gen` has no platform host, so there is no third fallback.
    let registered = store::tenant_service_endpoint::destination(&mut *tx, ctx.tenant, SERVICE)
        .await
        .map_err(|error| {
            tracing::error!(%error, "media.generate_video: read the tenant video_gen destination");
            ActionError::internal()
        })?;
    let base = registered
        .or_else(|| service_url(SERVICE))
        .ok_or_else(|| ActionError::unconfigured(SERVICE))?;

    // The bearer is optional: a provider that gates nothing is called anonymously. A store read
    // failure is logged and treated as absent, exactly as `produce/compose.rs` treats the
    // inference credential it shares with the router.
    let bearer = match store::secret::open_named_tx(&mut *tx, ctx.tenant, TOKEN_SECRET).await {
        Ok(bytes) => bearer_from_secret(bytes),
        Err(store::secret::SecretError::NotFound) => None,
        Err(error) => {
            tracing::warn!(%error, "media.generate_video: open the video_gen credential");
            None
        }
    };

    // The poll budget is capped strictly inside the action's own budget, whatever the override
    // says: the timeout refusal below must be the thing that fires, never the transport's caller.
    let budget_ms = env_millis(POLL_BUDGET_ENV, DEFAULT_POLL_BUDGET_MS)
        .min(u64::from(TIMEOUT_MS).saturating_sub(1));
    let interval_ms = env_millis(POLL_INTERVAL_ENV, DEFAULT_POLL_INTERVAL_MS);
    let deadline = Instant::now() + Duration::from_millis(budget_ms);
    let client = reqwest::Client::new();

    let mut job = submit(&client, &base, bearer.as_deref(), prompt, &input, deadline).await?;
    let provider_job_id = job.id.clone();
    let mut polls = 0u32;
    loop {
        match job.status.as_str() {
            "succeeded" => break,
            "failed" | "cancelled" => {
                // The provider's status text is not echoed to the caller (it is untrusted text
                // rendered by clients); operators get it in the log.
                tracing::warn!(
                    job = %job.id,
                    status = %job.status,
                    "media.generate_video: the job ended without a result"
                );
                return Err(ActionError::new(
                    502,
                    "action-upstream-failed",
                    "video_gen ended the job without a result",
                ));
            }
            _ => {}
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ActionError::timeout(ACTION, TIMEOUT_MS));
        }
        tokio::time::sleep(Duration::from_millis(interval_ms).min(left)).await;
        if Instant::now() >= deadline {
            return Err(ActionError::timeout(ACTION, TIMEOUT_MS));
        }
        polls += 1;
        job = poll(
            &client,
            &base,
            bearer.as_deref(),
            &provider_job_id,
            deadline,
        )
        .await?;
    }

    if let Some(declared) = non_empty(job.content_type.as_deref())
        && !declared_is_mp4(declared)
    {
        return Err(content_type_refused());
    }

    let bytes = result_bytes(&client, &base, &job, deadline).await?;
    let size_bytes = bytes.len() as i64;

    let call = ctx.call();
    let (document, _version) = create_from_bytes(
        &mut *tx,
        &call,
        NewBytesDocument {
            action: ACTION,
            title: "Generated video",
            content_type: "video/mp4",
            kind: "document",
            project_id: None,
            parent_document_id: input.source_document,
            category: Some("generated-video".to_owned()),
            unit: None,
            meta: Some(serde_json::json!({"provider_job_id": provider_job_id})),
        },
        bytes,
    )
    .await?;

    Ok(GenerateVideoOut {
        document_id: Uuid::parse_str(&document.id).map_err(|error| {
            tracing::error!(%error, "media.generate_video: the stored document id is not a UUID");
            ActionError::internal()
        })?,
        content_type: "video/mp4".to_owned(),
        size_bytes,
        provider_job_id,
        polls,
        status: job.status,
    })
}

/// Submit one job and return the provider's `{id, status}` answer.
async fn submit(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    prompt: &str,
    input: &GenerateVideoIn,
    deadline: Instant,
) -> Result<JobView, ActionError> {
    let mut body = serde_json::Map::new();
    body.insert("prompt".to_owned(), serde_json::json!(prompt));
    if let Some(seconds) = input.duration_seconds {
        body.insert("duration_seconds".to_owned(), serde_json::json!(seconds));
    }
    if let Some(ratio) = non_empty(input.aspect_ratio.as_deref()) {
        body.insert("aspect_ratio".to_owned(), serde_json::json!(ratio));
    }
    if let Some(model) = non_empty(input.model.as_deref()) {
        body.insert("model".to_owned(), serde_json::json!(model));
    }
    if let Some(document) = input.source_document {
        body.insert("source_document_id".to_owned(), serde_json::json!(document));
    }

    let mut request = client
        .post(videos_url(base)?)
        .json(&serde_json::Value::Object(body));
    if let Some(token) = bearer {
        request = request.bearer_auth(token);
    }
    let response = send(request, deadline).await?;
    // The submit leg reports the provider's own status: a 4xx there is the provider refusing THIS
    // request, and the caller needs to see which status it answered.
    if !response.status().is_success() {
        return Err(ActionError::upstream_failed(
            SERVICE,
            response.status().as_u16(),
        ));
    }
    response.json::<JobView>().await.map_err(|error| {
        tracing::warn!(%error, "media.generate_video: the submit answer is not a job document");
        ActionError::upstream_failed(SERVICE, 502)
    })
}

/// Poll the job once and return the provider's current view of it.
async fn poll(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    job_id: &str,
    deadline: Instant,
) -> Result<JobView, ActionError> {
    let mut request = client.get(job_url(base, job_id)?);
    if let Some(token) = bearer {
        request = request.bearer_auth(token);
    }
    let response = send(request, deadline).await?;
    // A polling failure says nothing about THIS request — the job is the provider's to finish —
    // so every poll answer collapses to the generic 502, unlike the submit leg.
    if !response.status().is_success() {
        return Err(ActionError::upstream_failed(SERVICE, 502));
    }
    response.json::<JobView>().await.map_err(|error| {
        tracing::warn!(%error, "media.generate_video: a poll answer is not a job document");
        ActionError::upstream_failed(SERVICE, 502)
    })
}

/// The succeeded job's bytes: `result_base64`, or a same-origin `result_url` fetch.
async fn result_bytes(
    client: &reqwest::Client,
    base: &str,
    job: &JobView,
    deadline: Instant,
) -> Result<Vec<u8>, ActionError> {
    if let Some(encoded) = non_empty(job.result_base64.as_deref()) {
        return base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|error| {
                tracing::warn!(%error, "media.generate_video: result_base64 is not base64");
                ActionError::upstream_failed(SERVICE, 502)
            });
    }
    let Some(result_url) = non_empty(job.result_url.as_deref()) else {
        return Err(ActionError::upstream_failed(SERVICE, 502));
    };
    let url = reqwest::Url::parse(result_url).map_err(|error| {
        tracing::warn!(%error, "media.generate_video: result_url is not a URL");
        ActionError::upstream_failed(SERVICE, 502)
    })?;
    let origin = reqwest::Url::parse(base.trim()).map_err(|error| {
        tracing::warn!(%error, "media.generate_video: the base URL is not a URL");
        ActionError::upstream_failed(SERVICE, 502)
    })?;
    if !same_origin(&url, &origin) {
        // The provider could otherwise aim the cluster at an arbitrary host. The URL itself is
        // not logged: it may carry a credential in its query.
        tracing::warn!("media.generate_video: result_url is cross-origin; refusing to fetch it");
        return Err(ActionError::upstream_failed(SERVICE, 502));
    }
    let response = send(client.get(url), deadline).await?;
    if !response.status().is_success() {
        return Err(ActionError::upstream_failed(SERVICE, 502));
    }
    if let Some(declared) = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        && !declared_is_mp4(&declared)
    {
        return Err(content_type_refused());
    }
    response
        .bytes()
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| {
            tracing::warn!(%error, "media.generate_video: reading the result bytes failed");
            ActionError::upstream_failed(SERVICE, 502)
        })
}

/// Send one request under the poll deadline: a request that outlives the budget is the action's
/// typed timeout, and every other transport failure is a 502.
async fn send(
    request: reqwest::RequestBuilder,
    deadline: Instant,
) -> Result<reqwest::Response, ActionError> {
    let timeout = deadline
        .saturating_duration_since(Instant::now())
        .max(Duration::from_millis(1));
    request.timeout(timeout).send().await.map_err(|error| {
        if error.is_timeout() {
            ActionError::timeout(ACTION, TIMEOUT_MS)
        } else {
            tracing::warn!(%error, "media.generate_video: the video_gen transport failed");
            ActionError::upstream_failed(SERVICE, 502)
        }
    })
}

/// `{base}/v1/videos`.
fn videos_url(base: &str) -> Result<reqwest::Url, ActionError> {
    let joined = format!("{}{VIDEOS_PATH}", base.trim().trim_end_matches('/'));
    reqwest::Url::parse(&joined).map_err(|error| {
        tracing::error!(%error, service = SERVICE, "media.generate_video: parse the base URL");
        ActionError::unconfigured(SERVICE)
    })
}

/// `{base}/v1/videos/{id}`, with the id escaped as one path segment.
fn job_url(base: &str, job_id: &str) -> Result<reqwest::Url, ActionError> {
    let mut url = videos_url(base)?;
    {
        let mut segments = url.path_segments_mut().map_err(|()| {
            tracing::error!(
                service = SERVICE,
                "media.generate_video: the base URL cannot carry a path"
            );
            ActionError::unconfigured(SERVICE)
        })?;
        segments.push(job_id);
    }
    Ok(url)
}

/// Scheme, host and effective port — the origin in the sense that matters for the SSRF check.
fn same_origin(left: &reqwest::Url, right: &reqwest::Url) -> bool {
    left.scheme() == right.scheme()
        && left.host_str() == right.host_str()
        && left.port_or_known_default() == right.port_or_known_default()
}

/// A declared content type is acceptable only when it is `video/mp4` (parameters aside).
fn declared_is_mp4(declared: &str) -> bool {
    declared
        .split(';')
        .next()
        .is_some_and(|mime| mime.trim().eq_ignore_ascii_case("video/mp4"))
}

/// A declared type the transport will not store.
fn content_type_refused() -> ActionError {
    ActionError::new(
        502,
        "action-upstream-failed",
        "video_gen declared a content type other than video/mp4",
    )
}

/// A millisecond override; a missing, unparseable or zero value means the default.
fn env_millis(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

/// An optional text knob: absent and blank are the same thing.
fn non_empty(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// A 422 with one field error, matching the family's other surfaces.
fn invalid(field: &str, code: &str, detail: &str) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.to_owned(),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{ActionKind, Effect, HandlerRef};

    fn spec() -> crate::ActionSpec {
        crate::registry::registry()
            .get("media.generate_video")
            .unwrap_or_else(|| panic!("media.generate_video is not registered"))
            .clone()
    }

    #[test]
    fn the_spec_is_an_internal_bounded_spend() {
        let spec = spec();
        assert_eq!(spec.kind, ActionKind::Internal);
        assert_eq!(spec.effect, Effect::Spend);
        assert_eq!(spec.scope_names(), vec!["capabilities:write"]);
        assert!(spec.idempotent, "a replay returns the first job's document");
        assert!(
            !spec.captures_usage,
            "an internal transport makes no engine-owned external call, so no inference_call \
             row is written; the spend is declared by the effect"
        );
        assert!(matches!(spec.handler, HandlerRef::Internal(_)));
        assert_eq!(
            spec.timeout_ms, TIMEOUT_MS,
            "the declared budget and the constant the timeout refusal names must agree"
        );
        assert!(
            DEFAULT_POLL_BUDGET_MS < u64::from(TIMEOUT_MS),
            "the poll budget must sit strictly inside the action's budget"
        );
    }

    #[test]
    fn an_unknown_field_is_refused_by_the_schema() {
        let refused = crate::spec::validate_input(
            &spec().input_schema(),
            &serde_json::json!({"prompt": "a wave", "cfg_scale": 3.0}),
        );
        assert!(!refused.is_empty(), "an unknown field must be refused");
    }

    #[test]
    fn only_video_mp4_is_an_acceptable_declared_type() {
        assert!(declared_is_mp4("video/mp4"));
        assert!(declared_is_mp4(" Video/MP4 ; codecs=avc1"));
        assert!(!declared_is_mp4("video/webm"));
        assert!(!declared_is_mp4("application/octet-stream"));
    }

    #[test]
    fn the_result_url_must_share_the_provider_origin() {
        let base =
            reqwest::Url::parse("https://video.example.test:8443/v1/videos").expect("base URL");
        let same =
            reqwest::Url::parse("https://video.example.test:8443/results/1.mp4").expect("same");
        let other_port =
            reqwest::Url::parse("https://video.example.test:9443/results/1.mp4").expect("port");
        let other_host =
            reqwest::Url::parse("https://evil.example.test/results/1.mp4").expect("host");
        assert!(same_origin(&same, &base));
        assert!(!same_origin(&other_port, &base));
        assert!(!same_origin(&other_host, &base));
    }
}
