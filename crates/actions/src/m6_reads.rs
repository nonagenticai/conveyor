#![forbid(unsafe_code)]
//! M2 leftovers — the free pause, resume and regenerate calls over the existing run/process
//! tables (local source; preflight pending; live-pending).
//!
//! The existing run operability actions already cover the trace and restart preview:
//! `runs.checkpoints_get`, `runs.checkpoints_edit` and `runs.restart_plan` read/edit the
//! `run_step` attempt rows as checkpoints and derive the restart plan without writing. This
//! module adds the three calls the M2 orchestration design still named as gaps:
//!
//! * `runs.pause` — a **free pause** with no approval gate: `running → waiting_approval` through
//!   the domain transition table, refusing a run that already carries a pending approval gate
//!   or a workflow run. No new run status, checkpoint table or scheduler is added; the existing
//!   `waiting_approval` parking state stops the process step executor from claiming or chaining.
//! * `runs.resume` — `waiting_approval → running` only when no pending approval gate exists
//!   (an approval-gated run resumes through `approvals.decide`, never here). It re-enqueues the
//!   lowest pending process step, or the `run.execute` job for a non-process run.
//! * `runs.regenerate` — starts a **new** root process run on the same card from the source
//!   run's pinned process version, carrying the source run's inputs (optionally replaced by a
//!   caller-supplied object), through the one `process_runs.start` path. The source run is
//!   never mutated; a live or non-process source is refused.
//!
//! No second scheduler, run store or process store is introduced.

use conveyor_domain::RunStatus;
use conveyor_store as store;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::control::runs::{emit_run_event, read_record, run_out};
use crate::control::{approval_error, invalid, run_error, store_error};
use crate::invoke::{ActionError, HandlerCtx};
use crate::process::runs::process_runs_start;
use crate::process::views::ProcessRunStartIn;
use crate::spec::HandlerOutput;

fn optional_reason(reason: Option<String>) -> Option<String> {
    reason
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn version_of(value: &conveyor_domain::Version) -> i64 {
    i64::try_from(value.get()).unwrap_or(i64::MAX)
}

async fn pending_approval_count(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    run_id: Uuid,
    action: &str,
) -> Result<usize, ActionError> {
    let rows = store::approval::list_approvals_tx(
        &mut *tx,
        ctx.tenant,
        Some("pending"),
        Some(run_id),
        None,
        None,
        None,
        None,
        1,
    )
    .await
    .map_err(|error| approval_error(error, action))?;
    Ok(rows.len())
}

// ── runs.pause ───────────────────────────────────────────────────────────────────────────

/// `runs.pause` input: the run and an optional reason recorded on the event.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunPauseIn {
    /// The running run.
    pub id: Uuid,
    /// Why the run was paused; recorded on `run.paused`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `runs.pause` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunPauseOut {
    /// The run id.
    pub id: String,
    /// The new status (`waiting_approval`).
    pub status: String,
    /// Always `free_pause`: no approval gate was opened.
    pub mode: String,
    /// Always `false`: a free pause opens no approval row.
    pub approval_required: bool,
    /// The recorded reason, when one was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The row version after the transition.
    pub version: i64,
}

