#![forbid(unsafe_code)]
//! Run actions: `runs.create`, `.start`, `.finish`, `.cancel`, `.abandon`, `.list` (S06 §5.2).
//!
//! Creation is refused `409 andon-engaged` (S06 §5.5) and deduped by `uq_run_live`; the
//! queued row, its `run.execute` job and its `run.created` event commit in one transaction,
//! so a committed run is always driving and a rolled-back one leaves no job behind
//! (CONTRACT §7). Start/finish/cancel are status-guarded transitions through
//! `store::run::transition_run_tx` (CONTRACT §3): a run whose state moved underneath the
//! caller is a `409` carrying the current status, never a precondition failure. Finish
//! records the failure class through `store::run::fail_run_tx`; list pages on
//! `(created_at, id)` with the decoded cursor from `store::actions::decode_time_cursor`.

use chrono::{DateTime, Utc};
use conveyor_domain::RunStatus;
use conveyor_store as store;
use conveyor_store::run::{NUDGE_MAX_CHARS, RunRecord};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::board::events::{RawEvent, append_raw_event};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;

use super::run_create::{BoundRun, create_bound_run_tx};
use super::views::{
    IdIn, RunAbandonIn, RunAncestorsIn, RunAncestorsOut, RunCancelIn, RunCheckpointEditIn,
    RunCheckpointOut, RunCheckpointsGetIn, RunCheckpointsOut, RunCreateIn, RunFinishIn, RunGetIn,
    RunGetOut, RunJobOut, RunListIn, RunOut, RunProcessRef, RunRestartPlanIn, RunRestartPlanOut,
    RunRestartPlanStepOut, RunStepOut, RunTreeChildOut, RunTreeOut,
};
use super::{invalid, parse_run_status, run_error, store_error};

/// An abandoned run is terminal and refuses every later transition with the stable
/// `409 run_abandoned` refusal (MECH.3.2), never a generic state conflict.
fn refuse_if_abandoned(status: RunStatus, run_id: Uuid, action: &str) -> Result<(), ActionError> {
    if status == RunStatus::Abandoned {
        return Err(ActionError::new(
            409,
            "run_abandoned",
            format!("{action}: run {run_id} was abandoned and refuses later transitions"),
        ));
    }
    Ok(())
}

/// One run as every run action returns it.
pub(crate) fn run_out(record: &RunRecord) -> RunOut {
    let run = &record.run;
    RunOut {
        id: run.id.to_string(),
        card_id: run.card_id.map(|id| id.to_string()),
        project_id: run.project_id.to_string(),
        status: run.status.as_str().to_owned(),
        attempt: run.attempt,
        error_class: run.error_class.clone(),
        error_message: run.error_message.clone(),
        started_at: run.started_at,
        finished_at: run.finished_at,
        version: i64::try_from(run.version.get()).unwrap_or(i64::MAX),
        process_step_id: record.process_step_id.map(|id| id.to_string()),
        workflow_step_id: record.workflow_step_id.map(|id| id.to_string()),
        job_binding_id: record.job_binding_id.map(|id| id.to_string()),
        release_hash: record.release_hash.clone(),
        executor_kind: record.executor_kind.clone(),
        created_at: record.created_at,
        scenario_keys: record.scenario_keys.clone(),
        work_package_spec_version: record.work_package_spec_version,
        // Only `runs.get` loads the trace, so only it can compose a declared output (S18 P3b).
        output: Value::Null,
    }
}

/// Compose a process run's declared outputs from its stored trace (S18 P3b).
///
/// `declared` is the process version's `outputs` ([`store::process::ProcessRecord::outputs`],
/// seeded from `ProcessSpec.outputs`). A process declares its run output by **name**; the value
/// comes from the **terminal step** of the trace — the highest `position`, at its latest attempt,
/// which is the step whose answer the process returns. A name resolves, in order, as:
///
/// 1. a dot-path into the terminal step's stored output document (`steps.<n>.output`), so a
///    computed step's named result resolves directly;
/// 2. for an `agent.run` step, its answer: the step output's `output` member
///    (`steps.<n>.output.output`, the `AgentRunOut.output`). That is the `swebench-fix` mapping
///    `patch → steps.<n>.output.output` — the agent's reply IS the patch (or `NONE`).
///
/// A declared name that resolves to neither is `null`, never invented: the S18 driver's
/// `no_attempt` path reads exactly that (P3d). A process that declares no outputs — every
/// capability process — composes `null`, so "no declared output" is distinguishable from
/// "declared but unresolved" (`{"patch": null}`) and from a resolved empty answer (which stays
/// `""`; whether empty is usable is the driver's decision, not this read's).
fn run_output(declared: &Value, steps: &[store::process::RunStepDetail]) -> Value {
    let Some(names) = declared.as_array() else {
        return Value::Null;
    };
    if names.is_empty() {
        return Value::Null;
    }
    let mut output = serde_json::Map::new();
    for name in names.iter().filter_map(Value::as_str) {
        let value = steps
            .last()
            .and_then(|step| resolve_output(name, step))
            .unwrap_or(Value::Null);
        output.insert(name.to_owned(), value);
    }
    Value::Object(output)
}

/// One declared name against the terminal step — see [`run_output`] for the resolution order.
fn resolve_output(name: &str, step: &store::process::RunStepDetail) -> Option<Value> {
    if let Some(resolved) = name
        .split('.')
        .try_fold(&step.output, |current, segment| current.get(segment))
    {
        return Some(resolved.clone());
    }
    // `steps.<n>.output.output`: an agent step's answer is the `AgentRunOut.output` member.
    if step.action == "agent.run" {
        step.output.get("output").cloned()
    } else {
        None
    }
}

