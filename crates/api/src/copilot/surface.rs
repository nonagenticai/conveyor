#![forbid(unsafe_code)]
//! Conversation surface transport: live hydration and the surface action endpoint (S2 2.2).
//!
//! * `GET /api/copilot/conversations/{id}/surface` reads the conversation's current pointer from
//!   the latest turn's `meta.surface` and **re-emits** the A2UI document from the live rows at
//!   request time (`conveyor_actions::surfaces::hydrate_surface_tx`). No document is stored on
//!   the turn. The response is `{"surface": {"surface_id","kind","subject_kind","subject_id",
//!   "document": <createSurface>}}`, or `{"surface": null}` (200) when the conversation has
//!   shown no surface yet or the pointer's subject row has vanished. A pointer whose subject
//!   row still exists but whose `(kind, subject_kind)` pair has no renderable document (or the
//!   emitter dropped it) is refused `422 surface_unavailable` rather than a silent null.
//! * `POST /api/copilot/conversations/{id}/surface/actions` accepts
//!   `{surface_id, name, source_component_id, context}` and validates the declared event
//!   against the server's freshly re-emitted document: the component with id
//!   `source_component_id` must be a `Button` whose `action.event.name` is `name`, or the
//!   request is refused `422 unknown_surface_action`. The `(surface kind, event name)` pair
//!   then maps through a **static server-side table** — no client-named action:
//!
//!   | (kind, event) | handler |
//!   |---|---|
//!   | `intake.submit` | invoke `project_requests.update` as the signed-in caller for the surface's `project_request` subject, carrying the live row version as `If-Match` and the submitted objective / size_estimate / complexity / autonomy / selected outputs (normalised by the store's `normalize_outputs`; a retained output keeps its stored note) with `stage` derived (`proposed` when complete, else `clarifying`) |
//!   | `definition.feedback` | append a user turn carrying the typed context and answer it |
//!   | `question.answer` | `approvals.decide` as the signed-in principal (decision `approve`, note = the answer text, `item_decisions` keyed by the declared question fields) |
//!   | `definition.approve` / `.reject`, `approval.approve` / `.reject` | `approvals.decide` through `invoke`, with the normal dual control |
//!   | `definition.open`, `meeting.open`, `outputs.open`, `progress.open`, `agent_roster.open` | return the server-emitted route (no write) |
//!
//!   Every other pair is `422 unknown_surface_action`. The `open` route is read from the
//!   server-emitted button's context, never from the client's `context`; approval actions
//!   validate the approval id and decision from the typed context; the intake request id is
//!   the surface's `project_request` subject, never a client id. Refusals are RFC 9457
//!   problems carrying the action's own codes.
//!
//! Hardening (#3766): every action must carry a UTC ISO-8601 `timestamp` inside the freshness
//! window (missing/malformed `422 surface_action_timestamp_invalid`, stale/future
//! `422 surface_action_stale`); an optional bounded `action_nonce` is admitted atomically in
//! the validation transaction behind a tenant-scoped unique index and a replay is refused
//! `409 surface_action_replayed`; the action `context` is bounded before hydration (16 KiB /
//! 64 keys / depth 8, `422 context_value_invalid`), every key must be declared by the clicked
//! button (or one of the documented `note`/`text`/`feedback`/`answer` keys,
//! `422 undeclared_context_key`), and every string value is bounded to 2,000 characters,
//! refused on control characters and PAN-redacted (`422 context_value_invalid`). An ownerless
//! conversation (`user_id IS NULL`) requires a tenant-admin caller (`403 surface_action_forbidden`).
//! Every outcome writes an `audit_event` row with no raw context value.

use std::collections::HashSet;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use chrono::{DateTime, Duration, Utc};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use conveyor_actions::{Authority, InvokeRequest, Precondition, invoke, registry};
use conveyor_domain::TenantId;
use conveyor_domain::copilot::SurfaceRef;
use conveyor_store::audit::{self, AuditEntry};
use conveyor_store::copilot;
use conveyor_store::project_request::{
    ProjectRequestRecord, ProjectRequestStoreError, get_project_request_tx, normalize_outputs,
    preserve_output_notes,
};
use conveyor_store::surface as surface_store;

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::memory::Bounded;
use crate::request_id::RequestId;
use crate::state::AppState;

use super::begin;
use super::conversations::turn_out;
use super::turns;

/// The surface action request body.
#[derive(Clone, Debug, Deserialize, utoipa::ToSchema)]
pub struct SurfaceActionIn {
    /// The conversation's current surface id (`"{kind}:{subject_kind}:{subject_id}"`).
    pub surface_id: String,
    /// The declared Button event name (`submit`, `feedback`, `answer`, `approve`, `reject`,
    /// `open`).
    pub name: String,
    /// The id of the `Button` component in the re-emitted document that declares `name`.
    pub source_component_id: String,
    /// The click-time resolved action context (a JSON object; optional).
    #[serde(default)]
    #[schema(value_type = Option<Object>)]
    pub context: Option<Value>,
    /// The click time as a UTC ISO-8601 timestamp; missing, malformed, more than 5 minutes in
    /// the future or more than 15 minutes stale is refused.
    #[serde(default)]
    #[schema(
        value_type = String,
        required = true,
        example = "2026-12-26T12:00:00.000Z"
    )]
    pub timestamp: Option<String>,
    /// An optional bounded (≤128 characters) replay nonce; a repeated nonce inside the
    /// freshness window is refused `409 surface_action_replayed`. Omitted is admitted.
    #[serde(default)]
    pub action_nonce: Option<String>,
    /// Optional client turn key for a `submit`/`feedback` turn (#3765 P5).
    #[serde(default)]
    pub client_turn_id: Option<String>,
}

/// How far in the future a surface action timestamp may lie (5 minutes).
pub const SURFACE_ACTION_FUTURE_WINDOW_SECS: i64 = 5 * 60;

/// How stale a surface action timestamp may be (15 minutes; also the nonce window).
pub const SURFACE_ACTION_STALE_WINDOW_SECS: i64 = 15 * 60;

/// The longest accepted `action_nonce`.
pub const MAX_ACTION_NONCE_CHARS: usize = 128;

/// The longest accepted string value in the action context (2,000 characters).
pub const MAX_CONTEXT_STRING_CHARS: usize = 2_000;

/// The deepest accepted nesting in the action context.
pub const MAX_CONTEXT_DEPTH: usize = 8;

/// The most items an array value in the action context may carry.
pub const MAX_CONTEXT_ITEMS: usize = 64;

/// The most keys one object value in the action context may carry.
pub const MAX_CONTEXT_OBJECT_KEYS: usize = 32;

/// The most keys the whole action context may carry (pre-hydration bound).
pub const MAX_CONTEXT_TOTAL_KEYS: usize = 64;

/// The most bytes the serialized action context may carry (pre-hydration bound).
pub const MAX_CONTEXT_TOTAL_BYTES: usize = 16 * 1024;

/// The marker replacing a PAN-like digit run in a stored context string.
pub const PAN_REDACTION: &str = "[REDACTED]";

/// The documented context keys that are admitted even when a button does not declare them.
pub const DOCUMENTED_CONTEXT_KEYS: [&str; 4] = ["note", "text", "feedback", "answer"];

