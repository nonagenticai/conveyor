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
use axum::http::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use conveyor_actions::agent_surface;
use conveyor_actions::integrations::inference::{ChatMessage, CompletionIn};
use conveyor_actions::spec::ActionSpec;
use conveyor_actions::{
    ActionError, Authority, InvokeRequest, enforce_usage_quota_for, invoke, registry,
};
use conveyor_auth::{ChannelAuthority, PrincipalKind, Role, ScopePolicy};
use conveyor_domain::copilot::{
    MAX_ROUNDS, ModelRun, QueuedTurn, ToolCallRecord, TurnError, TurnMeta, TurnStatus,
};
use conveyor_store::TenantId;
use conveyor_store::copilot::{self, NewTurn};
use conveyor_store::outbox::{self, NewEvent};

use crate::error::ApiError;
use crate::extract::{Caller, RequireLicence};
use crate::state::AppState;

use super::conversations::turn_out;
use super::{begin, proposal};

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
}

/// `?mode=async` — accept the turn, queue `copilot.turn.drain`, answer before the model runs.
///
/// The default (`mode` absent or `sync`) keeps the original contract: the request runs the turn
/// and answers with its terminal state.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct TurnMode {
    /// `async` or `sync`; anything else is refused.
    #[serde(default)]
    pub mode: Option<String>,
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
        }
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
    Json(input): Json<TurnIn>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    if input.body.trim().is_empty() {
        return Err(ApiError::bad_request("body: must not be empty"));
    }
    let queued = mode.is_async()?;
    let tenant = caller.tenant;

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
    let (turn_id, project_id) = {
        let mut tx = begin(&state, tenant).await?;
        let conversation = copilot::conversation(&mut tx, tenant, conversation_id)
            .await?
            .filter(|conversation| {
                conversation.user_id.is_none()
                    || conversation.user_id == Some(caller.principal.user_id.as_uuid())
            })
            .ok_or_else(|| ApiError::not_found("no such conversation in this tenant"))?;
        copilot::append_turn_tx(
            &mut tx,
            tenant,
            &NewTurn {
                conversation_id,
                role: "user".to_owned(),
                body: input.body.clone(),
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
        (assistant.id, conversation.project_id)
    };

    if queued {
        return Ok((
            StatusCode::ACCEPTED,
            Json(json!({
                "conversation": conversation_id,
                "turn_id": turn_id,
                "status": TurnStatus::Streaming.as_str(),
            })),
        ));
    }

    let ctx = TurnContext::from_caller(&state, &caller);
    let end = run(&ctx, conversation_id, turn_id, project_id).await;
    let finished = finish_turn(&ctx, conversation_id, turn_id, project_id, end).await?;
    // A failed turn is durable AND reported: the row records the failure, and the response is the
    // RFC 9457 problem the same failure would produce anywhere else (S10 §7 f).
    if let Some((code, status, detail)) = finished.failure {
        let status = StatusCode::from_u16(status).unwrap_or(StatusCode::SERVICE_UNAVAILABLE);
        return Err(ApiError::new(
            status,
            code,
            format!("{detail} (turn {turn_id} recorded as failed)"),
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

/// The terminal outcome of one turn, before it is reported.
struct Finished {
    turn: copilot::Turn,
    proposal_id: Option<Uuid>,
    failure: Option<(&'static str, u16, String)>,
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
    let (mut meta, body, draft) = end.into_terminal();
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
        .await
        .map_err(|error| {
            tracing::error!(%error, "creating a copilot proposal");
            ApiError::internal("the proposal could not be recorded")
        })?;
        meta.approval_id = Some(approval.id);
        proposal_id = Some(approval.id);
    }
    let meta_value = meta.to_value();
    let Some(turn) = copilot::finish_turn_tx(&mut tx, tenant, turn_id, &body, &meta_value).await?
    else {
        // Another writer already finished this turn; never write a second outcome.
        tx.rollback().await?;
        return Err(ApiError::conflict("the turn was already finished"));
    };
    outbox::append(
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
struct Answer {
    content: String,
    tool_calls: Vec<CalledTool>,
    raw_tool_calls: Value,
    model: ModelRun,
}

/// One tool the model asked for.
struct CalledTool {
    id: Option<String>,
    name: String,
    arguments: String,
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
    },
    Proposed {
        body: String,
        model: ModelRun,
        tool_calls: Vec<ToolCallRecord>,
        draft: Draft,
    },
    Refused {
        detail: String,
        model: Option<ModelRun>,
        tool_calls: Vec<ToolCallRecord>,
    },
    Failed {
        code: &'static str,
        status: u16,
        detail: String,
        model: Option<ModelRun>,
        tool_calls: Vec<ToolCallRecord>,
    },
}

impl End {
    fn into_terminal(self) -> (TurnMeta, String, Option<Draft>) {
        match self {
            Self::Completed {
                body,
                model,
                tool_calls,
            } => (
                TurnMeta {
                    status: TurnStatus::Completed,
                    model: Some(model),
                    tool_calls,
                    error: None,
                    approval_id: None,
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
            } => (
                TurnMeta {
                    status: TurnStatus::Proposed,
                    model: Some(model),
                    tool_calls,
                    error: None,
                    approval_id: None,
                    queue: None,
                },
                body,
                Some(draft),
            ),
            Self::Refused {
                detail,
                model,
                tool_calls,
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
                    queue: None,
                },
                detail,
                None,
            ),
        }
    }
}

/// Run the model loop.
async fn run(
    ctx: &TurnContext,
    conversation_id: Uuid,
    turn_id: Uuid,
    _project_id: Option<Uuid>,
) -> End {
    let tenant = ctx.tenant;
    let surface =
        agent_surface::surface(registry(), ctx.actor_kind, ctx.role, ctx.channel.as_ref());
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
                };
            }
        }
    };

    // SPEC D27: the copilot's system message is compiled from the tenant's catalogue, not read
    // from a constant. A tenant without the row (or with it retired) is a configuration error
    // that fails the turn before a model call with the typed refusal — never an empty system
    // message and never a generic 500 (S16 W7).
    let compiled = match conveyor_actions::prompt::compile_for_copilot(
        &ctx.pool,
        tenant,
        conversation_id,
        SYSTEM_PROMPT_REF,
    )
    .await
    {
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
            };
        }
    };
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

    for round in 0..MAX_ROUNDS {
        let answer = match call_model(ctx, turn_id, round, &messages, &tools, &compiled).await {
            Ok(answer) => answer,
            Err(error) => {
                return End::Failed {
                    code: error.code,
                    status: error.status,
                    detail: error.detail.clone(),
                    model: last_model,
                    tool_calls,
                };
            }
        };
        last_model = Some(answer.model.clone());

        if answer.tool_calls.is_empty() {
            return End::Completed {
                body: answer.content,
                model: answer.model,
                tool_calls,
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
                };
            };
            let Ok(input) = serde_json::from_str::<Value>(&call.arguments) else {
                return End::Refused {
                    detail: format!("the model's arguments for {} are not JSON", spec.name),
                    model: last_model,
                    tool_calls,
                };
            };
            // Schema-validate before anything is invoked or proposed. `_version` is lifted to the
            // invocation's precondition (CONTRACT §3), exactly as `invoke` does it, so a proposal
            // pins the version the model observed.
            let mut validated = input.clone();
            if let Some(object) = validated.as_object_mut() {
                object.remove("_version");
            }
            let errors = conveyor_actions::validate_input(&spec.input_schema(), &validated);
            if !errors.is_empty() {
                return End::Refused {
                    detail: format!(
                        "the model's input for {} is invalid: {}",
                        spec.name,
                        serde_json::to_string(&errors).unwrap_or_default()
                    ),
                    model: last_model,
                    tool_calls,
                };
            }
            if proposal::required(spec) {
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
                };
            }
            let key = call.id.clone().unwrap_or_else(|| format!("call-{index}"));
            match invoke_action(
                ctx,
                turn_id,
                spec,
                &input,
                &format!("turn:{turn_id}:{round}:{key}"),
            )
            .await
            {
                Ok((record, result)) => {
                    tool_calls.push(record);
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

async fn call_model(
    ctx: &TurnContext,
    turn_id: Uuid,
    round: u8,
    messages: &[ChatMessage],
    tools: &[Value],
    compiled: &conveyor_domain::prompt::CompiledPrompt,
) -> Result<Answer, ActionError> {
    let input = CompletionIn {
        model: None,
        messages: messages.to_vec(),
        tools: tools.to_vec(),
        tool_choice: None,
        temperature: None,
        max_tokens: Some(1024),
        response_format: None,
    };
    let request = InvokeRequest {
        credential_alias: None,
        action: "completions.create".to_owned(),
        input: serde_json::to_value(&input).map_err(ActionError::serialize)?,
        precondition: None,
        idempotency_key: Some(format!("turn:{turn_id}:{round}")),
        approval_id: None,
        actor_id: ctx.actor_id,
        actor_kind: ctx.actor_kind.as_actor_kind().to_owned(),
        role: ctx.role,
        policy: ctx.policy.clone(),
        authority: ctx.authority(),
        request_id: None,
        trace_id: None,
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
fn parse_answer(body: &Value) -> Result<Answer, ActionError> {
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
    let content = message["content"].as_str().unwrap_or_default().to_owned();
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

/// Invoke one action as the caller, returning its record and its output.
async fn invoke_action(
    ctx: &TurnContext,
    turn_id: Uuid,
    spec: &ActionSpec,
    input: &Value,
    idempotency_key: &str,
) -> Result<(ToolCallRecord, Value), ActionError> {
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
            actor_id: ctx.actor_id,
            actor_kind: ctx.actor_kind.as_actor_kind().to_owned(),
            role: ctx.role,
            policy: ctx.policy.clone(),
            authority: ctx.authority(),
            request_id: None,
            trace_id: None,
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
    for turn in &rows {
        outbox::append(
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
