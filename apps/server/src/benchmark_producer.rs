#![forbid(unsafe_code)]
//! `benchmark.case.produce` — the produced arms (S18 step 1 and P3c).
//!
//! **One job, one case.** The driver's tick may not make a model call or start a process: a tick
//! is bounded and re-delivered, while either is minutes long. So the driver enqueues one producer
//! per case (deduped by the case id) and this job is the only thing that produces.
//!
//! **Two paths.** The `conveyor` and `baseline` model arms drive one `agent.run` inline. The
//! `process` subject is card-scoped (P3c): the producer hosts the run's cards on its own
//! project/board/list, creates the case's `benchmark` card, starts the published process the
//! benchmark run pinned, and waits across ticks. When that run is terminal it collects the case's
//! patch from the run's typed `RunOut.output` (P3d): a null, empty or `NONE` answer is
//! `no_attempt`, never an invented patch, and the ordinary grading path then proceeds.
//!
//! **The conveyor arm works in its case's session (#1735 P4).** Before the loop the producer
//! ensures the P2 session Job for this `(run, case, attempt)`, binds it to the case so the
//! `benchmark_sandbox` tools can find it, and waits — bounded — for the test patch to be applied
//! and committed. The model's tool surface is the run snapshot's `allowed_actions` projected
//! through the registry (never the live row: the snapshot is what the run measurably pinned), and
//! the patch is the session workspace's `git diff HEAD` after the test-patch paths are reset to
//! HEAD — never a final text answer. The old tool-less/final-text path was the measured defect
//! (`docs/evidence/2026-12-06-s18-instrument-campaign.md`): six of fifty with no tool call.
//!
//! **The baseline arm is unchanged in shape**: one model call with the problem statement and the
//! files the fix touches, answering a unified diff. It gains the first `FAIL_TO_PASS` id when the
//! run's `with_failing_test` option is set, so a baseline labelled `+failing-test` actually
//! carries failing-test material.
//!
//! **The producer is a consumer of the public surface** (S18 §3). It reads the instance through
//! `producer_instances_tx` (no answer fields) and drives `agent.run`'s one loop through the same
//! `run_step` seam a procedure or workflow step uses, bounded by the agent row's caps. The
//! session material it may hand the measured agent (`test_patch`, `fail_to_pass`, the test
//! command) is the owner's recorded 2026-12-06 exception (CONTRACT §19); the gold patch,
//! `PASS_TO_PASS` and the eval-script document are never selected and never in a message.
//!
//! **A refusal is not a model failure.** CONTRACT §19: an outage, an unready binding or an empty
//! reply is written as `produce_status = 'no_attempt'`, which the graded denominator withholds.
//! A genuine infrastructure fault (a 5xx, a transport error, or a session that does not become
//! ready within the bounded wait) is a retryable job failure: the next delivery re-ensures the
//! attempt-scoped session and waits again, and the attempts cap bounds the loop. A session that
//! cannot start or cannot return a diff is the same typed `no_attempt`, and the session is
//! deleted on every exit path.
//!
//! **A malformed patch is withheld without a Job** (#908). A produced reply that is not a unified
//! diff a `git apply` could consume — a hunk header whose counts disagree with its body, a
//! fragment with no file header — is finalised here as `apply_failed` with the shape reason in
//! `detail`. That is the verdict the grader would have written after the sandbox rejected it,
//! so no count changes; what changes is that a sandbox Job is no longer spent discovering it,
//! and the reason distinguishes a malformed diff from a base/patch mismatch.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use conveyor_actions::invoke::{ActionError, Authority, InvokeRequest, invoke};
use conveyor_actions::registry::registry;
use conveyor_actions::tools::TOOLS_CALL;
use conveyor_actions::workflow::agent::run_step;
use conveyor_auth::Role;
use conveyor_domain::benchmark::oracle_files;
use conveyor_domain::{ListKind, TenantId};
use conveyor_runner::session::{ExecOut, SESSION_CONTAINER, Session};
use conveyor_store as store;
use conveyor_store::benchmark::{BenchmarkStoreError, MAX_PATCH_BYTES, SessionInstance};
use conveyor_store::project::NewProject;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::worker::JobFailure;

/// The instruction the conveyor arm's agent answers. The reply is **not** the patch (#1735 P4):
/// the agent reads, edits and runs the case's failing tests through the `benchmark_sandbox`
/// tools, and the patch is the workspace's `git diff HEAD`.
const INSTRUCTION: &str = "\
You are fixing a bug in the repository checked out at /testbed. Use the available tools to read \
the files you need, edit the source, and run the failing tests until the fix passes. The case's \
tests are already in the workspace; do not edit test files. When the fix is complete, stop: the \
workspace's changes are the answer, and no final text is read.";

/// The baseline's pinned system prompt. It is the direct pipeline: one model call with the
/// problem statement and the files the fix touches, answering in the same unified-diff contract
/// the conveyor arm's patch uses.
const BASELINE_SYSTEM: &str = "\
You are a software engineer fixing a bug in a repository. You are given the problem statement and \
the current content of the files the fix is expected to touch. Answer with a unified diff in \
`git diff` format only — no prose, no explanation, no code fence. Every hunk must start with a \
valid header (`@@ -old_start,old_count +new_start,new_count @@`) whose counts are the exact number \
of context, removed and added lines that follow it, and it must carry the real surrounding context \
lines from the file: a one-line fragment with a guessed range cannot be applied and is discarded. \
If you cannot produce a patch, answer with the single word NONE.";
/// The baseline call's own bound. It follows the platform agent ceiling (1200 s since
/// 2026-11-29, owner ruling): the largest SWE-bench prompts take longer than the old 300 s at the
/// engine's measured throughput, and a call cut at the ceiling is recorded `no_attempt`
/// (`agent.timeout`), never graded.
const BASELINE_TIMEOUT_MS: i64 = 1_200_000;
/// The source fetch is bounded, so a huge list of files cannot become the prompt.
const MAX_SOURCE_FILES: usize = 8;
/// The baseline prompt legitimately carries up to [`MAX_SOURCE_BYTES`] of source per file; the
/// default 60,000-character agent context budget would refuse it with `agent.context_budget`.
/// Raise the direct-path budget to the contract ceiling so the bounded excerpt reaches the model.
const BASELINE_MAX_PROMPT_CHARS: usize = 200_000;
/// The per-file excerpt bound: a larger file is carried as its head and tail around a marker,
/// never refused.
const MAX_SOURCE_BYTES: usize = 64 * 1024;

/// How many tool calls one produced case may spend. It sits below the loop's 50-call contract
/// bound: a case's fix needs a handful of reads, edits and test runs, and a runaway model must
/// not hold the 2400 s session for its whole lifetime.
///
/// A run may declare its own ceiling (`benchmark_runs.start` `max_tool_calls`, bounded by
/// [`TOOL_CALL_CEILING`]); this is the default when it declares none.
const MAX_TOOL_CALLS: u8 = conveyor_domain::tenant_limits::DEFAULT_TOOL_CALLS;
/// The workflow agent's own bound (`conveyor_workflow::agent::MAX_TOOL_CALLS`); a declared value
/// above it is never passed to the wire.
const TOOL_CALL_CEILING: u8 = conveyor_domain::tenant_limits::TOOL_CALL_CEILING;

/// How long the session may take to apply and commit the case's test patch (the Job itself is
/// bounded by [`conveyor_runner::session::SESSION_DEADLINE_S`]).
const SESSION_READY_TIMEOUT: Duration = Duration::from_secs(300);

/// One git step in the session is bounded; a hung git must become a typed `no_attempt`.
const EXEC_TIMEOUT: Duration = Duration::from_secs(120);
/// The small commands' output cap (checkout and `add` print almost nothing).
const EXEC_CAP: usize = 64 * 1024;

/// How long to wait when an in-flight conflict carries no usable hint, in seconds.
///
/// The engine always sets one for a held key; this covers only a missing tip, and is the same
/// order as the shortest claim an `inference.chat` call can hold.
const IN_FLIGHT_WAIT_FALLBACK_SECS: u16 = 30;