/// The refusal codes this route can return in a problem `type` (the surface-action codes).
/// The OpenAPI 422 description lists exactly this set.
pub const SURFACE_ACTION_REFUSAL_CODES: [&str; 12] = [
    "surface_action_timestamp_invalid",
    "surface_action_stale",
    "surface_action_replayed",
    "surface_action_forbidden",
    "action_nonce_invalid",
    "context_value_invalid",
    "undeclared_context_key",
    "invalid_context",
    "unknown_surface_action",
    "surface_mismatch",
    "surface_unavailable",
    "request_not_editable",
];

fn surface_store_error(error: surface_store::SurfaceStoreError) -> ApiError {
    match error {
        surface_store::SurfaceStoreError::Database(error) => ApiError::from(error),
        other => {
            tracing::error!(%other, "a stored surface could not be read");
            ApiError::internal("the surface could not be read")
        }
    }
}

fn project_request_store_error(error: ProjectRequestStoreError) -> ApiError {
    match error {
        ProjectRequestStoreError::Database(error) => ApiError::from(error),
        other => {
            tracing::error!(%other, "a project request could not be read");
            ApiError::internal("the project request could not be read")
        }
    }
}

fn surface_action_error(code: &'static str, detail: impl Into<String>) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, code, detail)
}

/// Validate the action timestamp: required, UTC ISO-8601, inside the freshness window
/// (not more than 5 minutes in the future and not more than 15 minutes stale).
fn validate_action_timestamp(raw: Option<&str>) -> Result<(), ApiError> {
    let invalid = || {
        surface_action_error(
            "surface_action_timestamp_invalid",
            "timestamp must be a UTC ISO-8601 timestamp",
        )
    };
    let raw = raw
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .ok_or_else(invalid)?;
    let parsed = DateTime::parse_from_rfc3339(raw).map_err(|_| invalid())?;
    if parsed.offset().local_minus_utc() != 0 {
        return Err(surface_action_error(
            "surface_action_timestamp_invalid",
            "timestamp must be in UTC (Z or +00:00)",
        ));
    }
    let at = parsed.with_timezone(&Utc);
    let now = Utc::now();
    if at > now + Duration::seconds(SURFACE_ACTION_FUTURE_WINDOW_SECS)
        || at < now - Duration::seconds(SURFACE_ACTION_STALE_WINDOW_SECS)
    {
        return Err(surface_action_error(
            "surface_action_stale",
            "the action timestamp is outside the freshness window (5 minutes future / 15 minutes stale)",
        ));
    }
    Ok(())
}

/// Normalise the optional action nonce: trimmed, 1–128 characters; `None` when omitted.
fn normalise_action_nonce(raw: Option<&str>) -> Result<Option<String>, ApiError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let nonce = raw.trim();
    if nonce.is_empty() || nonce.chars().count() > MAX_ACTION_NONCE_CHARS {
        return Err(surface_action_error(
            "action_nonce_invalid",
            format!("action_nonce must be 1..={MAX_ACTION_NONCE_CHARS} characters"),
        ));
    }
    Ok(Some(nonce.to_owned()))
}

fn context_value_invalid(detail: impl Into<String>) -> ApiError {
    surface_action_error("context_value_invalid", detail)
}

/// Bound the raw action context before any hydration, path resolution or merge: total
/// serialized bytes ≤ 16 KiB, total keys ≤ 64, depth ≤ 8. Runs on the unserialized request
/// context before any JSON Pointer is walked.
fn check_context_total_bounds(context: &Value) -> Result<(), ApiError> {
    let bytes = serde_json::to_vec(context)
        .map(|encoded| encoded.len())
        .unwrap_or(usize::MAX);
    if bytes > MAX_CONTEXT_TOTAL_BYTES {
        return Err(context_value_invalid(format!(
            "context serializes to {bytes} bytes; the cap is {MAX_CONTEXT_TOTAL_BYTES} bytes"
        )));
    }
    let mut keys = 0usize;
    measure_context(context, 0, &mut keys)?;
    Ok(())
}

