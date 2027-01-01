#![forbid(unsafe_code)]
//! `media.generate_video` — the video-provider transport (S10, #1725) with the registered
//! provider dialects (#2110).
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
//! **The destination is the tenant's canonical v2 registration, and nothing else.** The row
//! (`tenant_service_endpoint` service `video_gen`) supplies `destination_url`, `provider`,
//! `api_format`, `model` and the write-only credential sealed under [`TOKEN_SECRET`]. There is no
//! deployment environment fallback and no platform host: a missing row or destination is the
//! typed `unconfigured(video_gen)` refusal. The bearer is required: a tenant without a sealed
//! `video_gen.token` is refused before any request, and the sealed token is sent on the submit,
//! poll and result legs.
//!
//! **The dialect is the registration's, not the caller's.** The row's top-level `provider`
//! selects the wire (conveyor#2106, conveyor#3209). An absent provider (a legacy generic row) or
//! `provider: "generic"` selects the generic v1 wire: submit `POST {base}/v1/videos` with
//! `{prompt, duration_seconds?, aspect_ratio?, model?, source_document_id?}`, poll
//! `GET {base}/v1/videos/{id}` for `{id, status, result_base64?, result_url?}`, and treat
//! `succeeded`, `failed` and `cancelled` as terminal. One of the five contract dialects — `kling`,
//! `runway`, `veo`, `sora` or `seedance` — selects that provider's submit shape and status route
//! from [`conveyor_analysis::providers`]: the same submit → poll → result transport, with the
//! request and answer mappings as data, and the row's top-level `model` as the model. A dialect
//! the transport does not know is a 422 naming `provider` before any request is sent. The two
//! callers this transport cannot honour for a dialect — `aspect_ratio` and `source_document` — are
//! refused by name rather than silently dropped, because the captured provider submissions carry
//! neither (the source's fixed defaults apply).
//!
//! **The bytes are verified, never trusted by declaration alone.** A `result_base64` or a fetched
//! `result_url` is stored only when the ISO-BMFF signature (`ftyp` at bytes 4..8) is present and
//! the declared content type, when one is present, is `video/mp4`. A `result_url` is fetched only
//! when it shares the provider base's origin — a cross-origin URL is a typed upstream failure, so
//! a provider cannot aim the cluster at an arbitrary host. Every poll or result failure is a 502;
//! only the submit leg reports the provider's own status.
//!
//! **The poll is bounded strictly inside the action's 1,200 s budget.** The default total poll
//! budget is 1,080 s at a 2 s interval, both overridable for tests through [`POLL_BUDGET_ENV`] and
//! [`POLL_INTERVAL_ENV`]. Exhaustion is the typed 504 timeout refusal, never a request that
//! outlives the invocation.

use std::time::{Duration, Instant};

use base64::Engine as _;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_analysis::providers::{
    self, IdempotencyKey, Provider, ProviderState, ProviderStatus, Submission,
};
use conveyor_store as store;

use crate::documents::actions::{NewBytesDocument, create_from_bytes};
use crate::service_endpoint::gateway::join_endpoint;
use crate::service_endpoint::probe::{ClientError, guarded_client};
use crate::studio::metering::{Meter, Purchase};
use crate::{ActionError, FieldError, HandlerCtx};

/// The action's own name, for the timeout refusal.
const ACTION: &str = "media.generate_video";

/// The canonical service key and row key: `video_gen`.
pub const SERVICE: &str = "video_gen";

/// The canonical api format of `video_gen`; the only format the catalogue permits.
const API_FORMAT: &str = "/v1/videos";

/// Resolve the `media.generate_video` destination from the tenant's registered row destination:
/// there is no deployment environment fallback, and a missing destination is the typed
/// `unconfigured(video_gen)` refusal.
pub fn resolve_destination(registered: Option<String>) -> Result<String, ActionError> {
    registered
        .map(|url| url.trim().to_owned())
        .filter(|url| !url.is_empty())
        .ok_or_else(|| ActionError::tenant_service_unconfigured(SERVICE))
}

/// The tenant's required bearer for the provider; sealed per tenant, never logged.
pub const TOKEN_SECRET: &str = "video_gen.token";