/// `runs.pause` — free pause a running run into `waiting_approval` without a gate.
#[crate::action(
    name = "runs.pause",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_pause(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunPauseIn,
) -> Result<HandlerOutput<RunPauseOut>, ActionError> {
    let action = "runs.pause";
    let current = store::run::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    if current.status != RunStatus::Running {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "run {} is {}; only a running run can be paused",
                current.id, current.status
            ),
        ));
    }
    let context = store::run::get_run_context_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    if context.kind == store::run::RunKind::Workflow {
        return Err(ActionError::new(
            409,
            "run.pause_unsupported",
            "a workflow run advances through its workflow ticks; free pause covers process, job \
             and project runs",
        ));
    }
    if pending_approval_count(&mut *tx, &ctx, input.id, action).await? > 0 {
        return Err(ActionError::new(
            409,
            "run.pause_gated",
            format!(
                "run {} already has a pending approval gate; decide the gate instead of pausing",
                input.id
            ),
        ));
    }
    let reason = optional_reason(input.reason);
    let paused =
        store::run::transition_run_tx(&mut *tx, ctx.tenant, input.id, RunStatus::WaitingApproval)
            .await
            .map_err(|error| run_error(error, action))?;
    let record = read_record(tx, &ctx, paused.id, action).await?;
    let out = run_out(&record);
    emit_run_event(
        &mut *tx,
        &ctx,
        paused.id,
        "run.paused",
        serde_json::json!({
            "run_id": paused.id,
            "reason": reason.clone(),
            "mode": "free_pause",
        }),
        serde_json::to_value(&out).unwrap_or(Value::Null),
    )
    .await?;
    // Keep the tenant-wide presence pointer in step with the stored status; no approval row was
    // opened, so `approvals` stays empty.
    crate::control::presence::publish_from_event_tx(
        &mut *tx,
        ctx.tenant,
        paused.id,
        "run.waiting_approval",
    )
    .await?;
    Ok(HandlerOutput::ok(RunPauseOut {
        id: paused.id.to_string(),
        status: paused.status.as_str().to_owned(),
        mode: "free_pause".to_owned(),
        approval_required: false,
        reason,
        version: version_of(&paused.version),
    })
    .with_etag(paused.version.etag()))
}

// ── runs.resume ──────────────────────────────────────────────────────────────────────────

/// `runs.resume` input: the paused run and an optional reason.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunResumeIn {
    /// The free-paused run (`waiting_approval` with no pending approval gate).
    pub id: Uuid,
    /// Why the run was resumed; recorded on `run.resumed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `runs.resume` answer.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunResumeOut {
    /// The run id.
    pub id: String,
    /// The new status (`running`).
    pub status: String,
    /// `process_step | run_execute | none`.
    pub requeued: String,
    /// The process step position re-enqueued, when one was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_position: Option<i32>,
    /// The process step attempt re-enqueued, when one was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_attempt: Option<i32>,
    /// The recorded reason, when one was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The row version after the transition.
    pub version: i64,
}

/// `runs.resume` — resume a free-paused run, never an approval-gated one.
#[crate::action(
    name = "runs.resume",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_resume(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunResumeIn,
) -> Result<HandlerOutput<RunResumeOut>, ActionError> {
    let action = "runs.resume";
    let current = store::run::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    if current.status != RunStatus::WaitingApproval {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "run {} is {}; only a waiting run can resume",
                current.id, current.status
            ),
        ));
    }
    if pending_approval_count(&mut *tx, &ctx, input.id, action).await? > 0 {
        return Err(ActionError::new(
            409,
            "run.resume_gated",
            format!(
                "run {} is waiting on an approval gate; decide the approval through approvals.decide \
                 instead of resuming it",
                input.id
            ),
        ));
    }
    let context = store::run::get_run_context_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    let pending_step = if context.process_id.is_some() {
        let step = store::process::next_pending_step_tx(&mut *tx, ctx.tenant, current.id)
            .await
            .map_err(|error| crate::process::process_error(error, action))?;
        if step.is_none() {
            return Err(ActionError::new(
                409,
                "run.nothing_to_resume",
                format!(
                    "run {} has no queued or running process step; start a new run with \
                     runs.regenerate or inspect runs.restart_plan",
                    current.id
                ),
            ));
        }
        step
    } else {
        None
    };
    let reason = optional_reason(input.reason);
    let resumed = store::run::transition_run_tx(&mut *tx, ctx.tenant, input.id, RunStatus::Running)
        .await
        .map_err(|error| run_error(error, action))?;
    let (requeued, next_position, next_attempt) = if let Some(step) = pending_step {
        store::process::enqueue_process_step_tx(
            &mut *tx,
            ctx.tenant,
            resumed.id,
            step.position,
            step.attempt,
        )
        .await
        .map_err(|error| store_error(error, action))?;
        (
            "process_step".to_owned(),
            Some(step.position),
            Some(step.attempt),
        )
    } else {
        store::run::enqueue_run_execute_tx(&mut *tx, ctx.tenant, resumed.id)
            .await
            .map_err(|error| store_error(error, action))?;
        ("run_execute".to_owned(), None, None)
    };
    let record = read_record(tx, &ctx, resumed.id, action).await?;
    let out = run_out(&record);
    emit_run_event(
        &mut *tx,
        &ctx,
        resumed.id,
        "run.resumed",
        serde_json::json!({
            "run_id": resumed.id,
            "reason": reason.clone(),
            "requeued": requeued.clone(),
            "next_position": next_position,
            "next_attempt": next_attempt,
        }),
        serde_json::to_value(&out).unwrap_or(Value::Null),
    )
    .await?;
    crate::control::presence::publish_from_event_tx(
        &mut *tx,
        ctx.tenant,
        resumed.id,
        "run.started",
    )
    .await?;
    Ok(HandlerOutput::ok(RunResumeOut {
        id: resumed.id.to_string(),
        status: resumed.status.as_str().to_owned(),
        requeued,
        next_position,
        next_attempt,
        reason,
        version: version_of(&resumed.version),
    })
    .with_etag(resumed.version.etag()))
}