fn measure_context(value: &Value, depth: usize, keys: &mut usize) -> Result<(), ApiError> {
    if depth > MAX_CONTEXT_DEPTH {
        return Err(context_value_invalid(format!(
            "context nesting exceeds {MAX_CONTEXT_DEPTH} levels"
        )));
    }
    match value {
        Value::Object(map) => {
            *keys += map.len();
            if *keys > MAX_CONTEXT_TOTAL_KEYS {
                return Err(context_value_invalid(format!(
                    "context carries more than {MAX_CONTEXT_TOTAL_KEYS} keys"
                )));
            }
            for item in map.values() {
                measure_context(item, depth + 1, keys)?;
            }
            Ok(())
        }
        Value::Array(items) => {
            for item in items {
                measure_context(item, depth + 1, keys)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

/// The one context sanitiser: bounds every string to 2,000 characters, refuses control
/// characters, bounds arrays to 64 items and objects to 32 keys, bounds depth to 8 and
/// PAN-redacts every string value (a 13–19 digit run with optional space/hyphen separators).
fn sanitize_context_value(value: &Value, depth: usize) -> Result<Value, ApiError> {
    if depth > MAX_CONTEXT_DEPTH {
        return Err(context_value_invalid(format!(
            "context nesting exceeds {MAX_CONTEXT_DEPTH} levels"
        )));
    }
    match value {
        Value::String(text) => {
            if text.chars().count() > MAX_CONTEXT_STRING_CHARS {
                return Err(context_value_invalid(format!(
                    "context string exceeds {MAX_CONTEXT_STRING_CHARS} characters"
                )));
            }
            if text.chars().any(char::is_control) {
                return Err(context_value_invalid(
                    "context string contains a control character",
                ));
            }
            // A UUID is an identifier, never a card number: its hyphenated groups can hold
            // 13–19 digits (measured 2026-12-29: a generated approval_id was redacted to
            // `[REDACTED]`, so the second tenant's same-nonce action failed with 422).
            if Uuid::parse_str(text.trim()).is_ok() {
                return Ok(Value::String(text.clone()));
            }
            Ok(Value::String(redact_pan(text)))
        }
        Value::Array(items) => {
            if items.len() > MAX_CONTEXT_ITEMS {
                return Err(context_value_invalid(format!(
                    "context array exceeds {MAX_CONTEXT_ITEMS} items"
                )));
            }
            let mut sanitized = Vec::with_capacity(items.len());
            for item in items {
                sanitized.push(sanitize_context_value(item, depth + 1)?);
            }
            Ok(Value::Array(sanitized))
        }
        Value::Object(map) => {
            if map.len() > MAX_CONTEXT_OBJECT_KEYS {
                return Err(context_value_invalid(format!(
                    "context object exceeds {MAX_CONTEXT_OBJECT_KEYS} keys"
                )));
            }
            let mut sanitized = Map::with_capacity(map.len());
            for (key, item) in map {
                sanitized.insert(key.clone(), sanitize_context_value(item, depth + 1)?);
            }
            Ok(Value::Object(sanitized))
        }
        other => Ok(other.clone()),
    }
}

/// Replace any PAN-like digit run (13–19 digits, optional space/hyphen separators) with
/// [`PAN_REDACTION`], leaving the surrounding text intact.
fn redact_pan(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut index = 0usize;
    while index < chars.len() {
        if chars[index].is_ascii_digit() {
            let mut cursor = index;
            let mut digits = 0usize;
            let mut last_digit = index;
            while cursor < chars.len() {
                let current = chars[cursor];
                if current.is_ascii_digit() {
                    digits += 1;
                    last_digit = cursor;
                    cursor += 1;
                } else if current == ' ' || current == '-' {
                    cursor += 1;
                } else {
                    break;
                }
            }
            if (13..=19).contains(&digits) {
                out.push_str(PAN_REDACTION);
            } else {
                for character in &chars[index..=last_digit] {
                    out.push(*character);
                }
            }
            index = last_digit + 1;
        } else {
            out.push(chars[index]);
            index += 1;
        }
    }
    out
}

/// Refuse any client context key the clicked button does not declare (except the documented
/// `note`/`text`/`feedback`/`answer` keys), in every dispatch branch.
fn check_declared_context_keys(context: &Value, declared: &Value) -> Result<(), ApiError> {
    let Some(map) = context.as_object() else {
        return Ok(());
    };
    let declared_keys: HashSet<&str> = declared
        .as_object()
        .map(|declared_map| declared_map.keys().map(String::as_str).collect())
        .unwrap_or_default();
    for key in map.keys() {
        if declared_keys.contains(key.as_str()) || DOCUMENTED_CONTEXT_KEYS.contains(&key.as_str()) {
            continue;
        }
        return Err(surface_action_error(
            "undeclared_context_key",
            format!("context key {key:?} is not declared by the clicked button"),
        ));
    }
    Ok(())
}

/// Build the `definition.feedback` turn body only from the button's declared context keys,
/// each bounded and sanitised (never the raw client context object). Control keys keep the
/// server-declared value; other declared keys prefer the sanitised client value when present.
fn feedback_turn_body(
    kind: &str,
    event: &str,
    context: &Value,
    declared: &Value,
) -> Result<String, ApiError> {
    let mut payload = Map::new();
    if let Some(declared_map) = declared.as_object() {
        for (key, declared_value) in declared_map {
            let selected = if is_control_key(key) {
                declared_value
            } else {
                context
                    .get(key)
                    .filter(|value| !value.is_null())
                    .unwrap_or(declared_value)
            };
            let sanitized = sanitize_context_value(selected, 0)?;
            payload.insert(key.clone(), sanitized);
        }
    }
    let serialized =
        serde_json::to_string(&Value::Object(payload)).unwrap_or_else(|_| "{}".to_owned());
    Ok(format!("surface action {kind}.{event}: {serialized}"))
}

/// Whether a caller holds the explicit tenant-admin policy an ownerless conversation requires.
fn caller_is_tenant_admin(caller: &Caller) -> bool {
    caller.is_super_admin || caller.role.is_admin() || caller.role.is_kata_executor()
}

/// One audit entry for a surface action outcome (no raw context value is ever included).
fn surface_audit_entry(
    caller: &Caller,
    conversation_id: Uuid,
    request_id: &str,
    surface_id: &str,
    status: &str,
    code: &str,
) -> AuditEntry {
    // The client supplies `surface_id`: keep the audit record bounded and free of the
    // email-shaped value the audit scrub refuses, so every outcome can still be recorded.
    let surface_for_audit: String = surface_id
        .chars()
        .filter(|character| !character.is_control())
        .take(256)
        .map(|character| if character == '@' { '#' } else { character })
        .collect();
    AuditEntry {
        actor_id: Some(caller.principal.user_id.as_uuid()),
        actor_kind: caller.principal.kind.as_actor_kind().to_owned(),
        action: "surface.action".to_owned(),
        status: status.to_owned(),
        resource_type: Some("conversation".to_owned()),
        resource_id: Some(conversation_id),
        request_id: Some(request_id.to_owned()),
        details: json!({
            "conversation_id": conversation_id.to_string(),
            "surface_id": surface_for_audit,
            "code": code,
        }),
    }
}

/// Audit a refusal or replay in its own scoped transaction (best effort, logged on failure).
async fn audit_surface_outcome(
    state: &AppState,
    caller: &Caller,
    conversation_id: Uuid,
    request_id: &str,
    surface_id: &str,
    status: &str,
    code: &str,
) {
    let tenant = caller.tenant;
    let entry = surface_audit_entry(
        caller,
        conversation_id,
        request_id,
        surface_id,
        status,
        code,
    );
    match begin(state, tenant).await {
        Ok(mut tx) => match audit::record(&mut tx, tenant, &entry).await {
            Ok(_) => {
                if let Err(error) = tx.commit().await {
                    tracing::error!(%error, "committing a surface action audit row");
                }
            }
            Err(error) => {
                tracing::error!(%error, "recording a surface action audit row");
                let _ = tx.rollback().await;
            }
        },
        Err(error) => {
            tracing::error!(
                code = error.code(),
                "beginning a surface action audit transaction"
            );
        }
    }
}

/// Enforce the action ownership rule: another user's conversation is the same 404 as one
/// outside this tenant; an ownerless conversation (`user_id IS NULL`) requires a tenant admin.
async fn action_conversation_access(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    caller: &Caller,
) -> Result<(), ApiError> {
    let row = copilot::conversation(&mut *conn, tenant, conversation_id)
        .await?
        .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
    match row.user_id {
        Some(owner) if owner != caller.principal.user_id.as_uuid() => {
            Err(ApiError::not_found("no such conversation in this tenant"))
        }
        Some(_) => Ok(()),
        None => {
            if caller_is_tenant_admin(caller) {
                Ok(())
            } else {
                Err(ApiError::new(
                    StatusCode::FORBIDDEN,
                    "surface_action_forbidden",
                    "a conversation without an owner requires a tenant admin",
                ))
            }
        }
    }
}

/// Load the conversation and enforce the per-user ownership rule (another user's conversation is
/// the same 404 as one outside this tenant).
async fn owned_conversation(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    caller_user: Uuid,
) -> Result<(), ApiError> {
    let row = copilot::conversation(&mut *conn, tenant, conversation_id)
        .await?
        .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
    if let Some(owner) = row.user_id
        && owner != caller_user
    {
        return Err(ApiError::not_found("no such conversation in this tenant"));
    }
    Ok(())
}

/// `GET /api/copilot/conversations/{id}/surface` — the conversation's current surface pointer
/// and its document hydrated from the live rows (or `{"surface": null}` when none is current or
/// the pointer's subject row has vanished; `422 surface_unavailable` when the subject row still
/// exists but the surface cannot be rendered for that subject kind).
#[utoipa::path(
    get,
    path = "/api/copilot/conversations/{id}/surface",
    tag = "copilot",
    params(("id" = Uuid, Path, description = "The conversation id")),
    responses(
        (status = 200, description = "The current surface pointer with its live hydrated document, or null"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation for this caller in this tenant", body = crate::error::ProblemDetail),
        (status = 422, description = "The current pointer's surface cannot be rendered for its subject kind", body = crate::error::ProblemDetail)
    )
)]
pub async fn get_surface(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let tenant = caller.tenant;
    let mut tx = begin(&state, tenant).await?;
    owned_conversation(&mut tx, tenant, id, caller.principal.user_id.as_uuid()).await?;
    let current = surface_store::current_surface_ref_tx(&mut tx, tenant, id)
        .await
        .map_err(surface_store_error)?;
    let response = match current {
        None => json!({ "surface": Value::Null }),
        Some(surface_ref) => {
            let document =
                conveyor_actions::surfaces::hydrate_surface_tx(&mut tx, tenant, &surface_ref)
                    .await
                    .map_err(surface_store_error)?;
            match document {
                Some(document) => json!({
                    "surface": {
                        "surface_id": surface_ref.surface_id,
                        "kind": surface_ref.kind,
                        "subject_kind": surface_ref.subject_kind,
                        "subject_id": surface_ref.subject_id,
                        "document": document,
                    }
                }),
                None => {
                    // A vanished subject row is the documented `{"surface": null}`; a subject
                    // that still exists means this surface kind has no renderable document for
                    // that subject kind (or the emitter dropped it) — refuse explicitly instead
                    // of a silent null the UI cannot explain.
                    let subject_exists = surface_store::subject_exists_tx(
                        &mut tx,
                        tenant,
                        &surface_ref.subject_kind,
                        surface_ref.subject_id,
                    )
                    .await
                    .map_err(surface_store_error)?;
                    if subject_exists {
                        return Err(ApiError::new(
                            StatusCode::UNPROCESSABLE_ENTITY,
                            "surface_unavailable",
                            format!(
                                "the {} surface cannot be rendered for the {} subject {}",
                                surface_ref.kind, surface_ref.subject_kind, surface_ref.subject_id
                            ),
                        ));
                    }
                    json!({ "surface": Value::Null })
                }
            }
        }
    };
    tx.commit().await?;
    Ok(Json(response))
}

/// Find the freshly emitted `Button` component carrying `source_component_id` and declaring
/// `event_name`. Anything else — a missing id, a non-Button component, or a different event —
/// returns `None` and is refused `unknown_surface_action`.
fn find_button<'a>(document: &'a Value, component_id: &str, event_name: &str) -> Option<&'a Value> {
    let components = document.pointer("/createSurface/components")?.as_array()?;
    components.iter().find(|component| {
        component.get("id").and_then(Value::as_str) == Some(component_id)
            && component.get("component").and_then(Value::as_str) == Some("Button")
            && component
                .pointer("/action/event/name")
                .and_then(Value::as_str)
                == Some(event_name)
    })
}

/// What a validated surface action dispatches to.
enum Dispatch {
    /// Append a user turn carrying the typed context and run the model's answer.
    Turn { body: String },
    /// Decide an approval through `approvals.decide` as the signed-in principal.
    Decide {
        approval_id: Uuid,
        decision: &'static str,
        note: Option<String>,
        item_decisions: Option<Value>,
    },
    /// Update the intake's `project_request` through `project_requests.update` as the signed-in
    /// caller, with the live row version the dispatch transaction read as `If-Match`.
    Request(RequestDispatch),
    /// Return the server-emitted route; no server write.
    Open { route: String },
}

/// A resolved `intake.submit`: the `project_requests.update` input and the request row version
/// read in the same transaction as the surface re-emit.
struct RequestDispatch {
    version: i64,
    input: Value,
}

/// The validated `intake.submit` context: only present, non-blank fields are carried.
struct IntakeSubmit {
    request_id: Uuid,
    objective: Option<String>,
    size_estimate: Option<String>,
    complexity: Option<String>,
    autonomy: Option<String>,
    /// Selected outputs, normalised like the store (`[{title, note}]`) when the context carried
    /// `outputs`; `None` leaves the stored outputs alone. A submitted row without a note keeps
    /// the note the live row already holds for that title (`preserve_output_notes`).
    outputs: Option<Value>,
}

fn nonblank_trimmed(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// A declared context text field: a string; blank or null is absent. Any other JSON type is
/// `422 invalid_context`.
fn context_text(context: &Value, key: &str) -> Result<Option<String>, ApiError> {
    match context.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(nonblank_trimmed(text)),
        Some(_) => Err(invalid_context(format!("context.{key} must be a string"))),
    }
}

/// A declared context choice field: a string or the ChoicePicker's single-choice array
/// (`["l"]` / `[]`). More than one non-blank value is `422 invalid_context`.
fn context_choice(context: &Value, key: &str) -> Result<Option<String>, ApiError> {
    match context.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(nonblank_trimmed(text)),
        Some(Value::Array(items)) => {
            let mut values = Vec::new();
            for item in items {
                let Some(text) = item.as_str() else {
                    return Err(invalid_context(format!(
                        "context.{key} array items must be strings"
                    )));
                };
                if let Some(text) = nonblank_trimmed(text) {
                    values.push(text);
                }
            }
            match values.len() {
                0 => Ok(None),
                1 => Ok(values.pop()),
                _ => Err(invalid_context(format!(
                    "context.{key} must name a single value"
                ))),
            }
        }
        Some(_) => Err(invalid_context(format!(
            "context.{key} must be a string or a one-item array"
        ))),
    }
}

