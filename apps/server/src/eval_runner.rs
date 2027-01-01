#![forbid(unsafe_code)]
//! The case driver — one `(case, rep)` end to end (S19 Part B steps 8–12; CONTRACT §20).
//!
//! One job, one slot. The four properties the slice names are enforced here rather than
//! documented here:
//!
//! 1. **`deadline_at` is a total ceiling** ([`CaseDeadline`]), fixed when the attempt starts.
//! 2. **Jittered backoff with the attempt visible** — the returned [`JobFailure`] carries the
//!    eval's own [`RetryPolicy::backoff_jittered`], and the attempt number is written to
//!    `eval_attempt_error` before the job is retried.
//! 3. **Strict-per-attempt scoring** — one attempt's numbers reach the row.
//! 4. **A failure class on every failed attempt** — [`FailureClass`], by whose fault it was.
//!
//! Two rules are structural rather than careful:
//!
//! - **A failed attempt never writes the slot.** The result row is only written once a scorable
//!   output and its grade exist; every other path writes `eval_attempt_error` and leaves the
//!   `(case, rep)` slot empty, so a resume re-runs exactly the attempts that produced nothing.
//! - **The answer key is read after the call, by the grader.** The case is loaded with
//!   [`get_case_tx`], whose row type has no `expected`; the key arrives separately, once the
//!   subject has already answered.
//!
//! The subject is invoked through the ordinary engine as a **service** principal holding
//! `KataExecutor` — the one tenant-admin role that deliberately lacks `evals:approve`. An eval
//! whose `entry_action` were a sign-off action is therefore refused by the same predicate that
//! stops any machine from signing, not by a rule written here.

use std::str::FromStr;
use std::time::Duration;

use chrono::Utc;
use conveyor_actions::eval::runs::{CASE_JOB_KIND, REGRADE_JOB_KIND};
use conveyor_actions::invoke::{Authority, HandlerCtx, InvokeRequest, UsageContext, invoke};
use conveyor_actions::prompt::{
    PromptError, compile_for_audit_with_manifest, compile_for_eval_with_manifest,
    eval_input_has_prompt_facts, prompt_facts_from_eval_input,
};
use conveyor_actions::registry::registry;
use conveyor_actions::workflow::agent::run_step;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::eval::{
    CaseDeadline, FailureClass, GraderKind, RetryPolicy, SubjectInput, SubjectKind,
    grade_programmatic, served_model_matches, subject_request,
};
use conveyor_domain::inference::CallerKind;
use conveyor_store as store;
use conveyor_store::eval::{NewAttemptError, NewCaseResult, NewTrace};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::worker::JobFailure;

/// The wall-clock ceiling for one attempt.
///
/// ⛔ A **total** ceiling, not an inactivity timer: a stream that emits keepalives forever still
/// expires when it was always going to. The action's own `timeout_ms` bounds the engine call
/// inside it; this bounds the whole attempt, including grading.
pub const EVAL_CASE_TIMEOUT: Duration = Duration::from_secs(300);

/// How many attempts a slot gets.
/// The default policy is 5 attempts; the literal is here because `default()` is not `const`.
const MAX_ATTEMPTS: u32 = 5;

/// How many times [`grade_and_record`] attempts the slot-writing transaction.
///
/// The subject and judge calls have already been paid for when this transaction runs, so a
/// transient outbox/commit fault is retried here without re-buying them.
const RECORD_ATTEMPTS: u32 = 3;

/// The base delay between slot-writing attempts (`attempt ×` this).
const RECORD_RETRY_DELAY: Duration = Duration::from_millis(50);