/// The `run:<id>` aggregate topic (CONTRACT §7).
pub(crate) fn run_topic(run_id: Uuid) -> String {
    format!("run:{run_id}")
}

/// Append one run event, in the caller's transaction.
///
/// The aggregate is `run`, so the topic is `run:<id>` and a `run:{id}` subscriber is a
/// topic match, not a scan. `board_id` is `None`: run events are not board-scoped, so only a
/// tenant-wide subscription can select them.
pub(crate) async fn emit_run_event(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    aggregate_id: Uuid,
    event_type: &'static str,
    payload: serde_json::Value,
    data: serde_json::Value,
) -> Result<(), ActionError> {
    append_raw_event(
        conn,
        ctx,
        &RawEvent {
            topic: run_topic(aggregate_id),
            board_id: None,
            aggregate_type: "run",
            aggregate_id,
            event_type,
            payload,
            data,
            prev_data: serde_json::Value::Null,
        },
    )
    .await?;
    // D78 / conveyor#1259 P2: the tenant-wide presence pointer commits or rolls back with the
    // run event. A non-transition event (`run_step.changed`) is a no-op.
    super::presence::publish_from_event_tx(conn, ctx.tenant, aggregate_id, event_type).await
}

/// Re-read the run as its full representation (the row has no `created_at` on [`Run`]).
pub(crate) async fn read_record(
    tx: &mut PgConnection,
    ctx: &HandlerCtx,
    run_id: Uuid,
    action: &str,
) -> Result<RunRecord, ActionError> {
    store::run::get_run_record_tx(&mut *tx, ctx.tenant, run_id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))
}

/// Withdraw every pending gate of `run_id` and announce each one.
///
/// Shared by `runs.cancel` and `workflow_runs.cancel`: a pending gate on a cancelled run will never
/// be answered, and leaving it pending keeps `uq_appr_pending` occupied and the expiry sweep busy
/// (S06 open question 4).
pub(crate) async fn void_run_approvals(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    run_id: Uuid,
) -> Result<(), ActionError> {
    let voided = store::approval::void_pending_for_run_tx(conn, ctx.tenant, run_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    announce_voided(conn, ctx, voided, serde_json::json!({ "run_id": run_id })).await
}

/// Void every pending gate of a project whose task was cancelled, and withdraw the question about
/// its type, each with its event.
///
/// The ordinary gates go first and the project's row is locked after them: an ordinary decision
/// takes its gate before its project, and a type question comes after its project.
pub(crate) async fn void_project_approvals(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    project_id: Uuid,
) -> Result<(), ActionError> {
    let voided = store::approval::void_project_pending_tx(&mut *conn, ctx.tenant, project_id)
        .await
        .map_err(|error| store_error(error, ctx.action))?;
    announce_voided(
        &mut *conn,
        ctx,
        voided,
        serde_json::json!({ "project_id": project_id }),
    )
    .await?;
    let subject = store::type_question::Subject::Project(project_id);
    crate::type_question::withdraw_tx(&mut *conn, ctx, subject).await?;
    crate::type_question::withdraw_start_tx(&mut *conn, ctx, project_id).await
}

/// One `approval.voided` per voided gate, with what it was voided for.
async fn announce_voided(
    conn: &mut PgConnection,
    ctx: &HandlerCtx,
    voided: Vec<Uuid>,
    mut payload: serde_json::Value,
) -> Result<(), ActionError> {
    for approval_id in voided {
        payload["approval_id"] = serde_json::json!(approval_id);
        append_raw_event(
            conn,
            ctx,
            &RawEvent {
                topic: format!("approval:{approval_id}"),
                board_id: None,
                aggregate_type: "approval",
                aggregate_id: approval_id,
                event_type: "approval.voided",
                payload: payload.clone(),
                data: serde_json::Value::Null,
                prev_data: serde_json::Value::Null,
            },
        )
        .await?;
    }
    Ok(())
}

/// Create a queued run for a card and enqueue its driving job.
///
/// The run's kind comes from its claim (SPEC_V2 §4.4, v1-w1a-5): a request that names or
/// inherits a binding, or claims a release pin, is a job run; a plain request is the typed
/// project run and keeps the plain-run path. An unbound card cannot mint a job run by claiming
/// a release — the store refuses `422 binding_required` before the INSERT.
///
/// Order matters: the card resolves in-tenant first (a foreign id is a `404`, never an FK
/// acceptance — CONTRACT §2), its board supplies `project_id`, and only then is the andon
/// consulted, because the refusal is about *this* tenant's work existing at all. The attempt
/// continues the card's run history, and `uq_run_live` makes a second concurrent create a
/// `409` rather than a second live run.
#[crate::action(
    name = "runs.create",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_create(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunCreateIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let action = "runs.create";
    let record = store::card::get_card_record_tx(&mut *tx, ctx.tenant, input.card_id)
        .await
        .map_err(|error| store_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("card"))?;
    let card = record.card;
    // SPEC_V2 §4.4 / S21 step 6: the card names the job. A run created for a bound card
    // executes under that binding; a request that names a different binding is refused rather
    // than silently overriding the assignment.
    let job_binding_id = match (input.job_binding_id, record.job_binding_id) {
        (Some(requested), Some(on_card)) if requested != on_card => {
            return Err(ActionError::new(
                422,
                "card_binding_mismatch",
                format!(
                    "card {} is assigned to job binding {on_card}; the run request names \
                     {requested} — a run executes under its card's assignment",
                    card.id
                ),
            ));
        }
        (Some(requested), _) => Some(requested),
        (None, on_card) => on_card,
    };
    // SPEC_V2 §5.8 (D69): the work-package Definition-of-Ready gate lives in
    // `create_bound_run_tx`, the one path this action and `cards.assign` share, so a handoff
    // cannot start a run this explicit entry point would refuse.
    let (run, out) = create_bound_run_tx(
        &mut *tx,
        &ctx,
        &card,
        BoundRun {
            job_binding_id,
            correlation_id: input.correlation_id,
            release_hash: input.release_hash.clone(),
            inputs: input.inputs,
            scenario_keys: input.scenario_keys,
        },
        action,
    )
    .await?;

    Ok(HandlerOutput::created(out).with_etag(run.run.version.etag()))
}

/// Move a queued run to `running`.
///
/// Only `queued → running` is this action's edge. A run in `waiting_approval` resumes
/// through the approval, not through `runs.start`, so the status is read first and anything
/// else is a `409` naming the status that is actually stored.
#[crate::action(
    name = "runs.start",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: IdIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let action = "runs.start";
    // A run that waited in the queue is new work: the capabilities it names are active here too.
    // This locks a queued run, so the status read below is the one the transition acts on; a run
    // that is not queued passes and is refused by that read.
    store::run::ensure_queued_run_may_start_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?;
    let current = store::run::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    refuse_if_abandoned(current.status, current.id, action)?;
    if current.status != RunStatus::Queued {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "run {} is {}; only a queued run can start",
                current.id, current.status
            ),
        ));
    }
    let started = store::run::transition_run_tx(&mut *tx, ctx.tenant, input.id, RunStatus::Running)
        .await
        .map_err(|error| run_error(error, action))?;

    let record = read_record(tx, &ctx, started.id, action).await?;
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

    Ok(HandlerOutput::ok(out).with_etag(started.version.etag()))
}