/// The per-case spend ceiling the producer declares on a process-arm run.
///
/// The process arm's agent step is model-calling, and the spend gate (D45; `invoke.rs`
/// `enforce_run_budget`) refuses a run that declares no budget **before any call** — measured
/// 2026-12-06 (#1687): three probe cases, each `process_step_failed: tool_budget_exceeded`. A
/// benchmark case is one bounded agent run, so the producer declares the ceiling on the run it
/// starts, the same way `coach.rs` declares one for the runs it opens. The other arms spend
/// against the ceiling `benchmark_runs.start` records on the benchmark run, from the same value.
const PROCESS_CASE_BUDGET_USD: f64 = conveyor_actions::benchmark::runs::CASE_BUDGET_USD;

/// The session operations the producer needs, as a seam over the P2 client.
///
/// A fake implements this in the producer's tests, so the producer's flow — ensure, wait, exec,
/// delete — is proved without a cluster. The real implementation is [`ClusterSessionOps`].
pub trait SessionOps: Send + Sync {
    /// Create (or reattach to) `(run, case, attempt)`'s session and return its Job name.
    fn ensure<'a>(
        &'a self,
        run: Uuid,
        instance: &'a str,
        attempt: i32,
        image: &'a str,
        test_patch: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>>;

    /// Wait, bounded by `timeout`, until the session's test patch is applied and committed.
    fn wait_ready<'a>(
        &'a self,
        job: &'a str,
        timeout: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;

    /// Exec one argv in the session and return its bounded output and exit status.
    fn exec<'a>(
        &'a self,
        job: &'a str,
        argv: Vec<String>,
        timeout: Duration,
        cap: usize,
    ) -> Pin<Box<dyn Future<Output = Result<ExecOut, String>> + Send + 'a>>;

    /// Delete a session (its Job and ConfigMap); a missing Job is fine.
    fn delete<'a>(&'a self, job: &'a str) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>>;
}

/// The real session client: the P2 [`Session`] configured from the process environment.
pub struct ClusterSessionOps {
    session: Session,
}

impl ClusterSessionOps {
    /// Build from the worker's environment (`RUNNER_NAMESPACE`, `RUNNER_API_URL`, `RUNNER_TOKEN`,
    /// the optional cluster CA and the optional placement pin).
    pub fn from_env() -> Result<Self, String> {
        Session::from_env()
            .map(|session| Self { session })
            .map_err(|error| error.to_string())
    }
}

impl SessionOps for ClusterSessionOps {
    fn ensure<'a>(
        &'a self,
        run: Uuid,
        instance: &'a str,
        attempt: i32,
        image: &'a str,
        test_patch: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>> {
        Box::pin(async move {
            self.session
                .ensure(run, instance, attempt, image, test_patch)
                .await
                .map_err(|error| error.to_string())
        })
    }

    fn wait_ready<'a>(
        &'a self,
        job: &'a str,
        timeout: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move {
            self.session
                .wait_ready(job, timeout)
                .await
                .map_err(|error| error.to_string())
        })
    }

    fn exec<'a>(
        &'a self,
        job: &'a str,
        argv: Vec<String>,
        timeout: Duration,
        cap: usize,
    ) -> Pin<Box<dyn Future<Output = Result<ExecOut, String>> + Send + 'a>> {
        Box::pin(async move {
            let pod = self
                .session
                .pod_name(job)
                .await
                .map_err(|error| error.to_string())?;
            self.session
                .exec(&pod, SESSION_CONTAINER, &argv, None, timeout, cap)
                .await
                .map_err(|error| error.to_string())
        })
    }

    fn delete<'a>(&'a self, job: &'a str) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            if let Err(error) = self.session.delete(job).await {
                tracing::warn!(job = %job, %error, "benchmark: could not delete the case session");
            }
        })
    }
}

/// The session seam when the runner is unconfigured: every call is the same typed refusal, so a
/// model arm records `no_attempt` instead of failing a job no retry can fix. The process arm
/// never touches it.
struct UnconfiguredSessionOps {
    reason: String,
}

impl SessionOps for UnconfiguredSessionOps {
    fn ensure<'a>(
        &'a self,
        _run: Uuid,
        _instance: &'a str,
        _attempt: i32,
        _image: &'a str,
        _test_patch: &'a str,
    ) -> Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'a>> {
        Box::pin(async move { Err(self.reason.clone()) })
    }

    fn wait_ready<'a>(
        &'a self,
        _job: &'a str,
        _timeout: Duration,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
        Box::pin(async move { Err(self.reason.clone()) })
    }

    fn exec<'a>(
        &'a self,
        _job: &'a str,
        _argv: Vec<String>,
        _timeout: Duration,
        _cap: usize,
    ) -> Pin<Box<dyn Future<Output = Result<ExecOut, String>> + Send + 'a>> {
        Box::pin(async move { Err(self.reason.clone()) })
    }

    fn delete<'a>(&'a self, _job: &'a str) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {})
    }
}

fn want_uuid(payload: &Value, field: &str) -> Result<Uuid, JobFailure> {
    payload
        .get(field)
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent(format!("the job payload has no {field}")))
}