/// Run one `(case, rep)` of one run.
///
/// Returns `Ok(())` when the slot is filled, already filled, or the run is no longer running —
/// the job succeeded in every one of those cases. A failure is a [`JobFailure`] carrying the
/// class's message and the eval's own jittered backoff.
pub async fn run_case(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    run_id: Uuid,
    case_id: Uuid,
    rep: i32,
) -> Result<(), JobFailure> {
    let attempt = next_attempt(pool, tenant, run_id, case_id, rep).await?;

    // ── read the slot, before anything is called ────────────────────────────────────────
    //
    // One snapshot, so the digest names the content this case came from.
    let (run, eval, case, instrument_digest) = {
        let mut tx = store::begin_scoped_snapshot(pool, tenant)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        let run = store::eval::get_run_tx(&mut tx, tenant, run_id)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let eval = store::eval::get_eval_tx(&mut tx, tenant, run.eval_id)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let case = store::eval::get_case_tx(&mut tx, tenant, case_id)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let digest = read_digest(&mut tx, tenant, run.version_id).await?;
        tx.commit()
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        (run, eval, case, digest)
    };

    // A cancelled or finished run drains its queued jobs as no-ops.
    if run.status.stops_cases() {
        tracing::debug!(run = %run_id, "the run is no longer accepting cases");
        return Ok(());
    }
    if already_filled(pool, tenant, run_id, case_id, rep).await? {
        return Ok(());
    }

    let deadline = CaseDeadline::starting(Utc::now(), EVAL_CASE_TIMEOUT);
    let started = std::time::Instant::now();

    // ── build the request from the input alone ─────────────────────────────────────────
    let request = match subject_request(
        &SubjectInput { input: &case.input },
        &eval.inputs_schema,
        eval.model_ref.as_deref(),
    ) {
        Ok(request) => request,
        Err(error) => {
            return fail(
                pool,
                tenant,
                &Slot {
                    run_id,
                    case_id,
                    rep,
                    attempt,
                },
                FailureClass::Harness,
                error.to_string(),
                None,
                None,
                None,
                deadline,
            )
            .await;
        }
    };

    // ── the subject ────────────────────────────────────────────────────────────────────
    //
    // A prompt subject compiles its pinned recipe (honouring the round's `environment.prompt`
    // snapshot) before any call, so a fact-bearing or unresolved recipe is refused by name with
    // no model call and no slot written. Every other subject sends the case request as built.
    let (request, prompt_identity) = if eval.subject_kind == SubjectKind::Prompt {
        match prompt_subject_request(
            pool,
            tenant,
            &eval,
            &run.environment,
            &case.input,
            &request,
            run_id,
            case_id,
            rep,
            attempt,
        )
        .await
        {
            Ok((request, identity)) => (request, Some(identity)),
            Err((class, detail)) => {
                return fail(
                    pool,
                    tenant,
                    &Slot {
                        run_id,
                        case_id,
                        rep,
                        attempt,
                    },
                    class,
                    detail,
                    None,
                    None,
                    None,
                    deadline,
                )
                .await;
            }
        }
    } else {
        (request, None)
    };

    // `agent_run` runs through the one loop the step executors drive (`run_step`); its handler
    // deliberately refuses a direct invocation (CONTRACT §17). Every other subject is an
    // ordinary action and goes through `invoke`.
    let slot = Slot {
        run_id,
        case_id,
        rep,
        attempt,
    };
    let (output, invocation_id, tool_calls) = match call_subject(
        pool,
        tenant,
        app_key,
        &slot,
        &eval,
        &request,
        prompt_identity.as_ref(),
        deadline,
    )
    .await
    {
        Ok(result) => result,
        Err((class, detail, served)) => {
            return fail(
                pool,
                tenant,
                &slot,
                class,
                detail,
                served.as_deref(),
                None,
                None,
                deadline,
            )
            .await;
        }
    };

    // ⛔ The model comes from the RESPONSE, never from the config.
    let served = output
        .get("model")
        .and_then(Value::as_str)
        .map(str::to_owned);
    // One let-chain, not a nested `if`: the config names a model AND the response names another.
    // The bindings here shadow the outer `served` only for this block, so the `let Some(served)`
    // below still reads the response's own value.
    if let (Some(configured), Some(served)) = (eval.model_ref.as_deref(), served.as_deref())
        && !served_model_matches(configured, served)
    {
        return fail(
            pool,
            tenant,
            &Slot {
                run_id,
                case_id,
                rep,
                attempt,
            },
            FailureClass::ServedModelMismatch,
            format!("the response was served by {served:?}, not {configured:?}"),
            Some(served),
            None,
            None,
            deadline,
        )
        .await;
    }
    let Some(served) = served else {
        return fail(
            pool,
            tenant,
            &Slot {
                run_id,
                case_id,
                rep,
                attempt,
            },
            FailureClass::Harness,
            "the response names no model, so the row cannot say what produced it".to_owned(),
            None,
            None,
            None,
            deadline,
        )
        .await;
    };

    if deadline.is_expired(Utc::now()) {
        return fail(
            pool,
            tenant,
            &Slot {
                run_id,
                case_id,
                rep,
                attempt,
            },
            FailureClass::Timeout,
            format!(
                "the attempt ran past its {}s ceiling",
                EVAL_CASE_TIMEOUT.as_secs()
            ),
            Some(&served),
            None,
            Some(deadline),
            deadline,
        )
        .await;
    }

    // ── grade, reading the answer key only now ─────────────────────────────────────────
    //
    // The loop lives in [`grade_and_record`] so that a regrade — which grades a *stored* output
    // against the eval's current version — runs the same four grader kinds and writes the same
    // two rows. This call is the only path a fresh measurement takes.
    let turns = synthesise_turns(&request, &output);
    let usage = output.get("usage").cloned().unwrap_or_else(|| json!({}));
    let latency_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);
    grade_and_record(
        pool,
        app_key,
        tenant,
        GradeRequest {
            run_id,
            case_id,
            rep,
            attempt,
            version_id: run.version_id,
            instrument_digest: &instrument_digest,
            case_input: &case.input,
            output: &output,
            turns: &turns,
            model: &served,
            // The `completions.create` output is the router's document, whose reason is
            // `choices[0].finish_reason` (the same shape `count_tool_calls` reads).
            stop_reason: output
                .get("choices")
                .and_then(Value::as_array)
                .and_then(|choices| choices.first())
                .and_then(|choice| choice.get("finish_reason"))
                .and_then(Value::as_str),
            usage: &usage,
            latency_ms,
            tool_calls,
            action_invocation_id: invocation_id,
            subject_run_id: output
                .get("run_id")
                .and_then(Value::as_str)
                .and_then(parse_uuid),
            action: CASE_JOB_KIND,
        },
        deadline,
    )
    .await
}

/// The compiled pinned recipe identity a prompt subject's ledger call carries.
struct PromptIdentity {
    /// `<key>@<version>` — the compiled recipe pin, never a synthetic label.
    prompt_ref: String,
    /// The recipe's version within its key.
    prompt_version: String,
    /// SHA-256 of the compiled prompt text.
    prompt_sha256: String,
}

