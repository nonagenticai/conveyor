#![forbid(unsafe_code)]
//! The turn runner (S10 §5.4, §6 step 9).
//!
//! One user turn → the model (`completions.create`, through the registry engine) → validate → either
//! invoke the action or raise a proposal → repeat, at most [`MAX_ROUNDS`] times. Only the terminal
//! turn is durable: the assistant row is inserted `streaming`, and the terminal `meta`, the proposal
//! (when there is one) and the `conversation_turn.created` event all commit in **one** transaction
//! (S10-D4). A crash therefore leaves `streaming`, which `copilot.turn.reap` marks `interrupted` —
//! never a turn claiming an effect that did not commit.
//!
//! The model is never handed a tool outside the caller's surface, and a tool it asks for anyway ends
//! the turn `refused` — the refusal names the tool, because the model is the caller's own agent, not
//! an untrusted third party.

use std::time::Duration;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use conveyor_actions::agent_surface;
use conveyor_actions::integrations::inference::{ChatMessage, CompletionIn};
use conveyor_actions::spec::{ActionSpec, Effect};
use conveyor_actions::{
    ActionError, Authority, InvokeRequest, enforce_usage_quota_for, invoke, registry,
};
use conveyor_auth::{ChannelAuthority, PrincipalKind, Role, ScopePolicy};
use conveyor_domain::copilot::{
    MAX_ROUNDS, ModelRun, QueuedTurn, SurfaceRef, ToolCallRecord, TurnError, TurnMeta, TurnStatus,
};
use conveyor_store::TenantId;
use conveyor_store::context_manifest::{ContextAnchor, NewContextCall, record_anchor_call_tx};
use conveyor_store::copilot::{self, ConversationSeat, NewTurn, SeatError};
use conveyor_store::outbox::{self, NewEvent};

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::memory::Bounded;
use crate::state::AppState;

use super::conversations::turn_out;
use super::{agui, begin, proposal};

/// The history window handed to the model (S10 open question 3).
pub const MAX_HISTORY: i64 = 20;

/// The most characters of one tool result the model sees.
pub const TOOL_RESULT_CHARS: usize = 4_000;

/// The catalogue pin the copilot compiles its system message from (SPEC D27).
pub const SYSTEM_PROMPT_REF: &str = "copilot_system@1";

/// The seed text behind `copilot_system@1` (the prompt audit reads the same copy).
pub use conveyor_actions::prompt_audit::COPILOT_SYSTEM_PROMPT as SYSTEM_PROMPT;

/// The turn request.
#[derive(Clone, Debug, Deserialize, utoipa::ToSchema)]
pub struct TurnIn {
    /// The user's message.
    pub body: String,
    /// Optional client turn key (also accepted as the `Idempotency-Key` header).
    #[serde(default)]
    pub client_turn_id: Option<String>,
}

/// The request shape the turn route actually accepts (kept apart from [`TurnIn`] so the published
/// OpenAPI schema of the legacy request does not drift): the legacy `{body}` and the standard
/// AG-UI `RunAgentInput` (`threadId`, `runId`, `messages`).
#[derive(Clone, Debug, Deserialize)]
pub struct TurnRequest {
    #[serde(default)]
    body: Option<String>,
    /// Optional client turn key (also accepted as the `Idempotency-Key` header); #3765.
    #[serde(default)]
    client_turn_id: Option<String>,
    #[serde(rename = "threadId", default)]
    thread_id: Option<String>,
    #[serde(rename = "runId", default)]
    run_id: Option<String>,
    #[serde(default)]
    messages: Vec<Value>,
}

impl TurnRequest {
    /// Whether this request carries the standard AG-UI `RunAgentInput` shape rather than the
    /// legacy `{body}` shape.
    fn is_run_agent_input(&self) -> bool {
        !self.messages.is_empty() || self.thread_id.is_some() || self.run_id.is_some()
    }

    /// Map either request shape to the turn body and the client-supplied run id (P6): the last
    /// user message is the turn body, and `runId` seeds the deterministic `msg-<run_id>`.
    fn resolve(&self) -> Result<(String, Option<String>), ApiError> {
        let body = match self.body.as_deref() {
            Some(body) if !body.trim().is_empty() => body.to_owned(),
            _ => self.last_user_message(),
        };
        if body.trim().is_empty() {
            return Err(ApiError::bad_request("body: must not be empty"));
        }
        let run_id = self
            .run_id
            .as_deref()
            .filter(|run| !run.is_empty())
            .map(str::to_owned);
        Ok((body, run_id))
    }

    fn last_user_message(&self) -> String {
        let Some(message) = self
            .messages
            .iter()
            .rev()
            .find(|message| message.get("role").and_then(Value::as_str) == Some("user"))
        else {
            return String::new();
        };
        content_text(&message["content"])
    }
}

/// `?mode=async` — accept the turn, queue `copilot.turn.drain`, answer before the model runs.
///
/// The default (`mode` absent or `sync`) keeps the original contract: the request runs the turn
/// and answers with its terminal state. `?agui=1` (or `Accept: application/agui+json`) selects
/// the AG-UI 1.0 serializer; the legacy response stays the default and byte-stable.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TurnMode {
    /// `async` or `sync`; anything else is refused.
    #[serde(default)]
    pub mode: Option<String>,
    /// `1` selects the AG-UI 1.0 serializer (P6).
    #[serde(default)]
    pub agui: Option<String>,
}

impl TurnMode {
    /// Whether this request asks for asynchronous acceptance.
    fn is_async(&self) -> Result<bool, ApiError> {
        match self.mode.as_deref() {
            None | Some("sync") => Ok(false),
            Some("async") => Ok(true),
            Some(other) => Err(ApiError::bad_request(format!(
                "mode: must be sync or async, not {other}"
            ))),
        }
    }

    /// Whether the request explicitly selects the AG-UI 1.0 serializer (`?agui=1` or the v1
    /// media type in `Accept`).
    fn wants_v1(&self, headers: &axum::http::HeaderMap) -> bool {
        let by_query = matches!(self.agui.as_deref(), Some("1") | Some("true"));
        let by_accept = headers
            .get_all(axum::http::header::ACCEPT)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .any(|value| {
                value.contains(agui::AGUI_V1_MEDIA_TYPE)
                    || value.contains("application/vnd.agui+json")
            });
        by_query || by_accept
    }
}

/// Everything a turn needs that survives the request: the pool, the app key and the caller's
/// authority.
///
/// The HTTP path builds it from a [`Caller`]; `copilot.turn.drain` rebuilds it from the turn's
/// stored actor and the tenant's **current** policy and channel grants — an override that revoked
/// a scope while the turn was queued takes effect, exactly as `proposal::execute` does.
#[derive(Clone)]
pub struct TurnContext {
    /// The runtime pool.
    pub pool: PgPool,
    /// `APP_KEY` — the licence and the executor's action context.
    pub app_key: String,
    /// The tenant this turn acts in.
    pub tenant: TenantId,
    /// The acting user.
    pub actor_id: Uuid,
    /// Who the credential belongs to (`user | agent | service`).
    pub actor_kind: PrincipalKind,
    /// The role the caller held at acceptance.
    pub role: Role,
    /// The tenant's stored scope overrides, read at run time.
    pub policy: ScopePolicy,
    /// The machine connector, when the caller is one.
    pub channel: Option<ChannelAuthority>,
    /// The caller's trace id (`X-Request-Id`), propagated to the turn's invocations.
    pub trace_id: Option<String>,
}

impl TurnContext {
    /// The context of the request that is about to run the turn inline.
    pub fn from_caller(state: &AppState, caller: &Caller) -> Self {
        Self {
            pool: state.pool.clone(),
            app_key: state.config.app_key.clone(),
            tenant: caller.tenant,
            actor_id: caller.principal.user_id.as_uuid(),
            actor_kind: caller.principal.kind,
            role: caller.role,
            policy: caller.policy.clone(),
            channel: caller.channel.clone(),
            trace_id: None,
        }
    }

    /// Attach the caller's trace id to every invocation this turn makes.
    fn with_trace_id(mut self, trace_id: Option<&str>) -> Self {
        self.trace_id = trace_id.map(str::to_owned);
        self
    }

    /// The authority the engine binds for every invocation this turn makes.
    fn authority(&self) -> Authority {
        match &self.channel {
            Some(channel) => Authority::Channel(channel.clone()),
            None => Authority::Role,
        }
    }
}

