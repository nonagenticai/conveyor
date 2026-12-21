#![forbid(unsafe_code)]
//! The `strata_ingest` handoff — `documents.ingest`'s one transport (S09 §5.6).
//!
//! The upstream is `strata-ingest`, whose contract was read from its own source (`~/Movies/strata_ingest`,
//! `src/api/mod.rs` + `src/api/upload.rs`) on 2026-11-08 rather than assumed:
//!
//! * `POST /api/ingest/jobs`, `multipart/form-data`.
//! * **`Authorization: Bearer <token>` and the token *is* the tenant** — the service maps tokens to tenants
//!   (`STRATA_INGEST_API_TOKENS`) and every route except `/health` is behind it. A conveyor tenant therefore
//!   needs its own upstream token, which is why the caller resolves one per tenant and refuses without it.
//! * The `store_id` part **must come before the first `file` part**, and the upstream validates it as a leaf
//!   store of the caller's tenant. The conveyor has no notion of a strata store, so `store_id` travels in from
//!   the action's input and is never invented here.
//! * `202 Accepted` answers `{"jobs":[{"job_id":<uuid>,"status":"queued"}]}`. A top-level `job_id` exists only
//!   for a single JSON `source` body (crawl/sitemap), which this client never sends.
//!
//! ⚠️ This is a **transport**, like `invoke.rs`, `webhooks.rs` and `channels.rs`: `externals_declared` carries
//! it by name. It is not an external action — `documents.ingest` is `kind: internal` because the job id it
//! returns becomes a column on `document`, which no passthrough action could write.

use std::time::Duration;

use bytes::Bytes;
use reqwest::multipart::{Form, Part};
use serde_json::Value;
use uuid::Uuid;

/// The canonical deployment environment variable for the standard dependency (catalogue `env_var`).
pub const INGEST_URL_ENV: &str = "CONVEYOR_EXTERNAL_STRATA_INGEST_URL";
/// The established deployment/test variable kept as a fallback after [`INGEST_URL_ENV`].
pub const LEGACY_INGEST_URL_ENV: &str = "CONVEYOR_STRATA_INGEST_URL";
/// The optional per-call timeout override.
pub const INGEST_TIMEOUT_ENV: &str = "CONVEYOR_STRATA_INGEST_TIMEOUT_MS";

/// The default per-call timeout: generous for a 10 MiB multipart push, short enough that a dead upstream
/// cannot hold the caller's transaction for minutes.
pub const DEFAULT_TIMEOUT_MS: u64 = 30_000;
/// The floor and ceiling for `CONVEYOR_STRATA_INGEST_TIMEOUT_MS`.
pub const MIN_TIMEOUT_MS: u64 = 1_000;
/// See [`MIN_TIMEOUT_MS`].
pub const MAX_TIMEOUT_MS: u64 = 120_000;

/// Why a push did not produce a job id.
#[derive(Debug, thiserror::Error)]
pub enum IngestError {
    /// `CONVEYOR_STRATA_INGEST_URL` is absent or malformed: the service is not configured.
    #[error("the ingest service is not configured")]
    Unavailable,
    /// The upstream answered 401 — the tenant's token is wrong or revoked.
    #[error("the ingest service rejected the tenant token")]
    Unauthorized,
    /// The upstream answered 503 (`not_ready`, `busy`): retryable, the caller may try again.
    #[error("the ingest service is not ready")]
    NotReady,
    /// The upstream answered 4xx other than 401 — a malformed request, not a transient fault.
    #[error("the ingest service refused the document: {status} {body}")]
    Rejected { status: u16, body: String },
    /// The upstream answered 2xx but not a shape this client can read.
    #[error("the ingest service answered a body this client cannot read")]
    Protocol,
    /// The service destination policy refused the URL, address, or a redirect.
    #[error("the ingest destination was refused by policy: {0}")]
    Destination(String),
    /// The call did not complete (connection, timeout, DNS).
    #[error("the ingest service could not be reached: {0}")]
    Transport(String),
}

/// One document to ingest.
#[derive(Debug)]
pub struct IngestRequest {
    /// The strata store the document lands in — a leaf of the tenant, validated upstream.
    pub store_id: Uuid,
    /// The upstream's own source identifier, when the caller keeps one.
    pub source_id: Option<String>,
    /// The run the source belongs to; only legal together with [`Self::source_id`].
    pub source_run: Option<String>,
    /// Free options forwarded verbatim.
    pub options: Option<Value>,
    /// The file name the upstream records.
    pub filename: String,
    /// The declared MIME type, already checked against the bytes by the caller.
    pub content_type: String,
    /// The bytes.
    pub bytes: Bytes,
}

/// What the upstream accepted.
#[derive(Debug, Clone)]
pub struct IngestAccepted {
    /// The job id — stored as `document.external_ref`.
    pub job_id: Uuid,
    /// The upstream's status word (`queued`).
    pub status: String,
}