/// Finish a running run as `succeeded` or `failed`.
///
/// The success arm is the domain's `running → succeeded` edge; the failure arm writes through
/// [`store::run::fail_run_tx`], which also records `error_class`/`error_message` in the same
/// status-guarded statement. A run that is not `running` is a `409`: a queued run has not
/// begun, and a terminal one cannot be revised.
#[crate::action(
    name = "runs.finish",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_finish(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunFinishIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let action = "runs.finish";
    let outcome = input.outcome.trim();
    if outcome != "succeeded" && outcome != "failed" {
        return Err(invalid(
            "outcome",
            "invalid_value",
            "must be succeeded or failed",
        ));
    }

    let current = store::run::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    refuse_if_abandoned(current.status, current.id, action)?;
    if current.status != RunStatus::Running {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "run {} is {}; only a running run can finish",
                current.id, current.status
            ),
        ));
    }
    // A process run is driven by the step executor, which owns its steps and its children. A
    // caller finishing it by hand would leave queued steps and live child runs behind — the
    // "second writer" the executor cannot see (audit 2026-11-10). `runs.cancel` is the verb for
    // stopping one: it skips the steps and cascades to the tree.
    if store::run::process_of_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .is_some()
    {
        return Err(ActionError::new(
            409,
            "run.process_owned",
            format!(
                "run {} is executing a process; cancel it with runs.cancel instead of finishing it",
                current.id
            ),
        ));
    }

    let (finished, out) = if outcome == "succeeded" {
        let run =
            store::run::transition_run_tx(&mut *tx, ctx.tenant, input.id, RunStatus::Succeeded)
                .await
                .map_err(|error| run_error(error, action))?;
        let record = read_record(tx, &ctx, run.id, action).await?;
        let out = run_out(&record);
        emit_run_event(
            &mut *tx,
            &ctx,
            run.id,
            "run.succeeded",
            serde_json::json!({ "run_id": run.id, "outcome": "succeeded" }),
            serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
        )
        .await?;
        // S7.2 (CD-5.3 / CD-6.2): an ask-linked run finished succeeded here answers the asking
        // conversation, using its last succeeded step output's `body` (the same source
        // `executor::finish_succeeded` reads). A run with no string `body` still answers with
        // the fixed fallback text; an unlinked run is a no-op inside the write-back helper.
        let last_output = store::run::last_step_output_tx(&mut *tx, ctx.tenant, run.id)
            .await
            .map_err(|error| store_error(error, action))?;
        let answer = crate::executor::succeeded_answer(last_output.as_ref());
        crate::executor::write_back_ask_answer_tx(&mut *tx, ctx.tenant, run.id, answer)
            .await
            .map_err(|failure| {
                tracing::error!(
                    run = %run.id,
                    error = %failure.detail,
                    retryable = failure.retryable,
                    "write back the finished-run answer"
                );
                ActionError::internal()
            })?;
        (run, out)
    } else {
        let run = store::run::fail_run_tx(
            &mut *tx,
            ctx.tenant,
            input.id,
            input.error_class.as_deref(),
            input.error_message.as_deref(),
        )
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| {
            ActionError::new(
                409,
                "conflict",
                format!("run {} is no longer running", input.id),
            )
        })?;
        let record = read_record(tx, &ctx, run.id, action).await?;
        let out = run_out(&record);
        let error_class = run
            .error_class
            .clone()
            .unwrap_or_else(|| "failed".to_owned());
        emit_run_event(
            &mut *tx,
            &ctx,
            run.id,
            "run.failed",
            serde_json::json!({
                "run_id": run.id,
                "error_class": error_class.clone(),
                "attempt": run.attempt,
            }),
            serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
        )
        .await?;
        // The old `err.card` error trigger: a failed run starts the card's recovery flow.
        store::run::enqueue_run_failed_trigger_tx(&mut *tx, ctx.tenant, run.id)
            .await
            .map_err(|error| crate::control::store_error(error, action))?;
        // S7.2 (CD-5.3): an ask-linked run failed through this action still answers the asking
        // conversation with its failure detail, in the same transaction.
        let detail = run
            .error_message
            .clone()
            .unwrap_or_else(|| "the run failed".to_owned());
        crate::executor::write_back_ask_failure_tx(
            &mut *tx,
            ctx.tenant,
            run.id,
            &error_class,
            &detail,
        )
        .await
        .map_err(|failure| {
            tracing::error!(
                run = %run.id,
                error = %failure.detail,
                retryable = failure.retryable,
                "write back the failed-run failure answer"
            );
            ActionError::internal()
        })?;
        (run, out)
    };

    Ok(HandlerOutput::ok(out).with_etag(finished.version.etag()))
}