/// `POST /api/copilot/conversations/{id}/turns` — append a user turn and run the copilot's answer.
///
/// With `?mode=async` the turn is recorded and queued, and the route answers `202` before the
/// model runs; `copilot.turn.drain` finishes it and publishes the terminal turn on the
/// conversation topic.
#[utoipa::path(
    post,
    path = "/api/copilot/conversations/{id}/turns",
    tag = "copilot",
    params(
        ("id" = Uuid, Path, description = "The conversation id"),
        ("mode" = Option<String>, Query, description = "`sync` (default) or `async`")
    ),
    request_body = TurnIn,
    responses(
        (status = 201, description = "The assistant turn, terminal"),
        (status = 202, description = "Accepted: `copilot.turn.drain` will run the turn"),
        (status = 400, description = "An empty body or an unknown mode", body = crate::error::ProblemDetail),
        (status = 404, description = "No such conversation in this tenant", body = crate::error::ProblemDetail),
        (status = 409, description = "The conversation is archived", body = crate::error::ProblemDetail)
    )
)]
pub async fn create(
    State(state): State<AppState>,
    caller: Caller,
    _licence: RequireLicence,
    Path(conversation_id): Path<Uuid>,
    Query(mode): Query<TurnMode>,
    headers: HeaderMap,
    Bounded(input): Bounded<TurnRequest>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let (body, run_id) = input.resolve()?;
    let run_agent_input = input.is_run_agent_input();
    let queued = mode.is_async()?;
    let raw_client_key = input.client_turn_id.as_deref().or_else(|| {
        headers
            .get("idempotency-key")
            .and_then(|value| value.to_str().ok())
    });
    let client_key = normalise_client_key(raw_client_key)?;
    let admission = append_user_turn(
        &state,
        &caller,
        conversation_id,
        &body,
        queued,
        client_key.as_deref(),
    )
    .await?;
    let accepted = match admission {
        Admission::Accepted(accepted) => accepted,
        Admission::Replay(turn) => {
            let status = turn
                .meta
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or("streaming")
                .to_owned();
            if queued || status == "streaming" {
                return Ok((
                    StatusCode::ACCEPTED,
                    Json(json!({
                        "conversation": conversation_id,
                        "turn_id": turn.id,
                        "status": status,
                    })),
                ));
            }
            let proposal_id = turn
                .meta
                .get("approval_id")
                .and_then(Value::as_str)
                .and_then(|raw| Uuid::parse_str(raw).ok());
            return Ok((
                StatusCode::CREATED,
                Json(json!({
                    "conversation": conversation_id,
                    "turn": turn_out(&turn),
                    "proposal_id": proposal_id,
                })),
            ));
        }
    };
    if queued {
        return Ok((
            StatusCode::ACCEPTED,
            Json(json!({
                "conversation": conversation_id,
                "turn_id": accepted.turn_id,
                "status": TurnStatus::Streaming.as_str(),
            })),
        ));
    }
    let finished = run_accepted_turn(&state, &caller, conversation_id, &accepted).await?;
    if mode.wants_v1(&headers) {
        return Ok((
            StatusCode::OK,
            Json(Value::Array(
                v1_response(
                    &state,
                    &caller,
                    conversation_id,
                    &finished,
                    input.thread_id.as_deref(),
                    run_id.as_deref(),
                )
                .await,
            )),
        ));
    }
    // A standard `RunAgentInput` request without the v1 selector gets the legacy eight-type
    // adapter frames by default — byte for byte what `agui::frames` has always produced (P3/P6).
    if run_agent_input {
        let meta = TurnMeta::from_value(&finished.turn.meta);
        return Ok((
            StatusCode::OK,
            Json(Value::Array(agui::frames(finished.turn.id, &meta))),
        ));
    }
    // A failed turn is durable AND reported: the row records the failure, and the response is the
    // RFC 9457 problem the same failure would produce anywhere else (S10 §7 f).
    if let Some((code, status, detail)) = finished.failure {
        let status = StatusCode::from_u16(status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
        return Err(ApiError::new(
            status,
            code,
            format!("{detail} (turn {} recorded as failed)", accepted.turn_id),
        ));
    }
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "conversation": conversation_id,
            "turn": turn_out(&finished.turn),
            "proposal_id": finished.proposal_id,
        })),
    ))
}

/// Serialize a finished turn into the AG-UI 1.0 event sequence for the v1 route selector (P6).
/// A failed turn still answers the stream with a terminal `RUN_ERROR` (P4/P8).
async fn v1_response(
    state: &AppState,
    caller: &Caller,
    conversation_id: Uuid,
    finished: &Finished,
    thread_id: Option<&str>,
    run_id: Option<&str>,
) -> Vec<Value> {
    let meta = TurnMeta::from_value(&finished.turn.meta);
    let actions = v1_surface_actions(state, caller, &meta).await;
    let conversation = conversation_id.to_string();
    let input = agui::V1Input {
        conversation_id: &conversation,
        thread_id,
        run_id,
        actions: &actions,
        citations: &[],
        surface_changed: meta.surface.is_some(),
        withheld: &[],
    };
    agui::v1_frames(finished.turn.id, &meta, &finished.turn.body, &input)
}

/// The declared action names of the turn's surface for the v1 state snapshot, hydrated from the
/// live rows. A read failure leaves the action list empty rather than failing a finished turn.
async fn v1_surface_actions(
    state: &AppState,
    caller: &Caller,
    meta: &TurnMeta,
) -> Vec<agui::SurfaceActions> {
    let Some(surface_ref) = &meta.surface else {
        return Vec::new();
    };
    let mut tx = match begin_with(&state.pool, caller.tenant).await {
        Ok(tx) => tx,
        Err(error) => {
            tracing::warn!(%error, "copilot: could not read the v1 surface actions");
            return Vec::new();
        }
    };
    let document =
        conveyor_actions::surfaces::hydrate_surface_tx(&mut tx, caller.tenant, surface_ref).await;
    let _ = tx.commit().await;
    match document {
        Ok(Some(document)) => vec![agui::SurfaceActions {
            surface_id: surface_ref.surface_id.clone(),
            actions: agui::declared_action_names(&document),
        }],
        Ok(None) => Vec::new(),
        Err(error) => {
            tracing::warn!(%error, "copilot: could not hydrate the v1 surface");
            Vec::new()
        }
    }
}

/// One turn accepted into a conversation: the streaming assistant row its runner finishes.
pub(crate) struct AcceptedTurn {
    pub(crate) turn_id: Uuid,
    pub(crate) project_id: Option<Uuid>,
}

/// The outcome of admitting a request: a fresh accepted turn or the stored turn a client key
/// already identifies (#3765).
pub(crate) enum Admission {
    Accepted(AcceptedTurn),
    Replay(copilot::Turn),
}

/// The longest accepted client turn key.
pub const CLIENT_TURN_ID_MAX_CHARS: usize = 255;

/// How long a completed turn keeps its client key before the reap sweep prunes it (#3765 P7).
pub const CLIENT_KEY_RETENTION_SECS: i64 = 7 * 24 * 3600;

/// Validate a client turn key: trimmed, non-empty, at most [`CLIENT_TURN_ID_MAX_CHARS`].
pub(crate) fn normalise_client_key(raw: Option<&str>) -> Result<Option<String>, ApiError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let key = raw.trim();
    if key.is_empty() || key.chars().count() > CLIENT_TURN_ID_MAX_CHARS {
        return Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "client_turn_id_invalid",
            format!("client_turn_id must be 1..={CLIENT_TURN_ID_MAX_CHARS} characters"),
        ));
    }
    Ok(Some(key.to_owned()))
}

/// A stable request hash for one turn body, stored beside the key to refuse a changed body.
pub(crate) fn request_hash(body: &str) -> String {
    let digest = Sha256::digest(format!("copilot-turn:v1:{body}").as_bytes());
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub(crate) fn idempotency_conflict(key: &str) -> ApiError {
    ApiError::new(
        StatusCode::CONFLICT,
        "idempotency_key_conflict",
        format!("client_turn_id {key:?} was already used with a different body"),
    )
}

/// Append a user turn and its streaming assistant twin (and, when `queued`, the drain job) in
/// one transaction, after the quota and ownership checks.
///
/// Shared by `POST /api/copilot/conversations/{id}/turns` and the surface action transport
/// (`POST …/surface/actions` for `submit`/`feedback`), so a surface-driven message is accepted
/// exactly like a written one and the model can answer it as usual.
pub(crate) async fn append_user_turn(
    state: &AppState,
    caller: &Caller,
    conversation_id: Uuid,
    body: &str,
    queued: bool,
    client_key: Option<&str>,
) -> Result<Admission, ApiError> {
    if body.trim().is_empty() {
        return Err(ApiError::bad_request("body: must not be empty"));
    }
    let tenant = caller.tenant;
    let hash = request_hash(body);

    // #3765: a retry carrying the same client turn key replays the turn already accepted, and
    // the lookup runs before the quota check and before any metering.
    if let Some(key) = client_key
        && let Some(existing) =
            replay_existing_turn(state, caller, conversation_id, key, &hash).await?
    {
        return Ok(Admission::Replay(existing));
    }

    // #2443 P2: the tenant-wide `turn` cap must hold BEFORE `conversation_turn` append, which
    // writes the turn row and its `usage_event` in its own transaction. Checking here refuses a
    // turn at the cap with no row and no charge — the sync run and the `?mode=async` acceptance
    // alike — instead of letting the later `invoke` gate refuse an already-charged turn.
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

    // One transaction: the user turn, the assistant turn and — in async mode — the drain job.
    // A conversation is per user; another user's id is answered exactly like an absent one.
    let mut tx = begin(state, tenant).await?;
    let conversation = copilot::conversation(&mut tx, tenant, conversation_id)
        .await?
        .filter(|conversation| {
            conversation.user_id.is_none()
                || conversation.user_id == Some(caller.principal.user_id.as_uuid())
        })
        .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
    if let Some(key) = client_key {
        // Serialise admission on the conversation row before re-checking the key: the same
        // FOR UPDATE lock append_turn_tx takes, so two concurrent requests with one key see one
        // accepted turn and exactly one charge.
        sqlx::query("SELECT id FROM conversation WHERE tenant_id = $1 AND id = $2 FOR UPDATE")
            .bind(tenant.as_uuid())
            .bind(conversation_id)
            .fetch_optional(&mut *tx)
            .await?;
        if let Some(existing) =
            copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation_id, key).await?
        {
            let stored = copilot::turn_request_hash_tx(&mut tx, tenant, existing.id).await?;
            if stored.as_deref() != Some(hash.as_str()) {
                tx.rollback().await?;
                return Err(idempotency_conflict(key));
            }
            record_dedupe_hit(&mut tx, tenant, conversation_id, existing.id, key).await?;
            tx.commit().await?;
            return Ok(Admission::Replay(existing));
        }
    }
    copilot::append_turn_tx(
        &mut tx,
        tenant,
        &NewTurn {
            conversation_id,
            role: "user".to_owned(),
            body: body.to_owned(),
            meta: json!({}),
            trace_id: None,
        },
    )
    .await?;
    // An async turn stores the actor it will run as, so the sweep can re-enqueue it without a
    // second table. The authority itself is never stored: the drain re-reads the tenant's
    // current policy and channel grants.
    let meta = if queued {
        TurnMeta {
            status: TurnStatus::Streaming,
            queue: Some(QueuedTurn {
                actor_id: caller.principal.user_id.as_uuid(),
                actor_kind: caller.principal.kind.as_str().to_owned(),
                role: caller.role.as_str().to_owned(),
                project_id: conversation.project_id,
                redriven: false,
            }),
            ..TurnMeta::default()
        }
    } else {
        TurnMeta::streaming()
    };
    let assistant = copilot::append_turn_tx(
        &mut tx,
        tenant,
        &NewTurn {
            conversation_id,
            role: "assistant".to_owned(),
            body: String::new(),
            meta: meta.to_value(),
            trace_id: None,
        },
    )
    .await?;
    if let Some(key) = client_key {
        copilot::set_turn_client_key_tx(&mut tx, tenant, assistant.id, key, &hash).await?;
    }
    if queued {
        conveyor_store::jobs::enqueue_tx(
            &mut tx,
            tenant,
            "copilot.turn.drain",
            &format!("copilot.turn:{}", assistant.id),
            json!({
                "conversation_id": conversation_id,
                "turn_id": assistant.id,
                "project_id": conversation.project_id,
            }),
            None,
            3,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "enqueueing the copilot turn drain");
            ApiError::internal("the turn could not be queued")
        })?;
    }
    tx.commit().await?;
    Ok(Admission::Accepted(AcceptedTurn {
        turn_id: assistant.id,
        project_id: conversation.project_id,
    }))
}