/// The `strata_ingest` client.
#[derive(Clone, Debug)]
pub struct Ingest {
    base: String,
    timeout: Duration,
}

impl Ingest {
    /// Build from the environment; `None` when neither [`INGEST_URL_ENV`] nor
    /// [`LEGACY_INGEST_URL_ENV`] is set or the URL is not an `http`/`https` URL. Absent
    /// configuration is a refusal, never a guessable default.
    pub fn from_env() -> Option<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Testable core.
    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let get = |key: &str| get(key).filter(|value| !value.trim().is_empty());
        let base = get(INGEST_URL_ENV).or_else(|| get(LEGACY_INGEST_URL_ENV))?;
        Self::from_base_and_timeout(&base, get(INGEST_TIMEOUT_ENV))
    }

    /// Build from an already-resolved base URL (the tenant row or the deployment dependency).
    /// The timeout still comes from [`INGEST_TIMEOUT_ENV`].
    pub fn from_base(base: &str) -> Option<Self> {
        let timeout = std::env::var(INGEST_TIMEOUT_ENV)
            .ok()
            .filter(|value| !value.trim().is_empty());
        Self::from_base_and_timeout(base, timeout)
    }

    fn from_base_and_timeout(base: &str, timeout_raw: Option<String>) -> Option<Self> {
        let base = base.trim().trim_end_matches('/').to_owned();
        if !(base.starts_with("http://") || base.starts_with("https://")) {
            return None;
        }
        let timeout_ms = timeout_raw
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(DEFAULT_TIMEOUT_MS)
            .clamp(MIN_TIMEOUT_MS, MAX_TIMEOUT_MS);
        Some(Self {
            base,
            timeout: Duration::from_millis(timeout_ms),
        })
    }

    /// The base URL this client posts to (tests assert against it).
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Build the guarded, redirect-disabled, address-pinned client for this base URL.
    async fn client(&self) -> Result<reqwest::Client, IngestError> {
        crate::service_endpoint::probe::guarded_client(&self.base, Some(self.timeout))
            .await
            .map_err(|error| match error {
                crate::service_endpoint::probe::ClientError::Refused(refusal) => {
                    IngestError::Destination(format!("{}: {}", refusal.reason_code, refusal.detail))
                }
                crate::service_endpoint::probe::ClientError::Unreachable(detail) => {
                    IngestError::Transport(detail)
                }
            })
    }

    /// Push one document and return the accepted job.
    ///
    /// The upstream's refusal is classified rather than collapsed: `401` is the tenant's token, `503` is
    /// retryable, and any other `4xx` is a malformed request the caller must not retry blindly.
    pub async fn submit(
        &self,
        token: &str,
        request: IngestRequest,
    ) -> Result<IngestAccepted, IngestError> {
        let mut form = Form::new().text("store_id", request.store_id.to_string());
        if let Some(source_id) = request.source_id.as_deref() {
            form = form.text("source_id", source_id.to_owned());
        }
        if let Some(source_run) = request.source_run.as_deref() {
            form = form.text("source_run", source_run.to_owned());
        }
        if let Some(options) = request.options.as_ref() {
            form = form.text("options", options.to_string());
        }
        // The file part is added LAST: the upstream refuses a `file` that arrives before `store_id`.
        let part = Part::bytes(request.bytes.to_vec())
            .file_name(request.filename)
            .mime_str(&request.content_type)
            .map_err(|_| IngestError::Rejected {
                status: 415,
                body: "the document's content type is not a legal MIME type".to_owned(),
            })?;
        form = form.part("file", part);

        let client = self.client().await?;
        let url = crate::service_endpoint::gateway::join_endpoint(&self.base, "/api/ingest/jobs");
        let response = client
            .post(url)
            .bearer_auth(token)
            .header("accept", "application/json")
            .multipart(form)
            .send()
            .await
            .map_err(|error| IngestError::Transport(error.to_string()))?;

        let status = response.status();
        if let Some(refusal) =
            crate::service_endpoint::destination::redirect_refusal(status.as_u16())
        {
            return Err(IngestError::Destination(format!(
                "{}: {}",
                refusal.reason_code, refusal.detail
            )));
        }
        let status = status.as_u16();
        let body = response.text().await.unwrap_or_default();
        match status {
            202 => parse_accepted(&body),
            401 => Err(IngestError::Unauthorized),
            503 => Err(IngestError::NotReady),
            400..=499 => Err(IngestError::Rejected { status, body }),
            _ => Err(IngestError::Rejected { status, body }),
        }
    }

    /// `GET /api/tenant/providers` — the tenant's whole provider set for `strata_ingest`
    /// (`ocr`, `vision`, `transcribe`). The upstream token alone decides the tenant; no other
    /// auth header is sent.
    pub async fn providers_get(&self, token: &str) -> Result<Value, IngestError> {
        self.provider_request(reqwest::Method::GET, token, None)
            .await
    }

    /// `PUT /api/tenant/providers` — replace the tenant's whole `strata_ingest` provider set.
    /// A capability left out or `null` is removed; an omitted `api_key` keeps the stored key for
    /// the same `base_url`.
    pub async fn providers_put(&self, token: &str, body: &Value) -> Result<Value, IngestError> {
        self.provider_request(reqwest::Method::PUT, token, Some(body))
            .await
    }

    async fn provider_request(
        &self,
        method: reqwest::Method,
        token: &str,
        body: Option<&Value>,
    ) -> Result<Value, IngestError> {
        let client = self.client().await?;
        let url =
            crate::service_endpoint::gateway::join_endpoint(&self.base, "/api/tenant/providers");
        let mut request = client
            .request(method, url)
            .bearer_auth(token)
            .header("accept", "application/json");
        if let Some(body) = body {
            request = request.json(body);
        }
        let response = request
            .send()
            .await
            .map_err(|error| IngestError::Transport(error.to_string()))?;
        let status = response.status();
        if let Some(refusal) =
            crate::service_endpoint::destination::redirect_refusal(status.as_u16())
        {
            return Err(IngestError::Destination(format!(
                "{}: {}",
                refusal.reason_code, refusal.detail
            )));
        }
        let status = status.as_u16();
        let text = response.text().await.unwrap_or_default();
        match status {
            200..=299 => serde_json::from_str(&text).map_err(|_| IngestError::Protocol),
            401 | 403 => Err(IngestError::Unauthorized),
            503 => Err(IngestError::NotReady),
            400..=499 => Err(IngestError::Rejected { status, body: text }),
            _ => Err(IngestError::Rejected { status, body: text }),
        }
    }
}

