#![forbid(unsafe_code)]
//! `benchmark.improvement.run` — the kata loop's verdict (S18 step 3).
//!
//! **The loop is a consumer of the action registry, not a second runtime** (S18 §9.1). It calls
//! `benchmark_runs.get` to observe the candidate and `benchmark_runs.compare` to judge it — the
//! same two actions a person reading screen 14 would call — and records `keep | revert |
//! inconclusive` on the candidate run. It never starts a second candidate (S18 §10 Q4) and never
//! promotes (Q2: that stays a person's act).
//!
//! **The rule is the slice's** (S18 §10 Q3): a verdict is `keep` or `revert` only when the two runs
//! are comparable, both controls passed, and the exact McNemar p is below the tenant's significance
//! limit (`settings.benchmark_limits.significance_alpha`, default 0.05), which the comparison
//! carries; anything else is `inconclusive` with the reason recorded. An inconclusive verdict is data, not a failure.

use chrono::{Duration as ChronoDuration, Utc};
use conveyor_actions::invoke::{Authority, InvokeRequest, invoke};
use conveyor_actions::registry::registry;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::tenant_limits::DEFAULT_SIGNIFICANCE_ALPHA;
use conveyor_store as store;
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::worker::JobFailure;

/// How often a live candidate is re-checked.
const TICK: ChronoDuration = ChronoDuration::seconds(60);
/// How many re-checks one candidate gets before the loop closes it (12 h at [`TICK`]).
///
/// Each tick enqueues the next job under a fresh key, so `max_attempts` bounds a delivery, not
/// the chain: a run stuck `queued`/`running` — a dead producer the reaper has not yet failed —
/// would otherwise be re-checked for ever (measured 2026-12-11: 281 improvement rows on one
/// running candidate). A 50-case run legitimately takes hours, so the cap sits far above one.
pub const MAX_TICKS: u32 = 720;

/// The job payload: the candidate a person already started through `benchmark_runs.start` with
/// `baseline_run_id`, and that baseline.
///
/// The job never starts a run (S18 §5). `benchmark_runs.start` is the one start path, and it is
/// the act that enqueues this job (runs.rs), so there is no second shape to keep alive.
#[derive(Debug, Deserialize)]
struct Payload {
    run_id: Uuid,
    baseline_run_id: Uuid,
    /// How many times this chain has looked at the candidate; absent is the start (0).
    #[serde(default)]
    tick: u32,
}

/// The subset of `benchmark_runs.get`'s output the loop decides on.
#[derive(Debug, Deserialize)]
struct CandidateView {
    status: String,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    improvement_verdict: Option<String>,
    /// The run's declared options; `verdict_metric` selects the pairing (default `graded`).
    #[serde(default)]
    options: Value,
}