/// The selected outputs from the submitted `outputs` rows (`[{name, selected}]`), normalised by
/// the store's one `normalize_outputs` rule (`[{title, note}]`, deselected rows dropped, blank and
/// duplicate titles refused, `selected` must be a boolean). `None` when the context carried no
/// `outputs`; `Some([])` when every row is deselected.
fn context_outputs(context: &Value) -> Result<Option<Value>, ApiError> {
    let Some(raw) = context.get("outputs") else {
        return Ok(None);
    };
    if raw.is_null() {
        return Ok(None);
    }
    normalize_outputs(raw)
        .map(Some)
        .map_err(|issue| invalid_context(format!("context.outputs: {}", issue.detail)))
}

/// Parse the clicked `intake.submit` context for the surface's `project_request` subject.
fn parse_intake_submit(surface: &SurfaceRef, context: &Value) -> Result<IntakeSubmit, ApiError> {
    if surface.subject_kind != "project_request" {
        return Err(invalid_context(
            "an intake surface must be bound to a project_request subject",
        ));
    }
    if let Some(stage) = context.get("stage")
        && !stage.is_null()
        && !stage.is_string()
    {
        return Err(invalid_context("context.stage must be a string"));
    }
    Ok(IntakeSubmit {
        request_id: surface.subject_id,
        objective: context_text(context, "objective")?,
        size_estimate: context_choice(context, "size_estimate")?,
        complexity: context_choice(context, "complexity")?,
        autonomy: context_choice(context, "autonomy")?,
        outputs: context_outputs(context)?,
    })
}