// ── runs.regenerate ──────────────────────────────────────────────────────────────────────

/// `runs.regenerate` input: the source run and an optional replacement input document.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RunRegenerateIn {
    /// The terminal source process run.
    pub run_id: Uuid,
    /// Replacement inputs (a JSON object); absent or null reuses the source run's inputs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<Value>,
}

/// `runs.regenerate` answer: the new run and the source run it never mutated.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunRegenerateOut {
    /// The source run.
    pub source_run_id: String,
    /// The source run's status (unchanged).
    pub source_status: String,
    /// The source run's version (unchanged).
    pub source_version: i64,
    /// The inputs the new run started with.
    pub inputs: Value,
    /// The newly created root process run.
    pub run: crate::control::RunOut,
    /// True when the caller supplied a replacement input object.
    pub inputs_overridden: bool,
    /// Honest notes about the derivation.
    pub notes: Vec<String>,
}

/// `runs.regenerate` — start a new process run from a terminal source run without mutating it.
#[crate::action(
    name = "runs.regenerate",
    version = 1,
    kind = "internal",
    scopes = ["processes:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_regenerate(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunRegenerateIn,
) -> Result<HandlerOutput<RunRegenerateOut>, ActionError> {
    let action = "runs.regenerate";
    let source = read_record(tx, &ctx, input.run_id, action).await?;
    if !source.run.status.is_terminal() {
        return Err(ActionError::new(
            409,
            "run_not_terminal",
            format!(
                "run {} is {}; regenerate starts a new run only from a terminal source run",
                source.run.id, source.run.status
            ),
        ));
    }
    let context = store::run::get_run_context_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    let card_id = context.card_id.ok_or_else(|| {
        ActionError::new(
            422,
            "run.regenerate_requires_card",
            "the source run has no card, so there is no work package to regenerate from",
        )
    })?;
    let process_id = context.process_id.ok_or_else(|| {
        ActionError::new(
            422,
            "run.regenerate_not_process",
            "the source run is not process-driven; only a process run has stages to regenerate",
        )
    })?;
    let (derived_inputs, overridden) = match input.inputs {
        None | Some(Value::Null) => (context.inputs.clone(), false),
        Some(value @ Value::Object(_)) => (value, true),
        Some(_) => {
            return Err(invalid(
                "inputs",
                "invalid_value",
                "inputs must be a JSON object or null",
            ));
        }
    };
    let started = process_runs_start(
        &mut *tx,
        ctx.clone(),
        ProcessRunStartIn {
            card_id,
            process_id: Some(process_id),
            process_key: None,
            inputs: derived_inputs.clone(),
            job_binding_id: context.job_binding_id,
            release_hash: context.release_hash.clone(),
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
        },
    )
    .await?;
    let mut output = HandlerOutput::created(RunRegenerateOut {
        source_run_id: source.run.id.to_string(),
        source_status: source.run.status.as_str().to_owned(),
        source_version: version_of(&source.run.version),
        inputs: derived_inputs,
        run: started.value,
        inputs_overridden: overridden,
        notes: vec![
            "a new root process run was started on the same card from the source run's pinned \
             process version through process_runs.start; the source run was not mutated"
                .to_owned(),
        ],
    });
    if let Some(etag) = started.etag {
        output = output.with_etag(etag);
    }
    Ok(output)
}
