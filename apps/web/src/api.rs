//! The action client: one path for every read and every write.
//!
//! Writes go through `POST /api/actions/{name}/invocations` with `{"input": …}`; reads use
//! the literal GET routes (`/api/boards/{id}/cards`, `/api/cards/{id}`, …). The manifest from
//! `GET /api/actions` is the UI's contract: a control whose action is absent is not rendered.
//!
//! Built on `web_sys::fetch`, not `EventSource`/`gloo-net`, because every call must carry the
//! bearer token (ADR 0001). The API has no CORS layer: the app is same-origin behind the
//! ingress in production and behind `dev-server.mjs` locally.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use serde::Deserialize;

use crate::idempotency::{IdempotencyEntry, resolve_idempotency_key};
use crate::schema::ActionSpec;
use serde_json::Value;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, Request, RequestCredentials, RequestInit, RequestMode, Response};

/// The contract read's deadline. `actions.describe` is metadata (no database, no external
/// service), so a stall is an outage rather than a long job; the actions' own 30 s-and-up
/// timeouts do not apply to it. The sheet names the expiry instead of waiting forever.
pub const DESCRIBE_TIMEOUT_MS: u32 = 15_000;

/// The caller's credential and selected tenant, copied per request.
#[derive(Clone, Debug, Default)]
pub struct Client {
    pub token: Option<String>,
    pub tenant: Option<String>,
    /// The role-filtered manifest's idempotency declarations. Every invocation reads the
    /// `Idempotency-Key` rule from these (conveyor#2723).
    pub idempotency: Vec<IdempotencyEntry>,
}

/// RFC 9457 problem document, as the API emits it.
#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Problem {
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub status: Option<u16>,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub instance: Option<String>,
    #[serde(default)]
    pub request_id: Option<String>,
    #[serde(default)]
    pub errors: Vec<FieldError>,
    /// On a `412`, the version or tag the object now carries (the action engine's `current`).
    /// The precondition problem is the only one that carries it, and a screen that refetches
    /// shows both the sent and the current version rather than guessing.
    #[serde(default)]
    pub current: Option<Value>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct FieldError {
    #[serde(default)]
    pub field: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub detail: String,
}

/// A failed call, already classified by the status the API returned.
#[derive(Clone, Debug, PartialEq)]
pub enum ApiError {
    Unauthenticated,
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    /// 412: the object moved. The screen refetches rather than guessing a new version; the
    /// `current` is the version or tag the server holds now, when the problem named one.
    Precondition {
        detail: String,
        current: Option<Value>,
    },
    Invalid {
        detail: String,
        errors: Vec<FieldError>,
    },
    Server {
        status: u16,
        detail: String,
        request_id: Option<String>,
        /// The RFC 9457 problem `type` slug the server sent, when present.
        kind: Option<String>,
    },
    /// The server answered 2xx, but the body did not match the client's wire model (a field
    /// was renamed or removed, or a value changed type). This is a contract/response mismatch,
    /// never a transport failure: it is retried only after the contract or the server changes.
    Schema {
        what: String,
        detail: String,
        request_id: Option<String>,
    },
    Network(String),
}

impl ApiError {
    /// A response-shape mismatch: the body parsed as JSON but not into the expected model.
    pub fn schema(what: impl Into<String>, detail: impl Into<String>) -> Self {
        Self::Schema {
            what: what.into(),
            detail: detail.into(),
            request_id: None,
        }
    }

    /// Whether this failure is a contract/response mismatch rather than a transport failure.
    pub fn is_schema(&self) -> bool {
        matches!(self, Self::Schema { .. })
    }

    /// The problem document's machine `type` slug, when the server sent one.
    pub fn problem_kind(&self) -> Option<&str> {
        match self {
            Self::Server { kind, .. } => kind.as_deref(),
            _ => None,
        }
    }

