#![forbid(unsafe_code)]
//! S11 §6 step 8 — the `process.step` executor.
//!
//! One job drives one step attempt. The job is enqueued by `process_runs.start` for position 1
//! and, after every record, by this executor for the next position (or the next attempt) **in the
//! same transaction as the record** — so a committed `run_step` always has the job that continues
//! from it, and a crash replays exactly one step.
//!
//! # The crash window, and why the input is persisted at claim
//!
//! The action invocation commits in its own transaction (`invoke`), because it cannot join ours:
//! a remote call must not hold a database transaction open, and the engine already owns
//! validation, idempotency and bookkeeping. So the sequence is:
//!
//! 1. **tx1** — read the run, resolve the template, claim the step (`queued → running`) and write
//!    the resolved input on the same row;
//! 2. **no transaction** — invoke the step's action with `Idempotency-Key = v5(run:position:attempt)`;
//! 3. **tx2** — record the result, emit `run_step.changed`, enqueue the next position/attempt, or
//!    close the run.
//!
//! A crash after step 1 leaves the row `running`; the reclaimed job's claim returns nothing and the
//! executor re-invokes with the **stored** input, which is the same input the previous attempt
//! presented (same idempotency hash). Re-resolving would be wrong: `card.*` and earlier outputs are
//! live values, and a changed card can produce a different document — a different hash, or a second
//! effect with different data. A crash after step 3 is a no-op: the row is terminal, and the record
//! and the chain committed together.
//!
//! # Gates (S11 step 9)
//!
//! A step that names a `gate_kind` is authorised BEFORE it may claim: the executor opens an
//! `approval` row (`kind = 'process'`, `gate = gate_kind`, `meta = {position, attempt,
//! process_step_id}`) and returns without claiming or invoking anything. The run is
//! `waiting_approval`; the step stays `queued`, which is what makes a re-delivered job a no-op
//! (the run-status guard above) and a duplicate job unable to bypass the gate.
//!
//! [`resolve_gate`] is the only path that wakes a gated step: `approved` enqueues the same
//! `(position, attempt)` under the same idempotency key; `rejected`/`expired` applies the step's
//! `on_result` through the ordinary record-and-chain, so `fail`/`continue`/`retry` mean exactly what
//! they mean everywhere else. The approval decision is an S06 gate; its quorum comes from the
//! catalogue's `human_approval.meta.dual_control`.

use chrono::{DateTime, Utc};
use conveyor_auth::Role;
use conveyor_domain::template::{StepOutcome, TemplateCtx, resolve};
use conveyor_domain::{CatalogueKind, Code, RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::process::{ProcessRecord, ProcessStepRecord, RunStepRecord};
use conveyor_store::run::{RunContext, RunStoreError};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::invoke::{ActionError, Authority, InvokeRequest, UsageContext, invoke};
use crate::process::judge;
use crate::registry::registry;

/// The executor's failure, mapped to a job failure by the worker.
///
/// `retryable` means "nothing was decided": a database hiccup or a 5xx from the invoked action.
/// The claim stays `running`, the job retries on its lease, and the replay path re-invokes under
/// the same idempotency key. A permanent failure is data this job names and cannot act on (a run
/// or step row that does not exist); it dead-letters immediately.
#[derive(Debug)]
pub struct StepFailure {
    /// What went wrong, for the job's `last_error`.
    pub message: String,
    /// Whether the job should retry.
    pub retryable: bool,
}

impl StepFailure {
    /// A transient failure: the job retries.
    pub fn retryable(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retryable: true,
        }
    }

    /// A failure the same job can never get past.
    pub fn permanent(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            retryable: false,
        }
    }
}

/// How a claim attempt ended.
enum Claimed {
    /// This call won the `queued → running` race and owns the step.
    Fresh(RunStepRecord),
    /// A previous attempt claimed the step and never recorded: re-invoke with the stored input.
    Running(RunStepRecord),
    /// The row is terminal; the record and the chain already committed.
    Done,
}

/// One step that fails before it can invoke (a gate or an unresolved template).
struct PreparedFailure {
    /// The exact text recorded on the step.
    message: String,
}

/// Execute one step attempt of one process run.
pub async fn execute_step(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
    position: i32,
    attempt: i32,
) -> Result<(), StepFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;

    // ── the run and its frozen version ─────────────────────────────────────────────────────
    let Some(context) = store::run::get_run_context_tx(&mut tx, tenant, run_id)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
    else {
        return Box::pin(abandon(
            tx,
            StepFailure::permanent(format!(
                "run {run_id} does not exist in this tenant; the step job names nothing"
            )),
        ))
        .await;
    };
    if context.status != RunStatus::Running {
        // Cancelled, failed, waiting on a gate or already finished: the run wins. A step job must
        // never revive it, and a terminal run is a replay the chain already accounted for.
        tx.commit()
            .await
            .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    let Some(process_id) = context.process_id else {
        return Box::pin(abandon(
            tx,
            StepFailure::permanent(format!(
                "run {run_id} is not process-driven; a process.step job cannot advance it"
            )),
        ))
        .await;
    };
    let Some(process) = store::process::get_process_tx(&mut tx, tenant, process_id)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
    else {
        return Box::pin(abandon(
            tx,
            StepFailure::permanent(format!(
                "the process version {process_id} of run {run_id} no longer exists"
            )),
        ))
        .await;
    };
    let steps = store::process::list_steps_tx(&mut tx, tenant, process_id)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    let Some(step) = steps.iter().find(|step| step.position == position).cloned() else {
        return Box::pin(abandon(
            tx,
            StepFailure::permanent(format!(
                "the frozen process has no step at position {position}"
            )),
        ))
        .await;
    };
    let next_position = steps
        .iter()
        .filter(|candidate| candidate.position > position)
        .map(|candidate| candidate.position)
        .min();

    // ── the replay read, before any resolution ─────────────────────────────────────────────
    //
    // This must come first. A replayed terminal step must not fail because the card, the list or an
    // earlier output moved on since it ran; and a replayed running step must use its stored input.
    if let Some(row) =
        store::process::get_run_step_by_triple_tx(&mut tx, tenant, run_id, position, attempt)
            .await
            .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
    {
        match row.status.as_str() {
            "running" => {
                tx.commit()
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                return Box::pin(invoke_and_record(
                    pool,
                    tenant,
                    app_key,
                    &context,
                    &process,
                    &step,
                    &row,
                    next_position,
                ))
                .await;
            }
            "succeeded" | "failed" | "skipped" => {
                tx.commit()
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                return Ok(());
            }
            _ => {}
        }
    }

    // ── the PDDL action space: a false precondition stops the run at this position ───────
    //
    // T16 P4.2. Evaluated against the run's own fact state — the previous position's recorded
    // `pddl_state_after`, or the process version's `pddl_init` — never against a caller's claim.
    // A false precondition claims the row and records the refusal through the ordinary
    // record-and-chain path, so the step's `on_result` policy applies exactly as it does for any
    // other deterministic failure; the default `fail` ends the run and no later step executes.
    if !step.pddl_preconditions.is_null() {
        let preconditions = match conveyor_domain::pddl::parse_preconditions(
            "pddl_preconditions",
            &step.pddl_preconditions,
        ) {
            Ok(list) => list,
            Err(error) => {
                return Box::pin(abandon(
                    tx,
                    StepFailure::permanent(format!("pddl.invalid: {}", error.detail)),
                ))
                .await;
            }
        };
        if !preconditions.is_empty() {
            let state =
                match store::process::current_pddl_state_tx(&mut tx, tenant, context.id, position)
                    .await
                {
                    Ok(state) => state,
                    Err(error) => {
                        return Box::pin(abandon(
                            tx,
                            StepFailure::retryable(format!("database: {error}")),
                        ))
                        .await;
                    }
                };
            let atoms = match conveyor_domain::pddl::parse_state("pddl_state", &state) {
                Ok(atoms) => atoms,
                Err(error) => {
                    return Box::pin(abandon(
                        tx,
                        StepFailure::permanent(format!("pddl.invalid: {}", error.detail)),
                    ))
                    .await;
                }
            };
            if let Err(detail) = conveyor_domain::pddl::check_preconditions(&atoms, &preconditions)
            {
                let next = Box::pin(claim_then(
                    &mut tx,
                    tenant,
                    &context,
                    &step,
                    attempt,
                    None,
                    Some(PreparedFailure {
                        message: format!("pddl_precondition_false: step {position}: {detail}"),
                    }),
                    next_position,
                ))
                .await?;
                tx.commit()
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                return Box::pin(continue_after(
                    pool,
                    tenant,
                    app_key,
                    &context,
                    &process,
                    &step,
                    next,
                    next_position,
                ))
                .await;
            }
        }
    }

    // ── a gated step parks on its approval before it is claimed ───────────────────────────
    //
    // The check is BEFORE the claim on purpose: a claimed step is invokable, so a gate opened
    // after the claim — or a duplicate job that took another path — would let the step run
    // ungated. A parked step stays `queued`; the run's `waiting_approval` status makes a
    // re-delivered job a no-op before it ever reaches this branch.
    if let Some(gate_kind) = step.gate_kind.as_deref() {
        match ensure_gate_open(
            &mut tx,
            tenant,
            &context,
            &step,
            gate_kind,
            position,
            attempt,
            process.owner_user_id,
        )
        .await
        {
            Ok(true) => {
                // Parked: opened here, or a concurrent worker won the insert. Nothing is
                // claimed and nothing is invoked.
                tx.commit()
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                return Ok(());
            }
            // An approved gate for this exact attempt: the approval IS the step's work. A `gate`
            // step names no action (the publish validator refuses one), so falling through to the
            // action path would invoke `""` and fail a step the approver just unblocked. Claim it,
            // record the decision as its output, and chain — no judge, because the human decision
            // is the inspection.
            Ok(false) => {
                let next = Box::pin(claim_then(
                    &mut tx,
                    tenant,
                    &context,
                    &step,
                    attempt,
                    None,
                    None,
                    next_position,
                ))
                .await?;
                if let Next::Invoke(claimed) = next {
                    Box::pin(record_and_chain(
                        &mut tx,
                        tenant,
                        &context,
                        &step,
                        &claimed,
                        Outcome::succeeded(json!({
                            "gate": gate_kind,
                            "decision": "approved",
                        })),
                        next_position,
                    ))
                    .await?;
                }
                tx.commit()
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                return Ok(());
            }
            Err(failure) if failure.retryable => return Box::pin(abandon(tx, failure)).await,
            Err(failure) => {
                // The catalogue no longer defines the gate this step was published with. Fail
                // closed — claim, record the refusal, never invoke — rather than run ungated.
                let next = Box::pin(claim_then(
                    &mut tx,
                    tenant,
                    &context,
                    &step,
                    attempt,
                    None,
                    Some(PreparedFailure {
                        message: failure.message,
                    }),
                    next_position,
                ))
                .await?;
                tx.commit()
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                return Box::pin(continue_after(
                    pool,
                    tenant,
                    app_key,
                    &context,
                    &process,
                    &step,
                    next,
                    next_position,
                ))
                .await;
            }
        }
    }

    // ── resolve the template against card / run / earlier step outputs ─────────────────────
    let resolution: Result<Value, String> =
        match build_template_ctx(&mut tx, tenant, &context, &process, position).await {
            Ok(ctx) => resolve(&step.input_template, &ctx).map_err(|error| error.to_string()),
            Err(message) => Err(message),
        };
    let input = match resolution {
        Ok(input) => input,
        Err(message) => {
            let next = Box::pin(claim_then(
                &mut tx,
                tenant,
                &context,
                &step,
                attempt,
                None,
                Some(PreparedFailure {
                    message: format!("process.template_unresolved: {message}"),
                }),
                next_position,
            ))
            .await?;
            tx.commit()
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
            return Box::pin(continue_after(
                pool,
                tenant,
                app_key,
                &context,
                &process,
                &step,
                next,
                next_position,
            ))
            .await;
        }
    };

    // A judge reject reruns this position and hands its reason to the new attempt, so the rerun
    // can see what the last output was refused for (SPEC D28).
    let carried = carry_judge_reason(&mut tx, tenant, &context, position, attempt, input).await;
    let input = match carried {
        Ok(input) => input,
        Err(failure) => return Box::pin(abandon(tx, failure)).await,
    };

    let next = Box::pin(claim_then(
        &mut tx,
        tenant,
        &context,
        &step,
        attempt,
        Some(&input),
        None,
        next_position,
    ))
    .await?;
    tx.commit()
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    Box::pin(continue_after(
        pool,
        tenant,
        app_key,
        &context,
        &process,
        &step,
        next,
        next_position,
    ))
    .await
}

/// Commit-and-return a failure without writing anything else.
async fn abandon(tx: Transaction<'_, Postgres>, failure: StepFailure) -> Result<(), StepFailure> {
    tx.commit()
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    Err(failure)
}

/// What the caller must do after [`claim_then`] has written tx1.
// The claimed row is deliberately carried by value: it is consumed once, immediately, and boxing
// it would add an indirection to the executor's hottest path for no live benefit.
#[allow(clippy::large_enum_variant)]
enum Next {
    /// Commit tx1, then invoke the action with this claimed row.
    Invoke(RunStepRecord),
    /// Commit tx1 and stop.
    Done,
}

/// Commit tx1, then invoke if the claim requires it.
#[allow(clippy::too_many_arguments)]
async fn continue_after(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    context: &RunContext,
    process: &ProcessRecord,
    step: &ProcessStepRecord,
    next: Next,
    next_position: Option<i32>,
) -> Result<(), StepFailure> {
    match next {
        Next::Invoke(row) => {
            Box::pin(invoke_and_record(
                pool,
                tenant,
                app_key,
                context,
                process,
                step,
                &row,
                next_position,
            ))
            .await
        }
        Next::Done => Ok(()),
    }
}

/// Claim the step, then either finish it in tx1 (a failure that never invokes) or report that the
/// caller must commit and invoke.
///
/// `input` is `None` for a step that failed before resolution (gate/template); the row is then
/// claimed with `{}` so the failure is still a first-class, claim-guarded transition rather than a
/// write to a row another worker owns.
#[allow(clippy::too_many_arguments)]
async fn claim_then(
    tx: &mut Transaction<'_, Postgres>,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    attempt: i32,
    input: Option<&Value>,
    prepared: Option<PreparedFailure>,
    next_position: Option<i32>,
) -> Result<Next, StepFailure> {
    let empty = Value::Object(serde_json::Map::new());
    let claimed_input = input.unwrap_or(&empty);
    let claimed = claim_or_replay(
        tx,
        tenant,
        context.id,
        step.position,
        attempt,
        claimed_input,
    )
    .await?;
    match claimed {
        Claimed::Fresh(row) => {
            emit_step_changed(tx, tenant, context, row.position, row.attempt, "running").await?;
            match prepared {
                Some(failure) => {
                    Box::pin(record_and_chain(
                        tx,
                        tenant,
                        context,
                        step,
                        &row,
                        Outcome::failed(failure.message),
                        next_position,
                    ))
                    .await?;
                    Ok(Next::Done)
                }
                None => Ok(Next::Invoke(row)),
            }
        }
        // A concurrent attempt claimed the step between our read and our claim. Nothing was
        // resolved for it here, so the stored input is the only honest one — a prepared failure is
        // discarded for the same reason: the row's input may be fine.
        Claimed::Running(row) => Ok(Next::Invoke(row)),
        Claimed::Done => Ok(Next::Done),
    }
}