/// The generic v1 dialect: an absent provider (a legacy generic row), and the one name a
/// registration may spell out to select it explicitly.
const GENERIC: &str = "generic";

/// The closed dialect set the transport serves, in refusal text order.
const DIALECTS: [&str; 5] = ["kling", "runway", "veo", "sora", "seedance"];

/// The generic v1 path the provider serves; the job id is appended with path-segment escaping.
const VIDEOS_PATH: &str = "/v1/videos";

/// The action's declared budget (ms): the poll budget sits strictly inside it.
const TIMEOUT_MS: u32 = 1_500_000;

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

/// The dialect the registration selected. `Generic` is the v1 wire contract; `Provider` is one
/// of the five mapping-table rows over the same submit/poll/result transport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dialect {
    Generic,
    Provider(Provider),
}

impl Dialect {
    fn label(self) -> &'static str {
        match self {
            Self::Generic => GENERIC,
            Self::Provider(provider) => provider.name(),
        }
    }
}

/// What one invocation will run: the dialect and the model it resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Plan {
    dialect: Dialect,
    model: Option<String>,
}

/// The clip every successful run returns to the storing leg.
struct Clip {
    bytes: Vec<u8>,
    provider_job_id: String,
    polls: u32,
}

/// `media.generate_video`.
///
/// The studio's video leg ([`generate_studio_video`]) runs the same transport (M5V W3), so the
/// submit → poll → result contract and the stored clip exist once.
#[crate::action(
    name = "media.generate_video",
    version = 1,
    kind = "internal",
    scopes = ["capabilities:write"],
    idempotent = true,
    timeout_ms = 1_500_000,
    effect = "spend",
    confirm = "none",
    tenancy = "tenant"
)]
async fn generate_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GenerateVideoIn,
) -> Result<GenerateVideoOut, ActionError> {
    produce_video(tx, ctx, input, false).await
}

/// The studio's video leg: the same transport, with the purchase ledgered. The composing studio
/// action declares `captures_usage`; `media.generate_video` does not, so it stays unmetered.
pub(crate) async fn generate_studio_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GenerateVideoIn,
) -> Result<GenerateVideoOut, ActionError> {
    produce_video(tx, ctx, input, true).await
}

