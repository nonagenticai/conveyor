#![forbid(unsafe_code)]
//! The `wait` step kind — poll a named idempotent read action until terminal (conveyor#2984).
//!
//! A wait step names one registered idempotent action (for a code-analysis work package,
//! `coding_jobs.get`) and carries its resolved input (the job id in the body, because the
//! external action is a body-carrying POST). Each tick invokes the action and reads the `status`
//! member of its output:
//!
//! * `queued`, `running` or `pending` — the attempt parks under the [`WAIT_TAG`] dedupe slot with
//!   the judge's 10 s → 320 s backoff and a `polls` counter in `run_step.judge`;
//! * `succeeded` — the terminal document becomes the step output and is judged by the step's SOP;
//! * `failed`, `cancelled`, `timed_out` or `unsupported` — the step fails naming the job and
//!   status;
//! * an unknown status or a response without one — the step fails closed;
//! * past [`WAIT_MAX_POLLS`] — the step fails closed, so a stuck job cannot hold the card's live
//!   run slot forever.
//!
//! The poll action is a read and publish validation requires it idempotent. The poll count lives
//! in its own park document (`decision = waiting_job`), never the judge's parks budget. The
//! action is invoked with no Idempotency-Key: every poll must reach the destination instead of
//! replaying the first cached response.

use chrono::Utc;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use conveyor_store::process::{ProcessRecord, ProcessStepRecord, RunStepRecord};
use conveyor_store::run::RunContext;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{Authority, InvokeRequest, UsageContext, invoke};
use crate::process::step::{
    Outcome, StepFailure, database, judge_and_record, park_backoff_seconds, record_and_chain,
};
use crate::registry::registry;

/// The dedupe tag of a wait poll. Distinct from the judge's and call's tags, so a wait poll never
/// collapses onto (or spends) another park slot.
const WAIT_TAG: &str = "wait";

/// The most times one wait attempt may poll before it fails closed.
pub const WAIT_MAX_POLLS: u32 = 64;

/// Statuses that mean the job is still moving; every other value is terminal or refused.
const NONTERMINAL: [&str; 3] = ["queued", "running", "pending"];

/// Terminal statuses that are not a success.
const TERMINAL_FAILURE: [&str; 4] = ["failed", "cancelled", "timed_out", "unsupported"];

/// Execute one `wait` step attempt (the claimed row is `running`).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn execute(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    context: &RunContext,
    process: &ProcessRecord,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    next_position: Option<i32>,
) -> Result<(), StepFailure> {
    let action = row.action.trim();
    if action.is_empty() {
        return fail_step(
            pool,
            tenant,
            context,
            step,
            row,
            next_position,
            "process.wait_action_missing: the step names no poll action".to_owned(),
        )
        .await;
    }
    let polls_so_far = stored_polls(row.judge.as_ref());
    if polls_so_far >= WAIT_MAX_POLLS {
        let status = row
            .judge
            .as_ref()
            .and_then(|document| document.get("job_status"))
            .and_then(Value::as_str)
            .unwrap_or("unknown");
        return fail_step(
            pool,
            tenant,
            context,
            step,
            row,
            next_position,
            format!(
                "wait_poll_bound: {} still {status} after {WAIT_MAX_POLLS} polls",
                job_label(row, &Value::Null)
            ),
        )
        .await;
    }

    let request_id = format!(
        "process.step:{}:{}:{}:wait:{}",
        row.run_id,
        row.position,
        row.attempt,
        polls_so_far + 1
    );
    let request = InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input: row.input.clone(),
        precondition: None,
        // A poll action is a read; no key so each poll reaches the destination.
        idempotency_key: None,
        approval_id: None,
        actor_id: process.owner_user_id.unwrap_or(Uuid::nil()),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(request_id),
        trace_id: Some(format!("run:{}", row.run_id)),
        depth: 1,
        app_key: app_key.to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::ProcessStep,
            run_id: Some(row.run_id),
            run_step_id: Some(row.id),
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some(format!("process:{}", process.key)),
            prompt_version: Some(format!("{}:{}", process.version, step.position)),
            prompt_sha256: None,
            correlation_id: Some(format!(
                "run:{}:{}:{}",
                row.run_id, row.position, row.attempt
            )),
            benchmark_case_id: None,
        }),
    };
    let outcome = match invoke(pool, registry(), tenant, request).await {
        Ok(outcome) => outcome,
        Err(error) if error.status >= 500 => {
            // Nothing was decided: leave the step `running` and let the job retry.
            return Err(StepFailure::retryable(format!(
                "{}: {}",
                error.code, error.detail
            )));
        }
        Err(error) => {
            return fail_step(
                pool,
                tenant,
                context,
                step,
                row,
                next_position,
                format!("{}: {}", error.code, error.detail),
            )
            .await;
        }
    };
    let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
    let Some(status) = output.get("status").and_then(Value::as_str) else {
        return fail_step(
            pool,
            tenant,
            context,
            step,
            row,
            next_position,
            format!(
                "wait_status_missing: {action} returned no string status for {}: {output}",
                job_label(row, &output)
            ),
        )
        .await;
    };

    if NONTERMINAL.contains(&status) {
        let polls = polls_so_far + 1;
        if polls >= WAIT_MAX_POLLS {
            return fail_step(
                pool,
                tenant,
                context,
                step,
                row,
                next_position,
                format!(
                    "wait_poll_bound: {} still {status} after {WAIT_MAX_POLLS} polls",
                    job_label(row, &output)
                ),
            )
            .await;
        }
        return park(pool, tenant, row, status, polls).await;
    }
    if status == "succeeded" {
        return judge_and_record(
            pool,
            tenant,
            app_key,
            context,
            process,
            step,
            row,
            output,
            next_position,
        )
        .await;
    }
    if TERMINAL_FAILURE.contains(&status) {
        return fail_step(
            pool,
            tenant,
            context,
            step,
            row,
            next_position,
            format!(
                "wait_job_{status}: {} ended {status}{}",
                job_label(row, &output),
                error_summary(&output)
            ),
        )
        .await;
    }
    fail_step(
        pool,
        tenant,
        context,
        step,
        row,
        next_position,
        format!(
            "wait_status_unknown: {} returned unknown status {status:?}",
            job_label(row, &output)
        ),
    )
    .await
}

