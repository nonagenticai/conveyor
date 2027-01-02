#![forbid(unsafe_code)]
//! `process_runs.start` — a published process version starts a run on a card.
//!
//! This is NOT a second run state machine (S11 §5.2): it composes S06's `runs.create` and `runs.start`
//! in one transaction — the same card/board resolution, the same `uq_run_live` one-live-run-per-card
//! guard, the same `run.created`/`run.started` events — and adds only what is process-specific:
//! the version check, the card-type match, the materialised `run_step` trace, and the job that drives
//! the first step.
//!
//! **Which step runs first.** Every step is materialised `queued` at attempt 1, and exactly ONE
//! `process.step` job is enqueued for position 1. The executor (S11 step 8) claims a step with
//! `claim_run_step_tx` — a status-guarded `queued → running` claim — so leaving position 1 queued is
//! what lets it claim at all; enqueuing every position would let a later step claim before an earlier
//! one finished, because the claim does not check order. A retry appends the next attempt at the same
//! position and enqueues THAT attempt.
//!
//! **No `run.execute` job.** `worker::run_execute` is a bare `queued → running` hook (S11/S13 replace
//! its body); the transition happens here, so enqueueing it would be a second driver — and a `run:`
//! job would feed `reap_dead_runs_tx`, which reads a dead `run.execute` as "the run crashed".

use conveyor_domain::{RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::process::ProcessRecord;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::runs::{emit_run_event, read_record, run_out};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::invalid;
use super::process_error;
use super::views::ProcessRunStartIn;

const ACTION: &str = "process_runs.start";

/// The execution context a run starts under (D22 / CONTRACT §17).
///
/// One slot for the three executors the contract unifies — a process step, `agent.run` and an
/// external MCP task — resolved once, before the first step. `Unresolved` is the only arm S11 can
/// produce: `card_type.capability_id`, `capability_agent` and their tables are S15's `0020`. S15
/// fills [`resolve_start_context`] and the `Resolved` arm of [`ensure_start_ready`]; the enum is
/// public and explicit so "no capability declared" is a visible state, never a check that silently
/// passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartContext {
    /// No capability is bound to the card or the process; legacy process runs execute with
    /// the publisher's certified role and no capability checks.
    Unresolved,
    /// A capability binding was resolved; the run records it and readiness applies.
    Resolved {
        /// The capability the run executes under.
        capability_id: Uuid,
        /// The agent configuration the run was resolved against, when exactly one is bound.
        capability_agent_id: Option<Uuid>,
        /// Every executor the process's steps name. Empty when the process binds none, in which
        /// case the capability's single-active-executor rule applies.
        bound_agents: Vec<Uuid>,
    },
}

impl StartContext {
    /// The capability id the run records, if any.
    pub fn capability_id(&self) -> Option<Uuid> {
        match self {
            Self::Unresolved => None,
            Self::Resolved { capability_id, .. } => Some(*capability_id),
        }
    }

    /// The capability-agent id the run records, if any.
    pub fn capability_agent_id(&self) -> Option<Uuid> {
        match self {
            Self::Unresolved => None,
            Self::Resolved {
                capability_agent_id,
                ..
            } => *capability_agent_id,
        }
    }
}

/// Resolve the capability/agent a run starts under (D22 / CONTRACT §17).
///
/// **S15 fills this.** `card_type.capability_id` is the default path and `process.capability_id`
/// the nullable override; neither column exists yet, so the honest answer today is `Unresolved`.
/// The parameters are the inputs that resolution will need; they are deliberately part of the
/// signature so S15 changes a body, not the start path.
/// The process's own capability override.
///
/// `ProcessRecord` predates 0020's column; this reads the one column the resolver needs rather
/// than widening the record and every view built from it in a shared slice.
async fn process_capability_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    process_id: Uuid,
) -> Result<Option<Uuid>, ActionError> {
    let row: Option<(Option<Uuid>,)> =
        sqlx::query_as("SELECT capability_id FROM process WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(process_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| {
                tracing::error!(%error, action = ACTION, "read process capability");
                ActionError::internal()
            })?;
    Ok(row.and_then(|(capability_id,)| capability_id))
}

