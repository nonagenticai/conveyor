//! The inference ledger: one `inference_call` row per served request.
//!
//! The row is the audit trail the internal reads aggregate over, so its shape is contract, not
//! implementation. Two fields are easy to get subtly wrong and both are pinned by the oracle:
//!
//! * `request_sha256` is **not** a hash of the request body. It is the hash of a curated
//!   fingerprint (`request_fingerprint` in the reference) under canonical JSON — sorted keys,
//!   compact separators, UTF-8. `serde_json`'s default map is ordered, so the canonical form falls
//!   out of `to_string` and matches Python's `json.dumps(..., sort_keys=True, separators=(",",":"))`.
//! * the two penalties enter the fingerprint **only when set**. Adding them as nulls would change
//!   the hash for every request that never set them.
//!
//! `contract/golden/ledger_*.json` holds the oracle's own rows for the same requests; the tests
//! compare field for field rather than trusting this comment.

use serde_json::{Map, Value};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::contract::schemas::{ChatCompletionRequest, ChatCompletionResponse};
use crate::provider::UpstreamBodies;
use crate::routing::requested_identifier;

/// What the handler knows about the caller and the request, beyond the body itself.
#[derive(Debug, Clone, Default)]
pub struct CallContext {
    /// The EFFECTIVE tenant (after `X-Effective-Tenant-Id` resolution), not the raw caller.
    pub tenant_id: Option<String>,
    pub license_id: Option<String>,
    /// The vouched subject that delegated this call to another tenant; `None` otherwise. Rides
    /// the cost event only — the reference's ledger table has no such column.
    pub delegated_by: Option<String>,
    pub correlation_id: Option<String>,
    pub worker_name: Option<String>,
    /// The caller-asserted `X-App-Id`. Used for the bounded `caller` metric label through
    /// `metrics::caller_label`; never placed on a series raw.
    pub app_id: Option<String>,
    /// The caller's stage label (`X-Stage`). Carried by the cost event; the ledger has no column.
    pub stage: Option<String>,
    pub trace_id: Option<String>,
    pub card_id: Option<String>,
    pub project_id: Option<String>,
    /// Who acted. The caller's `X-Actor-Id` when it is a UUID, else `SERVICE_ACTOR_ID` — a
    /// service call has no human behind it, so the acting principal is the calling service
    /// (the estate convention the billing attribution rule is written against). Absent when
    /// neither exists, never invented.
    pub actor_id: Option<String>,
    pub parent_execution_id: Option<String>,
    /// Written by the policy slice; `None` when no policy routed the request.
    pub policy_version: Option<i32>,
    pub llm_setup: Option<i16>,
    pub hop_index: Option<i16>,
    pub hop_reason: Option<String>,
    pub key_owner: Option<String>,
    /// The tenant provider credential that served a BYO hop, as a UUID string when known.
    pub credential_id: Option<String>,
    /// One UUIDv7 per policy-routed request, stable across its attempts (cost-event usage_extra).
    pub chain_id: Option<String>,
    /// The deterministic tier hint (`tier-small` | `tier-medium` | `tier-high`) and the rule that
    /// fired, computed in the handler before dispatch. Shadow-only signal: `None` when
    /// `INFERENCE_ROUTER_ROUTE_HINT` is off, and never read by routing.
    pub route_hint: Option<String>,
    pub route_hint_reason: Option<String>,
    /// `X-Capture: full` from an `X-App-Id` on `INFERENCE_CAPTURE_ALLOWED_CALLERS`. A streamed
    /// request never captures, whatever this says (the reference forces it false on that path).
    pub capture_full: bool,
}

/// One row's values, already shaped for the INSERT.
#[derive(Debug, Clone)]
pub struct LedgerRow {
    pub tenant_id: Option<Uuid>,
    pub correlation_id: Option<String>,
    pub caller_worker: Option<String>,
    pub requested_model: String,
    pub served_provider: Option<String>,
    pub served_model: Option<String>,
    pub served_model_root: Option<String>,
    pub temperature: f64,
    pub seed: Option<i64>,
    pub max_tokens: Option<i32>,
    /// Provider-reported prompt token count from the response/terminal usage; NULL when the call
    /// never produced usage (refused, or a stream that never reached its usage chunk).
    pub prompt_tokens: Option<i32>,
    pub completion_tokens: Option<i32>,
    /// Time to the first relayed chunk; null for a buffered call, which has no first token.
    pub ttft_ms: Option<i32>,
    /// Number of tool definitions the request declared (`0` when none).
    pub tool_count: Option<i32>,
    pub repetition_penalty: Option<f64>,
    pub frequency_penalty: Option<f64>,
    pub finish_reason: Option<String>,
    pub licence_id: Option<String>,
    pub licence_source: Option<&'static str>,
    pub request_sha256: String,
    pub response_sha256: Option<String>,
    pub latency_ms: i64,
    pub status: String,
    pub request_text_sha256: Option<String>,
    /// The captured request/response, and the verbatim wire bytes, written only for a
    /// non-streamed call whose caller opted in (`X-Capture: full`) and is allowlisted.
    pub request_json: Option<Value>,
    pub response_json: Option<Value>,
    pub request_text: Option<String>,
    pub response_text: Option<String>,
    pub traffic_source: &'static str,
    pub trace_id: Option<Uuid>,
    pub card_id: Option<String>,
    pub project_id: Option<Uuid>,
    pub parent_execution_id: Option<String>,
    /// `true` for a streamed call; the text columns are always null then.
    pub streamed: bool,
    /// `completed`, `client_disconnect`, `upstream_error` or `timeout`; `None` for a
    /// non-streaming row and for a stream that never opened.
    pub stream_status: Option<&'static str>,
    pub response_json_valid: Option<bool>,
    pub policy_version: Option<i32>,
    pub llm_setup: Option<i16>,
    pub hop_index: Option<i16>,
    pub hop_reason: Option<String>,
    pub key_owner: Option<String>,
    pub credential_id: Option<Uuid>,
    /// The caller-asserted `X-App-Id`, persisted for per-app usage attribution.
    pub app_id: Option<String>,
    /// The shadow route hint copied from `CallContext`; NULL in off mode.
    pub route_hint: Option<String>,
    pub route_hint_reason: Option<String>,
}