fn sha256_hex(value: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(value.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>()
}

/// The pinned configuration one produced case runs under.
struct PinnedAgent {
    model: String,
    /// The snapshot's `max_iterations` / the row's `max_iterations`.
    max_turns: i64,
    /// The snapshot's `timeout_secs * 1000` / the row's.
    timeout_ms: i64,
    /// The run's declared tool-call ceiling, or [`MAX_TOOL_CALLS`] when it declared none.
    max_tool_calls: u8,
    /// The capability agent a bound (snapshot-less) run names; the loop projects its row's tool
    /// surface itself and a step input may not supply tools.
    bound_agent: Option<Uuid>,
    /// The snapshot's `allowed_actions` projected through the registry — only for a snapshot-pinned
    /// run. Empty for the bound path, where the executor owns the projection.
    tools: Vec<Value>,
}

/// Produce one case's patch, then write it to the case.
pub async fn produce(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
) -> Result<(), JobFailure> {
    match ClusterSessionOps::from_env() {
        Ok(ops) => produce_with(pool, tenant, app_key, payload, &ops).await,
        Err(reason) => {
            let ops = UnconfiguredSessionOps { reason };
            produce_with(pool, tenant, app_key, payload, &ops).await
        }
    }
}

/// Produce one case with the session operations supplied by the caller.
///
/// Split from [`produce`] so a test can drive the exact flow — ensure, wait, exec, delete —
/// against a fake and prove the producer's decisions without a cluster.
pub async fn produce_with(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    payload: &Value,
    ops: &dyn SessionOps,
) -> Result<(), JobFailure> {
    let run_id = want_uuid(payload, "run_id")?;
    let instance_id = payload
        .get("instance_id")
        .and_then(Value::as_str)
        .ok_or_else(|| JobFailure::permanent("the job payload has no instance_id"))?;

    // ── 1. the run, the case and the subject, in one short scoped transaction ───────────
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    // The run's advisory lock is the producer's serial point (#1735 P4): the attempt spend and
    // the session binding are one reservation, so two producers of one case cannot both claim it.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("benchmark-{run_id}"))
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    let run = store::benchmark::get_run_tx(&mut tx, tenant, run_id)
        .await
        .map_err(db)?;
    if !matches!(run.arm.as_str(), "conveyor" | "baseline") {
        return Err(JobFailure::permanent(format!(
            "run {run_id} is arm {}; only the model arms are produced",
            run.arm
        )));
    }
    if matches!(run.status.as_str(), "succeeded" | "failed" | "cancelled") {
        return Ok(());
    }
    let Some(instance) = store::benchmark::producer_instances_tx(
        &mut tx,
        tenant,
        run.suite_id,
        Some(&[instance_id.to_owned()]),
    )
    .await
    .map_err(db)?
    .into_iter()
    .next() else {
        return Err(JobFailure::permanent(format!(
            "instance {instance_id} is not in the run's suite"
        )));
    };
    let (case_id, produce_status, stale_session): (Uuid, String, Option<String>) = sqlx::query_as(
        "SELECT id, produce_status, session_ref FROM benchmark_case
          WHERE tenant_id = $1 AND benchmark_run_id = $2 AND instance_id = $3",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(instance_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| JobFailure::permanent(format!("the case row: {error}")))?;
    // A re-delivered job (or P3d's collector) may have finished the case already. A producer that
    // died between its ledger write and its cleanup leaves the ref behind: remove it here, so a
    // finished case never holds an in-flight slot.
    if produce_status != "pending" {
        tx.commit().await.map_err(db)?;
        if let Some(stale) = stale_session {
            cleanup_session(pool, tenant, ops, case_id, &stale).await;
        }
        return Ok(());
    }
    // The process arm is card-scoped (S18 P3c): it starts a published process on a card and
    // waits across ticks, so its attempt is spent by that path when it starts — never here,
    // where a wait would consume the budget.
    if run.subject_kind == "process" {
        tx.commit().await.map_err(db)?;
        return produce_process(pool, tenant, app_key, &run, &instance, case_id).await;
    }
    // The material the owner's 2026-12-06 exception admits (CONTRACT §19). The conveyor arm works
    // the case in its session (test patch + test command); a `with_failing_test` baseline is told
    // the first failing test. The gold patch, PASS_TO_PASS and the eval-script document are never
    // selected, and the eval script only derives the fixed test command.
    let with_failing_test = run
        .options
        .get("with_failing_test")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let needs_material = run.arm == "conveyor" || (run.arm == "baseline" && with_failing_test);
    let material = if needs_material {
        match store::benchmark::session_instance_tx(&mut tx, tenant, run.suite_id, instance_id)
            .await
        {
            Ok(material) => Some(material),
            Err(BenchmarkStoreError::NoTestCommand { .. }) => {
                tx.commit().await.map_err(db)?;
                return record(
                    pool,
                    tenant,
                    case_id,
                    "no_attempt",
                    None,
                    "the instance carries no extractable test command",
                )
                .await;
            }
            Err(error) => return Err(db(error)),
        }
    } else {
        None
    };
    // A conveyor run started before the snapshot existed falls back to the agent row it names.
    // A baseline run never names an agent: its model is on the run options.
    let agent = if run.arm == "conveyor" && run.options.get("agent_snapshot").is_none() {
        let Some(agent_id) = run.capability_agent_id else {
            return Err(JobFailure::permanent(
                "a conveyor run must name the capability agent it measures",
            ));
        };
        Some(
            store::capability::get_agent_tx(&mut tx, tenant, agent_id)
                .await
                .map_err(db)?
                .ok_or_else(|| JobFailure::permanent("the capability agent is gone"))?,
        )
    } else {
        None
    };
    // The pinned configuration is resolved here, inside the first transaction: a run that pins a
    // snapshot executes exactly that snapshot (S18 §3), and the live row is read once for a
    // legacy run that predates snapshots.
    // The run may declare its tool-call ceiling (measured 2026-12-11: at 32 turns the agent hit
    // the fixed 24 before the turn cap, so raising turns alone could not move coverage). An
    // undeclared or out-of-range value keeps [`MAX_TOOL_CALLS`]; `benchmark_runs.start` validates
    // the declared value, so this is only the legacy/robust fallback.
    let max_tool_calls = run
        .options
        .get("max_tool_calls")
        .and_then(Value::as_u64)
        .and_then(|calls| u8::try_from(calls).ok())
        .filter(|calls| (1..=TOOL_CALL_CEILING).contains(calls))
        .unwrap_or(MAX_TOOL_CALLS);
    let pinned = if run.arm == "conveyor" {
        match (run.options.get("agent_snapshot"), agent) {
            (Some(snapshot), _) => {
                let model = snapshot
                    .get("model_ref")
                    .and_then(Value::as_str)
                    .filter(|model| !model.trim().is_empty())
                    .ok_or_else(|| {
                        JobFailure::permanent("the pinned agent snapshot has no model_ref")
                    })?;
                let max_turns = snapshot
                    .get("max_iterations")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| {
                        JobFailure::permanent("the pinned agent snapshot has no max_iterations")
                    })?;
                let timeout_secs = snapshot
                    .get("timeout_secs")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| {
                        JobFailure::permanent("the pinned agent snapshot has no timeout_secs")
                    })?;
                let tools = match project_tools(snapshot) {
                    Ok(tools) => tools,
                    Err(note) => {
                        tx.commit().await.map_err(db)?;
                        return record(pool, tenant, case_id, "no_attempt", None, &note).await;
                    }
                };
                Some(PinnedAgent {
                    model: model.to_owned(),
                    max_turns,
                    timeout_ms: timeout_secs * 1000,
                    max_tool_calls,
                    bound_agent: None,
                    tools,
                })
            }
            (None, Some(agent)) => Some(PinnedAgent {
                model: agent.model_ref,
                max_turns: i64::from(agent.max_iterations),
                timeout_ms: i64::from(agent.timeout_secs) * 1000,
                max_tool_calls,
                bound_agent: run.capability_agent_id,
                tools: Vec::new(),
            }),
            (None, None) => {
                return Err(JobFailure::permanent(
                    "the run has neither a pinned agent snapshot nor a live agent row",
                ));
            }
        }
    } else {
        None
    };
    // Spend one attempt now, so a producer that dies mid-call still consumes its budget and the
    // driver can bound the run (a re-delivered job cannot loop for ever). An in-flight WAIT
    // refunds this attempt below: the case made no model call of its own.
    let attempt = store::benchmark::begin_produce_tx(&mut tx, tenant, case_id)
        .await
        .map_err(db)?;
    // A session from an earlier attempt is dead by construction (the P2 name carries the
    // attempt): clear its binding under the run lock and delete the Job after commit.
    if let Some(stale) = stale_session.as_deref() {
        store::benchmark::clear_session_tx(&mut tx, tenant, case_id, stale)
            .await
            .map_err(db)?;
    }
    tx.commit().await.map_err(db)?;
    if let Some(stale) = stale_session {
        ops.delete(&stale).await;
    }

    match run.arm.as_str() {
        "conveyor" => {
            let material = material.expect("the conveyor arm reads the session material above");
            let pinned = pinned.expect("the conveyor arm resolves its pinned agent above");
            produce_in_session(
                pool, tenant, app_key, &run, &instance, case_id, attempt, ops, &material, &pinned,
            )
            .await
        }
        "baseline" => {
            produce_baseline(
                pool,
                tenant,
                app_key,
                &run,
                &instance,
                case_id,
                attempt,
                material.as_ref(),
                with_failing_test,
            )
            .await
        }
        _ => unreachable!("validated above"),
    }
}

/// The conveyor arm (S18 step 1, #1735 P4): the agent works the case in its session, and the
/// workspace diff is the patch.
#[allow(clippy::too_many_arguments)]
async fn produce_in_session(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run: &store::benchmark::Run,
    instance: &store::benchmark::ProducerInstance,
    case_id: Uuid,
    attempt: i32,
    ops: &dyn SessionOps,
    material: &SessionInstance,
    pinned: &PinnedAgent,
) -> Result<(), JobFailure> {
    // ── the session starts before the loop, and its binding is attempt-scoped ───────────
    let job = match ops
        .ensure(
            run.id,
            &instance.instance_id,
            attempt,
            &material.image,
            &material.test_patch,
        )
        .await
    {
        Ok(job) => job,
        Err(error) => {
            // The deterministic name is exactly what `ensure` attempted to create; a partial
            // create (the ConfigMap succeeded, the Job did not) is still removed.
            if let Ok(name) = Session::job_name(run.id, &instance.instance_id, attempt) {
                ops.delete(&name).await;
            }
            return record(
                pool,
                tenant,
                case_id,
                "no_attempt",
                None,
                &format!("the case session could not start: {error}"),
            )
            .await;
        }
    };
    let attached = async {
        let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
        let attached = store::benchmark::attach_session_tx(&mut tx, tenant, case_id, &job, attempt)
            .await
            .map_err(db)?;
        tx.commit().await.map_err(db)?;
        Ok::<bool, JobFailure>(attached)
    }
    .await;
    let attached = match attached {
        Ok(attached) => attached,
        Err(error) => {
            // The session exists but nothing points at it: remove it rather than wait for the TTL.
            ops.delete(&job).await;
            return Err(error);
        }
    };
    if !attached {
        // A newer attempt owns the case now: this delivery abandons its session, never steals.
        ops.delete(&job).await;
        return Ok(());
    }
    let outcome = drive_session(
        pool, tenant, app_key, run, instance, case_id, attempt, ops, material, pinned, &job,
    )
    .await;
    cleanup_session(pool, tenant, ops, case_id, &job).await;
    outcome
}