/// Compile a prompt subject's pinned recipe and build its `completions.create` request.
///
/// `environment.prompt` is the round's snapshot (the climb's bound target when one exists);
/// `eval.prompt_ref` is the fallback for an ordinary start. Literal all-`System` recipes keep the
/// audit compiler. A fact-bearing recipe compiles only when the case input carries `prompt_facts`
/// (via `compile_for_eval_with_manifest`, which also accepts a `draft` candidate version); with no
/// facts supplied its `AuditNeedsRunFacts` refusal stays the typed
/// `prompt_fact_bearing_unsupported` error.
///
/// A successful compile records its context manifest anchored to the eval run with the
/// `(case, rep, attempt)` slot **before** the model call (AP-07/AP-08). A refusal or compile
/// error never records one, and a manifest write failure fails the attempt without calling the
/// model.
#[allow(clippy::too_many_arguments)]
async fn prompt_subject_request(
    pool: &PgPool,
    tenant: TenantId,
    eval: &store::eval::Eval,
    environment: &Value,
    case_input: &str,
    base: &Value,
    run_id: Uuid,
    case_id: Uuid,
    rep: i32,
    attempt: i32,
) -> Result<(Value, PromptIdentity), (FailureClass, String)> {
    let pin = environment
        .get("prompt")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|pin| !pin.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            eval.prompt_ref
                .as_deref()
                .map(str::trim)
                .filter(|pin| !pin.is_empty())
                .map(str::to_owned)
        })
        .ok_or_else(|| {
            (
                FailureClass::Harness,
                "prompt_unresolved: the prompt subject names no prompt_ref".to_owned(),
            )
        })?;
    let case_value: Value = serde_json::from_str(case_input.trim()).unwrap_or(Value::Null);
    let supplied_facts =
        eval_input_has_prompt_facts(&case_value).then(|| prompt_facts_from_eval_input(&case_value));
    let compiled = match compile_for_audit_with_manifest(pool, tenant, &pin).await {
        Ok(compiled) => compiled,
        Err(error @ PromptError::AuditNeedsRunFacts { .. }) => match supplied_facts {
            Some(facts) => compile_for_eval_with_manifest(pool, tenant, &pin, facts)
                .await
                .map_err(prompt_compile_failure)?,
            None => return Err(prompt_compile_failure(error)),
        },
        // A draft version is a hillclimb candidate: the audit compiler refuses non-active pins,
        // while the eval compiler accepts active or draft and still refuses retired.
        Err(PromptError::Retired { ref status, .. }) if status.as_str() == "draft" => {
            match supplied_facts {
                Some(facts) => compile_for_eval_with_manifest(pool, tenant, &pin, facts)
                    .await
                    .map_err(prompt_compile_failure)?,
                None => {
                    let fact_bearing = conveyor_actions::prompt::prompt_has_non_system_sections(
                        pool, tenant, &pin,
                    )
                    .await
                    .map_err(prompt_compile_failure)?;
                    if fact_bearing {
                        return Err((
                            FailureClass::Harness,
                            format!(
                                "prompt_fact_bearing_unsupported: prompt {pin:?} carries fact-bearing sections and the eval case supplies no prompt_facts"
                            ),
                        ));
                    }
                    compile_for_eval_with_manifest(
                        pool,
                        tenant,
                        &pin,
                        conveyor_domain::prompt::PromptFacts::default(),
                    )
                    .await
                    .map_err(prompt_compile_failure)?
                }
            }
        }
        Err(error) => return Err(prompt_compile_failure(error)),
    };
    let conveyor_actions::prompt::CompiledWithManifest { prompt, manifest } = compiled;
    let identity = PromptIdentity {
        prompt_ref: format!("{}@{}", prompt.key, prompt.version),
        prompt_version: prompt.version.clone(),
        prompt_sha256: prompt.sha256.clone(),
    };
    let request = completions_request(base, &prompt.text)?;
    let model_ref = request
        .get("model")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .or_else(|| eval.model_ref.clone());
    let manifest_failure = |error: store::context_manifest::ContextManifestError| match error {
        // A slot already recorded with a different prompt identity is a configuration conflict,
        // not a transient service fault: retrying the same attempt would hit the same row.
        conflict @ store::context_manifest::ContextManifestError::EvalSlotConflict { .. } => (
            FailureClass::Harness,
            format!("context_manifest_conflict: {conflict}"),
        ),
        store::context_manifest::ContextManifestError::Database(error)
            if is_unique_violation(&error) =>
        {
            (
                FailureClass::Harness,
                format!("context_manifest_conflict: database: {error}"),
            )
        }
        store::context_manifest::ContextManifestError::Database(error) => (
            FailureClass::Serving,
            format!("context_manifest_write_failed: database: {error}"),
        ),
        other => (
            FailureClass::Harness,
            format!("context_manifest_write_failed: {other}"),
        ),
    };
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(|error| {
        (
            FailureClass::Serving,
            format!("context_manifest_write_failed: database: {error}"),
        )
    })?;
    let call = store::context_manifest::NewContextCall {
        run_step_id: None,
        action: "eval.prompt_subject",
        prompt_ref: &identity.prompt_ref,
        prompt_version: &identity.prompt_version,
        prompt_sha256: &identity.prompt_sha256,
        model_ref: model_ref.as_deref(),
        eligible_sources: manifest.eligible_sources,
        eligible_memory: manifest.eligible_memory,
        entries: manifest.entries,
        policy: manifest.policy,
        budget: manifest.budget,
        reconstructable: manifest.reconstructable,
        missing: manifest.missing,
        eval_case_id: Some(case_id),
        eval_rep: Some(rep),
        eval_attempt: Some(attempt),
    };
    store::context_manifest::record_anchor_call_tx(
        &mut tx,
        tenant,
        store::context_manifest::ContextAnchor::EvalRun(run_id),
        &call,
    )
    .await
    .map_err(manifest_failure)?;
    tx.commit().await.map_err(|error| {
        (
            FailureClass::Serving,
            format!("context_manifest_write_failed: database: {error}"),
        )
    })?;
    Ok((request, identity))
}

/// Whether a database error is a unique-constraint refusal (SQLSTATE 23505).
fn is_unique_violation(error: &sqlx::Error) -> bool {
    matches!(
        error,
        sqlx::Error::Database(database) if database.code().as_deref() == Some("23505")
    )
}

/// Map a prompt-compile refusal onto the eval's failure class and a typed detail code.
fn prompt_compile_failure(error: PromptError) -> (FailureClass, String) {
    let code = match &error {
        PromptError::InvalidRef(_) => "prompt_invalid_ref",
        PromptError::Unresolved(_) => "prompt_unresolved",
        PromptError::Retired { .. } => "prompt_retired",
        PromptError::MissingSource { .. } => "prompt_missing_source",
        PromptError::AuditNeedsRunFacts { .. } => "prompt_fact_bearing_unsupported",
        PromptError::Empty(_) => "prompt_empty",
        PromptError::BudgetExceeded { .. } => "prompt_over_budget",
        PromptError::PrepareRefused { .. } => "prompt_prepare_refused",
        PromptError::Store(_) => "prompt_store_error",
        PromptError::Knowledge(_) => "prompt_knowledge_error",
        PromptError::SeatNoPromptRef { .. } => "prompt_seat_no_prompt_ref",
    };
    let class = if matches!(&error, PromptError::Store(_)) {
        FailureClass::Serving
    } else {
        FailureClass::Harness
    };
    (class, format!("{code}: {error}"))
}

/// Turn a case request into the `completions.create` body with the compiled recipe as the system
/// turn.
fn completions_request(base: &Value, system: &str) -> Result<Value, (FailureClass, String)> {
    let mut object = match base {
        Value::Object(object) => object.clone(),
        _ => {
            return Err((
                FailureClass::Harness,
                "prompt_request_invalid: the case request is not an object".to_owned(),
            ));
        }
    };
    let messages_field = object.remove("messages");
    let input_field = object.remove("input");
    let mut messages = vec![json!({"role": "system", "content": system})];
    match messages_field {
        Some(Value::Array(existing)) => messages.extend(existing),
        Some(Value::Null) | None => {
            let Some(input) = input_field else {
                return Err((
                    FailureClass::Harness,
                    "prompt_request_invalid: the case input must carry `messages` or `input`"
                        .to_owned(),
                ));
            };
            let content = match input {
                Value::String(text) => text,
                other => other.to_string(),
            };
            messages.push(json!({"role": "user", "content": content}));
        }
        Some(_) => {
            return Err((
                FailureClass::Harness,
                "prompt_request_invalid: `messages` must be an array".to_owned(),
            ));
        }
    }
    object.insert("messages".to_owned(), Value::Array(messages));
    Ok(Value::Object(object))
}