/// Parse an optional uuid the way the reference does: an unparseable value is absent, not an
/// error. A ledger write must never fail a customer's inference.
fn uuid_of(value: Option<&str>) -> Option<Uuid> {
    value.and_then(|raw| Uuid::parse_str(raw.trim()).ok())
}

/// Canonical JSON: sorted keys (serde_json's map is ordered) and compact separators.
pub(crate) fn canonical_json(value: &Value) -> String {
    serde_json::to_string(value).expect("a JSON value always serialises")
}

pub(crate) fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

/// The part of a request that determines what the model samples (`request_fingerprint`).
pub fn request_fingerprint(request: &ChatCompletionRequest) -> Value {
    let messages: Vec<Value> = request
        .messages
        .iter()
        .map(|message| {
            // Pydantic's `exclude_none=True`: absent fields are omitted, not nulled.
            let mut object = Map::new();
            object.insert("content".to_owned(), message.content.clone());
            if let Some(reasoning) = &message.reasoning_content {
                object.insert(
                    "reasoning_content".to_owned(),
                    Value::String(reasoning.clone()),
                );
            }
            object.insert(
                "role".to_owned(),
                serde_json::to_value(message.role).expect("a role serialises"),
            );
            if let Some(tool_call_id) = &message.tool_call_id {
                object.insert(
                    "tool_call_id".to_owned(),
                    Value::String(tool_call_id.clone()),
                );
            }
            if let Some(tool_calls) = &message.tool_calls {
                object.insert(
                    "tool_calls".to_owned(),
                    serde_json::to_value(tool_calls).expect("tool calls serialise"),
                );
            }
            Value::Object(object)
        })
        .collect();

    let mut fingerprint = Map::new();
    fingerprint.insert("messages".to_owned(), Value::Array(messages));
    fingerprint.insert("temperature".to_owned(), number(request.temperature));
    fingerprint.insert("seed".to_owned(), optional_number(request.seed));
    fingerprint.insert("max_tokens".to_owned(), optional_number(request.max_tokens));
    fingerprint.insert(
        "response_format".to_owned(),
        match &request.response_format {
            Some(format) => serde_json::to_value(format).expect("a response format serialises"),
            None => Value::Null,
        },
    );
    fingerprint.insert(
        "tools".to_owned(),
        match &request.tools {
            Some(tools) => serde_json::to_value(tools).expect("tools serialise"),
            None => Value::Null,
        },
    );
    fingerprint.insert("tool_choice".to_owned(), request.tool_choice.clone());
    fingerprint.insert(
        "enable_reasoning".to_owned(),
        Value::Bool(request.enable_reasoning),
    );
    // ONLY when set — see the module comment.
    if let Some(value) = request.repetition_penalty {
        fingerprint.insert("repetition_penalty".to_owned(), number(value));
    }
    if let Some(value) = request.frequency_penalty {
        fingerprint.insert("frequency_penalty".to_owned(), number(value));
    }
    Value::Object(fingerprint)
}

/// The generated output of a response, minus per-call noise (`response_fingerprint`).
pub fn response_fingerprint(response: &ChatCompletionResponse) -> Value {
    let choices: Vec<Value> = response
        .choices
        .iter()
        .map(|choice| {
            let mut object = Map::new();
            object.insert("index".to_owned(), Value::from(choice.index));
            object.insert("content".to_owned(), choice.message.content.clone());
            object.insert(
                "reasoning_content".to_owned(),
                match &choice.message.reasoning_content {
                    Some(value) => Value::String(value.clone()),
                    None => Value::Null,
                },
            );
            object.insert(
                "finish_reason".to_owned(),
                Value::String(choice.finish_reason.clone()),
            );
            object.insert(
                "tool_calls".to_owned(),
                match &choice.message.tool_calls {
                    Some(calls) => serde_json::to_value(calls).expect("tool calls serialise"),
                    None => Value::Null,
                },
            );
            Value::Object(object)
        })
        .collect();
    Value::Array(choices)
}

