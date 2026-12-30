#![forbid(unsafe_code)]
//! `benchmark_suites.list` · `benchmark_runs.start|get|list|cancel|compare|promote`.
//!
//! `start` is the only writer's door: it resolves the suite and the selected instances, creates
//! the run and its `pending` cases, enqueues the first driver tick and appends the first
//! `benchmark_run.changed` — all in the caller's transaction. The sandbox check happens **before**
//! anything is written, so an unconfigured deployment cannot accumulate runs nothing can execute.

use conveyor_domain::tenant_limits::{BenchmarkLimits, DEFAULT_TOOL_CALLS};
use conveyor_store as store;
use conveyor_store::actions::clamp_limit;
use conveyor_store::benchmark::NewRun;
use serde_json::json;
use sqlx::PgConnection;

use crate::benchmark::{
    CompareView, RunCompareIn, RunIdIn, RunListIn, RunStartIn, RunView, SuiteView, SuitesListIn,
    benchmark_error, compare_two_tx, decode_cursor, encode_cursor, invalid, run_view,
    subject_read_error, suite_view,
};
use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::HandlerOutput;
use crate::tenant_limits::benchmark_limits_tx;
use crate::views::Page;

/// The arms a run may name. `conveyor` exists in the schema and is refused until S18.
pub(crate) const ARMS: [&str; 4] = ["gold", "empty", "baseline", "conveyor"];

/// The one named process the process arm measures (S18 §5; `seed/processes/named.yaml`).
pub const PROCESS_ARM_KEY: &str = "swebench-fix";

/// The job that produces one `conveyor` case's patch (S18 step 1).
///
/// One job per case, like S19's `eval.case.run`: `agent.run` is a bounded but *long* call, so it
/// can never run inline in the driver's tick (CONTRACT §19, "one bounded tick").
pub const PRODUCE_KIND: &str = "benchmark.case.produce";

/// The job that compares a candidate run against its baseline and records the verdict (S18 step 3).
pub const IMPROVEMENT_KIND: &str = "benchmark.improvement.run";

/// The spend ceiling one measured case adds to its benchmark run, in USD.
///
/// A case is one bounded agent run. The value follows the platform tests' convention for one
/// agent run and is far above a case's actual spend; the process arm declares it on the `run` it
/// starts per case, and `benchmark_runs.start` records it once per case on the benchmark run.
pub const CASE_BUDGET_USD: f64 = 5.0;

/// The statuses a run list may filter on.
const STATUSES: [&str; 5] = ["queued", "running", "succeeded", "failed", "cancelled"];

/// **Fail-closed at the door** (CONTRACT §19): no namespace ⇒ `503`, before any row is written.
fn sandbox_configured() -> bool {
    std::env::var("SANDBOX_NAMESPACE")
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false)
}

/// Validate a run's declared tool-call ceiling (1–`ceiling`, the tenant's `max_tool_calls`, itself
/// never above [`conveyor_workflow::MAX_TOOL_CALLS`]).
///
/// Only the conveyor arm spends tool calls: the baseline reports `no_attempt` before any call and
/// the controls carry their patch. A declared ceiling on any other arm is a caller error, not a
/// silently ignored field.
fn declared_max_tool_calls(
    arm: &str,
    calls: Option<u32>,
    ceiling: u32,
) -> Result<Option<u32>, ActionError> {
    let Some(calls) = calls else {
        return Ok(None);
    };
    if arm != "conveyor" {
        return Err(invalid(
            "max_tool_calls",
            "invalid_value",
            "only a conveyor run spends tool calls",
        ));
    }
    if !(1..=ceiling).contains(&calls) {
        return Err(invalid(
            "max_tool_calls",
            "invalid_value",
            format!("max_tool_calls must be between 1 and {ceiling}"),
        ));
    }
    Ok(Some(calls))
}

/// The tool-call budget of a run that declares none, when the tenant's settings move it.
///
/// `None` leaves the run undeclared and the producer keeps its own default, exactly as before the
/// setting existed; only a `conveyor` run spends tool calls.
fn tenant_tool_calls(arm: &str, limits: &BenchmarkLimits) -> Option<u32> {
    (arm == "conveyor" && limits.default_max_tool_calls != u32::from(DEFAULT_TOOL_CALLS))
        .then_some(limits.default_max_tool_calls)
}