    /// Whether the issue registry answered `issue-registry-not-loaded`: the list is not loaded
    /// yet, a neutral notice rather than an error.
    pub fn is_issue_registry_not_loaded(&self) -> bool {
        self.problem_kind() == Some("issue-registry-not-loaded")
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unauthenticated => write!(f, "not signed in"),
            Self::Forbidden(detail) => write!(f, "not permitted: {detail}"),
            Self::NotFound(detail) => write!(f, "not found: {detail}"),
            Self::Conflict(detail) => write!(f, "conflict: {detail}"),
            Self::Precondition { detail, .. } => write!(f, "the object changed: {detail}"),
            Self::Invalid { detail, errors } => {
                if errors.is_empty() {
                    return write!(f, "{detail}");
                }
                write!(f, "{detail}")?;
                for error in errors {
                    write!(f, " · {}", error.field)?;
                    if !error.detail.is_empty() {
                        write!(f, ": {}", error.detail)?;
                    }
                    if !error.code.is_empty() {
                        write!(f, " [{}]", error.code)?;
                    }
                }
                Ok(())
            }
            Self::Server {
                status,
                detail,
                request_id,
                ..
            } => match request_id {
                Some(id) => write!(f, "server {status}: {detail} (request {id})"),
                None => write!(f, "server {status}: {detail}"),
            },
            Self::Schema {
                what,
                detail,
                request_id,
            } => match request_id {
                Some(id) => {
                    write!(
                        f,
                        "unexpected response from {what}: {detail} (request {id})"
                    )
                }
                None => write!(f, "unexpected response from {what}: {detail}"),
            },
            Self::Network(detail) => write!(f, "network: {detail}"),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct InvokeOptions {
    /// The object's `version`; sent as `If-Match`.
    pub if_match: Option<i64>,
    /// A replay-safe key; sent as `Idempotency-Key`.
    pub idempotency_key: Option<String>,
    /// The approved approval a destructive action names (conveyor#282).
    ///
    /// A property of the CALL, not of the payload: every action input is
    /// `deny_unknown_fields`, so the id travels beside `input` and the engine reads it from
    /// there. `None` for every read and every write whose effect is not destructive.
    pub approval_id: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub struct Invocation {
    pub output: Value,
    pub request_id: Option<String>,
    pub duration_ms: Option<f64>,
    pub etag: Option<String>,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Manifest {
    pub actions: Vec<ActionEntry>,
    #[serde(default)]
    pub generated_at: Option<String>,
}

impl Manifest {
    /// The idempotency declarations the invocation path reads. A missing flag reads as false:
    /// only an explicit `idempotent = true` is a promise the write is safe to repeat.
    pub fn idempotency_entries(&self) -> Vec<IdempotencyEntry> {
        self.actions
            .iter()
            .map(|action| IdempotencyEntry {
                name: action.name.clone(),
                idempotent: action.idempotent,
            })
            .collect()
    }
}

/// One manifest row: the server's manifest field set (S04 §5.1) plus the effect and confirm
/// columns the registry now serves, so a console can render the effect without a describe call.
/// Input schema and precondition still live on `actions.describe`.
#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
pub struct ActionEntry {
    pub name: String,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub spec_hash: String,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(default)]
    pub idempotent: bool,
    #[serde(default)]
    pub timeout_ms: u32,
    /// `read | write | spend | destructive` — the manifest carries it so a console can render the
    /// action's effect without a per-action describe call.
    #[serde(default)]
    pub effect: String,
    /// `none | card | card-typed`.
    #[serde(default)]
    pub confirm: String,
}

#[allow(dead_code)]
#[derive(Clone, Debug, Deserialize)]
pub struct Page<T> {
    #[serde(default = "Vec::new")]
    pub items: Vec<T>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

struct Raw {
    status: u16,
    text: String,
    etag: Option<String>,
}

/// A raw-byte response: the run-artefact route serves bytes with their stored content type.
pub struct Bytes {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

impl Client {
    pub async fn get(&self, path: &str) -> Result<Value, ApiError> {
        let raw = self.send("GET", path, None, &[]).await?;
        if !(200..300).contains(&raw.status) {
            return Err(problem(raw.status, &raw.text));
        }
        parse_json(&raw.text)
    }

    /// `POST path` with a JSON body — the Platform routes and the billing read.
    ///
    /// These are not actions: provisioning is a multi-step authenticated orchestration and
    /// the billing read is a tenant-admin projection, so neither fits an invocation.
    pub async fn post(&self, path: &str, body: Value) -> Result<Value, ApiError> {
        let raw = self
            .send(
                "POST",
                path,
                Some(body.to_string()),
                &[("content-type", "application/json".to_owned())],
            )
            .await?;
        if !(200..300).contains(&raw.status) {
            return Err(problem(raw.status, &raw.text));
        }
        if raw.text.trim().is_empty() {
            return Ok(Value::Null);
        }
        parse_json(&raw.text)
    }

    /// `POST path` keeping the whole RFC 9457 problem document on a refusal.
    ///
    /// `post` classifies a 422 as [`ApiError::Invalid`] and drops the problem's machine `type`
    /// (the surface action codes `surface_mismatch`, `invalid_context`, `unknown_surface_action`
    /// live there); the canvas host needs the code beside the server's sentence (§10.5.3).
    // The (ApiError, Problem) pair is the public wire error the canvas host reads the problem
    // `type` from; boxing it would change every call site for no behaviour.
    #[allow(clippy::result_large_err)]
    pub async fn post_problem(
        &self,
        path: &str,
        body: Value,
    ) -> Result<Value, (ApiError, Problem)> {
        let raw = match self
            .send(
                "POST",
                path,
                Some(body.to_string()),
                &[("content-type", "application/json".to_owned())],
            )
            .await
        {
            Ok(raw) => raw,
            Err(error) => return Err((error, Problem::default())),
        };
        if !(200..300).contains(&raw.status) {
            let problem_doc: Problem = serde_json::from_str(&raw.text).unwrap_or_default();
            return Err((problem(raw.status, &raw.text), problem_doc));
        }
        if raw.text.trim().is_empty() {
            return Ok(Value::Null);
        }
        parse_json(&raw.text).map_err(|error| (error, Problem::default()))
    }

    /// `GET /api/actions` — the role-filtered manifest.
    pub async fn manifest(&self) -> Result<Manifest, ApiError> {
        let raw = self.send("GET", "/api/actions", None, &[]).await?;
        if !(200..300).contains(&raw.status) {
            return Err(problem(raw.status, &raw.text));
        }
        serde_json::from_str(&raw.text)
            .map_err(|error| ApiError::schema("manifest", error.to_string()))
    }

    /// `actions.describe` — one action's full contract. Describe is itself an action, so it
    /// travels the invocation route and carries the same role filter as the manifest.
    pub async fn describe(&self, name: &str) -> Result<ActionSpec, ApiError> {
        self.describe_within(name, None).await
    }

    /// `actions.describe` with an optional deadline. The action sheet passes
    /// [`DESCRIBE_TIMEOUT_MS`]: a contract read that never answers must name its expiry, not
    /// leave the operator on "Reading the action's contract…".
    pub async fn describe_within(
        &self,
        name: &str,
        deadline_ms: Option<u32>,
    ) -> Result<ActionSpec, ApiError> {
        let invocation = self
            .invoke_within(
                "actions.describe",
                serde_json::json!({ "name": name }),
                InvokeOptions::default(),
                deadline_ms,
            )
            .await?;
        serde_json::from_value(invocation.output)
            .map_err(|error| ApiError::schema("actions.describe", error.to_string()))
    }

    /// `POST /api/actions/{name}/invocations`.
    ///
    /// A write the manifest does not declare idempotent carries a fresh `Idempotency-Key`
    /// unless the caller supplied one; an idempotent action carries none (conveyor#2723).
    pub async fn invoke(
        &self,
        name: &str,
        input: Value,
        options: InvokeOptions,
    ) -> Result<Invocation, ApiError> {
        self.invoke_within(name, input, options, None).await
    }

    /// The same invocation with an optional client deadline (a contract read names its stall;
    /// an action keeps its own declared timeout).
    pub async fn invoke_within(
        &self,
        name: &str,
        input: Value,
        options: InvokeOptions,
        deadline_ms: Option<u32>,
    ) -> Result<Invocation, ApiError> {
        let options = self.with_manifest_idempotency_key(name, options);
        let (body, headers) = invocation_request(&input, &options);
        let path = format!("/api/actions/{name}/invocations");
        let raw = self
            .send_within("POST", &path, Some(body), &headers, deadline_ms)
            .await?;
        if !(200..300).contains(&raw.status) {
            return Err(problem(raw.status, &raw.text));
        }
        parse_invocation(&raw.text, raw.etag)
    }

    /// `POST /api/actions/{name}/invocations`, keeping the whole problem document on a refusal.
    ///
    /// [`invoke`](Self::invoke) classifies the problem and drops `current`; the studio's
    /// optimistic-concurrency save needs it, because a stale `studio.timeline_apply` answers
    /// `409 version_mismatch` with the `studio.conflict/1` body (base/head versions and the
    /// per-path diff) in `current` (M5V design §4.7). Every other refusal is the same
    /// [`ApiError`] the shared classifier returns, shown verbatim.
    #[allow(clippy::result_large_err)]
    pub async fn invoke_problem(
        &self,
        name: &str,
        input: Value,
        options: InvokeOptions,
    ) -> Result<Invocation, (ApiError, Problem)> {
        let options = self.with_manifest_idempotency_key(name, options);
        let (body, headers) = invocation_request(&input, &options);
        let path = format!("/api/actions/{name}/invocations");
        let raw = match self.send("POST", &path, Some(body), &headers).await {
            Ok(raw) => raw,
            Err(error) => return Err((error, Problem::default())),
        };
        if !(200..300).contains(&raw.status) {
            let problem_doc: Problem = serde_json::from_str(&raw.text).unwrap_or_default();
            return Err((problem(raw.status, &raw.text), problem_doc));
        }
        parse_invocation(&raw.text, raw.etag).map_err(|error| (error, Problem::default()))
    }

    /// `POST /api/actions/{name}/invocations`, keeping a non-2xx envelope.
    ///
    /// `invoke` turns any non-2xx into a `Problem`, which is right for a refusal and wrong for a
    /// handler that answers a non-2xx with a structured body: `storyboards.merge` returns `409`
    /// **with the merge record** (status `conflicted` and its conflicting panels) so the caller
    /// can show what conflicted. This method returns the status and the envelope whatever it is;
    /// only a transport or parse failure is an error.
    pub async fn invoke_with_status(
        &self,
        name: &str,
        input: Value,
    ) -> Result<(u16, Value), ApiError> {
        let options = self.with_manifest_idempotency_key(name, InvokeOptions::default());
        let (body, headers) = invocation_request(&input, &options);
        let path = format!("/api/actions/{name}/invocations");
        let raw = self.send("POST", &path, Some(body), &headers).await?;
        if raw.status == 401 {
            notify_unauthorized();
        }
        if raw.text.trim().is_empty() {
            return Ok((raw.status, Value::Null));
        }
        let envelope: Value = parse_json(&raw.text)?;
        Ok((raw.status, envelope))
    }

    /// `GET path` as raw bytes and their content type.
    ///
    /// The run-artefact route serves bytes, not JSON, and it is fenced by the same credential as
    /// every other call. A bare `<audio src>` would carry only a cookie; the app's own credential
    /// is a bearer in memory (ADR 0001), so the viewer fetches through this client and renders a
    /// blob URL instead.
    pub async fn get_bytes(&self, path: &str) -> Result<Bytes, ApiError> {
        let response = self.request("GET", path, None, &[], None).await?;
        let status = response.status();
        if !(200..300).contains(&status) {
            let text = JsFuture::from(response.text().map_err(js)?)
                .await
                .map_err(js)?;
            let text = text.as_string().unwrap_or_default();
            return Err(problem(status, &text));
        }
        let content_type = response
            .headers()
            .get("content-type")
            .ok()
            .flatten()
            .unwrap_or_else(|| "application/octet-stream".to_owned());
        let buffer = JsFuture::from(response.array_buffer().map_err(js)?)
            .await
            .map_err(js)?;
        let bytes = js_sys::Uint8Array::new(&buffer).to_vec();
        Ok(Bytes {
            content_type,
            bytes,
        })
    }

    /// `POST /api/actions/{name}/invocations`, keeping the problem document's `request_id`
    /// and `errors` at **every** status.
    ///
    /// The shared [`problem`] classifier drops a 4xx problem's request id; the toolkit call
    /// form must show a refusal exactly as the engine answered it (issue #1730 P2), so any
    /// non-2xx here is reported as [`ApiError::Server`] with the id retained and the field
    /// errors folded into the sentence.
    #[allow(dead_code)]
    pub async fn invoke_refusal(&self, name: &str, input: Value) -> Result<Invocation, ApiError> {
        let options = self.with_manifest_idempotency_key(name, InvokeOptions::default());
        let (body, headers) = invocation_request(&input, &options);
        let path = format!("/api/actions/{name}/invocations");
        let raw = self.send("POST", &path, Some(body), &headers).await?;
        if !(200..300).contains(&raw.status) {
            if raw.status == 401 {
                notify_unauthorized();
            }
            let problem: Problem = serde_json::from_str(&raw.text).unwrap_or_default();
            let mut detail = problem
                .detail
                .clone()
                .or_else(|| problem.title.clone())
                .unwrap_or_else(|| format!("HTTP {}", raw.status));
            if let Some(kind) = problem.kind.as_deref()
                && !detail.ends_with(kind)
            {
                detail.push_str(&format!(" [{kind}]"));
            }
            for error in &problem.errors {
                detail.push_str(&format!(
                    " · {}: {} [{}]",
                    error.field, error.detail, error.code
                ));
            }
            return Err(ApiError::Server {
                status: raw.status,
                detail,
                request_id: problem.request_id,
                kind: problem.kind,
            });
        }
        if raw.text.trim().is_empty() {
            return Ok(Invocation {
                output: Value::Null,
                etag: raw.etag,
                ..Invocation::default()
            });
        }
        let envelope: Value = parse_json(&raw.text)?;
        Ok(Invocation {
            output: envelope.get("output").cloned().unwrap_or(Value::Null),
            request_id: envelope
                .get("request_id")
                .and_then(Value::as_str)
                .map(str::to_owned),
            duration_ms: envelope.get("duration_ms").and_then(Value::as_f64),
            etag: raw.etag,
        })
    }

    /// Apply the manifest's idempotency rule to one invocation's options: a caller-supplied key
    /// is kept; a non-idempotent manifest action with no key gets a fresh one; an idempotent
    /// action gets none (conveyor#2723).
    fn with_manifest_idempotency_key(
        &self,
        name: &str,
        mut options: InvokeOptions,
    ) -> InvokeOptions {
        options.idempotency_key = resolve_idempotency_key(
            &self.idempotency,
            name,
            options.idempotency_key.take(),
            fresh_idempotency_key,
        );
        options
    }

    async fn send(
        &self,
        method: &str,
        path: &str,
        body: Option<String>,
        extra: &[(&str, String)],
    ) -> Result<Raw, ApiError> {
        self.send_within(method, path, body, extra, None).await
    }

    async fn send_within(
        &self,
        method: &str,
        path: &str,
        body: Option<String>,
        extra: &[(&str, String)],
        deadline_ms: Option<u32>,
    ) -> Result<Raw, ApiError> {
        let response = self.request(method, path, body, extra, deadline_ms).await?;
        let status = response.status();
        let text = JsFuture::from(response.text().map_err(js)?)
            .await
            .map_err(js)?;
        let text = text.as_string().unwrap_or_default();
        let etag = response.headers().get("etag").ok().flatten();
        Ok(Raw { status, text, etag })
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<String>,
        extra: &[(&str, String)],
        deadline_ms: Option<u32>,
    ) -> Result<Response, ApiError> {
        let window = web_sys::window().ok_or_else(|| ApiError::Network("no window".into()))?;
        let headers = Headers::new().map_err(js)?;
        headers.set("accept", "application/json").map_err(js)?;
        if let Some(token) = &self.token {
            headers
                .set("authorization", &format!("Bearer {token}"))
                .map_err(js)?;
        }
        if let Some(tenant) = &self.tenant {
            headers.set("x-active-tenant", tenant).map_err(js)?;
        }
        for (name, value) in extra {
            headers.set(name, value).map_err(js)?;
        }

        let init = RequestInit::new();
        init.set_method(method);
        init.set_headers(&headers);
        init.set_mode(RequestMode::SameOrigin);
        init.set_credentials(RequestCredentials::SameOrigin);
        if let Some(body) = body {
            init.set_body(&JsValue::from_str(&body));
        }
        // A deadline is the browser's own abort signal, so a stalled fetch is released rather
        // than left pending forever. `None` keeps the action's declared timeout as the bound.
        let signal = deadline_ms.map(|ms| {
            let signal = web_sys::AbortSignal::timeout_with_u32(ms);
            init.set_signal(Some(&signal));
            signal
        });

        let request = Request::new_with_str_and_init(path, &init).map_err(js)?;
        let response = match JsFuture::from(window.fetch_with_request(&request)).await {
            Ok(response) => response,
            Err(error) => {
                if signal.as_ref().is_some_and(|signal| signal.aborted()) {
                    return Err(ApiError::Network(format!(
                        "the request did not answer within {} s",
                        deadline_ms.unwrap_or(0) / 1000
                    )));
                }
                return Err(js(error));
            }
        };
        response
            .dyn_into()
            .map_err(|_| ApiError::Network("fetch did not return a Response".into()))
    }
}

/// A fresh replay-safe key for one non-idempotent invocation: 16 random bytes from WebCrypto as
/// 32 lowercase hex digits. The time/random fallback keeps the key non-empty rather than
/// blocking a write if `crypto` is unavailable.
fn fresh_idempotency_key() -> String {
    if let Some(crypto) = web_sys::window().and_then(|window| window.crypto().ok()) {
        let mut bytes = [0u8; 16];
        if crypto.get_random_values_with_u8_array(&mut bytes).is_ok() {
            return bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        }
    }
    format!(
        "{:x}{:016x}",
        js_sys::Date::now() as u64,
        (js_sys::Math::random() * 1.0e16) as u64
    )
}

/// The body and headers one invocation posts: `{"input": …}`, with the approval beside it and
/// the precondition as `If-Match`.
fn invocation_request(
    input: &Value,
    options: &InvokeOptions,
) -> (String, Vec<(&'static str, String)>) {
    let body = match &options.approval_id {
        None => serde_json::json!({ "input": input }).to_string(),
        Some(id) => serde_json::json!({ "input": input, "approval_id": id }).to_string(),
    };
    let mut headers: Vec<(&'static str, String)> =
        vec![("content-type", "application/json".to_owned())];
    if let Some(version) = options.if_match {
        headers.push(("if-match", version.to_string()));
    }
    if let Some(key) = options.idempotency_key.clone() {
        headers.push(("idempotency-key", key));
    }
    (body, headers)
}

/// One successful invocation envelope. An empty body is a `Null` output, as before.
fn parse_invocation(text: &str, etag: Option<String>) -> Result<Invocation, ApiError> {
    if text.trim().is_empty() {
        return Ok(Invocation {
            output: Value::Null,
            etag,
            ..Invocation::default()
        });
    }
    let envelope: Value = parse_json(text)?;
    Ok(Invocation {
        output: envelope.get("output").cloned().unwrap_or(Value::Null),
        request_id: envelope
            .get("request_id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        duration_ms: envelope.get("duration_ms").and_then(Value::as_f64),
        etag,
    })
}

/// Map a non-2xx problem body. Kept public for the SSE path, which has no `Raw`.
pub fn problem(status: u16, text: &str) -> ApiError {
    let problem: Problem = serde_json::from_str(text).unwrap_or_default();
    let detail = problem
        .detail
        .clone()
        .or_else(|| problem.title.clone())
        .unwrap_or_else(|| format!("HTTP {status}"));
    match status {
        // A stale or malformed persisted workspace header: the console clears it and re-reads
        // `/api/me` without the header (`app.rs::run_boot`), mirroring the game's stale-tenant
        // rule. `400 active_tenant_required` keeps its Server classification for multi-workspace
        // callers (the picker is the normal answer there).
        400 if problem.kind.as_deref() == Some("active_tenant_invalid") => ApiError::Invalid {
            detail,
            errors: problem.errors,
        },
        401 => {
            notify_unauthorized();
            ApiError::Unauthenticated
        }
        403 => {
            // The problem's `type` is the machine code the contract names
            // (`tool_effect_forbidden`, …). The console shows it beside the server's sentence;
            // the detail is unchanged, so an assertion on the text still reads the sentence.
            let detail = match problem.kind.as_deref() {
                Some(kind) if !detail.ends_with(kind) => format!("{detail} [{kind}]"),
                _ => detail,
            };
            ApiError::Forbidden(detail)
        }
        404 => ApiError::NotFound(detail),
        409 => {
            // The machine code (`accountable_exists`, `position_vacant`, …) travels with the
            // sentence so a form can assert the server's code, not a client paraphrase.
            let detail = match problem.kind.as_deref() {
                Some(kind) if !detail.ends_with(kind) => format!("{detail} [{kind}]"),
                _ => detail,
            };
            ApiError::Conflict(detail)
        }
        412 => ApiError::Precondition {
            detail,
            current: problem.current,
        },
        422 => ApiError::Invalid {
            detail,
            errors: problem.errors,
        },
        _ => ApiError::Server {
            status,
            detail,
            request_id: problem.request_id,
            kind: problem.kind,
        },
    }
}

thread_local! {
    /// The session's global 401 handler, installed by the shell after boot.
    static UNAUTHORIZED_HANDLER: RefCell<Option<Rc<dyn Fn()>>> = RefCell::new(None);
}

/// The single-flight refresh state a 401 starts. Every waiting stream observes the generation
/// move when the recovery settles and reconnects with the renewed token, or stops when the
/// recovery ends without one (the refresh was refused, or the browser is navigating to sign-in).
#[derive(Default)]
struct RecoveryState {
    running: bool,
    generation: u64,
    token: Option<String>,
}

thread_local! {
    static RECOVERY: RefCell<RecoveryState> = RefCell::new(RecoveryState::default());
    static RECOVERY_WAKERS: RefCell<Vec<Waker>> = const { RefCell::new(Vec::new()) };
}

/// The current recovery generation: a stream captures it before reporting a 401 so it waits for
/// the recovery that 401 starts rather than one that already finished.
pub fn recovery_generation() -> u64 {
    RECOVERY.with(|cell| cell.borrow().generation)
}

/// Mark the single 401 recovery as in flight; called by the installed handler when it wins the slot.
pub fn recovery_started() {
    RECOVERY.with(|cell| cell.borrow_mut().running = true);
}

/// Complete the in-flight recovery with a fresh access token and wake every waiting stream.
pub fn recovery_renewed(token: &str) {
    let wakers = RECOVERY.with(|cell| {
        let mut state = cell.borrow_mut();
        state.running = false;
        state.generation = state.generation.wrapping_add(1);
        state.token = Some(token.to_owned());
        RECOVERY_WAKERS.with(|slot| std::mem::take(&mut *slot.borrow_mut()))
    });
    for waker in wakers {
        waker.wake();
    }
}

/// Complete the in-flight recovery without a token (the session ended or the browser navigates away).
pub fn recovery_ended() {
    let wakers = RECOVERY.with(|cell| {
        let mut state = cell.borrow_mut();
        state.running = false;
        state.generation = state.generation.wrapping_add(1);
        state.token = None;
        RECOVERY_WAKERS.with(|slot| std::mem::take(&mut *slot.borrow_mut()))
    });
    for waker in wakers {
        waker.wake();
    }
}

/// Wait for the recovery started after generation `since` to settle: `Some(token)` when it renewed
/// the session, `None` when it ended without a token or never started.
pub async fn wait_for_recovery(since: u64) -> Option<String> {
    RecoveryWait { since }.await
}

struct RecoveryWait {
    since: u64,
}

impl Future for RecoveryWait {
    type Output = Option<String>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<String>> {
        RECOVERY.with(|cell| {
            let state = cell.borrow();
            if state.generation != self.since {
                return Poll::Ready(state.token.clone());
            }
            if state.running {
                drop(state);
                RECOVERY_WAKERS.with(|slot| slot.borrow_mut().push(cx.waker().clone()));
                Poll::Pending
            } else {
                Poll::Ready(None)
            }
        })
    }
}

/// Report a 401 from outside the `Client` path (the SSE stream), invoking the shell's handler.
pub fn report_unauthorized() {
    notify_unauthorized();
}

/// Install the process-wide handler a 401 from any API call invokes (refresh or re-auth).
/// Called once by the shell after a successful boot; the boot's own 401 renders `SignIn`.
pub fn on_unauthorized(handler: impl Fn() + 'static) {
    UNAUTHORIZED_HANDLER.with(|slot| *slot.borrow_mut() = Some(Rc::new(handler)));
}

fn notify_unauthorized() {
    let handler = UNAUTHORIZED_HANDLER.with(|slot| slot.borrow().clone());
    if let Some(handler) = handler {
        handler();
    }
}

fn parse_json(text: &str) -> Result<Value, ApiError> {
    serde_json::from_str(text).map_err(|error| ApiError::schema("response", error.to_string()))
}

fn js(value: JsValue) -> ApiError {
    ApiError::Network(value.as_string().unwrap_or_else(|| format!("{value:?}")))
}
