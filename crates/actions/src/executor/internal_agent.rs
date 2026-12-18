#![forbid(unsafe_code)]
//! The `internal_agent` run executor (SPEC_V2 §4.4/§4.5, §7.2–§7.7; S21 step 4, ADR 0010).
//!
//! One bound run becomes one `agent.run` step: the frozen release supplies the model, the prompt
//! recipe and the caps; the one compiler renders the four sources; the one loop drives the
//! generation; the output is an unattached `document` with `meta.generated = true`; and the
//! effective `gate.precheck` policy decides the draft's disposition (no policy → no laya call).
//! Applying the draft is `ladder.apply_draft` with an accepted decision — generation never moves
//! a card.
//!
//! **Refusals and retries.** A readiness refusal (`capability_not_ready`, `tool_not_ready`) is
//! terminal and recorded before any model call. A 5xx from the router or laya leaves the run and
//! its step `running` and returns a retryable failure under the same idempotency prefix; the next
//! attempt replays the stored model/tool responses rather than buying them twice.

use std::future::Future;
use std::pin::Pin;

use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::executor::ExecutorKind;
use conveyor_domain::ladder::{FailAction, FailPolicy, Outcome, unavailable};
use conveyor_store as store;
use conveyor_workflow::trace::hash_value;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::invoke::{
    ActionError, Authority, GateUnavailable, InvokeRequest, invoke, invoke_with_timeout,
    record_unavailable_decision,
};
use crate::process::judge;
use crate::registry::registry;

use super::{
    ExecutorFailure, RunExecutor, RunRequest, finish_failed, finish_succeeded, service_ctx,
};

/// The case kind the gate pre-check is keyed by (SPEC_V2 §7.3).
const GATE_KIND: &str = "gate.precheck";

/// The built-in `internal_agent` executor.
pub struct InternalAgentExecutor;

impl RunExecutor for InternalAgentExecutor {
    fn kind(&self) -> ExecutorKind {
        ExecutorKind::internal_agent()
    }

    fn execute<'a>(
        &'a self,
        request: RunRequest<'a>,
    ) -> Pin<Box<dyn Future<Output = Result<(), ExecutorFailure>> + Send + 'a>> {
        Box::pin(run(request))
    }
}

/// The draft identity the run step and the document meta both record.
fn draft_meta(
    run_id: Uuid,
    binding_id: Uuid,
    release_hash: &str,
    model_ref: &str,
    out: &crate::workflow::agent::AgentRunOut,
) -> Value {
    json!({
        "generated": true,
        "run_id": run_id,
        "job_binding_id": binding_id,
        "release_hash": release_hash,
        "model_ref": model_ref,
        "prompt_ref": out.prompt_ref,
        "prompt_version": out.prompt_version,
        "prompt_sha256": out.prompt_sha256,
        "turns": out.turns,
    })
}

/// One typed refusal ready to finish the run with.
struct Refusal {
    class: String,
    detail: String,
}

/// What the gate decided about the draft.
struct Gate {
    /// The exact `run_step.judge` document.
    judge: Value,
    /// `None` to proceed, or the typed class and detail that fail the run.
    refusal: Option<Refusal>,
    /// A `handover`: park the run and open the approval that applies the draft.
    escalation: Option<Escalation>,
    /// The L1 decision this gate recorded, when it recorded one.
    decision_id: Option<Uuid>,
    /// Whether the effective policy declares `meta.on_accept = "apply"`.
    apply: bool,
}

/// The facts the `executor` approval needs when a gate hands the draft to a person.
struct Escalation {
    /// The policy threshold the answer missed.
    threshold: f64,
    /// The policy that produced the decision.
    policy_id: Uuid,
    /// The laya config the policy pinned.
    laya_config_id: Uuid,
}