/// Everything after the session is bound: wait, drive the loop, extract the patch, record it.
#[allow(clippy::too_many_arguments)]
async fn drive_session(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run: &store::benchmark::Run,
    instance: &store::benchmark::ProducerInstance,
    case_id: Uuid,
    attempt: i32,
    ops: &dyn SessionOps,
    material: &SessionInstance,
    pinned: &PinnedAgent,
    job: &str,
) -> Result<(), JobFailure> {
    if let Err(error) = ops.wait_ready(job, SESSION_READY_TIMEOUT).await {
        // The session was created but never became ready. A re-delivery re-ensures the session
        // (the name is attempt-scoped) and waits again; the attempts cap bounds the loop. A
        // terminal `no_attempt` here would withhold a case over a transient sandbox start.
        tracing::warn!(
            case = %case_id,
            job = %job,
            %error,
            "benchmark: the case session is not ready; retrying"
        );
        return Err(JobFailure::retryable(format!(
            "the case session is not ready: {error}"
        )));
    }
    let request = session_step_input(pinned, instance, case_id);
    let outcome = run_step(
        pool,
        tenant,
        run.id,
        None,
        pinned.bound_agent,
        app_key,
        // Attempt-scoped: a new attempt must not replay a dead session's tool results.
        Some(&format!("benchmark.produce:{case_id}:a{attempt}")),
        1,
        &request,
    )
    .await;
    match outcome {
        Ok(_) => {}
        // The key is held by a call that has not settled: a WAIT, not a refusal (see `produce`).
        Err(error) if error.is_in_flight_conflict() => {
            let mut tx = store::begin_scoped(pool, tenant)
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            store::benchmark::refund_produce_tx(&mut tx, tenant, case_id)
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            tx.commit()
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            return Err(JobFailure::deferred(
                format!("agent.run: {error}; waiting for the claim to settle"),
                std::time::Duration::from_secs(u64::from(
                    error
                        .retry_after_secs
                        .unwrap_or(IN_FLIGHT_WAIT_FALLBACK_SECS),
                )),
            ));
        }
        // A transport-level fault: the call may or may not have happened, so retry.
        Err(error) if error.status >= 500 => {
            return Err(JobFailure::retryable(format!("agent.run: {error}")));
        }
        // A typed refusal (an unready binding, a scope, a cap): no graded call happened.
        Err(error) => {
            return record(
                pool,
                tenant,
                case_id,
                "no_attempt",
                None,
                &error.to_string(),
            )
            .await;
        }
    }
    // The workspace is the answer: reset the test-patch paths to HEAD (the session committed the
    // test patch, so HEAD carries it), stage new files, and diff HEAD.
    let text = match extract_patch(ops, job, &material.test_patch).await {
        Ok(text) => text,
        Err(note) => {
            return record(pool, tenant, case_id, "no_attempt", None, &note).await;
        }
    };
    if text.trim().is_empty() {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            "the agent produced no patch",
        )
        .await;
    }
    if text.len() > MAX_PATCH_BYTES {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            &format!("the produced patch is {} bytes, over the cap", text.len()),
        )
        .await;
    }
    if let Err(shape) = unified_diff_shape(&text) {
        return withhold(pool, tenant, case_id, &text, &shape).await;
    }
    let hash = sha256_hex(&text);
    record(
        pool,
        tenant,
        case_id,
        "ok",
        Some((text.as_str(), hash.as_str())),
        "",
    )
    .await
}

/// The baseline arm: one model call, source context, the unified-diff contract.
#[allow(clippy::too_many_arguments)]
async fn produce_baseline(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run: &store::benchmark::Run,
    instance: &store::benchmark::ProducerInstance,
    case_id: Uuid,
    attempt: i32,
    material: Option<&SessionInstance>,
    with_failing_test: bool,
) -> Result<(), JobFailure> {
    let Some(model) = run
        .options
        .get("model_ref")
        .and_then(Value::as_str)
        .filter(|model| !model.trim().is_empty())
    else {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            "the baseline run has no model_ref",
        )
        .await;
    };
    let source = match source_context(instance).await {
        Ok(source) => source,
        Err(note) => {
            return record(pool, tenant, case_id, "no_attempt", None, &note).await;
        }
    };
    let mut prompt = format!(
        "{}\n\n## Source files at the base commit\n\n{}",
        instance.problem_statement, source
    );
    // A baseline labelled `with_failing_test` actually carries failing-test material: the first
    // FAIL_TO_PASS id (the owner's exception admits it; PASS_TO_PASS never).
    if with_failing_test
        && let Some(first) = material.and_then(|material| material.fail_to_pass.first())
    {
        prompt.push_str(&format!(
            "\n\nThe failing test that must start passing:\n\n{first}"
        ));
    }
    let request = json!({
        "model": model,
        "messages": [
            { "role": "system", "content": BASELINE_SYSTEM },
            { "role": "user", "content": prompt }
        ],
        "tools": [],
        "max_turns": 1,
        "timeout_ms": BASELINE_TIMEOUT_MS,
        "context_budget": { "max_prompt_chars": BASELINE_MAX_PROMPT_CHARS },
    });
    let outcome = run_step(
        pool,
        tenant,
        run.id,
        None,
        None,
        app_key,
        Some(&format!("benchmark.produce:{case_id}:a{attempt}")),
        1,
        &request,
    )
    .await;
    let out = match outcome {
        Ok(out) => out,
        Err(error) if error.is_in_flight_conflict() => {
            let mut tx = store::begin_scoped(pool, tenant)
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            store::benchmark::refund_produce_tx(&mut tx, tenant, case_id)
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            tx.commit()
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
            return Err(JobFailure::deferred(
                format!("agent.run: {error}; waiting for the claim to settle"),
                std::time::Duration::from_secs(u64::from(
                    error
                        .retry_after_secs
                        .unwrap_or(IN_FLIGHT_WAIT_FALLBACK_SECS),
                )),
            ));
        }
        Err(error) if error.status >= 500 => {
            return Err(JobFailure::retryable(format!("agent.run: {error}")));
        }
        Err(error) => {
            return record(
                pool,
                tenant,
                case_id,
                "no_attempt",
                None,
                &error.to_string(),
            )
            .await;
        }
    };
    let text = out.output.trim().to_owned();
    if text.is_empty() || text == "NONE" {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            "the agent produced no patch",
        )
        .await;
    }
    if text.len() > MAX_PATCH_BYTES {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            &format!("the produced patch is {} bytes, over the cap", text.len()),
        )
        .await;
    }
    if let Err(shape) = unified_diff_shape(&text) {
        return withhold(pool, tenant, case_id, &text, &shape).await;
    }
    let hash = sha256_hex(&text);
    record(
        pool,
        tenant,
        case_id,
        "ok",
        Some((text.as_str(), hash.as_str())),
        "",
    )
    .await
}

/// The conveyor arm's step input. Split out so a unit test can pin the fields that never reach
/// the model wire — the trusted case id and the tool-call cap — as well as the surface that does.
fn session_step_input(
    pinned: &PinnedAgent,
    instance: &store::benchmark::ProducerInstance,
    case_id: Uuid,
) -> Value {
    let mut request = json!({
        "model": pinned.model,
        "messages": [
            { "role": "user", "content": conveyor_prompt(instance) }
        ],
        "max_turns": pinned.max_turns,
        "max_tool_calls": pinned.max_tool_calls,
        "timeout_ms": pinned.timeout_ms,
        // The trusted case id rides the step input; the model cannot name it (the sandbox tool
        // inputs are closed and carry no case field).
        "benchmark_case_id": case_id.to_string(),
    });
    if !pinned.tools.is_empty() {
        request["tools"] = json!(pinned.tools);
    }
    if let Some(agent_id) = pinned.bound_agent {
        request["capability_agent_id"] = json!(agent_id);
    }
    request
}