/// Look up a stored turn by client key before the quota check; matches the body hash or refuses
/// a changed body, and records the dedupe hit without the body (#3765 P1/P2/P7).
async fn replay_existing_turn(
    state: &AppState,
    caller: &Caller,
    conversation_id: Uuid,
    key: &str,
    hash: &str,
) -> Result<Option<copilot::Turn>, ApiError> {
    let tenant = caller.tenant;
    let mut tx = begin(state, tenant).await?;
    copilot::conversation(&mut tx, tenant, conversation_id)
        .await?
        .filter(|conversation| {
            conversation.user_id.is_none()
                || conversation.user_id == Some(caller.principal.user_id.as_uuid())
        })
        .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
    let Some(existing) =
        copilot::find_turn_by_client_key_tx(&mut tx, tenant, conversation_id, key).await?
    else {
        tx.rollback().await?;
        return Ok(None);
    };
    let stored = copilot::turn_request_hash_tx(&mut tx, tenant, existing.id).await?;
    if stored.as_deref() != Some(hash) {
        tx.rollback().await?;
        return Err(idempotency_conflict(key));
    }
    record_dedupe_hit(&mut tx, tenant, conversation_id, existing.id, key).await?;
    tx.commit().await?;
    Ok(Some(existing))
}

/// Record one dedupe hit on the conversation's event stream — never the body or the reply.
async fn record_dedupe_hit(
    tx: &mut sqlx::PgConnection,
    tenant: TenantId,
    conversation_id: Uuid,
    turn_id: Uuid,
    client_key: &str,
) -> Result<(), ApiError> {
    outbox::append_occurrence(
        tx,
        tenant,
        &NewEvent {
            topic: format!("conversation:{conversation_id}"),
            event_type: "conversation_turn.dedupe_recorded".to_owned(),
            aggregate_type: "conversation_turn".to_owned(),
            aggregate_id: turn_id,
            payload: json!({
                "conversation_id": conversation_id,
                "turn_id": turn_id,
                "client_turn_id": client_key,
            }),
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "appending the dedupe-hit event");
        ApiError::internal("the dedupe hit could not be recorded")
    })?;
    Ok(())
}

/// Run an accepted turn to its terminal state and record it (the sync half shared by the turns
/// route and the surface action transport).
pub(crate) async fn run_accepted_turn(
    state: &AppState,
    caller: &Caller,
    conversation_id: Uuid,
    accepted: &AcceptedTurn,
) -> Result<Finished, ApiError> {
    run_accepted_turn_with_trace(state, caller, conversation_id, accepted, None).await
}

/// [`run_accepted_turn`] carrying the caller's trace id (`X-Request-Id`) into the turn's
/// invocations (the surface action transport propagates the request's trace id).
pub(crate) async fn run_accepted_turn_with_trace(
    state: &AppState,
    caller: &Caller,
    conversation_id: Uuid,
    accepted: &AcceptedTurn,
    trace_id: Option<&str>,
) -> Result<Finished, ApiError> {
    let ctx = TurnContext::from_caller(state, caller).with_trace_id(trace_id);
    let end = run(&ctx, conversation_id, accepted.turn_id, accepted.project_id).await;
    finish_turn(
        &ctx,
        conversation_id,
        accepted.turn_id,
        accepted.project_id,
        end,
    )
    .await
}