async fn claim_or_replay(
    tx: &mut Transaction<'_, Postgres>,
    tenant: TenantId,
    run_id: Uuid,
    position: i32,
    attempt: i32,
    input: &Value,
) -> Result<Claimed, StepFailure> {
    match store::process::claim_run_step_tx(tx, tenant, run_id, position, attempt, input)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
    {
        Some(row) => Ok(Claimed::Fresh(row)),
        None => {
            match store::process::get_run_step_by_triple_tx(tx, tenant, run_id, position, attempt)
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
            {
                None => Err(StepFailure::permanent(format!(
                    "run {run_id} has no run_step at position {position} attempt {attempt}"
                ))),
                Some(row) if row.status == "running" => Ok(Claimed::Running(row)),
                Some(_) => Ok(Claimed::Done),
            }
        }
    }
}

/// Build the template context for `position`.
async fn build_template_ctx(
    tx: &mut Transaction<'_, Postgres>,
    tenant: TenantId,
    context: &RunContext,
    process: &ProcessRecord,
    position: i32,
) -> Result<TemplateCtx, String> {
    let Some(card_id) = context.card_id else {
        return Err("the run has no card, so `card.*` cannot resolve".to_owned());
    };
    let card = store::card::get_card_record_tx(tx, tenant, card_id)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("card {card_id} does not exist in this tenant"))?;
    let list = store::list::get_list_tx(tx, tenant, card.card.list_id)
        .await
        .map_err(|error| error.to_string())?
        .ok_or_else(|| format!("list {} does not exist in this tenant", card.card.list_id))?;

    // One entry per earlier position, in order: `steps.<n>.output` is `steps[n-1]`, and the value
    // is the LATEST attempt's output — a retried position's earlier attempts are history, not the
    // step's result.
    let rows = store::process::list_run_steps_tx(tx, tenant, context.id)
        .await
        .map_err(|error| error.to_string())?;
    let mut earlier = Vec::with_capacity((position - 1).max(0) as usize);
    for index in 1..position {
        let latest = rows
            .iter()
            .filter(|row| row.position == index)
            .max_by_key(|row| row.attempt);
        earlier.push(StepOutcome {
            output: latest.map(|row| row.output.clone()).unwrap_or(Value::Null),
        });
    }

    // A computed move names its destination lane by KIND, never a uuid: the catalogue is content
    // and cannot know an id. `cards.move` takes a `list_id`, so the board's lanes are exposed here.
    let lists = store::list::list_records_tx(tx, tenant, card.card.board_id)
        .await
        .map_err(|error| error.to_string())?;
    let mut lanes = serde_json::Map::with_capacity(lists.len());
    for record in &lists {
        lanes.insert(record.list.kind.as_str().to_owned(), json!(record.list.id));
    }

    Ok(TemplateCtx {
        run: json!({
            "id": context.id,
            "card_id": context.card_id,
            "project_id": context.project_id,
            "correlation_id": context.correlation_id,
            "inputs": context.inputs,
        }),
        steps: earlier,
        card: json!({
            "id": card.card.id,
            "name": card.name,
            "description": card.description,
            "list_id": card.card.list_id,
            "list_kind": list.kind.as_str(),
            "card_type_code": card.card_type_code,
            "assignee_id": card.card.assignee_id,
            "version": card.card.version.get(),
            "meta": card.meta,
        }),
        process: json!({ "key": process.key, "version": process.version }),
        board: json!({ "lists": lanes }),
        // An SOP step is not a loop body: the namespace is empty so a stray reference resolves
        // to nothing rather than to a stale iteration (conveyor#1720).
        loops: json!({}),
        nodes: serde_json::json!({}),
        position: position.max(0) as usize,
    })
}

/// Invoke the step's action outside any transaction, then record the outcome in a new one.
#[allow(clippy::too_many_arguments)]
async fn invoke_and_record(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    context: &RunContext,
    process: &ProcessRecord,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    next_position: Option<i32>,
) -> Result<(), StepFailure> {
    // ── a stored output awaiting its judge is judged, never re-invoked (D12) ────────────────
    //
    // A parked attempt (an eval still grading, or a judge outage) left its output on the row and
    // a job to come back to it. Re-entry must read that output: calling the action again would be
    // a second effect for a value we already own.
    if let Some(output) = awaiting_judge(row) {
        return Box::pin(judge_and_record(
            pool,
            tenant,
            app_key,
            context,
            process,
            step,
            row,
            output,
            next_position,
        ))
        .await;
    }

    // ── a `call` step starts a child run and polls it (CONTRACT §21) ─────────────────────────
    //
    // Checked AFTER the judge read above: a child that succeeded may itself be waiting on a
    // judge, and that park must be settled against the output it stored, never re-polled as a
    // child. A live child's own document uses `decision = "waiting_child"`, so `awaiting_judge`
    // leaves it to this branch.
    if step.kind == "call" {
        return crate::process::call::execute(
            pool,
            tenant,
            app_key,
            context,
            process,
            step,
            row,
            next_position,
        )
        .await;
    }

    // ── a `wait` step polls its named read action until terminal (conveyor#2984) ──────────────
    //
    // Checked after the judge read above: a wait attempt parks with `decision = waiting_job`,
    // which `awaiting_judge` does not mistake for a pending judge. A terminal success then goes
    // through judge_and_record like every other step output.
    if step.kind == "wait" {
        return crate::process::wait::execute(
            pool,
            tenant,
            app_key,
            context,
            process,
            step,
            row,
            next_position,
        )
        .await;
    }

    // ── `agent.run` is a step primitive, not a normal action ────────────────────────────────
    //
    // Its handler refuses by construction: an internal action holds the invocation transaction and
    // no pool, so it cannot invoke the model or the tools. CONTRACT §17 makes the **step executor**
    // the resolver, and S11 is a step executor exactly as S13's `workflow.node` is — so drive the
    // same loop through the same seam, under this step attempt's idempotency key.
    //
    // Dispatch is on the KIND, not on the stored action string: publish normalises an agent step's
    // action to the primitive (`AGENT_STEP_ACTION`), but the kind is what the step *is*, and a
    // dispatch keyed on the spelling is how an API-authored agent step came to invoke `""`.
    if step.kind == "agent" {
        // The step's own executor wins over the run-level one: a process may bind different
        // agents to different steps, and `process_agent_for_process_tx` answers `None` for a
        // process that names more than one (which publish accepts).
        let bound_agent = step.process_agent_id.or(context.capability_agent_id);
        let idempotency_key =
            store::process::process_step_idempotency_key(row.run_id, row.position, row.attempt);
        let outcome = match crate::workflow::agent::run_step(
            pool,
            tenant,
            row.run_id,
            Some(row.id),
            bound_agent,
            app_key,
            Some(idempotency_key.as_str()),
            1,
            &row.input,
        )
        .await
        {
            Ok(out) => Outcome::succeeded(serde_json::to_value(out).unwrap_or(Value::Null)),
            Err(error) if error.status >= 500 => {
                // Nothing was decided: leave the step `running` and let the job retry under the
                // same key, exactly as a normal action's 5xx does.
                return Err(StepFailure::retryable(format!(
                    "{}: {}",
                    error.code, error.detail
                )));
            }
            // A typed refusal (a cap, an unresolved prompt, a bad config) is a step failure, so
            // the step's `on_result` policy applies rather than the run dying on a 500.
            Err(error) => Outcome::failed(action_error_message(&error)),
        };
        if outcome.status == "succeeded" {
            return Box::pin(judge_and_record(
                pool,
                tenant,
                app_key,
                context,
                process,
                step,
                row,
                outcome.output,
                next_position,
            ))
            .await;
        }
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
        Box::pin(record_and_chain(
            &mut tx,
            tenant,
            context,
            step,
            row,
            outcome,
            next_position,
        ))
        .await?;
        tx.commit()
            .await
            .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }

    // `tools.call` is the broker's run-scoped action: the run and the step are properties of the
    // execution, not of the step template. Inject them here, where the step's row is in hand; a
    // template that names a different run is refused rather than silently redirected (#556).
    let input = tools_call_input(&row.action, row.run_id, row.id, &row.input)?;

    let request = InvokeRequest {
        credential_alias: None,
        action: row.action.clone(),
        input,
        // The precondition is the input's reserved `_version` member; `invoke` strips it itself
        // (CONTRACT §6), so the executor never touches it.
        precondition: None,
        idempotency_key: Some(store::process::process_step_idempotency_key(
            row.run_id,
            row.position,
            row.attempt,
        )),
        approval_id: None,
        actor_id: process.owner_user_id.unwrap_or(Uuid::nil()),
        // The executor is the engine, not the caller: `service` is what makes the audit row say so.
        // Its role is the synthetic tenant-admin (`kata_executor`, George 2026-11-09), which holds
        // every tenant scope an admin does — the publisher's ability to invoke each step is
        // checked at publish time (see `processes.publish`), so the executor confers nothing a
        // publisher could not already do.
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        // The executor is a machine admin; a tenant's Member/Viewer overrides do not apply to it.
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!(
            "process.step:{}:{}:{}",
            row.run_id, row.position, row.attempt
        )),
        trace_id: Some(format!("run:{}", row.run_id)),
        depth: 1,
        app_key: app_key.to_owned(),
        usage: Some(crate::invoke::UsageContext {
            caller_kind: conveyor_domain::inference::CallerKind::ProcessStep,
            run_id: Some(row.run_id),
            run_step_id: Some(row.id),
            conversation_turn_id: None,
            eval_run_id: None,
            // The pre-dispatch step compiles no recipe: the synthetic process label is not a
            // prompt pin, so the identity stays empty and the role names the attempt.
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: Some("attempt".to_owned()),
            correlation_id: Some(format!(
                "run:{}:{}:{}",
                row.run_id, row.position, row.attempt
            )),
            benchmark_case_id: None,
        }),
    };

    let outcome = match Box::pin(invoke(pool, registry(), tenant, request)).await {
        Ok(outcome) => {
            Outcome::succeeded(outcome.body.get("output").cloned().unwrap_or(Value::Null))
        }
        Err(error) if error.status >= 500 => {
            // Nothing was decided: leave the step `running` and let the job retry. The replay path
            // re-invokes under the same key, so a retry cannot double-execute.
            return Err(StepFailure::retryable(format!(
                "{}: {}",
                error.code, error.detail
            )));
        }
        Err(error) => Outcome::failed(action_error_message(&error)),
    };

    if outcome.status == "succeeded" {
        return Box::pin(judge_and_record(
            pool,
            tenant,
            app_key,
            context,
            process,
            step,
            row,
            outcome.output,
            next_position,
        ))
        .await;
    }

    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    Box::pin(record_and_chain(
        &mut tx,
        tenant,
        context,
        step,
        row,
        outcome,
        next_position,
    ))
    .await?;
    tx.commit()
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

// ── the judge phase (SPEC D28) ─────────────────────────────────────────────────────────────

/// How long a parked judge waits before asking again; doubled per park, up to the ceiling.
const JUDGE_PARK_SECONDS: i64 = 10;

/// The ceiling a judge poll backs off to (a laya outage, or a grade that is slow to settle).
const JUDGE_PARK_CEILING_SECONDS: i64 = 320;

/// The most times one attempt may park on a judge before the run fails CLOSED.
///
/// An outage waits (D28), but not forever: a permanently dead judge would hold the card's live
/// run slot (`uq_run_live`) with no bound and no signal. Past this bound the step is recorded
/// failed with `judge_unavailable`, which takes the ordinary `on_result` path: with the default
/// `fail` the run fails and `err.card` blocks the card and starts the coach; `continue` skips
/// the step; `retry` reruns it under the step's own cap. It never accepts an unjudged output.
pub const JUDGE_MAX_PARKS: u32 = 64;

/// The output a parked attempt stored, when the row is `running` and awaiting its judge.
///
/// `pending` (an eval still grading) and `unavailable` (a judge outage) are both "the action is
/// done, the decision is not". Every other verdict is terminal and the row is not re-entered.
fn awaiting_judge(row: &RunStepRecord) -> Option<Value> {
    let decision = row.judge.as_ref()?.get("decision")?.as_str()?;
    matches!(decision, "pending" | "unavailable").then(|| row.output.clone())
}

/// The eval grade this attempt already created, when it parked on one.
fn stored_grade_id(judge: Option<&Value>) -> Option<Uuid> {
    judge?
        .get("grade_id")
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
}

/// How many times this attempt has parked, from the document the previous park wrote.
fn stored_parks(judge: Option<&Value>) -> u32 {
    judge
        .and_then(|doc| doc.get("parks"))
        .and_then(Value::as_u64)
        .and_then(|parks| u32::try_from(parks).ok())
        .unwrap_or(0)
}

/// The wait before the next judge poll: 10s, doubling per park to a 320s ceiling.
pub(crate) fn park_backoff_seconds(parks: u32) -> i64 {
    let doublings = parks.saturating_sub(1).min(5);
    (JUDGE_PARK_SECONDS * (1_i64 << doublings)).min(JUDGE_PARK_CEILING_SECONDS)
}

/// A database failure that decided nothing: the job retries on its lease.
pub(crate) fn database(error: impl std::fmt::Display) -> StepFailure {
    StepFailure::retryable(format!("database: {error}"))
}

/// What a readable verdict pins about the call that decided (v1-p101-1).
///
/// The verdict's own document goes on `run_step.judge`; these are the fields the `decision` row
/// needs to be reproducible — the recorded `laya.judge` invocation behind a laya answer, the
/// hashes that call was verified against, the eval version a grade was produced for, and the
/// call's latency.
#[derive(Clone, Debug, Default)]
struct DecisionEvidence {
    /// The verified judge invocation behind a model-judged answer (laya or the router judge).
    laya_invocation_id: Option<Uuid>,
    /// The legacy idempotency-store canonical hash of the judge request
    /// (`fnv1a64:<16 hex>:<len>`), which the `decision.laya_request_hash` CHECK requires.
    laya_request_hash: Option<String>,
    /// The sha256 of the judge request document pinned in the step's judge record.
    request_sha: Option<String>,
    /// The sha256 of the judge's answer document.
    laya_response_hash: Option<String>,
    /// The eval version the settled grade was produced against.
    eval_version_id: Option<Uuid>,
    /// The judge kind (`laya | router`), when the evidence pins it (conveyor#3769 P10).
    judge_kind: Option<&'static str>,
    /// The router model the judge used (conveyor#3769 P10).
    model_ref: Option<String>,
    /// The sha256 of the router judge's prompt messages (conveyor#3769 P10).
    prompt_sha: Option<String>,
    /// The usage block the router judge response carried (conveyor#3769 P4/P10).
    usage: Option<Value>,
    /// The judge call's wall-clock latency.
    latency_ms: Option<i32>,
}