/// Invoke the subject and return `(output document, action invocation id, tool-call count)`.
///
/// The action path is unchanged: the eval's `entry_action` is invoked through the ordinary
/// engine, and a failure is returned as the class the caller records. The `agent_run` path is the
/// executor-backed adapter; it returns no action invocation id because the loop's calls are
/// `agent.run`'s own. A `prompt` subject calls `completions.create` with the compiled recipe's
/// `prompt_ref`/`prompt_version`/`prompt_sha256` on the ledger row.
#[allow(clippy::too_many_arguments)]
async fn call_subject(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    slot: &Slot,
    eval: &store::eval::Eval,
    request: &Value,
    prompt_identity: Option<&PromptIdentity>,
    deadline: CaseDeadline,
) -> Result<(Value, Option<Uuid>, i32), (FailureClass, String, Option<String>)> {
    if eval.subject_kind == SubjectKind::AgentRun {
        return agent_subject(pool, tenant, app_key, slot, eval, request, deadline).await;
    }

    let (action, usage) = if eval.subject_kind == SubjectKind::Prompt {
        let Some(identity) = prompt_identity else {
            return Err((
                FailureClass::Harness,
                "prompt_identity_missing: the compiled prompt identity was not built".to_owned(),
                None,
            ));
        };
        (
            "completions.create".to_owned(),
            UsageContext {
                caller_kind: CallerKind::Eval,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: Some(slot.run_id),
                prompt_ref: Some(identity.prompt_ref.clone()),
                prompt_version: Some(identity.prompt_version.clone()),
                prompt_sha256: Some(identity.prompt_sha256.clone()),
                call_role: Some("subject".to_owned()),
                correlation_id: None,
                benchmark_case_id: None,
            },
        )
    } else {
        (
            eval.entry_action.clone(),
            UsageContext {
                caller_kind: CallerKind::Eval,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: Some(slot.run_id),
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                call_role: Some("subject".to_owned()),
                correlation_id: None,
                benchmark_case_id: None,
            },
        )
    };

    let outcome = invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            credential_alias: None,
            action,
            input: request.clone(),
            precondition: None,
            idempotency_key: Some(format!(
                "eval.case.run:{}:{}:{}",
                slot.run_id, slot.case_id, slot.rep
            )),
            approval_id: None,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!(
                "eval.case.run:{}:{}:{}",
                slot.run_id, slot.case_id, slot.rep
            )),
            trace_id: Some(format!("eval:{}", slot.run_id)),
            depth: 1,
            app_key: app_key.to_owned(),
            // D23's amendment (S19 §9): an eval's model call is attributed to the eval run, so the
            // ledger and `inference_usage.report` see the instrument that is measuring everything
            // else. The engine records it only when the subject action captures usage.
            usage: Some(usage),
        },
    )
    .await;

    let outcome = match outcome {
        Ok(outcome) => outcome,
        Err(error) => {
            return Err((
                FailureClass::from_status(error.status),
                format!("{}: {}", error.code, error.detail),
                None,
            ));
        }
    };
    if !(200..300).contains(&outcome.status) {
        return Err((
            FailureClass::from_status(outcome.status),
            format!("the subject answered {}", outcome.status),
            None,
        ));
    }
    let output = outcome.body.get("output").cloned().unwrap_or(Value::Null);
    let tool_calls = count_tool_calls(&output);
    Ok((output, outcome.invocation_id, tool_calls))
}

/// The executor-backed `agent_run` subject (S18 W11).
///
/// The loop is `run_step`'s, not `agent.run`'s refusing handler: the case input becomes the user
/// message, the eval's `model_ref` is the model, and the loop's final text is presented in the
/// completion shape the graders already read. The served model is read back from the inference
/// ledger, never copied from the configuration — the eval's own rule.
async fn agent_subject(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    slot: &Slot,
    eval: &store::eval::Eval,
    request: &Value,
    _deadline: CaseDeadline,
) -> Result<(Value, Option<Uuid>, i32), (FailureClass, String, Option<String>)> {
    let Some(model) = eval
        .model_ref
        .as_deref()
        .map(str::trim)
        .filter(|model| !model.is_empty())
    else {
        return Err((
            FailureClass::Harness,
            "an agent_run eval needs a model_ref".to_owned(),
            None,
        ));
    };
    let messages = match request.get("messages") {
        Some(messages @ Value::Array(_)) => messages.clone(),
        _ => {
            let content = request
                .get("input")
                .cloned()
                .unwrap_or_else(|| request.clone());
            json!([{"role": "user", "content": content}])
        }
    };
    let input = json!({
        "model": model,
        "messages": messages,
        "max_turns": 8,
        "timeout_ms": i64::try_from(EVAL_CASE_TIMEOUT.as_millis()).unwrap_or(i64::MAX),
    });
    let prefix = format!(
        "eval.case.run:{}:{}:{}",
        slot.run_id, slot.case_id, slot.rep
    );
    let out = match run_step(
        pool,
        tenant,
        slot.run_id,
        None,
        None,
        app_key,
        Some(&prefix),
        1,
        &input,
    )
    .await
    {
        Ok(out) => out,
        Err(error) => {
            return Err((
                FailureClass::from_status(error.status),
                format!("{}: {}", error.code, error.detail),
                None,
            ));
        }
    };
    let Some(served) = served_model(pool, tenant, slot.run_id).await else {
        return Err((
            FailureClass::Harness,
            "the agent loop recorded no served model".to_owned(),
            None,
        ));
    };
    let calls: Vec<Value> = out
        .tool_calls
        .iter()
        .map(|call| {
            json!({
                "id": call.id,
                "type": "function",
                "function": {"name": call.name, "arguments": "{}"},
            })
        })
        .collect();
    let count = i32::try_from(calls.len()).unwrap_or(i32::MAX);
    let output = json!({
        "model": served,
        "choices": [{
            "index": 0,
            "message": {
                "role": "assistant",
                "content": out.output,
                "tool_calls": calls,
            },
            "finish_reason": "stop",
        }],
        "usage": out.usage,
    });
    Ok((output, None, count))
}