async fn produce_video(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: GenerateVideoIn,
    metered: bool,
) -> Result<GenerateVideoOut, ActionError> {
    let prompt = input.prompt.trim();
    if prompt.is_empty() {
        return Err(invalid(
            "prompt",
            "required",
            "a video needs a prompt; an empty one would spend a job on nothing",
        ));
    }

    // The canonical v2 registration row (`conveyor#3209`): destination, provider, api_format,
    // model and settings all come from the tenant row, never from the deployment environment.
    let record = crate::service_endpoint::registry::read_row(&mut *tx, ctx.tenant, SERVICE)
        .await
        .map_err(|error| {
            tracing::error!(%error, "media.generate_video: read the tenant video_gen registration");
            ActionError::internal()
        })?
        .ok_or_else(|| ActionError::tenant_service_unconfigured(SERVICE))?;
    let base = resolve_destination(record.destination_url.clone())?;
    if let Some(format) = record
        .api_format
        .as_deref()
        .map(str::trim)
        .filter(|format| !format.is_empty())
        && format != API_FORMAT
    {
        return Err(invalid(
            "api_format",
            "invalid_format",
            format!(
                "the video_gen registration names api_format {format:?}; the service format is \
                 {API_FORMAT:?}"
            ),
        ));
    }

    // The dialect and model are the row's top-level fields (conveyor#2106, conveyor#3209).
    // Reading them before the bearer means an unknown dialect is a 422 even when the credential
    // is also missing.
    let plan = plan(record.provider.as_deref(), record.model.as_deref(), &input)?;

    // The bearer is the tenant's sealed `video_gen.token`; the contract makes `token` a required
    // field of the service, so a missing or empty credential is refused before any request.
    let bearer = match store::secret::open_named_tx(&mut *tx, ctx.tenant, TOKEN_SECRET).await {
        Ok(bytes) => {
            crate::service_endpoint::service::bearer_for_destination(SERVICE, &base, bytes)
                .map_err(|detail| invalid("token", "token_required", detail))?
                .ok_or_else(|| {
                    invalid(
                        "token",
                        "token_required",
                        "the sealed video_gen.token credential is empty",
                    )
                })?
        }
        Err(store::secret::SecretError::NotFound) => {
            return Err(ActionError::new(
                503,
                "unconfigured",
                format!("no tenant credential is sealed for service {SERVICE:?}"),
            ));
        }
        Err(error) => {
            tracing::error!(%error, "media.generate_video: open the video_gen credential");
            return Err(ActionError::internal());
        }
    };

    // The poll budget is capped strictly inside the action's own budget, whatever the override
    // says: the timeout refusal below must be the thing that fires, never the transport's caller.
    let budget_ms = env_millis(POLL_BUDGET_ENV, DEFAULT_POLL_BUDGET_MS)
        .min(u64::from(TIMEOUT_MS).saturating_sub(1));
    let interval_ms = env_millis(POLL_INTERVAL_ENV, DEFAULT_POLL_INTERVAL_MS);
    let deadline = Instant::now() + Duration::from_millis(budget_ms);
    let client = match guarded_client(&base, None).await {
        Ok(client) => client,
        Err(ClientError::Refused(refusal)) => {
            tracing::warn!(
                service = SERVICE,
                action = ACTION,
                reason = refusal.reason_code,
                "the video_gen destination was refused by policy"
            );
            return Err(crate::service_endpoint::probe::refusal_action_error(
                &refusal,
            ));
        }
        Err(ClientError::Unreachable(detail)) => {
            tracing::warn!(service = SERVICE, action = ACTION, %detail, "the video_gen destination is unreachable");
            return Err(ActionError::upstream_failed(SERVICE, 502));
        }
    };

    // `plan` admits no dialect without a model; the check stays ahead of the meter, which charges
    // whatever ends after it opens.
    if matches!(plan.dialect, Dialect::Provider(_)) && plan.model.is_none() {
        return Err(ActionError::internal());
    }
    let meter = if metered {
        Some(Meter::open(&mut *tx, &ctx, Purchase::video(input.duration_seconds)).await?)
    } else {
        None
    };
    let clip = match plan.dialect {
        Dialect::Generic => {
            run_generic(
                &client,
                &base,
                Some(bearer.as_str()),
                prompt,
                plan.model.as_deref(),
                &input,
                interval_ms,
                deadline,
                meter.as_ref(),
            )
            .await
        }
        Dialect::Provider(provider) => {
            // The provider's idempotency token covers this invocation: the request id when the
            // caller supplied one (a transport retry reproduces it), else a fresh id. The engine's
            // own idempotency claim has already collapsed a replay of the same key before here.
            let idempotency = ctx
                .request_id
                .as_deref()
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .unwrap_or_else(|| Uuid::now_v7().to_string());
            run_dialect(
                &client,
                &base,
                Some(bearer.as_str()),
                provider,
                plan.model.as_deref().unwrap_or_default(),
                prompt,
                &input,
                &idempotency,
                interval_ms,
                deadline,
                meter.as_ref(),
            )
            .await
        }
    };
    if let Some(meter) = meter {
        meter.close(&mut *tx, clip.as_ref().err()).await;
    }
    let clip = clip?;

    let size_bytes = clip.bytes.len() as i64;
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
            card_id: None,
            parent_document_id: input.source_document,
            category: Some("generated-video".to_owned()),
            unit: None,
            meta: Some(serde_json::json!({
                "provider_job_id": clip.provider_job_id,
                "dialect": plan.dialect.label(),
            })),
        },
        clip.bytes,
    )
    .await?;

    Ok(GenerateVideoOut {
        document_id: Uuid::parse_str(&document.id).map_err(|error| {
            tracing::error!(%error, "media.generate_video: the stored document id is not a UUID");
            ActionError::internal()
        })?,
        content_type: "video/mp4".to_owned(),
        size_bytes,
        provider_job_id: clip.provider_job_id,
        polls: clip.polls,
        status: "succeeded".to_owned(),
    })
}

