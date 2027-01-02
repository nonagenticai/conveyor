#![forbid(unsafe_code)]
//! The run-level executor runtime (SPEC_V2 §4.4/§4.5; S21 step 4, issue #581, ADR 0010).
//!
//! `run.execute` used to be a bare `queued → running` hook. It is now the one dispatch point.
//! A run's binding names its `executor_kind`; the T0 [`Registry`] validates the binding, and a
//! [`RunExecutor`] implementation serves the kind. Adding a kind is one implementation plus one
//! [`ExecutorRuntime::register`] call — this module, the worker and the run store never match on
//! a kind.
//!
//! **Every refusal is terminal and recorded before any model, tool or laya call**: a retired
//! binding, a stale pin, a retired release, a tampered snapshot, an unknown kind or a binding
//! that lacks its executor's configuration finishes the run `failed` with a typed `error_class`
//! and returns `Ok`, so the job is never retried into the same refusal. Only a database or
//! transport failure is retryable, under the same idempotency prefix; a still-moving external
//! poll is `deferred`, re-dispatched on the same attempt and spending no retry.

pub mod delivery;
pub mod evidence_bridge;
pub mod internal_agent;
pub mod procedure;
mod resume;
pub(crate) mod rework;

pub use resume::resume_run;

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

use conveyor_auth::Role;
use conveyor_domain::RunStatus;
use conveyor_domain::TenantId;
use conveyor_domain::executor::{BindingConfig, ExecutorKind, Registry};
use conveyor_domain::organisation::{ReleaseAnatomy, parse_release_anatomy, release_hash};
use conveyor_store as store;
use conveyor_store::organisation::BindingRow;
use conveyor_store::run::{RunContext, RunKind};
use serde_json::{Value, json};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::control::runs::emit_run_event;
use crate::invoke::HandlerCtx;

/// Why `run.execute` could not finish.
///
/// `retryable` is true only for a database or transport failure: the run stays `running` and the
/// job is retried under the same idempotency prefix. `deferred` is a continuation: the run is
/// still moving (an external job, check or record is not there yet), so the queue comes back to
/// the same job on the SAME attempt without spending one of its retries. Every typed refusal is
/// recorded on the run and returns success.
#[derive(Clone, Debug)]
pub struct ExecutorFailure {
    /// Whether the queue may retry the same job, spending an attempt.
    pub retryable: bool,
    /// Whether the queue should re-dispatch the same job on the same attempt (a still-moving
    /// poll: no attempt spent).
    pub deferred: bool,
    /// What happened, for the job ledger.
    pub detail: String,
}

impl ExecutorFailure {
    /// A failure the queue should retry (the run stays `running`).
    pub fn retryable(detail: impl Into<String>) -> Self {
        Self {
            retryable: true,
            deferred: false,
            detail: detail.into(),
        }
    }

    /// A continuation the queue should re-dispatch on the SAME attempt (the run stays
    /// `running`): a still-moving external poll spends no attempt.
    pub fn deferred(detail: impl Into<String>) -> Self {
        Self {
            retryable: false,
            deferred: true,
            detail: detail.into(),
        }
    }

    /// A permanent failure (the queue dead-letters; the run's record is authoritative).
    pub fn permanent(detail: impl Into<String>) -> Self {
        Self {
            retryable: false,
            deferred: false,
            detail: detail.into(),
        }
    }
}

/// One bound run handed to its executor, after every pin check has passed.
pub struct RunRequest<'a> {
    /// The pool the handler uses outside its resolution transaction.
    pub pool: &'a PgPool,
    /// The tenant.
    pub tenant: TenantId,
    /// `APP_KEY` — the entitlement key the handler's invocations carry.
    pub app_key: &'a str,
    /// The run, already moved to `running`.
    pub run: RunContext,
    /// The binding that pinned it.
    pub binding: BindingRow,
    /// The binding's frozen release anatomy.
    pub anatomy: ReleaseAnatomy,
    /// The tenant's service actor (the loop acts as it, exactly as `agent.run` does).
    pub actor_id: Option<Uuid>,
}

/// One executor kind's run-level implementation.
pub trait RunExecutor: Send + Sync {
    /// The kind this implementation serves.
    fn kind(&self) -> ExecutorKind;

