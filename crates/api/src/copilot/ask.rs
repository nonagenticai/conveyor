#![forbid(unsafe_code)]
//! S7.2 — the asynchronous board question (`POST /api/copilot/conversations/{id}/ask`).
//!
//! SPEC_V2 §6.9: "an asynchronous question from the rail creates a card assigned to the addressed
//! agent's binding and the answer returns to the conversation." The board is the async channel —
//! no `message`/`message_thread` row is written (D92/D93).
//!
//! One request, one question, in order (CD-5.2):
//!
//! 1. every refusal that needs no write is decided in one read-only transaction: ownership (a
//!    foreign conversation is the same `404` as an absent one), archived `409`, the seat
//!    (`position_id` override or the conversation's own position; `403 seat_unresolved`), the
//!    lane and the standard card type (`422 lane_unresolved`); the tenant `turn` cap is checked
//!    after the ownership/archived checks and before any write (`429`);
//! 2. the question card is created as the catalogue's `meeting_action` type under the signed-in
//!    caller's own authority (`cards.create`, CD-5.1 — never `Authority::Internal` or a seat);
//! 3. a `board_question` architecture artefact carries the question (`cards.assign` requires an
//!    artefact id);
//! 4. the handoff (`cards.assign`: note = question, acceptance = answer in the conversation,
//!    binding = the seat's active binding) starts the bound run through the one run-creation
//!    path; a refusal in steps 2–4 cleans up the card/artefact best-effort and is returned
//!    unchanged;
//! 5. the final transaction appends the user turn, records the conversation↔card/run link
//!    (`record_ask_link_tx`) and emits the `conversation:{id}` event. The user turn is never
//!    written before `cards.assign` succeeds, so a retry after a refusal appends exactly one user
//!    turn; if this transaction fails after the run was queued it is retried once and the
//!    residual is logged.
//!
//! The question card and its bound run are linked to the conversation on both rows. The answer
//! write-back lives in the run-finish transaction (`crates/actions/src/executor/mod.rs`): success,
//! terminal failure, and the escalation notice while the run parks `waiting_approval` all write
//! exactly one assistant turn per run (and `conversation:{id}` event) through the shared helper.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::{
    Authority, InvokeRequest, Precondition, enforce_usage_quota_for, invoke, registry,
};
use conveyor_domain::ListKind;
use conveyor_store::copilot::{self, AskLaneError};
use conveyor_store::outbox;

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::memory::Bounded;
use crate::state::AppState;

