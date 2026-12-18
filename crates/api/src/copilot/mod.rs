#![forbid(unsafe_code)]
//! The copilot: conversations, the turn runner and proposals (S10).
//!
//! One action surface (S04's registry, projected by [`conveyor_actions::agent_surface`]), one
//! approval machine (S06), one SSE stream (S02's `event`/`topic`). The copilot adds the conversation
//! and the proposal shape — never a second registry and never a second approval (S10-D1/D2).
//!
//! Routes (§3): `POST /api/copilot/conversations`, `GET /api/copilot/conversations`,
//! `GET /api/copilot/conversations/{id}`, `GET /api/copilot/agents`,
//! `POST …/{id}/turns`, `GET …/{id}/turns`, `GET …/{id}/surface`,
//! `POST …/{id}/surface/actions`, `POST …/{id}/ask` and `GET /api/copilot/actions`.

pub mod agui;
pub mod ask;
pub mod conversations;
pub mod proposal;
pub mod surface;
pub mod turns;

/// The catalogue pin the copilot compiles its system message from. Re-exported so the prompt
/// audit inventories the same recipe the copilot executes (S16 W8).
pub use turns::SYSTEM_PROMPT_REF;

use axum::Json;
use axum::http::StatusCode;
use conveyor_store::TenantId;
use conveyor_store::copilot::{CopilotStoreError, SeatError};

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};

use crate::state::AppState;

/// An open, tenant-scoped transaction; `begin_scoped` sets `app.current_tenant` with `SET LOCAL`,
/// so every statement inside runs under RLS and the value dies at COMMIT (CONTRACT §2).
pub(crate) type ScopedTx = sqlx::Transaction<'static, sqlx::Postgres>;

pub(crate) async fn begin(state: &AppState, tenant: TenantId) -> Result<ScopedTx, ApiError> {
    Ok(conveyor_store::begin_scoped(&state.pool, tenant).await?)
}

impl From<CopilotStoreError> for ApiError {
    fn from(error: CopilotStoreError) -> Self {
        match error {
            CopilotStoreError::ConversationNotFound => {
                ApiError::not_found("no such conversation in this tenant")
            }
            CopilotStoreError::TurnNotFound => ApiError::not_found("no such turn in this tenant"),
            CopilotStoreError::Archived(_) => {
                ApiError::conflict("the conversation is archived; no turn may be appended")
            }
            CopilotStoreError::TurnConflict { seq } => ApiError::conflict(format!(
                "turn seq {seq} already exists with different content"
            )),
            CopilotStoreError::Vocabulary { what, value } => {
                tracing::error!(what, value, "a stored copilot value does not parse");
                ApiError::internal("the request could not be completed")
            }
            CopilotStoreError::Parent(error) => ApiError::bad_request(error.to_string()),
            CopilotStoreError::InvalidSubject { detail } => ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "conversation_invalid_subject",
                detail,
            ),
            CopilotStoreError::SeatNotReceivable(error) => seat_error(error),
            CopilotStoreError::Database(error) => ApiError::from(error),
        }
    }
}

/// Map a seat refusal to its typed API error.
///
/// All four domain refusals (`seat_not_found`, `seat_not_bound`, `seat_not_conversational`,
/// `seat_ambiguous`) are 422: the seat arrives as a request field (create body), so the body
/// parsed but could not be received, and the stable `code` distinguishes the cause. A database
/// failure is the usual scrubbed 500.
pub(crate) fn seat_error(error: SeatError) -> ApiError {
    match error {
        SeatError::Database(error) => ApiError::from(error),
        other => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            other.code(),
            other.to_string(),
        ),
    }
}

/// `GET /api/copilot/actions` — the surface this caller's model may call (S10 §5.2).
///
/// The same projection `/mcp` renders as `tools/list`: an action outside it is absent here and
/// absent there, and calling it is `403 action-forbidden` (S10 §5.2 property e), never a 404
/// that would hide the refusal.
#[utoipa::path(
    get,
    path = "/api/copilot/actions",
    tag = "copilot",
    responses(
        (status = 200, description = "The actions this caller's copilot may call, with their hints"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant", body = crate::error::ProblemDetail)
    )
)]
pub async fn actions(caller: Caller, _licence: RequireLicence) -> Json<serde_json::Value> {
    let entries = conveyor_actions::agent_surface::entries(
        conveyor_actions::registry(),
        caller.principal.kind,
        caller.role,
        caller.channel.as_ref(),
    );
    Json(serde_json::json!({ "actions": entries }))
}