    /// Execute one bound run. A typed refusal must finish the run itself and return `Ok`.
    fn execute<'a>(
        &'a self,
        request: RunRequest<'a>,
    ) -> Pin<Box<dyn Future<Output = Result<(), ExecutorFailure>> + Send + 'a>>;
}

/// The kinds this build serves, keyed by slug.
pub struct ExecutorRuntime {
    handlers: BTreeMap<ExecutorKind, Box<dyn RunExecutor>>,
}

impl ExecutorRuntime {
    /// The live kinds (SPEC_V2 §4.5; ADR 0043's delivery chain adds `delivery`).
    pub fn builtin() -> Self {
        let mut runtime = Self {
            handlers: BTreeMap::new(),
        };
        runtime
            .register(Box::new(procedure::ProcedureExecutor))
            .expect("the built-in kinds are distinct");
        runtime
            .register(Box::new(internal_agent::InternalAgentExecutor))
            .expect("the built-in kinds are distinct");
        runtime
            .register(Box::new(delivery::DeliveryExecutor))
            .expect("the built-in kinds are distinct");
        runtime
    }

    /// Add one implementation. A duplicate kind is refused, not silently replaced.
    pub fn register(&mut self, executor: Box<dyn RunExecutor>) -> Result<(), ExecutorKind> {
        let kind = executor.kind();
        if self.handlers.contains_key(&kind) {
            return Err(kind);
        }
        self.handlers.insert(kind, executor);
        Ok(())
    }

    /// The implementation for `kind`, or `None` when this build serves none.
    pub fn require(&self, kind: &ExecutorKind) -> Option<&dyn RunExecutor> {
        self.handlers.get(kind).map(Box::as_ref)
    }

    /// Every served kind, in slug order.
    pub fn kinds(&self) -> impl Iterator<Item = &str> {
        self.handlers.keys().map(ExecutorKind::as_str)
    }
}

/// The service context an event appended by the runtime carries.
pub(crate) fn service_ctx(
    tenant: TenantId,
    actor_id: Option<Uuid>,
    app_key: &str,
    action: &'static str,
) -> HandlerCtx {
    HandlerCtx {
        tenant,
        actor_id: actor_id.unwrap_or(Uuid::nil()),
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        channel: None,
        surface: None,
        pool: None,
        request_id: None,
        depth: 0,
        version: None,
        if_match: None,
        action,
        app_key: app_key.to_owned(),
        approval_id: None,
        usage: None,
        build: crate::build::BuildIdentity::from_env(),
        sources: crate::sources::IntegrationSources::from_env(),
    }
}

/// Whether a run read as queued may start now.
///
/// `false` means the caller commits and starts nothing: the run left the queue in the meantime and
/// keeps the status it has, or a capability it names is no longer active and the run was failed
/// here. Such a run is new work until it is dispatched.
async fn queued_run_may_start(
    conn: &mut PgConnection,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
) -> Result<bool, ExecutorFailure> {
    match store::run::ensure_queued_run_may_start_tx(&mut *conn, tenant, run_id).await {
        Ok(queued) => Ok(queued),
        Err(error @ store::run::RunStoreError::CapabilityNotActive { .. }) => {
            finish_failed(
                &mut *conn,
                tenant,
                app_key,
                run_id,
                "capability_not_ready",
                &error.to_string(),
            )
            .await?;
            Ok(false)
        }
        Err(error) => Err(ExecutorFailure::retryable(format!("database: {error}"))),
    }
}

/// Finish a run `failed` with one typed class and announce it, in the caller's transaction.
///
/// The `err.card` trigger is the existing failed-run path (the coach and the card block); a
/// refusal is a real failure of the run, not an outage, so it must feed that path.
pub(crate) async fn finish_failed(
    conn: &mut PgConnection,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
    error_class: &str,
    detail: &str,
) -> Result<(), ExecutorFailure> {
    let ctx = service_ctx(tenant, None, app_key, "run.execute");
    store::run::fail_run_tx(&mut *conn, tenant, run_id, Some(error_class), Some(detail))
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    emit_run_event(
        &mut *conn,
        &ctx,
        run_id,
        "run.failed",
        json!({ "run_id": run_id, "error_class": error_class, "detail": detail }),
        serde_json::Value::Null,
    )
    .await
    .map_err(|error| ExecutorFailure::retryable(error.detail))?;
    // Part of the finish: a run may not end failed while nobody is told.
    store::run::enqueue_run_failed_trigger_tx(&mut *conn, tenant, run_id)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("enqueue err.card: {error}")))?;
    // S7.2 (CD-5.3): a failed run that answers a board question writes its failure answer into
    // the asking conversation in the same finish transaction, so a pre-dispatch refusal leaves
    // no question hanging silently. Missing or malformed links are a quiet no-op.
    write_back_ask_failure_tx(&mut *conn, tenant, run_id, error_class, detail).await?;
    Ok(())
}