async fn run(request: RunRequest<'_>) -> Result<(), ExecutorFailure> {
    let RunRequest {
        pool,
        tenant,
        app_key,
        run,
        binding,
        anatomy,
        actor_id,
    } = request;
    let run_id = run.id;
    let Some(agent_id) = binding.capability_agent_id else {
        // The runtime validated the binding, so this is unreachable through `run.execute`.
        return Err(ExecutorFailure::permanent(
            "an internal_agent binding names no capability agent",
        ));
    };
    let prefix = store::process::process_step_idempotency_key(run_id, 1, 1);

    // ── readiness, before any model call ────────────────────────────────────────────────────
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let agent = store::capability::get_agent_tx(&mut tx, tenant, agent_id)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?
        .ok_or_else(|| ExecutorFailure::permanent("the binding's capability agent is gone"))?;
    if agent.status != "active" {
        finish_failed_with_ask(
            &mut tx,
            tenant,
            app_key,
            run_id,
            run.card_id,
            "capability_not_ready",
            &format!(
                "capability_agent {agent_id} is {:?}, not active",
                agent.status
            ),
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    let Some(reference) = anatomy
        .effective_prompt_ref(agent.prompt_ref.as_deref())
        .map(str::to_owned)
    else {
        finish_failed_with_ask(
            &mut tx,
            tenant,
            app_key,
            run_id,
            run.card_id,
            "capability_not_ready",
            "the release pins no prompt_recipe and the capability agent names no prompt_ref",
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    };
    let model_ref = anatomy.effective_model_ref(&agent.model_ref).to_owned();
    if model_ref.trim().is_empty() {
        finish_failed_with_ask(
            &mut tx,
            tenant,
            app_key,
            run_id,
            run.card_id,
            "capability_not_ready",
            "the release and the capability agent name no model",
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    // The prompt facts read the run's capability; a `runs.create` run has none until now.
    let capability_id = binding.capability_id.or(Some(agent.capability_id));
    store::run::bind_executor_tx(&mut tx, tenant, run_id, capability_id, Some(agent_id))
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;

    // A configured gate that cannot decide must refuse before the run spends a model call.
    let policy =
        store::ladder::effective_policy_tx(&mut tx, tenant, GATE_KIND, anatomy.gate.as_deref())
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    if let Some(policy) = &policy {
        if policy.threshold().is_none() {
            finish_failed_with_ask(
                &mut tx,
                tenant,
                app_key,
                run_id,
                run.card_id,
                "capability_not_ready",
                "the effective gate.precheck policy names no threshold",
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        if policy.laya_config.is_none() {
            finish_failed_with_ask(
                &mut tx,
                tenant,
                app_key,
                run_id,
                run.card_id,
                "capability_not_ready",
                "the effective gate.precheck policy has no laya inference config",
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
        if let Err(error) = policy.validate_vocabulary() {
            finish_failed_with_ask(
                &mut tx,
                tenant,
                app_key,
                run_id,
                run.card_id,
                "capability_not_ready",
                &format!("the effective gate.precheck policy is unusable: {error}"),
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
    }

    // ── the one step ────────────────────────────────────────────────────────────────────────
    // SPEC_V2 §5.8: the run row is the creation snapshot of the scenario plan it executes and
    // the work-package spec version it pinned. The step records that declared plan verbatim —
    // a run that named none records none — and carries the card/spec/step-input context in the
    // one envelope dispatched to the agent loop and recorded as `run_step.input`.
    let run_record = match store::run::get_run_record_tx(&mut tx, tenant, run_id).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(ExecutorFailure::permanent(
                "the run row disappeared before its step was recorded",
            ));
        }
        Err(error) => {
            return Err(ExecutorFailure::retryable(format!("database: {error}")));
        }
    };
    let context = json!({
        "card_id": run.card_id,
        "project_id": run.project_id,
        "work_package_spec_version": run_record.work_package_spec_version,
        "scenario_keys": &run_record.scenario_keys,
        "inputs": &run.inputs,
    });
    let envelope = json!({
        "executor": "internal_agent",
        "job_binding_id": binding.id.to_string(),
        "release_hash": binding.release_hash,
        "model_ref": model_ref,
        "prompt_ref": reference,
        "limits": {
            "max_iterations": anatomy.limits.max_iterations,
            "timeout_secs": anatomy.limits.timeout_secs,
            "max_tool_calls": anatomy.limits.max_tool_calls,
            "max_tokens": anatomy.limits.max_tokens,
            "budget_usd": anatomy.limits.budget_usd,
        },
        "gate": { "kind": GATE_KIND, "gate": anatomy.gate },
        "card_id": run.card_id,
        "project_id": run.project_id,
        "work_package_spec_version": run_record.work_package_spec_version,
        "scenario_keys": &run_record.scenario_keys,
        "inputs": &run.inputs,
        // The bound loop reads its conversation from `messages`; this is the card/spec/step
        // context the agent receives instead of the empty object the step used to pass.
        "messages": [{
            "role": "user",
            "content": context.to_string(),
        }],
    });
    let step_id = match store::workflow::run::start_step_tx(
        &mut tx,
        tenant,
        run_id,
        &store::workflow::run::NewWorkflowStep {
            position: 1,
            attempt: 1,
            node_id: None,
            action: "agent.run".to_owned(),
            input: envelope.clone(),
            input_hash: Some(hash_value(&envelope)),
            // The run's plan is the declaration this one-step executor carries out; a run that
            // named no plan records none, never a guessed or spec-copied key.
            scenario_keys: run_record.scenario_keys.clone(),
        },
    )
    .await
    {
        Ok(step_id) => step_id,
        Err(error) => {
            return Err(ExecutorFailure::retryable(format!("database: {error}")));
        }
    };
    tx.commit()
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;

    // ── the one loop over the one compiler ──────────────────────────────────────────────────
    let started = std::time::Instant::now();
    let out = match crate::workflow::agent::run_release_step(
        pool,
        tenant,
        run_id,
        Some(step_id),
        Some(agent_id),
        app_key,
        Some(&prefix),
        0,
        &anatomy,
        &envelope,
    )
    .await
    {
        Ok(out) => out,
        // A 5xx is an outage: nothing was decided, so the run stays `running` and the job is
        // retried under the same prefix.
        Err(error) if error.status >= 500 => {
            return Err(ExecutorFailure::retryable(format!(
                "{}: {}",
                error.code, error.detail
            )));
        }
        Err(error) => {
            let detail = format!("{}: {}", error.code, error.detail);
            finish_step_failed(pool, tenant, run_id, &detail).await?;
            let mut tx = store::begin_scoped(pool, tenant)
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            finish_failed_with_ask(
                &mut tx,
                tenant,
                app_key,
                run_id,
                run.card_id,
                &internal_class(&error),
                &detail,
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
    };

    // ── the draft ───────────────────────────────────────────────────────────────────────────
    let meta = draft_meta(run_id, binding.id, &binding.release_hash, &model_ref, &out);
    let Some(actor_id) = actor_id else {
        let detail = "the tenant has no active member for an agent run to act as".to_owned();
        finish_step_failed(pool, tenant, run_id, &detail).await?;
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        finish_failed_with_ask(
            &mut tx,
            tenant,
            app_key,
            run_id,
            run.card_id,
            "capability_not_ready",
            &detail,
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    };
    let title = if anatomy.title.trim().is_empty() {
        format!("{} — run {run_id}", anatomy.job_key)
    } else {
        format!("{} — run {run_id}", anatomy.title)
    };
    let composed = invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            action: "documents.compose".to_owned(),
            input: json!({
                "title": title,
                "project_id": run.project_id,
                "body": out.output,
                "meta": meta,
            }),
            precondition: None,
            idempotency_key: Some(format!("{prefix}:draft")),
            approval_id: None,
            actor_id,
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("internal_agent:{}:draft", run_id)),
            trace_id: Some(format!("run:{run_id}")),
            depth: 1,
            app_key: app_key.to_owned(),
            usage: None,
            credential_alias: None,
        },
    )
    .await;
    let document_id = match composed {
        Ok(outcome) => outcome
            .body
            .get("output")
            .and_then(|output| output.get("id"))
            .and_then(Value::as_str)
            .map(str::to_owned),
        Err(error) if error.status >= 500 => {
            return Err(ExecutorFailure::retryable(format!(
                "documents.compose: {}: {}",
                error.code, error.detail
            )));
        }
        Err(error) => {
            let class = if error.status == 413 {
                "draft_too_large"
            } else {
                "internal_agent.empty_output"
            };
            let detail = format!("documents.compose: {}: {}", error.code, error.detail);
            finish_step_failed(pool, tenant, run_id, &detail).await?;
            let mut tx = store::begin_scoped(pool, tenant)
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            finish_failed_with_ask(
                &mut tx,
                tenant,
                app_key,
                run_id,
                run.card_id,
                class,
                &detail,
            )
            .await?;
            tx.commit()
                .await
                .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            return Ok(());
        }
    };

    // ── the gate ────────────────────────────────────────────────────────────────────────────
    let gate = decide(
        pool,
        tenant,
        app_key,
        &run,
        &anatomy,
        &binding,
        &out,
        document_id.as_deref(),
        &prefix,
    )
    .await?;

    // ── finish: the step, its judge, and the run ────────────────────────────────────────────
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let answer_text = out.output.clone();
    let output = json!({
        "body": out.output,
        "draft_document_id": document_id,
        "prompt_ref": out.prompt_ref,
        "prompt_version": out.prompt_version,
        "prompt_sha256": out.prompt_sha256,
        "turns": out.turns,
        "tool_calls": out.tool_calls.len(),
    });
    let duration_ms = i32::try_from(started.elapsed().as_millis()).ok();
    store::workflow::run::finish_step_tx(
        &mut tx,
        tenant,
        run_id,
        1,
        1,
        "succeeded",
        &output,
        Some(&hash_value(&output)),
        duration_ms,
        None,
    )
    .await
    .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    // An accepted gate applies its draft when the effective policy declares `on_accept = "apply"`
    // (ADR 0019, CONTRACT §29). The application is the one `apply_draft_tx` gate the action and
    // the resume worker also call; it runs in this finish transaction, after the step row, and
    // never re-generates. A cardless run has no work package to receive the draft.
    let mut judge = gate.judge.clone();
    let mut apply_failure: Option<String> = None;
    if gate.refusal.is_none() && gate.escalation.is_none() && gate.apply {
        match (run.card_id, gate.decision_id, document_id.as_deref()) {
            (Some(card_id), Some(decision_id), Some(document)) => {
                let document = Uuid::parse_str(document).map_err(|error| {
                    ExecutorFailure::permanent(format!("the draft id is not a uuid: {error}"))
                })?;
                let ctx = service_ctx(tenant, Some(actor_id), app_key, "run.execute");
                match crate::ladder::apply_draft_tx(&mut tx, &ctx, document, card_id, decision_id)
                    .await
                {
                    Ok(document) => judge["applied_document_id"] = json!(document.id),
                    Err(error) => apply_failure = Some(format!("{}: {}", error.code, error.detail)),
                }
            }
            (None, _, _) => judge["apply_skipped"] = json!("no_card"),
            _ => {
                apply_failure = Some(
                    "the accepted gate recorded no decision to apply the draft with".to_owned(),
                );
            }
        }
    }
    store::process::record_run_step_judge_tx(&mut tx, tenant, step_id, &judge)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    if let Some(detail) = apply_failure {
        // The generation succeeded and the step says so; the apply did not, so the run fails
        // with the resume worker's class — never a half-applied draft.
        finish_failed_with_ask(
            &mut tx,
            tenant,
            app_key,
            run_id,
            run.card_id,
            "draft_apply_invalid",
            &detail,
        )
        .await?;
        tx.commit()
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
        return Ok(());
    }
    match (gate.refusal, gate.escalation) {
        (Some(refusal), _) => {
            finish_failed_with_ask(
                &mut tx,
                tenant,
                app_key,
                run_id,
                run.card_id,
                &refusal.class,
                &refusal.detail,
            )
            .await?;
        }
        (None, Some(escalation)) => {
            let Some(document) = document_id.as_deref() else {
                // `documents.compose` succeeded, so a handover without a draft is a runtime bug;
                // record it as a terminal refusal rather than parking an empty gate.
                finish_failed_with_ask(
                    &mut tx,
                    tenant,
                    app_key,
                    run_id,
                    run.card_id,
                    "gate_requires_approval",
                    "the gate handed over no draft",
                )
                .await?;
                tx.commit()
                    .await
                    .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
                return Ok(());
            };
            let meta = json!({
                "run_id": run_id,
                "gate": GATE_KIND,
                "draft_document_id": document,
                "prompt_sha256": out.prompt_sha256,
                "position": 1,
                "attempt": 1,
                "threshold": escalation.threshold,
                "policy_id": escalation.policy_id,
                "laya_config_id": escalation.laya_config_id,
            });
            store::approval::open_gate_with_meta_tx(
                &mut tx,
                tenant,
                run_id,
                GATE_KIND,
                "executor",
                1,
                None,
                Some(actor_id),
                meta,
            )
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
            let ctx = service_ctx(tenant, Some(actor_id), app_key, "run.execute");
            crate::board::events::append_raw_event(
                &mut tx,
                &ctx,
                &crate::board::events::RawEvent {
                    topic: format!("run:{run_id}"),
                    board_id: None,
                    aggregate_type: "approval",
                    aggregate_id: run_id,
                    event_type: "approval.requested",
                    payload: json!({
                        "run_id": run_id,
                        "gate": GATE_KIND,
                        "kind": "executor",
                        "draft_document_id": document,
                        "threshold": escalation.threshold,
                    }),
                    data: Value::Null,
                    prev_data: Value::Null,
                },
            )
            .await
            .map_err(|error| ExecutorFailure::retryable(error.detail))?;
            // The run stays `waiting_approval`; the step is already `succeeded` with the draft.
        }
        (None, None) => {
            finish_succeeded(&mut tx, tenant, app_key, run_id).await?;
            write_back_ask_answer_tx(&mut tx, tenant, run_id, run.card_id, &answer_text).await?;
        }
    }
    tx.commit()
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// S7.2: return the bound run's answer to the asking conversation, in the run-finish transaction.
///
/// A board question's card is linked to its conversation and run (card meta / conversation meta);
/// an ordinary run has no link and writes nothing. The assistant turn is keyed on the run id, so
/// a retried or duplicated completion writes at most one answer turn and one `conversation:{id}`
/// event; both commit with the run's terminal transition or neither does.
async fn write_back_ask_answer_tx(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    card_id: Option<Uuid>,
    answer: &str,
) -> Result<(), ExecutorFailure> {
    let Some(card_id) = card_id else {
        return Ok(());
    };
    let link = store::copilot::ask_link_for_run_tx(&mut *conn, tenant, run_id)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let Some(link) = link else {
        return Ok(());
    };
    let turn = store::copilot::append_answer_turn_tx(
        &mut *conn,
        tenant,
        link.conversation_id,
        card_id,
        run_id,
        answer.trim(),
    )
    .await
    .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let Some(turn) = turn else {
        return Ok(());
    };
    let event = store::copilot::conversation_turn_event(&turn, Some(card_id), Some(run_id));
    store::outbox::append(&mut *conn, tenant, &event)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))
}

/// S7.2: finish a failed run and, when it answers a board question, write the failure back to
/// the asking conversation in the same transaction.
///
/// A failed bound run on a linked ask used to leave the question hanging silently. The failure
/// answer goes through the same [`write_back_ask_answer_tx`] helper (idempotent on the run id,
/// same `conversation:{id}` event), so a retried completion still writes at most one answer.
async fn finish_failed_with_ask(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
    card_id: Option<Uuid>,
    error_class: &str,
    detail: &str,
) -> Result<(), ExecutorFailure> {
    finish_failed(conn, tenant, app_key, run_id, error_class, detail).await?;
    let answer = format!("The agent could not answer: {error_class}: {detail}");
    write_back_ask_answer_tx(conn, tenant, run_id, card_id, &answer).await
}

/// The class a typed refusal from the loop records.
fn internal_class(error: &ActionError) -> String {
    match error.code {
        "agent.turn_limit"
        | "agent.tool_limit"
        | "agent.timeout"
        | "agent.depth_limit"
        | "capability_not_ready"
        | "tool_not_ready" => error.code.to_owned(),
        _ => "internal_agent.failed".to_owned(),
    }
}

async fn finish_step_failed(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    detail: &str,
) -> Result<(), ExecutorFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    store::workflow::run::finish_step_tx(
        &mut tx,
        tenant,
        run_id,
        1,
        1,
        "failed",
        &json!({}),
        None,
        None,
        Some(detail),
    )
    .await
    .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    tx.commit()
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// Evaluate the configured `gate.precheck` policy over the draft.
///
/// No policy → no laya call and `run_step.judge = {decision: "no_policy"}`. A policy → one
/// `laya.judge` call and one `ladder.evaluate` decision row; an outage follows the policy's
/// `fail_policy` and never records a counterfactual decision.
#[allow(clippy::too_many_arguments)]
async fn decide(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run: &store::run::RunContext,
    anatomy: &conveyor_domain::organisation::ReleaseAnatomy,
    binding: &store::organisation::BindingRow,
    out: &crate::workflow::agent::AgentRunOut,
    document_id: Option<&str>,
    prefix: &str,
) -> Result<Gate, ExecutorFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let policy =
        store::ladder::effective_policy_tx(&mut tx, tenant, GATE_KIND, anatomy.gate.as_deref())
            .await
            .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    tx.commit()
        .await
        .map_err(|error| ExecutorFailure::retryable(format!("database: {error}")))?;
    let Some(policy) = policy else {
        return Ok(Gate {
            judge: json!({ "decision": "no_policy", "kind": GATE_KIND }),
            refusal: None,
            escalation: None,
            decision_id: None,
            apply: false,
        });
    };
    // Readiness proved both of these above; re-reading them here cannot fail.
    let Some(threshold) = policy.threshold() else {
        return Err(ExecutorFailure::permanent(
            "the effective gate.precheck policy lost its threshold",
        ));
    };
    let laya_config = policy
        .laya_config
        .as_ref()
        .ok_or_else(|| ExecutorFailure::permanent("the policy lost its laya config"))?;
    let fail_policy = policy
        .fail_policy()
        .map_err(|error| ExecutorFailure::permanent(format!("the policy is unusable: {error}")))?;
    let action = policy
        .action()
        .map_err(|error| ExecutorFailure::permanent(format!("the policy is unusable: {error}")))?;
    // `on_accept` is validated at authoring (`422 invalid_policy_meta`); absent means `park`.
    let apply = policy.policy.meta.get("on_accept").and_then(Value::as_str) == Some("apply");
    // The agent's own principal when it has one; the tenant's first active human only as the
    // pre-backfill fallback (CONTRACT §17).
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
    let Some(actor_id) = actor_id else {
        return Err(ExecutorFailure::permanent(
            "the tenant has no active member for the laya call to act as",
        ));
    };

    // The ladder owns the case: it builds the wire document from the policy rows and, at
    // `ladder.evaluate`, rebuilds that document from the same rows and requires the answer to
    // come from a `laya.classify` replay of EXACTLY that body (S06's verified-answer rule).
    // An executor-authored judge document can never hash to the ladder's, so the gate path is
    // prepare → classify → evaluate, and the classify key is what evaluate verifies.
    // The case also carries the same release Request the prompt rendered (S21 step 8, CONTRACT
    // §26): one builder (`release_request`) feeds both, so L1 and L2 cannot disagree.
    let case_facts = json!({
        "request": conveyor_domain::prompt::release_request(anatomy),
        "run_id": run.id,
        "card_id": run.card_id,
        "release_hash": binding.release_hash,
        "output": out.output,
        "turns": out.turns,
    });
    // `fire_when` decides whether the gate is asked at all. Not fired: no call, no decision, and
    // the step proceeds — the policy said this case is not its business. Its predicates address
    // the same fact document `ladder.prepare` is handed, so both read one case.
    let fires = match &policy.policy.fire_when {
        None => true,
        Some(value) => conveyor_domain::ladder::FireWhen::parse(value)
            .map_err(|error| {
                ExecutorFailure::permanent(format!(
                    "the gate policy's fire_when is invalid: {error}"
                ))
            })?
            .is_none_or(|expression| {
                expression.fires(GATE_KIND, anatomy.gate.as_deref(), &case_facts)
            }),
    };
    if !fires {
        return Ok(Gate {
            judge: json!({
                "decision": "not_required",
                "kind": GATE_KIND,
                "fire_when": "does not hold",
            }),
            refusal: None,
            escalation: None,
            decision_id: None,
            apply: false,
        });
    }
    let prepared = invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            action: "ladder.prepare".to_owned(),
            input: json!({
                "kind": GATE_KIND,
                "gate": anatomy.gate,
                "question": judge::JUDGE_QUESTION,
                "input": case_facts,
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id,
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("internal_agent:{}:prepare", run.id)),
            trace_id: Some(format!("run:{}", run.id)),
            depth: 1,
            app_key: app_key.to_owned(),
            usage: None,
            credential_alias: None,
        },
    )
    .await;
    let request = match prepared {
        Ok(outcome) if outcome.status == 200 || outcome.status == 201 => outcome
            .body
            .get("output")
            .and_then(|output| output.get("request"))
            .cloned()
            .ok_or_else(|| {
                ExecutorFailure::permanent("ladder.prepare answered no wire document")
            })?,
        Ok(outcome) => {
            // A policy with no usable pins is a configuration fault, not a passing gate.
            tracing::warn!(
                status = outcome.status,
                "internal_agent: the ladder could not prepare the case"
            );
            return Err(ExecutorFailure::permanent(
                "ladder.prepare refused the gate case",
            ));
        }
        Err(error) => {
            return Err(ExecutorFailure::retryable(format!(
                "ladder.prepare: {}: {}",
                error.code, error.detail
            )));
        }
    };
    let classify_key = format!("{prefix}:classify");
    // SPEC_V2 §10.2: the tenant's configured laya budget bounds this classify call; the
    // invoker caps it at the action's own 3 s hard budget, so the override can only lower it.
    let laya_timeout_ms = u64::try_from(laya_config.timeout_ms).ok();
    let started = std::time::Instant::now();
    let judged = invoke_with_timeout(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            action: "laya.classify".to_owned(),
            input: request.clone(),
            precondition: None,
            idempotency_key: Some(classify_key.clone()),
            approval_id: None,
            actor_id,
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("internal_agent:{}:classify", run.id)),
            trace_id: Some(format!("run:{}", run.id)),
            depth: 1,
            app_key: app_key.to_owned(),
            usage: None,
            credential_alias: None,
        },
        laya_timeout_ms,
        crate::build::BuildIdentity::from_env(),
        crate::sources::IntegrationSources::from_env(),
    )
    .await;
    let latency_ms = i32::try_from(started.elapsed().as_millis()).ok();
    let verdict = match judged {
        Err(error) if error.status >= 500 => None,
        Err(error) => {
            // A 4xx from laya is an outage too: only a readable verdict can decide.
            tracing::warn!(code = %error.code, "internal_agent: the laya call refused the request");
            None
        }
        Ok(outcome) => {
            let answer = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            // The ladder's parser, not the judge's: `ladder.prepare` keys its questions
            // `decision` and `ladder.evaluate` re-reads the stored answer the same way.
            match crate::ladder::laya::parse_answer(&request, &answer) {
                Ok(verdict) => Some(verdict),
                Err(error) => {
                    tracing::warn!(%error, "internal_agent: unreadable laya verdict");
                    None
                }
            }
        }
    };

    let Some(verdict) = verdict else {
        let outcome = unavailable(fail_policy, action);
        let note = (fail_policy == FailPolicy::Open && action == FailAction::Annotate)
            .then(|| "laya unavailable: the laya judge did not decide".to_owned());
        let judge_doc = json!({
            "decision": "unavailable",
            "outcome": outcome_str(outcome),
            "fail_policy": fail_policy.as_str(),
            "action": action.as_str(),
            "threshold": threshold,
            "policy_id": policy.policy.id.to_string(),
            "laya_config_id": laya_config.id.to_string(),
            "latency_ms": latency_ms,
        });
        // §7.2 (v1-w1c-5): the outage is an outcome, not an absent decision. The ladder's own
        // `ladder.evaluate` never runs on this path, so the row is recorded here — in its own
        // transaction, with the same fail_policy/action/note payload the invocation boundary
        // records for a refused `ladder.evaluate`.
        let mut decision_meta = judge_doc.clone();
        if let Some(meta) = decision_meta.as_object_mut() {
            meta.insert("run_id".to_owned(), json!(run.id));
            meta.insert("card_id".to_owned(), json!(run.card_id));
            meta.insert("job_binding_id".to_owned(), json!(binding.id));
            meta.insert("release_hash".to_owned(), json!(binding.release_hash));
            meta.insert("draft_document_id".to_owned(), json!(document_id));
            if let Some(note) = note.as_ref() {
                meta.insert("note".to_owned(), json!(note));
            }
        }
        let outage = GateUnavailable {
            fail_policy,
            action,
            outcome,
            note,
            policy_id: policy.policy.id,
            policy_version: Some(policy.policy.version),
            policy_refinement_id: policy.refinement.as_ref().map(|row| row.id),
            refinement_version: policy.refinement.as_ref().map(|row| row.version),
            laya_config_id: Some(laya_config.id),
            laya_config_version: Some(laya_config.version),
            input_hash: hash_value(&request),
        };
        record_unavailable_decision(
            pool,
            tenant,
            &outage,
            GATE_KIND,
            judge::JUDGE_QUESTION,
            Some(run.project_id),
            run.card_id,
            decision_meta,
            "service",
            Some(actor_id),
        )
        .await;
        // An open gate whose configured action is handover parks the draft for a person; a
        // refused outcome (closed, or block) fails closed with `gate_unavailable`.
        let escalation = matches!(outcome, Outcome::Escalated).then_some(Escalation {
            threshold,
            policy_id: policy.policy.id,
            laya_config_id: laya_config.id,
        });
        return Ok(Gate {
            judge: judge_doc,
            refusal: if escalation.is_some() {
                None
            } else {
                refusal_for(outcome, "gate_unavailable", "the laya judge did not decide")
            },
            escalation,
            decision_id: None,
            apply: false,
        });
    };

    let answer = verdict.answer.as_str();
    let confidence = verdict.confidence;
    let evaluated = invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            action: "ladder.evaluate".to_owned(),
            input: json!({
                "kind": GATE_KIND,
                "gate": anatomy.gate,
                "project_id": run.project_id,
                "card_id": run.card_id,
                "question": judge::JUDGE_QUESTION,
                "input": case_facts,
                "laya_key": classify_key,
                "meta": {
                    "run_id": run.id,
                    "job_binding_id": binding.id,
                    "release_hash": binding.release_hash,
                    "draft_document_id": document_id,
                    "prompt_ref": out.prompt_ref,
                    "prompt_sha256": out.prompt_sha256,
                    "model_ref": anatomy.model_ref,
                },
            }),
            precondition: None,
            idempotency_key: Some(format!("{prefix}:decision")),
            approval_id: None,
            actor_id,
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("internal_agent:{}:decision", run.id)),
            trace_id: Some(format!("run:{}", run.id)),
            depth: 1,
            app_key: app_key.to_owned(),
            usage: None,
            credential_alias: None,
        },
    )
    .await;
    let (decision_id, outcome) = match evaluated {
        Ok(outcome) => {
            let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
            let decision_id = output.get("id").and_then(Value::as_str).map(str::to_owned);
            let recorded = output
                .get("outcome")
                .and_then(Value::as_str)
                .map(str::to_owned);
            (decision_id, recorded)
        }
        Err(error) => {
            // The verdict was readable but the ladder refused to record it: an infrastructure
            // fault, not a decision. Retry rather than invent an outcome.
            return Err(ExecutorFailure::retryable(format!(
                "ladder.evaluate: {}: {}",
                error.code, error.detail
            )));
        }
    };
    let outcome = match outcome.as_deref() {
        Some("accepted") => Outcome::Accepted,
        Some("refused") => Outcome::Refused,
        Some("escalated") => Outcome::Escalated,
        other => {
            return Err(ExecutorFailure::retryable(format!(
                "ladder.evaluate answered an unknown outcome {other:?}"
            )));
        }
    };
    let recorded_decision = decision_id
        .as_deref()
        .and_then(|raw| Uuid::parse_str(raw).ok());
    let judge_doc = json!({
        "decision": outcome_str(outcome),
        "decision_id": decision_id,
        "answer": answer,
        "confidence": confidence,
        "threshold": threshold,
        "policy_id": policy.policy.id.to_string(),
        "laya_config_id": laya_config.id.to_string(),
        "latency_ms": latency_ms,
    });
    let refusal = match outcome {
        Outcome::Accepted => None,
        Outcome::Refused => Some(Refusal {
            class: "laya_refused".to_owned(),
            detail: format!(
                "the gate refused the draft (confidence {confidence:.3} < threshold {threshold:.3})"
            ),
        }),
        Outcome::Escalated => None,
    };
    let escalation = matches!(outcome, Outcome::Escalated).then_some(Escalation {
        threshold,
        policy_id: policy.policy.id,
        laya_config_id: laya_config.id,
    });
    Ok(Gate {
        judge: judge_doc,
        refusal,
        escalation,
        decision_id: recorded_decision,
        apply,
    })
}

fn outcome_str(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Accepted => "accepted",
        Outcome::Refused => "refused",
        Outcome::Escalated => "escalated",
    }
}

fn refusal_for(outcome: Outcome, class: &str, detail: &str) -> Option<Refusal> {
    match outcome {
        Outcome::Accepted => None,
        Outcome::Refused | Outcome::Escalated => Some(Refusal {
            class: class.to_owned(),
            detail: detail.to_owned(),
        }),
    }
}