/// The conveyor arm's message: the instruction, the problem statement and the **paths** the fix
/// is expected to touch — never their contents. The agent reads the files with its read tool.
fn conveyor_prompt(instance: &store::benchmark::ProducerInstance) -> String {
    let mut text = format!(
        "{}\n\n## Problem statement\n\n{}",
        INSTRUCTION, instance.problem_statement
    );
    if !instance.oracle_files.is_empty() {
        text.push_str(
            "\n\n## Files the fix is expected to touch (paths only — read them with the tools)",
        );
        for path in &instance.oracle_files {
            text.push_str("\n- ");
            text.push_str(path);
        }
    }
    text
}

/// Project a pinned snapshot's `allowed_actions` into the loop's tool surface.
///
/// `tools.call` is the broker's dispatch action, never a model-facing tool; it is skipped. An
/// action the registry does not know is a typed refusal (a snapshot naming an action this build
/// cannot dispatch is a configuration fault, not a model failure).
fn project_tools(snapshot: &Value) -> Result<Vec<Value>, String> {
    let Some(actions) = snapshot.get("allowed_actions").and_then(Value::as_array) else {
        return Ok(Vec::new());
    };
    let mut tools = Vec::with_capacity(actions.len());
    for action in actions {
        let Some(name) = action.as_str() else {
            return Err(String::from(
                "the pinned agent's allowed_actions is not a list of action names",
            ));
        };
        if name == TOOLS_CALL {
            continue;
        }
        let Some(spec) = registry().get(name) else {
            return Err(format!(
                "the pinned agent names {name}, which is not a registered action"
            ));
        };
        tools.push(json!({
            "type": "function",
            "function": { "name": spec.name, "parameters": spec.input_schema() }
        }));
    }
    Ok(tools)
}

/// Extract the workspace patch: reset the test-patch paths to HEAD, stage new files, diff HEAD.
///
/// The session committed the case's test patch, so `HEAD` is the base the measured agent edits;
/// resetting the test-patch paths removes any agent edit to test files from the diff. `git add
/// -N -A` makes new files appear in `git diff HEAD`. The diff is capped one byte over
/// [`MAX_PATCH_BYTES`] so an over-cap workspace is a typed `no_attempt`, never a truncated patch.
async fn extract_patch(
    ops: &dyn SessionOps,
    job: &str,
    test_patch: &str,
) -> Result<String, String> {
    let paths = oracle_files(test_patch);
    if !paths.is_empty() {
        let mut argv = vec![
            "git".to_owned(),
            "checkout".to_owned(),
            "HEAD".to_owned(),
            "--".to_owned(),
        ];
        argv.extend(paths);
        let out = ops
            .exec(job, argv, EXEC_TIMEOUT, EXEC_CAP)
            .await
            .map_err(|error| {
                format!("the session could not reset the test-patch paths: {error}")
            })?;
        check_exec(&out, "git checkout HEAD -- <test-patch paths>")?;
    }
    let out = ops
        .exec(
            job,
            vec![
                "git".to_owned(),
                "add".to_owned(),
                "-N".to_owned(),
                "-A".to_owned(),
            ],
            EXEC_TIMEOUT,
            EXEC_CAP,
        )
        .await
        .map_err(|error| format!("the session could not stage the workspace: {error}"))?;
    check_exec(&out, "git add -N -A")?;
    let out = ops
        .exec(
            job,
            vec!["git".to_owned(), "diff".to_owned(), "HEAD".to_owned()],
            EXEC_TIMEOUT,
            MAX_PATCH_BYTES + 1,
        )
        .await
        .map_err(|error| format!("the session could not diff the workspace: {error}"))?;
    check_exec(&out, "git diff HEAD")?;
    Ok(out.stdout)
}

/// One exec step succeeded: no timeout and exit status 0.
fn check_exec(out: &ExecOut, what: &str) -> Result<(), String> {
    if out.timed_out {
        return Err(format!("{what} timed out in the case session"));
    }
    if out.exit_code != 0 {
        return Err(format!(
            "{what} exited {}: {}",
            out.exit_code,
            out.stderr.trim()
        ));
    }
    Ok(())
}

/// Delete the session and clear its binding. Best-effort: the reaper is the backstop, and a
/// teardown fault must not turn a recorded verdict into a retried job.
async fn cleanup_session(
    pool: &PgPool,
    tenant: TenantId,
    ops: &dyn SessionOps,
    case_id: Uuid,
    job: &str,
) {
    ops.delete(job).await;
    match store::begin_scoped(pool, tenant).await {
        Ok(mut tx) => {
            match store::benchmark::clear_session_tx(&mut tx, tenant, case_id, job).await {
                Ok(_) => {
                    if let Err(error) = tx.commit().await {
                        tracing::warn!(case = %case_id, %error, "benchmark: could not clear the session binding");
                    }
                }
                Err(error) => {
                    tracing::warn!(case = %case_id, %error, "benchmark: could not clear the session binding");
                }
            }
        }
        Err(error) => {
            tracing::warn!(case = %case_id, %error, "benchmark: could not clear the session binding");
        }
    }
}

