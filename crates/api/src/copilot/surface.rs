#![forbid(unsafe_code)]
//! Conversation surface transport: live hydration and the surface action endpoint (S2 2.2).
//!
//! * `GET /api/copilot/conversations/{id}/surface` reads the conversation's current pointer from
//!   the latest turn's `meta.surface` and **re-emits** the A2UI document from the live rows at
//!   request time (`conveyor_actions::surfaces::hydrate_surface_tx`). No document is stored on
//!   the turn. The response is `{"surface": {"surface_id","kind","subject_kind","subject_id",
//!   "document": <createSurface>}}`, or `{"surface": null}` (200) when the conversation has
//!   shown no surface yet or the pointer's subject row has vanished.
//! * `POST /api/copilot/conversations/{id}/surface/actions` accepts
//!   `{surface_id, name, source_component_id, context}` and validates the declared event
//!   against the server's freshly re-emitted document: the component with id
//!   `source_component_id` must be a `Button` whose `action.event.name` is `name`, or the
//!   request is refused `422 unknown_surface_action`. The `(surface kind, event name)` pair
//!   then maps through a **static server-side table** — no client-named action:
//!
//!   | (kind, event) | handler |
//!   |---|---|
//!   | `intake.submit`, `definition.feedback` | append a user turn carrying the typed context and answer it |
//!   | `question.answer` | `approvals.decide` as the signed-in principal (decision `approve`, note = the answer text, `item_decisions` keyed by the declared question fields) |
//!   | `definition.approve` / `.reject`, `approval.approve` / `.reject` | `approvals.decide` through `invoke`, with the normal dual control |
//!   | `definition.open`, `meeting.open`, `outputs.open`, `progress.open`, `agent_roster.open` | return the server-emitted route (no write) |
//!
//!   Every other pair is `422 unknown_surface_action`. The `open` route is read from the
//!   server-emitted button's context, never from the client's `context`; approval actions
//!   validate the approval id and decision from the typed context. Refusals are RFC 9457
//!   problems carrying the action's own codes.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_domain::TenantId;
use conveyor_domain::copilot::SurfaceRef;
use conveyor_store::copilot;
use conveyor_store::surface as surface_store;

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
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
}

fn surface_store_error(error: surface_store::SurfaceStoreError) -> ApiError {
    match error {
        surface_store::SurfaceStoreError::Database(error) => ApiError::from(error),
        other => {
            tracing::error!(%other, "a stored surface could not be read");
            ApiError::internal("the surface could not be read")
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
/// and its document hydrated from the live rows (or `{"surface": null}` when none is current).
#[utoipa::path(
    get,
    path = "/api/copilot/conversations/{id}/surface",
    tag = "copilot",
    params(("id" = Uuid, Path, description = "The conversation id")),
    responses(
        (status = 200, description = "The current surface pointer with its live hydrated document, or null"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation for this caller in this tenant", body = crate::error::ProblemDetail)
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
                None => json!({ "surface": Value::Null }),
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
    /// Return the server-emitted route; no server write.
    Open { route: String },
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
/// question field (plus any extra submitted request field), keyed by field name so
/// `apply_project_request_clarification_tx` finds `objective`, `size_estimate`, `complexity`,
/// `autonomy`, `outputs`, `stage` as declared.
fn question_item_decisions(client: &Value, declared: &Value) -> Option<Value> {
    let client_map = client.as_object()?;
    let mut decisions = serde_json::Map::new();
    if let Some(declared_map) = declared.as_object() {
        for key in declared_map.keys() {
            if is_control_key(key) {
                continue;
            }
            if let Some(value) = client_map.get(key) {
                decisions.insert(key.clone(), value.clone());
            }
        }
    }
    for (key, value) in client_map {
        if is_control_key(key) || matches!(key.as_str(), "note" | "text" | "feedback" | "answer") {
            continue;
        }
        decisions.insert(key.clone(), value.clone());
    }
    (!decisions.is_empty()).then(|| Value::Object(decisions))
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
        && !(rest.starts_with('/') || rest.starts_with('\\'))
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
fn dispatch_for(
    surface: &SurfaceRef,
    event: &str,
    context: &Value,
    declared: &Value,
) -> Result<Dispatch, ApiError> {
    let kind = surface.kind.as_str();
    match (kind, event) {
        ("intake", "submit") | ("definition", "feedback") => {
            let context_text = serde_json::to_string(context).unwrap_or_else(|_| "{}".to_owned());
            Ok(Dispatch::Turn {
                body: format!("surface action {kind}.{event}: {context_text}"),
            })
        }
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
        (status = 403, description = "The licence does not permit this tenant, or the caller's role refused the action", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation for this caller in this tenant", body = crate::error::ProblemDetail),
        (status = 422, description = "The event is not declared, the surface is stale, or the context is invalid", body = crate::error::ProblemDetail)
    )
)]
pub async fn surface_action(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(id): Path<Uuid>,
    Json(input): Json<SurfaceActionIn>,
) -> Result<Json<Value>, ApiError> {
    let context = match input.context {
        None | Some(Value::Null) => json!({}),
        Some(value @ Value::Object(_)) => value,
        Some(_) => {
            return Err(invalid_context("context must be a JSON object"));
        }
    };
    let tenant = caller.tenant;

    // Validate against the server's freshly re-emitted document. The transaction is committed
    // before any turn runs or action is invoked, so no connection is held across them.
    let dispatch = {
        let mut tx = begin(&state, tenant).await?;
        owned_conversation(&mut tx, tenant, id, caller.principal.user_id.as_uuid()).await?;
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
        let dispatch = dispatch_for(&current, &input.name, &context, &declared)?;
        tx.commit().await?;
        dispatch
    };

    match dispatch {
        Dispatch::Turn { body } => {
            let accepted = turns::append_user_turn(&state, &caller, id, &body, false).await?;
            let finished = turns::run_accepted_turn(&state, &caller, id, &accepted).await?;
            if let Some((code, status, detail)) = finished.failure {
                let status =
                    StatusCode::from_u16(status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
                return Err(ApiError::new(
                    status,
                    code,
                    format!("{detail} (turn {} recorded as failed)", accepted.turn_id),
                ));
            }
            Ok(Json(json!({
                "surface_id": input.surface_id,
                "action": input.name,
                "result": "turn",
                "conversation": id,
                "turn": turn_out(&finished.turn),
                "proposal_id": finished.proposal_id,
            })))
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
                idempotency_key: None,
                approval_id: None,
                actor_id: caller.principal.user_id.as_uuid(),
                actor_kind: caller.principal.kind.as_actor_kind().to_owned(),
                role: caller.role,
                policy: caller.policy.clone(),
                authority: Authority::of(&caller),
                request_id: None,
                trace_id: None,
                depth: 0,
                app_key: state.config.app_key.clone(),
                usage: None,
            };
            let outcome = invoke(&state.pool, registry(), tenant, request)
                .await
                .map_err(ApiError::from_action)?;
            let approval = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            Ok(Json(json!({
                "surface_id": input.surface_id,
                "action": input.name,
                "result": "decision",
                "approval": approval,
            })))
        }
        Dispatch::Open { route } => Ok(Json(json!({
            "surface_id": input.surface_id,
            "action": input.name,
            "result": "route",
            "route": route,
        }))),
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