/// The verdict metric a candidate declares (S18, #2274): `graded` compares only the cases both
/// runs graded; `all_cases` counts every suite instance. It is a candidate's lever against a
/// baseline, so it is declared only with `baseline_run_id`; the all-cases view needs the whole
/// suite, so it cannot be combined with `only`.
fn declared_verdict_metric(
    metric: Option<&str>,
    has_baseline: bool,
    only: Option<&[String]>,
) -> Result<Option<&'static str>, ActionError> {
    let Some(metric) = metric else {
        return Ok(None);
    };
    if !has_baseline {
        return Err(invalid(
            "verdict_metric",
            "invalid_value",
            "verdict_metric is declared only with baseline_run_id",
        ));
    }
    match metric {
        "graded" => Ok(Some("graded")),
        "all_cases" => {
            if only.is_some_and(|only| !only.is_empty()) {
                return Err(invalid(
                    "verdict_metric",
                    "invalid_value",
                    "all_cases measures the complete suite and cannot be combined with only",
                ));
            }
            Ok(Some("all_cases"))
        }
        _ => Err(invalid(
            "verdict_metric",
            "invalid_value",
            "verdict_metric must be graded or all_cases",
        )),
    }
}

/// One page of suites, newest first.
#[crate::action(
    name = "benchmark_suites.list",
    version = 1,
    kind = "internal",
    scopes = ["benchmarks:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benchmark_suites_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: SuitesListIn,
) -> Result<HandlerOutput<Page<SuiteView>>, ActionError> {
    const ACTION: &str = "benchmark_suites.list";
    let limit = clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::benchmark::list_suites_tx(&mut *tx, ctx.tenant, cursor, limit + 1)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    let has_more = rows.len() as i64 > limit;
    if has_more {
        rows.truncate(limit as usize);
    }
    let next_cursor = if has_more {
        rows.last().map(|row| encode_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(HandlerOutput::ok(Page {
        items: rows.iter().map(suite_view).collect(),
        next_cursor,
    }))
}

/// Start a run.
#[crate::action(
    name = "benchmark_runs.start",
    version = 1,
    kind = "internal",
    scopes = ["benchmarks:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benchmark_runs_start(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunStartIn,
) -> Result<HandlerOutput<RunView>, ActionError> {
    const ACTION: &str = "benchmark_runs.start";

    if !ARMS.contains(&input.arm.as_str()) {
        return Err(invalid(
            "arm",
            "invalid_value",
            "arm must be gold, empty, baseline or conveyor",
        ));
    }
    let subject_kind = input.subject_kind.as_deref().unwrap_or("suite");
    if !matches!(subject_kind, "suite" | "capability_agent" | "process") {
        return Err(invalid(
            "subject_kind",
            "invalid_value",
            "subject_kind must be suite, capability_agent or process",
        ));
    }
    // A baseline is the direct pipeline over the suite: it names a model, never an agent or a
    // process. Its producer is a bounded one-shot, so the model must be named at start.
    let model_ref = if input.arm == "baseline" {
        if subject_kind != "suite" {
            return Err(invalid(
                "subject_kind",
                "invalid_value",
                "a baseline run measures the suite directly; it names no agent or process",
            ));
        }
        let model = input
            .model
            .as_deref()
            .map(str::trim)
            .filter(|model| !model.is_empty())
            .ok_or_else(|| {
                invalid(
                    "model",
                    "required",
                    "a baseline run must name the model it measures",
                )
            })?;
        Some(model.to_owned())
    } else {
        None
    };
    // S18 §3: the run pins the executor version it measured. Resolved here, once, at start — never
    // joined at read time, where an edit would silently relabel a past measurement.
    let (subject_version, capability_agent_id, process_id, agent_snapshot) = match subject_kind {
        "suite" => {
            if input.arm == "conveyor" {
                return Err(invalid(
                    "subject_kind",
                    "invalid_value",
                    "the conveyor arm measures a capability agent or a process, never a suite",
                ));
            }
            if input.capability_agent_id.is_some() || input.process_id.is_some() {
                return Err(invalid(
                    "subject_kind",
                    "invalid_value",
                    "a suite subject carries no capability_agent_id or process_id",
                ));
            }
            (None, None, None, None)
        }
        "capability_agent" => {
            let id = input.capability_agent_id.ok_or_else(|| {
                invalid(
                    "capability_agent_id",
                    "required",
                    "a capability_agent subject must name it",
                )
            })?;
            let agent = store::capability::get_agent_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| subject_read_error(error, ACTION))?;
            // S18 §5: a missing or unready binding is `409 arm_not_ready` **before the first case**,
            // never a run whose every case fails at the producer.
            let Some(agent) = agent else {
                return Err(ActionError::new(
                    409,
                    "arm_not_ready",
                    "the capability agent is not in this tenant",
                ));
            };
            if agent.status != "active" {
                return Err(ActionError::new(
                    409,
                    "arm_not_ready",
                    format!(
                        "the capability agent is {}; only an active one can be measured",
                        agent.status
                    ),
                ));
            }
            // S18 §3 / W11: the run measures a **frozen** configuration. The snapshot is taken
            // once, here, and the producer executes it; editing the agent row mid-run cannot
            // change what a started benchmark measures.
            let snapshot = json!({
                "model_ref": agent.model_ref,
                "prompt_ref": agent.prompt_ref,
                "allowed_actions": agent.allowed_actions,
                "max_iterations": agent.max_iterations,
                "timeout_secs": agent.timeout_secs,
                "version": agent.version,
            });
            (Some(agent.version), Some(id), None, Some(snapshot))
        }
        "process" => {
            // S18 §5: the process arm's only producer is the catalogue's `swebench-fix` named
            // process. Resolve the published version once, here, and pin its id and version: the
            // producer then executes exactly the version the run names, never a later edit.
            let id = input.process_id.ok_or_else(|| {
                ActionError::new(
                    409,
                    "arm_not_ready",
                    "a process subject must name the published swebench-fix process",
                )
            })?;
            let record = store::process::get_process_tx(&mut *tx, ctx.tenant, id)
                .await
                .map_err(|error| subject_read_error(error, ACTION))?
                .filter(|record| record.key == PROCESS_ARM_KEY && record.status == "published");
            let Some(record) = record else {
                return Err(ActionError::new(
                    409,
                    "arm_not_ready",
                    "the process arm measures only the published swebench-fix process",
                ));
            };
            (Some(record.version), None, Some(record.id), None)
        }
        _ => unreachable!("validated above"),
    };
    // RQ-10: the defaults and the maxima are the tenant's; what the run got is pinned on it below,
    // so a later settings change does not reach a run that has already started.
    let (limits, _) =
        crate::tenant_limits::benchmark_limits_tx(&mut *tx, ctx.tenant, ACTION).await?;
    let concurrency = input.concurrency.unwrap_or(limits.default_concurrency);
    if !(1..=limits.max_concurrency).contains(&concurrency) {
        return Err(invalid(
            "concurrency",
            "invalid_value",
            format!(
                "concurrency must be between 1 and {}",
                limits.max_concurrency
            ),
        ));
    }
    // The tool-call ceiling is the conveyor arm's lever (measured 2026-12-11: at 32 turns the
    // agent hit the fixed 24 before the turn cap). It is bounded by the workflow agent's own
    // wire bound, and only a conveyor run spends tool calls.
    let max_tool_calls =
        declared_max_tool_calls(&input.arm, input.max_tool_calls, limits.max_tool_calls)?
            .or_else(|| tenant_tool_calls(&input.arm, &limits));
    let verdict_metric = declared_verdict_metric(
        input.verdict_metric.as_deref(),
        input.baseline_run_id.is_some(),
        input.only.as_deref(),
    )?;
    if !sandbox_configured() {
        return Err(ActionError::new(
            503,
            "benchmark_sandbox_not_configured",
            "SANDBOX_NAMESPACE is unset, so no case could start; configure the sandbox first",
        ));
    }
    let label = input.label.trim();
    if label.is_empty() {
        return Err(invalid("label", "required", "must not be empty"));
    }

    let suite = store::benchmark::get_suite_tx(&mut *tx, ctx.tenant, input.suite_id)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    let instances = store::benchmark::producer_instances_tx(
        &mut *tx,
        ctx.tenant,
        suite.id,
        input.only.as_deref(),
    )
    .await
    .map_err(|error| benchmark_error(error, ACTION))?;
    if let Some(only) = input.only.as_deref()
        && instances.len() != only.len()
    {
        return Err(ActionError::new(
            422,
            "benchmark_invalid",
            "only names an instance that is not in this suite",
        ));
    }
    if instances.is_empty() {
        return Err(invalid(
            "only",
            "invalid_value",
            "the run would measure no instance",
        ));
    }
    let instance_ids: Vec<String> = instances
        .iter()
        .map(|instance| instance.instance_id.clone())
        .collect();
    let mut options = json!({
        "concurrency": concurrency,
        "only": input.only,
        "with_failing_test": input.with_failing_test,
        // The producer's model calls are attributed to this run, and the spend gate (D45) refuses
        // a run that declares no ceiling, so the ceiling is recorded here.
        "limits": {"cost_budget_usd": CASE_BUDGET_USD * instance_ids.len() as f64},
    });
    if let Some(calls) = max_tool_calls {
        options["max_tool_calls"] = json!(calls);
    }
    if let Some(metric) = verdict_metric {
        options["verdict_metric"] = json!(metric);
    }
    if let Some(snapshot) = agent_snapshot {
        options["agent_snapshot"] = snapshot;
    }
    if let Some(model) = model_ref {
        options["model_ref"] = json!(model);
    }

    let run = store::benchmark::create_run_tx(
        &mut *tx,
        ctx.tenant,
        &NewRun {
            suite_id: suite.id,
            arm: &input.arm,
            subject_kind,
            capability_agent_id,
            process_id,
            subject_version,
            label,
            options: &options,
            instance_ids: &instance_ids,
        },
    )
    .await
    .map_err(|error| benchmark_error(error, ACTION))?;

    // S18 step 3: a candidate started against a baseline is the improvement loop's one entry
    // point. The job records `keep | revert | inconclusive` on the candidate run itself; it never
    // starts a second candidate (S18 §10 Q4) and never promotes (Q2 keeps that a person's act).
    if let Some(baseline_run_id) = input.baseline_run_id {
        let baseline = store::benchmark::get_run_tx(&mut *tx, ctx.tenant, baseline_run_id)
            .await
            .map_err(|error| benchmark_error(error, ACTION))?;
        if baseline.suite_id != suite.id {
            return Err(ActionError::new(
                422,
                "benchmark_invalid",
                "the baseline run measured a different suite",
            ));
        }
        store::jobs::enqueue_tx(
            &mut *tx,
            ctx.tenant,
            IMPROVEMENT_KIND,
            &format!("benchmark:improvement:{}", run.id),
            json!({"run_id": run.id, "baseline_run_id": baseline_run_id}),
            None,
            3,
        )
        .await
        .map_err(|error| subject_read_error(error, ACTION))?;
    }

    store::benchmark::enqueue_poll_tx(
        &mut *tx,
        ctx.tenant,
        run.id,
        &format!("benchmark:{}", run.id),
        None,
    )
    .await
    .map_err(|error| benchmark_error(error, ACTION))?;
    store::benchmark::append_run_event_tx(&mut *tx, ctx.tenant, &run, "benchmark_run.changed")
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;

    Ok(HandlerOutput::created(run_view(&run)))
}

/// One run.
#[crate::action(
    name = "benchmark_runs.get",
    version = 1,
    kind = "internal",
    scopes = ["benchmarks:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benchmark_runs_get(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunIdIn,
) -> Result<HandlerOutput<RunView>, ActionError> {
    const ACTION: &str = "benchmark_runs.get";
    let run = store::benchmark::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    Ok(HandlerOutput::ok(run_view(&run)))
}

/// One page of runs, newest first.
#[crate::action(
    name = "benchmark_runs.list",
    version = 1,
    kind = "internal",
    scopes = ["benchmarks:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benchmark_runs_list(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunListIn,
) -> Result<HandlerOutput<Page<RunView>>, ActionError> {
    const ACTION: &str = "benchmark_runs.list";
    if let Some(arm) = input.arm.as_deref()
        && !ARMS.contains(&arm)
    {
        return Err(invalid(
            "arm",
            "invalid_value",
            "arm must be gold, empty, baseline or conveyor",
        ));
    }
    if let Some(status) = input.status.as_deref()
        && !STATUSES.contains(&status)
    {
        return Err(invalid(
            "status",
            "invalid_value",
            "status must be queued, running, succeeded, failed or cancelled",
        ));
    }
    let limit = clamp_limit(input.page.limit);
    let cursor = decode_cursor(input.page.cursor.as_deref())?;
    let mut rows = store::benchmark::list_runs_tx(
        &mut *tx,
        ctx.tenant,
        input.suite_id,
        input.arm.as_deref(),
        input.status.as_deref(),
        cursor,
        limit + 1,
    )
    .await
    .map_err(|error| benchmark_error(error, ACTION))?;
    let has_more = rows.len() as i64 > limit;
    if has_more {
        rows.truncate(limit as usize);
    }
    let next_cursor = if has_more {
        rows.last().map(|row| encode_cursor(row.created_at, row.id))
    } else {
        None
    };
    Ok(HandlerOutput::ok(Page {
        items: rows.iter().map(run_view).collect(),
        next_cursor,
    }))
}

/// Request a cancel.
#[crate::action(
    name = "benchmark_runs.cancel",
    version = 1,
    kind = "internal",
    scopes = ["benchmarks:write"],
    idempotent = false,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benchmark_runs_cancel(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunIdIn,
) -> Result<HandlerOutput<RunView>, ActionError> {
    const ACTION: &str = "benchmark_runs.cancel";
    let run = store::benchmark::cancel_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    store::benchmark::append_run_event_tx(&mut *tx, ctx.tenant, &run, "benchmark_run.changed")
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    Ok(HandlerOutput::ok(run_view(&run)))
}

/// Compare two runs with the exact two-sided McNemar test.
#[crate::action(
    name = "benchmark_runs.compare",
    version = 1,
    kind = "internal",
    scopes = ["benchmarks:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benchmark_runs_compare(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunCompareIn,
) -> Result<HandlerOutput<CompareView>, ActionError> {
    const ACTION: &str = "benchmark_runs.compare";
    let a = store::benchmark::get_run_tx(&mut *tx, ctx.tenant, input.a_run_id)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    let b = store::benchmark::get_run_tx(&mut *tx, ctx.tenant, input.b_run_id)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    let (limits, _) = benchmark_limits_tx(&mut *tx, ctx.tenant, ACTION).await?;
    let view = compare_two_tx(&mut *tx, ctx.tenant, &a, &b, ACTION)
        .await?
        .judged_at(limits.significance_alpha);
    Ok(HandlerOutput::ok(view))
}

/// Promote a run as the suite's baseline (S18 reads it; S17 stores it).
#[crate::action(
    name = "benchmark_runs.promote",
    version = 1,
    kind = "internal",
    scopes = ["benchmarks:write"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "write",
    confirm = "none",
    tenancy = "tenant"
)]
async fn benchmark_runs_promote(
    tx: &mut PgConnection,
    ctx: HandlerCtx,
    input: RunIdIn,
) -> Result<HandlerOutput<SuiteView>, ActionError> {
    const ACTION: &str = "benchmark_runs.promote";
    let run = store::benchmark::get_run_tx(&mut *tx, ctx.tenant, input.id)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    let suite = store::benchmark::promote_baseline_tx(&mut *tx, ctx.tenant, run.suite_id, run.id)
        .await
        .map_err(|error| benchmark_error(error, ACTION))?;
    Ok(HandlerOutput::ok(suite_view(&suite)))
}