/// Cancel a live run and void the gates it abandons.
///
/// The gate writes happen in this transaction (S06 open question 4): a pending gate on a
/// cancelled run can never be answered, and leaving it pending would hold `uq_appr_pending`
/// and keep `approval.expire` busy. One `approval.voided` per voided id, then the run's own
/// `run.cancelled`, all on their aggregate topics (CONTRACT §7).
#[crate::action(
    name = "runs.cancel",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_cancel(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunCancelIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let action = "runs.cancel";
    let current = store::run::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    refuse_if_abandoned(current.status, current.id, action)?;
    if !matches!(
        current.status,
        RunStatus::Queued | RunStatus::Running | RunStatus::WaitingApproval
    ) {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "run {} is {}; only a live run can be cancelled",
                current.id, current.status
            ),
        ));
    }

    let cancelled =
        store::run::transition_run_tx(&mut *tx, ctx.tenant, input.id, RunStatus::Cancelled)
            .await
            .map_err(|error| run_error(error, action))?;

    void_run_approvals(&mut *tx, &ctx, cancelled.id).await?;

    // S11: a cancelled process run must not leave its remaining steps `queued` forever. This is
    // a no-op for a run with no `run_step` rows; each skipped row is announced on the run's own
    // topic exactly as the executor's skip path does.
    let skipped = store::process::skip_queued_run_steps_tx(&mut *tx, ctx.tenant, cancelled.id)
        .await
        .map_err(|error| crate::process::process_error(error, action))?;
    for row in skipped {
        emit_run_event(
            &mut *tx,
            &ctx,
            cancelled.id,
            "run_step.changed",
            serde_json::json!({
                "run_id": cancelled.id,
                "position": row.position,
                "attempt": row.attempt,
                "status": "skipped",
            }),
            serde_json::Value::Null,
        )
        .await?;
    }

    // The run tree is one unit of work (CONTRACT §21): a `call` child keeps its own driving job,
    // so without this sweep it would run to completion under a parent nobody is waiting for and
    // hold `uq_run_child_live` until it finished. Each moved child gets its own `run.cancelled`
    // on its own topic, exactly as if it had been cancelled directly.
    let children = store::run::cancel_descendants_tx(&mut *tx, ctx.tenant, cancelled.id)
        .await
        .map_err(|error| run_error(error, action))?;
    for child in &children {
        // A cancelled child must not leave `queued` rows behind either: its own steps are as
        // unreachable as the parent's. The child's `run.cancelled` event is the story; the
        // skipped rows are its trace.
        store::process::skip_queued_run_steps_tx(&mut *tx, ctx.tenant, child.id)
            .await
            .map_err(|error| run_error(store::RunStoreError::Process(error), action))?;
        emit_run_event(
            &mut *tx,
            &ctx,
            child.id,
            "run.cancelled",
            serde_json::json!({ "run_id": child.id, "reason": "parent_cancelled" }),
            serde_json::Value::Null,
        )
        .await?;
    }

    let record = read_record(tx, &ctx, cancelled.id, action).await?;
    let out = run_out(&record);
    let cancel_detail = input
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
        .unwrap_or("the run was cancelled")
        .to_owned();
    emit_run_event(
        &mut *tx,
        &ctx,
        cancelled.id,
        "run.cancelled",
        serde_json::json!({ "run_id": cancelled.id, "reason": input.reason }),
        serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
    )
    .await?;
    // S7.2: an ask-linked run cancelled by the caller (or by `tasks/cancel`, which composes this
    // action) gets its terminal failure answer in the same transaction as the cancel and event.
    crate::executor::write_back_ask_failure_tx(
        &mut *tx,
        ctx.tenant,
        cancelled.id,
        "run.cancelled",
        &cancel_detail,
    )
    .await
    .map_err(|failure| {
        tracing::error!(
            run = %cancelled.id,
            error = %failure.detail,
            retryable = failure.retryable,
            "write back the cancelled-run failure answer"
        );
        ActionError::internal()
    })?;

    Ok(HandlerOutput::ok(out).with_etag(cancelled.version.etag()))
}