fn number<T: Into<f64>>(value: T) -> Value {
    serde_json::Number::from_f64(value.into())
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

fn optional_number<T: Into<i64>>(value: Option<T>) -> Value {
    match value {
        Some(value) => Value::from(value.into()),
        None => Value::Null,
    }
}

pub fn request_sha256(request: &ChatCompletionRequest) -> String {
    sha256_hex(&canonical_json(&request_fingerprint(request)))
}

/// The captured request body: the fingerprint plus the model, exactly as the reference stores it
/// (`canonical_json({"model": request.model, **fingerprint})`). The capture read recomputes
/// `request_sha256` over this value minus `model`, so the two cannot drift.
pub fn captured_request_json(request: &ChatCompletionRequest) -> Value {
    let mut value = request_fingerprint(request);
    if let Value::Object(object) = &mut value {
        object.insert("model".to_owned(), Value::String(request.model.clone()));
    }
    value
}

pub fn response_sha256(response: &ChatCompletionResponse) -> String {
    sha256_hex(&canonical_json(&response_fingerprint(response)))
}

/// `json_valid`: does choice 0's content parse as strict JSON? `None` when there is no text.
///
/// Strict means `NaN`/`Infinity` are refused (serde_json refuses them by default, as the
/// reference's `parse_constant` hook does). Past the parser's recursion limit the answer is
/// unknown rather than false, matching the reference's `RecursionError` branch.
pub fn response_json_valid(response: &ChatCompletionResponse) -> Option<bool> {
    let content = response
        .choices
        .first()
        .and_then(|choice| choice.message.content.as_str())?;
    match serde_json::from_str::<Value>(content) {
        Ok(_) => Some(true),
        Err(error) if error.to_string().contains("recursion limit") => None,
        Err(_) => Some(false),
    }
}

/// The columns carry a `>= 0` check; an upstream that reports nonsense must not lose the row.
fn non_negative(value: Option<i32>) -> Option<i32> {
    value.filter(|value| *value >= 0)
}

impl LedgerRow {
    /// Build the row for a SERVED request.
    pub fn served(
        context: &CallContext,
        request: &ChatCompletionRequest,
        response: &ChatCompletionResponse,
        bodies: Option<&UpstreamBodies>,
        latency_ms: i64,
    ) -> Self {
        let request_text = bodies.map(|bodies| bodies.request_text.as_str());
        let capture = context.capture_full;
        Self {
            tenant_id: uuid_of(context.tenant_id.as_deref()),
            correlation_id: context.correlation_id.clone(),
            caller_worker: context.worker_name.clone(),
            requested_model: requested_identifier(&request.model),
            served_provider: response.served_provider.clone(),
            served_model: response.served_model.clone(),
            served_model_root: response.served_model_root.clone(),
            temperature: request.temperature,
            seed: request.seed,
            max_tokens: request.max_tokens.map(|value| value as i32),
            prompt_tokens: i32::try_from(response.usage.prompt_tokens).ok(),
            completion_tokens: non_negative(i32::try_from(response.usage.completion_tokens).ok()),
            ttft_ms: None,
            tool_count: Some(request.tools.as_ref().map_or(0, Vec::len) as i32),
            repetition_penalty: request.repetition_penalty,
            frequency_penalty: request.frequency_penalty,
            finish_reason: response.choices.first().map(|c| c.finish_reason.clone()),
            licence_id: context.license_id.clone(),
            // A source with no id would claim the licence came from somewhere when none is known.
            licence_source: context.license_id.as_ref().map(|_| "header"),
            request_sha256: request_sha256(request),
            response_sha256: Some(response_sha256(response)),
            latency_ms,
            status: "ok".to_owned(),
            request_text_sha256: request_text.map(sha256_hex),
            request_json: capture.then(|| captured_request_json(request)),
            response_json: capture
                .then(|| serde_json::to_value(response).expect("a response serialises")),
            request_text: if capture {
                bodies.map(|bodies| bodies.request_text.clone())
            } else {
                None
            },
            response_text: if capture {
                bodies.map(|bodies| bodies.response_text.clone())
            } else {
                None
            },
            traffic_source: "live",
            trace_id: uuid_of(context.trace_id.as_deref()),
            card_id: context.card_id.clone(),
            project_id: uuid_of(context.project_id.as_deref()),
            parent_execution_id: context.parent_execution_id.clone(),
            streamed: false,
            stream_status: None,
            response_json_valid: response_json_valid(response),
            policy_version: context.policy_version,
            llm_setup: context.llm_setup,
            hop_index: context.hop_index,
            hop_reason: context.hop_reason.clone(),
            key_owner: context.key_owner.clone(),
            credential_id: uuid_of(context.credential_id.as_deref()),
            app_id: context.app_id.clone(),
            route_hint: context.route_hint.clone(),
            route_hint_reason: context.route_hint_reason.clone(),
        }
    }

    /// Build the row for a request that REACHED a provider and was then refused.
    ///
    /// The reference records the call it paid for. Measured from the contract oracle
    /// (2026-11-15): the second-blank refusal lands a row with `status = '502'`, the request's
    /// own facts, and NO response columns — no hash, no body, no `response_json_valid`. A
    /// refusal taken BEFORE dispatch (policy, budget, auth, validation) has no attempt and writes
    /// no row at all, which is why the caller gates this on a non-empty attempt list.
    pub fn refused(
        context: &CallContext,
        request: &ChatCompletionRequest,
        status: &str,
        latency_ms: i64,
    ) -> Self {
        Self {
            tenant_id: uuid_of(context.tenant_id.as_deref()),
            correlation_id: context.correlation_id.clone(),
            caller_worker: context.worker_name.clone(),
            requested_model: requested_identifier(&request.model),
            served_provider: None,
            served_model: None,
            served_model_root: None,
            temperature: request.temperature,
            seed: request.seed,
            max_tokens: request.max_tokens.map(|value| value as i32),
            prompt_tokens: None,
            completion_tokens: None,
            ttft_ms: None,
            tool_count: Some(request.tools.as_ref().map_or(0, Vec::len) as i32),
            repetition_penalty: request.repetition_penalty,
            frequency_penalty: request.frequency_penalty,
            finish_reason: None,
            licence_id: context.license_id.clone(),
            licence_source: context.license_id.as_ref().map(|_| "header"),
            request_sha256: request_sha256(request),
            response_sha256: None,
            latency_ms,
            status: status.to_owned(),
            // The reference writes neither the body hash nor the text on a refused row, even
            // when the attempts carried the upstream bytes (measured: the blank capture's row).
            request_text_sha256: None,
            request_json: None,
            response_json: None,
            request_text: None,
            response_text: None,
            traffic_source: "live",
            trace_id: uuid_of(context.trace_id.as_deref()),
            card_id: context.card_id.clone(),
            project_id: uuid_of(context.project_id.as_deref()),
            parent_execution_id: context.parent_execution_id.clone(),
            streamed: false,
            stream_status: None,
            response_json_valid: None,
            policy_version: context.policy_version,
            llm_setup: context.llm_setup,
            hop_index: context.hop_index,
            hop_reason: context.hop_reason.clone(),
            key_owner: context.key_owner.clone(),
            credential_id: uuid_of(context.credential_id.as_deref()),
            app_id: context.app_id.clone(),
            route_hint: context.route_hint.clone(),
            route_hint_reason: context.route_hint_reason.clone(),
        }
    }

    /// Build the row for a STREAMED request from what the in-memory capture accumulated.
    ///
    /// A streamed row never stores text, whatever the caller asked for: the reference forces
    /// `capture_full = false` on this path, and the hashes are the evidence instead.
    pub fn streamed(
        context: &CallContext,
        request: &ChatCompletionRequest,
        stream: StreamRow<'_>,
        latency_ms: i64,
    ) -> Self {
        Self {
            tenant_id: uuid_of(context.tenant_id.as_deref()),
            correlation_id: context.correlation_id.clone(),
            caller_worker: context.worker_name.clone(),
            requested_model: requested_identifier(&request.model),
            served_provider: stream.served_provider.map(str::to_owned),
            served_model: stream.served_model.map(str::to_owned),
            served_model_root: None,
            temperature: request.temperature,
            seed: request.seed,
            max_tokens: request.max_tokens.map(|value| value as i32),
            prompt_tokens: stream.prompt_tokens,
            completion_tokens: non_negative(stream.completion_tokens),
            ttft_ms: non_negative(stream.ttft_ms),
            tool_count: Some(request.tools.as_ref().map_or(0, Vec::len) as i32),
            repetition_penalty: request.repetition_penalty,
            frequency_penalty: request.frequency_penalty,
            finish_reason: stream.finish_reason.map(str::to_owned),
            licence_id: context.license_id.clone(),
            licence_source: context.license_id.as_ref().map(|_| "header"),
            request_sha256: request_sha256(request),
            response_sha256: stream.response_sha256.map(str::to_owned),
            latency_ms,
            status: stream.status.clone(),
            request_text_sha256: None,
            request_json: None,
            response_json: None,
            request_text: None,
            response_text: None,
            traffic_source: "live",
            trace_id: uuid_of(context.trace_id.as_deref()),
            card_id: context.card_id.clone(),
            project_id: uuid_of(context.project_id.as_deref()),
            parent_execution_id: context.parent_execution_id.clone(),
            streamed: true,
            stream_status: stream.stream_status,
            response_json_valid: stream.response_json_valid,
            policy_version: context.policy_version,
            llm_setup: context.llm_setup,
            hop_index: context.hop_index,
            hop_reason: context.hop_reason.clone(),
            key_owner: context.key_owner.clone(),
            credential_id: uuid_of(context.credential_id.as_deref()),
            app_id: context.app_id.clone(),
            route_hint: context.route_hint.clone(),
            route_hint_reason: context.route_hint_reason.clone(),
        }
    }
}

/// What the stream capture hands the ledger at the end of a streamed call.
#[derive(Debug, Clone)]
pub struct StreamRow<'a> {
    pub served_provider: Option<&'a str>,
    pub served_model: Option<&'a str>,
    pub finish_reason: Option<&'a str>,
    pub response_sha256: Option<&'a str>,
    pub response_json_valid: Option<bool>,
    /// The terminal usage chunk's prompt tokens, when the stream carried one.
    pub prompt_tokens: Option<i32>,
    pub completion_tokens: Option<i32>,
    pub ttft_ms: Option<i32>,
    /// `ok` when the stream completed, `error` for every other ending; a stream that never
    /// opened carries its HTTP code instead.
    pub status: String,
    pub stream_status: Option<&'static str>,
}