#[cfg(test)]
mod tests {
    use super::{declared_max_tool_calls, tenant_tool_calls};
    use conveyor_domain::tenant_limits::BenchmarkLimits;

    /// @verify=S18DEF.5 — the run's declared tool budget is validated at start.
    #[test]
    fn a_declared_tool_budget_is_validated_at_start() {
        assert_eq!(
            declared_max_tool_calls("conveyor", None, 50).expect("absent"),
            None
        );
        assert_eq!(
            declared_max_tool_calls("conveyor", Some(40), 50).expect("declared"),
            Some(40)
        );
        assert_eq!(
            declared_max_tool_calls("conveyor", Some(1), 50).expect("the floor"),
            Some(1)
        );
        assert!(
            declared_max_tool_calls("conveyor", Some(0), 50).is_err(),
            "zero is not a budget"
        );
        assert!(
            declared_max_tool_calls("conveyor", Some(51), 50).is_err(),
            "the workflow's wire bound is the ceiling"
        );
        assert!(
            declared_max_tool_calls("baseline", Some(40), 50).is_err(),
            "only the conveyor arm spends tool calls"
        );
        assert!(
            declared_max_tool_calls("gold", Some(24), 50).is_err(),
            "a control carries its patch, never a tool budget"
        );
    }

    /// RQ-10 — the tenant's settings move the budget of an undeclared conveyor run only.
    #[test]
    fn a_tenant_default_reaches_only_an_undeclared_conveyor_run() {
        let platform = BenchmarkLimits::default();
        assert_eq!(tenant_tool_calls("conveyor", &platform), None);
        let tenant = BenchmarkLimits {
            default_max_tool_calls: 12,
            max_tool_calls: 30,
            ..platform
        };
        assert_eq!(tenant_tool_calls("conveyor", &tenant), Some(12));
        assert_eq!(tenant_tool_calls("gold", &tenant), None);
        assert!(
            declared_max_tool_calls("conveyor", Some(31), tenant.max_tool_calls).is_err(),
            "the tenant's maximum refuses what the wire bound would allow"
        );
    }
}
