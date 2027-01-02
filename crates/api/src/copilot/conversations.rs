#![forbid(unsafe_code)]
//! Conversations: create one, read a page of its turns (S10 §5.4).
//!
//! The turn *runner* is [`super::turns`]; these routes are the two cheap reads and the create. A
//! conversation is per user; `project_id` is optional and resolved in the caller's tenant
//! (CONTRACT §2), never trusted as an FK.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_store::copilot::{self, ConversationCursor, ConversationFilter, NewConversation};

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::memory::Bounded;
use crate::state::AppState;

use super::begin;

/// The default page size (CONTRACT §5).
pub const DEFAULT_LIMIT: u32 = 50;

/// The largest page a caller may ask for (CONTRACT §5).
pub const MAX_LIMIT: u32 = 200;

/// The create body.
#[derive(Clone, Debug, Default, Deserialize, utoipa::ToSchema)]
pub struct NewConversationIn {
    /// Display title; empty when absent.
    #[serde(default)]
    pub title: String,
    /// The project the conversation discusses.
    #[serde(default)]
    pub project_id: Option<Uuid>,
    /// The kind of subject row the conversation is anchored to (`project`, `programme`,
    /// `portfolio`, `card`, `approval`, `meeting`, `project_request`); set only with
    /// `subject_id`.
    #[serde(default)]
    pub subject_kind: Option<String>,
    /// The subject row id; set only with `subject_kind`.
    #[serde(default)]
    pub subject_id: Option<Uuid>,
    /// The seat (position) the conversation is bound to; refused unless it resolves as a
    /// conversational seat.
    #[serde(default)]
    pub position_id: Option<Uuid>,
}

/// `?after_seq=&limit=`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TurnsQuery {
    /// Return turns with `seq` greater than this.
    pub after_seq: Option<i32>,
    /// Page size, default 50, max 200.
    pub limit: Option<u32>,
}

/// `?subject_kind=&subject_id=&position_id=&limit=&before_updated_at=&before_id=`.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ConversationsQuery {
    /// Only conversations anchored to this subject kind.
    pub subject_kind: Option<String>,
    /// Only conversations anchored to this subject row id.
    pub subject_id: Option<Uuid>,
    /// Only conversations bound to this seat position.
    pub position_id: Option<Uuid>,
    /// Page size, default 50, max 200.
    pub limit: Option<u32>,
    /// The previous page's last row `updated_at`; send with `before_id`.
    pub before_updated_at: Option<DateTime<Utc>>,
    /// The previous page's last row `id`; send with `before_updated_at`.
    pub before_id: Option<Uuid>,
}

/// The wire form of a conversation.
pub fn conversation_out(row: &copilot::Conversation) -> Value {
    json!({
        "id": row.id,
        "user_id": row.user_id,
        "project_id": row.project_id,
        "subject_kind": row.subject_kind,
        "subject_id": row.subject_id,
        "position_id": row.position_id,
        "title": row.title,
        "status": row.status,
        "created_at": row.created_at,
        "updated_at": row.updated_at,
    })
}

/// The wire form of a turn. `meta` is the record from S10 §5.4, passed through as stored.
pub fn turn_out(row: &copilot::Turn) -> Value {
    json!({
        "id": row.id,
        "conversation_id": row.conversation_id,
        "seq": row.seq,
        "role": row.role,
        "body": row.body,
        "meta": row.meta,
        "trace_id": row.trace_id,
        "created_at": row.created_at,
    })
}

/// `POST /api/copilot/conversations`.
#[utoipa::path(
    post,
    path = "/api/copilot/conversations",
    tag = "copilot",
    request_body = NewConversationIn,
    responses(
        (status = 201, description = "The conversation"),
        (status = 400, description = "A project id that is not in this tenant", body = crate::error::ProblemDetail),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail),
        (status = 422, description = "The subject is incomplete or unknown, or the seat is not receivable", body = crate::error::ProblemDetail)
    )
)]
pub async fn create(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Bounded(input): Bounded<NewConversationIn>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let mut tx = begin(&state, caller.tenant).await?;
    let row = copilot::insert_conversation_tx(
        &mut tx,
        caller.tenant,
        &NewConversation {
            user_id: Some(caller.principal.user_id.as_uuid()),
            project_id: input.project_id,
            subject_kind: input.subject_kind,
            subject_id: input.subject_id,
            position_id: input.position_id,
            title: input.title,
        },
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(conversation_out(&row))))
}