/// Abandon a live run into the terminal `abandoned` state (MECH.3.2).
///
/// An abandoned run is terminal: every later transition — `runs.start`, `runs.finish`,
/// `runs.cancel`, `runs.abandon` or a store transition — is refused `409 run_abandoned`. The
/// same unit-of-work sweep `runs.cancel` performs runs in this transaction: pending gates are
/// voided, queued steps skipped and live child runs cancelled, so no gate stays occupied and no
/// child keeps executing under an abandoned parent. One `run.abandoned` event on the run's own
/// topic records it.
#[crate::action(
    name = "runs.abandon",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_abandon(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunAbandonIn,
) -> Result<HandlerOutput<RunOut>, ActionError> {
    let action = "runs.abandon";
    let current = store::run::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    refuse_if_abandoned(current.status, current.id, action)?;
    if !matches!(
        current.status,
        RunStatus::Queued | RunStatus::Running | RunStatus::WaitingApproval
    ) {
        return Err(ActionError::new(
            409,
            "conflict",
            format!(
                "run {} is {}; only a live run can be abandoned",
                current.id, current.status
            ),
        ));
    }

    let abandoned = store::run::abandon_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, action))?;
    void_run_approvals(&mut *tx, &ctx, abandoned.id).await?;

    // A pending gate on an abandoned run can never be answered, and a queued step must not stay
    // `queued` forever: the same sweep `runs.cancel` runs, in this transaction.
    let skipped = store::process::skip_queued_run_steps_tx(&mut *tx, ctx.tenant, abandoned.id)
        .await
        .map_err(|error| crate::process::process_error(error, action))?;
    for row in skipped {
        emit_run_event(
            &mut *tx,
            &ctx,
            abandoned.id,
            "run_step.changed",
            serde_json::json!({
                "run_id": abandoned.id,
                "position": row.position,
                "attempt": row.attempt,
                "status": "skipped",
            }),
            serde_json::Value::Null,
        )
        .await?;
    }

    // One run tree is one unit of work (CONTRACT §21): a live child under an abandoned parent
    // is cancelled so it cannot run to completion for a parent nobody waits for.
    let children = store::run::cancel_descendants_tx(&mut *tx, ctx.tenant, abandoned.id)
        .await
        .map_err(|error| run_error(error, action))?;
    for child in &children {
        store::process::skip_queued_run_steps_tx(&mut *tx, ctx.tenant, child.id)
            .await
            .map_err(|error| run_error(store::RunStoreError::Process(error), action))?;
        emit_run_event(
            &mut *tx,
            &ctx,
            child.id,
            "run.cancelled",
            serde_json::json!({ "run_id": child.id, "reason": "parent_abandoned" }),
            serde_json::Value::Null,
        )
        .await?;
    }

    let record = read_record(tx, &ctx, abandoned.id, action).await?;
    let out = run_out(&record);
    let detail = input
        .reason
        .as_deref()
        .map(str::trim)
        .filter(|reason| !reason.is_empty())
        .unwrap_or("the run was abandoned")
        .to_owned();
    emit_run_event(
        &mut *tx,
        &ctx,
        abandoned.id,
        "run.abandoned",
        serde_json::json!({ "run_id": abandoned.id, "reason": input.reason }),
        serde_json::to_value(&out).unwrap_or(serde_json::Value::Null),
    )
    .await?;
    // S7.2: an ask-linked run abandoned by the caller gets its terminal failure answer in the
    // same transaction as the abandon and its event.
    crate::executor::write_back_ask_failure_tx(
        &mut *tx,
        ctx.tenant,
        abandoned.id,
        "run.abandoned",
        &detail,
    )
    .await
    .map_err(|failure| {
        tracing::error!(
            run = %abandoned.id,
            error = %failure.detail,
            retryable = failure.retryable,
            "write back the abandoned-run failure answer"
        );
        ActionError::internal()
    })?;

    Ok(HandlerOutput::ok(out).with_etag(abandoned.version.etag()))
}

/// `runs.nudge` — steer a live run at its next step or tool boundary.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunNudgeIn {
    /// The live run to steer.
    pub run_id: Uuid,
    /// The steering message; at most [`NUDGE_MAX_CHARS`] characters, one message per call.
    pub message: String,
}

/// One stored nudge as `runs.nudge` returns it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
pub struct RunNudgeOut {
    /// The nudge row.
    pub id: String,
    /// The run it steers.
    pub run_id: String,
    /// The steering message, verbatim.
    pub message: String,
    /// Who sent it; absent for the engine's nil actor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_by: Option<String>,
    /// `pending | injected`.
    pub status: String,
    /// When the nudge was accepted.
    pub created_at: DateTime<Utc>,
    /// When the executor injected it; absent while pending.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub injected_at: Option<DateTime<Utc>>,
}

/// One stored nudge in the action's wire shape.
fn run_nudge_out(record: &store::run::RunNudgeRecord) -> RunNudgeOut {
    RunNudgeOut {
        id: record.id.to_string(),
        run_id: record.run_id.to_string(),
        message: record.message.clone(),
        requested_by: record.requested_by.map(|id| id.to_string()),
        status: record.status.clone(),
        created_at: record.created_at,
        injected_at: record.injected_at,
    }
}

/// Nudge a live run: store one steering message the executor applies at its next boundary.
///
/// The nudge never interrupts an in-flight model or tool call and is never delivered to a
/// finished run: a run outside the live set is refused `409 run_not_live` **with its state
/// named**, and the store row is written only after that check (design §4). The message is
/// bounded to [`NUDGE_MAX_CHARS`] characters and one is accepted per call.
#[crate::action(
    name = "runs.nudge",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_nudge(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunNudgeIn,
) -> Result<HandlerOutput<RunNudgeOut>, ActionError> {
    let action = "runs.nudge";
    if input.message.trim().is_empty() {
        return Err(invalid(
            "message",
            "required",
            "a nudge needs a non-blank steering message",
        ));
    }
    if input.message.chars().count() > NUDGE_MAX_CHARS {
        return Err(invalid(
            "message",
            "invalid_value",
            format!("a nudge is at most {NUDGE_MAX_CHARS} characters; one message per call"),
        ));
    }
    let run = store::run::get_run_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| run_error(error, action))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    refuse_if_abandoned(run.status, run.id, action)?;
    if RunStatus::TERMINAL.contains(&run.status) {
        return Err(ActionError::new(
            409,
            "run_not_live",
            format!(
                "run {} is {}; only a live run can be nudged",
                run.id, run.status
            ),
        ));
    }
    let requested_by = (!ctx.actor_id.is_nil()).then_some(ctx.actor_id);
    let nudge =
        store::run::insert_nudge_tx(&mut *tx, ctx.tenant, run.id, &input.message, requested_by)
            .await
            .map_err(|error| run_error(store::RunStoreError::Database(error), action))?;
    Ok(HandlerOutput::ok(run_nudge_out(&nudge)))
}