/// The process arm (S18 P3c): one case is one `benchmark` card and one run of the process the
/// benchmark run pinned.
///
/// **The card is the case's home.** The process subjects execute through `process_runs.start`,
/// which needs a card on a board; the run's cards live on one host project/board/list keyed by
/// the benchmark run, so a re-delivered tick finds the same host and the same card.
///
/// **Waiting is free.** A live process is a tick that returns: the driver re-enqueues the next
/// tick (the job dedupe key only holds a live producer) and the case's attempt budget is left
/// untouched. The attempt is spent exactly once, on the tick that finds no process yet and
/// starts it — so a broken start is bounded, and a process that runs for minutes is not.
///
/// **Collection is the terminal tick** (P3d). A live process is a wait; a terminal one is read
/// through `runs.get`'s typed `RunOut.output` and recorded. The attempt was spent by the tick that
/// started the process, so neither waiting nor collecting spends another, and a terminal run can
/// never start a second process.
async fn produce_process(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    run: &store::benchmark::Run,
    instance: &store::benchmark::ProducerInstance,
    case_id: Uuid,
) -> Result<(), JobFailure> {
    let Some(process_id) = run.process_id else {
        return Err(JobFailure::permanent(
            "a process run must name the pinned swebench-fix process",
        ));
    };

    // ── 1. the host, the case's card, and this case's process run ────────────────────────
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let (board_id, list_id) = host_tx(&mut tx, tenant, run).await?;
    let existing =
        card_for_case_tx(&mut tx, tenant, board_id, list_id, &instance.instance_id).await?;
    if let Some(card_id) = existing
        && let Some((root_run_id, state)) = root_run_tx(&mut tx, tenant, card_id).await?
    {
        tx.commit().await.map_err(db)?;
        if matches!(state.as_str(), "succeeded" | "failed" | "cancelled") {
            // Terminal: this tick collects the case's typed output (P3d).
            return collect_process(pool, tenant, app_key, case_id, root_run_id, &state).await;
        }
        // Live: wait for the next tick. Nothing is spent and no second process is started.
        tracing::debug!(case = %case_id, %card_id, state, "benchmark process arm waits");
        return Ok(());
    }
    // The case was produced between the caller's read and here: never start a second process.
    let produce_status: String = sqlx::query_scalar(
        "SELECT produce_status FROM benchmark_case WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(case_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(db)?;
    if produce_status != "pending" {
        return Ok(());
    }
    // No process exists yet, so this tick is the one that produces: spend the one attempt.
    store::benchmark::begin_produce_tx(&mut tx, tenant, case_id)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    tx.commit().await.map_err(db)?;

    // ── 2. the card, through the same public action a person calls ───────────────────────
    let card_id = match existing {
        Some(card_id) => card_id,
        None => {
            let card = invoke_action(
                pool,
                tenant,
                app_key,
                "cards.create",
                json!({
                    "board_id": board_id,
                    "list_id": list_id,
                    "name": instance.instance_id,
                    // The model's only material: the card facts reach the compiled prompt, so
                    // the problem statement goes here and the answer key never does.
                    "description": instance.problem_statement,
                    "card_type_code": "benchmark",
                    "meta": {
                        "instance_id": instance.instance_id,
                        "base_commit": instance.base_commit,
                        "benchmark_run_id": run.id,
                        "benchmark_case_id": case_id,
                    },
                }),
            )
            .await;
            match card {
                Ok(card) => card
                    .get("id")
                    .and_then(Value::as_str)
                    .and_then(|raw| Uuid::parse_str(raw).ok())
                    .ok_or_else(|| JobFailure::permanent("cards.create returned no card id"))?,
                Err(error) if error.status >= 500 => {
                    return Err(JobFailure::retryable(format!("cards.create: {error}")));
                }
                Err(error) => {
                    return record(
                        pool,
                        tenant,
                        case_id,
                        "no_attempt",
                        None,
                        &format!("cards.create: {error}"),
                    )
                    .await;
                }
            }
        }
    };

    // ── 3. the process, pinned to the version the benchmark run measured ─────────────────
    let started = invoke_action(
        pool,
        tenant,
        app_key,
        "process_runs.start",
        json!({
            "card_id": card_id,
            "process_id": process_id,
            // The run's agent step is model-calling; the spend gate refuses an unbudgeted run
            // before its first call, so the case's ceiling travels on the run's inputs.
            "inputs": {"limits": {"cost_budget_usd": PROCESS_CASE_BUDGET_USD}},
        }),
    )
    .await;
    match started {
        Ok(_) => Ok(()),
        Err(error) if error.status >= 500 => Err(JobFailure::retryable(format!(
            "process_runs.start: {error}"
        ))),
        Err(error) => {
            // `uq_run_live` may have lost the card's slot to a concurrent start: wait, never
            // record a refusal for a process that did start.
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
            let running = root_run_tx(&mut tx, tenant, card_id).await?;
            tx.commit().await.map_err(db)?;
            if running.is_some() {
                return Ok(());
            }
            record(
                pool,
                tenant,
                case_id,
                "no_attempt",
                None,
                &format!("process_runs.start: {error}"),
            )
            .await
        }
    }
}

/// Collect a terminal process run into its case (S18 P3d).
///
/// **The typed output is the only source of the patch.** `runs.get` composes `RunOut.output`
/// from the process's declared `outputs` against its terminal step's stored output (P3b), so the
/// resolution — not this module — decides what the run produced. A failed or cancelled run, a
/// null/absent `patch`, an empty answer, the literal `NONE`, or a patch over the cap is
/// `no_attempt`: a patch is never invented from anything else.
///
/// **Collecting spends nothing.** The attempt was spent by the tick that started the process, and
/// `record_produced_tx` only writes a still-pending case, so a re-delivered collector cannot spend
/// a second attempt, rewrite a produced case, or start a second process.
async fn collect_process(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    case_id: Uuid,
    root_run_id: Uuid,
    state: &str,
) -> Result<(), JobFailure> {
    if state != "succeeded" {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            &format!("the process run ended {state}"),
        )
        .await;
    }
    let run = match invoke_action(
        pool,
        tenant,
        app_key,
        "runs.get",
        json!({ "id": root_run_id }),
    )
    .await
    {
        Ok(run) => run,
        // A read that failed in transport may succeed on the retry: no case outcome was written.
        Err(error) if error.status >= 500 => {
            return Err(JobFailure::retryable(format!("runs.get: {error}")));
        }
        // A typed refusal means the typed output is unavailable: withheld, never invented.
        Err(error) => {
            return record(
                pool,
                tenant,
                case_id,
                "no_attempt",
                None,
                &format!("runs.get: {error}"),
            )
            .await;
        }
    };
    let Some(patch) = run
        .get("run")
        .and_then(|run| run.get("output"))
        .and_then(|output| output.get("patch"))
        .and_then(Value::as_str)
    else {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            "the process run declares no patch",
        )
        .await;
    };
    let text = patch.trim();
    if text.is_empty() || text == "NONE" {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            "the process produced no patch",
        )
        .await;
    }
    if text.len() > MAX_PATCH_BYTES {
        return record(
            pool,
            tenant,
            case_id,
            "no_attempt",
            None,
            &format!("the produced patch is {} bytes, over the cap", text.len()),
        )
        .await;
    }
    if let Err(shape) = unified_diff_shape(text) {
        return withhold(pool, tenant, case_id, text, &shape).await;
    }
    let hash = sha256_hex(text);
    record(pool, tenant, case_id, "ok", Some((text, hash.as_str())), "").await
}

/// The host project/board/list one benchmark run's cards live on.
///
/// The project key is the run id, so every tick of every case of one run resolves the same
/// host, and a different run can never share it. Concurrent producer jobs (one per case) take
/// a transaction-scoped advisory lock on the key, so the first-create is a one-winner race and
/// the loser reads the winner's rows.
async fn host_tx(
    tx: &mut sqlx::PgConnection,
    tenant: TenantId,
    run: &store::benchmark::Run,
) -> Result<(Uuid, Uuid), JobFailure> {
    let key = format!("benchmark-{}", run.id);
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(&key)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
    let project = match store::project::get_project_by_key_tx(&mut *tx, tenant, &key)
        .await
        .map_err(db)?
    {
        Some(project) => project,
        None => {
            // The host is plumbing for this run's cards, not programme work: the marker is the
            // one `snapshot::test_row_reason` reads, so no public portfolio can count it.
            let mut project = NewProject::new(key, format!("Benchmark {}", run.label));
            project.meta = json!({ "test_row": true });
            store::project::insert_project_tx(&mut *tx, tenant, &project)
                .await
                .map_err(|error| JobFailure::retryable(format!("database: {error}")))?
        }
    };
    let board = match store::board::list_boards_tx(&mut *tx, tenant, project.id)
        .await
        .map_err(db)?
        .into_iter()
        .next()
    {
        Some(board) => board,
        None => store::board::insert_board_tx(
            &mut *tx,
            tenant,
            &store::board::NewBoard::new(project.id, "Benchmark"),
        )
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?,
    };
    let list = match store::list::list_of_kind_tx(&mut *tx, tenant, board.id, ListKind::Intake)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?
    {
        Some(record) => record.list,
        None => store::list::insert_list_tx(
            &mut *tx,
            tenant,
            &store::list::NewList::new(
                board.id,
                "Cases",
                rust_decimal::Decimal::ZERO,
                ListKind::Intake,
            ),
        )
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?,
    };
    Ok((board.id, list.id))
}