/// Resolve the registration's dialect and model from the canonical row's top-level fields, and
/// refuse what the selected shape cannot carry before any request is sent.
fn plan(
    provider: Option<&str>,
    registered_model: Option<&str>,
    input: &GenerateVideoIn,
) -> Result<Plan, ActionError> {
    let dialect = resolve_dialect(provider)?;
    let model = input
        .model
        .as_deref()
        .map(str::trim)
        .filter(|model| !model.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            registered_model
                .map(str::trim)
                .filter(|model| !model.is_empty())
                .map(str::to_owned)
        });

    let Dialect::Provider(provider) = dialect else {
        return Ok(Plan { dialect, model });
    };
    if non_empty(input.aspect_ratio.as_deref()).is_some() {
        return Err(invalid(
            "aspect_ratio",
            "unsupported",
            format!(
                "the {provider} dialect's captured submission does not carry an aspect ratio; \
                 omit it or register the generic dialect"
            ),
        ));
    }
    if input.source_document.is_some() {
        return Err(invalid(
            "source_document",
            "unsupported",
            format!(
                "the {provider} dialect's captured submission needs an image URL, and this \
                 transport does not expose one; omit source_document"
            ),
        ));
    }
    let Some(model) = model else {
        return Err(invalid(
            "model",
            "required",
            format!(
                "the {provider} dialect needs a model; the registration names none and the \
                 caller named none"
            ),
        ));
    };
    if !valid_model(&model) {
        return Err(invalid(
            "model",
            "invalid_value",
            "a dialected model is 1–200 characters of letters, digits, '.', '_', ':' or '-'",
        ));
    }
    Ok(Plan {
        dialect,
        model: Some(model),
    })
}

/// The dialect the row's top-level `provider` selected. An absent provider or `generic` is the
/// generic v1 wire; an unknown value is a 422 naming `provider`, before any request.
fn resolve_dialect(provider: Option<&str>) -> Result<Dialect, ActionError> {
    let raw = provider.map(str::trim).filter(|value| !value.is_empty());
    let Some(raw) = raw else {
        return Ok(Dialect::Generic);
    };
    if raw == GENERIC {
        return Ok(Dialect::Generic);
    }
    Provider::from_dialect(raw)
        .map(Dialect::Provider)
        .ok_or_else(|| {
            invalid(
                "provider",
                "unknown_dialect",
                format!(
                    "the video_gen registration names provider {raw:?}; this transport serves \
                     one of [{}]",
                    DIALECTS.join(", ")
                ),
            )
        })
}

/// A model that can be put in a request body or (for Veo) a path segment without escaping out of
/// it.
fn valid_model(model: &str) -> bool {
    !model.is_empty()
        && model.chars().count() <= 200
        && model.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '-' | '.' | '_' | ':')
        })
}

/// The generic v1 run: submit, poll to a terminal status, then read the bytes.
#[allow(clippy::too_many_arguments)]
async fn run_generic(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    prompt: &str,
    model: Option<&str>,
    input: &GenerateVideoIn,
    interval_ms: u64,
    deadline: Instant,
    meter: Option<&Meter>,
) -> Result<Clip, ActionError> {
    let mut job =
        submit_generic(client, base, bearer, prompt, model, input, deadline, meter).await?;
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
                if let Some(meter) = meter {
                    meter.failed(502);
                }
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
        job = poll_generic(client, base, bearer, &provider_job_id, deadline).await?;
    }

    if let Some(declared) = non_empty(job.content_type.as_deref())
        && !declared_is_mp4(declared)
    {
        return Err(content_type_refused());
    }

    let bytes = result_bytes_generic(client, base, bearer, &job, deadline).await?;
    verify_mp4(&bytes)?;
    Ok(Clip {
        bytes,
        provider_job_id,
        polls,
    })
}