/// How the step executor resolves a router-model inspection (conveyor#3769 P2/P4/P9).
enum RouterPlan {
    /// The tenant opted in with a usable registration: judge with the router model.
    Router {
        /// The effective judge model, registered inside this tenant's `llm_medium` row.
        model_ref: String,
        /// The bounded per-call deadline in milliseconds.
        deadline_ms: u32,
        /// The tenant's registered `llm_medium` model (the subject model of a model step).
        registered_model: Option<String>,
    },
    /// Not opted in, malformed settings, no usable registration, or a cross-tenant model_ref:
    /// the existing `laya.judge` path runs unchanged.
    Fallback(String),
}

/// Who decided, and what the decision row pins (v1-p101-1).
#[derive(Clone, Debug)]
struct StepDecision {
    /// Which rung made the verdict: a checker or eval applies a rule; laya is its own rung.
    rung: conveyor_domain::ladder::Rung,
    /// The judge's own name (`checker | laya | eval`), kept in the row's metadata.
    judge: &'static str,
    /// The SOP version the judge enforced.
    sop_version: i64,
    /// The eval an eval judge graded against, when it is the decider.
    eval_id: Option<Uuid>,
    /// The invocation, hashes and latency the row pins.
    evidence: DecisionEvidence,
}

/// What a judge call produced.
enum JudgeCall {
    /// A readable verdict, and what produced it.
    Verdict {
        /// The verdict document recorded on the step.
        verdict: judge::Verdict,
        /// The call's pins for the decision row.
        evidence: Box<DecisionEvidence>,
    },
    /// No decision — an unreachable or unconfigured judge, or an answer with no verdict in it.
    /// Never a reject, and never an accept.
    Unavailable(String),
}

/// What an eval inspection produced.
enum EvalJudge {
    /// The grade settled; its status is the verdict.
    Verdict {
        /// The verdict document recorded on the step.
        verdict: judge::Verdict,
        /// The grade's eval version for the decision row.
        evidence: Box<DecisionEvidence>,
    },
    /// The grade exists and is still running; the caller parks this attempt on it.
    Pending(Uuid),
    /// This call created the grade and parked the attempt in one transaction — there is nothing
    /// left for the caller to write.
    Parked,
    /// No grade could decide: the grader failed, or a grade this attempt owns is gone.
    Unavailable {
        /// The grade this attempt already created, when there is one. A park that drops it makes
        /// the next re-entry re-create the grade — one grading model call per park, forever.
        grade_id: Option<Uuid>,
        /// Why the grade is not a verdict.
        detail: String,
    },
}

/// Judge one successful step output, then record the attempt (SPEC D28).
///
/// Only a **readable** verdict may accept or refuse an output: a checker rule, a laya answer, or a
/// settled eval grade. Everything else — an unreachable laya, an unreadable answer, a grade still
/// running or one that failed to grade, an SOP that no longer parses — **parks** the attempt: the
/// output is stored, the row stays `running`, and a job returns to this same attempt later. A judge
/// outage therefore never fails open and is never counted as a reject.
///
/// No transaction is open here. The SOP read, the judge call and the record each own a short
/// scoped transaction, because a remote decision must never hold row locks (D13).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn judge_and_record(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    context: &RunContext,
    process: &ProcessRecord,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    output: Value,
    next_position: Option<i32>,
) -> Result<(), StepFailure> {
    // ── a judge that never decides fails CLOSED at the bound ───────────────────────────────
    //
    // An outage waits (D28), so a parked attempt re-enters here with its stored output. It must
    // not wait forever: past the bound the step is recorded failed with `judge_unavailable` and
    // the ordinary `on_result` chain runs — `fail` (the default) fails the run and lets
    // `err.card` block the card and start the coach; `continue` skips the step; `retry` reruns
    // it under the step's cap. This never accepts the unjudged output and never spends a reject.
    if stored_parks(row.judge.as_ref()) >= JUDGE_MAX_PARKS {
        let detail = row
            .judge
            .as_ref()
            .and_then(|document| document.get("detail"))
            .and_then(Value::as_str)
            .unwrap_or("the judge kept answering without a verdict");
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
        Box::pin(record_and_chain(
            &mut tx,
            tenant,
            context,
            step,
            row,
            Outcome::failed(format!(
                "judge_unavailable: no verdict after {JUDGE_MAX_PARKS} parks ({detail})"
            )),
            next_position,
        ))
        .await?;
        tx.commit().await.map_err(database)?;
        return Ok(());
    }

    // #4592: an answer without the sections its step declares is refused, whatever a judge scores.
    let mut incomplete = (step.kind == "agent")
        .then(|| judge::sections_missing(&row.input, &output))
        .flatten();
    // A rerun would repeat what the attempt wrote, and the answer is still not a success. So the
    // step is rerun only when no call it made may have changed something the rerun would repeat.
    let may_have_written = incomplete.is_some()
        && !judge::may_be_rerun(&output, &this_attempts_calls(pool, tenant, row).await?);
    if let Some(reason) = incomplete.as_mut().filter(|_| may_have_written) {
        reason.push_str(" The step was not rerun, because it may already have written something.");
    }

    let Some(procedure_id) = step.procedure_id else {
        if let Some(reason) = incomplete {
            // After a possible write neither `retry` nor `continue` applies: the run fails.
            let mut step = step.clone();
            if may_have_written {
                step.on_result = "fail".to_owned();
            }
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
            Box::pin(record_and_chain(
                &mut tx,
                tenant,
                context,
                &step,
                row,
                Outcome::failed(format!("agent.sections_missing: {reason}")),
                next_position,
            ))
            .await?;
            tx.commit().await.map_err(database)?;
            return Ok(());
        }
        // A step with no SOP names no judge: record the success exactly as before D28.
        return record_success(
            pool,
            tenant,
            context,
            step,
            row,
            output,
            None,
            None,
            next_position,
        )
        .await;
    };
    let Some(sop) = read_sop(pool, tenant, procedure_id).await? else {
        // The step pins a SOP that is gone. That is not a verdict on the output, so the step
        // waits rather than deciding anything by default.
        return park_judge(
            pool,
            tenant,
            row,
            output,
            json!({
                "decision": "unavailable",
                "detail": format!("the SOP {procedure_id} this step pins does not exist"),
            }),
            store::process_judge::JUDGE_WAIT_TAG,
        )
        .await;
    };
    let inspection = match conveyor_domain::procedure::validate_inspection(&sop.inspection) {
        Ok(inspection) => inspection,
        // Publish validated this same document, so a SOP that no longer parses is a data fault:
        // an outage-shaped error, never a silent accept.
        Err(error) => {
            return park_judge(
                pool,
                tenant,
                row,
                output,
                json!({
                    "decision": "unavailable",
                    "detail": format!("the SOP's inspection does not parse: {error}"),
                }),
                store::process_judge::JUDGE_WAIT_TAG,
            )
            .await;
        }
    };
    let max_rejects = inspection.max_rejects();

    if let Some(reason) = incomplete {
        let verdict = judge::Verdict {
            accepted: false,
            score: None,
            reason,
            raw: json!({
                "rule": judge::REQUIRED_SECTIONS,
                "accepted": false,
                "may_have_written": may_have_written,
            }),
        };
        let decided = StepDecision {
            rung: conveyor_domain::ladder::Rung::Rule,
            judge: "checker",
            sop_version: sop.version,
            eval_id: None,
            evidence: DecisionEvidence::default(),
        };
        return settle(
            pool,
            tenant,
            context,
            step,
            row,
            output,
            verdict,
            &sop.acceptance_criteria,
            // No rejects allowed means no rerun.
            if may_have_written { 0 } else { max_rejects },
            next_position,
            &decided,
        )
        .await;
    }

    match judge::judge_of(&inspection) {
        judge::JudgeKind::Checker { rule } => {
            let started = std::time::Instant::now();
            let verdict = if step.kind == "agent" {
                agent_checker_verdict(pool, tenant, row, rule, &output).await?
            } else {
                judge::checker_verdict(rule, &output)
            };
            let decided = StepDecision {
                rung: conveyor_domain::ladder::Rung::Rule,
                judge: "checker",
                sop_version: sop.version,
                eval_id: None,
                evidence: DecisionEvidence {
                    latency_ms: Some(elapsed_ms(started)),
                    ..DecisionEvidence::default()
                },
            };
            settle(
                pool,
                tenant,
                context,
                step,
                row,
                output,
                verdict,
                &sop.acceptance_criteria,
                max_rejects,
                next_position,
                &decided,
            )
            .await
        }
        judge::JudgeKind::Laya { threshold } => {
            let started = std::time::Instant::now();
            match laya_verdict(
                pool,
                tenant,
                app_key,
                process,
                step,
                row,
                &output,
                &sop.acceptance_criteria,
                threshold,
            )
            .await?
            {
                JudgeCall::Verdict {
                    verdict,
                    mut evidence,
                } => {
                    evidence.latency_ms = Some(elapsed_ms(started));
                    let decided = StepDecision {
                        rung: conveyor_domain::ladder::Rung::Laya,
                        judge: "laya",
                        sop_version: sop.version,
                        eval_id: None,
                        evidence: *evidence,
                    };
                    settle(
                        pool,
                        tenant,
                        context,
                        step,
                        row,
                        output,
                        verdict,
                        &sop.acceptance_criteria,
                        max_rejects,
                        next_position,
                        &decided,
                    )
                    .await
                }
                JudgeCall::Unavailable(detail) => {
                    park_judge(
                        pool,
                        tenant,
                        row,
                        output,
                        json!({"decision": "unavailable", "detail": detail}),
                        store::process_judge::JUDGE_WAIT_TAG,
                    )
                    .await
                }
            }
        }
        judge::JudgeKind::Eval { eval_id, threshold } => {
            let started = std::time::Instant::now();
            match eval_verdict(pool, tenant, row, &output, eval_id, threshold).await? {
                EvalJudge::Verdict {
                    verdict,
                    mut evidence,
                } => {
                    evidence.latency_ms = Some(elapsed_ms(started));
                    let decided = StepDecision {
                        // The eval applies its threshold as a rule over a settled grade; the
                        // grade (and its model) is the evidence, not a second rung.
                        rung: conveyor_domain::ladder::Rung::Rule,
                        judge: "eval",
                        sop_version: sop.version,
                        eval_id: Some(eval_id),
                        evidence: *evidence,
                    };
                    settle(
                        pool,
                        tenant,
                        context,
                        step,
                        row,
                        output,
                        verdict,
                        &sop.acceptance_criteria,
                        max_rejects,
                        next_position,
                        &decided,
                    )
                    .await
                }
                EvalJudge::Pending(grade_id) => {
                    park_judge(
                        pool,
                        tenant,
                        row,
                        output,
                        json!({"decision": "pending", "grade_id": grade_id}),
                        store::process_judge::JUDGE_GRADE_TAG,
                    )
                    .await
                }
                // The grade and the park committed together inside `eval_verdict`.
                EvalJudge::Parked => Ok(()),
                EvalJudge::Unavailable { grade_id, detail } => {
                    // A grade that ended `failed` is an outage AND a grade this attempt already
                    // owns, so the park MUST carry its id: without it the next re-entry cannot
                    // tell it already graded this output and creates a SECOND grade and a second
                    // `eval.grade` job — one grading model call per park, forever.
                    let mut document = json!({"decision": "unavailable", "detail": detail});
                    if let Some(grade_id) = grade_id {
                        document["grade_id"] = json!(grade_id);
                    }
                    park_judge(
                        pool,
                        tenant,
                        row,
                        output,
                        document,
                        store::process_judge::JUDGE_WAIT_TAG,
                    )
                    .await
                }
            }
        }
        // conveyor#3769 P1/P2: a router-judged step calls `completions.create` on the tenant's
        // `llm_medium` registration when the tenant opted in; otherwise the existing Laya judge
        // runs unchanged.
        judge::JudgeKind::Router {
            model_ref,
            threshold,
        } => {
            let started = std::time::Instant::now();
            let plan = router_plan(pool, tenant, &model_ref).await?;
            let (judge_model, deadline_ms, registered_model) = match plan {
                RouterPlan::Fallback(reason) => {
                    tracing::info!(
                        run = %row.run_id,
                        position = row.position,
                        attempt = row.attempt,
                        %reason,
                        "router judge falls back to the existing laya.judge"
                    );
                    match laya_verdict(
                        pool,
                        tenant,
                        app_key,
                        process,
                        step,
                        row,
                        &output,
                        &sop.acceptance_criteria,
                        threshold,
                    )
                    .await?
                    {
                        JudgeCall::Verdict {
                            verdict,
                            mut evidence,
                        } => {
                            evidence.latency_ms = Some(elapsed_ms(started));
                            let decided = StepDecision {
                                rung: conveyor_domain::ladder::Rung::Laya,
                                judge: "laya",
                                sop_version: sop.version,
                                eval_id: None,
                                evidence: *evidence,
                            };
                            return settle(
                                pool,
                                tenant,
                                context,
                                step,
                                row,
                                output,
                                verdict,
                                &sop.acceptance_criteria,
                                max_rejects,
                                next_position,
                                &decided,
                            )
                            .await;
                        }
                        JudgeCall::Unavailable(detail) => {
                            return park_judge(
                                pool,
                                tenant,
                                row,
                                output,
                                json!({"decision": "unavailable", "detail": detail}),
                                store::process_judge::JUDGE_WAIT_TAG,
                            )
                            .await;
                        }
                    }
                }
                RouterPlan::Router {
                    model_ref: judge_model,
                    deadline_ms,
                    registered_model,
                } => (judge_model, deadline_ms, registered_model),
            };
            // conveyor#3769 P3/P8: the judge may not be the subject; refused 422 before any
            // token is spent, resolving the effective subject model from the step's input or
            // the tenant's llm_medium registration.
            let subject_model =
                effective_subject_model(row, &row.action, registered_model.as_deref());
            if let Some(subject) = subject_model.as_deref()
                && let Err(error) = crate::eval::graders::assert_judge_is_not_subject(
                    Some(subject),
                    Some(&judge_model),
                    "judge_router",
                )
            {
                return refuse_judge_subject(
                    pool,
                    tenant,
                    context,
                    step,
                    row,
                    next_position,
                    error,
                    subject,
                    &judge_model,
                )
                .await;
            }
            match router_verdict(
                pool,
                tenant,
                app_key,
                process,
                step,
                row,
                &output,
                &sop.acceptance_criteria,
                &judge_model,
                threshold,
                deadline_ms,
            )
            .await?
            {
                JudgeCall::Verdict {
                    verdict,
                    mut evidence,
                } => {
                    evidence.latency_ms = Some(elapsed_ms(started));
                    let decided = StepDecision {
                        // The router judge is a model judge: the Laya rung with the router
                        // invocation/hashes pinned in the decision row's evidence columns.
                        rung: conveyor_domain::ladder::Rung::Laya,
                        judge: "router",
                        sop_version: sop.version,
                        eval_id: None,
                        evidence: *evidence,
                    };
                    settle(
                        pool,
                        tenant,
                        context,
                        step,
                        row,
                        output,
                        verdict,
                        &sop.acceptance_criteria,
                        max_rejects,
                        next_position,
                        &decided,
                    )
                    .await
                }
                JudgeCall::Unavailable(detail) => {
                    park_judge(
                        pool,
                        tenant,
                        row,
                        output,
                        json!({"decision": "unavailable", "detail": detail}),
                        store::process_judge::JUDGE_WAIT_TAG,
                    )
                    .await
                }
            }
        }
        // §B08.8: a registered action decides. It is invoked in-process like any other call,
        // with the step output as its input, and answers `{accepted, detail}`.
        judge::JudgeKind::Action { action } => {
            let started = std::time::Instant::now();
            match action_verdict(pool, tenant, app_key, process, row, &action, &output).await? {
                JudgeCall::Verdict {
                    verdict,
                    mut evidence,
                } => {
                    evidence.latency_ms = Some(elapsed_ms(started));
                    let decided = StepDecision {
                        // The action is a registry call applied as a rule over the output; any
                        // model it used is its own evidence, not a second rung.
                        rung: conveyor_domain::ladder::Rung::Rule,
                        judge: "action",
                        sop_version: sop.version,
                        eval_id: None,
                        evidence: *evidence,
                    };
                    settle(
                        pool,
                        tenant,
                        context,
                        step,
                        row,
                        output,
                        verdict,
                        &sop.acceptance_criteria,
                        max_rejects,
                        next_position,
                        &decided,
                    )
                    .await
                }
                JudgeCall::Unavailable(detail) => {
                    park_judge(
                        pool,
                        tenant,
                        row,
                        output,
                        json!({"decision": "unavailable", "detail": detail}),
                        store::process_judge::JUDGE_WAIT_TAG,
                    )
                    .await
                }
            }
        }
    }
}