/// The case's card on the run's host list, matched by the instance it pins.
async fn card_for_case_tx(
    tx: &mut sqlx::PgConnection,
    tenant: TenantId,
    board_id: Uuid,
    list_id: Uuid,
    instance_id: &str,
) -> Result<Option<Uuid>, JobFailure> {
    sqlx::query_scalar(
        "SELECT id FROM card
          WHERE tenant_id = $1 AND board_id = $2 AND list_id = $3
            AND archived_at IS NULL AND meta->>'instance_id' = $4
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(board_id)
    .bind(list_id)
    .bind(instance_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(db)
}

/// The card's latest ROOT run — its id and status — when it has one.
///
/// Root-only: a child run shares its parent's card, so it must never be mistaken for the
/// process run the producer started.
async fn root_run_tx(
    tx: &mut sqlx::PgConnection,
    tenant: TenantId,
    card_id: Uuid,
) -> Result<Option<(Uuid, String)>, JobFailure> {
    sqlx::query_as(
        "SELECT id, status FROM run
          WHERE tenant_id = $1 AND card_id = $2 AND parent_run_id IS NULL
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(db)
}

/// Invoke one action as the engine's service principal and return its output document.
async fn invoke_action(
    pool: &PgPool,
    tenant: TenantId,
    app_key: &str,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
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
            request_id: Some(format!("benchmark.produce:{action}")),
            trace_id: None,
            depth: 1,
            app_key: app_key.to_owned(),
            usage: None,
        },
    )
    .await?;
    if !(200..300).contains(&outcome.status) {
        return Err(ActionError::new(
            outcome.status,
            "action_not_ok",
            format!("{action} answered {}", outcome.status),
        ));
    }
    Ok(outcome.body.get("output").cloned().unwrap_or(outcome.body))
}

/// A store read/write failed: retryable, never a dead letter.
///
/// Generic because the stores each return their own error enum; every one implements `Display`
/// and none of them is a typed refusal.
fn db<E: std::fmt::Display>(error: E) -> JobFailure {
    JobFailure::retryable(format!("database: {error}"))
}

/// Step back from `at` to the nearest UTF-8 character boundary.
///
/// A byte offset inside a multi-byte character would panic when the excerpt is sliced.
fn cut_at_boundary(text: &str, mut at: usize) -> usize {
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// One file's prompt block. A file within [`MAX_SOURCE_BYTES`] is included whole; a larger file is
/// carried as its head and tail around an explicit marker, so an over-cap source is still evidence
/// rather than a refused case.
fn source_block(path: &str, text: &str) -> String {
    if text.len() <= MAX_SOURCE_BYTES {
        return format!("### {path}\n```\n{text}\n```");
    }
    let head_end = cut_at_boundary(text, MAX_SOURCE_BYTES / 2);
    let mut tail_start = text.len() - MAX_SOURCE_BYTES / 2;
    while tail_start < text.len() && !text.is_char_boundary(tail_start) {
        tail_start += 1;
    }
    let omitted = tail_start - head_end;
    let head = &text[..head_end];
    let tail = &text[tail_start..];
    format!(
        "### {path}\n```\n{head}\n… [{path}: {} bytes; the middle {omitted} bytes are omitted — the first {} and last {} bytes are shown] …\n{tail}\n```",
        text.len(),
        head_end,
        text.len() - tail_start
    )
}

/// Fetch the instance's source files at its base commit for the baseline prompt.
///
/// The base is configurable so a test can serve the files without GitHub; production uses the
/// raw content host. A file over [`MAX_SOURCE_BYTES`] is carried as its head and tail around an
/// explicit marker, never refused. A fetch failure is still `no_attempt`, never a model failure.
async fn source_context(instance: &store::benchmark::ProducerInstance) -> Result<String, String> {
    let base = std::env::var("BENCHMARK_SOURCE_BASE")
        .unwrap_or_else(|_| "https://raw.githubusercontent.com".to_owned());
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|error| format!("the source client: {error}"))?;
    let mut files = Vec::new();
    for path in instance.oracle_files.iter().take(MAX_SOURCE_FILES) {
        let url = format!(
            "{}/{}/{}/{}",
            base.trim_end_matches('/'),
            instance.repo,
            instance.base_commit,
            path.trim_start_matches('/')
        );
        let response = client
            .get(&url)
            .send()
            .await
            .map_err(|error| format!("fetch {path}: {error}"))?;
        if !response.status().is_success() {
            return Err(format!("fetch {path}: {}", response.status()));
        }
        let text = response
            .text()
            .await
            .map_err(|error| format!("read {path}: {error}"))?;
        files.push(source_block(path, &text));
    }
    if files.is_empty() {
        Ok(String::from("(the instance names no source files)"))
    } else {
        Ok(files.join("\n\n"))
    }
}

/// Write the produced outcome and finish the job.
async fn record(
    pool: &PgPool,
    tenant: TenantId,
    case_id: Uuid,
    produce_status: &str,
    patch: Option<(&str, &str)>,
    note: &str,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    store::benchmark::record_produced_tx(
        &mut tx,
        tenant,
        case_id,
        produce_status,
        patch.map(|(text, _)| text),
        patch.map(|(_, hash)| hash),
        note,
    )
    .await
    .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    tx.commit()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    tracing::info!(case = %case_id, produce_status, note, "benchmark case produced");
    Ok(())
}

/// Withhold a produced patch the sandbox could not have applied.
///
/// The case is finalised as `apply_failed` with the shape reason in `detail` — the verdict class
/// and every run count are what a spent Job would have written. What changes is that no sandbox
/// Job is started to discover a malformed diff, and the reason separates a malformed patch from a
/// genuine base/patch mismatch.
async fn withhold(
    pool: &PgPool,
    tenant: TenantId,
    case_id: Uuid,
    text: &str,
    shape: &str,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant)
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    let hash = sha256_hex(text);
    let withheld =
        store::benchmark::withhold_malformed_tx(&mut tx, tenant, case_id, text, &hash, shape)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    if let Some((run_id, instance_id)) = withheld {
        store::benchmark::append_case_event_tx(
            &mut tx,
            tenant,
            run_id,
            &instance_id,
            "apply_failed",
        )
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        let refreshed = store::benchmark::refresh_run_counts_tx(&mut tx, tenant, run_id)
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        store::benchmark::append_run_event_tx(&mut tx, tenant, &refreshed, "benchmark_run.changed")
            .await
            .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
        tracing::info!(
            case = %case_id,
            run = %run_id,
            %instance_id,
            %shape,
            "benchmark case withheld: malformed patch"
        );
    }
    tx.commit()
        .await
        .map_err(|error| JobFailure::retryable(format!("database: {error}")))?;
    Ok(())
}

/// Whether `text` is a unified diff a `git apply` can consume.
///
/// This is a shape check, never a repair. The measured failure mode (#908) is a hunk header whose
/// declared counts disagree with its body, or a fragment with no file header; every apply tool
/// rejects those. A patch that fails this check is withheld as `apply_failed` with this reason; a
/// patch that passes it still goes to the sandbox, where a genuine base/patch mismatch is graded
/// exactly as before.
fn unified_diff_shape(text: &str) -> Result<(), String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0usize;
    let mut hunks = 0usize;
    let mut have_file = false;
    while i < lines.len() {
        let line = lines[i];
        if line.is_empty() {
            i += 1;
            continue;
        }
        // The section metadata `git diff` writes around a file's `---`/`+++` pair.
        if line.starts_with("diff --git ")
            || line.starts_with("index ")
            || line.starts_with("new file mode ")
            || line.starts_with("deleted file mode ")
            || line.starts_with("old mode ")
            || line.starts_with("new mode ")
            || line.starts_with("similarity index ")
            || line.starts_with("rename from ")
            || line.starts_with("rename to ")
        {
            i += 1;
            continue;
        }
        if line.starts_with("--- ") {
            let Some(next) = lines.get(i + 1) else {
                return Err(format!("line {}: a `---` header with no `+++` line", i + 1));
            };
            if !next.starts_with("+++ ") {
                return Err(format!(
                    "line {}: a `---` header not followed by `+++`",
                    i + 1
                ));
            }
            have_file = true;
            i += 2;
            continue;
        }
        if let Some(header) = line.strip_prefix("@@ ") {
            if !have_file {
                return Err(format!("line {}: a hunk with no file header", i + 1));
            }
            let (old_count, new_count) =
                parse_hunk_header(header).map_err(|error| format!("line {}: {error}", i + 1))?;
            i += 1;
            let (mut old_seen, mut new_seen) = (0usize, 0usize);
            while i < lines.len() {
                let body = lines[i];
                if body.starts_with(' ') {
                    old_seen += 1;
                    new_seen += 1;
                } else if body.starts_with('-') {
                    old_seen += 1;
                } else if body.starts_with('+') {
                    new_seen += 1;
                } else if body.starts_with('\\') {
                    // `\ No newline at end of file` describes the line before it; the hunk's
                    // counts never include it.
                } else {
                    break;
                }
                i += 1;
            }
            if old_seen != old_count || new_seen != new_count {
                return Err(format!(
                    "hunk `@@ {header}` declares -{old_count} +{new_count} but its body is \
                     -{old_seen} +{new_seen}"
                ));
            }
            hunks += 1;
            continue;
        }
        return Err(format!("line {}: not part of a hunk: `{line}`", i + 1));
    }
    if !have_file {
        return Err(String::from("no `---`/`+++` file header"));
    }
    if hunks == 0 {
        return Err(String::from("no hunk"));
    }
    Ok(())
}

