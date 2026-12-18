#![forbid(unsafe_code)]
//! S7.2 — the asynchronous board question (`POST /api/copilot/conversations/{id}/ask`).
//!
//! SPEC_V2 §6.9: "an asynchronous question from the rail creates a card assigned to the addressed
//! agent's binding and the answer returns to the conversation." The board is the async channel —
//! no `message`/`message_thread` row is written (D92/D93).
//!
//! One request, one question:
//!
//! 1. the conversation must belong to the caller (another user's is the same `404` as an absent
//!    one) and is not archived; the seat is the request's `position_id` override or the
//!    conversation's own `position_id` (`403 seat_unresolved` when no seat resolves);
//! 2. the lane is the caller's `list_id` (validated on the board), else `board_id` (its intake
//!    lane, else its first live lane), else the conversation subject's project board, else the
//!    tenant's first existing live lane — never a lane the repo invented;
//! 3. the question card is created as the catalogue's `meeting_action` type (`cards.create`), a
//!    `board_question` architecture artefact carries the question (`cards.assign` requires an
//!    artefact id), and the handoff (`cards.assign`: note = question, acceptance = answer in the
//!    conversation, binding = the seat's active binding) starts the bound run through the one
//!    run-creation path;
//! 4. the conversation↔card/run link is recorded on the conversation meta and the card meta, the
//!    user turn is appended, and a `conversation:{id}` outbox event is emitted so the rail
//!    refetches.
//!
//! The answer write-back is the bound run's completion (`crates/actions/src/executor/
//! internal_agent.rs`): when the run succeeds, an assistant `conversation_turn` carrying the
//! answer text with meta `{card_id, run_id}` lands once per run id with a `conversation:{id}`
//! event, in the run-finish transaction.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::{
    Authority, InvokeRequest, Precondition, enforce_usage_quota_for, invoke, registry,
};
use conveyor_store::copilot::{self, AskLaneError, NewTurn};
use conveyor_store::outbox;

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::state::AppState;

use super::begin;

/// The ask request body.
#[derive(Clone, Debug, Deserialize, utoipa::ToSchema)]
pub struct AskIn {
    /// The question text; trimmed, non-empty, at most [`copilot::ASK_BODY_MAX_CHARS`] characters.
    pub body: String,
    /// The lane the question card is born in; with neither this nor `board_id`, the conversation
    /// subject's project board (else the tenant's first live lane) is used.
    #[serde(default)]
    pub list_id: Option<Uuid>,
    /// The board the question card is born on (the lane is its intake lane, else its first live
    /// lane).
    #[serde(default)]
    pub board_id: Option<Uuid>,
    /// An explicit seat override; defaults to the conversation's own `position_id`.
    #[serde(default)]
    pub position_id: Option<Uuid>,
}

/// The first non-empty line of the question, shortened to `max_chars` characters.
fn summarize(question: &str, max_chars: usize) -> String {
    let line = question
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_else(|| question.trim());
    let total = line.chars().count();
    let mut summary: String = line.chars().take(max_chars).collect();
    if total > max_chars {
        summary.push_str("...");
    }
    summary
}

/// Map a lane/card-type resolution failure to its RFC 9457 refusal.
fn ask_lane_error(error: AskLaneError) -> ApiError {
    match error {
        AskLaneError::Database(error) => ApiError::from(error),
        AskLaneError::CardTypeUnavailable(detail) => {
            tracing::error!(%detail, "the board question card type is unavailable");
            ApiError::internal("the question card type is unavailable")
        }
        other => ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "lane_unresolved",
            other.to_string(),
        ),
    }
}

/// One invocation as the signed-in caller (the same shape the surface transport uses).
fn caller_request(
    state: &AppState,
    caller: &Caller,
    action: &str,
    input: Value,
    precondition: Option<Precondition>,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition,
        idempotency_key: None,
        approval_id: None,
        actor_id: caller.principal.user_id.as_uuid(),
        actor_kind: caller.principal.kind.as_actor_kind().to_owned(),
        role: caller.role,
        policy: caller.policy.clone(),
        authority: Authority::of(caller),
        request_id: None,
        trace_id: None,
        depth: 0,
        app_key: state.config.app_key.clone(),
        usage: None,
    }
}