/// Read `jobs[0]` out of a 202 body.
fn parse_accepted(body: &str) -> Result<IngestAccepted, IngestError> {
    let value: Value = serde_json::from_str(body).map_err(|_| IngestError::Protocol)?;
    let first = value
        .get("jobs")
        .and_then(Value::as_array)
        .and_then(|jobs| jobs.first())
        .ok_or(IngestError::Protocol)?;
    let job_id = first
        .get("job_id")
        .and_then(Value::as_str)
        .and_then(|text| Uuid::parse_str(text).ok())
        .ok_or(IngestError::Protocol)?;
    let status = first
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("queued")
        .to_owned();
    Ok(IngestAccepted { job_id, status })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_malformed_url_is_not_a_configuration() {
        let client = Ingest::from_lookup(|key| match key {
            LEGACY_INGEST_URL_ENV => Some("strata-ingest:9135".to_owned()),
            _ => None,
        });
        assert!(client.is_none(), "a scheme-less URL must not be accepted");
    }

    #[test]
    fn the_timeout_is_clamped() {
        let client = Ingest::from_lookup(|key| match key {
            LEGACY_INGEST_URL_ENV => Some("http://127.0.0.1:1".to_owned()),
            INGEST_TIMEOUT_ENV => Some("99".to_owned()),
            _ => None,
        })
        .expect("configured");
        assert_eq!(client.timeout, Duration::from_millis(MIN_TIMEOUT_MS));
    }

    #[test]
    fn the_canonical_variable_wins_over_the_legacy_alias() {
        let client = Ingest::from_lookup(|key| match key {
            INGEST_URL_ENV => Some("http://canonical.internal:1".to_owned()),
            LEGACY_INGEST_URL_ENV => Some("http://legacy.internal:1".to_owned()),
            _ => None,
        })
        .expect("configured");
        assert_eq!(client.base(), "http://canonical.internal:1");
        let resolved = Ingest::from_base("http://127.0.0.1:9/").expect("resolved base");
        assert_eq!(resolved.base(), "http://127.0.0.1:9");
    }

    #[test]
    fn a_202_without_jobs_is_a_protocol_error() {
        assert!(matches!(
            parse_accepted(r#"{"job_id":"0197a0c0-0000-7000-8000-000000000000"}"#),
            Err(IngestError::Protocol)
        ));
    }

    #[test]
    fn a_202_reads_the_first_job() {
        let accepted = parse_accepted(
            r#"{"jobs":[{"job_id":"0197a0c0-0000-7000-8000-000000000001","status":"queued"}]}"#,
        )
        .expect("parsed");
        assert_eq!(accepted.status, "queued");
        assert_eq!(
            accepted.job_id.to_string(),
            "0197a0c0-0000-7000-8000-000000000001"
        );
    }

    #[tokio::test]
    async fn a_metadata_destination_is_refused_before_any_request() {
        let client = Ingest::from_base("https://169.254.169.254/").expect("base");
        let error = client
            .providers_get("token")
            .await
            .expect_err("a metadata destination is refused by the shared guard");
        assert!(
            matches!(error, IngestError::Destination(ref message) if message.contains("link_local")),
            "{error:?}"
        );
    }
}