/// How many times this attempt has polled, from the park document the previous tick wrote.
fn stored_polls(judge: Option<&Value>) -> u32 {
    judge
        .and_then(|document| document.get("polls"))
        .and_then(Value::as_u64)
        .and_then(|polls| u32::try_from(polls).ok())
        .unwrap_or(0)
}

/// The job id for a refusal message, from the poll output else the step input.
fn job_label(row: &RunStepRecord, output: &Value) -> String {
    output
        .get("id")
        .and_then(Value::as_str)
        .or_else(|| row.input.get("id").and_then(Value::as_str))
        .map(|id| format!("job {id}"))
        .unwrap_or_else(|| "job (no id)".to_owned())
}

/// A bounded rendering of the job's error member for a failure message.
fn error_summary(output: &Value) -> String {
    let Some(error) = output.get("error").filter(|value| !value.is_null()) else {
        return String::new();
    };
    let text = error
        .as_str()
        .map(str::to_owned)
        .unwrap_or_else(|| error.to_string());
    let text = text.trim();
    if text.is_empty() {
        return String::new();
    }
    let mut bounded: String = text.chars().take(600).collect();
    if text.chars().count() > 600 {
        bounded.push('…');
    }
    format!(": {bounded}")
}

/// Store the non-terminal poll on the row and re-enqueue this attempt after the backoff.
async fn park(
    pool: &PgPool,
    tenant: TenantId,
    row: &RunStepRecord,
    status: &str,
    polls: u32,
) -> Result<(), StepFailure> {
    let output = json!({
        "status": status,
        "polls": polls,
    });
    let document = json!({
        "decision": "waiting_job",
        "job_status": status,
        "polls": polls,
    });
    let run_after = Utc::now() + chrono::Duration::seconds(park_backoff_seconds(polls));
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    store::process_judge::record_output_tx(&mut tx, tenant, row.id, &output, &document)
        .await
        .map_err(database)?;
    store::process_judge::enqueue_judge_park_tx(
        &mut tx,
        tenant,
        row.run_id,
        row.position,
        row.attempt,
        WAIT_TAG,
        polls,
        Some(run_after),
    )
    .await
    .map_err(database)?;
    tx.commit().await.map_err(database)?;
    Ok(())
}

/// Record the step as failed and let `on_result` decide (continue / retry / fail the run).
async fn fail_step(
    pool: &PgPool,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    next_position: Option<i32>,
    message: String,
) -> Result<(), StepFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    record_and_chain(
        &mut tx,
        tenant,
        context,
        step,
        row,
        Outcome::failed(message),
        next_position,
    )
    .await?;
    tx.commit().await.map_err(database)?;
    Ok(())
}