pub(crate) async fn resolve_start_context(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_type_id: Uuid,
    process: &ProcessRecord,
) -> Result<StartContext, ActionError> {
    let capability = match process_capability_tx(&mut *tx, tenant, process.id).await? {
        Some(capability_id) => {
            store::capability::get_capability_tx(&mut *tx, tenant, capability_id)
                .await
                .map_err(capability_error)?
        }
        None => store::capability::capability_for_card_type_tx(&mut *tx, tenant, card_type_id)
            .await
            .map_err(capability_error)?,
    };
    let Some(capability) = capability else {
        return Ok(StartContext::Unresolved);
    };

    // A process whose steps bind process agents (D29) names its executors directly: the
    // catalogue seeds one agent per process, but a tenant process may bind a different agent to
    // each step, so the set — not the "exactly one active executor" rule — is what is checked.
    let bound_agents = store::process::process_agent_ids_tx(&mut *tx, tenant, process.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ACTION, "read the process's bound agents");
            ActionError::internal()
        })?;
    let capability_agent_id = match bound_agents.as_slice() {
        [agent_id] => Some(*agent_id),
        [] => {
            let agents =
                store::capability::list_agents_tx(&mut *tx, tenant, Some(capability.id), 100)
                    .await
                    .map_err(capability_error)?;
            let active: Vec<_> = agents
                .into_iter()
                .filter(|agent| agent.status == "active")
                .collect();
            (active.len() == 1).then(|| active[0].id)
        }
        // Several agents, each bound to its own step: the run records no single executor and
        // readiness checks every one of them.
        _ => None,
    };
    Ok(StartContext::Resolved {
        capability_id: capability.id,
        capability_agent_id,
        bound_agents,
    })
}

/// The executor a run records when it names a job binding (SPEC_V2 §4.4; v1-p44-1).
///
/// An `internal_agent` binding pins the one agent that may run its work. That pin is
/// authoritative: the run records it, and a process that resolves a different executor — a
/// step's `process_agent_id` (D29), or the capability's single active agent — is refused
/// `409 job_binding_executor_mismatch` rather than recording the binding's agent while executing
/// the process's. A binding that pins no agent (a `procedure` executor) keeps the start context's
/// own resolution.
///
/// The process's resolved executors are its bound step agents when it binds any, and the
/// capability's single active agent otherwise. `Unresolved` means no capability was declared,
/// but the process may still name step agents; they are read directly.
async fn binding_executor_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    process_id: Uuid,
    start_context: &StartContext,
    binding_id: Uuid,
    pinned: Option<Uuid>,
) -> Result<Option<Uuid>, ActionError> {
    let Some(pinned) = pinned else {
        return Ok(start_context.capability_agent_id());
    };
    let process_agents: Vec<Uuid> = match start_context {
        StartContext::Resolved {
            capability_agent_id,
            bound_agents,
            ..
        } => {
            if bound_agents.is_empty() {
                capability_agent_id.iter().copied().collect()
            } else {
                bound_agents.to_vec()
            }
        }
        StartContext::Unresolved => {
            store::process::process_agent_ids_tx(&mut *tx, tenant, process_id)
                .await
                .map_err(|error| {
                    tracing::error!(%error, action = ACTION, "read the process's bound agents");
                    ActionError::internal()
                })?
        }
    };
    if let Some(other) = process_agents
        .iter()
        .copied()
        .find(|agent| *agent != pinned)
    {
        return Err(ActionError::new(
            409,
            "job_binding_executor_mismatch",
            format!(
                "the job binding {binding_id} pins capability agent {pinned}, but the process \
                 resolves executor {other}; a binding's executor is authoritative, so the run is \
                 refused rather than executing a different agent"
            ),
        ));
    }
    Ok(Some(pinned))
}