use super::begin;
use super::turns;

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
    /// Optional client turn key for a retried question (#3765 P5).
    #[serde(default)]
    pub client_turn_id: Option<String>,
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
    if let AskLaneError::CardTypeUnavailable(detail) = &error {
        tracing::error!(%detail, "the board question card type is unavailable");
    }
    match error {
        AskLaneError::Database(error) => ApiError::from(error),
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

/// Create the `board_question` artefact `cards.assign` requires; returns `(id, version)` so a
/// later failure can delete it best-effort.
#[allow(clippy::too_many_arguments)]
async fn create_question_artifact(
    state: &AppState,
    tenant: conveyor_store::TenantId,
    caller_user: Uuid,
    conversation_id: Uuid,
    card_id: Uuid,
    seat: &copilot::ConversationSeat,
    body: &str,
    project_id: Uuid,
) -> Result<(Uuid, i64), ApiError> {
    let mut tx = begin(state, tenant).await?;
    let artifact = conveyor_store::architecture::create_artifact_tx(
        &mut tx,
        tenant,
        &conveyor_store::architecture::NewArtifact {
            project_id: Some(project_id),
            artifact_type_id: None,
            phase_code: "preliminary".to_owned(),
            plateau: "psa".to_owned(),
            artifact_kind: "catalog".to_owned(),
            title: format!("Board question: {}", summarize(body, 120)),
            change_initiative: None,
            purpose: Some(body.to_owned()),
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
                "question": summarize(body, 500),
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
    Ok((artifact.id, artifact.version))
}

/// Best-effort cleanup of the question card after a step 3–4 refusal: move it to the board's
/// archive lane through the same store transition `cards.archive` uses (the action itself is
/// destructive and gated, which a failed ask must not open). Any failure is logged, never
/// returned, so the original refusal reaches the caller unchanged.
async fn cleanup_question_card(state: &AppState, tenant: conveyor_store::TenantId, card_id: Uuid) {
    let outcome: Result<(), ApiError> = async {
        let mut tx = begin(state, tenant).await?;
        let Some(record) =
            conveyor_store::card::get_card_record_tx(&mut tx, tenant, card_id).await?
        else {
            return Ok(());
        };
        if record.card.archived_at.is_some() {
            return Ok(());
        }
        let Some(archive) = conveyor_store::list::list_of_kind_tx(
            &mut tx,
            tenant,
            record.card.board_id,
            ListKind::Archive,
        )
        .await
        .map_err(|error| ApiError::internal(format!("read the archive lane: {error}")))?
        else {
            return Err(ApiError::internal("the board has no archive lane"));
        };
        let expected = record.card.version;
        let stamped = record
            .card
            .clone()
            .archive(&archive.list, chrono::Utc::now())
            .map_err(|error| ApiError::internal(format!("archive the card: {error}")))?;
        let _ = conveyor_store::card::apply_card_transition_tx(&mut tx, tenant, &stamped, expected)
            .await?;
        tx.commit().await?;
        Ok(())
    }
    .await;
    if let Err(error) = outcome {
        tracing::warn!(
            %card_id,
            detail = error.detail(),
            "board question cleanup: could not archive the orphan card"
        );
    }
}

/// Best-effort deletion of the question artefact after a `cards.assign` refusal; failure is
/// logged and never replaces the caller's refusal.
async fn cleanup_question_artifact(
    state: &AppState,
    tenant: conveyor_store::TenantId,
    artifact_id: Uuid,
    version: i64,
) {
    let outcome: Result<(), ApiError> = async {
        let mut tx = begin(state, tenant).await?;
        conveyor_store::architecture::delete_artifact_tx(&mut tx, tenant, artifact_id, version)
            .await
            .map_err(|error| {
                ApiError::internal(format!("delete the question artefact: {error}"))
            })?;
        tx.commit().await?;
        Ok(())
    }
    .await;
    if let Err(error) = outcome {
        tracing::warn!(
            %artifact_id,
            detail = error.detail(),
            "board question cleanup: could not delete the orphan artefact"
        );
    }
}

/// The final ask transaction: the user turn, the conversation↔card/run link, and the
/// `conversation:{id}` event commit together — or none of them does.
///
/// The user turn is keyed on the run id (`append_ask_user_turn_tx`), so a retry after an
/// ambiguous commit error is a no-op: the first attempt's turn, link and event are already
/// committed together and the retry writes none of them a second time.
#[derive(Clone, Copy)]
struct FinalizeAsk<'a> {
    conversation_id: Uuid,
    card_id: Uuid,
    run_id: Uuid,
    position_id: Uuid,
    body: &'a str,
    client_key: Option<(&'a str, &'a str)>,
}

async fn finalize_ask_tx(
    state: &AppState,
    tenant: conveyor_store::TenantId,
    ask: FinalizeAsk<'_>,
) -> Result<(), ApiError> {
    let FinalizeAsk {
        conversation_id,
        card_id,
        run_id,
        position_id,
        body,
        client_key,
    } = ask;
    let mut tx = begin(state, tenant).await?;
    let Some(turn) =
        copilot::append_ask_user_turn_tx(&mut tx, tenant, conversation_id, run_id, body).await?
    else {
        tx.commit().await?;
        return Ok(());
    };
    if let Some((key, hash)) = client_key {
        copilot::set_turn_client_key_tx(&mut tx, tenant, turn.id, key, hash).await?;
    }
    copilot::record_ask_link_tx(
        &mut tx,
        tenant,
        conversation_id,
        card_id,
        run_id,
        position_id,
    )
    .await?;
    outbox::append_occurrence(
        &mut tx,
        tenant,
        &copilot::conversation_turn_event(&turn, Some(card_id), Some(run_id)),
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "appending the board question event");
        ApiError::internal("the question could not be published")
    })?;
    tx.commit().await?;
    Ok(())
}