/// The model the router actually served for this run's most recent call.
async fn served_model(pool: &PgPool, tenant: TenantId, run_id: Uuid) -> Option<String> {
    let mut tx = store::begin_scoped(pool, tenant).await.ok()?;
    let row: Option<Option<String>> = sqlx::query_scalar(
        "SELECT served_model FROM inference_call
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_optional(&mut *tx)
    .await
    .ok()?;
    tx.commit().await.ok()?;
    row.flatten()
}

/// Everything one slot needs in order to be graded and written.
///
/// The fields that differ between a measurement and a regrade are **provenance**, not behaviour:
/// a regrade's [`output`](Self::output) is the one the source run captured, its
/// [`usage`](Self::usage) is empty (the subject call was billed on the source run and the ledger
/// attributes it there), and its [`action`](Self::action) names the job that wrote it.
struct GradeRequest<'a> {
    run_id: Uuid,
    case_id: Uuid,
    rep: i32,
    attempt: i32,
    /// The instrument whose metrics grade this slot.
    version_id: Uuid,
    /// The version's digest from the snapshot `case_input` was read in.
    instrument_digest: &'a str,
    /// The case's input, as a judge prompt sees it.
    case_input: &'a str,
    /// The subject's output — the value every grader reads.
    output: &'a Value,
    /// The transcript stored for this slot.
    turns: &'a Value,
    /// `eval_case_result.model`; the column is NOT NULL.
    model: &'a str,
    /// Why the subject stopped, when it said.
    stop_reason: Option<&'a str>,
    usage: &'a Value,
    latency_ms: i32,
    tool_calls: i32,
    action_invocation_id: Option<Uuid>,
    subject_run_id: Option<Uuid>,
    /// `eval.case.run` or `eval.regrade`.
    action: &'static str,
}

/// Grade one slot and write its trace, its result and its `eval_result.recorded` event.
///
/// Every path that cannot produce a scorable grade goes through [`fail`], which appends an
/// `eval_attempt_error` and leaves the slot empty — a failed attempt never writes the result row,
/// so a resume re-runs exactly the slots that produced nothing.
async fn grade_and_record(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    request: GradeRequest<'_>,
    deadline: CaseDeadline,
) -> Result<(), JobFailure> {
    let GradeRequest {
        run_id,
        case_id,
        rep,
        attempt,
        version_id,
        instrument_digest,
        case_input,
        output,
        turns,
        model: served,
        stop_reason,
        usage,
        latency_ms,
        tool_calls,
        action_invocation_id,
        subject_run_id,
        action,
    } = request;

    // The answer key is read after the subject answered, and once — not once per metric. A
    // metric that needs no key never sees it. The digest comes from the same snapshot.
    let (metrics, expected, grading_digest) = {
        let mut tx = store::begin_scoped_snapshot(pool, tenant)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        let metrics = store::eval::list_metrics_tx(&mut tx, tenant, version_id)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let expected = store::eval::get_case_expected_tx(&mut tx, tenant, case_id)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let digest = read_digest(&mut tx, tenant, version_id).await?;
        (metrics, expected, digest)
    };
    if grading_digest != instrument_digest {
        // No other class fits better in the column's vocabulary, but unlike other `harness`
        // failures this one passes: the next attempt reads the content as it is then.
        let exhausted = attempt >= i32::try_from(MAX_ATTEMPTS).unwrap_or(i32::MAX);
        return fail(
            pool,
            tenant,
            &Slot {
                run_id,
                case_id,
                rep,
                attempt,
            },
            FailureClass::Harness,
            format!(
                "eval version {version_id} was edited while this case ran, so its question and \
                 its grading belong to different content"
            ),
            Some(served),
            None,
            None,
            deadline,
        )
        .await
        .map_err(|failure| JobFailure {
            permanent: exhausted,
            ..failure
        });
    }
    let grades = match grade_metrics(
        pool,
        app_key,
        tenant,
        &metrics,
        case_input,
        expected.as_ref(),
        output,
        Some(served),
        action,
        &format!("eval.judge:{run_id}:{case_id}:{rep}"),
        &format!("eval:{run_id}"),
        Some(run_id),
    )
    .await
    {
        Ok(grades) => grades,
        Err(failure) => {
            return fail(
                pool,
                tenant,
                &Slot {
                    run_id,
                    case_id,
                    rep,
                    attempt,
                },
                failure.class,
                failure.message,
                Some(served),
                None,
                None,
                deadline,
            )
            .await;
        }
    };
    let MetricGrades {
        grade,
        detail: explanation,
        pending_label,
        judge_model,
        judge_usage,
    } = grades;

    // ── write the slot: trace, result and event together, in one transaction ──────────
    //
    // The append failure propagates (and the transaction rolls back) rather than being dropped:
    // an unannounced result is a slot the world cannot see. The write transaction is retried
    // boundedly without repeating the already-paid subject/judge calls, and before each retry
    // the slot is probed so a commit whose acknowledgement was lost is recognised as success
    // rather than turned into a duplicate-key refusal.
    let status = if pending_label { "pending_label" } else { "ok" };
    let grade = Value::Object(grade);
    let explanation = Value::Object(explanation);
    let mut last_failure: Option<JobFailure> = None;

    for attempt in 1..=RECORD_ATTEMPTS {
        let write: Result<(), JobFailure> = async {
            let mut tx = store::begin_scoped(pool, tenant)
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            store::eval::insert_trace_tx(
                &mut tx,
                tenant,
                &NewTrace {
                    eval_run_id: run_id,
                    case_id,
                    rep,
                    turns,
                },
            )
            .await
            .map_err(|error| permanent(format!("the transcript was refused: {error}")))?;
            let result_id = store::eval::insert_case_result_tx(
                &mut tx,
                tenant,
                &NewCaseResult {
                    eval_run_id: run_id,
                    case_id,
                    rep,
                    status,
                    stop_reason,
                    grade: &grade,
                    explanation: &explanation,
                    model: served,
                    usage,
                    latency_ms,
                    tool_calls,
                    action_invocation_id,
                    subject_run_id,
                    judge_model: judge_model.as_deref(),
                    judge_usage: judge_usage.as_ref(),
                    // A human label is a person's judgement of one result; a regrade writes
                    // `pending_label` and a person labels the new row (`eval_results.label`).
                    human_score: None,
                    instrument_digest: Some(instrument_digest),
                },
            )
            .await
            .map_err(|error| permanent(format!("the result was refused: {error}")))?;

            // `eval_result.recorded` rides the same transaction as the row it announces.
            let ctx = service_ctx(tenant, app_key, action);
            conveyor_actions::board::events::append_raw_event(
                &mut tx,
                &ctx,
                &conveyor_actions::board::events::RawEvent {
                    topic: format!("eval_run:{run_id}"),
                    board_id: None,
                    aggregate_type: "eval_run",
                    aggregate_id: run_id,
                    event_type: conveyor_actions::eval::EVAL_RESULT_RECORDED,
                    payload: json!({"result_id": result_id, "case_id": case_id, "rep": rep, "status": status}),
                    data: json!({"result_id": result_id, "status": status}),
                    prev_data: Value::Null,
                },
            )
            .await
            .map_err(|error| {
                tracing::error!(
                    run = %run_id,
                    case = %case_id,
                    rep,
                    %error,
                    "appending the eval_result.recorded event failed"
                );
                JobFailure::retryable(format!("eval_result.recorded outbox: {error}"))
            })?;

            tx.commit()
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            Ok(())
        }
        .await;

        match write {
            Ok(()) => {
                tracing::info!(
                    run = %run_id,
                    case = %case_id,
                    rep,
                    action,
                    score = ?grade,
                    "eval case recorded"
                );
                return Ok(());
            }
            Err(failure) if failure.permanent => return Err(failure),
            Err(failure) => {
                tracing::error!(
                    run = %run_id,
                    case = %case_id,
                    rep,
                    attempt,
                    %failure,
                    "recording the eval case failed; retrying the write transaction"
                );
                // A commit whose acknowledgement was lost may already be durable: the slot
                // (and its event) landed with it.
                if already_filled(pool, tenant, run_id, case_id, rep).await? {
                    tracing::info!(
                        run = %run_id,
                        case = %case_id,
                        rep,
                        "the slot was already durable after a failed write acknowledgement"
                    );
                    return Ok(());
                }
                last_failure = Some(failure);
                if attempt < RECORD_ATTEMPTS {
                    tokio::time::sleep(RECORD_RETRY_DELAY * attempt).await;
                }
            }
        }
    }

    Err(last_failure.expect("RECORD_ATTEMPTS is at least one"))
}