/// `GET /api/copilot/conversations` — the caller's own conversations, newest first
/// (`updated_at DESC, id DESC`), filtered by subject and/or seat, paginated with the last row's
/// `(updated_at, id)`.
#[utoipa::path(
    get,
    path = "/api/copilot/conversations",
    tag = "copilot",
    params(
        ("subject_kind" = Option<String>, Query, description = "Only conversations anchored to this subject kind"),
        ("subject_id" = Option<Uuid>, Query, description = "Only conversations anchored to this subject row"),
        ("position_id" = Option<Uuid>, Query, description = "Only conversations bound to this seat"),
        ("limit" = Option<u32>, Query, description = "Page size, default 50, max 200"),
        ("before_updated_at" = Option<DateTime<Utc>>, Query, description = "Previous page's last updated_at (with before_id)"),
        ("before_id" = Option<Uuid>, Query, description = "Previous page's last id (with before_updated_at)")
    ),
    responses(
        (status = 200, description = "One page of the caller's own conversations and the next cursor"),
        (status = 400, description = "A partial cursor", body = crate::error::ProblemDetail),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail),
        (status = 422, description = "Unknown subject kind", body = crate::error::ProblemDetail)
    )
)]
pub async fn list(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Query(page): Query<ConversationsQuery>,
) -> Result<Json<Value>, ApiError> {
    if let Some(kind) = page.subject_kind.as_deref()
        && !copilot::is_valid_subject_kind(kind)
    {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "conversation_invalid_subject",
            format!(
                "subject_kind {kind:?} is not one of {}",
                copilot::SUBJECT_KINDS.join(", ")
            ),
        ));
    }
    let before = match (page.before_updated_at, page.before_id) {
        (None, None) => None,
        (Some(updated_at), Some(id)) => Some(ConversationCursor { updated_at, id }),
        _ => {
            return Err(ApiError::bad_request(
                "before_updated_at and before_id must be given together",
            ));
        }
    };
    let limit = i64::from(page.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT));
    // The store clamps the page to MAX_CONVERSATION_LIMIT (200), so at the ceiling it cannot
    // fetch a 201st look-ahead row. There a full page carries a cursor and the next request
    // proves whether another row exists (at worst one empty trailing page).
    let fetch = (limit + 1).min(copilot::MAX_CONVERSATION_LIMIT);
    // A conversation is per user (domain copilot doc): list only the caller's own rows.
    let user_id = Some(caller.principal.user_id.as_uuid());
    let mut tx = begin(&state, caller.tenant).await?;
    let mut rows = copilot::list_conversations_tx(
        &mut tx,
        caller.tenant,
        &ConversationFilter {
            subject_kind: page.subject_kind.as_deref(),
            subject_id: page.subject_id,
            position_id: page.position_id,
            user_id,
            before,
            limit: Some(fetch),
        },
    )
    .await?;
    tx.commit().await?;
    let more = rows.len() as i64 > limit
        || (limit == copilot::MAX_CONVERSATION_LIMIT && rows.len() as i64 == limit);
    if rows.len() as i64 > limit {
        rows.pop();
    }
    let next_before = if more {
        rows.last().map(|row| {
            json!({
                "updated_at": row.updated_at,
                "id": row.id,
            })
        })
    } else {
        None
    };
    Ok(Json(json!({
        "items": rows.iter().map(conversation_out).collect::<Vec<Value>>(),
        "next_before": next_before,
    })))
}

/// `GET /api/copilot/conversations/{id}` — one of the caller's conversations. Another user's
/// conversation is the same `404` as one outside this tenant (never disclosed).
#[utoipa::path(
    get,
    path = "/api/copilot/conversations/{id}",
    tag = "copilot",
    params(("id" = Uuid, Path, description = "The conversation id")),
    responses(
        (status = 200, description = "The conversation"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation for this caller in this tenant", body = crate::error::ProblemDetail)
    )
)]
pub async fn get(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let mut tx = begin(&state, caller.tenant).await?;
    let row = copilot::conversation(&mut tx, caller.tenant, id)
        .await?
        .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
    // A conversation is per user (domain copilot doc): another user's row is indistinguishable
    // from a missing one. Tenant-only rows (`user_id IS NULL`) stay readable.
    if let Some(owner) = row.user_id
        && owner != caller.principal.user_id.as_uuid()
    {
        return Err(ApiError::not_found("no such conversation in this tenant"));
    }
    tx.commit().await?;
    Ok(Json(conversation_out(&row)))
}

/// `GET /api/copilot/agents` — the askable roster (S2 §2 "Ask any agent"): the tenant's live
/// positions that resolve as conversational seats.
#[utoipa::path(
    get,
    path = "/api/copilot/agents",
    tag = "copilot",
    responses(
        (status = 200, description = "The askable agent roster"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail)
    )
)]
pub async fn agents(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
) -> Result<Json<Value>, ApiError> {
    let mut tx = begin(&state, caller.tenant).await?;
    let rows = copilot::conversational_positions_tx(&mut tx, caller.tenant)
        .await
        .map_err(super::seat_error)?;
    tx.commit().await?;
    Ok(Json(json!({
        "agents": rows
            .iter()
            .map(|agent| json!({
                "position_id": agent.position_id,
                "title": agent.title,
                "job_key": agent.job_key,
                "scope": {
                    "kind": agent.scope.kind,
                    "id": agent.scope.id,
                },
            }))
            .collect::<Vec<Value>>(),
    })))
}

/// `GET /api/copilot/conversations/{id}/turns` — a page of turns, ascending by `seq`.
#[utoipa::path(
    get,
    path = "/api/copilot/conversations/{id}/turns",
    tag = "copilot",
    params(
        ("id" = Uuid, Path, description = "The conversation id"),
        ("after_seq" = Option<i32>, Query, description = "Return turns after this seq"),
        ("limit" = Option<u32>, Query, description = "Page size, default 50, max 200")
    ),
    responses(
        (status = 200, description = "One page of turns and the next cursor"),
        (status = 404, description = "No such conversation in this tenant", body = crate::error::ProblemDetail)
    )
)]
pub async fn list_turns(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(id): Path<Uuid>,
    Query(page): Query<TurnsQuery>,
) -> Result<Json<Value>, ApiError> {
    let limit = i64::from(page.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT));
    let mut tx = begin(&state, caller.tenant).await?;
    // A conversation outside this tenant is a 404, not an empty page.
    copilot::conversation(&mut tx, caller.tenant, id)
        .await?
        .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
    let mut rows =
        copilot::turns_page(&mut tx, caller.tenant, id, page.after_seq, limit + 1).await?;
    tx.commit().await?;
    let next_seq = if rows.len() as i64 > limit {
        rows.pop();
        rows.last().map(|turn| turn.seq)
    } else {
        None
    };
    Ok(Json(json!({
        "items": rows.iter().map(turn_out).collect::<Vec<Value>>(),
        "next_seq": next_seq,
    })))
}