/// Insert one row. Idempotent on `request_id`; a duplicate is not an error.
///
/// The caller logs and counts failures; this never propagates one to the response.
pub async fn insert(pool: &PgPool, row: &LedgerRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO inference_call (
            tenant_id, correlation_id, caller_worker, requested_model,
            served_provider, served_model, served_model_root,
            temperature, seed, max_tokens, repetition_penalty, frequency_penalty, finish_reason,
            licence_id, licence_source, request_sha256, response_sha256, latency_ms, status,
            request_text_sha256, traffic_source,
            trace_id, card_id, project_id, parent_execution_id,
            streamed, stream_status, response_json_valid,
            policy_version, llm_setup, hop_index, hop_reason, key_owner,
            app_id, route_hint, route_hint_reason,
            request_json, response_json, request_text, response_text, credential_id,
            prompt_tokens, tool_count, completion_tokens, ttft_ms
         ) VALUES (
            $1, $2, $3, $4,
            $5, $6, $7,
            $8, $9, $10, $11, $12, $13,
            $14, $15, $16, $17, $18, $19,
            $20, $21,
            $22, $23, $24, $25,
            $26, $27, $28,
            $29, $30, $31, $32, $33,
            $34, $35, $36,
            $37, $38, $39, $40, $41,
            $42, $43, $44, $45
         )
         ON CONFLICT (request_id) WHERE request_id IS NOT NULL DO NOTHING",
    )
    .bind(row.tenant_id)
    .bind(&row.correlation_id)
    .bind(&row.caller_worker)
    .bind(&row.requested_model)
    .bind(&row.served_provider)
    .bind(&row.served_model)
    .bind(&row.served_model_root)
    .bind(row.temperature)
    .bind(row.seed)
    .bind(row.max_tokens)
    .bind(row.repetition_penalty)
    .bind(row.frequency_penalty)
    .bind(&row.finish_reason)
    .bind(&row.licence_id)
    .bind(row.licence_source)
    .bind(&row.request_sha256)
    .bind(&row.response_sha256)
    .bind(row.latency_ms)
    .bind(row.status.clone())
    .bind(&row.request_text_sha256)
    .bind(row.traffic_source)
    .bind(row.trace_id)
    .bind(&row.card_id)
    .bind(row.project_id)
    .bind(&row.parent_execution_id)
    .bind(row.streamed)
    .bind(row.stream_status)
    .bind(row.response_json_valid)
    .bind(row.policy_version)
    .bind(row.llm_setup)
    .bind(row.hop_index)
    .bind(&row.hop_reason)
    .bind(&row.key_owner)
    .bind(&row.app_id)
    .bind(&row.route_hint)
    .bind(&row.route_hint_reason)
    .bind(&row.request_json)
    .bind(&row.response_json)
    .bind(&row.request_text)
    .bind(&row.response_text)
    .bind(row.credential_id)
    .bind(row.prompt_tokens)
    .bind(row.tool_count)
    .bind(row.completion_tokens)
    .bind(row.ttft_ms)
    .execute(pool)
    .await
    .map(|_| ())
}