/// What one pass of the grader loop produced: the two maps the rows carry, and the judge's
/// provenance.
pub(crate) struct MetricGrades {
    /// `{metric_key: score}` — the object `eval_case_result.grade` / `eval_grade.grade` holds.
    pub grade: serde_json::Map<String, Value>,
    /// `{metric_key: detail}` — the grader's per-metric evidence.
    pub detail: serde_json::Map<String, Value>,
    /// A `human` metric parked the row for a person's label.
    pub pending_label: bool,
    /// The judge's model, when a judge graded a metric (the last one wins).
    pub judge_model: Option<String>,
    /// The judge's token usage.
    pub judge_usage: Option<Value>,
}

/// Why the grader loop could not produce a complete grade.
#[derive(Clone, Debug)]
pub(crate) struct GradeFailure {
    /// Whose fault it was — a `grader` failure is not retried, a `serving` one is.
    pub class: FailureClass,
    /// The metric and the reason, in prose (`judge_is_subject` is carried verbatim).
    pub message: String,
}

impl GradeFailure {
    fn grader(message: String) -> Self {
        Self {
            class: FailureClass::Grader,
            message,
        }
    }
}

/// Grade one output against every metric of one instrument.
///
/// ⭐ **One loop, two callers.** [`grade_and_record`] (a run's `(case, rep)` slot) and the
/// `eval.grade` job (a process step's one output, migration 0036) must never disagree about what
/// a grade is, so the four grader kinds, the answer-key rule and the judge guard live here and
/// both callers own only their failure policy: a case appends an `eval_attempt_error` and
/// retries, a one-shot grade writes `failed` on its own row.
///
/// The judge is invoked through the ordinary engine **outside** the caller's transaction — a
/// model call inside it would hold row locks for the length of an inference.
///
/// `judge_eval_run_id` is the run the judge's spend belongs to; `None` for a one-shot
/// `eval.grade` that has no run. Without it the judge call is billed but the run's report cannot
/// see it.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn grade_metrics(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    metrics: &[store::eval::EvalMetric],
    case_input: &str,
    expected: Option<&Value>,
    output: &Value,
    subject_model: Option<&str>,
    action: &str,
    judge_request_id: &str,
    judge_trace_id: &str,
    judge_eval_run_id: Option<Uuid>,
) -> Result<MetricGrades, GradeFailure> {
    let mut grades = MetricGrades {
        grade: serde_json::Map::new(),
        detail: serde_json::Map::new(),
        pending_label: false,
        judge_model: None,
        judge_usage: None,
    };

    for metric in metrics {
        let kind = GraderKind::from_str(&metric.grader_kind).unwrap_or(GraderKind::None);
        match kind {
            GraderKind::None => continue,
            GraderKind::Human => {
                grades.pending_label = true;
            }
            GraderKind::Programmatic => {
                match grade_programmatic(&metric.key, &metric.grader, expected, output) {
                    Ok(scored) => {
                        grades.grade.insert(metric.key.clone(), json!(scored.score));
                        grades.detail.insert(metric.key.clone(), scored.detail);
                    }
                    Err(error) => {
                        return Err(GradeFailure::grader(format!("{}: {error}", metric.key)));
                    }
                }
            }
            judge @ (GraderKind::Rubric | GraderKind::Pairwise) => {
                let Some(model) = conveyor_actions::eval::graders::judge_model(&metric.grader)
                else {
                    return Err(GradeFailure::grader(format!(
                        "the metric {:?} calls a judge but names no judge_model",
                        metric.key
                    )));
                };
                if let Err(error) = conveyor_actions::eval::graders::assert_judge_is_not_subject(
                    subject_model,
                    Some(model),
                    action,
                ) {
                    // The machine code is carried into the evidence, not only the prose:
                    // `judge_is_subject` is what an operator greps for, and a message that says
                    // "the same model" in words alone is not a code.
                    return Err(GradeFailure::grader(format!(
                        "{}: {}: {}",
                        metric.key, error.code, error.detail
                    )));
                }
                let request = match conveyor_actions::eval::graders::judge_request(
                    judge,
                    &metric.key,
                    metric.rubric.as_deref(),
                    case_input,
                    expected,
                    output,
                    model,
                ) {
                    Ok(request) => request,
                    Err(error) => {
                        return Err(GradeFailure::grader(format!(
                            "{}: {}",
                            metric.key, error.detail
                        )));
                    }
                };
                match invoke_judge(
                    pool,
                    app_key,
                    tenant,
                    request,
                    judge_request_id,
                    judge_trace_id,
                    judge_eval_run_id,
                )
                .await
                {
                    Ok(body) => {
                        grades.judge_model = Some(model.to_owned());
                        grades.judge_usage = body.get("usage").cloned();
                        match conveyor_actions::eval::graders::grade_from_judge(&body) {
                            Ok(scored) => {
                                grades.grade.insert(metric.key.clone(), json!(scored.score));
                                grades.detail.insert(metric.key.clone(), scored.detail);
                            }
                            Err(error) => {
                                return Err(GradeFailure::grader(format!(
                                    "{}: {error}",
                                    metric.key
                                )));
                            }
                        }
                    }
                    Err(class) => {
                        return Err(GradeFailure {
                            class,
                            message: format!("{}: the judge call failed", metric.key),
                        });
                    }
                }
            }
        }
    }

    Ok(grades)
}