/// Finish a run `succeeded` and announce it, in the caller's transaction.
pub(crate) async fn finish_succeeded(
    conn: &mut PgConnection,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
) -> Result<(), ExecutorFailure> {
    let ctx = service_ctx(tenant, None, app_key, "run.execute");
    match store::run::transition_run_tx(&mut *conn, tenant, run_id, RunStatus::Succeeded).await {
        Ok(_) => {
            emit_run_event(
                &mut *conn,
                &ctx,
                run_id,
                "run.succeeded",
                json!({ "run_id": run_id }),
                serde_json::Value::Null,
            )
            .await
            .map_err(|error| ExecutorFailure::retryable(error.detail))?;
            // S7.2 (CD-5.4, CD-6.2): a resumed ask-bound run succeeds through this same finish
            // path, so the terminal success answer is written here through the shared write-back
            // helper. The step output carries the generated `body`; a run with none still answers
            // with the fixed fallback text (CD-6.2), and a run with no ask link writes nothing
            // inside the helper. The run-id key keeps a second caller from writing a duplicate.
            let last_output = store::run::last_step_output_tx(&mut *conn, tenant, run_id)
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            write_back_ask_answer_tx(
                &mut *conn,
                tenant,
                run_id,
                succeeded_answer(last_output.as_ref()),
            )
            .await?;
        }
        Err(
            store::run::RunStoreError::Illegal(_)
            | store::run::RunStoreError::RunAbandoned
            | store::run::RunStoreError::NotFound,
        ) => {
            tracing::info!(run = %run_id, "run.execute: the run moved before it could succeed");
        }
        Err(error) => {
            return Err(ExecutorFailure::retryable(format!("database: {error}")));
        }
    }
    Ok(())
}

/// The conversation a finishing run answers, when its ask link names one.
///
/// Missing link (`Ok(None)`) and a malformed stored link are both a quiet no-op; only a database
/// failure is retryable.
async fn ask_link_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
) -> Result<Option<store::copilot::AskLink>, ExecutorFailure> {
    match store::copilot::ask_link_for_run_tx(&mut *conn, tenant, run_id).await {
        Ok(link) => Ok(link),
        Err(store::copilot::CopilotStoreError::Vocabulary { what, value }) => {
            tracing::warn!(
                %what,
                %value,
                run = %run_id,
                "ask write-back skipped: the stored link is malformed"
            );
            Ok(None)
        }
        Err(error) => Err(ExecutorFailure::retryable(format!("database: {error}"))),
    }
}

/// Append one assistant turn for an ask-bound run, at most once per run and kind.
///
/// `notice` selects the escalation-notice kind: the notice turn carries `meta.approval_id` when
/// an approval id is available (and `meta.notice: true` when none is), while the final answer
/// does not. Keeping the two kinds apart lets the notice be written while the run parks
/// `waiting_approval` and the terminal success/failure answer still land when it settles.
async fn append_ask_turn_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    link: &store::copilot::AskLink,
    body: &str,
    meta: Value,
    notice: bool,
) -> Result<(), ExecutorFailure> {
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM conversation
          WHERE tenant_id = $1 AND id = $2
          FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(link.conversation_id)
    .fetch_optional(&mut *conn)
    .await
    .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let Some(status) = status else {
        return Ok(());
    };
    if status == "archived" {
        return Ok(());
    }
    let run_key = run_id.to_string();
    let exists: bool = if notice {
        sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM conversation_turn
                  WHERE tenant_id = $1 AND conversation_id = $2
                    AND role = 'assistant' AND meta->>'run_id' = $3
                    AND (jsonb_exists(meta, 'approval_id') OR COALESCE(meta->>'notice', '') = 'true')
             )",
        )
        .bind(tenant.as_uuid())
        .bind(link.conversation_id)
        .bind(&run_key)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?
    } else {
        sqlx::query_scalar(
            "SELECT EXISTS (
                 SELECT 1 FROM conversation_turn
                  WHERE tenant_id = $1 AND conversation_id = $2
                    AND role = 'assistant' AND meta->>'run_id' = $3
                    AND NOT (jsonb_exists(meta, 'approval_id') OR COALESCE(meta->>'notice', '') = 'true')
             )",
        )
        .bind(tenant.as_uuid())
        .bind(link.conversation_id)
        .bind(&run_key)
        .fetch_one(&mut *conn)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?
    };
    if exists {
        return Ok(());
    }
    let turn = store::copilot::append_turn_tx(
        &mut *conn,
        tenant,
        &store::copilot::NewTurn {
            conversation_id: link.conversation_id,
            role: "assistant".to_owned(),
            body: body.to_owned(),
            meta,
            trace_id: None,
        },
    )
    .await
    .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let event = store::copilot::conversation_turn_event(&turn, Some(link.card_id), Some(run_id));
    store::outbox::append_occurrence(&mut *conn, tenant, &event)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// S7.2: return the bound run's answer to the asking conversation, in the run-finish transaction.