/// The pre-run readiness guard (D22 / CONTRACT §17).
///
/// Runs after resolution and **before** the run row, the `run_step` rows or the first job commit:
/// a refusal leaves zero `run_step` rows and no live-run slot held. `Unresolved` means no
/// capability was declared, so there is nothing to check; `Resolved` asks the one readiness
/// computation `capabilities.get` also returns. The refusal's `errors[]` is `readiness_fields`'s
/// output — the SAME array the GET returns as `blocking[]`, so the two surfaces cannot drift.
async fn ensure_start_ready(
    tx: &mut PgConnection,
    tenant: TenantId,
    context: &StartContext,
) -> Result<(), ActionError> {
    let StartContext::Resolved {
        capability_id,
        bound_agents,
        ..
    } = context
    else {
        return Ok(());
    };
    // The guard itself is shared with every other run-start seam; this seam only maps its
    // resolved context onto it.
    crate::capability::readiness::ensure_run_start_ready_tx(
        &mut *tx,
        tenant,
        Some(*capability_id),
        bound_agents,
        ACTION,
    )
    .await
}

fn capability_error(error: conveyor_store::capability::CapabilityStoreError) -> ActionError {
    use conveyor_store::capability::CapabilityStoreError;
    match error {
        CapabilityStoreError::NotFound => ActionError::resource_not_found("such capability"),
        CapabilityStoreError::Database(error) => {
            tracing::error!(%error, action = ACTION, "capability readiness read failed");
            ActionError::internal()
        }
        other => ActionError::new(500, "internal", format!("{ACTION}: {other}")),
    }
}

/// Refuse to start or pull a card the coach blocks, whose question is open, or whose question was
/// answered no.
pub(crate) async fn ensure_coach_admits_tx(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let refusal = store::coach::dispatch_refusal_tx(&mut *tx, tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(error = %error, action, "coach remedy: enforce");
            ActionError::internal()
        })?;
    match refusal {
        Some(store::coach::RemedyEffect::Blocked) => Err(ActionError::new(
            409,
            "coach_blocked",
            "the coach blocks this card; it starts when a person starts it or answers the coach's \
             next question with yes",
        )),
        Some(store::coach::RemedyEffect::AskPending) => {
            Err(ask_pending(&mut *tx, tenant, card_id, action).await?)
        }
        Some(store::coach::RemedyEffect::AskRefused) => Err(ActionError::new(
            409,
            "coach_answered_no",
            "a person answered the coach's question about this card with no; it starts when a \
             person starts it or answers a later question with yes",
        )),
        _ => Ok(()),
    }
}

/// The refusal that shows the open question, so whoever wanted the start can answer it instead.
async fn ask_pending(
    tx: &mut PgConnection,
    tenant: TenantId,
    card_id: Uuid,
    action: &str,
) -> Result<ActionError, ActionError> {
    let question = store::coach::open_question_tx(tx, tenant, card_id)
        .await
        .map_err(|error| {
            tracing::error!(error = %error, action, "coach remedy: read the open question");
            ActionError::internal()
        })?;
    Ok(ActionError::new(
        409,
        "coach_ask_pending",
        match question {
            Some((id, text)) => format!(
                "the coach asked about this card and approval {id} must be answered before the \
                 next run: {text}"
            ),
            None => "the card's coach remedy asks a human; the gate must approve before the next \
                     run"
            .to_owned(),
        },
    ))
}

/// [`ensure_coach_admits_tx`] for a new root run, which also knows who starts it.
///
/// A person's own start lifts an earlier no and a block, because both hold the card for a person;
/// a model that works for that person lifts neither
/// ([`crate::coach::answer::is_persons_start`]). An open question is answered, never started past. The engine carrying out a yes
/// ([`crate::coach::answer::ACTION`]) has made its own check of the card's questions.
pub(crate) async fn ensure_coach_admits_start_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    card_id: Uuid,
    action: &str,
) -> Result<(), ActionError> {
    let refused = match ensure_coach_admits_tx(&mut *tx, ctx.tenant, card_id, action).await {
        Ok(()) => return Ok(()),
        Err(error) => error,
    };
    match refused.code {
        "coach_ask_pending" if ctx.action == crate::coach::answer::ACTION => Ok(()),
        "coach_answered_no" | "coach_blocked" if crate::coach::answer::is_persons_start(ctx) => {
            let failed = |error: String| {
                tracing::error!(error, action, "coach remedy: lift the hold");
                ActionError::internal()
            };
            store::card::lock_card_tx(&mut *tx, ctx.tenant, card_id)
                .await
                .map_err(|error| failed(error.to_string()))?;
            let by = serde_json::json!({ "by": ctx.actor_id, "action": action });
            store::coach::lift_block_tx(&mut *tx, ctx.tenant, card_id, &by)
                .await
                .map_err(|error| failed(error.to_string()))?;
            store::coach::release_refused_asks_tx(tx, ctx.tenant, card_id, None, &by)
                .await
                .map_err(|error| failed(error.to_string()))
        }
        _ => Err(refused),
    }
}