/// The step's SOP, read in a short scoped transaction of its own.
async fn read_sop(
    pool: &PgPool,
    tenant: TenantId,
    procedure_id: Uuid,
) -> Result<Option<store::procedure::SopRecord>, StepFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let sop = store::procedure::get_sop_tx(&mut tx, tenant, procedure_id)
        .await
        .map_err(database)?;
    tx.commit().await.map_err(database)?;
    Ok(sop)
}

/// The judge's case input: the step's Request document plus the coach triage evidence.
///
/// A triage step commits its class, confidence and narrative to `coach_interruption` through
/// `coach.triage`, not to its `AgentRunOut` output — the output carries only the agent's final
/// text, turns and tool calls. The judge cannot verify the triage criteria against that output
/// alone, so this loads the interruption row the step's input names, the two cards it binds and
/// the failed run behind it, and merges them into the Request document the prompt also saw.
///
/// The interruption id comes from the step's resolved input (the v2 step-1 input template
/// carries `interruption_id` as a structured field), with the run's own inputs as the fallback.
/// A step that names no interruption — every process that is not the coach triage — gets its
/// Request document unchanged, so an ordinary judge call pays only the two lookup reads.
pub async fn judge_case_input(
    pool: &PgPool,
    tenant: TenantId,
    mut request: Value,
    row_input: &Value,
    run_id: Uuid,
) -> Result<Value, StepFailure> {
    // The last attempt's refusal is for the agent. A judge that reads it judges the refusal, not
    // the answer in front of it (#4592).
    if let Some(input) = request.get_mut("input").and_then(Value::as_object_mut) {
        input.remove(judge::JUDGE_REASON);
    }
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let mut interruption_id = interruption_id_of(row_input);
    if interruption_id.is_none()
        && let Some(detail) = store::run::get_run_detail_tx(&mut tx, tenant, run_id)
            .await
            .map_err(database)?
    {
        // A step that ran without the template still names the interruption on its run.
        interruption_id = interruption_id_of(&detail.inputs);
    }
    let Some(interruption_id) = interruption_id else {
        tx.commit().await.map_err(database)?;
        return Ok(request);
    };
    let Some(interruption) = store::coach::get_interruption_tx(&mut tx, tenant, interruption_id)
        .await
        .map_err(database)?
    else {
        // The input names an interruption this tenant does not hold. The judge gets the Request
        // it always got, never an invented row.
        tx.commit().await.map_err(database)?;
        return Ok(request);
    };
    let coach_card = store::card::get_card_record_tx(&mut tx, tenant, interruption.coach_card_id)
        .await
        .map_err(database)?;
    let interrupted_card =
        store::card::get_card_record_tx(&mut tx, tenant, interruption.interrupted_card_id)
            .await
            .map_err(database)?;
    let failed_run = match interruption.failed_run_id {
        Some(failed_run_id) => {
            let run = store::run::get_run_tx(&mut tx, tenant, failed_run_id)
                .await
                .map_err(database)?;
            let failed_step_position =
                store::coach::failing_step_position_tx(&mut tx, tenant, failed_run_id)
                    .await
                    .map_err(database)?;
            match run {
                Some(run) => json!({
                    "run_id": run.id,
                    "card_id": run.card_id,
                    "status": run.status.as_str(),
                    "error_class": run.error_class,
                    "error_message": run.error_message,
                    "failed_step_position": failed_step_position,
                }),
                None => json!({
                    "run_id": failed_run_id,
                    "failed_step_position": failed_step_position,
                }),
            }
        }
        None => Value::Null,
    };
    tx.commit().await.map_err(database)?;
    let evidence = json!({
        "triage": {
            "interruption_id": interruption.id,
            "class": interruption.triage_class,
            "confidence": interruption.confidence.and_then(|value| value.to_f64()),
            "narrative": interruption.narrative,
            "trigger_kind": interruption.trigger_kind,
            "signature": interruption.signature,
            "signature_parts": interruption.signature_parts,
            "state": interruption.state,
        },
        "coach_card": card_evidence(coach_card),
        "interrupted_card": card_evidence(interrupted_card),
        "failed_run": failed_run,
    });
    Ok(with_evidence(request, evidence))
}

/// The interruption a step input names, when it names one.
fn interruption_id_of(input: &Value) -> Option<Uuid> {
    input
        .get("interruption_id")
        .and_then(Value::as_str)
        .and_then(|text| Uuid::parse_str(text).ok())
}

/// One card as the judge reads it: identity and content, never the lifecycle stamps.
fn card_evidence(card: Option<store::card::CardRecord>) -> Value {
    match card {
        Some(record) => json!({
            "id": record.card.id,
            "name": record.name,
            "description": record.description,
            "card_type_code": record.card_type_code,
        }),
        None => Value::Null,
    }
}

/// Merge the Request and the evidence into one case-input object.
///
/// A Request is always an object (or `null` for a synthetic step); a non-object request keeps the
/// evidence under its own key rather than dropping either half.
fn with_evidence(request: Value, evidence: Value) -> Value {
    let mut merged = match request {
        Value::Object(object) => object,
        other => return json!({"request": other, "triage_evidence": evidence}),
    };
    if let Value::Object(evidence) = evidence {
        merged.extend(evidence);
    }
    Value::Object(merged)
}

/// Resolve the router-judge plan for a router-inspected step (conveyor#3769 P2/P4/P9).
///
/// The opt-in is the tenant's own settings document (`tenant.settings -> judge_router`),
/// default off. Malformed settings, no usable `llm_medium` registration, or a model_ref that
/// does not resolve inside this tenant's registration all fall back to the existing Laya judge
/// unchanged.
async fn router_plan(
    pool: &PgPool,
    tenant: TenantId,
    inspection_model_ref: &str,
) -> Result<RouterPlan, StepFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let tenant_row = store::actions::tenant_get(&mut tx, tenant)
        .await
        .map_err(database)?;
    tx.commit().await.map_err(database)?;
    let settings = tenant_row.map(|row| row.settings).unwrap_or(Value::Null);
    let (settings_model_ref, deadline_ms) = match judge::parse_router_settings(&settings) {
        judge::RouterSettings::Off => {
            return Ok(RouterPlan::Fallback(
                "judge_router is not enabled for this tenant".to_owned(),
            ));
        }
        judge::RouterSettings::Malformed(reason) => {
            return Ok(RouterPlan::Fallback(format!(
                "judge_router settings are malformed: {reason}"
            )));
        }
        judge::RouterSettings::Enabled {
            model_ref,
            deadline_ms,
        } => (model_ref, deadline_ms),
    };
    let registration = match crate::service_endpoint::registry::load_for_tenant(
        pool,
        tenant,
        "llm_medium",
    )
    .await
    {
        Ok(Some(row)) => row,
        Ok(None) => {
            return Ok(RouterPlan::Fallback(
                "the tenant has no llm_medium registration".to_owned(),
            ));
        }
        Err(error) => return Err(database(error)),
    };
    let usable = registration
        .destination_url
        .as_deref()
        .is_some_and(|url| !url.trim().is_empty())
        && registration
            .api_format
            .as_deref()
            .is_some_and(|format| !format.trim().is_empty());
    if !usable {
        return Ok(RouterPlan::Fallback(
            "the tenant llm_medium registration is not usable".to_owned(),
        ));
    }
    let requested = settings_model_ref
        .as_deref()
        .unwrap_or(inspection_model_ref);
    let model_ref = match judge::resolve_router_model(requested, registration.model.as_deref()) {
        Ok(model) => model,
        Err(reason) => return Ok(RouterPlan::Fallback(reason)),
    };
    Ok(RouterPlan::Router {
        model_ref,
        deadline_ms,
        registered_model: registration.model,
    })
}

/// The effective subject model of one step (conveyor#3769 P3/P8): an explicit `model` or
/// `model_ref` in the step input, or — for a step that itself calls the tenant's model — the
/// model the tenant's `llm_medium` registration serves.
fn effective_subject_model(
    row: &RunStepRecord,
    action: &str,
    registered_model: Option<&str>,
) -> Option<String> {
    for key in ["model", "model_ref"] {
        if let Some(model) = row
            .input
            .get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|model| !model.is_empty())
        {
            return Some(model.to_owned());
        }
    }
    if matches!(
        action,
        "completions.create" | "inference.chat" | "agent.run"
    ) && let Some(model) = registered_model
        .map(str::trim)
        .filter(|model| !model.is_empty())
    {
        return Some(model.to_owned());
    }
    None
}

/// Refuse a router judge that is the subject model, 422 `judge_is_subject`, before any token is
/// spent (conveyor#3769 P3/P8).
#[allow(clippy::too_many_arguments)]
async fn refuse_judge_subject(
    pool: &PgPool,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    next_position: Option<i32>,
    error: crate::invoke::ActionError,
    subject_model: &str,
    judge_model: &str,
) -> Result<(), StepFailure> {
    let document = json!({
        "decision": "refused",
        "status": error.status,
        "code": error.code,
        "detail": error.detail,
        "judge_kind": "router",
        "judge_model": judge_model,
        "subject_model": subject_model,
    });
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    store::process_judge::set_verdict_tx(&mut tx, tenant, row.id, &document)
        .await
        .map_err(database)?;
    Box::pin(record_and_chain(
        &mut tx,
        tenant,
        context,
        step,
        row,
        Outcome::failed(format!("{} {}: {}", error.status, error.code, error.detail)),
        next_position,
    ))
    .await?;
    tx.commit().await.map_err(database)?;
    Ok(())
}

/// Build the licence-sync client for the router-judge token re-mint, mirroring the strata
/// bundle-token client (optional service-account credentials).
fn remint_licence_client(base: &str) -> Result<conveyor_auth::LicenceSyncClient, String> {
    let id = std::env::var("BUNDLE_MINTER_CLIENT_ID")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let secret = std::env::var("BUNDLE_MINTER_CLIENT_SECRET")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let token_url = std::env::var("SERVICE_TOKEN_URL")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    match (id, secret, token_url) {
        (None, None, None) => conveyor_auth::LicenceSyncClient::new(base)
            .map_err(|error| format!("building the licences client failed: {error}")),
        (Some(id), Some(secret), Some(token_url)) => {
            let credentials = conveyor_auth::ClientCredentials::new(&token_url, &id, &secret)
                .map_err(|error| format!("bundle minter credentials are unusable: {error}"))?;
            conveyor_auth::LicenceSyncClient::with_credentials(base, credentials)
                .map_err(|error| format!("building the licences client failed: {error}"))
        }
        _ => Err("bundle minter credential is incomplete".to_owned()),
    }
}

/// Re-mint the tenant's inference token after a 401 — at most once, and only when the sealed
/// envelope is `licences`-sourced (conveyor#3769 P4/P9). Returns the reason on refusal.
async fn remint_inference_token(pool: &PgPool, tenant: TenantId) -> Result<(), String> {
    const SECRET: &str = "llm_medium.token";
    const LICENCE_APP: &str = "inference-router";
    const TTL_MINUTES: u32 = 60;
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| format!("database: {error}"))?;
    let opened = store::secret::open_named_tx(&mut tx, tenant, SECRET).await;
    let bytes = match opened {
        Ok(bytes) => bytes,
        Err(error) => {
            let _ = tx.rollback().await;
            return Err(format!("opening the inference token failed: {error}"));
        }
    };
    let source =
        crate::invoke::bearer_and_source_from_secret(bytes).and_then(|(_token, source)| source);
    if source.as_deref() != Some("licences") {
        let _ = tx.rollback().await;
        return Err("the inference token is not licence-sourced; not re-minting".to_owned());
    }
    let base = std::env::var("LICENCES_BASE_URL")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "LICENCES_BASE_URL is not configured".to_owned())?;
    let client = remint_licence_client(&base)?;
    let minted = client
        .mint_bundle_token(tenant, LICENCE_APP, TTL_MINUTES)
        .await
        .map_err(|error| format!("the licence bundle-token mint failed: {error}"))?;
    let token = minted.token.trim().to_owned();
    if token.is_empty() {
        let _ = tx.rollback().await;
        return Err("the licences mint returned an empty token".to_owned());
    }
    let envelope = json!({
        "token": token,
        "expires_at": minted.expires_at,
        "source": "licences",
    });
    let bytes = serde_json::to_vec(&envelope).map_err(|error| error.to_string())?;
    store::secret::delete_named_tx(&mut tx, tenant, SECRET)
        .await
        .map_err(|error| format!("deleting the stale inference token: {error}"))?;
    store::secret::create_secret_tx(&mut tx, tenant, SECRET, &bytes, "tenant")
        .await
        .map_err(|error| format!("sealing the re-minted inference token: {error}"))?;
    tx.commit()
        .await
        .map_err(|error| format!("committing the re-minted token: {error}"))?;
    Ok(())
}