/// Regrade one **stored** slot under the target run's version.
///
/// The output is the one the source run captured, never a reconstruction: a slot with no
/// transcript, or with a transcript written before output capture, is skipped. The caller has
/// already counted those out (`not_regradable`) before enqueueing, so one arriving here means a
/// slot changed under us — it finishes quietly rather than grading a guess.
///
/// Nothing is re-invoked: no pipeline call, no subject spend. The only new cost is a judge call,
/// recorded in `judge_usage`.
#[allow(clippy::too_many_arguments)]
pub async fn regrade_case(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    run_id: Uuid,
    case_id: Uuid,
    rep: i32,
    source_run_id: Uuid,
    source_case_id: Uuid,
) -> Result<(), JobFailure> {
    let attempt = next_attempt(pool, tenant, run_id, case_id, rep).await?;

    let (run, case, source, trace, instrument_digest) = {
        let mut tx = store::begin_scoped_snapshot(pool, tenant)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        let run = store::eval::get_run_tx(&mut tx, tenant, run_id)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let case = store::eval::get_case_tx(&mut tx, tenant, case_id)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let source =
            store::eval::get_result_tx(&mut tx, tenant, source_run_id, source_case_id, rep)
                .await
                .map_err(|error| permanent(error.to_string()))?;
        let trace = store::eval::get_trace_tx(&mut tx, tenant, source_run_id, source_case_id, rep)
            .await
            .map_err(|error| permanent(error.to_string()))?;
        let digest = read_digest(&mut tx, tenant, run.version_id).await?;
        tx.commit()
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        (run, case, source, trace, digest)
    };

    if run.status.stops_cases() {
        tracing::debug!(run = %run_id, "the run is no longer accepting cases");
        return Ok(());
    }
    if already_filled(pool, tenant, run_id, case_id, rep).await? {
        return Ok(());
    }

    let Some(source) = source else {
        tracing::warn!(run = %run_id, case = %case_id, rep, "no stored result to regrade");
        return Ok(());
    };
    let Some(trace) = trace else {
        tracing::warn!(run = %run_id, case = %case_id, rep, "no source transcript to regrade");
        return Ok(());
    };
    let Some(output) = captured_output(&trace.turns) else {
        tracing::warn!(
            run = %run_id,
            case = %case_id,
            rep,
            "the source transcript did not capture an output; slot left empty"
        );
        return Ok(());
    };

    let deadline = CaseDeadline::starting(Utc::now(), EVAL_CASE_TIMEOUT);
    // The subject's tokens were billed on the source run, and the ledger attributes that call
    // to the source run; `usage` stays empty so this run claims no second subject cost. The
    // regrade's own cost is the judge's, recorded in `judge_usage` and the ledger.
    let usage = json!({});
    grade_and_record(
        pool,
        app_key,
        tenant,
        GradeRequest {
            run_id,
            case_id,
            rep,
            attempt,
            version_id: run.version_id,
            instrument_digest: &instrument_digest,
            case_input: &case.input,
            output: &output,
            turns: &trace.turns,
            model: &source.model,
            stop_reason: source.stop_reason.as_deref(),
            usage: &usage,
            latency_ms: source.latency_ms,
            tool_calls: source.tool_calls,
            action_invocation_id: source.action_invocation_id,
            subject_run_id: source.subject_run_id,
            action: REGRADE_JOB_KIND,
        },
        deadline,
    )
    .await
}

/// The output a transcript captured for its last assistant turn, if it captured one.
fn captured_output(turns: &Value) -> Option<Value> {
    turns
        .as_array()?
        .iter()
        .rev()
        .find(|turn| turn.get("role").and_then(Value::as_str) == Some("assistant"))
        .and_then(|turn| turn.get("output"))
        .cloned()
}

/// One `(run, case, rep)` slot.
struct Slot {
    run_id: Uuid,
    case_id: Uuid,
    rep: i32,
    attempt: i32,
}

/// Append the failure row and return the `JobFailure` the worker retries on.
#[allow(clippy::too_many_arguments)]
async fn fail(
    pool: &PgPool,
    tenant: TenantId,
    slot: &Slot,
    class: FailureClass,
    message: String,
    model: Option<&str>,
    reported_judge: Option<&str>,
    deadline: Option<CaseDeadline>,
    _ceiling: CaseDeadline,
) -> Result<(), JobFailure> {
    let _ = reported_judge;
    let retry_after = RetryPolicy::default().backoff_jittered(
        u32::try_from(slot.attempt).unwrap_or(1),
        entropy(slot.run_id, slot.case_id, slot.rep),
    );

    let written = async {
        let mut tx = store::begin_scoped(pool, tenant)
            .await
            .map_err(|error| error.to_string())?;
        store::eval::insert_attempt_error_tx(
            &mut tx,
            tenant,
            &NewAttemptError {
                eval_run_id: slot.run_id,
                case_id: slot.case_id,
                rep: slot.rep,
                attempt: slot.attempt,
                failure_class: class.as_str(),
                retry_count: slot.attempt - 1,
                model,
                usage: None,
                message: &message,
                deadline_at: deadline.map(|deadline| deadline.deadline_at()),
            },
        )
        .await
        .map_err(|error| error.to_string())?;
        tx.commit().await.map_err(|error| error.to_string())?;
        Ok::<(), String>(())
    }
    .await;
    if let Err(error) = written {
        tracing::error!(run = %slot.run_id, case = %slot.case_id, %error, "recording an eval attempt failed");
    }

    let exhausted = slot.attempt >= i32::try_from(MAX_ATTEMPTS).unwrap_or(i32::MAX);
    Err(JobFailure {
        message: format!("{}: {message}", class.as_str()),
        permanent: !class.is_retryable() || exhausted,
        deferred: false,
        retry_after,
    })
}