/// The pre-run readiness guard (D22 / CONTRACT §17).
///
/// The version a caller named is not published, so it cannot run.
fn not_published() -> ActionError {
    ActionError::new(
        409,
        "process.not_published",
        "the process is not published; only a published version can start a run",
    )
}

/// The card is not of the type the process drives.
fn card_type_mismatch(process: &ProcessRecord) -> ActionError {
    ActionError::new(
        409,
        "process.card_type_mismatch",
        format!(
            "the card's type does not match the process's (process {} version {})",
            process.key, process.version
        ),
    )
}

/// Whether the engine starts this run as a step of a run that is already going.
///
/// Such a child is part of work that was admitted when its root started. A start that only names a
/// parent, by any other caller or for a process that step does not call, is a start of its own.
async fn is_engines_child_tx(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    input: &ProcessRunStartIn,
    process_id: Uuid,
) -> Result<bool, ActionError> {
    let Some(parent) = input.parent_run_id else {
        return Ok(false);
    };
    let engine = ctx.actor_kind == "service"
        && ctx.channel.is_none()
        && !crate::coach::answer::is_by_model(ctx);
    if !engine {
        return Ok(false);
    }
    store::process::running_step_calls_tx(
        &mut *tx,
        ctx.tenant,
        parent,
        input.step_id,
        input.workflow_step_id,
        process_id,
    )
    .await
    .map_err(|error| process_error(error, ACTION))
}

/// Start a run of a published process on a card.
///
/// One transaction: card/board resolution, version + card-type checks, the queued run, its
/// materialised steps, the `queued → running` transition, the first step's job and both run events.
/// A caller-supplied `Idempotency-Key` replays the stored response instead of creating a second run;
/// without one, `uq_run_live` makes a second start on a live card a `409`.
#[crate::action(
    name = "process_runs.start",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