/// One page of runs, newest first.
#[crate::action(
    name = "runs.list",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunListIn,
) -> Result<crate::views::Page<RunOut>, ActionError> {
    let status = match input.status.as_deref() {
        None => None,
        Some(raw) => Some(parse_run_status(raw)?.as_str()),
    };
    let limit = store::actions::clamp_limit(input.page.limit);
    let cursor = match input.page.cursor.as_deref() {
        None => None,
        Some(raw) => Some(store::actions::decode_time_cursor(raw).ok_or_else(|| {
            invalid(
                "cursor",
                "invalid_value",
                "not a cursor this service issued",
            )
        })?),
    };
    let mut rows = store::run::list_runs_tx(
        &mut *tx,
        ctx.tenant,
        status,
        input.card_id,
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| run_error(error, "runs.list"))?;
    let next_cursor = if rows.len() as i64 > limit {
        rows.pop();
        rows.last()
            .map(|record| store::actions::encode_time_cursor(record.created_at, record.run.id))
    } else {
        None
    };
    Ok(crate::views::Page {
        items: rows.iter().map(run_out).collect(),
        next_cursor,
    })
}

/// One run with its trace, gates, card, process and inputs.
///
/// The queue's projection (`runs.list`) is deliberately thin; a detail screen needs the
/// `run_step` trace and the gates, and three round trips to compose them would let the parts
/// disagree. Everything here is a tenant-scoped read: a run of another tenant is a 404 before
/// any child row is fetched.
#[crate::action(
    name = "runs.get",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunGetIn,
) -> Result<HandlerOutput<RunGetOut>, ActionError> {
    const ACTION: &str = "runs.get";
    let record = read_record(tx, &ctx, input.id, ACTION).await?;
    let detail = store::run::get_run_detail_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, ACTION))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    let steps = store::process::list_run_steps_detail_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| crate::process::process_error(error, ACTION))?;
    let approvals = store::approval::list_approvals_tx(
        &mut *tx,
        ctx.tenant,
        None,
        Some(input.id),
        None,
        None,
        None,
        None,
        store::actions::MAX_LIMIT,
    )
    .await
    .map_err(|error| crate::control::approval_error(error, ACTION))?;

    let process_record = match detail.process_id {
        Some(id) => store::process::get_process_tx(&mut *tx, ctx.tenant, id)
            .await
            .map_err(|error| crate::process::process_error(error, ACTION))?,
        None => None,
    };
    let process = process_record.as_ref().map(|record| RunProcessRef {
        id: record.id.to_string(),
        title: record.title.clone(),
        version: record.version,
    });
    // S18 P3b: the declared run output is composed here, against the trace this read loaded.
    let output = process_record
        .as_ref()
        .map_or(Value::Null, |record| run_output(&record.outputs, &steps));

    let mut decisions =
        crate::control::approvals::decisions_by_approval(&mut *tx, ctx.tenant, &approvals).await?;

    let mut run = run_out(&record);
    run.output = output;
    // #1317: the job that drives this run. The `run.execute` dedupe key is the link
    // (`run:<id>`); a run whose job row was reaped or never queued reports `null`.
    let job = store::jobs::by_dedupe(
        &mut *tx,
        ctx.tenant,
        store::run::RUN_EXECUTE_KIND,
        &store::run::run_execute_dedupe_key(input.id),
    )
    .await
    .map_err(|error| store_error(error, ACTION))?
    .into_iter()
    .next()
    .map(|row| RunJobOut {
        id: row.id.to_string(),
        kind: row.kind,
        status: row.status,
        attempts: row.attempts,
        lease_until: row.lease_until,
    });
    Ok(HandlerOutput::ok(RunGetOut {
        run,
        steps: steps
            .into_iter()
            .map(|step| RunStepOut {
                id: step.id.to_string(),
                process_step_id: step.process_step_id.map(|id| id.to_string()),
                position: step.position,
                attempt: step.attempt,
                action: step.action,
                status: step.status,
                input: step.input,
                output: step.output,
                error: step.error,
                judge: step.judge,
                started_at: step.started_at,
                finished_at: step.finished_at,
                scenario_keys: step.scenario_keys,
            })
            .collect(),
        approvals: approvals
            .iter()
            .map(|row| {
                let mut out = crate::control::approvals::approval_out(row);
                out.decisions = decisions.remove(&row.approval.id).unwrap_or_default();
                out
            })
            .collect(),
        process,
        job,
        tree: RunTreeOut {
            parent_run_id: detail.parent_run_id.map(|id| id.to_string()),
            step_id: detail.step_id.map(|id| id.to_string()),
            depth: detail.depth,
            children: detail
                .children
                .into_iter()
                .map(|child| RunTreeChildOut {
                    id: child.id.to_string(),
                    status: child.status,
                    step_id: child.step_id.map(|id| id.to_string()),
                    depth: child.depth,
                })
                .collect(),
        },
        inputs: detail.inputs,
    }))
}