async fn next_attempt(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    case_id: Uuid,
    rep: i32,
) -> Result<i32, JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    store::eval::next_attempt_tx(&mut tx, tenant, run_id, case_id, rep)
        .await
        .map_err(|error| permanent(error.to_string()))
}

async fn already_filled(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    case_id: Uuid,
    rep: i32,
) -> Result<bool, JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    let filled = store::eval::get_result_tx(&mut tx, tenant, run_id, case_id, rep)
        .await
        .map_err(|error| permanent(error.to_string()))?;
    Ok(filled.is_some())
}

/// The digest of the version's content, as the caller's snapshot sees it.
async fn read_digest(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    version_id: Uuid,
) -> Result<String, JobFailure> {
    store::eval::version_digest_tx(conn, tenant, version_id)
        .await
        .map_err(|error| permanent(error.to_string()))
}

/// Call the judge through the engine, as the same service principal.
async fn invoke_judge(
    pool: &PgPool,
    app_key: &str,
    tenant: TenantId,
    request: Value,
    request_id: &str,
    trace_id: &str,
    eval_run_id: Option<Uuid>,
) -> Result<Value, FailureClass> {
    let outcome = invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            credential_alias: None,
            action: "completions.create".to_owned(),
            input: request,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(request_id.to_owned()),
            trace_id: Some(trace_id.to_owned()),
            depth: 1,
            app_key: app_key.to_owned(),
            // The judge is an eval call too: without this the grader's spend is invisible to the
            // ledger, which is the one place the product's cost is supposed to be readable.
            usage: Some(UsageContext {
                caller_kind: CallerKind::Eval,
                run_id: None,
                run_step_id: None,
                conversation_turn_id: None,
                // This seam grades one output. When it grades a run's slot it names that run, so
                // the judge's spend lands on the same ledger key the report reads; the one-shot
                // `eval.grade` seam has no run and leaves it empty.
                eval_run_id,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                call_role: Some("judge".to_owned()),
                correlation_id: None,
                benchmark_case_id: None,
            }),
        },
    )
    .await
    .map_err(|error| FailureClass::from_status(error.status))?;
    if !(200..300).contains(&outcome.status) {
        return Err(FailureClass::from_status(outcome.status));
    }
    Ok(outcome.body)
}

/// The transcript: what the subject was asked, and what it answered.
///
/// The turn list is the method's five roles. `trace_source` selects where a *stored* transcript
/// would be read from when the subject produces a conversation; for a synthesised subject the
/// exchange itself is the transcript, which is the only shape that always exists.
fn synthesise_turns(request: &Value, output: &Value) -> Value {
    let mut turns = Vec::new();
    if let Some(messages) = request.get("messages").and_then(Value::as_array) {
        for message in messages {
            let role = message
                .get("role")
                .and_then(Value::as_str)
                .filter(|role| {
                    matches!(
                        *role,
                        "system" | "user" | "assistant" | "tool_call" | "tool_result"
                    )
                })
                .unwrap_or("user");
            turns.push(json!({
                "role": role,
                "content": message.get("content").cloned().unwrap_or(Value::Null),
            }));
        }
    } else if let Some(input) = request.get("input") {
        turns.push(json!({"role": "user", "content": input}));
    }

    let answer = output
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("content"))
        .cloned()
        .or_else(|| output.get("content").cloned())
        .unwrap_or(Value::Null);
    // ⭐ The assistant turn carries the **whole output**, not only the answer text, because a
    // regrade re-grades a stored output and the graders read paths into the object
    // (`eval::grade`'s `field`). Without it a regrade could only grade the answer and would
    // silently score a different value. A trace written before this capture is not regradable;
    // it is skipped and counted, never guessed.
    //
    // The trace row is capped at 1 MiB, so the capture is skipped — not the measurement — when
    // the output alone would eat most of that budget. An oversized output is still graded and
    // recorded; it simply cannot be regraded later.
    let mut assistant = json!({"role": "assistant", "content": answer});
    if let Ok(encoded) = serde_json::to_string(output)
        && encoded.len() <= CAPTURED_OUTPUT_CAP
    {
        assistant["output"] = output.clone();
    }
    turns.push(assistant);
    Value::Array(turns)
}

/// The largest serialised output a transcript will carry for a later regrade.
const CAPTURED_OUTPUT_CAP: usize = 256 * 1024;

fn count_tool_calls(output: &Value) -> i32 {
    output
        .get("choices")
        .and_then(Value::as_array)
        .and_then(|choices| choices.first())
        .and_then(|choice| choice.get("message"))
        .and_then(|message| message.get("tool_calls"))
        .and_then(Value::as_array)
        .map_or(0, |calls| i32::try_from(calls.len()).unwrap_or(i32::MAX))
}

fn parse_uuid(raw: &str) -> Option<Uuid> {
    Uuid::parse_str(raw).ok()
}

/// A pure function of the slot, so a replayed attempt gets the same backoff.
fn entropy(run_id: Uuid, case_id: Uuid, rep: i32) -> u64 {
    let bytes = run_id.as_bytes();
    let mut seed = u64::from(rep as u32);
    for (index, byte) in bytes.iter().chain(case_id.as_bytes()).enumerate() {
        seed = seed
            .wrapping_mul(31)
            .wrapping_add(u64::from(*byte))
            .wrapping_add(index as u64);
    }
    seed
}

fn service_ctx(tenant: TenantId, app_key: &str, action: &'static str) -> HandlerCtx {
    HandlerCtx {
        tenant,
        actor_id: Uuid::nil(),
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
        build: conveyor_actions::build::BuildIdentity::from_env(),
        sources: conveyor_actions::sources::IntegrationSources::from_env(),
    }
}

fn permanent(message: String) -> JobFailure {
    JobFailure {
        message,
        permanent: true,
        deferred: false,
        retry_after: Duration::ZERO,
    }
}