impl IntakeSubmit {
    /// Resolve the validated context against the live request row: carry `id`, the present
    /// non-blank fields, the selected output names and the derived `stage` (`proposed` when the
    /// effective objective, size, complexity, autonomy and at least one output are all set;
    /// else `clarifying`), with the row's version as the precondition.
    fn resolve(self, current: &ProjectRequestRecord) -> RequestDispatch {
        let mut input = serde_json::Map::new();
        input.insert("id".to_owned(), Value::String(self.request_id.to_string()));
        if let Some(objective) = &self.objective {
            input.insert("objective".to_owned(), Value::String(objective.clone()));
        }
        if let Some(value) = &self.size_estimate {
            input.insert("size_estimate".to_owned(), Value::String(value.clone()));
        }
        if let Some(value) = &self.complexity {
            input.insert("complexity".to_owned(), Value::String(value.clone()));
        }
        if let Some(value) = &self.autonomy {
            input.insert("autonomy".to_owned(), Value::String(value.clone()));
        }
        if let Some(outputs) = &self.outputs {
            // The emitter renders output rows as titles only, so the submitted rows carry no
            // note: carry the live row's note for every title the submit kept.
            input.insert(
                "outputs".to_owned(),
                preserve_output_notes(outputs, &current.outputs),
            );
        }
        let set = |submitted: Option<&str>, current: Option<&str>| {
            submitted
                .or(current)
                .map(str::trim)
                .is_some_and(|value| !value.is_empty())
        };
        let objective_set = set(self.objective.as_deref(), current.objective.as_deref());
        let size_set = set(
            self.size_estimate.as_deref(),
            current.size_estimate.as_deref(),
        );
        let complexity_set = set(self.complexity.as_deref(), current.complexity.as_deref());
        let autonomy_set = set(self.autonomy.as_deref(), current.autonomy.as_deref());
        let outputs_set = match &self.outputs {
            Some(outputs) => outputs.as_array().is_some_and(|items| !items.is_empty()),
            None => current
                .outputs
                .as_array()
                .is_some_and(|items| !items.is_empty()),
        };
        let stage = if objective_set && size_set && complexity_set && autonomy_set && outputs_set {
            "proposed"
        } else {
            "clarifying"
        };
        input.insert("stage".to_owned(), Value::String(stage.to_owned()));
        RequestDispatch {
            version: i64::try_from(current.version.get()).unwrap_or(i64::MAX),
            input: Value::Object(input),
        }
    }
}

fn invalid_context(detail: impl Into<String>) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_context", detail)
}

/// Resolve `{"@path": "/pointer"}` bindings in a value against the re-emitted document's
/// `dataModel` (RFC 6901 JSON-pointer semantics, arrays by numeric index — the same rule the
/// validator and the renderer use).
fn resolve_context_value(value: &Value, data_model: &Value) -> Value {
    match value {
        Value::Object(map) => {
            if let Some(path) = map.get("@path").and_then(Value::as_str) {
                return data_model.pointer(path).cloned().unwrap_or(Value::Null);
            }
            let mut resolved = serde_json::Map::with_capacity(map.len());
            for (key, item) in map {
                resolved.insert(key.clone(), resolve_context_value(item, data_model));
            }
            Value::Object(resolved)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| resolve_context_value(item, data_model))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The clicked button's declared `action.event.context`, with its `@path` bindings resolved
/// against the re-emitted document's `dataModel`. This is the server's authority for ids: a
/// client cannot redirect an approval action by sending a different `approval_id`.
fn declared_context(button: &Value, document: &Value) -> Value {
    let empty = Value::Object(serde_json::Map::new());
    let data_model = document
        .pointer("/createSurface/dataModel")
        .unwrap_or(&empty);
    let context = button.pointer("/action/event/context").unwrap_or(&empty);
    resolve_context_value(context, data_model)
}

/// The approval id the clicked button declares (a literal string in its action context).
fn declared_approval_id(declared: &Value) -> Result<Uuid, ApiError> {
    let raw = declared
        .get("approval_id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|raw| !raw.is_empty())
        .ok_or_else(|| invalid_context("the surface's button declares no approval_id"))?;
    Uuid::parse_str(raw).map_err(|_| invalid_context("the surface's approval_id is not a UUID"))
}

/// Refuse a client-supplied `approval_id` that is malformed or disagrees with the approval the
/// displayed button declares.
fn check_client_approval_id(client: &Value, declared: Uuid) -> Result<(), ApiError> {
    let Some(raw) = client.get("approval_id") else {
        return Ok(());
    };
    let Some(text) = raw.as_str() else {
        return Err(invalid_context(
            "approval_id in the context must be a UUID string",
        ));
    };
    let parsed = Uuid::parse_str(text.trim())
        .map_err(|_| invalid_context("approval_id in the context is not a UUID"))?;
    if parsed != declared {
        return Err(invalid_context(
            "approval_id in the context does not match the approval the surface displays",
        ));
    }
    Ok(())
}

/// The control keys are server-declared; they are never request fields or a note.
fn is_control_key(key: &str) -> bool {
    matches!(key, "approval_id" | "kind" | "url")
}

/// Merge the client's submitted context with the server-declared fields: server-declared ids
/// and control keys always win; a client field is kept unless the server's value fills a
/// missing or blank entry.
fn merged_context(client: &Value, declared: &Value, approval_id: Uuid) -> Value {
    let mut map = client.as_object().cloned().unwrap_or_default();
    if let Some(declared_map) = declared.as_object() {
        for (key, value) in declared_map {
            if is_control_key(key) {
                map.insert(key.clone(), value.clone());
            } else {
                let absent = !map.contains_key(key)
                    || map.get(key).is_some_and(|existing| {
                        existing.is_null() || existing.as_str() == Some("")
                    });
                if absent {
                    map.insert(key.clone(), value.clone());
                }
            }
        }
    }
    map.insert(
        "approval_id".to_owned(),
        Value::String(approval_id.to_string()),
    );
    Value::Object(map)
}

/// The note an approval `approve`/`reject` decision carries: an explicit `note`, `text` or
/// `feedback` field from the submitted context.
fn explicit_note(context: &Value) -> Option<String> {
    let map = context.as_object()?;
    for key in ["note", "text", "feedback"] {
        if let Some(text) = map
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            return Some(text.to_owned());
        }
    }
    None
}

/// The `item_decisions` a `question.answer` records in `approvals.decide`: one key per declared
/// question field, keyed by field name so `apply_project_request_clarification_tx` finds
/// `objective`, `size_estimate`, `complexity`, `autonomy`, `outputs`, `stage` as declared.
/// Only declared fields are carried: an undeclared client key was already refused.
fn question_item_decisions(client: &Value, declared: &Value) -> Option<Value> {
    let client_map = client.as_object()?;
    let declared_map = declared.as_object()?;
    let mut decisions = serde_json::Map::new();
    for key in declared_map.keys() {
        if is_control_key(key) {
            continue;
        }
        if let Some(value) = client_map.get(key) {
            decisions.insert(key.clone(), value.clone());
        }
    }
    (!decisions.is_empty()).then_some(Value::Object(decisions))
}

/// The note a `question.answer` sends: an explicit `note`/`text`/`answer`/`feedback` field,
/// else the `objective` decision (a clarification answer always carries the objective text),
/// else the single submitted answer field.
fn question_note(context: &Value, item_decisions: Option<&Value>) -> Option<String> {
    let map = context.as_object()?;
    for key in ["note", "text", "answer", "feedback"] {
        if let Some(text) = map
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            return Some(text.to_owned());
        }
    }
    if let Some(objective) = item_decisions
        .and_then(|decisions| decisions.get("objective"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        return Some(objective.to_owned());
    }
    let mut single: Option<&str> = None;
    for (key, value) in map {
        if is_control_key(key) || matches!(key.as_str(), "note" | "text" | "feedback" | "answer") {
            continue;
        }
        if let Some(text) = value.as_str() {
            let text = text.trim();
            if !text.is_empty() {
                if single.is_some() {
                    return None;
                }
                single = Some(text);
            }
        }
    }
    single.map(str::to_owned)
}

/// A root-relative `/…` route (never `//host` or `/\host`) or an absolute `http(s)://` URL is
/// the only route an `open` event returns.
fn valid_route(url: &str) -> Option<&str> {
    let trimmed = url.trim();
    if trimmed.is_empty()
        || trimmed
            .chars()
            .any(|character| character.is_control() || character.is_whitespace())
    {
        return None;
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return Some(trimmed);
    }
    if let Some(rest) = trimmed.strip_prefix('/')
        && !rest.starts_with('/')
        && !rest.starts_with('\\')
    {
        return Some(trimmed);
    }
    None
}

/// The static `(surface kind, event name)` → handler table.
///
/// The `(kind, event)` pair is matched literally; the client can never name a handler or an
/// approval. `approval_id` and an `open` route come from the **server-emitted** button's
/// declared context, never from the client's; client fields supply only the submitted values.
async fn dispatch_for(
    conn: &mut PgConnection,
    tenant: TenantId,
    surface: &SurfaceRef,
    event: &str,
    context: &Value,
    declared: &Value,
) -> Result<Dispatch, ApiError> {
    let kind = surface.kind.as_str();
    match (kind, event) {
        ("intake", "submit") => {
            let submission = parse_intake_submit(surface, context)?;
            let record = get_project_request_tx(conn, tenant, submission.request_id)
                .await
                .map_err(project_request_store_error)?
                .ok_or_else(|| {
                    ApiError::new(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "surface_unavailable",
                        "the project request behind the intake surface no longer exists",
                    )
                })?;
            // A stale intake button must not rewrite a request that has already left the intake
            // stage (an accepted or promoted request would lose its stage and block promote).
            if !matches!(record.status.as_str(), "draft" | "rejected") {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "request_not_editable",
                    format!(
                        "the project request is {} and can no longer be edited from the intake surface",
                        record.status
                    ),
                ));
            }
            Ok(Dispatch::Request(submission.resolve(&record)))
        }
        ("definition", "feedback") => Ok(Dispatch::Turn {
            body: feedback_turn_body(kind, event, context, declared)?,
        }),
        ("question", "answer") => {
            let approval_id = declared_approval_id(declared)?;
            check_client_approval_id(context, approval_id)?;
            let merged = merged_context(context, declared, approval_id);
            let item_decisions = question_item_decisions(context, declared);
            let note = question_note(&merged, item_decisions.as_ref());
            Ok(Dispatch::Decide {
                approval_id,
                decision: "approve",
                note,
                item_decisions,
            })
        }
        ("approval", "approve") | ("definition", "approve") => {
            let approval_id = declared_approval_id(declared)?;
            check_client_approval_id(context, approval_id)?;
            let merged = merged_context(context, declared, approval_id);
            Ok(Dispatch::Decide {
                approval_id,
                decision: "approve",
                note: explicit_note(&merged),
                item_decisions: None,
            })
        }
        ("approval", "reject") | ("definition", "reject") => {
            let approval_id = declared_approval_id(declared)?;
            check_client_approval_id(context, approval_id)?;
            let merged = merged_context(context, declared, approval_id);
            Ok(Dispatch::Decide {
                approval_id,
                decision: "reject",
                note: explicit_note(&merged),
                item_decisions: None,
            })
        }
        ("definition", "open")
        | ("meeting", "open")
        | ("outputs", "open")
        | ("progress", "open")
        | ("agent_roster", "open") => {
            // A client-supplied url in the context is validated too: only a root-relative
            // `/…` route or an absolute http(s) URL is allowed, and the route returned is
            // always the one the server-emitted button declares.
            if let Some(client_url) = context.get("url").and_then(Value::as_str)
                && valid_route(client_url).is_none()
            {
                return Err(invalid_context(
                    "the open context url must be a relative route or an absolute http(s) URL",
                ));
            }
            let url = declared
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let route = valid_route(url)
                .ok_or_else(|| invalid_context("the open button declares no valid route"))?;
            Ok(Dispatch::Open {
                route: route.to_owned(),
            })
        }
        _ => Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "unknown_surface_action",
            format!("no handler for event {event:?} on a {kind} surface"),
        )),
    }
}