/// The dialected run over the same transport: the registration's mapping builds the submit, its
/// status route polls, and its locator is fetched under the same-origin rule.
#[allow(clippy::too_many_arguments)]
async fn run_dialect(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    provider: Provider,
    model: &str,
    prompt: &str,
    input: &GenerateVideoIn,
    idempotency: &str,
    interval_ms: u64,
    deadline: Instant,
    meter: Option<&Meter>,
) -> Result<Clip, ActionError> {
    let provider_job_id = submit_dialect(
        client,
        base,
        bearer,
        provider,
        model,
        prompt,
        input,
        idempotency,
        deadline,
        meter,
    )
    .await?;
    let mut polls = 0u32;
    let status = loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ActionError::timeout(ACTION, TIMEOUT_MS));
        }
        tokio::time::sleep(Duration::from_millis(interval_ms).min(left)).await;
        if Instant::now() >= deadline {
            return Err(ActionError::timeout(ACTION, TIMEOUT_MS));
        }
        polls += 1;
        let status =
            poll_dialect(client, base, bearer, provider, &provider_job_id, deadline).await?;
        match status.state {
            ProviderState::Succeeded => break status,
            ProviderState::Failed => {
                // The provider's error text is untrusted and may echo a credential; operators get
                // it in the log, the caller gets the typed failure only.
                tracing::warn!(
                    provider = %provider,
                    job = %provider_job_id,
                    error = ?status.error,
                    "media.generate_video: the provider ended the job without a result"
                );
                if let Some(meter) = meter {
                    meter.failed(502);
                }
                return Err(ActionError::upstream_failed(SERVICE, 502));
            }
            ProviderState::Pending | ProviderState::Running => {}
        }
    };

    let Some(result_url) = non_empty(status.video_url.as_deref()) else {
        tracing::warn!(
            provider = %provider,
            job = %provider_job_id,
            "media.generate_video: the provider succeeded without a video locator"
        );
        return Err(ActionError::upstream_failed(SERVICE, 502));
    };
    let bytes = fetch_result(client, base, result_url, bearer, deadline).await?;
    verify_mp4(&bytes)?;
    Ok(Clip {
        bytes,
        provider_job_id,
        polls,
    })
}

/// Tell the meter, when there is one, what the provider did with the job.
fn note(meter: Option<&Meter>, refused: Option<u16>) {
    match (meter, refused) {
        (Some(meter), Some(status)) => meter.refused(status),
        (Some(meter), None) => meter.delivered(),
        (None, _) => {}
    }
}

/// Submit one generic v1 job and return the provider's `{id, status}` answer.
#[allow(clippy::too_many_arguments)]
async fn submit_generic(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    prompt: &str,
    model: Option<&str>,
    input: &GenerateVideoIn,
    deadline: Instant,
    meter: Option<&Meter>,
) -> Result<JobView, ActionError> {
    let mut body = serde_json::Map::new();
    body.insert("prompt".to_owned(), serde_json::json!(prompt));
    if let Some(seconds) = input.duration_seconds {
        body.insert("duration_seconds".to_owned(), serde_json::json!(seconds));
    }
    if let Some(ratio) = non_empty(input.aspect_ratio.as_deref()) {
        body.insert("aspect_ratio".to_owned(), serde_json::json!(ratio));
    }
    if let Some(model) = model {
        body.insert("model".to_owned(), serde_json::json!(model));
    }
    if let Some(document) = input.source_document {
        body.insert("source_document_id".to_owned(), serde_json::json!(document));
    }

    let request = client
        .post(videos_url(base)?)
        .json(&serde_json::Value::Object(body));
    let response = send(with_bearer(request, bearer), deadline, meter).await?;
    // The submit leg reports the provider's own status: a 4xx there is the provider refusing THIS
    // request, and the caller needs to see which status it answered.
    let status = response.status();
    if !status.is_success() {
        note(meter, Some(status.as_u16()));
        return Err(ActionError::upstream_failed(SERVICE, status.as_u16()));
    }
    note(meter, None);
    response.json::<JobView>().await.map_err(|error| {
        tracing::warn!(%error, "media.generate_video: the submit answer is not a job document");
        ActionError::upstream_failed(SERVICE, 502)
    })
}