/// Ask the tenant's inference-router model to judge one output through `completions.create`
/// (conveyor#3769 P1/P4/P9/P10).
///
/// Temperature 0, JSON-object response, a deadline strictly below `completions.create`'s bound,
/// transient 5xx/timeout retry bounded by the remaining deadline, at most one 401 re-mint for a
/// licence-sourced credential, and non-retryable 429/quota refusals. A failure is always an
/// outage-shaped wait, never a rejection.
#[allow(clippy::too_many_arguments)]
async fn router_verdict(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    process: &ProcessRecord,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    output: &Value,
    acceptance_criteria: &Value,
    judge_model: &str,
    threshold: Option<f64>,
    deadline_ms: u32,
) -> Result<JudgeCall, StepFailure> {
    let facts = conveyor_domain::prompt::StepFacts {
        position: row.position,
        attempt: row.attempt,
        action: row.action.clone(),
        node_id: None,
        on_result: Some(step.on_result.clone()),
        action_text: step.action_text.clone(),
        input: Some(row.input.clone()),
        outputs: step.outputs.clone(),
        gate: step.gate_kind.clone(),
    };
    let request_document = facts.request().unwrap_or(Value::Null);
    let case_input =
        judge_case_input(pool, tenant, request_document, &row.input, row.run_id).await?;
    let request_body =
        judge::router_request(judge_model, output, acceptance_criteria, Some(&case_input));
    let prompt_sha = conveyor_domain::compare::content_hash(&request_body["messages"]);
    let request_sha = conveyor_domain::compare::content_hash(&request_body);
    let request_hash = store::idempotency::request_hash(&request_body);
    let deadline =
        tokio::time::Instant::now() + std::time::Duration::from_millis(u64::from(deadline_ms));
    let mut attempt = 1_u32;
    let mut remint_used = false;
    loop {
        if deadline
            .saturating_duration_since(tokio::time::Instant::now())
            .is_zero()
        {
            return Ok(JudgeCall::Unavailable(
                "the router judge deadline expired before a verdict".to_owned(),
            ));
        }
        let request = InvokeRequest {
            credential_alias: None,
            action: "completions.create".to_owned(),
            input: request_body.clone(),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: process.owner_user_id.unwrap_or(Uuid::nil()),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!(
                "process.step.judge:{}:{}:{}:router:{}",
                row.run_id, row.position, row.attempt, attempt
            )),
            trace_id: Some(format!("run:{}", row.run_id)),
            depth: 1,
            app_key: app_key.to_owned(),
            usage: Some(UsageContext {
                caller_kind: conveyor_domain::inference::CallerKind::ProcessStep,
                run_id: Some(row.run_id),
                run_step_id: Some(row.id),
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: Some("process_judge_router@1".to_owned()),
                prompt_version: Some("1".to_owned()),
                prompt_sha256: Some(prompt_sha.clone()),
                call_role: Some("judge".to_owned()),
                correlation_id: Some(format!("run:{}", row.run_id)),
                benchmark_case_id: None,
            }),
        };
        let result =
            tokio::time::timeout_at(deadline, invoke(pool, registry(), tenant, request)).await;
        match result {
            Err(_) => {
                return Ok(JudgeCall::Unavailable(
                    "the router judge deadline expired before a verdict".to_owned(),
                ));
            }
            Ok(Ok(outcome)) => {
                let answer = outcome.body.get("output").unwrap_or(&outcome.body);
                match judge::parse_router_verdict(answer, threshold) {
                    Ok(verdict) => {
                        return Ok(JudgeCall::Verdict {
                            verdict,
                            evidence: Box::new(DecisionEvidence {
                                laya_invocation_id: outcome.invocation_id,
                                laya_request_hash: Some(request_hash.clone()),
                                request_sha: Some(request_sha.clone()),
                                laya_response_hash: Some(conveyor_domain::compare::content_hash(
                                    answer,
                                )),
                                judge_kind: Some("router"),
                                model_ref: Some(judge_model.to_owned()),
                                prompt_sha: Some(prompt_sha.clone()),
                                usage: answer.get("usage").cloned(),
                                ..DecisionEvidence::default()
                            }),
                        });
                    }
                    Err(error) => {
                        tracing::warn!(
                            run = %row.run_id,
                            position = row.position,
                            attempt = row.attempt,
                            %error,
                            "the router judge answered without a readable verdict"
                        );
                        return Ok(JudgeCall::Unavailable(error.to_string()));
                    }
                }
            }
            Ok(Err(error)) => {
                let detail = format!("{}: {}", error.code, error.detail);
                // 429/quota refusals are non-retryable typed refusals (conveyor#3769 P9).
                if matches!(
                    error.code,
                    "action-upstream-throttled" | "usage_quota_exceeded"
                ) {
                    tracing::warn!(
                        run = %row.run_id,
                        position = row.position,
                        attempt = row.attempt,
                        code = error.code,
                        "the router judge refused quota/throttle"
                    );
                    return Ok(JudgeCall::Unavailable(format!(
                        "router_judge_quota: {detail}"
                    )));
                }
                // A 401 re-mints at most once, and only for a licence-sourced credential.
                let unauthorized = matches!(
                    error.code,
                    "action-upstream-unauthenticated" | "action-licence-refused"
                );
                if unauthorized && error.detail.contains("401") {
                    if !remint_used && remint_inference_token(pool, tenant).await.is_ok() {
                        remint_used = true;
                        tracing::info!(
                            run = %row.run_id,
                            position = row.position,
                            "re-minted the inference token after a 401; retrying the router judge"
                        );
                        continue;
                    }
                    return Ok(JudgeCall::Unavailable(format!(
                        "router_judge_unauthorized: {detail}"
                    )));
                }
                // Transient 5xx/timeout/unreachable: retry bounded by the remaining deadline.
                let transient = matches!(
                    error.code,
                    "action-upstream-failed" | "action-timeout" | "action-upstream-unreachable"
                );
                if transient && attempt < judge::ROUTER_JUDGE_MAX_ATTEMPTS {
                    let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
                    if let Some(wait) = judge::router_retry_delay(attempt, remaining) {
                        tokio::time::sleep(wait).await;
                        attempt += 1;
                        continue;
                    }
                }
                tracing::warn!(
                    run = %row.run_id,
                    position = row.position,
                    attempt = row.attempt,
                    code = error.code,
                    "the router judge could not decide"
                );
                return Ok(JudgeCall::Unavailable(detail));
            }
        }
    }
}

/// Ask laya to judge one output through the registered `laya.judge` action.
#[allow(clippy::too_many_arguments)]
async fn laya_verdict(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    process: &ProcessRecord,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    output: &Value,
    acceptance_criteria: &Value,
    threshold: Option<f64>,
) -> Result<JudgeCall, StepFailure> {
    // The judge sees the Request document the prompt rendered (S21 step 8, CONTRACT §26) — the
    // resolved input, the declared outputs, the action text and the gate — plus the coach triage
    // the step committed (#1613). The triage lives in `coach_interruption`, never in the step
    // output, so it is loaded and merged into the case input; `StepFacts::request` itself is
    // unchanged, so L1 and L2 still read one Request.
    let facts = conveyor_domain::prompt::StepFacts {
        position: row.position,
        attempt: row.attempt,
        action: row.action.clone(),
        node_id: None,
        on_result: Some(step.on_result.clone()),
        action_text: step.action_text.clone(),
        input: Some(row.input.clone()),
        outputs: step.outputs.clone(),
        gate: step.gate_kind.clone(),
    };
    let request_document = facts.request().unwrap_or(Value::Null);
    let case_input =
        judge_case_input(pool, tenant, request_document, &row.input, row.run_id).await?;
    let request_body = judge::request(None, output, acceptance_criteria, Some(&case_input));
    let request = InvokeRequest {
        credential_alias: None,
        action: "laya.judge".to_owned(),
        input: request_body.clone(),
        precondition: None,
        // No `Idempotency-Key`. A failed call keeps its claim live for the TTL, which would turn
        // an outage into a `409` that cannot clear; and the call decides nothing and changes
        // nothing of ours, so asking again is the honest retry.
        idempotency_key: None,
        approval_id: None,
        actor_id: process.owner_user_id.unwrap_or(Uuid::nil()),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!(
            "process.step.judge:{}:{}:{}",
            row.run_id, row.position, row.attempt
        )),
        trace_id: Some(format!("run:{}", row.run_id)),
        depth: 1,
        app_key: app_key.to_owned(),
        usage: None,
    };
    match invoke(pool, registry(), tenant, request).await {
        Ok(outcome) => {
            // `invoke` answers the invocation envelope (`{output, request_id, duration_ms}`);
            // laya's answer document is its `output`. Parsing the envelope would find no
            // `answers` and turn every judge call into a silent, permanent park.
            let answer = outcome.body.get("output").unwrap_or(&outcome.body);
            match judge::parse_verdict(answer, threshold) {
                Ok(mut verdict) => {
                    if !verdict.accepted {
                        verdict.reason = judge::refusal_reason(&verdict, acceptance_criteria);
                    }
                    Ok(JudgeCall::Verdict {
                        verdict,
                        evidence: Box::new(DecisionEvidence {
                            laya_invocation_id: outcome.invocation_id,
                            // The invocation's own canonical request hash (0086's shape); the
                            // response hash is the sha256 of laya's answer document.
                            laya_request_hash: Some(store::idempotency::request_hash(
                                &request_body,
                            )),
                            request_sha: Some(conveyor_domain::compare::content_hash(
                                &request_body,
                            )),
                            laya_response_hash: Some(conveyor_domain::compare::content_hash(
                                answer,
                            )),
                            ..DecisionEvidence::default()
                        }),
                    })
                }
                // The judge answered, but not in a shape that carries a verdict. A garbled answer
                // is evidence of nothing: the step waits.
                Err(error) => {
                    tracing::warn!(
                        run = %row.run_id,
                        position = row.position,
                        attempt = row.attempt,
                        %error,
                        "the laya judge answered without a readable verdict"
                    );
                    Ok(JudgeCall::Unavailable(error.to_string()))
                }
            }
        }
        // A 5xx, a timeout, an unconfigured service or a missing `decision_model.token`: the judge is
        // unavailable. It is an outage, never a rejection (D28).
        Err(error) => {
            tracing::warn!(
                run = %row.run_id,
                position = row.position,
                attempt = row.attempt,
                code = error.code,
                "the laya judge could not decide"
            );
            Ok(JudgeCall::Unavailable(format!(
                "{}: {}",
                error.code, error.detail
            )))
        }
    }
}

/// The action judge (§B08.8): invoke the named registry action with the step output and read
/// its verdict.
///
/// The action answers `{"accepted": bool, "detail": …}`. A non-2xx, or an answer without an
/// `accepted` boolean, is an **outage**: the step parks and waits. It is never a silent reject,
/// for the same reason the laya judge's failure is not one.
async fn action_verdict(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    process: &ProcessRecord,
    row: &RunStepRecord,
    action: &str,
    output: &Value,
) -> Result<JudgeCall, StepFailure> {
    let request = InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input: output.clone(),
        precondition: None,
        // No `Idempotency-Key`, for the same reason `laya.judge` carries none: a failed call
        // would keep its claim live for the TTL and turn an outage into a `409` that cannot
        // clear. The judge decides nothing of ours, so asking again is the honest retry.
        idempotency_key: None,
        approval_id: None,
        actor_id: process.owner_user_id.unwrap_or(Uuid::nil()),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!(
            "process.step.judge:{}:{}:{}:{action}",
            row.run_id, row.position, row.attempt
        )),
        trace_id: Some(format!("run:{}", row.run_id)),
        depth: 1,
        app_key: app_key.to_owned(),
        usage: None,
    };
    match invoke(pool, registry(), tenant, request).await {
        Ok(outcome) => {
            // `invoke` answers the invocation envelope (`{output, request_id, duration_ms}`);
            // the judge's answer document is its `output`.
            let answer = outcome.body.get("output").unwrap_or(&outcome.body);
            match judge::action_verdict(answer) {
                Ok(verdict) => Ok(JudgeCall::Verdict {
                    verdict,
                    evidence: Box::new(DecisionEvidence::default()),
                }),
                Err(_) => Ok(JudgeCall::Unavailable(format!(
                    "the action judge {action} answered without an `accepted` verdict"
                ))),
            }
        }
        Err(error) => {
            tracing::warn!(
                run = %row.run_id,
                position = row.position,
                attempt = row.attempt,
                action,
                code = error.code,
                "the action judge could not decide"
            );
            Ok(JudgeCall::Unavailable(format!(
                "{}: {}",
                error.code, error.detail
            )))
        }
    }
}

/// The verdict of an eval inspection: re-read a parked grade, or create the one-shot grade.
async fn eval_verdict(
    pool: &PgPool,
    tenant: TenantId,
    row: &RunStepRecord,
    output: &Value,
    eval_id: Uuid,
    threshold: f64,
) -> Result<EvalJudge, StepFailure> {
    // A parked attempt re-reads its grade; it never creates a second one for the same output.
    if let Some(grade_id) = stored_grade_id(row.judge.as_ref()) {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
        let grade = store::eval::get_grade_tx(&mut tx, tenant, grade_id)
            .await
            .map_err(database)?;
        tx.commit().await.map_err(database)?;
        let Some(grade) = grade else {
            // The grade row is the record; without it there is nothing left to wait for. The
            // park still names it, so a re-entry cannot mistake "gone" for "not created yet" and
            // write a second grade for the same output.
            return Ok(EvalJudge::Unavailable {
                grade_id: Some(grade_id),
                detail: format!("eval grade {grade_id} no longer exists"),
            });
        };
        let score = grade.score.and_then(|score| score.to_f64());
        let threshold = grade.threshold.to_f64().unwrap_or(threshold);
        let status = grade.status.clone();
        return Ok(match status.as_str() {
            "pending" => EvalJudge::Pending(grade_id),
            "accepted" | "rejected" => EvalJudge::Verdict {
                verdict: judge::Verdict {
                    accepted: status == "accepted",
                    score,
                    reason: grade.reason.unwrap_or_default(),
                    raw: json!({
                        "grade_id": grade_id,
                        "status": status,
                        "score": score,
                        "threshold": threshold,
                    }),
                },
                evidence: Box::new(DecisionEvidence {
                    eval_version_id: Some(grade.version_id),
                    ..DecisionEvidence::default()
                }),
            },
            // A grader failure was never a verdict on the output (eval_grade's own rule): the
            // step waits for a judge that can decide — on the grade it already owns, never a
            // fresh one.
            _ => EvalJudge::Unavailable {
                grade_id: Some(grade_id),
                detail: grade
                    .error
                    .unwrap_or_else(|| format!("the eval grade ended {status}")),
            },
        });
    }

    let Ok(threshold) = Decimal::try_from(threshold) else {
        return Ok(EvalJudge::Unavailable {
            grade_id: None,
            detail: "the SOP's eval threshold is not a number between 0 and 1".to_owned(),
        });
    };
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    let eval = match store::eval::get_eval_tx(&mut tx, tenant, eval_id).await {
        Ok(eval) => eval,
        // The SOP pins an eval that does not exist in this tenant: the judge cannot decide.
        Err(store::eval::EvalStoreError::NotFound { .. }) => {
            let _ = tx.rollback().await;
            return Ok(EvalJudge::Unavailable {
                grade_id: None,
                detail: format!("the eval {eval_id} this SOP pins does not exist"),
            });
        }
        Err(error) => return Err(database(error)),
    };
    let Some(version_id) = eval.current_version_id else {
        let _ = tx.rollback().await;
        return Ok(EvalJudge::Unavailable {
            grade_id: None,
            detail: format!("the eval {eval_id} has no version to grade against"),
        });
    };
    let output_hash = conveyor_domain::compare::content_hash(output);
    let grade_id = store::eval::insert_pending_tx(
        &mut tx,
        tenant,
        &store::eval::NewEvalGrade {
            eval_id,
            version_id,
            output_hash: &output_hash,
            threshold,
        },
    )
    .await
    .map_err(database)?;
    // The grade row and the job that settles it commit together: a grade with no job would stay
    // `pending` forever, and a job whose row rolled back would grade nothing.
    store::jobs::enqueue_tx(
        &mut tx,
        tenant,
        crate::eval::GRADE_JOB_KIND,
        &grade_id.to_string(),
        json!({
            "grade_id": grade_id,
            "output": output,
            "case_input": row.input,
            "expected": Value::Null,
            "threshold": threshold.to_f64().unwrap_or_default(),
        }),
        None,
        conveyor_domain::eval::RetryPolicy::default().max_attempts as i32,
    )
    .await
    .map_err(database)?;
    // ⛔ The grade row, its `eval.grade` job, the park document and the park job commit
    // TOGETHER. Splitting them would let a transient database failure re-enter the attempt with
    // no stored `grade_id`, invoke the action again and create a SECOND grade — a second grading
    // model call for one output.
    let parks = stored_parks(row.judge.as_ref()) + 1;
    let run_after: DateTime<Utc> =
        Utc::now() + chrono::Duration::seconds(park_backoff_seconds(parks));
    store::process_judge::record_output_tx(
        &mut tx,
        tenant,
        row.id,
        output,
        &json!({"decision": "pending", "grade_id": grade_id, "parks": parks}),
    )
    .await
    .map_err(database)?;
    store::process_judge::enqueue_judge_park_tx(
        &mut tx,
        tenant,
        row.run_id,
        row.position,
        row.attempt,
        store::process_judge::JUDGE_GRADE_TAG,
        parks,
        Some(run_after),
    )
    .await
    .map_err(database)?;
    tx.commit().await.map_err(database)?;
    Ok(EvalJudge::Parked)
}