/// `POST /api/copilot/conversations/{id}/surface/actions` — validate a declared surface event
/// against the re-emitted surface and dispatch it through the static table.
///
/// The request must carry a fresh UTC ISO-8601 `timestamp`; an optional `action_nonce` makes a
/// replay inside the freshness window a `409 surface_action_replayed`. The action context is
/// bounded before hydration, restricted to the clicked button's declared keys (plus `note`,
/// `text`, `feedback`, `answer`), string-sanitised and PAN-redacted. An ownerless conversation
/// requires a tenant-admin caller (`403 surface_action_forbidden`). Every outcome is audited.
#[utoipa::path(
    post,
    path = "/api/copilot/conversations/{id}/surface/actions",
    tag = "copilot",
    params(("id" = Uuid, Path, description = "The conversation id")),
    request_body = SurfaceActionIn,
    responses(
        (status = 200, description = "The dispatched result: a turn, an approval decision, or an open route"),
        (status = 400, description = "The request body is malformed", body = crate::error::ProblemDetail),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant, the caller is not a tenant admin for an ownerless conversation (surface_action_forbidden), or the caller's role refused the action", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation for this caller in this tenant", body = crate::error::ProblemDetail),
        (status = 409, description = "The action nonce was replayed (surface_action_replayed), the project request is not editable (request_not_editable), or the decision conflicts", body = crate::error::ProblemDetail),
        (status = 422, description = "Refused: the event is not declared, the surface is stale, the timestamp is invalid/stale, the context is invalid or carries an undeclared key, or the action nonce is invalid. Refusal codes: surface_action_timestamp_invalid, surface_action_stale, surface_action_replayed, surface_action_forbidden, action_nonce_invalid, context_value_invalid, undeclared_context_key, invalid_context, unknown_surface_action, surface_mismatch, surface_unavailable, request_not_editable", body = crate::error::ProblemDetail)
    )
)]
pub async fn surface_action(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(id): Path<Uuid>,
    request_id: axum::Extension<RequestId>,
    headers: HeaderMap,
    Bounded(input): Bounded<SurfaceActionIn>,
) -> Result<Json<Value>, ApiError> {
    let request_id = request_id.0.0.clone();
    // The caller's trace id: the W3C `traceparent` trace-id when supplied, else the request id.
    let trace_id = headers
        .get("traceparent")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split('-').nth(1))
        .map(str::to_owned)
        .unwrap_or_else(|| request_id.clone());
    match run_surface_action(&state, &caller, id, &request_id, &trace_id, &input).await {
        Ok(response) => Ok(Json(response)),
        Err(error) => {
            audit_surface_outcome(
                &state,
                &caller,
                id,
                &request_id,
                &input.surface_id,
                "refused",
                error.code(),
            )
            .await;
            Err(error)
        }
    }
}