/// Submit one dialected job through the provider's mapping and return its job handle.
#[allow(clippy::too_many_arguments)]
async fn submit_dialect(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    provider: Provider,
    model: &str,
    prompt: &str,
    input: &GenerateVideoIn,
    idempotency: &str,
    deadline: Instant,
    meter: Option<&Meter>,
) -> Result<String, ActionError> {
    let submission = Submission {
        provider,
        prompt: prompt.to_owned(),
        model: model.to_owned(),
        duration_s: input.duration_seconds.unwrap_or(0),
        // The captured submissions carry no negative prompt or reference image from this action;
        // `source_document` is refused in `plan` because the transport has no URL to send.
        negative_prompt: None,
        image_url: None,
        idempotency: IdempotencyKey::new(idempotency, 1),
    };
    let mapped = providers::build(&submission);
    let url = join_url(base, &mapped.path)?;
    let mut request = client.post(url);
    for (name, value) in &mapped.headers {
        // `json()` sets the one Content-Type below; a second copy would make the header
        // ambiguous to a strict provider.
        if name.eq_ignore_ascii_case("content-type") {
            continue;
        }
        request = request.header(name.as_str(), value.as_str());
    }
    request = request.json(&mapped.body);
    let response = send(with_bearer(request, bearer), deadline, meter).await?;
    let status = response.status();
    if !status.is_success() {
        note(meter, Some(status.as_u16()));
        return Err(ActionError::upstream_failed(SERVICE, status.as_u16()));
    }
    note(meter, None);
    let body = response.json::<Value>().await.map_err(|error| {
        tracing::warn!(
            %error,
            provider = %provider,
            "media.generate_video: the submit answer is not JSON"
        );
        ActionError::upstream_failed(SERVICE, 502)
    })?;
    let ack = providers::parse_submission(provider, &body).map_err(|error| {
        tracing::warn!(
            %error,
            provider = %provider,
            "media.generate_video: the submit answer carried no job handle"
        );
        ActionError::upstream_failed(SERVICE, 502)
    })?;
    Ok(ack.provider_job_id)
}

/// Poll one generic v1 job and return the provider's current view of it.
async fn poll_generic(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    job_id: &str,
    deadline: Instant,
) -> Result<JobView, ActionError> {
    let request = client.get(job_url(base, job_id)?);
    let response = send(with_bearer(request, bearer), deadline, None).await?;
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

/// Poll one dialected job through its provider's status route.
async fn poll_dialect(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
    provider: Provider,
    job_id: &str,
    deadline: Instant,
) -> Result<ProviderStatus, ActionError> {
    let Some(path) = providers::status_path(provider, job_id) else {
        // The handle cannot be expressed as a safe status path. The provider answered a handle
        // this transport will not join to its base, so the job is un-pollable.
        tracing::warn!(
            provider = %provider,
            "media.generate_video: the provider's job handle is not a safe status path"
        );
        return Err(ActionError::upstream_failed(SERVICE, 502));
    };
    let request = client.get(join_url(base, &path)?);
    let response = send(with_bearer(request, bearer), deadline, None).await?;
    if !response.status().is_success() {
        return Err(ActionError::upstream_failed(SERVICE, 502));
    }
    let body = response.json::<Value>().await.map_err(|error| {
        tracing::warn!(
            %error,
            provider = %provider,
            "media.generate_video: a poll answer is not JSON"
        );
        ActionError::upstream_failed(SERVICE, 502)
    })?;
    Ok(providers::parse_status(provider, &body))
}

/// The generic job's bytes: `result_base64`, or a same-origin `result_url` fetch.
async fn result_bytes_generic(
    client: &reqwest::Client,
    base: &str,
    bearer: Option<&str>,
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
    fetch_result(client, base, result_url, bearer, deadline).await
}

/// Fetch one result URL, refusing a cross-origin locator and a declared non-MP4 type.
async fn fetch_result(
    client: &reqwest::Client,
    base: &str,
    result_url: &str,
    bearer: Option<&str>,
    deadline: Instant,
) -> Result<Vec<u8>, ActionError> {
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
    let response = send(with_bearer(client.get(url), bearer), deadline, None).await?;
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

/// Attach the tenant's sealed bearer when there is one.
fn with_bearer(request: reqwest::RequestBuilder, bearer: Option<&str>) -> reqwest::RequestBuilder {
    match bearer {
        Some(token) => request.bearer_auth(token),
        None => request,
    }
}

/// Send one request under the poll deadline: a request that outlives the budget is the action's
/// typed timeout, and every other transport failure is a 502.
async fn send(
    request: reqwest::RequestBuilder,
    deadline: Instant,
    meter: Option<&Meter>,
) -> Result<reqwest::Response, ActionError> {
    let timeout = deadline
        .saturating_duration_since(Instant::now())
        .max(Duration::from_millis(1));
    let response = request.timeout(timeout).send().await.map_err(|error| {
        if let Some(meter) = meter {
            meter.interrupted(!error.is_connect());
        }
        if error.is_timeout() {
            ActionError::timeout(ACTION, TIMEOUT_MS)
        } else {
            tracing::warn!(%error, "media.generate_video: the video_gen transport failed");
            ActionError::upstream_failed(SERVICE, 502)
        }
    })?;
    if response.status().is_redirection() {
        return Err(crate::service_endpoint::probe::redirect_action_error());
    }
    Ok(response)
}

/// `{base}/v1/videos`.
fn videos_url(base: &str) -> Result<reqwest::Url, ActionError> {
    join_url(base, VIDEOS_PATH)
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
            ActionError::tenant_service_unconfigured(SERVICE)
        })?;
        segments.push(job_id);
    }
    Ok(url)
}