pub(crate) async fn process_runs_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: ProcessRunStartIn,
) -> Result<HandlerOutput<crate::control::RunOut>, ActionError> {
    // The tree edge is the parent's own step kind: a process parent names `step_id` (its
    // `process_step`), a workflow parent names `workflow_step_id` (its `run_step`). A root names
    // neither. Refusing the mixed cases here keeps the store's check a backstop (0037, W5).
    match (input.parent_run_id, input.step_id, input.workflow_step_id) {
        (None, None, None) | (Some(_), Some(_), None) | (Some(_), None, Some(_)) => {}
        (Some(_), Some(_), Some(_)) => {
            return Err(ActionError::new(
                422,
                "process.step_ambiguous",
                "a child names either step_id (a process parent) or workflow_step_id (a workflow \
                 parent), not both",
            ));
        }
        (Some(_), None, None) => {
            return Err(ActionError::new(
                422,
                "process.step_required",
                "a child must name the step that started it",
            ));
        }
        (None, Some(_), _) | (None, _, Some(_)) => {
            return Err(ActionError::new(
                422,
                "process.step_without_parent",
                "a step id is only meaningful with parent_run_id",
            ));
        }
    }
    let card = store::card::get_card_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| crate::control::store_error(error, ACTION))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    let board = store::board::get_board_tx(&mut *tx, ctx.tenant, card.board_id)
        .await
        .map_err(|error| crate::control::store_error(error, ACTION))?
        .ok_or_else(|| ActionError::resource_not_found("board"))?;

    // The one project-start authority (#2604): a card on a project that is not active, whose
    // tranche is unauthorised, whose typed `blocks` dependencies are open, or whose declared
    // inception outputs are not published, cannot start a ROOT run. A child run is a step
    // already executing inside a started process; re-checking there would break a live run
    // when a status moves.
    if input.parent_run_id.is_none() {
        crate::programme::assert_project_can_start(&mut *tx, ctx.tenant, board.project_id).await?;
        // SPEC_V2 §5.8 (D69): a ROOT run on a work package starts only from an INVEST-ready
        // spec — the same gate `runs.create` and `cards.assign` take, so this seam cannot start
        // what the explicit entry point refuses. It sits ahead of every write below, so a
        // refusal leaves no run row, step or job. A CHILD is a step already executing inside a
        // started process and is not re-gated.
        crate::control::run_create::assert_work_package_ready_tx(
            &mut *tx,
            ctx.tenant,
            input.card_id,
        )
        .await?;
        // Issue #2601: a card carrying a WBS node runs only under the project that owns the
        // node, whichever project's board it sits on. Same guard as `runs.create`, before any
        // run row, step or job.
        crate::control::run_create::assert_card_wbs_project_tx(
            &mut *tx,
            ctx.tenant,
            input.card_id,
            board.project_id,
            ACTION,
        )
        .await?;
    }

    let process = resolve_version(&mut *tx, ctx.tenant, &input).await?;

    // v1-p6-1: the coach's remedy was applied when it was recorded; the dispatch enforces it. A
    // block, a pending ask and a standing no refuse the run.
    if !is_engines_child_tx(&mut *tx, &ctx, &input, process.id).await? {
        ensure_coach_admits_start_tx(&mut *tx, &ctx, input.card_id, ACTION).await?;
    }

    if let Some(card_type_id) = process.card_type_id
        && card.card_type_id != card_type_id
    {
        return Err(card_type_mismatch(&process));
    }

    // The cord stops this row by its scope: the run's project, the project's programme and the
    // card's own work package. A tenant cord still stops every row.
    crate::control::run_create::ensure_andon_tx(
        &mut *tx,
        ctx.tenant,
        board.project_id,
        Some(card.id),
        ACTION,
        "started",
    )
    .await?;

    let steps = store::process::list_steps_tx(&mut *tx, ctx.tenant, process.id)
        .await
        .map_err(|error| process_error(error, ACTION))?;
    // Publish refuses a step-less process (process.no_steps), so this is unreachable through the
    // API. Fail closed rather than commit a running run with nothing to execute.
    if steps.is_empty() {
        return Err(ActionError::new(
            409,
            "process.no_steps",
            "the published process has no steps; there is nothing to run",
        ));
    }

    // D22 / CONTRACT §17: resolve once, check readiness BEFORE anything is written, and record
    // the result on the run. Step 9 must not add a second start path; S15 fills the two functions.
    let start_context =
        resolve_start_context(&mut *tx, ctx.tenant, card.card_type_id, &process).await?;
    ensure_start_ready(&mut *tx, ctx.tenant, &start_context).await?;
    // A step may name a capability, and its agent works under its own: either may be another one
    // than the process's, or the only one when the process names none.
    let step_capabilities: Vec<Uuid> = steps.iter().filter_map(|step| step.capability_id).collect();
    let step_agents = store::process::process_agent_ids_tx(&mut *tx, ctx.tenant, process.id)
        .await
        .map_err(|error| {
            tracing::error!(%error, action = ACTION, "read the process's bound agents");
            ActionError::internal()
        })?;
    store::run::ensure_capabilities_active_tx(
        &mut *tx,
        ctx.tenant,
        &step_capabilities,
        &step_agents,
        None,
    )
    .await
    .map_err(|error| crate::control::run_error(error, ACTION))?;

    let attempt = store::run::next_attempt_for_card_tx(&mut *tx, ctx.tenant, card.id)
        .await
        .map_err(|error| crate::control::store_error(error, ACTION))?;
    let mut inputs = if input.inputs.is_null() {
        serde_json::json!({})
    } else {
        input.inputs.clone()
    };
    // A child run (a workflow procedure node or a process call step) inherits the parent's run
    // spend ceiling unless it declares its own: the budget gate reads `run.inputs.limits` on the
    // run that makes the model call, and a procedure child is a separate run row. Without this
    // forwarding, a `produce.run` with top-level limits would still refuse a procedure's speech
    // call with `tool_budget_exceeded` even though the parent declared a real ceiling.
    if let Some(parent_id) = input.parent_run_id {
        let parent_limits: Option<serde_json::Value> = sqlx::query_scalar(
            "SELECT COALESCE(inputs->'limits', 'null'::jsonb) FROM run \
                 WHERE tenant_id = $1 AND id = $2",
        )
        .bind(ctx.tenant.as_uuid())
        .bind(parent_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| crate::control::store_error(error, ACTION))?;
        if let Some(limits) = parent_limits.filter(|value| !value.is_null())
            && let Some(object) = inputs.as_object_mut()
        {
            object.entry("limits".to_owned()).or_insert(limits);
        }
    }
    // T16 P4: a run that names a binding must name the binding that pins THIS process. The
    // store refuses a retired/draft binding and a stale release hash; this refuses a binding for
    // some other procedure, which no release-hash check could catch. v1-p44-1: the binding also
    // pins the executor, so the run records ITS agent and refuses a process that resolves
    // another one — the record and the execution may never name different agents.
    let mut run_capability_agent_id = start_context.capability_agent_id();
    if let Some(binding_id) = input.job_binding_id {
        let binding = store::organisation::job_binding_get_tx(&mut *tx, ctx.tenant, binding_id)
            .await
            .map_err(|error| match error {
                store::organisation::OrganisationStoreError::NotFound(_) => {
                    ActionError::resource_not_found("job binding")
                }
                other => {
                    tracing::error!(error = %other, "read the run's job binding");
                    ActionError::internal()
                }
            })?;
        if binding.process_id != Some(process.id) {
            return Err(ActionError::new(
                422,
                "binding_wrong_process",
                format!(
                    "the binding {binding_id} pins {:?}, not the published process {}",
                    binding.process_id, process.id
                ),
            ));
        }
        // A CHILD's binding is its parent's — `insert_child_run_tx` ignores this input and pins
        // the parent's row — so only a ROOT run's own binding chooses its executor.
        if input.parent_run_id.is_none() {
            run_capability_agent_id = binding_executor_tx(
                &mut *tx,
                ctx.tenant,
                process.id,
                &start_context,
                binding_id,
                binding.capability_agent_id,
            )
            .await?;
        }
        // #526 / D45: an internal-agent run cannot start without a declared spend ceiling; the
        // run may declare one in its own inputs, otherwise the binding must carry it.
        crate::invoke::ensure_binding_budget(&mut *tx, ctx.tenant, binding_id, &inputs).await?;
    }
    let new_run = store::run::NewRun {
        card_id: Some(card.id),
        project_id: board.project_id,
        attempt,
        correlation_id: None,
        process_id: Some(process.id),
        inputs,
        capability_id: start_context.capability_id(),
        capability_agent_id: run_capability_agent_id,
        parent_run_id: input.parent_run_id,
        step_id: input.step_id,
        workflow_step_id: input.workflow_step_id,
        // `insert_child_run_tx` derives the depth from the parent; a root is 0.
        depth: 0,
        // The run pins the process version it executes (CONTRACT §21).
        process_version: process.version,
        // A process run is typed as such: it may be bound (T16) or run unbound.
        kind: store::run::RunKind::Process,
        // T16: the caller may pin the run to its organisation binding. The store resolves the
        // pin (a retired/draft binding or a stale hash refuses before the INSERT); the handler
        // has already required that the binding names THIS published process.
        job_binding_id: input.job_binding_id,
        release_hash: input.release_hash.clone(),
    };
    let run = match input.parent_run_id {
        Some(parent) => store::run::insert_child_run_tx(&mut *tx, ctx.tenant, parent, &new_run)
            .await
            .map_err(|error| crate::control::run_error(error, ACTION))?,
        None => {
            let run = store::run::insert_run_tx(&mut *tx, ctx.tenant, &new_run)
                .await
                .map_err(|error| crate::control::run_error(error, ACTION))?;
            // §5.8 (conveyor#1099): a ROOT run on a work-package card records the plan it
            // executes and pins the spec version. A child inherits its parent's plan in the
            // store. The plan is written in this transaction, before any step row exists.
            let (plan, version) =
                crate::control::run_create::card_plan_tx(&mut *tx, ctx.tenant, card.id, ACTION)
                    .await?;
            store::run::set_run_plan_tx(&mut *tx, ctx.tenant, run.id, &plan, version)
                .await
                .map_err(|error| crate::control::run_error(error, ACTION))?;
            run
        }
    };
    crate::control::record_starter_tx(&mut *tx, &ctx, run.id, ACTION).await?;

    // `run.created` carries the QUEUED representation, exactly as `runs.create` writes it — a
    // subscriber sees the same pair of events an ordinary run produces.
    let queued_record = read_record(tx, &ctx, run.id, ACTION).await?;
    let queued_out = run_out(&queued_record);
    emit_run_event(
        &mut *tx,
        &ctx,
        run.id,
        "run.created",
        serde_json::json!({
            "run_id": run.id,
            "card_id": run.card_id,
            "attempt": run.attempt,
        }),
        serde_json::to_value(&queued_out).unwrap_or(serde_json::Value::Null),
    )
    .await?;

    store::process::materialise_run_steps_tx(&mut *tx, ctx.tenant, run.id, &steps)
        .await
        .map_err(|error| process_error(error, ACTION))?;
    let started = store::run::transition_run_tx(&mut *tx, ctx.tenant, run.id, RunStatus::Running)
        .await
        .map_err(|error| crate::control::run_error(error, ACTION))?;
    store::process::enqueue_process_step_tx(&mut *tx, ctx.tenant, run.id, 1, 1)
        .await
        .map_err(|error| crate::control::store_error(error, ACTION))?;

    let record = read_record(tx, &ctx, started.id, ACTION).await?;
    let out = run_out(&record);
    emit_run_event(
        &mut *tx,
        &ctx,
        started.id,
        "run.started",
        serde_json::json!({ "run_id": started.id, "attempt": started.attempt }),
        serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
    )
    .await?;

    Ok(HandlerOutput::created(out).with_etag(started.version.etag()))
}