/// One Laya shadow observation shaped for `inference_laya_shadow` (migration 0023).
///
/// The identity is `(tenant_id, request_sha256, rubric_version, prompt_version, laya_model)`, so
/// two tenants with the same request body never overwrite each other and a new rubric/model
/// version appends history. A row is written by a detached task; nothing reads it on the request
/// path. `laya_error` carries either a call failure or a legacy threshold-abstain reason while
/// `laya_answer` keeps the probabilities for offline sweeps.
#[derive(Debug, Clone, Default)]
pub struct ShadowRow {
    /// The ledger's canonical request fingerprint — the join key to `inference_call`.
    pub request_sha256: String,
    /// Effective tenant; unattributed requests use the nil UUID, never NULL.
    pub tenant_id: Uuid,
    pub traffic_class: String,
    pub route_hint: Option<String>,
    pub route_hint_reason: Option<String>,
    pub rubric_version: String,
    pub prompt_version: String,
    pub laya_model: String,
    /// Full projected answer (both binary questions and metadata), when Laya answered.
    pub laya_answer: Option<Value>,
    pub laya_probabilities: Option<Value>,
    pub small_safe_choice: Option<String>,
    pub small_safe_probability: Option<f64>,
    pub small_safe_margin: Option<f64>,
    pub corroborating_choice: Option<String>,
    pub corroborating_probability: Option<f64>,
    pub corroborating_margin: Option<f64>,
    pub laya_confidence: Option<f64>,
    pub laya_latency_ms: i32,
    pub laya_error: Option<String>,
    pub called_laya: bool,
    pub skip_reason: Option<String>,
    pub tool_count: i32,
    pub tool_names: Option<Value>,
    pub prompt_tokens_estimate: Option<i32>,
    pub streamed: bool,
    pub endpoint: Option<String>,
    pub state_text: Option<String>,
    pub state_chars: Option<i32>,
    pub state_tokens: Option<i32>,
    pub state_tokens_dropped: Option<i32>,
    pub state_tokens_router_dropped: Option<i32>,
    pub truncated: bool,
}