/// A run's ancestor chain, nearest first, tenant-scoped.
///
/// The chain is the parent pointer's walk in the run tree (`run.parent_run_id`), each ancestor
/// carrying the same run vocabulary as `runs.get` — id, status, executor kind, binding pin and
/// release pin. A run id from another tenant is `404 not_found`, never an empty chain.
#[crate::action(
    name = "runs.ancestors",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_ancestors(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunAncestorsIn,
) -> Result<RunAncestorsOut, ActionError> {
    const ACTION: &str = "runs.ancestors";
    let ancestors = store::run::list_run_ancestors_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| run_error(error, ACTION))?
        .ok_or_else(|| ActionError::resource_not_found("run"))?;
    Ok(RunAncestorsOut {
        ancestors: ancestors.iter().map(run_out).collect(),
    })
}

/// The checkpoint fields `runs.checkpoints_edit` marks editable.
///
/// A checkpoint is the `run_step` attempt row the procedure wrote; its recorded `output` is
/// the operator-editable field. Everything the procedure wrote (`position`, `attempt`,
/// `action`, `status`, `input`, `error`) stays immutable to an edit.
const CHECKPOINT_EDITABLE_FIELDS: [&str; 1] = ["output"];

/// One checkpoint in the wire vocabulary.
fn checkpoint_out(record: &store::process::RunCheckpointRecord) -> RunCheckpointOut {
    RunCheckpointOut {
        id: record.id.to_string(),
        run_id: record.run_id.to_string(),
        position: record.position,
        attempt: record.attempt,
        action: record.action.clone(),
        status: record.status.clone(),
        input: record.input.clone(),
        output: record.output.clone(),
        error: record.error.clone(),
        version: record.version,
    }
}

/// A run's checkpoints in the order the procedure wrote them.
///
/// Tenant-scoped like `runs.get`: a run id from another tenant is `404 not_found`.
#[crate::action(
    name = "runs.checkpoints_get",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_checkpoints_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunCheckpointsGetIn,
) -> Result<RunCheckpointsOut, ActionError> {
    const ACTION: &str = "runs.checkpoints_get";
    read_record(tx, &ctx, input.run_id, ACTION).await?;
    let checkpoints = store::process::list_run_checkpoints_tx(&mut *tx, ctx.tenant, input.run_id)
        .await
        .map_err(|error| crate::process::process_error(error, ACTION))?;
    Ok(RunCheckpointsOut {
        run_id: input.run_id.to_string(),
        checkpoints: checkpoints.iter().map(checkpoint_out).collect(),
    })
}

/// Edit a checkpoint's mapped-editable field under optimistic concurrency.
///
/// The expected version is the request's `If-Match` (CONTRACT §3), never a body field: absent
/// or stale answers `412` carrying the current checkpoint. A field the mapping does not mark
/// editable answers `422` invalid input naming the field.
#[crate::action(
    name = "runs.checkpoints_edit",
    version = 1,
    kind = "internal",
    scopes = ["runs:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_checkpoints_edit(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunCheckpointEditIn,
) -> Result<HandlerOutput<RunCheckpointOut>, ActionError> {
    const ACTION: &str = "runs.checkpoints_edit";
    let mut output: Option<&Value> = None;
    for (field, value) in &input.fields {
        match field.as_str() {
            "output" => output = Some(value),
            other => {
                return Err(invalid(
                    other,
                    "not_editable",
                    format!(
                        "checkpoint field {other:?} is not mapped editable; editable fields: \
                         {CHECKPOINT_EDITABLE_FIELDS:?}"
                    ),
                ));
            }
        }
    }
    let Some(output) = output else {
        return Err(invalid(
            "fields",
            "required",
            "must name at least one mapped-editable checkpoint field",
        ));
    };
    if output.is_null() {
        return Err(invalid("output", "invalid_value", "must not be null"));
    }

    read_record(tx, &ctx, input.run_id, ACTION).await?;
    let current = store::process::get_run_checkpoint_tx(
        &mut *tx,
        ctx.tenant,
        input.run_id,
        input.checkpoint_id,
    )
    .await
    .map_err(|error| crate::process::process_error(error, ACTION))?
    .ok_or_else(|| ActionError::resource_not_found("checkpoint"))?;
    let current_value =
        serde_json::to_value(checkpoint_out(&current)).map_err(ActionError::serialize)?;
    let expected = super::require_precondition_with(&ctx, ACTION, current_value.clone())?;
    if expected.get() != u64::try_from(current.version).unwrap_or_default() {
        return Err(ActionError::precondition_with(
            current_value,
            format!(
                "{ACTION}: the checkpoint is at version {}, not version {}",
                current.version,
                expected.get()
            ),
        ));
    }
    let updated = store::process::update_run_checkpoint_output_tx(
        &mut *tx,
        ctx.tenant,
        input.run_id,
        input.checkpoint_id,
        current.version,
        output,
    )
    .await
    .map_err(|error| crate::process::process_error(error, ACTION))?
    .ok_or_else(|| {
        ActionError::precondition_with(
            current_value,
            format!("{ACTION}: the checkpoint moved before this edit landed"),
        )
    })?;
    Ok(HandlerOutput::ok(checkpoint_out(&updated)).with_etag(super::etag_of(updated.version)))
}