/// The names of the SOP's acceptance criteria, as the judge document records them.
///
/// The criteria are stored as JSON on the SOP (`{name, text}` entries); the verdict keeps the
/// NAMES — what was judged against — while the text stays on the published SOP, which a run pins
/// by `procedure_id`. A malformed entry contributes nothing rather than failing a settled step.
fn criteria_names(criteria: &Value) -> Vec<String> {
    criteria
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|item| match item {
                    // The catalogue writes `{name, text}`; a caller may write the bare text.
                    Value::String(text) => Some(text.clone()),
                    other => other.get("name").and_then(Value::as_str).map(str::to_owned),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Render an action refusal for a step's run error, including `errors[]` field detail.
///
/// The generic `action-invalid-input` detail ("the input does not match the action schema") hides
/// the member that failed. A step records each `FieldError`'s field, code and detail so the run
/// diagnostic names e.g. `manifest.title: title_colon_suffix`; a refusal with no `errors[]` keeps
/// the existing `code: detail` text unchanged.
fn action_error_message(error: &ActionError) -> String {
    let mut message = format!("{}: {}", error.code, error.detail);
    if !error.errors.is_empty() {
        let fields = error
            .errors
            .iter()
            .map(|field| {
                if field.detail.trim().is_empty() {
                    format!("{}: {}", field.field, field.code)
                } else {
                    format!("{}: {} ({})", field.field, field.code, field.detail.trim())
                }
            })
            .collect::<Vec<_>>()
            .join("; ");
        message.push_str(&format!(" [{fields}]"));
    }
    message
}

/// A judge call's wall-clock latency, clamped to the column's `int`.
fn elapsed_ms(started: std::time::Instant) -> i32 {
    i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX)
}

/// The `decision` row a readable step verdict records (v1-p101-1).
///
/// One store, the same audit shape every ladder decision uses: the rung, the answer, the SOP
/// version and (for a laya judge) the recorded invocation behind it, the hash of the output it
/// judged, and the call's latency. The row is written in the transaction that writes
/// `run_step.judge`, so the two can never disagree.
fn new_step_decision(
    context: &RunContext,
    row: &RunStepRecord,
    output: &Value,
    verdict: &judge::Verdict,
    decided: &StepDecision,
) -> store::ladder::NewDecision {
    // Mask the volatile ids (UUIDs, timestamps) before hashing, the same rule the workflow and
    // process traces use, so an identical replay's verdict hash compares equal.
    let input_hash =
        conveyor_domain::compare::content_hash(&conveyor_workflow::trace::mask_value(output));
    let mut meta = json!({
        "judge": decided.judge,
        "sop_version": decided.sop_version,
        "run_position": row.position,
        "run_attempt": row.attempt,
        "output_hash": input_hash,
        "score": verdict.score,
        "reason": verdict.reason,
    });
    if let Some(eval_id) = decided.eval_id {
        meta["eval_id"] = json!(eval_id);
    }
    if let Some(version_id) = decided.evidence.eval_version_id {
        meta["eval_version_id"] = json!(version_id);
    }
    if let Some(kind) = decided.evidence.judge_kind {
        meta["judge_kind"] = json!(kind);
    }
    if let Some(model_ref) = &decided.evidence.model_ref {
        meta["model_ref"] = json!(model_ref);
    }
    if let Some(sha) = &decided.evidence.prompt_sha {
        meta["prompt_sha"] = json!(sha);
    }
    if let Some(usage) = &decided.evidence.usage {
        meta["usage"] = usage.clone();
    }
    if let Some(grade_id) = verdict.raw.get("grade_id") {
        meta["grade_id"] = grade_id.clone();
    }
    store::ladder::NewDecision {
        kind: "process.step.judge".to_owned(),
        rung: decided.rung,
        project_id: Some(context.project_id),
        card_id: context.card_id,
        question: format!(
            "Does step {} (attempt {}) meet its SOP's acceptance criteria?",
            row.position, row.attempt
        ),
        answer: if verdict.accepted { "accept" } else { "reject" }.to_owned(),
        option_set_id: None,
        option_set_version: None,
        option_set_hash: None,
        option_refinement_hashes: Vec::new(),
        probabilities: json!({}),
        // A judge score outside [0, 1] is not a confidence; the row records it in `meta` only.
        confidence: verdict.score.filter(|score| (0.0..=1.0).contains(score)),
        input_hash: Some(input_hash),
        policy_id: None,
        policy_version: Some(decided.sop_version),
        policy_refinement_id: None,
        refinement_version: None,
        laya_config_id: None,
        laya_config_version: None,
        laya_invocation_id: decided.evidence.laya_invocation_id,
        laya_request_hash: decided.evidence.laya_request_hash.clone(),
        laya_response_hash: decided.evidence.laya_response_hash.clone(),
        actor_kind: "service".to_owned(),
        actor_id: None,
        approval_id: None,
        latency_ms: decided.evidence.latency_ms,
        outcome: if verdict.accepted {
            conveyor_domain::ladder::Outcome::Accepted
        } else {
            conveyor_domain::ladder::Outcome::Refused
        },
        decided_at: Some(Utc::now()),
        meta,
        options: Vec::new(),
    }
}

/// Record what a readable verdict decided: accept, or the reject ladder.
#[allow(clippy::too_many_arguments)]
async fn settle(
    pool: &PgPool,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    output: Value,
    verdict: judge::Verdict,
    criteria: &Value,
    max_rejects: u32,
    next_position: Option<i32>,
    decided: &StepDecision,
) -> Result<(), StepFailure> {
    // v1-p101-1: the verdict is a decision row too, written with the document below in the same
    // transaction — never a JSON-only fact on `run_step`. Built first, before the document takes
    // the raw answer.
    let decision = new_step_decision(context, row, &output, &verdict, decided);
    // S13 §5.5: the verdict records WHAT it judged against and the hash of the output it judged.
    // The hash is computed over the masked output — UUIDs, timestamps, `usage` and the
    // request/trace/idempotency keys masked by `workflow::trace::mask_value` — the same rule the
    // traces use, so an identical replay hashes equal. Without it "accepted" is an opinion with
    // no reproducible subject: the criteria could be edited afterwards and the output could not
    // be re-hashed from the run.
    let mut document = json!({
        "decision": if verdict.accepted { "accept" } else { "reject" },
        "score": verdict.score,
        "reason": verdict.reason,
        "criteria": criteria_names(criteria),
        "output_hash": conveyor_domain::compare::content_hash(
            &conveyor_workflow::trace::mask_value(&output),
        ),
        "raw": verdict.raw,
    });
    // conveyor#3769 P10: a hash-bound judge record pins the judge kind, model_ref, prompt sha,
    // invocation id and request/response sha plus usage attribution — never the raw prompt,
    // raw output or any bearer.
    if let Some(object) = document.as_object_mut() {
        if let Some(kind) = decided.evidence.judge_kind {
            object.insert("judge_kind".to_owned(), json!(kind));
        }
        if let Some(model_ref) = &decided.evidence.model_ref {
            object.insert("model_ref".to_owned(), json!(model_ref));
        }
        if let Some(sha) = &decided.evidence.prompt_sha {
            object.insert("prompt_sha".to_owned(), json!(sha));
        }
        if let Some(invocation) = decided.evidence.laya_invocation_id {
            object.insert("invocation_id".to_owned(), json!(invocation));
        }
        if let Some(sha) = decided
            .evidence
            .request_sha
            .as_ref()
            .or(decided.evidence.laya_request_hash.as_ref())
        {
            object.insert("request_sha".to_owned(), json!(sha));
        }
        if let Some(sha) = &decided.evidence.laya_response_hash {
            object.insert("response_sha".to_owned(), json!(sha));
        }
        if let Some(usage) = &decided.evidence.usage {
            object.insert("usage".to_owned(), usage.clone());
        }
    }
    if verdict.accepted {
        return record_success(
            pool,
            tenant,
            context,
            step,
            row,
            output,
            Some(&document),
            Some(&decision),
            next_position,
        )
        .await;
    }
    record_reject(
        pool,
        tenant,
        context,
        step,
        row,
        &output,
        &document,
        &decision,
        max_rejects,
    )
    .await
}

/// The tool calls this attempt of an agent step recorded (#4594, #4592).
///
/// A 5xx reruns the agent inside one attempt and the output lists the last pass only, so a write
/// in an earlier pass is read from the attempt's own records.
async fn this_attempts_calls(
    pool: &PgPool,
    tenant: TenantId,
    row: &RunStepRecord,
) -> Result<Vec<store::actions::AttemptToolCall>, StepFailure> {
    let mut tx = store::begin_scoped_read_only(pool, tenant)
        .await
        .map_err(database)?;
    let calls = store::actions::attempt_tool_calls(
        &mut tx,
        tenant,
        row.run_id,
        row.id,
        &store::process::process_step_idempotency_key(row.run_id, row.position, row.attempt),
    )
    .await
    .map_err(database)?;
    tx.commit().await.map_err(database)?;
    Ok(calls)
}

/// The checker's verdict on an agent step, which does not reject an attempt whose record says that
/// it may have written (#4594). [`judge::recorded_effect`] names the limit of that record.
async fn agent_checker_verdict(
    pool: &PgPool,
    tenant: TenantId,
    row: &RunStepRecord,
    rule: conveyor_domain::procedure::CheckerRule,
    output: &Value,
) -> Result<judge::Verdict, StepFailure> {
    let verdict = judge::agent_checker_verdict(rule, output);
    // An output the rule itself refuses stays refused, as for every other kind of step.
    if !verdict.accepted
        && judge::checker_verdict(rule, output).accepted
        && judge::attempt_wrote(&this_attempts_calls(pool, tenant, row).await?)
    {
        return Ok(judge::withheld_rejection(rule, &verdict.reason));
    }
    Ok(verdict)
}

/// Write the verdict and record the attempt as succeeded, in one transaction.
#[allow(clippy::too_many_arguments)]
async fn record_success(
    pool: &PgPool,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    output: Value,
    verdict: Option<&Value>,
    decision: Option<&store::ladder::NewDecision>,
    next_position: Option<i32>,
) -> Result<(), StepFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    if let Some(verdict) = verdict {
        store::process_judge::set_verdict_tx(&mut tx, tenant, row.id, verdict)
            .await
            .map_err(database)?;
    }
    if let Some(decision) = decision {
        store::process_judge::record_step_decision_tx(
            &mut tx, tenant, decision, row.run_id, row.id,
        )
        .await
        .map_err(database)?;
    }
    Box::pin(record_and_chain(
        &mut tx,
        tenant,
        context,
        step,
        row,
        Outcome::succeeded(output),
        next_position,
    ))
    .await?;
    tx.commit().await.map_err(database)?;
    Ok(())
}

/// Record a rejected attempt: an agent step reruns the same position with the reason; a
/// computed step's verdict is final (its action already applied its effect); otherwise the run fails.
///
/// The rerun budget is the SOP's `max_rejects`, not the step's `max_attempts`: a judge reject is
/// a refusal of the output, not a transient failure. An exhausted budget leaves the ordinary
/// `fail_run` path to fire `run.failed` and start the card's coach (D28).
#[allow(clippy::too_many_arguments)]
async fn record_reject(
    pool: &PgPool,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    output: &Value,
    verdict: &Value,
    decision: &store::ladder::NewDecision,
    max_rejects: u32,
) -> Result<(), StepFailure> {
    let reason = verdict
        .get("reason")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|reason| !reason.is_empty());
    let message = match reason {
        Some(reason) => format!("process.judge_rejected: {reason}"),
        None => "process.judge_rejected: the judge rejected the step output".to_owned(),
    };
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(database)?;
    store::process_judge::set_verdict_tx(&mut tx, tenant, row.id, verdict)
        .await
        .map_err(database)?;
    store::process_judge::record_step_decision_tx(&mut tx, tenant, decision, row.run_id, row.id)
        .await
        .map_err(database)?;
    // Counted after the verdict above, on this transaction's own connection, so the count
    // includes the reject being recorded now.
    let rejects =
        store::process_judge::count_judge_rejects_tx(&mut tx, tenant, row.run_id, row.position)
            .await
            .map_err(database)?;
    let Some(recorded) = store::process::record_run_step_tx(
        &mut tx,
        tenant,
        row.id,
        "failed",
        &row.input,
        output,
        Some(&message),
    )
    .await
    .map_err(database)?
    else {
        // A cancel or the reaper recorded this attempt first; its transaction owns the chain.
        return Ok(());
    };
    emit_step_changed(
        &mut tx,
        tenant,
        context,
        recorded.position,
        recorded.attempt,
        &recorded.status,
    )
    .await?;
    if !run_is_running(&mut tx, tenant, context.id).await? {
        // Cancelled while the judge ran: the record is honest and stays, but the run owns its
        // terminal state and no rerun or block follows.
        tx.commit().await.map_err(database)?;
        return Ok(());
    }
    // A computed step's action has already applied its effect; the verdict is final (see
    // StepKind::reruns_on_judge_reject). The failed row above already names the judge's reason.
    let reruns = conveyor_domain::process::StepKind::parse(&step.kind)
        .map(conveyor_domain::process::StepKind::reruns_on_judge_reject)
        .unwrap_or(true);
    if !reruns {
        fail_run(&mut tx, tenant, context, step, &recorded).await?;
        tx.commit().await.map_err(database)?;
        return Ok(());
    }
    if (rejects.max(0) as u64) < u64::from(max_rejects) {
        // The budget is not spent: rerun the SAME position. The reason reaches the next attempt
        // through `carry_judge_reason`, so the rerun can see what was refused.
        let next = store::process::append_attempt_tx(&mut tx, tenant, recorded.id)
            .await
            .map_err(database)?;
        store::process::enqueue_process_step_tx(
            &mut tx,
            tenant,
            context.id,
            next.position,
            next.attempt,
        )
        .await
        .map_err(database)?;
        tx.commit().await.map_err(database)?;
        return Ok(());
    }
    // Out of budget: the card blocks and the coach takes over (D28).
    fail_run(&mut tx, tenant, context, step, &recorded).await?;
    tx.commit().await.map_err(database)?;
    Ok(())
}