///
/// A board question's card is linked to its conversation and run (card meta / conversation meta);
/// an ordinary run has no link and writes nothing. The assistant turn is keyed on the run id, so
/// a retried or duplicated completion writes at most one answer turn and one `conversation:{id}`
/// event; both commit with the run's terminal transition or neither does. A missing, malformed or
/// archived link is a no-op.
pub(crate) async fn write_back_ask_answer_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    answer: &str,
) -> Result<(), ExecutorFailure> {
    let Some(link) = ask_link_tx(conn, tenant, run_id).await? else {
        return Ok(());
    };
    let meta = json!({
        "card_id": link.card_id.to_string(),
        "run_id": run_id.to_string(),
    });
    append_ask_turn_tx(conn, tenant, run_id, &link, answer.trim(), meta, false).await
}

/// The fixed answer an ask-linked run returns when it finishes `succeeded` with no recorded
/// step `body` (CD-6.2): the run still answers the asking conversation rather than finishing
/// silently.
pub(crate) const ASK_NO_ANSWER_TEXT: &str = "The agent finished the run without a recorded answer.";

/// S7.2 (CD-6.2): the answer text a run finishing `succeeded` returns to an asking conversation.
///
/// The last succeeded step output's string `body` when present, otherwise [`ASK_NO_ANSWER_TEXT`].
/// Callers pass the result to [`write_back_ask_answer_tx`], which is a quiet no-op for a run with
/// no ask link, so an ordinary run writes nothing. Shared by the executor finish paths and
/// `runs.finish`; `pub` so either can call it without a second copy of the fallback text.
pub fn succeeded_answer(last_step_output: Option<&Value>) -> &str {
    last_step_output
        .and_then(|output| output.get("body"))
        .and_then(Value::as_str)
        .unwrap_or(ASK_NO_ANSWER_TEXT)
}

/// S7.2: write the terminal failure answer `The agent could not answer: <class>: <detail>` for an
/// ask-bound run, in the caller's transaction.
///
/// One format for every terminal failure path — the executor's `finish_failed`, a rejected gate
/// (`approval.rejected`), an expired gate (`approval.expired`) and a cancelled run
/// (`run.cancelled`). The shared answer helper keeps the run-id key, so a notice turn written
/// while the run was parked never blocks the failure answer and a replay never writes a second
/// one. `pub` so the approval-expiry worker can apply the same rule.
pub async fn write_back_ask_failure_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    error_class: &str,
    detail: &str,
) -> Result<(), ExecutorFailure> {
    let answer = format!("The agent could not answer: {error_class}: {detail}");
    write_back_ask_answer_tx(conn, tenant, run_id, &answer).await
}

/// S7.2 (CD-5.4): write one escalation notice turn when an ask-bound run parks `waiting_approval`.
///
/// The notice carries `{card_id, run_id, approval_id}` when an approval id is available and
/// omits `approval_id` otherwise (a `notice: true` marker keeps a notice without an approval
/// id distinct from the terminal answer under the same `run_id`). It says the agent needs a
/// decision, naming the approval; it is written at most once per run, the final answer is not
/// written yet and lands later through [`write_back_ask_answer_tx`]. `pub` so integration tests
/// can exercise both the approval-id and the notice-only (`approval_id: None`) shape.
pub async fn write_back_ask_notice_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    approval_id: Option<Uuid>,
    notice: &str,
) -> Result<(), ExecutorFailure> {
    let Some(link) = ask_link_tx(conn, tenant, run_id).await? else {
        return Ok(());
    };
    let mut meta = json!({
        "card_id": link.card_id.to_string(),
        "run_id": run_id.to_string(),
    });
    match approval_id {
        Some(approval_id) => {
            meta["approval_id"] = json!(approval_id.to_string());
        }
        None => {
            meta["notice"] = json!(true);
        }
    }
    append_ask_turn_tx(conn, tenant, run_id, &link, notice.trim(), meta, true).await
}