/// One call of the loop: observe, or compare and record.
pub async fn run(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
) -> Result<(), JobFailure> {
    let payload: Payload = serde_json::from_value(payload.clone()).map_err(|error| {
        JobFailure::permanent(format!(
            "the job payload is not an improvement job: {error}"
        ))
    })?;
    let baseline_run_id = payload.baseline_run_id;

    // ── 1. the candidate a person started through `benchmark_runs.start` ────────────────
    let run_id = payload.run_id;
    let candidate = get_candidate(pool, tenant, app_key, run_id).await?;
    if candidate.improvement_verdict.is_some() {
        return Ok(()); // already judged; a re-delivered job writes nothing
    }
    if !matches!(
        candidate.status.as_str(),
        "succeeded" | "failed" | "cancelled"
    ) {
        // Still measuring: schedule the next look. The key carries the tick so this job's own
        // `running` row does not swallow the next one. The chain is bounded: a candidate that
        // never reaches a terminal status is closed inconclusive rather than checked for ever.
        if payload.tick >= MAX_TICKS {
            let note = format!(
                "the candidate run {} was still {} after {} checks ({:.0} h); the chain stopped \
                 without a comparison",
                run_id,
                candidate.status,
                MAX_TICKS,
                TICK.num_seconds() as f64 * f64::from(MAX_TICKS) / 3600.0,
            );
            return record(pool, tenant, run_id, baseline_run_id, "inconclusive", &note).await;
        }
        return enqueue_tick(pool, tenant, run_id, baseline_run_id, payload.tick + 1).await;
    }

    // A run that never measured anything has nothing to keep or revert.
    if candidate.status != "succeeded" {
        let note = format!(
            "the candidate run {}: {}",
            candidate.status,
            candidate.error.as_deref().unwrap_or("no error recorded")
        );
        return record(pool, tenant, run_id, baseline_run_id, "inconclusive", &note).await;
    }

    // ── the comparison, through the action a person would call ─────────────────────────
    let compare = invoke_action(
        pool,
        tenant,
        app_key,
        "benchmark_runs.compare",
        json!({"a_run_id": run_id, "b_run_id": baseline_run_id}),
        "improvement",
    )
    .await?;
    let comparable = compare
        .get("comparable")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !comparable {
        let reason = compare
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("the runs are not comparable");
        return record(
            pool,
            tenant,
            run_id,
            baseline_run_id,
            "inconclusive",
            reason,
        )
        .await;
    }
    // The bar is the comparison's own (S18 §10 Q3), so the verdict and the trend cannot disagree.
    let alpha = compare
        .get("significance_alpha")
        .and_then(Value::as_f64)
        .ok_or_else(|| {
            JobFailure::permanent(
                "benchmark_runs.compare answered a comparison without its significance limit",
            )
        })?;
    let graded_p = compare
        .get("p_value")
        .and_then(Value::as_f64)
        .unwrap_or(1.0);
    let all_cases_p = compare
        .get("all_cases")
        .and_then(|all| all.get("p_value"))
        .and_then(Value::as_f64);
    let metric = candidate
        .options
        .get("verdict_metric")
        .and_then(Value::as_str)
        .unwrap_or("graded");
    // The declared metric decides the pairing: `all_cases` counts every suite instance, so a
    // candidate that withheld cases from the graded view still moves the full-suite result. The
    // note always names the metric and both p-values, so a reader sees what the verdict was based
    // on and what the other view said.
    let (a_only, b_only, p, metric_name, other_note) = if metric == "all_cases" {
        let Some(all) = compare.get("all_cases") else {
            let reason = compare
                .get("all_cases_reason")
                .and_then(Value::as_str)
                .unwrap_or("no reason recorded");
            return record(
                pool,
                tenant,
                run_id,
                baseline_run_id,
                "inconclusive",
                &format!("the all-cases view is unavailable: {reason}"),
            )
            .await;
        };
        (
            all.get("a_only").and_then(Value::as_u64).unwrap_or(0),
            all.get("b_only").and_then(Value::as_u64).unwrap_or(0),
            all.get("p_value").and_then(Value::as_f64).unwrap_or(1.0),
            "all_cases",
            format!("graded p = {graded_p:.4}"),
        )
    } else {
        let other = match all_cases_p {
            Some(p) => format!("all_cases p = {p:.4}"),
            None => "all_cases p = n/a".to_owned(),
        };
        (
            compare.get("a_only").and_then(Value::as_u64).unwrap_or(0),
            compare.get("b_only").and_then(Value::as_u64).unwrap_or(0),
            graded_p,
            "graded",
            other,
        )
    };
    let (verdict, mut note) = if p >= alpha {
        (
            "inconclusive",
            format!(
                "{metric_name} p = {p:.4} is not below {alpha}: the candidate has not moved the \
                 result ({other_note})"
            ),
        )
    } else if a_only > b_only {
        (
            "keep",
            format!(
                "{metric_name} p = {p:.4} with a positive delta ({a_only} candidate-only vs \
                 {b_only}; {other_note})"
            ),
        )
    } else {
        (
            "revert",
            format!(
                "{metric_name} p = {p:.4} with a negative delta ({b_only} baseline-only vs \
                 {a_only}; {other_note})"
            ),
        )
    };
    if (alpha - DEFAULT_SIGNIFICANCE_ALPHA).abs() > f64::EPSILON {
        note.push_str(&format!("; judged at this tenant's alpha {alpha}"));
    }
    record(pool, tenant, run_id, baseline_run_id, verdict, &note).await
}

/// Observe the candidate through `benchmark_runs.get` — the action a person reading the screen
/// calls, never a private store read.
async fn get_candidate(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run_id: Uuid,
) -> Result<CandidateView, JobFailure> {
    let view = invoke_action(
        pool,
        tenant,
        app_key,
        "benchmark_runs.get",
        json!({"id": run_id}),
        "improvement",
    )
    .await?;
    serde_json::from_value(view)
        .map_err(|error| JobFailure::permanent(format!("benchmark_runs.get: {error}")))
}

/// Schedule the next look at a live candidate.
async fn enqueue_tick(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    baseline_run_id: Uuid,
    tick: u32,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    store::jobs::enqueue_tx(
        &mut tx,
        tenant,
        conveyor_actions::benchmark::runs::IMPROVEMENT_KIND,
        &format!(
            "benchmark:improvement:{run_id}:{}",
            Utc::now().timestamp_millis()
        ),
        json!({"run_id": run_id, "baseline_run_id": baseline_run_id, "tick": tick}),
        Some(Utc::now() + TICK),
        3,
    )
    .await
    .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    tx.commit()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))
}

async fn record(
    pool: &PgPool,
    tenant: TenantId,
    run_id: Uuid,
    baseline_run_id: Uuid,
    verdict: &str,
    note: &str,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    store::benchmark::set_improvement_tx(&mut tx, tenant, run_id, verdict, baseline_run_id, note)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    tx.commit()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    tracing::info!(run = %run_id, baseline = %baseline_run_id, verdict, note, "improvement verdict");
    Ok(())
}

/// Invoke one read action as the service principal and return its output document.
async fn invoke_action(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    action: &str,
    input: Value,
    request_id: &str,
) -> Result<Value, JobFailure> {
    let outcome = invoke(
        pool,
        registry(),
        tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: Authority::Internal,
            request_id: Some(format!("{request_id}:{action}")),
            trace_id: None,
            depth: 1,
            app_key: app_key.to_owned(),
            usage: None,
        },
    )
    .await
    .map_err(|error| JobFailure::retryable(format!("{action}: {error}")))?;
    if !(200..300).contains(&outcome.status) {
        return Err(JobFailure::permanent(format!(
            "{action} answered {}",
            outcome.status
        )));
    }
    Ok(outcome.body.get("output").cloned().unwrap_or(outcome.body))
}