/// Insert one shadow row. Same tenant + fingerprint + rubric/prompt/model version updates in place;
/// any version change inserts a new history row. A write failure is logged by the caller, never
/// surfaced.
pub async fn insert_shadow(pool: &PgPool, row: &ShadowRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO inference_laya_shadow (
            request_sha256, tenant_id, traffic_class, route_hint, route_hint_reason,
            rubric_version, prompt_version, laya_model, laya_answer, laya_probabilities,
            small_safe_choice, small_safe_probability, small_safe_margin,
            corroborating_choice, corroborating_probability, corroborating_margin,
            laya_confidence, laya_latency_ms, laya_error, called_laya, skip_reason,
            tool_count, tool_names, prompt_tokens_estimate, streamed, endpoint,
            state_text, state_chars, state_tokens, state_tokens_dropped,
            state_tokens_router_dropped, truncated
         ) VALUES (
            $1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,
            $22,$23,$24,$25,$26,$27,$28,$29,$30,$31,$32
         )
         ON CONFLICT (tenant_id, request_sha256, rubric_version, prompt_version, laya_model)
         DO UPDATE SET
            created_at = now(),
            traffic_class = EXCLUDED.traffic_class,
            route_hint = EXCLUDED.route_hint,
            route_hint_reason = EXCLUDED.route_hint_reason,
            laya_answer = EXCLUDED.laya_answer,
            laya_probabilities = EXCLUDED.laya_probabilities,
            small_safe_choice = EXCLUDED.small_safe_choice,
            small_safe_probability = EXCLUDED.small_safe_probability,
            small_safe_margin = EXCLUDED.small_safe_margin,
            corroborating_choice = EXCLUDED.corroborating_choice,
            corroborating_probability = EXCLUDED.corroborating_probability,
            corroborating_margin = EXCLUDED.corroborating_margin,
            laya_confidence = EXCLUDED.laya_confidence,
            laya_latency_ms = EXCLUDED.laya_latency_ms,
            laya_error = EXCLUDED.laya_error,
            called_laya = EXCLUDED.called_laya,
            skip_reason = EXCLUDED.skip_reason,
            tool_count = EXCLUDED.tool_count,
            tool_names = EXCLUDED.tool_names,
            prompt_tokens_estimate = EXCLUDED.prompt_tokens_estimate,
            streamed = EXCLUDED.streamed,
            endpoint = EXCLUDED.endpoint,
            state_text = EXCLUDED.state_text,
            state_chars = EXCLUDED.state_chars,
            state_tokens = EXCLUDED.state_tokens,
            state_tokens_dropped = EXCLUDED.state_tokens_dropped,
            state_tokens_router_dropped = EXCLUDED.state_tokens_router_dropped,
            truncated = EXCLUDED.truncated",
    )
    .bind(&row.request_sha256)
    .bind(row.tenant_id)
    .bind(&row.traffic_class)
    .bind(&row.route_hint)
    .bind(&row.route_hint_reason)
    .bind(&row.rubric_version)
    .bind(&row.prompt_version)
    .bind(&row.laya_model)
    .bind(&row.laya_answer)
    .bind(&row.laya_probabilities)
    .bind(&row.small_safe_choice)
    .bind(row.small_safe_probability)
    .bind(row.small_safe_margin)
    .bind(&row.corroborating_choice)
    .bind(row.corroborating_probability)
    .bind(row.corroborating_margin)
    .bind(row.laya_confidence)
    .bind(row.laya_latency_ms)
    .bind(&row.laya_error)
    .bind(row.called_laya)
    .bind(&row.skip_reason)
    .bind(row.tool_count)
    .bind(&row.tool_names)
    .bind(row.prompt_tokens_estimate)
    .bind(row.streamed)
    .bind(&row.endpoint)
    .bind(&row.state_text)
    .bind(row.state_chars)
    .bind(row.state_tokens)
    .bind(row.state_tokens_dropped)
    .bind(row.state_tokens_router_dropped)
    .bind(row.truncated)
    .execute(pool)
    .await
    .map(|_| ())
}