/// Execute one `run.execute` job.
///
/// Reads the run, keeps the T0 start hook for an unbound run, and for a bound run re-checks every
/// pin before dispatching. See the module docs for the failure taxonomy.
pub async fn execute_run(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
) -> Result<(), ExecutorFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let Some(run) = store::run::get_run_context_tx(&mut tx, tenant, run_id)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?
    else {
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        tracing::warn!(run = %run_id, "run.execute: the run no longer exists");
        return Ok(());
    };
    let resume = match run.status {
        RunStatus::Queued => false,
        RunStatus::Running => true,
        _ => {
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            tracing::info!(
                run = %run_id,
                status = run.status.as_str(),
                "run.execute: the run already left queued; nothing to start"
            );
            // A run cancelled between two dispatches may still hold a coding workspace.
            if run.status.is_terminal() {
                return delivery::authoring::close_left_workspaces(pool, tenant, app_key, run_id)
                    .await;
            }
            return Ok(());
        }
    };
    // The driving job's attempt counter tells a first claim from a reclaimed one: `runs.create`
    // enqueues `attempts = 0`, the first claim makes it 1, and a reclaim after an expired lease
    // (or a retry after a failed attempt) makes it >= 2.
    let (attempts, max_attempts): (i32, i32) = if resume {
        sqlx::query_as(
            "SELECT attempts, max_attempts FROM job
              WHERE tenant_id = $1 AND kind = $2 AND dedupe_key = $3
              ORDER BY created_at DESC, id DESC LIMIT 1",
        )
        .bind(tenant.as_uuid())
        .bind(store::run::RUN_EXECUTE_KIND)
        .bind(store::run::run_execute_dedupe_key(run_id))
        .fetch_optional(&mut *tx)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?
        .unwrap_or((0, store::run::RUN_EXECUTE_MAX_ATTEMPTS))
    } else {
        (0, store::run::RUN_EXECUTE_MAX_ATTEMPTS)
    };
    // A reclaimed (or retryable-failed) bound job finds its run `running` because the start
    // transaction committed the transition before dispatch. Returning success here would strand
    // the run with no job to drive it; resume dispatch under the same idempotency prefix instead.
    // The final allowed attempt still dispatches; only an exhausted failure after it fails the run.
    if resume && run.job_binding_id.is_some() {
        if max_attempts > 0 && attempts > max_attempts {
            let detail = format!(
                "the run.execute job exhausted {attempts} attempts past its limit of {max_attempts} \
                 with the run still running"
            );
            finish_failed(
                &mut tx,
                tenant,
                app_key,
                run_id,
                "dispatch_reclaimed",
                &detail,
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return delivery::authoring::close_left_workspaces(pool, tenant, app_key, run_id).await;
        }
        tracing::info!(
            run = %run_id,
            attempts,
            max_attempts,
            "run.execute: resuming dispatch for a running run"
        );
    }

    // The kind decides whether a binding is owed. A job run executes a card's work package and
    // cannot exist unbound (the store refuses the insert and the database CHECK is the second
    // door), so a stored job row with no binding is broken state and fails closed. Project,
    // process and workflow runs may be unbound and take the T0 start hook below.
    if run.kind == RunKind::Job && run.job_binding_id.is_none() {
        finish_failed(
            &mut tx,
            tenant,
            app_key,
            run_id,
            "binding_required",
            "a job run cannot execute without the job binding and release pin it was created under",
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }

    // The T0 start hook: a NON-JOB run with no organisation pin is a bare `queued → running`
    // task, which is what a plain `runs.create` keeps. A reclaimed retry of an unbound run
    // (prior attempt spent) has no executor to resume and writes no step: returning success
    // would leave a zero-step running run with its job succeeded, so fail it explicitly. The
    // first claim after `runs.start` moved the run `running` is not a reclaim and stays the
    // pre-fix benign no-op. A CARD-LESS unbound run has no card, process or binding that could
    // materialise a step: #2609 forbids advancing it `queued → running` with zero steps (the old
    // `projects.execute` path), so fail it with a named class instead.
    let Some(binding_id) = run.job_binding_id else {
        if resume {
            if attempts > 1 {
                finish_failed(
                    &mut tx,
                    tenant,
                    app_key,
                    run_id,
                    "dispatch_reclaimed",
                    "an unbound run has no executor to resume after its run.execute job was \
                     reclaimed",
                )
                .await?;
            }
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        if run.card_id.is_none() {
            finish_failed(
                &mut tx,
                tenant,
                app_key,
                run_id,
                "no_work_dispatched",
                "a card-less run has no process, workflow or binding to dispatch; it cannot \
                 start with zero steps",
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        if !queued_run_may_start(&mut tx, tenant, app_key, run_id).await? {
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        let ctx = service_ctx(tenant, None, app_key, "run.execute");
        match store::run::transition_run_tx(&mut tx, tenant, run_id, RunStatus::Running).await {
            Ok(started) => {
                emit_run_event(
                    &mut tx,
                    &ctx,
                    run_id,
                    "run.started",
                    json!({ "run_id": run_id, "attempt": started.attempt }),
                    serde_json::Value::Null,
                )
                .await
                .map_err(|error| ExecutorFailure::retryable(error.detail))?;
            }
            Err(
                store::run::RunStoreError::Illegal(_)
                | store::run::RunStoreError::RunAbandoned
                | store::run::RunStoreError::NotFound,
            ) => {}
            Err(error) => {
                return Err(ExecutorFailure::retryable(format!("database: {error}")));
            }
        }
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    };

    // ── the binding's pin, re-checked before anything is dispatched ─────────────────────────
    let binding = match store::organisation::job_binding_get_tx(&mut tx, tenant, binding_id).await {
        Ok(binding) => binding,
        Err(store::organisation::OrganisationStoreError::NotFound(_)) => {
            finish_failed(
                &mut tx,
                tenant,
                app_key,
                run_id,
                "job_binding_stale",
                &format!("the run pins binding {binding_id}, which no longer exists"),
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        Err(error) => {
            return Err(ExecutorFailure::retryable(format!("database: {error}")));
        }
    };
    let refusal = if binding.status != "active" {
        Some((
            "job_binding_stale",
            format!("the binding is {:?}, not active", binding.status),
        ))
    } else if run.release_hash.as_deref() != Some(binding.release_hash.as_str()) {
        Some((
            "job_binding_stale",
            "the run's release pin is not the binding's".to_owned(),
        ))
    } else if release_hash(&binding.release_snapshot) != binding.release_hash {
        Some((
            "job_binding_stale",
            "the binding's snapshot does not hash to its release hash".to_owned(),
        ))
    } else {
        None
    };
    if let Some((class, detail)) = refusal {
        finish_failed(&mut tx, tenant, app_key, run_id, class, &detail).await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    match store::organisation::job_release_get_tx(&mut tx, tenant, binding.release_id).await {
        Ok(release) if release.status == "published" => {}
        Ok(release) => {
            finish_failed(
                &mut tx,
                tenant,
                app_key,
                run_id,
                "job_binding_stale",
                &format!("the pinned release is {:?}", release.status),
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        Err(store::organisation::OrganisationStoreError::NotFound(_)) => {
            finish_failed(
                &mut tx,
                tenant,
                app_key,
                run_id,
                "job_binding_stale",
                "the pinned release no longer exists",
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        Err(error) => {
            return Err(ExecutorFailure::retryable(format!("database: {error}")));
        }
    }
    let anatomy = match parse_release_anatomy(&binding.release_snapshot) {
        Ok(anatomy) => anatomy,
        Err(error) => {
            finish_failed(
                &mut tx,
                tenant,
                app_key,
                run_id,
                "capability_not_ready",
                &format!("the pinned release's anatomy is unusable: {error}"),
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
    };
    if let Some(declared) = anatomy.executor_kind.as_ref()
        && declared.as_str() != binding.executor_kind
    {
        finish_failed(
            &mut tx,
            tenant,
            app_key,
            run_id,
            "job_binding_stale",
            &format!(
                "the binding names {:?} but its release declares {:?}",
                binding.executor_kind,
                declared.as_str()
            ),
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    let kind = match ExecutorKind::parse(&binding.executor_kind) {
        Ok(kind) => kind,
        Err(_) => {
            finish_failed(
                &mut tx,
                tenant,
                app_key,
                run_id,
                "executor_unknown_kind",
                &format!("{:?} is not a valid executor kind", binding.executor_kind),
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
    };
    if let Err(error) = Registry::builtin().validate(&BindingConfig {
        executor_kind: kind.clone(),
        process_id: binding.process_id,
        capability_agent_id: binding.capability_agent_id,
    }) {
        let class = match error {
            conveyor_domain::executor::BindingError::UnknownKind(_) => "executor_unknown_kind",
            conveyor_domain::executor::BindingError::MissingProcess => "executor_kind_unsupported",
            _ => "capability_not_ready",
        };
        finish_failed(&mut tx, tenant, app_key, run_id, class, &error.to_string()).await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    // The work package is the card (SPEC_V2 §10.2): an internal agent with no card has no request
    // and no memory scope to compile from.
    if kind == ExecutorKind::internal_agent() && run.card_id.is_none() {
        finish_failed(
            &mut tx,
            tenant,
            app_key,
            run_id,
            "capability_not_ready",
            "an internal_agent run must execute on a card",
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    let runtime = ExecutorRuntime::builtin();
    if runtime.require(&kind).is_none() {
        finish_failed(
            &mut tx,
            tenant,
            app_key,
            run_id,
            "executor_unknown_kind",
            &format!("this build serves no {kind} executor"),
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }

    // The run is valid: start it (unless this is a resume of an already-running run), then
    // dispatch outside the resolution transaction. A run that waited in the queue is new work, so
    // the capabilities it names are active here, whichever executor it goes to. A run that already
    // started continues.
    if !resume {
        if !queued_run_may_start(&mut tx, tenant, app_key, run_id).await? {
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        let ctx = service_ctx(tenant, None, app_key, "run.execute");
        match store::run::transition_run_tx(&mut tx, tenant, run_id, RunStatus::Running).await {
            Ok(started) => {
                emit_run_event(
                    &mut tx,
                    &ctx,
                    run_id,
                    "run.started",
                    json!({ "run_id": run_id, "attempt": started.attempt }),
                    serde_json::Value::Null,
                )
                .await
                .map_err(|error| ExecutorFailure::retryable(error.detail))?;
            }
            Err(
                store::run::RunStoreError::Illegal(_)
                | store::run::RunStoreError::RunAbandoned
                | store::run::RunStoreError::NotFound,
            ) => {
                tx.commit()
                    .await
                    .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
                return Ok(());
            }
            Err(error) => {
                return Err(ExecutorFailure::retryable(format!("database: {error}")));
            }
        }
    }
    tx.commit()
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;

    // The run's executor is a principal in its own right (CONTRACT §17); only an agent with no
    // minted principal falls back to the tenant's first active human.
    let agent_actor = match binding.capability_agent_id {
        Some(agent_id) => store::identity::agent_actor(pool, tenant, agent_id)
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?,
        None => None,
    };
    let actor_id = match agent_actor {
        Some(id) => Some(id),
        None => store::identity::tenant_actor(pool, tenant)
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?,
    };
    let handler = runtime.require(&kind).expect("the kind was required above");
    let outcome = handler
        .execute(RunRequest {
            pool,
            tenant,
            app_key,
            run,
            binding,
            anatomy,
            actor_id,
        })
        .await;
    // The claim that reaches `max_attempts` is still an allowed dispatch. Only once that final
    // attempt has run and still failed is the job exhausted — fail the run with a named cause so
    // no running run is left without a driver after the queue dead-letters the job. A deferred
    // outcome is not a failure: it is re-dispatched on the same attempt and spends nothing.
    if resume
        && max_attempts > 0
        && attempts >= max_attempts
        && outcome.as_ref().is_err_and(|failure| !failure.deferred)
    {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        let detail = format!(
            "the run.execute job exhausted {attempts} of {max_attempts} attempts with the run \
             still running after dispatch was reclaimed"
        );
        finish_failed(
            &mut tx,
            tenant,
            app_key,
            run_id,
            "dispatch_reclaimed",
            &detail,
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return delivery::authoring::close_left_workspaces(pool, tenant, app_key, run_id).await;
    }
    outcome
}