/// `POST /api/copilot/conversations/{id}/ask` — queue a question on the board for the seat's
/// agent binding; the bound run's answer returns to the conversation.
#[utoipa::path(
    post,
    path = "/api/copilot/conversations/{id}/ask",
    tag = "copilot",
    params(("id" = Uuid, Path, description = "The conversation id")),
    request_body = AskIn,
    responses(
        (status = 202, description = "Accepted: the question card and bound run are queued"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant, or no seat resolves for the question", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation for this caller in this tenant", body = crate::error::ProblemDetail),
        (status = 409, description = "The conversation is archived", body = crate::error::ProblemDetail),
        (status = 422, description = "The body is invalid, the lane cannot be resolved, or an action refused the handoff", body = crate::error::ProblemDetail)
    )
)]
pub async fn ask(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(conversation_id): Path<Uuid>,
    Json(input): Json<AskIn>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let trimmed = input.body.trim();
    if trimmed.is_empty() {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_body",
            "body: must not be empty",
        ));
    }
    if trimmed.chars().count() > copilot::ASK_BODY_MAX_CHARS {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "invalid_body",
            format!(
                "body: must be at most {} characters",
                copilot::ASK_BODY_MAX_CHARS
            ),
        ));
    }
    let body = trimmed.to_owned();
    let tenant = caller.tenant;
    let caller_user = caller.principal.user_id.as_uuid();

    // #2443 P2: the tenant-wide `turn` cap must hold BEFORE the user turn append (and before any
    // card or run write), exactly as `append_user_turn` checks it on the turns route. Checking
    // here refuses an ask at the cap with no turn, no card, no run and no charge.
    if let Err(error) = enforce_usage_quota_for(
        &state.pool,
        tenant,
        state.config.app_key.as_str(),
        conveyor_store::usage::TURN,
    )
    .await
    {
        return Err(ApiError::new(
            StatusCode::from_u16(error.status).unwrap_or(StatusCode::TOO_MANY_REQUESTS),
            error.code,
            error.detail,
        ));
    }

    // ── ownership, seat, lane and the standard card type: no card or run yet ────────────────
    let (seat, lane) = {
        let mut tx = begin(&state, tenant).await?;
        let conversation = copilot::conversation(&mut tx, tenant, conversation_id)
            .await?
            .filter(|conversation| {
                conversation.user_id.is_none() || conversation.user_id == Some(caller_user)
            })
            .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
        if conversation.status == "archived" {
            return Err(ApiError::from(copilot::CopilotStoreError::Archived(
                conversation_id,
            )));
        }
        let position_id = input.position_id.or(conversation.position_id);
        let Some(position_id) = position_id else {
            return Err(ApiError::new(
                StatusCode::FORBIDDEN,
                "seat_unresolved",
                "no conversational seat is bound to this conversation and no position_id was given",
            ));
        };
        let seat = copilot::resolve_conversation_seat_tx(&mut tx, tenant, position_id)
            .await
            .map_err(|error| match error {
                // A database failure is an internal fault (`500 internal_error`), never the
                // caller-facing seat refusal; only genuine seat-resolution refusals are 403.
                copilot::SeatError::Database(error) => ApiError::from(error),
                other => ApiError::new(
                    StatusCode::FORBIDDEN,
                    "seat_unresolved",
                    format!("the conversation's seat did not resolve: {other}"),
                ),
            })?;
        let lane = copilot::resolve_ask_lane_tx(
            &mut tx,
            tenant,
            &conversation,
            input.list_id,
            input.board_id,
        )
        .await
        .map_err(ask_lane_error)?;
        copilot::ensure_ask_card_type_tx(&mut tx, tenant)
            .await
            .map_err(ask_lane_error)?;
        tx.commit().await?;
        (seat, lane)
    };

    // ── the question card, bound to the seat's active job binding ───────────────────────────
    let created = invoke(
        &state.pool,
        registry(),
        tenant,
        caller_request(
            &state,
            &caller,
            "cards.create",
            json!({
                "board_id": lane.board_id,
                "list_id": lane.list_id,
                "name": format!("Question: {}", summarize(&body, 120)),
                "description": body.clone(),
                "card_type_code": copilot::ASK_CARD_TYPE_CODE,
                "job_binding_id": seat.binding_id,
                "meta": {
                    "conversation_id": conversation_id,
                    "ask": {
                        "conversation_id": conversation_id,
                        "position_id": seat.position_id,
                        "job_binding_id": seat.binding_id,
                    }
                }
            }),
            None,
        ),
    )
    .await
    .map_err(ApiError::from_action)?;
    let created_output = created.body.get("output").unwrap_or(&created.body);
    let card_id = created_output
        .get("id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| ApiError::internal("cards.create returned no card id"))?;
    let card_version = created_output
        .get("version")
        .and_then(Value::as_i64)
        .ok_or_else(|| ApiError::internal("cards.create returned no card version"))?;

    // ── the question artefact `cards.assign` requires ───────────────────────────────────────
    let artifact_id = {
        let mut tx = begin(&state, tenant).await?;
        let artifact = conveyor_store::architecture::create_artifact_tx(
            &mut tx,
            tenant,
            &conveyor_store::architecture::NewArtifact {
                project_id: Some(lane.project_id),
                artifact_type_id: None,
                phase_code: "preliminary".to_owned(),
                plateau: "psa".to_owned(),
                artifact_kind: "catalog".to_owned(),
                title: format!("Board question: {}", summarize(&body, 120)),
                change_initiative: None,
                purpose: Some(body.clone()),
                stakeholders: None,
                scope: Some(format!("conversation:{conversation_id}")),
                document_id: None,
                contract_id: None,
                meta: Some(json!({
                    "role": "board_question",
                    "conversation_id": conversation_id.to_string(),
                    "card_id": card_id.to_string(),
                    "position_id": seat.position_id.to_string(),
                    "job_binding_id": seat.binding_id.to_string(),
                    "question": summarize(&body, 500),
                })),
                author_id: Some(caller_user),
            },
            &[],
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "creating the board question artefact");
            ApiError::internal("the question artefact could not be created")
        })?;
        tx.commit().await?;
        artifact.id
    };

    // ── the user turn lands before the run starts, so the answer can never precede it ───────
    {
        let mut tx = begin(&state, tenant).await?;
        let turn = copilot::append_turn_tx(
            &mut tx,
            tenant,
            &NewTurn {
                conversation_id,
                role: "user".to_owned(),
                body: body.clone(),
                meta: json!({}),
                trace_id: None,
            },
        )
        .await?;
        outbox::append(
            &mut tx,
            tenant,
            &copilot::conversation_turn_event(&turn, Some(card_id), None),
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "appending the board question event");
            ApiError::internal("the question could not be published")
        })?;
        tx.commit().await?;
    }

    // ── the handoff starts the bound run (cards.assign semantics) ───────────────────────────
    let acceptance = vec![
        "Answer the question in the conversation".to_owned(),
        format!("The answer is written back to conversation {conversation_id}"),
    ];
    let assigned = invoke(
        &state.pool,
        registry(),
        tenant,
        caller_request(
            &state,
            &caller,
            "cards.assign",
            json!({
                "card_id": card_id,
                "job_binding_id": seat.binding_id,
                "note": body,
                "acceptance": acceptance,
                "artifact_ids": [artifact_id],
                "meta": {
                    "conversation_id": conversation_id.to_string(),
                    "position_id": seat.position_id.to_string(),
                    "job_binding_id": seat.binding_id.to_string(),
                    "ask": true
                }
            }),
            Some(Precondition::Version(card_version)),
        ),
    )
    .await
    .map_err(ApiError::from_action)?;
    let assigned_output = assigned.body.get("output").unwrap_or(&assigned.body);
    let run_id = assigned_output
        .get("run")
        .and_then(|run| run.get("id"))
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| ApiError::internal("cards.assign returned no run id"))?;

    // ── the conversation↔card/run link ──────────────────────────────────────────────────────
    {
        let mut tx = begin(&state, tenant).await?;
        copilot::record_ask_link_tx(
            &mut tx,
            tenant,
            conversation_id,
            card_id,
            run_id,
            seat.position_id,
        )
        .await?;
        tx.commit().await?;
    }

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "conversation_id": conversation_id,
            "card_id": card_id,
            "run_id": run_id,
            "status": "queued",
        })),
    ))
}