/// `POST /api/copilot/conversations/{id}/ask` — queue a question on the board for the seat's
/// agent binding; the bound run's answer returns to the conversation.
///
/// The card and run are created under the signed-in caller's own authority: a member without
/// `cards:write` gets the action's `403 action-forbidden` before any write.
#[utoipa::path(
    post,
    path = "/api/copilot/conversations/{id}/ask",
    tag = "copilot",
    params(("id" = Uuid, Path, description = "The conversation id")),
    request_body = AskIn,
    responses(
        (status = 202, description = "Accepted: the question card and bound run are queued"),
        (status = 401, description = "No credential, or one that is refused", body = crate::error::ProblemDetail),
        (status = 403, description = "The licence does not permit this tenant, no seat resolves for the question, or the caller lacks cards:write", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation for this caller in this tenant", body = crate::error::ProblemDetail),
        (status = 409, description = "The conversation is archived", body = crate::error::ProblemDetail),
        (status = 422, description = "The body is invalid, the lane/card type cannot be resolved, or an action refused the handoff", body = crate::error::ProblemDetail),
        (status = 429, description = "The tenant has reached its licence cap for turns", body = crate::error::ProblemDetail)
    )
)]
pub async fn ask(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(conversation_id): Path<Uuid>,
    Bounded(input): Bounded<AskIn>,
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
    let client_key = turns::normalise_client_key(input.client_turn_id.as_deref())?;
    let request_hash = turns::request_hash(&body);
    let client_key = client_key.as_deref();

    // ── (1) read-only validation: ownership 404, archived 409, seat 403, lane/card-type 422 ──
    let (seat, lane, card_type_installed) = {
        let mut tx = conveyor_store::begin_scoped_read_only(&state.pool, tenant).await?;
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
        // The standard `meeting_action` card type must already exist or be installable from the
        // embedded catalogue. This read-only check refuses an unavailable type before any write;
        // an installable-but-absent row is installed after the quota check, before the card.
        let card_type_installed = match conveyor_store::board::get_card_type_by_code_tx(
            &mut tx,
            tenant,
            copilot::ASK_CARD_TYPE_CODE,
        )
        .await
        {
            Ok(Some(_)) => true,
            Ok(None) => {
                let installable =
                    conveyor_store::seed::catalogue_export()
                        .ok()
                        .is_some_and(|export| {
                            export.card_types.iter().any(|card_type| {
                                card_type.code.as_str() == copilot::ASK_CARD_TYPE_CODE
                            })
                        });
                if !installable {
                    return Err(ask_lane_error(AskLaneError::CardTypeUnavailable(format!(
                        "`{}` is not in seed/catalogue.json",
                        copilot::ASK_CARD_TYPE_CODE
                    ))));
                }
                false
            }
            Err(conveyor_store::board::BoardStoreError::Database(error)) => {
                return Err(ApiError::from(error));
            }
            Err(error) => {
                tracing::error!(%error, "reading the board question card type");
                return Err(ApiError::internal(
                    "the question card type could not be read",
                ));
            }
        };
        tx.rollback().await?;
        (seat, lane, card_type_installed)
    };

    // #3765 P5: a retried ask carrying the same client turn key replays the accepted question
    // before the quota check and before any card or run write.
    if let Some(key) = client_key {
        let mut tx = begin(&state, tenant).await?;
        let conversation = copilot::conversation(&mut tx, tenant, conversation_id)
            .await?
            .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
        if let Some(existing) =
            copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation_id, key).await?
        {
            let stored = copilot::turn_request_hash_tx(&mut tx, tenant, existing.id).await?;
            if stored.as_deref() != Some(request_hash.as_str()) {
                tx.rollback().await?;
                return Err(turns::idempotency_conflict(key));
            }
            let run_id = existing
                .meta
                .get("ask_run_id")
                .and_then(Value::as_str)
                .and_then(|raw| Uuid::parse_str(raw).ok());
            let card_id = run_id.and_then(|run_id| {
                conversation
                    .meta
                    .get("asks")
                    .and_then(|asks| asks.get(run_id.to_string()))
                    .and_then(|ask| ask.get("card_id"))
                    .and_then(Value::as_str)
                    .and_then(|raw| Uuid::parse_str(raw).ok())
            });
            tx.commit().await?;
            return Ok((
                StatusCode::ACCEPTED,
                Json(json!({
                    "conversation_id": conversation_id,
                    "card_id": card_id,
                    "run_id": run_id,
                    "status": "queued",
                    "turn_id": existing.id,
                    "replay": true,
                })),
            ));
        }
        tx.rollback().await?;
    }

    // #2443 P2: the tenant-wide `turn` cap holds BEFORE the user turn append (and before any
    // card or run write), exactly as `append_user_turn` checks it on the turns route. It sits
    // after the ownership/archived/seat/lane refusals so an unknown or archived conversation is
    // never answered `429`; a refused ask writes no turn, card, run or charge.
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

    if !card_type_installed {
        let mut tx = begin(&state, tenant).await?;
        copilot::ensure_ask_card_type_tx(&mut tx, tenant)
            .await
            .map_err(ask_lane_error)?;
        tx.commit().await?;
    }

    // ── (2) the question card, bound to the seat's active job binding ────────────────────────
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
    let Some(card_id) = created_output
        .get("id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        tracing::error!("cards.create returned no card id");
        return Err(ApiError::internal("cards.create returned no card id"));
    };
    let Some(card_version) = created_output.get("version").and_then(Value::as_i64) else {
        cleanup_question_card(&state, tenant, card_id).await;
        return Err(ApiError::internal("cards.create returned no card version"));
    };

    // ── (3) the question artefact `cards.assign` requires ────────────────────────────────────
    let (artifact_id, artifact_version) = match create_question_artifact(
        &state,
        tenant,
        caller_user,
        conversation_id,
        card_id,
        &seat,
        &body,
        lane.project_id,
    )
    .await
    {
        Ok(artifact) => artifact,
        Err(error) => {
            cleanup_question_card(&state, tenant, card_id).await;
            return Err(error);
        }
    };

    // ── (4) the handoff starts the bound run (cards.assign semantics) ────────────────────────
    let acceptance = vec![
        "Answer the question in the conversation".to_owned(),
        format!("The answer is written back to conversation {conversation_id}"),
    ];
    let assigned = match invoke(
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
                "note": body.clone(),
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
    {
        Ok(assigned) => assigned,
        Err(error) => {
            // The refusal is returned unchanged; the card and artefact are cleaned up best-effort
            // so a refused ask leaves no orphan board question.
            cleanup_question_artifact(&state, tenant, artifact_id, artifact_version).await;
            cleanup_question_card(&state, tenant, card_id).await;
            return Err(ApiError::from_action(error));
        }
    };
    let assigned_output = assigned.body.get("output").unwrap_or(&assigned.body);
    let Some(run_id) = assigned_output
        .get("run")
        .and_then(|run| run.get("id"))
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
    else {
        tracing::error!(%card_id, "cards.assign returned no run id");
        return Err(ApiError::internal("cards.assign returned no run id"));
    };

    // ── (5) the final tx: user turn, link and event together, retried once after queueing ────
    let finalize = FinalizeAsk {
        conversation_id,
        card_id,
        run_id,
        position_id: seat.position_id,
        body: &body,
        client_key: client_key.map(|key| (key, request_hash.as_str())),
    };
    if let Err(error) = finalize_ask_tx(&state, tenant, finalize).await {
        tracing::warn!(
            conversation = %conversation_id,
            %card_id,
            %run_id,
            detail = error.detail(),
            "board question final transaction failed after the run was queued; retrying once"
        );
        if let Err(residual) = finalize_ask_tx(&state, tenant, finalize).await {
            tracing::error!(
                conversation = %conversation_id,
                %card_id,
                %run_id,
                detail = residual.detail(),
                "board question final transaction failed after retry; the queued run is left without its user turn/link"
            );
            return Err(residual);
        }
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