/// One evaluated Laya gate decision shaped for `inference_laya_decision` (migration 0028).
///
/// Stores the bounded decision reason, the classifier scores when the classifier ran, the model
/// the caller requested and the delay the gate added. Never carries request text.
#[derive(Debug, Clone, Default)]
pub struct DecisionRow {
    pub tenant_id: Uuid,
    pub request_sha256: String,
    pub traffic_class: String,
    pub policy_version: i64,
    pub mode: String,
    pub route_small: bool,
    pub reason: String,
    pub requested_model: String,
    pub added_delay_ms: i32,
    pub scores: Option<Value>,
}

/// Insert one evaluated gate decision. The caller logs a failure; it never fails the request.
pub async fn insert_decision(pool: &PgPool, row: &DecisionRow) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO inference_laya_decision (
            tenant_id, request_sha256, traffic_class, policy_version, mode,
            route_small, reason, requested_model, added_delay_ms, scores
         ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
    )
    .bind(row.tenant_id)
    .bind(&row.request_sha256)
    .bind(&row.traffic_class)
    .bind(row.policy_version)
    .bind(&row.mode)
    .bind(row.route_small)
    .bind(&row.reason)
    .bind(&row.requested_model)
    .bind(row.added_delay_ms)
    .bind(&row.scores)
    .execute(pool)
    .await
    .map(|_| ())
}