/// Join one provider path (already percent-escaped by the mapping) to the base URL.
fn join_url(base: &str, path: &str) -> Result<reqwest::Url, ActionError> {
    let joined = join_endpoint(base.trim(), path);
    reqwest::Url::parse(&joined).map_err(|error| {
        tracing::error!(%error, service = SERVICE, "media.generate_video: parse the provider URL");
        ActionError::new(
            503,
            "unconfigured",
            format!("the video_gen destination URL {joined:?} is not absolute"),
        )
    })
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

/// The ISO-BMFF signature: an MP4's first box is `ftyp`, at bytes 4..8.
fn is_mp4(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[4..8] == b"ftyp"
}

/// Store only a verified MP4: a provider's declaration is not evidence about the bytes.
fn verify_mp4(bytes: &[u8]) -> Result<(), ActionError> {
    if is_mp4(bytes) {
        return Ok(());
    }
    tracing::warn!(
        bytes = bytes.len(),
        "media.generate_video: the provider returned bytes that are not an MP4"
    );
    Err(ActionError::new(
        502,
        "action-upstream-failed",
        "video_gen returned bytes that are not an MP4",
    ))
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
fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::{ActionKind, Effect, HandlerRef};
    use serde_json::json;

    fn spec() -> crate::ActionSpec {
        crate::registry::registry()
            .get("media.generate_video")
            .unwrap_or_else(|| panic!("media.generate_video is not registered"))
            .clone()
    }

    fn input(value: Value) -> GenerateVideoIn {
        serde_json::from_value(value).expect("the test input parses")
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
    fn only_an_ftyp_box_is_verified_as_mp4() {
        let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
        bytes.extend_from_slice(b"ftypisom");
        bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
        assert!(is_mp4(&bytes));
        assert!(!is_mp4(b"not a video"));
        let mut short = vec![0x00, 0x00, 0x00, 0x18];
        short.extend_from_slice(b"fty");
        assert!(!is_mp4(&short));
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

    #[test]
    fn the_generic_dialect_is_absent_or_named_generic() {
        assert!(matches!(resolve_dialect(None), Ok(Dialect::Generic)));
        assert!(
            matches!(resolve_dialect(Some("")), Ok(Dialect::Generic)),
            "a row with no provider is the legacy v1 wire"
        );
        assert!(matches!(
            resolve_dialect(Some("generic")),
            Ok(Dialect::Generic)
        ));
        for (key, provider) in [
            ("kling", Provider::Kling),
            ("runway", Provider::Runway),
            ("veo", Provider::Veo),
            ("sora", Provider::Sora),
            ("seedance", Provider::Seedance),
        ] {
            assert!(
                matches!(
                    resolve_dialect(Some(key)),
                    Ok(Dialect::Provider(found)) if found == provider
                ),
                "{key}"
            );
        }
    }

    #[test]
    fn an_unknown_dialect_is_a_422_naming_the_provider_field() {
        let error = resolve_dialect(Some("midjourney")).expect_err("an unknown dialect is refused");
        assert_eq!(error.status, 422);
        assert_eq!(error.code, "action-invalid-input");
        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].field, "provider");
        assert_eq!(error.errors[0].code, "unknown_dialect");
        assert!(
            error.errors[0].detail.contains("midjourney"),
            "the refusal names the dialect: {}",
            error.errors[0].detail
        );
    }

    #[test]
    fn a_dialect_needs_a_model_and_refuses_the_fields_the_mapping_cannot_carry() {
        let without_model = plan(Some("kling"), None, &input(json!({"prompt": "a wave"})))
            .expect_err("a dialect with no model is refused");
        assert_eq!(without_model.errors[0].field, "model");

        let registered_model = plan(
            Some("kling"),
            Some("kling-v2"),
            &input(json!({"prompt": "a wave"})),
        )
        .expect("the row's top-level model is used");
        assert_eq!(registered_model.model.as_deref(), Some("kling-v2"));

        let caller_model = plan(
            Some("kling"),
            None,
            &input(json!({"prompt": "a wave", "model": "kling-v3"})),
        )
        .expect("the caller's model fills the gap");
        assert_eq!(caller_model.model.as_deref(), Some("kling-v3"));

        let with_ratio = plan(
            Some("kling"),
            Some("kling-v2"),
            &input(json!({"prompt": "a wave", "aspect_ratio": "16:9"})),
        )
        .expect_err("a dialect refuses an aspect ratio its mapping does not carry");
        assert_eq!(with_ratio.errors[0].field, "aspect_ratio");

        let with_source = plan(
            Some("kling"),
            Some("kling-v2"),
            &input(json!({"prompt": "a wave", "source_document": Uuid::now_v7()})),
        )
        .expect_err("a dialect refuses a source document it cannot address");
        assert_eq!(with_source.errors[0].field, "source_document");

        let traversal = plan(
            Some("veo"),
            Some("a/../../admin"),
            &input(json!({"prompt": "a wave"})),
        )
        .expect_err("a model that could escape the Veo path is refused");
        assert_eq!(traversal.errors[0].field, "model");
    }

    #[test]
    fn the_generic_dialect_keeps_its_optional_fields() {
        let planned = plan(
            None,
            None,
            &input(json!({
                "prompt": "a wave",
                "aspect_ratio": "16:9",
                "source_document": Uuid::now_v7(),
            })),
        )
        .expect("the generic dialect carries both fields");
        assert_eq!(planned.dialect, Dialect::Generic);
        assert_eq!(planned.model, None);
    }

    #[test]
    fn the_registered_destination_refuses_absence_without_an_environment_leg() {
        let error = resolve_destination(None).expect_err("no registration must refuse");
        assert_eq!(error.status, 503);
        assert_eq!(error.code, "unconfigured");
        assert_eq!(
            resolve_destination(Some(" https://video.example/v1 ".to_owned()))
                .expect("a registered destination resolves"),
            "https://video.example/v1"
        );
        assert!(resolve_destination(Some("   ".to_owned())).is_err());
    }

    #[test]
    fn provider_paths_join_without_repeating_a_version_prefix() {
        assert_eq!(
            join_url("https://video.example/v1", VIDEOS_PATH)
                .expect("v1 base joins")
                .as_str(),
            "https://video.example/v1/videos"
        );
        assert_eq!(
            join_url("https://video.example", VIDEOS_PATH)
                .expect("bare base joins")
                .as_str(),
            "https://video.example/v1/videos"
        );
        assert_eq!(
            join_url("https://video.example/api/", "/api/v1/videos")
                .expect("api base joins")
                .as_str(),
            "https://video.example/api/v1/videos"
        );
    }
}