/// Parse the text after `@@ `: `-old[,count] +new[,count] @@`.
fn parse_hunk_header(header: &str) -> Result<(usize, usize), String> {
    let (old_spec, rest) = header
        .split_once(' ')
        .ok_or_else(|| String::from("a hunk header with no new range"))?;
    let old_count = parse_hunk_range(old_spec, '-')?;
    let (new_spec, tail) = rest
        .split_once(' ')
        .ok_or_else(|| String::from("a hunk header with no closing `@@`"))?;
    if !tail.starts_with("@@") {
        return Err(String::from("a hunk header with no closing `@@`"));
    }
    let new_count = parse_hunk_range(new_spec, '+')?;
    Ok((old_count, new_count))
}

/// A hunk range's count: the number after the comma, or `1` when the comma is omitted.
fn parse_hunk_range(spec: &str, sign: char) -> Result<usize, String> {
    let body = spec
        .strip_prefix(sign)
        .ok_or_else(|| format!("a hunk range `{spec}` without its `{sign}`"))?;
    let count = match body.split_once(',') {
        Some((_start, count)) => count,
        None => "1",
    };
    count
        .parse::<usize>()
        .map_err(|_| format!("a hunk range `{spec}` whose count is not a number"))
}

#[cfg(test)]
mod tests {
    use super::unified_diff_shape;

    /// A well-formed `git diff` the sandbox can apply: one file, one hunk, real counts.
    ///
    /// `concat!`, not `\`-continuations: a backslash-newline in a string literal also strips the
    /// next line's leading whitespace, which would remove every context marker.
    const VALID: &str = concat!(
        "diff --git a/django/core.py b/django/core.py\n",
        "--- a/django/core.py\n",
        "+++ b/django/core.py\n",
        "@@ -60,7 +60,7 @@ class Base:\n",
        " class Base:\n",
        " \n",
        "     def render(self):\n",
        "-        return self.value\n",
        "+        return str(self.value)\n",
        " \n",
        "     def close(self):\n",
        "         pass\n",
    );

    #[test]
    fn a_well_formed_diff_passes_the_shape_check() {
        assert_eq!(unified_diff_shape(VALID), Ok(()));
    }

    #[test]
    fn the_omitted_count_means_one() {
        let diff = "--- a/x.py\n+++ b/x.py\n@@ -1 +1 @@\n-a\n+b\n";
        assert_eq!(unified_diff_shape(diff), Ok(()));
    }

    #[test]
    fn a_hunk_whose_counts_disagree_with_its_body_is_refused() {
        // The measured 2026-11-27 shape: a three-line header over seven changed lines.
        let diff = "--- a/x.py\n+++ b/x.py\n@@ -1,3 +1,3 @@\n-a\n-b\n+a\n+b\n+c\n+d\n+e\n+f\n+g\n";
        let error = unified_diff_shape(diff).expect_err("a fabricated range must be refused");
        assert!(error.contains("declares -3 +3"), "{error}");
        assert!(error.contains("body is -2 +7"), "{error}");
    }

    #[test]
    fn a_fragment_with_no_file_header_is_refused() {
        let diff = "@@ -1,3 +1,3 @@\n-a\n-b\n+a\n+b\n";
        let error = unified_diff_shape(diff).expect_err("a bare hunk must be refused");
        assert!(error.contains("no file header"), "{error}");
    }

    #[test]
    fn a_prose_answer_is_refused() {
        let error =
            unified_diff_shape("I cannot see the repository.").expect_err("prose must be refused");
        assert!(error.contains("not part of a hunk"), "{error}");
    }

    #[test]
    fn a_fenced_diff_is_refused() {
        let diff = format!("```diff\n{VALID}```\n");
        let error = unified_diff_shape(&diff).expect_err("a fence cannot be applied");
        assert!(error.contains("not part of a hunk"), "{error}");
    }

    #[test]
    fn a_multi_hunk_multi_file_diff_is_accepted() {
        let diff = concat!(
            "diff --git a/x.py b/x.py\n",
            "index 111..222 100644\n",
            "--- a/x.py\n",
            "+++ b/x.py\n",
            "@@ -1,2 +1,3 @@\n",
            " a\n",
            "+b\n",
            " c\n",
            "@@ -9,2 +10,2 @@\n",
            "-x\n",
            "+y\n",
            " z\n",
            "diff --git a/y.py b/y.py\n",
            "--- a/y.py\n",
            "+++ b/y.py\n",
            "@@ -4 +4 @@\n",
            "-p\n",
            "+q\n",
        );
        assert_eq!(unified_diff_shape(diff), Ok(()));
    }

    #[test]
    fn the_no_newline_marker_is_not_counted() {
        let diff =
            "--- a/x.py\n+++ b/x.py\n@@ -1,2 +1,2 @@\n a\n-b\n+c\n\\ No newline at end of file\n";
        assert_eq!(unified_diff_shape(diff), Ok(()));
    }

    /// The step input's fields that never reach the model wire: the trusted case id, the
    /// tool-call cap and the pinned caps. The wire surface itself is asserted in
    /// `tests/benchmark_producer.rs` (`@verify=EXECTOOLS-P4.1`).
    #[test]
    fn the_session_step_input_carries_the_trusted_case_and_the_tool_cap() {
        use super::{MAX_TOOL_CALLS, PinnedAgent, session_step_input};
        use conveyor_store::benchmark::ProducerInstance;
        use serde_json::json;
        use uuid::Uuid;

        let tools = vec![json!({
            "type": "function",
            "function": {"name": "benchmark_sandbox.read_file", "parameters": {"type": "object"}}
        })];
        let pinned = PinnedAgent {
            model: "test-model".to_owned(),
            max_turns: 8,
            timeout_ms: 300_000,
            max_tool_calls: MAX_TOOL_CALLS,
            bound_agent: None,
            tools: tools.clone(),
        };
        let instance = ProducerInstance {
            instance_id: "repo__i-0".to_owned(),
            repo: "django/django".to_owned(),
            base_commit: "0".repeat(40),
            image: "registry.example.com/x@sha256:abc".to_owned(),
            problem_statement: "fix it".to_owned(),
            oracle_files: vec!["django/core.py".to_owned()],
        };
        let case_id = Uuid::now_v7();
        let request = session_step_input(&pinned, &instance, case_id);
        assert_eq!(request["benchmark_case_id"], json!(case_id.to_string()));
        assert_eq!(request["max_tool_calls"], json!(MAX_TOOL_CALLS));
        assert_eq!(request["max_turns"], json!(8));
        assert_eq!(request["timeout_ms"], json!(300_000));
        assert_eq!(request["tools"], json!(tools));
        assert!(
            request.get("capability_agent_id").is_none(),
            "a snapshot-pinned run is not bound to the live row"
        );
        let text = request.to_string();
        assert!(text.contains("django/core.py"), "{text}");
        assert!(!text.contains("GOLD"), "{text}");

        // A run that declares its tool budget carries that value, not the default (S18DEF.5).
        let declared = PinnedAgent {
            model: "test-model".to_owned(),
            max_turns: 32,
            timeout_ms: 300_000,
            max_tool_calls: 40,
            bound_agent: None,
            tools: Vec::new(),
        };
        let request = session_step_input(&declared, &instance, case_id);
        assert_eq!(request["max_tool_calls"], json!(40));
        assert_eq!(request["max_turns"], json!(32));

        // A snapshot-less (bound) run keeps the executor's own projection: no tools in the input,
        // the capability agent named, the case id still trusted.
        let bound = PinnedAgent {
            model: "test-model".to_owned(),
            max_turns: 8,
            timeout_ms: 300_000,
            max_tool_calls: MAX_TOOL_CALLS,
            bound_agent: Some(Uuid::now_v7()),
            tools: Vec::new(),
        };
        let request = session_step_input(&bound, &instance, case_id);
        assert_eq!(
            request["capability_agent_id"],
            json!(bound.bound_agent.unwrap().to_string())
        );
        assert!(request.get("tools").is_none());
        assert_eq!(request["benchmark_case_id"], json!(case_id.to_string()));
    }
}