/// One step's disposition in a restart plan.
fn restart_plan_steps(
    checkpoints: &[store::process::RunCheckpointRecord],
    from_position: Option<i32>,
) -> Vec<RunRestartPlanStepOut> {
    use std::collections::BTreeMap;

    let mut latest: BTreeMap<i32, &store::process::RunCheckpointRecord> = BTreeMap::new();
    for checkpoint in checkpoints {
        latest.insert(checkpoint.position, checkpoint);
    }
    latest
        .into_iter()
        .map(|(position, checkpoint)| {
            let (plan, reason) = match (from_position, checkpoint.status.as_str()) {
                (Some(from), _) if position >= from => {
                    if position == from {
                        ("rerun", "from_checkpoint")
                    } else {
                        ("rerun", "upstream_rerun")
                    }
                }
                (_, "succeeded") => ("reuse", "unchanged"),
                (_, "failed") => ("rerun", "failed"),
                (_, "skipped") => ("rerun", "skipped"),
                (_, _) => ("rerun", "not_run"),
            };
            RunRestartPlanStepOut {
                position,
                checkpoint_id: checkpoint.id.to_string(),
                action: checkpoint.action.clone(),
                status: checkpoint.status.clone(),
                plan: plan.to_owned(),
                reason: reason.to_owned(),
            }
        })
        .collect()
}

/// Preview what a restart of a terminal run would reuse and re-run.
///
/// Read-only: computes the plan from the recorded `run_step` trace and writes nothing. Without a
/// selected checkpoint, every step whose latest attempt succeeded is reused and the rest rerun;
/// with `checkpoint_id`, that checkpoint's position and every step after it rerun. An active run
/// is refused `409 restart_plan_unavailable` — a paused or live run continues, it is not
/// restarted.
#[crate::action(
    name = "runs.restart_plan",
    version = 1,
    kind = "internal",
    scopes = ["runs:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn runs_restart_plan(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunRestartPlanIn,
) -> Result<RunRestartPlanOut, ActionError> {
    const ACTION: &str = "runs.restart_plan";
    let record = read_record(tx, &ctx, input.id, ACTION).await?;
    if !record.run.status.is_terminal() {
        return Err(ActionError::new(
            409,
            "restart_plan_unavailable",
            format!(
                "run {} is {}; only a terminated or failed run has a restart plan",
                record.run.id,
                record.run.status.as_str()
            ),
        ));
    }
    let checkpoints = store::process::list_run_checkpoints_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| crate::process::process_error(error, ACTION))?;
    let from_position = match input.checkpoint_id {
        None => None,
        Some(checkpoint_id) => Some(
            checkpoints
                .iter()
                .find(|row| row.id == checkpoint_id)
                .ok_or_else(|| ActionError::resource_not_found("checkpoint"))?
                .position,
        ),
    };
    let steps = restart_plan_steps(&checkpoints, from_position);
    let mode = if steps.iter().any(|step| step.plan == "reuse") {
        "partial"
    } else {
        "full"
    };
    Ok(RunRestartPlanOut {
        run_id: input.id.to_string(),
        mode: mode.to_owned(),
        checkpoint_id: input.checkpoint_id.map(|id| id.to_string()),
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn step(
        position: i32,
        attempt: i32,
        action: &str,
        output: Value,
    ) -> store::process::RunStepDetail {
        store::process::RunStepDetail {
            id: Uuid::now_v7(),
            process_step_id: None,
            position,
            attempt,
            action: action.to_owned(),
            status: "succeeded".to_owned(),
            input: json!({}),
            output,
            error: None,
            judge: None,
            started_at: None,
            finished_at: None,
            scenario_keys: Vec::new(),
        }
    }

    #[test]
    fn a_declared_output_resolves_to_the_terminal_agents_latest_answer() {
        // The terminal step is the highest position, at its LATEST attempt; the earlier position
        // and the earlier attempt are both superseded, exactly as the trace read orders them.
        let steps = vec![
            step(1, 1, "agent.run", json!({"output": "superseded"})),
            step(
                2,
                1,
                "agent.run",
                json!({"output": "first terminal attempt"}),
            ),
            step(2, 2, "agent.run", json!({"output": "diff --git a/x b/x\n"})),
        ];
        assert_eq!(
            run_output(&json!(["patch"]), &steps),
            json!({"patch": "diff --git a/x b/x\n"})
        );
    }

    #[test]
    fn a_named_member_of_the_terminal_output_wins_over_the_agent_fallback() {
        // A computed step's named result is `steps.<n>.output.<name>`; only an unresolved name on
        // an agent step falls through to `steps.<n>.output.output`.
        let computed = vec![step(
            1,
            1,
            "documents.get",
            json!({"title": "member", "output": "x"}),
        )];
        assert_eq!(
            run_output(&json!(["title"]), &computed),
            json!({"title": "member"})
        );
        let agent = vec![step(
            1,
            1,
            "agent.run",
            json!({"patch": "member", "output": "answer"}),
        )];
        assert_eq!(
            run_output(&json!(["patch"]), &agent),
            json!({"patch": "member"})
        );
    }

    #[test]
    fn an_unresolved_declaration_is_null_never_invented() {
        // Declared but unresolved: the key exists with a null, which is the driver's `no_attempt`
        // signal (S18 P3d) — never an invented patch and never a missing key.
        let step_without_an_answer = vec![step(1, 1, "agent.run", json!({"turns": 3}))];
        assert_eq!(
            run_output(&json!(["patch"]), &step_without_an_answer),
            json!({"patch": null})
        );
        // No trace at all is the same answer, not an error.
        assert_eq!(run_output(&json!(["patch"]), &[]), json!({"patch": null}));
        // No declarations: `null`, so "no declared output" never looks like `{}`.
        assert_eq!(run_output(&json!([]), &step_without_an_answer), Value::Null);
    }
}