/// The process version to run, by id or by published key.
///
/// A key resolves its PUBLISHED version: absent-but-present-in-another-status is a `409`
/// `process.not_published`, a key with no rows at all a `404`. An id may name any row; only a
/// published one runs.
async fn resolve_version(
    conn: &mut PgConnection,
    tenant: TenantId,
    input: &ProcessRunStartIn,
) -> Result<ProcessRecord, ActionError> {
    match (input.process_id, input.process_key.as_deref()) {
        (Some(id), None) => {
            let record = store::process::get_process_tx(conn, tenant, id)
                .await
                .map_err(|error| process_error(error, ACTION))?
                .ok_or_else(|| ActionError::resource_not_found("process"))?;
            if record.status != "published" {
                return Err(not_published());
            }
            Ok(record)
        }
        (None, Some(key)) => {
            let published = store::process::published_by_key_tx(conn, tenant, key)
                .await
                .map_err(|error| process_error(error, ACTION))?;
            match published {
                Some(record) => Ok(record),
                None => {
                    // Distinguish "this key exists as a draft/retired version" from "no such key".
                    let exists = store::process::get_process_by_key_tx(conn, tenant, key, None)
                        .await
                        .map_err(|error| process_error(error, ACTION))?
                        .is_some();
                    Err(if exists {
                        not_published()
                    } else {
                        ActionError::resource_not_found("process")
                    })
                }
            }
        }
        (Some(_), Some(_)) => Err(invalid(
            "process_key",
            "invalid_value",
            "name either process_id or process_key, not both",
        )),
        (None, None) => Err(invalid(
            "process_id",
            "required",
            "name a process_id or a process_key",
        )),
    }
}