/// Store the output and park the attempt, then queue the job that comes back to it.
///
/// The row is left `running` and the job carries its own dedupe slot: the attempt is neither
/// decided nor dropped, it is waiting, and the wait is bounded by the backoff rather than by a
/// lease.
async fn park_judge(
    pool: &PgPool,
    tenant: TenantId,
    row: &RunStepRecord,
    output: Value,
    mut document: Value,
    tag: &str,
) -> Result<(), StepFailure> {
    let parks = stored_parks(row.judge.as_ref()) + 1;
    if let Value::Object(doc) = &mut document {
        doc.insert("parks".to_owned(), json!(parks));
    }
    let run_after: DateTime<Utc> =
        Utc::now() + chrono::Duration::seconds(park_backoff_seconds(parks));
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
        tag,
        parks,
        Some(run_after),
    )
    .await
    .map_err(database)?;
    tx.commit().await.map_err(database)?;
    Ok(())
}

/// The reason a judge rejected the previous attempt, carried into the next attempt's input.
///
/// A rerun exists because the last output was refused; the reason is the only thing that tells it
/// what to change. It rides the input under `_judge_reason` and is absent everywhere else.
async fn carry_judge_reason(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    position: i32,
    attempt: i32,
    input: Value,
) -> Result<Value, StepFailure> {
    if attempt <= 1 {
        return Ok(input);
    }
    let Some(previous) =
        store::process::get_run_step_by_triple_tx(conn, tenant, context.id, position, attempt - 1)
            .await
            .map_err(database)?
    else {
        return Ok(input);
    };
    let Some(verdict) = previous
        .judge
        .as_ref()
        .filter(|doc| doc.get("decision").and_then(Value::as_str) == Some("reject"))
    else {
        return Ok(input);
    };
    let reason = verdict
        .get("reason")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let mut value = input;
    if let Value::Object(map) = &mut value {
        map.insert(
            judge::JUDGE_REASON.to_owned(),
            Value::String(reason.to_owned()),
        );
    }
    Ok(value)
}

/// What the step row records, and the `on_result` branch that follows it.
pub(crate) struct Outcome {
    /// `succeeded` or `failed`.
    status: &'static str,
    /// The action's output document (null for a failure).
    output: Value,
    /// The failure text, when there is one.
    error: Option<String>,
}

impl Outcome {
    fn succeeded(output: Value) -> Self {
        Self {
            status: "succeeded",
            output,
            error: None,
        }
    }

    pub(crate) fn failed(error: impl Into<String>) -> Self {
        Self {
            status: "failed",
            output: Value::Null,
            error: Some(error.into()),
        }
    }
}

/// Record the outcome, emit the transition, and move the run on — all on the caller's transaction.
pub(crate) async fn record_and_chain(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    row: &RunStepRecord,
    outcome: Outcome,
    next_position: Option<i32>,
) -> Result<(), StepFailure> {
    // `continue` is the schema's word for "record the failure, do not stop the run": the row's
    // status is `skipped` and the error text is kept, so the trace says both things at once.
    let status = if outcome.error.is_some() && step.on_result == "continue" {
        "skipped"
    } else {
        outcome.status
    };
    let Some(recorded) = store::process::record_run_step_tx(
        conn,
        tenant,
        row.id,
        status,
        &row.input,
        &outcome.output,
        outcome.error.as_deref(),
    )
    .await
    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
    else {
        // A cancel or the reaper recorded this step first; its transaction owns the chain.
        return Ok(());
    };
    // T16 P4.1: a succeeded step's effects apply and the fact state either side is recorded. A
    // failure or skip leaves the state untouched (and the row's state columns NULL — the trace
    // says "this step changed nothing" rather than inventing a state).
    if recorded.status == "succeeded" {
        record_pddl_state(conn, tenant, step, &recorded).await?;
    }
    emit_step_changed(
        conn,
        tenant,
        context,
        recorded.position,
        recorded.attempt,
        &recorded.status,
    )
    .await?;
    chain_after_record(conn, tenant, context, step, &recorded, next_position).await
}