/// The terminal outcome of one turn, before it is reported.
pub(crate) struct Finished {
    pub(crate) turn: copilot::Turn,
    pub(crate) proposal_id: Option<Uuid>,
    pub(crate) failure: Option<(&'static str, u16, String)>,
}

/// Record a turn's terminal outcome: the terminal meta, the proposal (when there is one) and the
/// `conversation_turn.created` event, in **one** transaction (S10-D4). A loser of the terminal
/// write (a turn another writer already finished) publishes nothing.
async fn finish_turn(
    ctx: &TurnContext,
    conversation_id: Uuid,
    turn_id: Uuid,
    project_id: Option<Uuid>,
    end: End,
) -> Result<Finished, ApiError> {
    let tenant = ctx.tenant;
    let failure = match &end {
        End::Failed {
            code,
            status,
            detail,
            ..
        } => Some((*code, *status, detail.clone())),
        _ => None,
    };

    // One transaction: the terminal meta, the proposal (if any) and the event.
    let mut tx = begin_with(&ctx.pool, tenant).await?;
    let (mut meta, mut body, draft) = end.into_terminal();
    let mut proposal_id = None;
    if let Some(draft) = draft {
        let approval = proposal::create_tx(
            &mut tx,
            tenant,
            &proposal::ProposalRequest {
                conversation_id,
                turn_id,
                project_id,
                spec: draft.spec,
                input: draft.input,
                summary: draft.summary,
                proposer_id: ctx.actor_id,
                proposer_kind: ctx.actor_kind.as_actor_kind(),
                proposer_role: ctx.role,
                // Approvals never expire (owner ruling 2026-11-09): a tenant that refuses to answer
                // stalls its own project forever, and time must not silently kill a gate. Expiry
                // survives only as an explicit opt-in by a caller or a process step.
                expires_at: None,
            },
        )
        .await;
        match approval {
            Ok(approval) => {
                meta.approval_id = Some(approval.id);
                proposal_id = Some(approval.id);
            }
            // The engine's refusal is the answer: nothing was proposed, and the person reads why.
            Err(proposal::ProposalError::Refused(refused)) if refused.status < 500 => {
                meta.status = TurnStatus::Refused;
                meta.error = Some(TurnError {
                    kind: "/problems/copilot-refused".to_owned(),
                    status: refused.status,
                    detail: refused.detail.clone(),
                });
                body = refused.detail;
            }
            Err(error) => {
                tracing::error!(%error, "creating a copilot proposal");
                return Err(ApiError::internal("the proposal could not be recorded"));
            }
        }
    }
    // §6.9: the assistant turn is attributed to the conversation's position seat, when it has one.
    let position_id: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT position_id FROM conversation WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(conversation_id)
            .fetch_optional(&mut *tx)
            .await?;
    if let Some(Some(position_id)) = position_id {
        meta.position_id = Some(position_id);
    }
    let meta_value = meta.to_value();
    let Some(turn) = copilot::finish_turn_tx(&mut tx, tenant, turn_id, &body, &meta_value).await?
    else {
        // Another writer already finished this turn; never write a second outcome.
        tx.rollback().await?;
        return Err(ApiError::conflict("the turn was already finished"));
    };
    // #3765 P3: a failed or refused turn does not hold its client turn key, so a retry with the
    // same key starts a fresh turn; a completed or proposed turn keeps it for a replay.
    if matches!(
        meta.status,
        TurnStatus::Failed | TurnStatus::Refused | TurnStatus::Interrupted
    ) {
        copilot::release_turn_client_key_tx(&mut tx, tenant, turn_id).await?;
    }
    outbox::append_occurrence(
        &mut tx,
        tenant,
        &NewEvent {
            topic: format!("conversation:{conversation_id}"),
            event_type: "conversation_turn.created".to_owned(),
            aggregate_type: "conversation_turn".to_owned(),
            aggregate_id: turn.id,
            payload: json!({
                "conversation_id": conversation_id,
                "turn": turn_out(&turn),
                "proposal_id": proposal_id,
            }),
            correlation_id: None,
            causation_id: None,
        },
    )
    .await
    .map_err(|error| {
        tracing::error!(%error, "appending the conversation_turn.created event");
        ApiError::internal("the turn could not be published")
    })?;
    tx.commit().await?;

    Ok(Finished {
        turn,
        proposal_id,
        failure,
    })
}

/// A scoped transaction on a bare pool, for a turn that has no `AppState` (a drained job).
async fn begin_with(pool: &PgPool, tenant: TenantId) -> Result<super::ScopedTx, ApiError> {
    Ok(conveyor_store::begin_scoped(pool, tenant).await?)
}

/// `copilot.turn.drain` — run a turn accepted with `?mode=async` to its terminal state.
///
/// Idempotent on the stored status: a terminal turn is left alone with no model call, and
/// `finish_turn_tx` is guarded to `streaming`, so a racing second drain loses the terminal write
/// and publishes nothing (S10-D4).
///
/// The caller's authority is rebuilt here, not carried in the payload: the role and actor kind are
/// what the turn was accepted as, while the policy and the channel grants are the tenant's
/// **current** ones — an override that revoked a scope while the turn was queued takes effect,
/// exactly as `proposal::execute` does.
pub async fn drain(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    payload: &Value,
) -> Result<(), String> {
    let turn_id = payload["turn_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| "copilot.turn.drain: payload needs turn_id".to_owned())?;
    let conversation_id = payload["conversation_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| "copilot.turn.drain: payload needs conversation_id".to_owned())?;
    let project_id = payload["project_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok());

    let turn = {
        let mut tx = conveyor_store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| format!("begin: {error}"))?;
        let turn = copilot::turn(&mut tx, tenant, turn_id)
            .await
            .map_err(|error| format!("turn: {error}"))?;
        tx.commit()
            .await
            .map_err(|error| format!("commit: {error}"))?;
        turn
    };
    let Some(turn) = turn else {
        return Err(format!(
            "copilot.turn.drain: no turn {turn_id} in this tenant"
        ));
    };
    let meta = TurnMeta::from_value(&turn.meta);
    if meta.status != TurnStatus::Streaming {
        return Ok(());
    }
    let Some(queue) = meta.queue.clone() else {
        return Err(format!(
            "copilot.turn.drain: turn {turn_id} was not accepted asynchronously"
        ));
    };
    let role = Role::parse(&queue.role)
        .ok_or_else(|| format!("copilot.turn.drain: unknown role {}", queue.role))?;
    let actor_kind = PrincipalKind::parse(&queue.actor_kind).ok_or_else(|| {
        format!(
            "copilot.turn.drain: unknown actor kind {}",
            queue.actor_kind
        )
    })?;
    let policy = ScopePolicy::new(
        conveyor_store::rbac::policy_for(pool, tenant, role.as_str())
            .await
            .map_err(|error| format!("policy: {error}"))?,
    );
    let channel = if actor_kind.is_machine() {
        let overrides =
            conveyor_store::rbac::channel_policy_for(pool, tenant, conveyor_domain::channel::MCP)
                .await
                .map_err(|error| format!("channel policy: {error}"))?;
        Some(ChannelAuthority::new(
            conveyor_domain::channel::MCP,
            None,
            overrides,
        ))
    } else {
        None
    };
    let ctx = TurnContext {
        pool: pool.clone(),
        app_key: app_key.to_owned(),
        tenant,
        actor_id: queue.actor_id,
        actor_kind,
        role,
        policy,
        channel,
        trace_id: None,
    };

    let end = run(&ctx, conversation_id, turn_id, project_id).await;
    match finish_turn(&ctx, conversation_id, turn_id, project_id, end).await {
        Ok(finished) => {
            if let Some((code, status, detail)) = finished.failure {
                tracing::warn!(%turn_id, code, status, %detail, "copilot.turn.drain recorded a failed turn");
            }
            Ok(())
        }
        Err(error) => {
            // A loser of the terminal write is not a failure: another drain finished the turn.
            let terminal = {
                let mut tx = conveyor_store::begin_scoped(pool, tenant)
                    .await
                    .map_err(|begin| format!("begin: {begin}"))?;
                let now = copilot::turn(&mut tx, tenant, turn_id)
                    .await
                    .map_err(|read| format!("turn: {read}"))?;
                tx.commit()
                    .await
                    .map_err(|commit| format!("commit: {commit}"))?;
                now.is_some_and(|turn| {
                    TurnMeta::from_value(&turn.meta).status != TurnStatus::Streaming
                })
            };
            if terminal {
                return Ok(());
            }
            Err(format!("finish: {error}"))
        }
    }
}

/// One round's answer from the router.
#[derive(Debug)]
pub struct Answer {
    /// The cleaned visible reply (empty when the reply carried only tool calls).
    pub content: String,
    /// The tool calls the model asked for, in order.
    pub tool_calls: Vec<CalledTool>,
    /// The raw OpenAI `tool_calls` value, replayed to the model unchanged.
    pub raw_tool_calls: Value,
    /// The model call record.
    pub model: ModelRun,
}

/// One tool the model asked for.
#[derive(Debug)]
pub struct CalledTool {
    /// The provider's tool call id.
    pub id: Option<String>,
    /// The function name.
    pub name: String,
    /// The JSON arguments string.
    pub arguments: String,
}

/// A proposal the turn ended in.
struct Draft {
    spec: &'static ActionSpec,
    input: Value,
    summary: String,
}

/// How a turn ended.
enum End {
    Completed {
        body: String,
        model: ModelRun,
        tool_calls: Vec<ToolCallRecord>,
        surface: Option<SurfaceRef>,
    },
    Proposed {
        body: String,
        model: ModelRun,
        tool_calls: Vec<ToolCallRecord>,
        draft: Draft,
        surface: Option<SurfaceRef>,
    },
    Refused {
        detail: String,
        model: Option<ModelRun>,
        tool_calls: Vec<ToolCallRecord>,
        surface: Option<SurfaceRef>,
    },
    Failed {
        code: &'static str,
        status: u16,
        detail: String,
        model: Option<ModelRun>,
        tool_calls: Vec<ToolCallRecord>,
        surface: Option<SurfaceRef>,
    },
}

impl End {
    fn into_terminal(self) -> (TurnMeta, String, Option<Draft>) {
        match self {
            Self::Completed {
                body,
                model,
                tool_calls,
                surface,
            } => (
                TurnMeta {
                    status: TurnStatus::Completed,
                    model: Some(model),
                    tool_calls,
                    error: None,
                    approval_id: None,
                    surface,
                    position_id: None,
                    queue: None,
                },
                body,
                None,
            ),
            Self::Proposed {
                body,
                model,
                tool_calls,
                draft,
                surface,
            } => (
                TurnMeta {
                    status: TurnStatus::Proposed,
                    model: Some(model),
                    tool_calls,
                    error: None,
                    approval_id: None,
                    surface,
                    position_id: None,
                    queue: None,
                },
                body,
                Some(draft),
            ),
            Self::Refused {
                detail,
                model,
                tool_calls,
                surface,
            } => (
                TurnMeta {
                    status: TurnStatus::Refused,
                    model,
                    tool_calls,
                    error: Some(TurnError {
                        kind: "/problems/copilot-refused".to_owned(),
                        status: 422,
                        detail: detail.clone(),
                    }),
                    approval_id: None,
                    surface,
                    position_id: None,
                    queue: None,
                },
                detail,
                None,
            ),
            Self::Failed {
                code,
                status,
                detail,
                model,
                tool_calls,
                surface,
            } => (
                TurnMeta {
                    status: TurnStatus::Failed,
                    model,
                    tool_calls,
                    error: Some(TurnError {
                        kind: format!("/problems/{code}"),
                        status,
                        detail: detail.clone(),
                    }),
                    approval_id: None,
                    surface,
                    position_id: None,
                    queue: None,
                },
                detail,
                None,
            ),
        }
    }
}

/// The principal a seat turn's invocations act as: the seat agent's own `app_user` (or the
/// tenant actor when the agent row predates its minted principal), resolved exactly as
/// `workflow/agent.rs::drive` resolves an agent run's actor. The caller's role and scope policy
/// remain the authorization floor; the invocation lane is `Authority::Internal` because the actor
/// is a machine principal, never the human's credential.
#[derive(Clone, Copy, Debug)]
struct SeatActor {
    actor_id: Uuid,
    actor_kind: &'static str,
}

/// Everything a seat-bound conversation turn adds to the loop: the resolved seat, the acting
/// principal and the action surface offered to the model (the intersection).
struct SeatTurn {
    seat: ConversationSeat,
    actor: SeatActor,
    surface: Vec<&'static ActionSpec>,
}

/// Why a seat turn's acting principal could not be resolved: a database failure is a server
/// fault (`500 internal`), while a tenant with no active member is a typed seat refusal
/// (`422 seat_no_actor`).
enum SeatActorError {
    Database(String),
    NoActiveMember,
}

/// Resolve the seat's agent principal (`app_user` of kind `agent`, else the tenant actor).
async fn resolve_seat_actor(
    pool: &PgPool,
    tenant: TenantId,
    seat: &ConversationSeat,
) -> Result<SeatActor, SeatActorError> {
    let agent_actor = conveyor_store::identity::agent_actor(pool, tenant, seat.capability_agent_id)
        .await
        .map_err(|error| {
            SeatActorError::Database(format!(
                "the seat's agent principal could not be read: {error}"
            ))
        })?;
    if let Some(actor_id) = agent_actor {
        return Ok(SeatActor {
            actor_id,
            actor_kind: "agent",
        });
    }
    let tenant_actor = conveyor_store::identity::tenant_actor(pool, tenant)
        .await
        .map_err(|error| {
            SeatActorError::Database(format!("the tenant actor could not be read: {error}"))
        })?
        .ok_or(SeatActorError::NoActiveMember)?;
    Ok(SeatActor {
        actor_id: tenant_actor,
        actor_kind: "service",
    })
}

/// The tools a seat turn may offer to the model and run: the **intersection**, never a union:
///
/// 1. the caller's authenticated surface (`agent_surface::surface` for the human/channel caller)
///    — the caller's role and channel scope checks stay the floor;
/// 2. the seat agent's `allowed_actions` (an empty allowlist means no tools; `tools.call` is
///    excluded because a seat conversation has no run for the broker);
/// 3. the seat release's `grants` — an enabled grant naming the action whose `max_side_effect`
///    admits the action's effect; a release that declares no grants allows none;
/// 4. job authority — the binding's `meta.authority` narrowing, the binding's meta-role (or its
///    job family) through `job_authority::effective`, and the position's job family;
/// 5. position authority — the position's `position_authority` row: a withheld row or a vacant
///    seat excludes the tool, a grant's `max_effect` ceiling below the action's effect excludes
///    it, and no explicit row falls through to the job meta-role default exactly as `invoke`'s
///    seat step does.
///
/// A tool outside this set is absent from the model's declaration list and refused by the
/// existing out-of-surface check (`End::Refused`); it is never invoked.
async fn seat_surface(
    pool: &PgPool,
    tenant: TenantId,
    ctx: &TurnContext,
    seat: &ConversationSeat,
) -> Result<Vec<&'static ActionSpec>, String> {
    let mut tx = conveyor_store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(|error| format!("the seat authority could not be read: {error}"))?;
    let binding: Option<(Value, Option<String>)> = sqlx::query_as(
        "SELECT b.meta, j.family
           FROM job_binding b
           LEFT JOIN job_catalogue j ON j.id = b.job_id AND j.tenant_id = b.tenant_id
          WHERE b.tenant_id = $1 AND b.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(seat.binding_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|error| format!("the seat binding could not be read: {error}"))?;
    let Some((binding_meta, binding_family)) = binding else {
        return Err(format!(
            "seat binding {} is not in this tenant",
            seat.binding_id
        ));
    };
    let position_family =
        conveyor_store::positions::position_job_family_tx(&mut tx, tenant, seat.position_id)
            .await
            .map_err(|error| format!("the seat's job family could not be read: {error}"))?;
    let binding_role = binding_meta
        .get("meta_role")
        .and_then(Value::as_str)
        .filter(|role| !role.is_empty())
        .map(str::to_owned)
        .or(binding_family)
        .unwrap_or_default();
    let binding_authority = binding_meta.get("authority").cloned();

    let mut permitted = Vec::new();
    for spec in agent_surface::surface(registry(), ctx.actor_kind, ctx.role, ctx.channel.as_ref()) {
        if spec.name.as_ref() == conveyor_actions::tools::TOOLS_CALL
            || !seat
                .allowed_actions
                .iter()
                .any(|allowed| allowed.as_str() == spec.name.as_ref())
        {
            continue;
        }
        let Some(grant) = seat
            .release_anatomy
            .grants
            .iter()
            .find(|grant| grant.enabled && grant.op.as_str() == spec.name.as_ref())
        else {
            continue;
        };
        if !conveyor_actions::spec::admitted_by(spec.effect, grant.max_side_effect) {
            continue;
        }
        if let Some(authority) = &binding_authority {
            let names_action = match authority {
                Value::String(value) => value == "*" || value.as_str() == spec.name.as_ref(),
                Value::Array(items) => items
                    .iter()
                    .any(|item| item.as_str() == Some(spec.name.as_ref())),
                _ => true,
            };
            if !names_action {
                continue;
            }
        }
        match conveyor_store::positions::position_decision_grant_tx(
            &mut tx,
            tenant,
            seat.position_id,
            spec.name.as_ref(),
            spec.effect.as_str(),
        )
        .await
        {
            Ok(decision) => match decision.decision {
                conveyor_store::positions::PositionDecision::Withheld => continue,
                conveyor_store::positions::PositionDecision::Granted { .. } => {
                    if let Some(ceiling) = decision.max_effect.as_deref() {
                        let Some(ceiling) = Effect::parse(ceiling) else {
                            return Err(format!(
                                "seat {}'s grant for {} names an unknown effect ceiling {ceiling}",
                                seat.position_id, spec.name
                            ));
                        };
                        if spec.effect.rank() > ceiling.rank() {
                            continue;
                        }
                    }
                }
                conveyor_store::positions::PositionDecision::NoGrant => {}
            },
            Err(conveyor_store::positions::PositionStoreError::Vacant) => continue,
            Err(error) => {
                return Err(format!(
                    "the seat's position authority could not be read: {error}"
                ));
            }
        }
        let above_write = spec.effect.rank() > Effect::Write.rank();
        let binding_ok = conveyor_store::job_authority::effective(
            &mut tx,
            tenant,
            &binding_role,
            spec.name.as_ref(),
            above_write,
        )
        .await
        .map_err(|error| format!("the seat's job authority could not be read: {error}"))?;
        if !binding_ok {
            continue;
        }
        if let Some(family) = position_family.as_deref() {
            let position_ok = conveyor_store::job_authority::effective(
                &mut tx,
                tenant,
                family,
                spec.name.as_ref(),
                above_write,
            )
            .await
            .map_err(|error| format!("the seat's job authority could not be read: {error}"))?;
            if !position_ok {
                continue;
            }
        }
        permitted.push(spec);
    }
    let _ = tx.rollback().await;
    Ok(permitted)
}

/// Run the model loop.
async fn run(
    ctx: &TurnContext,
    conversation_id: Uuid,
    turn_id: Uuid,
    _project_id: Option<Uuid>,
) -> End {
    let tenant = ctx.tenant;
    // Read the conversation row: its subject and seat decide the compile and the action surface.
    // The queued drain path re-reads the same row, so the seat is never carried in `QueuedTurn`.
    let conversation = {
        let mut tx = match begin_with(&ctx.pool, tenant).await {
            Ok(tx) => tx,
            Err(_) => {
                return End::Failed {
                    code: "internal",
                    status: 500,
                    detail: "the conversation could not be read".to_owned(),
                    model: None,
                    tool_calls: Vec::new(),
                    surface: None,
                };
            }
        };
        let row = match copilot::conversation(&mut tx, tenant, conversation_id).await {
            Ok(row) => row,
            Err(_) => {
                return End::Failed {
                    code: "internal",
                    status: 500,
                    detail: "the conversation could not be read".to_owned(),
                    model: None,
                    tool_calls: Vec::new(),
                    surface: None,
                };
            }
        };
        if tx.commit().await.is_err() {
            return End::Failed {
                code: "internal",
                status: 500,
                detail: "the conversation could not be read".to_owned(),
                model: None,
                tool_calls: Vec::new(),
                surface: None,
            };
        }
        row
    };
    let Some(conversation) = conversation else {
        return End::Failed {
            code: "not_found",
            status: 404,
            detail: "no such conversation in this tenant".to_owned(),
            model: None,
            tool_calls: Vec::new(),
            surface: None,
        };
    };

    // A conversation bound to a seat resolves that seat on every turn. An unbound, ambiguous or
    // non-conversational seat fails the turn with its distinct refusal code before any compile
    // or model call — it is never answered by the generic copilot.
    let seat_turn: Option<SeatTurn> = match conversation.position_id {
        None => None,
        Some(position_id) => {
            let seat = {
                let mut tx = match begin_with(&ctx.pool, tenant).await {
                    Ok(tx) => tx,
                    Err(_) => {
                        return End::Failed {
                            code: "internal",
                            status: 500,
                            detail: "the seat could not be read".to_owned(),
                            model: None,
                            tool_calls: Vec::new(),
                            surface: None,
                        };
                    }
                };
                let seat = match conveyor_store::copilot::resolve_conversation_seat_tx(
                    &mut tx,
                    tenant,
                    position_id,
                )
                .await
                {
                    Ok(seat) => seat,
                    Err(error) => {
                        let _ = tx.rollback().await;
                        let (code, status) = match &error {
                            SeatError::NotFound { .. } => (error.code(), 404),
                            SeatError::NotConversational { .. } => (error.code(), 422),
                            SeatError::NotBound { .. } | SeatError::Ambiguous { .. } => {
                                (error.code(), 409)
                            }
                            SeatError::Database(_) => {
                                tracing::error!(%error, %position_id, "copilot seat: resolve the conversation seat");
                                ("internal", 500)
                            }
                        };
                        return End::Failed {
                            code,
                            status,
                            detail: error.to_string(),
                            model: None,
                            tool_calls: Vec::new(),
                            surface: None,
                        };
                    }
                };
                if tx.commit().await.is_err() {
                    return End::Failed {
                        code: "internal",
                        status: 500,
                        detail: "the seat could not be read".to_owned(),
                        model: None,
                        tool_calls: Vec::new(),
                        surface: None,
                    };
                }
                seat
            };
            let actor = match resolve_seat_actor(&ctx.pool, tenant, &seat).await {
                Ok(actor) => actor,
                Err(SeatActorError::Database(detail)) => {
                    tracing::error!(%detail, %position_id, "copilot seat: resolve the seat actor");
                    return End::Failed {
                        code: "internal",
                        status: 500,
                        detail,
                        model: None,
                        tool_calls: Vec::new(),
                        surface: None,
                    };
                }
                Err(SeatActorError::NoActiveMember) => {
                    return End::Failed {
                        code: "seat_no_actor",
                        status: 422,
                        detail: "the tenant has no active member for a seat turn to act as"
                            .to_owned(),
                        model: None,
                        tool_calls: Vec::new(),
                        surface: None,
                    };
                }
            };
            let surface = match seat_surface(&ctx.pool, tenant, ctx, &seat).await {
                Ok(surface) => surface,
                Err(detail) => {
                    tracing::error!(%detail, %position_id, "copilot seat: resolve the seat action surface");
                    return End::Failed {
                        code: "internal",
                        status: 500,
                        detail,
                        model: None,
                        tool_calls: Vec::new(),
                        surface: None,
                    };
                }
            };
            Some(SeatTurn {
                seat,
                actor,
                surface,
            })
        }
    };
    let surface = match &seat_turn {
        Some(seat_turn) => seat_turn.surface.clone(),
        None => agent_surface::surface(registry(), ctx.actor_kind, ctx.role, ctx.channel.as_ref()),
    };
    // D91 / S4.2: the conversation scope's effective autonomy ceiling. Under `assist` or
    // `approval` a write tool call becomes a proposal through the existing proposal path; under
    // `automatic` (or when no ceiling is set anywhere) the loop runs as before; under `off` the
    // invoke gate refuses the write (reads stay open). A read failure fails the turn closed.
    let autonomy_ceiling = match conveyor_actions::invoke::effective_ceiling_for_conversation(
        &ctx.pool,
        tenant,
        conversation_id,
    )
    .await
    {
        Ok(ceiling) => ceiling,
        Err(error) => {
            tracing::error!(%error, "copilot: read the conversation's autonomy ceiling");
            return End::Failed {
                code: error.code,
                status: error.status,
                detail: error.detail,
                model: None,
                tool_calls: Vec::new(),
                surface: None,
            };
        }
    };
    let history = {
        let mut tx = match begin_with(&ctx.pool, tenant).await {
            Ok(tx) => tx,
            Err(_) => {
                return End::Failed {
                    code: "internal",
                    status: 500,
                    detail: "the conversation could not be read".to_owned(),
                    model: None,
                    tool_calls: Vec::new(),
                    surface: None,
                };
            }
        };
        match copilot::recent_turns(&mut tx, tenant, conversation_id, MAX_HISTORY).await {
            Ok(rows) => {
                let _ = tx.commit().await;
                rows
            }
            Err(_) => {
                return End::Failed {
                    code: "internal",
                    status: 500,
                    detail: "the conversation could not be read".to_owned(),
                    model: None,
                    tool_calls: Vec::new(),
                    surface: None,
                };
            }
        }
    };

    // SPEC D27: the copilot's system message is compiled from the tenant's catalogue, not read
    // from a constant. A seat conversation compiles from the seat's release (`compile_for_seat`);
    // a seat-less conversation keeps `compile_for_copilot`. A conversation with a seat never
    // falls back to the generic recipe. A tenant without the row (or with it retired) is a
    // configuration error that fails the turn before a model call with the typed refusal — never
    // an empty system message and never a generic 500 (S16 W7).
    let compiled = match &seat_turn {
        Some(seat_turn) => {
            conveyor_actions::prompt::compile_for_seat(
                &ctx.pool,
                tenant,
                conversation_id,
                &seat_turn.seat,
            )
            .await
        }
        None => {
            conveyor_actions::prompt::compile_for_copilot_with_manifest(
                &ctx.pool,
                tenant,
                conversation_id,
                SYSTEM_PROMPT_REF,
            )
            .await
        }
    };
    let compiled = match compiled {
        Ok(compiled) => compiled,
        Err(error) => {
            let error = error.into_action_error("copilot.turn");
            tracing::error!(%error, "copilot: the prompt catalogue could not compile the system message");
            return End::Failed {
                code: error.code,
                status: error.status,
                detail: error.detail,
                model: None,
                tool_calls: Vec::new(),
                surface: None,
            };
        }
    };
    let conveyor_actions::prompt::CompiledWithManifest {
        prompt: compiled,
        manifest,
    } = compiled;
    // A seat turn passes the seat's model pin (release anatomy, else the agent row) to the model
    // call; the generic copilot keeps sending no model, as before.
    let model_ref = seat_turn
        .as_ref()
        .map(|seat_turn| seat_turn.seat.effective_model_ref());
    // AP-07/AP-08: record the turn's compiled context manifest before any model call. The
    // manifest is anchored to this conversation turn; a write failure fails the turn closed
    // (no model call, no quiet turn without a recorded context).
    {
        let prompt_ref = format!("{}@{}", compiled.key, compiled.version);
        let call = NewContextCall {
            run_step_id: None,
            action: "copilot.turn",
            prompt_ref: &prompt_ref,
            prompt_version: &compiled.version,
            prompt_sha256: &compiled.sha256,
            model_ref,
            eligible_sources: manifest.eligible_sources,
            eligible_memory: manifest.eligible_memory,
            entries: manifest.entries,
            policy: manifest.policy,
            budget: manifest.budget,
            reconstructable: manifest.reconstructable,
            missing: manifest.missing,
            eval_case_id: None,
            eval_rep: None,
            eval_attempt: None,
        };
        let recorded: Result<(), String> = match begin_with(&ctx.pool, tenant).await {
            Ok(mut tx) => match record_anchor_call_tx(
                &mut tx,
                tenant,
                ContextAnchor::ConversationTurn(turn_id),
                &call,
            )
            .await
            {
                Ok(_) => tx.commit().await.map_err(|error| error.to_string()),
                Err(error) => Err(error.to_string()),
            },
            Err(error) => Err(error.to_string()),
        };
        if let Err(error) = recorded {
            tracing::error!(%error, %turn_id, "copilot: the context manifest could not be recorded");
            return End::Failed {
                code: "internal",
                status: 500,
                detail: "the turn's context manifest could not be recorded".to_owned(),
                model: None,
                tool_calls: Vec::new(),
                surface: None,
            };
        }
    }
    let system_prompt = compiled.text.clone();

    let mut messages: Vec<ChatMessage> = Vec::with_capacity(history.len() + 1);
    messages.push(ChatMessage {
        role: "system".to_owned(),
        content: system_prompt,
        tool_calls: None,
        tool_call_id: None,
        name: None,
    });
    for turn in &history {
        if turn.role == "assistant" && turn.body.is_empty() {
            continue;
        }
        messages.push(ChatMessage {
            role: turn.role.clone(),
            content: turn.body.clone(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        });
    }
    let tools: Vec<Value> = surface.iter().map(|spec| tool_declaration(spec)).collect();

    let mut tool_calls: Vec<ToolCallRecord> = Vec::new();
    let mut last_model: Option<ModelRun> = None;
    // The last surface the turn showed: the pointer from the last successful `surfaces.show`
    // tool call. Only the pointer is recorded on the terminal meta — never the document.
    let mut last_surface: Option<SurfaceRef> = None;

    for round in 0..MAX_ROUNDS {
        let answer = match call_model(
            ctx,
            seat_turn.as_ref(),
            turn_id,
            round,
            &messages,
            &tools,
            &compiled,
            model_ref,
        )
        .await
        {
            Ok(answer) => answer,
            Err(error) => {
                return End::Failed {
                    code: error.code,
                    status: error.status,
                    detail: error.detail.clone(),
                    model: last_model,
                    tool_calls,
                    surface: last_surface.clone(),
                };
            }
        };
        last_model = Some(answer.model.clone());

        if answer.tool_calls.is_empty() {
            return End::Completed {
                body: answer.content,
                model: answer.model,
                tool_calls,
                surface: last_surface.clone(),
            };
        }

        messages.push(ChatMessage {
            role: "assistant".to_owned(),
            content: answer.content.clone(),
            tool_calls: Some(answer.raw_tool_calls.clone()),
            tool_call_id: None,
            name: None,
        });

        for (index, call) in answer.tool_calls.iter().enumerate() {
            let Some(spec) = surface
                .iter()
                .find(|spec| spec.mcp_name() == call.name)
                .copied()
            else {
                return End::Refused {
                    detail: format!(
                        "the model asked for a tool this caller does not have: {}",
                        call.name
                    ),
                    model: last_model,
                    tool_calls,
                    surface: last_surface.clone(),
                };
            };
            let Ok(input) = serde_json::from_str::<Value>(&call.arguments) else {
                return End::Refused {
                    detail: format!("the model's arguments for {} are not JSON", spec.name),
                    model: last_model,
                    tool_calls,
                    surface: last_surface.clone(),
                };
            };
            // Schema-validate before anything is invoked or proposed. `_version` is lifted to the
            // invocation's precondition (CONTRACT §3), exactly as `invoke` does it, so a proposal
            // pins the version the model observed.
            let mut validated = input.clone();
            if let Some(object) = validated.as_object_mut() {
                object.remove("_version");
            }
            let errors = match conveyor_actions::validate_request(
                tenant,
                &spec.input_schema(),
                &validated,
            ) {
                Ok(errors) => errors,
                Err(error) => {
                    return End::Failed {
                        code: error.code,
                        status: error.status,
                        detail: error.detail,
                        model: last_model,
                        tool_calls,
                        surface: last_surface.clone(),
                    };
                }
            };
            if !errors.is_empty() {
                return End::Refused {
                    detail: format!(
                        "the model's input for {} is invalid: {}",
                        spec.name,
                        serde_json::to_string(&errors).unwrap_or_default()
                    ),
                    model: last_model,
                    tool_calls,
                    surface: last_surface.clone(),
                };
            }
            let ceiling_requires_proposal = matches!(
                autonomy_ceiling,
                Some(
                    conveyor_store::autonomy::AutonomyCeiling::Assist
                        | conveyor_store::autonomy::AutonomyCeiling::Approval
                )
            ) && spec.effect.rank() > Effect::Read.rank()
                && !conveyor_actions::invoke::autonomy_exempt_action(spec.name.as_ref());
            // A person's own decision never becomes a proposal: somebody else would confirm it. The
            // call goes to the invoke gate, whose refusal tells the model where the person decides.
            let person_decides =
                conveyor_actions::person_decision::is_person_decision(spec.name.as_ref(), &input);
            if !person_decides && (proposal::required(spec) || ceiling_requires_proposal) {
                let summary = if answer.content.trim().is_empty() {
                    format!("Run {}", spec.name)
                } else {
                    answer.content.trim().to_owned()
                };
                return End::Proposed {
                    body: summary.clone(),
                    model: answer.model,
                    tool_calls,
                    draft: Draft {
                        spec,
                        input,
                        summary,
                    },
                    surface: last_surface.clone(),
                };
            }
            let key = call.id.clone().unwrap_or_else(|| format!("call-{index}"));
            match invoke_action(
                ctx,
                seat_turn.as_ref(),
                turn_id,
                spec,
                &input,
                &format!("turn:{turn_id}:{round}:{key}"),
            )
            .await
            {
                Ok((record, result)) => {
                    tool_calls.push(record);
                    // The last successful `surfaces.show` of the turn becomes the terminal
                    // `TurnMeta.surface`: the pointer only, never the hydrated document.
                    if spec.name.as_ref() == "surfaces.show" {
                        if let Ok(shown) = serde_json::from_value::<SurfaceRef>(result.clone()) {
                            last_surface = Some(shown);
                        } else if let (Some(kind), Some(subject_kind), Some(subject_id)) = (
                            input.get("kind").and_then(Value::as_str),
                            input.get("subject_kind").and_then(Value::as_str),
                            input
                                .get("subject_id")
                                .and_then(Value::as_str)
                                .and_then(|raw| Uuid::parse_str(raw).ok()),
                        ) {
                            last_surface = Some(SurfaceRef {
                                surface_id: conveyor_store::surface::surface_id(
                                    kind,
                                    subject_kind,
                                    subject_id,
                                ),
                                kind: kind.to_owned(),
                                subject_kind: subject_kind.to_owned(),
                                subject_id,
                            });
                        }
                    }
                    messages.push(ChatMessage {
                        role: "tool".to_owned(),
                        content: truncate(&result.to_string(), TOOL_RESULT_CHARS),
                        tool_calls: None,
                        tool_call_id: call.id.clone(),
                        name: Some(spec.mcp_name()),
                    });
                }
                Err(error) => {
                    // A refused tool is an agent-loop event, not a turn failure: the model gets the
                    // reason and may recover. The call is still recorded with its outcome.
                    tool_calls.push(ToolCallRecord {
                        action: spec.name.to_string(),
                        invocation_id: None,
                        outcome: format!("error:{}", error.code),
                    });
                    messages.push(ChatMessage {
                        role: "tool".to_owned(),
                        content: truncate(&error.detail, TOOL_RESULT_CHARS),
                        tool_calls: None,
                        tool_call_id: call.id.clone(),
                        name: Some(spec.mcp_name()),
                    });
                }
            }
        }
    }

    End::Refused {
        detail: format!("the turn exceeded its {MAX_ROUNDS} tool rounds"),
        model: last_model,
        tool_calls,
        surface: last_surface.clone(),
    }
}

/// Ask the model through the registry engine.
///
/// The compiled system prompt is passed in so the ledger row carries the recipe's identity —
/// key, version and the sha256 of the exact text — rather than a literal name (S16 W7).
/// How many times one round asks the engine for the model's answer. Each attempt re-claims the
/// same `(turn, round)` idempotency key; the engine releases that claim when an external call
/// fails (`invoke.rs::record_failure`), so a retry after a transient failure re-executes rather
/// than replaying a stale refusal.
const MODEL_ATTEMPTS: u32 = 3;

#[allow(clippy::too_many_arguments)]
async fn call_model(
    ctx: &TurnContext,
    seat: Option<&SeatTurn>,
    turn_id: Uuid,
    round: u8,
    messages: &[ChatMessage],
    tools: &[Value],
    compiled: &conveyor_domain::prompt::CompiledPrompt,
    model_ref: Option<&str>,
) -> Result<Answer, ActionError> {
    let input = CompletionIn {
        model: model_ref.map(str::to_owned),
        messages: messages.to_vec(),
        tools: tools.to_vec(),
        tool_choice: None,
        temperature: None,
        max_tokens: Some(1024),
        response_format: None,
    };
    let (actor_id, actor_kind, authority) = match seat {
        Some(seat) => (
            seat.actor.actor_id,
            seat.actor.actor_kind.to_owned(),
            Authority::Internal,
        ),
        None => (
            ctx.actor_id,
            ctx.actor_kind.as_actor_kind().to_owned(),
            ctx.authority(),
        ),
    };
    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: serde_json::to_value(&input).map_err(ActionError::serialize)?,
        precondition: None,
        idempotency_key: Some(format!("turn:{turn_id}:{round}")),
        approval_id: None,
        actor_id,
        actor_kind,
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority,
        request_id: None,
        trace_id: ctx.trace_id.clone(),
        depth: 0,
        app_key: ctx.app_key.clone(),
        usage: Some(conveyor_actions::UsageContext {
            caller_kind: conveyor_domain::inference::CallerKind::Copilot,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: Some(turn_id),
            eval_run_id: None,
            prompt_ref: Some(format!("{}@{}", compiled.key, compiled.version)),
            prompt_version: Some(compiled.version.clone()),
            prompt_sha256: Some(compiled.sha256.clone()),
            call_role: Some("subject".to_owned()),
            correlation_id: Some(format!("turn:{turn_id}")),
            benchmark_case_id: None,
        }),
    };
    // A router that answered a transient failure (a shed slot, an upstream 5xx) is a 502 here;
    // the turn would otherwise die on a blip. Retry only that: a service that never ANSWERED
    // (`action-upstream-unreachable`) may already have been served and billed, a timeout (504)
    // certainly may have, and a 4xx is the request's own fault. The answer is parsed only after
    // the final attempt, so a paid-for malformed reply is never re-bought.
    let mut attempt = 1;
    loop {
        match invoke(&ctx.pool, registry(), ctx.tenant, request.clone()).await {
            Ok(outcome) => return parse_answer(&outcome.body),
            Err(error)
                if attempt < MODEL_ATTEMPTS
                    && error.status == 502
                    && error.code == "action-upstream-failed" =>
            {
                tracing::warn!(
                    attempt,
                    turn = %turn_id,
                    round,
                    "copilot_model_transient_retry"
                );
                tokio::time::sleep(Duration::from_millis(250_u64 << (attempt - 1))).await;
                attempt += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

/// Read the router's OpenAI-compatible answer.
///
/// The visible reply is cleaned of reasoning traces (P4/P9): `content` may be a string or an
/// OpenAI content-part array (text parts joined, `thought: true` parts filtered), plus a
/// `reasoning_content`/`reasoning` field. Repeated leading `<think>…</think>` blocks (case-
/// insensitive; an unclosed block is all reasoning) are dropped; a leading prefix identical to
/// the reasoning is removed only when the trace ends a statement or is long (≥8 words or ≥40
/// chars); a planning prelude is dropped from the first paragraph only. A reply with no tool
/// calls whose cleaned content is empty fails closed as `assistant_reasoning_only` or
/// `assistant_empty`; a tool-call reply may carry empty content.
pub fn parse_answer(body: &Value) -> Result<Answer, ActionError> {
    let output = &body["output"];
    let choice = &output["choices"][0];
    // A `length` finish means the body was cut at the token cap. Its visible tail can parse as a
    // complete-looking answer or a tool call with partial arguments, so this is the only point that
    // can stop a truncated turn from being delivered as if it were whole. 422, not 5xx: a failed
    // turn is not retried, while a 5xx would re-buy the same capped call.
    if choice["finish_reason"].as_str() == Some("length") {
        return Err(ActionError::new(
            422,
            "inference-truncated",
            "the router's answer was truncated at its token cap (finish_reason \"length\"); \
             refusing the partial reply"
                .to_owned(),
        ));
    }
    let message = &choice["message"];
    if !message.is_object() {
        return Err(ActionError::new(
            502,
            "inference-shape",
            "the router returned no choices[0].message".to_owned(),
        ));
    }
    let raw_content = content_text(&message["content"]);
    let reasoning = message
        .get("reasoning_content")
        .filter(|value| !value.is_null())
        .or_else(|| message.get("reasoning").filter(|value| !value.is_null()))
        .map(content_text)
        .filter(|text| !text.is_empty());
    let raw_tool_calls = message["tool_calls"].clone();
    let mut tool_calls = Vec::new();
    if let Some(list) = raw_tool_calls.as_array() {
        for call in list {
            let name = call["function"]["name"].as_str().unwrap_or_default();
            if name.is_empty() {
                return Err(ActionError::new(
                    422,
                    "inference-bad-tool-call",
                    "the router returned a tool call with no function.name; refusing it".to_owned(),
                ));
            }
            let arguments = match &call["function"]["arguments"] {
                Value::String(raw) if raw.trim().is_empty() => "{}".to_owned(),
                Value::String(raw) => {
                    serde_json::from_str::<Value>(raw).map_err(|error| {
                        ActionError::new(
                            422,
                            "inference-bad-tool-arguments",
                            format!(
                                "the router returned tool call {name} with arguments that are not \
                                 valid JSON ({error}); refusing to execute fabricated arguments"
                            ),
                        )
                    })?;
                    raw.clone()
                }
                Value::Null => "{}".to_owned(),
                other if other.is_object() => other.to_string(),
                _ => {
                    return Err(ActionError::new(
                        422,
                        "inference-bad-tool-arguments",
                        format!(
                            "the router returned tool call {name} with arguments that are not a \
                             JSON string"
                        ),
                    ));
                }
            };
            tool_calls.push(CalledTool {
                id: call["id"].as_str().map(str::to_owned),
                name: name.to_owned(),
                arguments,
            });
        }
    }
    let content = match clean_reply(&raw_content, reasoning.as_deref()) {
        Ok(content) => content,
        Err(_) if !tool_calls.is_empty() => String::new(),
        Err(kind) => {
            let (code, detail) = if kind == "reasoning_only" {
                (
                    "assistant_reasoning_only",
                    "the model's reply carried only a reasoning trace and no visible answer",
                )
            } else {
                (
                    "assistant_empty",
                    "the model returned an empty reply with no visible answer",
                )
            };
            return Err(ActionError::new(422, code, detail.to_owned()));
        }
    };
    Ok(Answer {
        content,
        tool_calls,
        raw_tool_calls,
        model: ModelRun {
            action: "completions.create".to_owned(),
            model: output["model"].as_str().unwrap_or("unknown").to_owned(),
            request_id: body["request_id"].as_str().map(str::to_owned),
        },
    })
}

/// Join a message `content` value: a string as-is, or an OpenAI content-part array concatenating
/// its text parts while dropping `thought: true` parts (P9).
pub fn content_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(parts) => {
            let mut out = String::new();
            for part in parts {
                if let Some(text) = part.as_str() {
                    out.push_str(text);
                    continue;
                }
                if part.get("thought").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                if let Some(kind) = part.get("type").and_then(Value::as_str)
                    && !matches!(kind, "text" | "output_text")
                {
                    continue;
                }
                if let Some(text) = part.get("text").and_then(Value::as_str) {
                    out.push_str(text);
                }
            }
            out
        }
        _ => String::new(),
    }
}

/// Leading paragraphs that read as the model planning its answer rather than answering it.
const PRELUDE_OPENERS: &[&str] = &[
    "the user is asking",
    "the user is trying",
    "the user asks",
    "the user wants to",
    "the user said",
    "the user's message",
    "according to my instructions",
    "let me respond",
    "i need to respond",
    "i should respond",
    "i'm going to respond",
    "we need to respond",
];

/// What a reasoning paragraph says about planning the reply itself (its instructions, its role,
/// how it will respond). An opener alone is not enough to call a paragraph planning text.
const PLANNING_MARKERS: &[&str] = &[
    "my instructions",
    "my role",
    "i should",
    "i need to",
    "i must",
    "i'm going to",
    "should not",
    "staying in character",
    "in character",
    "respond in",
    "respond with",
    "respond to the user",
    "redirect this",
    "best move",
    "in the language they",
];

fn opens_as_planning(paragraph: &str) -> bool {
    let lower = paragraph.trim_start().to_ascii_lowercase();
    PRELUDE_OPENERS
        .iter()
        .any(|opener| lower.starts_with(opener))
        && PLANNING_MARKERS.iter().any(|marker| lower.contains(marker))
}

/// Drop a planning prelude from the first paragraph only; later paragraphs are never touched
/// (P4).
fn strip_planning_prelude(text: &str) -> &str {
    let rest = text.trim_start();
    let Some(split) = rest.find("\n\n") else {
        return rest;
    };
    let more = rest[split + 2..].trim_start();
    if more.is_empty() || !opens_as_planning(&rest[..split]) {
        return rest;
    }
    more
}

/// Drop repeated leading `<think>…</think>` blocks case-insensitively and trim what is left. An
/// unclosed `<think>` block is all reasoning: nothing after it is an answer. Linear scan, no
/// regex (P9).
pub fn strip_think(text: &str) -> &str {
    let mut rest = text.trim_start();
    while let Some(prefix) = rest.get(..7) {
        if !prefix.eq_ignore_ascii_case("<think>") {
            break;
        }
        let after_open = &rest[7..];
        let Some(at) = find_think_close(after_open) else {
            return "";
        };
        rest = after_open[at + 8..].trim_start();
    }
    rest.trim_end()
}

fn find_think_close(text: &str) -> Option<usize> {
    let needle = b"</think>";
    let bytes = text.as_bytes();
    if bytes.len() < needle.len() {
        return None;
    }
    bytes
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}

/// Clean one model reply into the visible answer (P4/P9).
///
/// Returns `Err("reasoning_only")` when nothing visible remains from a think block, a reasoning
/// trace or planning text, and `Err("empty")` when the reply was empty with no reasoning at all.
pub fn clean_reply(content: &str, reasoning: Option<&str>) -> Result<String, &'static str> {
    let had_think = content
        .trim_start()
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("<think>"));
    let mut text = strip_think(content);
    let trace = reasoning
        .map(strip_think)
        .map(str::trim)
        .filter(|trace| !trace.is_empty());
    if let Some(trace) = trace {
        let rest = text.trim_start();
        if rest == trace || rest.is_empty() {
            return Err("reasoning_only");
        }
        if let Some(after) = rest.strip_prefix(trace)
            && (after.is_empty() || after.starts_with(char::is_whitespace))
        {
            let trace_ends_statement = trace.chars().last().is_some_and(|ch| {
                matches!(
                    ch,
                    '.' | '!' | '?' | ':' | ';' | ')' | ']' | '"' | '\'' | '…'
                )
            });
            let long_trace = trace.split_whitespace().count() >= 8 || trace.chars().count() >= 40;
            if trace_ends_statement || long_trace {
                text = after;
            }
        }
    }
    let text = strip_planning_prelude(text).trim();
    if text.is_empty() {
        return Err(if had_think || trace.is_some() {
            "reasoning_only"
        } else {
            "empty"
        });
    }
    let first = text.split("\n\n").next().unwrap_or(text).trim();
    if opens_as_planning(first) {
        return Err("reasoning_only");
    }
    Ok(text.to_owned())
}

/// Invoke one action as the caller (a seat turn acts as the seat's agent principal), returning
/// its record and its output.
async fn invoke_action(
    ctx: &TurnContext,
    seat: Option<&SeatTurn>,
    turn_id: Uuid,
    spec: &ActionSpec,
    input: &Value,
    idempotency_key: &str,
) -> Result<(ToolCallRecord, Value), ActionError> {
    let (actor_id, actor_kind, authority) = match seat {
        Some(seat) => (
            seat.actor.actor_id,
            seat.actor.actor_kind.to_owned(),
            Authority::Internal,
        ),
        None => (
            ctx.actor_id,
            ctx.actor_kind.as_actor_kind().to_owned(),
            ctx.authority(),
        ),
    };
    let outcome = invoke(
        &ctx.pool,
        registry(),
        ctx.tenant,
        InvokeRequest {
            credential_alias: None,
            action: spec.name.to_string(),
            input: input.clone(),
            precondition: None,
            idempotency_key: Some(idempotency_key.to_owned()),
            approval_id: None,
            actor_id,
            actor_kind,
            role: ctx.role,
            policy: ctx.policy.clone(),
            authority,
            request_id: None,
            trace_id: ctx.trace_id.clone(),
            depth: 0,
            app_key: ctx.app_key.clone(),
            // A copilot tool call is a real invocation in the turn. The surface includes
            // model-capturing actions (`completions.create`), so an uncontexted tool call would
            // be a paid call with no ledger row (S16 W7).
            usage: Some(conveyor_actions::UsageContext {
                caller_kind: conveyor_domain::inference::CallerKind::Copilot,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: Some(turn_id),
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                call_role: None,
                correlation_id: Some(format!("turn:{turn_id}")),
                benchmark_case_id: None,
            }),
        },
    )
    .await?;
    let record = ToolCallRecord {
        action: spec.name.to_string(),
        invocation_id: outcome.invocation_id,
        outcome: "ok".to_owned(),
    };
    Ok((record, outcome.body["output"].clone()))
}

/// The OpenAI tool declaration for one action.
fn tool_declaration(spec: &ActionSpec) -> Value {
    json!({
        "type": "function",
        "function": {
            "name": spec.mcp_name(),
            "description": format!("{} ({}; effect {})", spec.name, spec.kind.as_str(), spec.effect.as_str()),
            "parameters": spec.input_schema(),
        }
    })
}

fn truncate(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    text.chars().take(max).collect::<String>() + "…"
}

/// `copilot.turn.reap` — mark `streaming` turns older than `older_than_secs` as `interrupted` and
/// emit each turn's `conversation_turn.created` event, all in one transaction (S10 §5.4).
///
/// A reaped turn is a durable outcome, so the event is written with it; a client that reconnects
/// sees the interrupted turn exactly once.
pub async fn reap(
    pool: &sqlx::PgPool,
    tenant: TenantId,
    older_than_secs: i64,
) -> Result<u64, String> {
    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| format!("begin: {error}"))?;
    // A queued turn with no live drain job is re-driven once before it can be interrupted: the
    // job row is the durable queue, and this is the sweep that re-creates it if it was lost.
    let claimed = copilot::claim_stale_queued_turns_tx(&mut tx, tenant, older_than_secs)
        .await
        .map_err(|error| format!("claim queued: {error}"))?;
    for turn in &claimed {
        let project_id = TurnMeta::from_value(&turn.meta)
            .queue
            .and_then(|queue| queue.project_id);
        conveyor_store::jobs::enqueue_tx(
            &mut tx,
            tenant,
            "copilot.turn.drain",
            &format!("copilot.turn:{}", turn.id),
            json!({
                "conversation_id": turn.conversation_id,
                "turn_id": turn.id,
                "project_id": project_id,
            }),
            None,
            3,
        )
        .await
        .map_err(|error| format!("enqueue redrive: {error}"))?;
    }
    let rows = copilot::reap_streaming_tx(&mut tx, tenant, older_than_secs)
        .await
        .map_err(|error| format!("reap: {error}"))?;
    copilot::prune_turn_client_keys_tx(&mut tx, tenant, CLIENT_KEY_RETENTION_SECS)
        .await
        .map_err(|error| format!("prune client keys: {error}"))?;
    for turn in &rows {
        outbox::append_occurrence(
            &mut tx,
            tenant,
            &NewEvent {
                topic: format!("conversation:{}", turn.conversation_id),
                event_type: "conversation_turn.created".to_owned(),
                aggregate_type: "conversation_turn".to_owned(),
                aggregate_id: turn.id,
                payload: json!({
                    "conversation_id": turn.conversation_id,
                    "turn": turn_out(turn),
                    "proposal_id": null,
                }),
                correlation_id: None,
                causation_id: None,
            },
        )
        .await
        .map_err(|error| format!("event: {error}"))?;
    }
    tx.commit()
        .await
        .map_err(|error| format!("commit: {error}"))?;
    Ok((rows.len() + claimed.len()) as u64)
}