/// Validate and dispatch one surface action; every refusal is returned to [`surface_action`],
/// which audits it (no raw context value ever reaches the audit row).
async fn run_surface_action(
    state: &AppState,
    caller: &Caller,
    id: Uuid,
    request_id: &str,
    trace_id: &str,
    input: &SurfaceActionIn,
) -> Result<Value, ApiError> {
    validate_action_timestamp(input.timestamp.as_deref())?;
    let action_nonce = normalise_action_nonce(input.action_nonce.as_deref())?;
    let empty = json!({});
    let context = match &input.context {
        None | Some(Value::Null) => &empty,
        Some(value @ Value::Object(_)) => value,
        Some(_) => {
            return Err(invalid_context("context must be a JSON object"));
        }
    };
    // Pre-hydration cap: before any conversation/surface lookup or JSON path resolution.
    check_context_total_bounds(context)?;

    let tenant = caller.tenant;

    // Validate against the server's freshly re-emitted document. The transaction (including
    // nonce admission and the admitted audit row) is committed before any turn runs or action
    // is invoked, so no connection is held across them.
    let dispatch = {
        let mut tx = begin(state, tenant).await?;
        action_conversation_access(&mut tx, tenant, id, caller).await?;
        let current = surface_store::current_surface_ref_tx(&mut tx, tenant, id)
            .await
            .map_err(surface_store_error)?
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "surface_mismatch",
                    "the conversation has no current surface",
                )
            })?;
        if current.surface_id != input.surface_id {
            return Err(ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "surface_mismatch",
                format!(
                    "the conversation's current surface is {}",
                    current.surface_id
                ),
            ));
        }
        let document = conveyor_actions::surfaces::hydrate_surface_tx(&mut tx, tenant, &current)
            .await
            .map_err(surface_store_error)?
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "surface_unavailable",
                    "the current surface could not be re-emitted from the live rows",
                )
            })?;
        let button =
            find_button(&document, &input.source_component_id, &input.name).ok_or_else(|| {
                ApiError::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "unknown_surface_action",
                    format!(
                        "surface {} does not declare event {:?} on a Button {:?}",
                        current.kind, input.name, input.source_component_id
                    ),
                )
            })?;
        let declared = declared_context(button, &document);
        // Every dispatch branch gets the same whitelist and the same value sanitiser.
        check_declared_context_keys(context, &declared)?;
        let sanitized_context = sanitize_context_value(context, 0)?;
        let dispatch = dispatch_for(
            &mut tx,
            tenant,
            &current,
            &input.name,
            &sanitized_context,
            &declared,
        )
        .await?;

        // Nonce pruning and admission in the same validation transaction, before commit and
        // dispatch. A concurrent duplicate loses on the composite unique index (23505 inside a
        // savepoint) and maps to 409 surface_action_replayed, never a 500.
        surface_store::prune_surface_action_nonces_tx(&mut tx, tenant, id)
            .await
            .map_err(surface_store_error)?;
        if let Some(nonce) = action_nonce.as_deref() {
            match surface_store::admit_surface_action_nonce_tx(
                &mut tx,
                tenant,
                id,
                &current.surface_id,
                &input.source_component_id,
                nonce,
            )
            .await
            .map_err(surface_store_error)?
            {
                surface_store::NonceAdmission::Admitted => {}
                surface_store::NonceAdmission::Replayed => {
                    return Err(ApiError::new(
                        StatusCode::CONFLICT,
                        "surface_action_replayed",
                        "the action nonce was already used in this freshness window",
                    ));
                }
            }
        }
        // The admitted outcome's audit row commits with the validation transaction; details
        // never carry a raw context value.
        let entry = surface_audit_entry(
            caller,
            id,
            request_id,
            &current.surface_id,
            "ok",
            "admitted",
        );
        audit::record(&mut tx, tenant, &entry)
            .await
            .map_err(|error| {
                tracing::error!(%error, "recording a surface action admission audit row");
                ApiError::internal("the surface action could not be completed")
            })?;
        tx.commit().await?;
        dispatch
    };

    let trace_id = Some(trace_id.to_owned());
    let idempotency_key = action_nonce;
    match dispatch {
        Dispatch::Turn { body } => {
            let key = turns::normalise_client_key(input.client_turn_id.as_deref())?;
            let accepted =
                match turns::append_user_turn(state, caller, id, &body, false, key.as_deref())
                    .await?
                {
                    turns::Admission::Accepted(accepted) => accepted,
                    turns::Admission::Replay(turn) => {
                        let proposal_id = turn
                            .meta
                            .get("approval_id")
                            .and_then(Value::as_str)
                            .and_then(|raw| Uuid::parse_str(raw).ok());
                        return Ok(json!({
                            "surface_id": input.surface_id,
                            "action": input.name,
                            "result": "turn",
                            "conversation": id,
                            "turn": turn_out(&turn),
                            "proposal_id": proposal_id,
                        }));
                    }
                };
            let finished = turns::run_accepted_turn_with_trace(
                state,
                caller,
                id,
                &accepted,
                trace_id.as_deref(),
            )
            .await?;
            if let Some((code, status, detail)) = finished.failure {
                let status =
                    StatusCode::from_u16(status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
                return Err(ApiError::new(
                    status,
                    code,
                    format!("{detail} (turn {} recorded as failed)", accepted.turn_id),
                ));
            }
            Ok(json!({
                "surface_id": input.surface_id,
                "action": input.name,
                "result": "turn",
                "conversation": id,
                "turn": turn_out(&finished.turn),
                "proposal_id": finished.proposal_id,
            }))
        }
        Dispatch::Decide {
            approval_id,
            decision,
            note,
            item_decisions,
        } => {
            let mut payload = json!({
                "approval_id": approval_id,
                "decision": decision,
            });
            if let Some(note) = note {
                payload["note"] = Value::String(note);
            }
            if let Some(item_decisions) = item_decisions {
                payload["item_decisions"] = item_decisions;
            }
            let request = InvokeRequest {
                credential_alias: None,
                action: "approvals.decide".to_owned(),
                input: payload,
                precondition: None,
                idempotency_key: idempotency_key.clone(),
                approval_id: None,
                actor_id: caller.principal.user_id.as_uuid(),
                actor_kind: caller.principal.kind.as_actor_kind().to_owned(),
                role: caller.role,
                policy: caller.policy.clone(),
                authority: Authority::of(caller),
                request_id: Some(request_id.to_owned()),
                trace_id: trace_id.clone(),
                depth: 0,
                app_key: state.config.app_key.clone(),
                usage: None,
            };
            let outcome = invoke(&state.pool, registry(), tenant, request)
                .await
                .map_err(ApiError::from_action)?;
            let approval = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            Ok(json!({
                "surface_id": input.surface_id,
                "action": input.name,
                "result": "decision",
                "approval": approval,
            }))
        }
        Dispatch::Request(request) => {
            let invocation = InvokeRequest {
                credential_alias: None,
                action: "project_requests.update".to_owned(),
                input: request.input,
                precondition: Some(Precondition::Version(request.version)),
                idempotency_key: idempotency_key.clone(),
                approval_id: None,
                actor_id: caller.principal.user_id.as_uuid(),
                actor_kind: caller.principal.kind.as_actor_kind().to_owned(),
                role: caller.role,
                policy: caller.policy.clone(),
                authority: Authority::of(caller),
                request_id: Some(request_id.to_owned()),
                trace_id: trace_id.clone(),
                depth: 0,
                app_key: state.config.app_key.clone(),
                usage: None,
            };
            let outcome = invoke(&state.pool, registry(), tenant, invocation)
                .await
                .map_err(ApiError::from_action)?;
            let project_request = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            Ok(json!({
                "surface_id": input.surface_id,
                "action": input.name,
                "result": "decision",
                "project_request": project_request,
            }))
        }
        Dispatch::Open { route } => Ok(json!({
            "surface_id": input.surface_id,
            "action": input.name,
            "result": "route",
            "route": route,
        })),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn routes_allow_relative_and_http_urls_and_refuse_tricks() {
        assert_eq!(valid_route("/projects/1"), Some("/projects/1"));
        assert_eq!(
            valid_route("https://example.com/a"),
            Some("https://example.com/a")
        );
        assert_eq!(
            valid_route("http://example.com/a"),
            Some("http://example.com/a")
        );
        assert_eq!(valid_route("javascript:alert(1)"), None);
        assert_eq!(valid_route("//evil.example/x"), None);
        assert_eq!(valid_route("/\\evil.example/x"), None);
        assert_eq!(valid_route("projects/1"), None);
        assert_eq!(valid_route("/a b"), None);
        assert_eq!(valid_route(""), None);
    }

    #[test]
    fn declared_context_resolves_path_bindings() {
        let document = json!({
            "createSurface": {
                "dataModel": {"objective": "Ship", "outputs": [{"name": "A"}]},
                "components": []
            }
        });
        let button = json!({
            "id": "answer",
            "component": "Button",
            "action": {"event": {"name": "answer", "context": {
                "objective": {"@path": "/objective"},
                "first_output": {"@path": "/outputs/0/name"},
                "approval_id": "approval-1"
            }}}
        });
        let resolved = declared_context(&button, &document);
        assert_eq!(resolved["objective"], "Ship");
        assert_eq!(resolved["first_output"], "A");
        assert_eq!(resolved["approval_id"], "approval-1");
    }

    #[test]
    fn an_approval_id_from_the_client_must_match_the_declared_one() {
        let declared = Uuid::parse_str("0190a7e0-0000-7000-8000-000000000001").expect("uuid");
        assert!(check_client_approval_id(&json!({}), declared).is_ok());
        assert!(
            check_client_approval_id(&json!({"approval_id": declared.to_string()}), declared)
                .is_ok()
        );
        assert!(
            check_client_approval_id(
                &json!({"approval_id": "0190a7e0-0000-7000-8000-000000000002"}),
                declared
            )
            .is_err()
        );
        assert!(check_client_approval_id(&json!({"approval_id": "not-a-uuid"}), declared).is_err());
    }

    #[test]
    fn a_uuid_context_value_is_not_redacted_as_a_pan() {
        // 8 + 4 + 1 digits across the first three hyphenated groups: redact_pan alone would
        // treat it as a card number.
        let approval = "01901234-5678-7a12-8a00-000000000001";
        assert!(redact_pan(approval).contains(PAN_REDACTION));
        let sanitized = sanitize_context_value(
            &json!({"approval_id": approval, "note": "card 4111-1111-1111-1111 ok"}),
            0,
        )
        .expect("context sanitises");
        assert_eq!(sanitized["approval_id"], approval);
        assert_eq!(sanitized["note"], "card [REDACTED] ok");
    }

    #[test]
    fn intake_context_parses_choices_rows_and_outputs() {
        let surface = SurfaceRef {
            surface_id: "intake:project_request:0190a7e0-0000-7000-8000-000000000001".to_owned(),
            kind: "intake".to_owned(),
            subject_kind: "project_request".to_owned(),
            subject_id: Uuid::parse_str("0190a7e0-0000-7000-8000-000000000001").expect("uuid"),
        };
        let context = json!({
            "objective": " Ship the portal ",
            "size_estimate": ["l"],
            "complexity": ["moderate"],
            "autonomy": [],
            "outputs": [
                {"name": "Business case", "selected": true},
                {"name": "Dropped", "selected": false}
            ],
            "stage": "clarifying"
        });
        let submission = parse_intake_submit(&surface, &context).expect("valid context");
        assert_eq!(submission.objective.as_deref(), Some("Ship the portal"));
        assert_eq!(submission.size_estimate.as_deref(), Some("l"));
        assert_eq!(submission.complexity.as_deref(), Some("moderate"));
        assert_eq!(submission.autonomy, None);
        assert_eq!(
            submission.outputs,
            Some(json!([{"title": "Business case", "note": ""}]))
        );
        assert!(parse_intake_submit(&surface, &json!({"objective": 5})).is_err());
        assert!(parse_intake_submit(&surface, &json!({"size_estimate": ["l", "xl"]})).is_err());
        assert!(parse_intake_submit(&surface, &json!({"stage": 7})).is_err());
        assert!(parse_intake_submit(&surface, &json!({"outputs": "nope"})).is_err());
        assert!(
            parse_intake_submit(
                &surface,
                &json!({"outputs": [{"name": "A", "selected": "yes"}]})
            )
            .is_err()
        );
        assert!(
            parse_intake_submit(
                &surface,
                &json!({"outputs": [
                    {"name": "A", "selected": true},
                    {"name": "a", "selected": true}
                ]})
            )
            .is_err()
        );
        let noted = parse_intake_submit(
            &surface,
            &json!({"outputs": [{"name": "Business case", "note": "one page", "selected": true}]}),
        )
        .expect("a row with a note is valid");
        assert_eq!(
            noted.outputs,
            Some(json!([{"title": "Business case", "note": "one page"}]))
        );
    }

    #[test]
    fn a_multi_field_question_builds_item_decisions_and_an_objective_note() {
        let client = json!({"objective": "Ship the portal", "size_estimate": "l"});
        let declared = json!({
            "objective": {"@path": "/objective"},
            "size_estimate": {"@path": "/size_estimate"},
            "approval_id": "approval-1"
        });
        // The declared context is resolved before dispatch; here the server data model is empty.
        let resolved =
            resolve_context_value(&declared, &json!({"objective": "", "size_estimate": ""}));
        let decisions = question_item_decisions(&client, &resolved).expect("item decisions");
        assert_eq!(
            decisions,
            json!({"objective": "Ship the portal", "size_estimate": "l"})
        );
        let merged = merged_context(&client, &resolved, Uuid::nil());
        assert_eq!(
            question_note(&merged, Some(&decisions)).as_deref(),
            Some("Ship the portal")
        );
    }
}