/// Apply a succeeded step's PDDL effects and record the fact state either side of it (T16 P4.1).
///
/// A step that declares no PDDL (no action text, no preconditions, no effects) is not a PDDL step
/// and writes nothing — the columns stay NULL, which every reader treats as "no state change".
async fn record_pddl_state(
    conn: &mut PgConnection,
    tenant: TenantId,
    step: &ProcessStepRecord,
    recorded: &RunStepRecord,
) -> Result<(), StepFailure> {
    let effects = match conveyor_domain::pddl::parse_effects("pddl_effects", &step.pddl_effects) {
        Ok(effects) => effects,
        Err(error) => {
            return Err(StepFailure::permanent(format!(
                "pddl.invalid: {}",
                error.detail
            )));
        }
    };
    let declares_pddl = step
        .action_text
        .as_deref()
        .is_some_and(|text| !text.trim().is_empty())
        || !step.pddl_preconditions.is_null()
            && step
                .pddl_preconditions
                .as_array()
                .is_some_and(|items| !items.is_empty())
        || !effects.is_empty();
    if !declares_pddl {
        return Ok(());
    }
    let before =
        store::process::current_pddl_state_tx(conn, tenant, recorded.run_id, recorded.position)
            .await
            .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    let atoms = conveyor_domain::pddl::parse_state("pddl_state", &before)
        .map_err(|error| StepFailure::permanent(format!("pddl.invalid: {}", error.detail)))?;
    let after = conveyor_domain::pddl::apply_effects(&atoms, &effects);
    store::process::set_run_step_pddl_state_tx(
        conn,
        tenant,
        recorded.id,
        &before,
        &conveyor_domain::pddl::state_json(&after),
    )
    .await
    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// Continue from a recorded step: enqueue the next position, retry the attempt, or close the run.
///
/// The run-status guard is what stops a cancel that landed while the action was in flight from
/// being resurrected by the chain: the record is honest and stays, but the follow-on (a next job,
/// a retry, a transition) is suppressed. Runs whose chain the cancel already rewrote are untouched
/// because their rows are no longer `running`.
async fn chain_after_record(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    recorded: &RunStepRecord,
    next_position: Option<i32>,
) -> Result<(), StepFailure> {
    if !run_is_running(conn, tenant, context.id).await? {
        return Ok(());
    }
    match recorded.status.as_str() {
        "succeeded" | "skipped" => match routed_target(step, recorded.status.as_str()) {
            Err(message) => {
                // The step ran (or was skipped) but the process declares no honest successor:
                // fail the run with the refusal rather than invent a linear next position.
                fail_run_with(conn, tenant, context, "process_route_failed", &message).await
            }
            Ok(Some(RouteTarget::End(end))) => {
                finish_run_succeeded(conn, tenant, context, Some(&end)).await
            }
            Ok(Some(RouteTarget::Position(target))) => {
                let bound = step
                    .routing
                    .get("max_traversals")
                    .and_then(Value::as_i64)
                    .unwrap_or(i64::from(20));
                if i64::from(recorded.attempt) > bound {
                    let gateway = step.action_text.as_deref().unwrap_or("(unnamed)");
                    return fail_run_with(
                        conn,
                        tenant,
                        context,
                        "process_route_bound",
                        &format!(
                            "process.route_bound: gateway `{gateway}` exceeded max_traversals \
                             {bound} at position {}",
                            step.position
                        ),
                    )
                    .await;
                }
                route_to_position(conn, tenant, context, target).await
            }
            Ok(None) => match next_position {
                Some(next) => route_to_position(conn, tenant, context, next).await,
                None => finish_run_succeeded(conn, tenant, context, None).await,
            },
        },
        "failed" => {
            let cap = step.max_attempts.clamp(1, 10);
            if step.on_result == "retry" && recorded.attempt < cap {
                let next = store::process::append_attempt_tx(conn, tenant, recorded.id)
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                store::process::enqueue_process_step_tx(
                    conn,
                    tenant,
                    context.id,
                    next.position,
                    next.attempt,
                )
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                return Ok(());
            }
            fail_run(conn, tenant, context, step, recorded).await
        }
        other => Err(StepFailure::permanent(format!(
            "run_step {} recorded an unknown status {other:?}",
            recorded.id
        ))),
    }
}

/// A routed outcome's target (#1577).
enum RouteTarget {
    /// A frozen step position, forward or backward (a loop).
    Position(i32),
    /// A named end event: the run succeeds and records which end it reached.
    End(String),
}

/// The target the step's routing declares for the recorded status, or `None` for a step that
/// declares no routing (the linear next position applies).
fn routed_target(step: &ProcessStepRecord, status: &str) -> Result<Option<RouteTarget>, String> {
    let Some(routing) = step.routing.as_object() else {
        return Ok(None);
    };
    if routing.is_empty() {
        return Ok(None);
    }
    let decision = match status {
        "succeeded" => "approved",
        "skipped" => "rejected",
        _ => return Ok(None),
    };
    let outcomes = routing.get("outcomes").and_then(Value::as_object);
    let declared: Vec<&str> = outcomes
        .map(|map| map.keys().map(String::as_str).collect())
        .unwrap_or_default();
    let mut target = outcomes.and_then(|map| map.get(decision));
    if target.is_none()
        && let Some(default) = routing.get("default").and_then(Value::as_str)
    {
        target = outcomes.and_then(|map| map.get(default));
    }
    let gateway = step.action_text.as_deref().unwrap_or("(unnamed)");
    let Some(target) = target else {
        return Err(format!(
            "process.route_unknown: gateway `{gateway}` at position {} has no route for \
             \"{decision}\"; declared: {}",
            step.position,
            if declared.is_empty() {
                "(none)".to_owned()
            } else {
                declared.join(", ")
            }
        ));
    };
    if let Some(position) = target.get("position").and_then(Value::as_i64) {
        let position = i32::try_from(position).map_err(|_| {
            format!(
                "process.route_invalid: gateway `{gateway}` at position {} declares an \
                 out-of-range position",
                step.position
            )
        })?;
        return Ok(Some(RouteTarget::Position(position)));
    }
    if let Some(end) = target.get("end").and_then(Value::as_str) {
        return Ok(Some(RouteTarget::End(end.to_owned())));
    }
    Err(format!(
        "process.route_invalid: gateway `{gateway}` at position {} declares a target that is \
         neither a position nor an end",
        step.position
    ))
}

/// Enqueue a target position: attempt 1 when the run has never been there, the next attempt when
/// it has (a loop re-entry keeps the run/position identity).
async fn route_to_position(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    target: i32,
) -> Result<(), StepFailure> {
    let latest = store::process::latest_run_step_at_position_tx(conn, tenant, context.id, target)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    let (position, attempt) = match latest {
        // Every run materialises one queued row per step at attempt 1, so a target that has not
        // executed yet already has its row: enqueue that attempt rather than manufacturing a
        // second. Only a target whose latest row has a recorded outcome is a loop re-entry.
        Some(row) if row.status == "queued" || row.status == "running" => {
            (row.position, row.attempt)
        }
        Some(row) => {
            let next = store::process::append_attempt_tx(conn, tenant, row.id)
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
            (next.position, next.attempt)
        }
        None => (target, 1),
    };
    store::process::enqueue_process_step_tx(conn, tenant, context.id, position, attempt)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// True while the run is still `running`; a terminal or `waiting_approval` run means the chain
/// must not act (the state that owns the run wins).
async fn run_is_running(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<bool, StepFailure> {
    Ok(store::run::get_run_context_tx(conn, tenant, run_id)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
        .is_some_and(|context| context.status == RunStatus::Running))
}

/// The catalogue gate's quorum and expiry.
///
/// `pub(crate)` because S13's `workflow.node` opens a gate by the same catalogue rules (a workflow
/// gate must mean exactly what a process gate means), and duplicating the read would be a second
/// source of truth for `dual_control` and `expires_at`.
pub(crate) struct GateRequirements {
    /// The decisions the gate needs before it resolves.
    pub(crate) required_decisions: u16,
    /// When the gate expires, per the catalogue entry.
    pub(crate) expires_at: Option<chrono::DateTime<chrono::Utc>>,
}

/// Read `catalogue_entry(kind = 'gate').meta` for a step's gate code.
///
/// `dual_control` is the seed's only field today and means a two-person quorum; an explicit
/// `required_decisions` wins when present. A malformed `expires_at` is a refusal, not "no expiry":
/// a gate published to expire must not silently hold the card's live-run slot forever.
pub(crate) async fn gate_requirements(
    conn: &mut PgConnection,
    tenant: TenantId,
    gate_kind: &str,
) -> Result<GateRequirements, StepFailure> {
    let code = Code::parse(gate_kind).map_err(|error| {
        StepFailure::permanent(format!(
            "process.gate_invalid: {gate_kind:?} is not a catalogue code: {error}"
        ))
    })?;
    let entry = store::catalogue::get_catalogue_entry_tx(conn, tenant, CatalogueKind::Gate, &code)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
        .ok_or_else(|| {
            StepFailure::permanent(format!(
                "process.gate_unknown: {gate_kind:?} is not a gate in this tenant's catalogue"
            ))
        })?;
    let dual = entry
        .meta
        .get("dual_control")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let required_decisions = match entry.meta.get("required_decisions").and_then(Value::as_u64) {
        Some(value) => u16::try_from(value.clamp(1, 255)).unwrap_or(1),
        None if dual => 2,
        None => 1,
    };
    let expires_at = match entry.meta.get("expires_at").and_then(Value::as_str) {
        None => None,
        Some(raw) => Some(
            chrono::DateTime::parse_from_rfc3339(raw)
                .map_err(|error| {
                    StepFailure::permanent(format!(
                        "process.gate_invalid: gate {gate_kind:?} expires_at {raw:?}: {error}"
                    ))
                })?
                .with_timezone(&chrono::Utc),
        ),
    };
    Ok(GateRequirements {
        required_decisions,
        expires_at,
    })
}

/// Park a gated step until its approval resolves.
///
/// `Ok(false)` means an approved gate already exists for this exact attempt — the caller runs the
/// step. `Ok(true)` means the step is parked: the gate was opened here, or a concurrent worker
/// won the `uq_appr_pending` race, or the run had already left `running` (the cancel/expiry owns
/// it). `Err` is reserved for a catalogue/meta problem (permanent) or a database failure (retry).
#[allow(clippy::too_many_arguments)]
async fn ensure_gate_open(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    gate_kind: &str,
    position: i32,
    attempt: i32,
    requested_by: Option<Uuid>,
) -> Result<bool, StepFailure> {
    if store::approval::approved_process_gate_tx(conn, tenant, context.id, position, attempt)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
        .is_some()
    {
        return Ok(false);
    }
    let requirements = gate_requirements(conn, tenant, gate_kind).await?;
    let meta = json!({
        "position": position,
        "attempt": attempt,
        "process_step_id": step.id,
    });
    match store::approval::open_gate_with_meta_tx(
        conn,
        tenant,
        context.id,
        gate_kind,
        "process",
        requirements.required_decisions,
        requirements.expires_at,
        requested_by.filter(|id| *id != Uuid::nil()),
        meta,
    )
    .await
    {
        Ok(_) => {
            // conveyor#1453 P1: opening the gate moved the run to `waiting_approval`. Append the
            // tenant-wide presence pointer in this same transaction, as every other run
            // transition does, so the stream announces the parked run at the instant it parks.
            crate::control::presence::publish_from_event_tx(
                conn,
                tenant,
                context.id,
                "run.waiting_approval",
            )
            .await
            .map_err(|error| StepFailure::retryable(format!("presence: {error}")))?;
            Ok(true)
        }
        Err(store::ApprovalStoreError::Conflict) => Ok(true),
        Err(store::ApprovalStoreError::Run(
            RunStoreError::Illegal(_) | RunStoreError::RunAbandoned | RunStoreError::NotFound,
        )) => Ok(true),
        Err(store::ApprovalStoreError::Database(error)) => {
            Err(StepFailure::retryable(format!("database: {error}")))
        }
        Err(error) => Err(StepFailure::permanent(format!(
            "process.gate_invalid: {error}"
        ))),
    }
}

/// Resolve one decided or expired process gate, on the caller's transaction.
///
/// Called by `approvals.decide` (approved/rejected) and the `approval.expire` worker (expired).
/// `pending`/`voided` are no-ops: the first is a quorum still filling, the second is a cancel that
/// already owns the run. `approved` re-enqueues the SAME `(position, attempt)` under the same
/// dedupe key; `rejected`/`expired` applies the step's `on_result` through the ordinary chain, so
/// `fail`/`continue`/`retry` mean exactly what they mean everywhere else.
pub async fn resolve_gate(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<(), StepFailure> {
    resolve_gate_inner(conn, tenant, approval_id, false).await
}

/// Resolve a gate whose decision was `rework` (#2181 P1).
///
/// The step is recorded failed and re-runs through the retry chain whatever its `on_result`
/// says: the person asked for the work again, so a step declared `fail` or `continue` cannot
/// turn that into a closed or skipped run. `approvals.decide` refuses rework on every gate kind
/// but `process`, so no other caller reaches this.
pub async fn resolve_rework(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
) -> Result<(), StepFailure> {
    resolve_gate_inner(conn, tenant, approval_id, true).await
}

async fn resolve_gate_inner(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval_id: Uuid,
    rework: bool,
) -> Result<(), StepFailure> {
    let Some(gate) = store::approval::process_gate_tx(conn, tenant, approval_id)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
    else {
        return Ok(());
    };
    match gate.status.as_str() {
        "approved" => {
            let (Some(run_id), Some(position), Some(attempt)) =
                (gate.run_id, gate.position, gate.attempt)
            else {
                return Err(StepFailure::permanent(format!(
                    "process gate {approval_id} is malformed: run/position/attempt missing"
                )));
            };
            // `waiting_approval -> running`; a run that moved (cancelled, reaped) wins.
            match store::run::transition_run_tx(conn, tenant, run_id, RunStatus::Running).await {
                Ok(_) => {}
                Err(
                    RunStoreError::Illegal(_)
                    | RunStoreError::RunAbandoned
                    | RunStoreError::NotFound,
                ) => return Ok(()),
                Err(error) => {
                    return Err(StepFailure::retryable(format!("database: {error}")));
                }
            }
            // Same step job, own dedupe slot: the job that opened the gate may still be `running`
            // when an automated approval lands, and collapsing onto it would stall the run (see
            // `enqueue_process_gate_resume_tx`). The executor sees the approved gate and claims.
            store::process::enqueue_process_gate_resume_tx(conn, tenant, run_id, position, attempt)
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
            Ok(())
        }
        "rejected" | "expired" => {
            let (Some(run_id), Some(position), Some(attempt)) =
                (gate.run_id, gate.position, gate.attempt)
            else {
                return Err(StepFailure::permanent(format!(
                    "process gate {approval_id} is malformed: run/position/attempt missing"
                )));
            };
            let Some(context) = store::run::get_run_context_tx(conn, tenant, run_id)
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
            else {
                return Ok(());
            };
            let Some(process_id) = context.process_id else {
                return Ok(());
            };
            if store::process::get_process_tx(conn, tenant, process_id)
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
                .is_none()
            {
                return Err(StepFailure::permanent(format!(
                    "the process version {process_id} of run {run_id} no longer exists"
                )));
            }
            let steps = store::process::list_steps_tx(conn, tenant, process_id)
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
            let Some(step) = steps.iter().find(|step| step.position == position).cloned() else {
                return Err(StepFailure::permanent(format!(
                    "the frozen process has no step at position {position}"
                )));
            };
            let next_position = steps
                .iter()
                .filter(|candidate| candidate.position > position)
                .map(|candidate| candidate.position)
                .min();
            let Some(row) =
                store::process::get_run_step_by_triple_tx(conn, tenant, run_id, position, attempt)
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
            else {
                return Err(StepFailure::permanent(format!(
                    "run {run_id} has no run_step at position {position} attempt {attempt}"
                )));
            };
            // Back to `running` first: the domain has no `waiting_approval -> failed` edge, and
            // the chain (including `fail_run`) is written against a running run.
            match store::run::transition_run_tx(conn, tenant, run_id, RunStatus::Running).await {
                Ok(_) => {}
                Err(
                    RunStoreError::Illegal(_)
                    | RunStoreError::RunAbandoned
                    | RunStoreError::NotFound,
                ) => return Ok(()),
                Err(error) => {
                    return Err(StepFailure::retryable(format!("database: {error}")));
                }
            }
            // A rework re-runs the step: it is recorded failed (never skipped) and the retry is
            // forced below, so `on_result` cannot swallow the person's "do it again".
            let status = if step.on_result == "continue" && !rework {
                "skipped"
            } else {
                "failed"
            };
            let reason = if rework {
                format!(
                    "process.gate_rework: gate {} was sent back for rework",
                    gate.gate
                )
            } else if gate.status == "expired" {
                format!("process.gate_expired: gate {} expired", gate.gate)
            } else {
                format!("process.gate_rejected: gate {} was rejected", gate.gate)
            };
            let Some(recorded) = store::process::record_queued_run_step_tx(
                conn,
                tenant,
                row.id,
                status,
                Some(reason.as_str()),
            )
            .await
            .map_err(|error| StepFailure::retryable(format!("database: {error}")))?
            else {
                // Cancelled or reaped first; that transaction owns the chain.
                return Ok(());
            };
            emit_step_changed(
                conn,
                tenant,
                &context,
                recorded.position,
                recorded.attempt,
                &recorded.status,
            )
            .await?;
            // Forced retry (#2181 P1): the same append-and-enqueue the `on_result = retry` arm
            // performs, reached regardless of the step's own policy. At the attempt cap the
            // ordinary chain below runs and closes the run honestly.
            if rework {
                let cap = step.max_attempts.clamp(1, 10);
                if recorded.attempt < cap {
                    let next = store::process::append_attempt_tx(conn, tenant, recorded.id)
                        .await
                        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                    store::process::enqueue_process_step_tx(
                        conn,
                        tenant,
                        context.id,
                        next.position,
                        next.attempt,
                    )
                    .await
                    .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
                    return Ok(());
                }
            }
            chain_after_record(conn, tenant, &context, &step, &recorded, next_position).await
        }
        _ => Ok(()),
    }
}

/// `running → succeeded` and `run.succeeded`, or nothing when the run moved underneath.
async fn finish_run_succeeded(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    end: Option<&str>,
) -> Result<(), StepFailure> {
    match store::run::transition_run_tx(conn, tenant, context.id, RunStatus::Succeeded).await {
        Ok(run) => {
            // A routed end names which of the model's end events the run reached (#1577).
            let payload = match end {
                Some(end) => json!({
                    "run_id": run.id,
                    "outcome": "succeeded",
                    "attempt": run.attempt,
                    "end": end,
                }),
                None => json!({
                    "run_id": run.id,
                    "outcome": "succeeded",
                    "attempt": run.attempt,
                }),
            };
            emit_run_event(conn, tenant, context, "run.succeeded", payload).await
        }
        // Cancelled while the step ran: the cancel owns the terminal state and its event.
        Err(RunStoreError::Illegal(_) | RunStoreError::RunAbandoned | RunStoreError::NotFound) => {
            Ok(())
        }
        Err(error) => Err(StepFailure::retryable(format!("database: {error}"))),
    }
}

/// Fail the step's run: skip every remaining queued step, record the failure, emit both events.
async fn fail_run(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    step: &ProcessStepRecord,
    recorded: &RunStepRecord,
) -> Result<(), StepFailure> {
    let message = format!(
        "step {} ({}) failed{}",
        step.position,
        step.kind,
        recorded
            .error
            .as_deref()
            .map(|error| format!(": {error}"))
            .unwrap_or_default()
    );
    fail_run_with(conn, tenant, context, "process_step_failed", &message).await
}

/// Fail the run with a class and message: skip every queued step, record the failure and emit
/// both events. Shared by an ordinary step failure and the routed-gate refusals (#1577).
async fn fail_run_with(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    error_class: &str,
    message: &str,
) -> Result<(), StepFailure> {
    let skipped = store::process::skip_queued_run_steps_tx(conn, tenant, context.id)
        .await
        .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
    for row in &skipped {
        emit_step_changed(conn, tenant, context, row.position, row.attempt, "skipped").await?;
    }
    match store::run::fail_run_tx(conn, tenant, context.id, Some(error_class), Some(message)).await
    {
        Ok(Some(run)) => {
            emit_run_event(
                conn,
                tenant,
                context,
                "run.failed",
                json!({
                    "run_id": run.id,
                    "error_class": error_class,
                    "attempt": run.attempt,
                }),
            )
            .await?;
            // The old `err.card` error trigger: a failed run starts the card's recovery flow.
            store::run::enqueue_run_failed_trigger_tx(conn, tenant, run.id)
                .await
                .map_err(|error| StepFailure::retryable(format!("database: {error}")))?;
            // S7.2 (CD-6.1): an ask-linked run failed here still answers the asking conversation
            // with the caller's error class and message, in the same finish transaction.
            crate::executor::write_back_ask_failure_tx(
                &mut *conn,
                tenant,
                run.id,
                error_class,
                message,
            )
            .await
            .map_err(|failure| {
                if failure.retryable {
                    StepFailure::retryable(format!("ask write-back: {}", failure.detail))
                } else {
                    StepFailure::permanent(format!("ask write-back: {}", failure.detail))
                }
            })?;
            Ok(())
        }
        Ok(None) => Ok(()),
        Err(error) => Err(StepFailure::retryable(format!("database: {error}"))),
    }
}

/// One `run_step.changed`, on the run's topic.
async fn emit_step_changed(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    position: i32,
    attempt: i32,
    status: &str,
) -> Result<(), StepFailure> {
    emit_run_event(
        conn,
        tenant,
        context,
        "run_step.changed",
        json!({
            "run_id": context.id,
            "position": position,
            "attempt": attempt,
            "status": status,
        }),
    )
    .await
}

/// Append one run event in the caller's transaction.
async fn emit_run_event(
    conn: &mut PgConnection,
    tenant: TenantId,
    context: &RunContext,
    event_type: &str,
    payload: Value,
) -> Result<(), StepFailure> {
    store::outbox::append_occurrence(
        conn,
        tenant,
        &store::outbox::NewEvent {
            topic: format!("run:{}", context.id),
            event_type: event_type.to_owned(),
            aggregate_type: "run".to_owned(),
            aggregate_id: context.id,
            payload,
            correlation_id: context.correlation_id,
            causation_id: None,
        },
    )
    .await
    .map(|_| ())
    .map_err(|error| match error {
        store::outbox::OutboxError::Database(error) => {
            StepFailure::retryable(format!("database: {error}"))
        }
        other => StepFailure::permanent(format!("event: {other}")),
    })?;
    // D78 / conveyor#1259 P2: the tenant-wide presence pointer commits with the run event. A
    // `run_step.changed` is a no-op; the process loop's terminal transitions publish.
    crate::control::presence::publish_from_event_tx(conn, tenant, context.id, event_type)
        .await
        .map_err(|error| StepFailure::retryable(format!("presence: {error}")))
}

/// The step input for a `tools.call` step: the run and the step are execution facts, not template
/// variables. A template that names another run is refused rather than redirected (#556).
fn tools_call_input(
    action: &str,
    run_id: Uuid,
    run_step_id: Uuid,
    input: &Value,
) -> Result<Value, StepFailure> {
    if action != crate::tools::TOOLS_CALL {
        return Ok(input.clone());
    }
    let mut input = input.clone();
    let object = input
        .as_object_mut()
        .ok_or_else(|| StepFailure::permanent("tools.call input is not a JSON object"))?;
    if let Some(existing) = object.get("run_id") {
        let matches = existing
            .as_str()
            .and_then(|text| Uuid::parse_str(text).ok())
            == Some(run_id);
        if !matches {
            return Err(StepFailure::permanent(
                "the step input's run_id does not name this run",
            ));
        }
    }
    object.insert("run_id".to_owned(), json!(run_id));
    object.insert("step_id".to_owned(), json!(run_step_id));
    Ok(input)
}

#[cfg(test)]
mod tools_call_tests {
    use super::*;

    #[test]
    fn a_tools_call_step_gets_the_run_and_step_ids() {
        let run = Uuid::now_v7();
        let step = Uuid::now_v7();
        let input = tools_call_input(
            crate::tools::TOOLS_CALL,
            run,
            step,
            &json!({"tool": "fixtures.echo", "input": {"message": "hi"}}),
        )
        .expect("the input is an object");
        assert_eq!(input["run_id"], json!(run));
        assert_eq!(input["step_id"], json!(step));
        assert_eq!(input["tool"], "fixtures.echo");
    }

    #[test]
    fn another_action_is_untouched() {
        let input = json!({"message": "hi"});
        let out = tools_call_input("fixtures.echo", Uuid::now_v7(), Uuid::now_v7(), &input)
            .expect("untouched");
        assert_eq!(out, input);
    }

    #[test]
    fn a_template_cannot_redirect_the_run() {
        let run = Uuid::now_v7();
        let input = json!({
            "run_id": Uuid::now_v7().to_string(),
            "tool": "fixtures.echo",
            "input": {}
        });
        let error = tools_call_input(crate::tools::TOOLS_CALL, run, Uuid::now_v7(), &input)
            .expect_err("a conflicting run id is refused");
        assert!(
            error.message.contains("does not name this run"),
            "{error:?}"
        );
    }
}