/// Delete shadow and quality rows older than `retention_days`; policy history is kept. Returns
/// `(shadow_deleted, quality_deleted)` and records the purge counters.
pub async fn purge_laya_retention(
    pool: &PgPool,
    retention_days: u32,
) -> Result<(u64, u64), sqlx::Error> {
    let days = i32::try_from(retention_days).unwrap_or(i32::MAX);
    let (shadow, quality): (i64, i64) = sqlx::query_as(
        "WITH deleted_shadow AS (
            DELETE FROM inference_laya_shadow
             WHERE created_at < now() - make_interval(days => $1)
             RETURNING 1
         ), deleted_quality AS (
            DELETE FROM inference_quality_sample
             WHERE created_at < now() - make_interval(days => $1)
             RETURNING 1
         )
         SELECT (SELECT count(*) FROM deleted_shadow),
                (SELECT count(*) FROM deleted_quality)",
    )
    .bind(days)
    .fetch_one(pool)
    .await?;
    let shadow = u64::try_from(shadow).unwrap_or(0);
    let quality = u64::try_from(quality).unwrap_or(0);
    crate::metrics::record_laya_purged("shadow", shadow);
    crate::metrics::record_laya_purged("quality", quality);
    Ok((shadow, quality))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract::schemas::{ChatMessage, Role};
    use serde_json::json;

    fn request() -> ChatCompletionRequest {
        ChatCompletionRequest {
            enable_reasoning: false,
            frequency_penalty: None,
            presence_penalty: None,
            stop: None,
            parallel_tool_calls: None,
            chat_template_kwargs: None,
            top_p: None,
            max_tokens: Some(8),
            messages: vec![ChatMessage {
                content: json!("attributed"),
                reasoning_content: None,
                role: Role::User,
                tool_call_id: None,
                tool_calls: None,
            }],
            model: "stub-model".to_owned(),
            repetition_penalty: None,
            response_format: None,
            seed: None,
            stream: false,
            temperature: 0.1,
            tool_choice: Value::Null,
            tools: None,
            reasoning_effort: None,
        }
    }

    #[test]
    fn the_fingerprint_is_canonical_and_omits_null_messages_fields() {
        let value = request_fingerprint(&request());
        let text = canonical_json(&value);
        // Sorted keys, compact separators, and nulls for the fields the reference always keeps.
        assert!(text.starts_with(r#"{"enable_reasoning":false,"max_tokens":8,"messages":[{"#));
        assert!(text.contains(r#"{"content":"attributed","role":"user"}"#));
        assert!(text.contains(r#""response_format":null"#));
        assert!(text.contains(r#""tool_choice":null"#));
        // The penalties are ABSENT, not null.
        assert!(!text.contains("repetition_penalty"));
        assert!(!text.contains("frequency_penalty"));
    }

    #[test]
    fn the_fingerprint_hash_matches_the_oracle() {
        // `contract/golden/ledger_completion_attributed.json`, captured from the pinned image.
        assert_eq!(
            request_sha256(&request()),
            "86e40348206a3f554dd6bf74ed35eef822db7ffe9e84f731b33da1dfd6f45813"
        );
    }

    fn response() -> ChatCompletionResponse {
        serde_json::from_value(json!({
            "id": "chatcmpl-test",
            "model": "stub-model",
            "choices": [{"index": 0,
                "message": {"role": "assistant", "content": "stub completion"},
                "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .expect("a response")
    }

    fn bodies() -> UpstreamBodies {
        UpstreamBodies {
            request_text: r#"{"sent":true}"#.to_owned(),
            response_text: r#"{"received":true}"#.to_owned(),
        }
    }

    #[test]
    fn a_captured_row_stores_the_bodies_and_the_wire_bytes() {
        let context = CallContext {
            capture_full: true,
            ..CallContext::default()
        };
        let row = LedgerRow::served(&context, &request(), &response(), Some(&bodies()), 5);

        let stored = row.request_json.clone().expect("request_json");
        assert_eq!(stored["model"], json!("stub-model"));
        assert!(row.response_json.is_some());
        assert_eq!(row.request_text.as_deref(), Some(r#"{"sent":true}"#));
        assert_eq!(row.response_text.as_deref(), Some(r#"{"received":true}"#));
        // The hash is over the wire bytes and is written whether or not the body is captured.
        assert_eq!(
            row.request_text_sha256.as_deref(),
            Some(sha256_hex(r#"{"sent":true}"#).as_str())
        );
        // The capture read recomputes the request hash over the stored body MINUS `model`;
        // this is the property that makes `request_sha256_verified` true.
        let mut without_model = stored;
        without_model
            .as_object_mut()
            .expect("object")
            .remove("model");
        assert_eq!(
            sha256_hex(&canonical_json(&without_model)),
            row.request_sha256
        );
    }

    #[test]
    fn a_row_without_capture_stores_no_body_and_no_text() {
        let row = LedgerRow::served(
            &CallContext::default(),
            &request(),
            &response(),
            Some(&bodies()),
            5,
        );
        assert!(row.request_json.is_none());
        assert!(row.response_json.is_none());
        assert!(row.request_text.is_none());
        assert!(row.response_text.is_none());
        assert!(
            row.request_text_sha256.is_some(),
            "the hash is always written"
        );
    }

    #[test]
    fn a_refused_row_keeps_the_request_facts_and_no_response() {
        let row = LedgerRow::refused(&CallContext::default(), &request(), "502", 9);
        assert_eq!(row.status, "502");
        assert_eq!(row.requested_model, "stub-model");
        assert!(row.response_sha256.is_none());
        assert!(row.response_json_valid.is_none());
        assert!(row.finish_reason.is_none());
        assert!(row.request_text_sha256.is_none());
        assert_eq!(row.request_sha256, request_sha256(&request()));
    }

    #[test]
    fn a_streamed_row_never_stores_a_body_whatever_the_caller_asked() {
        let context = CallContext {
            capture_full: true,
            ..CallContext::default()
        };
        let stream = StreamRow {
            served_provider: Some("stub-openai"),
            served_model: Some("stub-model"),
            finish_reason: Some("stop"),
            response_sha256: None,
            response_json_valid: None,
            prompt_tokens: None,
            completion_tokens: None,
            ttft_ms: None,
            status: "ok".to_owned(),
            stream_status: Some("completed"),
        };
        let row = LedgerRow::streamed(&context, &request(), stream, 5);
        assert!(row.request_json.is_none());
        assert!(row.response_json.is_none());
        assert!(row.request_text.is_none());
        assert!(row.response_text.is_none());
    }

    #[test]
    fn every_row_kind_copies_the_context_route_hint() {
        let context = CallContext {
            route_hint: Some("tier-medium".to_owned()),
            route_hint_reason: Some("tools".to_owned()),
            ..CallContext::default()
        };
        let served_row = LedgerRow::served(&context, &request(), &response(), None, 5);
        assert_eq!(served_row.route_hint.as_deref(), Some("tier-medium"));
        assert_eq!(served_row.route_hint_reason.as_deref(), Some("tools"));
        let refused_row = LedgerRow::refused(&context, &request(), "502", 5);
        assert_eq!(refused_row.route_hint.as_deref(), Some("tier-medium"));
        assert_eq!(refused_row.route_hint_reason.as_deref(), Some("tools"));
        let stream = StreamRow {
            served_provider: Some("stub-openai"),
            served_model: Some("stub-model"),
            finish_reason: None,
            response_sha256: None,
            response_json_valid: None,
            prompt_tokens: None,
            completion_tokens: None,
            ttft_ms: None,
            status: "error".to_owned(),
            stream_status: Some("upstream_error"),
        };
        let streamed_row = LedgerRow::streamed(&context, &request(), stream, 5);
        assert_eq!(streamed_row.route_hint.as_deref(), Some("tier-medium"));
        assert_eq!(streamed_row.route_hint_reason.as_deref(), Some("tools"));
    }

    #[test]
    fn a_default_context_writes_no_route_hint() {
        let row = LedgerRow::served(&CallContext::default(), &request(), &response(), None, 5);
        assert!(row.route_hint.is_none());
        assert!(row.route_hint_reason.is_none());
    }
}
