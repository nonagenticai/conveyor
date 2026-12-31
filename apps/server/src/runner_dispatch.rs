#![forbid(unsafe_code)]
//! `runner.dispatch` and the poll that follows it — how a heavy capability runs in a pod instead of
//! in this process (#144 P5, ADR 0007 §Decision 3–4).
//!
//! **One ledger row, two steps, one attempt.** The job row is claimed once to dispatch and claimed
//! again to poll. The second claim is a continuation: the handler returns
//! [`JobFailure::deferred`], the worker calls `store::jobs::defer`, and the claim statement skips
//! the `attempts` increment. `runner_run.attempt` therefore stays put, which matters because
//! `(job_id, attempt)` is the pod's idempotency key.
//!
//! **The pod is not trusted with the verdict.** It records its result through `POST /result`; this
//! poll re-validates that result against the instruction the attempt was dispatched with, checks
//! every artefact against the sha256 of the bytes it uploaded, and only then finishes the job. A
//! result that names bytes conveyor does not hold is refused, and a transient failure spends the
//! single retry the ledger allows.
//!
//! **The dispatch is where the credential is minted.** The job token lives only in the attempt's
//! Kubernetes Secret; it is never written to this database, never logged, and it expires with the
//! instruction's deadline plus a short grace period.
//!
//! Fail-closed throughout: no image for the kind, no token key, no base URL or no Kubernetes
//! configuration is a PERMANENT failure naming the missing setting, never a guess.

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use conveyor_api::Config;
use conveyor_auth::job_token;
use conveyor_domain::runner::{
    CONTRACT, ErrorClass, Instruction, JobEnvelope, Limits, MEMORY_KILLED, RunResult, Status,
};
use conveyor_runner::{Cluster, Dispatch};
use conveyor_store as store;
use serde_json::json;

use crate::worker::JobFailure;

/// How soon a dispatched job is polled again. Short, because the poll is what notices a pod that
/// died and spends the one retry; the ledger's `run_after` is what paces it.
pub const POLL_AFTER_SECS: u64 = 5;

/// Extra life on the token past the instruction's deadline: the pod must still be able to post its
/// result at the moment the deadline fires, or a job that finished exactly on time is unreportable.
pub const TOKEN_GRACE_SECS: i64 = 300;

/// How long after its deadline a live attempt is considered abandoned. The Job's own
/// `activeDeadlineSeconds` fires first; this is the backstop for a pod that never starts.
pub const DEADLINE_SLACK_SECS: i64 = 120;

/// Attempts older than this are swept by `runner.reap`, whatever their state. A media job's wall
/// clock is minutes, so a day-old live attempt has no reader.
pub const REAP_AFTER_HOURS: i64 = 24;

/// The default caps a runner job gets when its payload declares none. Deliberately modest: a
/// capability that needs more says so in the payload, and the instruction is the record.
fn default_limits() -> Limits {
    Limits {
        cpu_millis: 500,
        memory_bytes: 512 * 1024 * 1024,
        wall_secs: 900,
        max_output_bytes: 256 * 1024 * 1024,
    }
}

/// True when this job kind runs in a pod. The deployment's image map is the registry of runner
/// kinds — a kind absent from it is not one, and the ordinary handler dispatch handles it.
pub fn handles(config: &Config, kind: &str) -> bool {
    config.runner_image(kind).is_some()
}

/// True when the worker must route `kind` to the runner dispatch even before it consults the
/// deployment's image map.
///
/// The image map decides whether a kind *is* runner-backed in this deployment; this answers
/// whether the build *knows* the kind. A known runner kind with no configured image must reach
/// [`step_with`], so the deployment's gap is refused permanently and by name — routing it to the
/// ordinary handler would hide the configuration error behind an unknown-kind failure
/// (conveyor#1693).
pub fn routes_to_runner(config: &Config, kind: &str) -> bool {
    handles(config, kind) || known_runner_kind(kind)
}

/// Every runner job kind this build ships, whatever the deployment maps.
///
/// This is transport, not evidence: the scenario-executor registry decides whose attempt proves a
/// scenario; this list only says which kinds are dispatched to a pod. It includes the **executor-
/// only** media kinds (`media.proxy`, `media.waveform`) whose actions live in studio, so a kind
/// that can be enqueued is never mistaken for an unknown job kind and silently dropped
/// (conveyor#2935 DI-1.4).
pub fn runner_job_kinds() -> impl Iterator<Item = &'static str> {
    conveyor_actions::media::KINDS
        .iter()
        .chain(conveyor_actions::media::EXECUTOR_ONLY_KINDS.iter())
        .copied()
        .chain(std::iter::once(conveyor_actions::verify::VERIFY_COMMAND))
        .chain(std::iter::once(
            conveyor_actions::content::build_verify::KIND,
        ))
}

/// The runner kinds this build ships, whatever the deployment maps.
fn known_runner_kind(kind: &str) -> bool {
    runner_job_kinds().any(|candidate| candidate == kind)
}

/// Build the instruction a dispatch sends. The payload owns the capability's vocabulary; this
/// function only adds the identity and the deadline.
///
/// The payload is read through [`JobEnvelope`], the SAME type the media actions serialize. That is
/// the whole boundary: a producer cannot emit a key this function does not read, and a payload
/// that does not deserialize is refused `Permanent` before a Kubernetes object exists. The previous
/// three independent `payload.get` arms could only ever notice an absent key, not a malformed one.
///
/// `payload.result` is the job row's result channel, written by the report route when an attempt
/// succeeds (the capability's own document, which `studio.render_finalize` reads). It is not part
/// of the producer's envelope, so it is stripped before the strict parse — otherwise a job that is
/// ever re-dispatched after a report would be refused as a malformed envelope.
fn instruction_for(
    job: &store::jobs::Job,
    base_url: &str,
    now: DateTime<Utc>,
) -> Result<Instruction, JobFailure> {
    let mut payload = job.payload.clone();
    if let Some(object) = payload.as_object_mut() {
        object.remove("result");
    }
    let envelope: JobEnvelope = serde_json::from_value(payload).map_err(|error| {
        JobFailure::permanent(format!("the job envelope is not runner/v1: {error}"))
    })?;
    let limits = envelope.limits.unwrap_or_else(default_limits);
    let correlation_id = envelope.correlation_id.unwrap_or(job.id);
    let instruction = Instruction {
        schema: CONTRACT.to_owned(),
        job_id: job.id,
        tenant: job.tenant_id,
        kind: job.kind.clone(),
        attempt: job.attempts,
        correlation_id,
        deadline_unix_ms: (now + ChronoDuration::seconds(limits.wall_secs)).timestamp_millis(),
        params: envelope.params.unwrap_or_else(|| json!({})),
        inputs: envelope.inputs,
        outputs: envelope.outputs,
        limits,
        conveyor_base_url: base_url.trim_end_matches('/').to_owned(),
        trace_id: job.id.to_string(),
    };
    instruction.validate().map_err(|error| {
        JobFailure::permanent(format!("the instruction is not runner/v1: {error}"))
    })?;
    Ok(instruction)
}

/// The production entry point: build the cluster client from the environment and step once.
pub async fn step(
    pool: &sqlx::PgPool,
    config: &Config,
    tenant: conveyor_domain::TenantId,
    job: &store::jobs::Job,
) -> Result<(), JobFailure> {
    let cluster = Cluster::from_env()
        .map_err(|error| JobFailure::permanent(format!("the runner is not configured: {error}")))?;
    step_with(pool, config, tenant, job, &cluster).await
}

/// One step of a runner job, with the cluster supplied so a test can drive the exact state machine
/// against a stub API server.
pub async fn step_with(
    pool: &sqlx::PgPool,
    config: &Config,
    tenant: conveyor_domain::TenantId,
    job: &store::jobs::Job,
    cluster: &Cluster,
) -> Result<(), JobFailure> {
    let image = config
        .runner_image(&job.kind)
        .ok_or_else(|| JobFailure::permanent(format!("no image is configured for {}", job.kind)))?;
    let base_url = config.runner_base_url.as_deref().ok_or_else(|| {
        JobFailure::permanent(
            "CONVEYOR_RUNNER_BASE_URL is not configured, so a pod cannot call back",
        )
    })?;
    let key = config.job_token_key.as_ref().ok_or_else(|| {
        JobFailure::permanent(
            "CONVEYOR_JOB_TOKEN_KEY is not configured, so no pod token can be minted",
        )
    })?;

    let run = store::runner::attempt(pool, tenant, job.id, job.attempts)
        .await
        .map_err(db)?;
    match run {
        None => {
            dispatch(pool, tenant, job, image, base_url, key, cluster).await?;
            Err(JobFailure::deferred(
                "dispatched; polling",
                std::time::Duration::from_secs(POLL_AFTER_SECS),
            ))
        }
        Some(run) => poll(pool, tenant, job, &run, cluster).await,
    }
}

async fn dispatch(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    job: &store::jobs::Job,
    image: &str,
    base_url: &str,
    key: &job_token::JobTokenKey,
    cluster: &Cluster,
) -> Result<(), JobFailure> {
    let now = Utc::now();
    let instruction = instruction_for(job, base_url, now)?;
    if job.attempts > 1 {
        refuse_spent_login(pool, tenant, job, &instruction, cluster).await?;
    }
    let ttl = std::time::Duration::from_secs(
        (instruction.limits.wall_secs + TOKEN_GRACE_SECS).max(TOKEN_GRACE_SECS) as u64,
    );
    let token = job_token::mint(
        key,
        &job_token::JobClaims {
            job_id: job.id,
            tenant,
            attempt: job.attempts,
            expires_at: job_token::expires_at(now, ttl),
        },
    );

    let dispatch = Dispatch {
        namespace: cluster.namespace().to_owned(),
        image: image.to_owned(),
        pull_secret: cluster.pull_secret().to_owned(),
        node_selector: None,
        toleration: None,
    };
    let manifests = conveyor_runner::manifests(&instruction, &dispatch, &token)
        .map_err(|error| JobFailure::permanent(format!("the Job spec is unusable: {error}")))?;

    // ConfigMap, then Secret, then the attempt row, then the Job that references them. The attempt
    // row MUST commit before the Job exists: a cached pod starts within a second and calls
    // `/api/jobs/{id}/inputs` immediately, and the fence in `crates/api/src/job_routes.rs` refuses
    // it `job_token_refused` unless `runner_run` already holds the attempt (measured live
    // 2026-12-24 on a 77-chapter render: the pod called 763 ms after start, before `begin`).
    cluster
        .create_config_map(&manifests.config_map, &manifests.name)
        .await
        .map_err(cluster_failure)?;
    cluster
        .create_secret(&manifests.secret, &manifests.name)
        .await
        .map_err(cluster_failure)?;
    let instruction = serde_json::to_value(&instruction).map_err(|error| {
        JobFailure::permanent(format!("the instruction does not serialise: {error}"))
    })?;
    let begun = store::runner::begin(
        pool,
        tenant,
        &store::runner::NewRun {
            job_id: job.id,
            attempt: job.attempts,
            image,
            namespace: cluster.namespace(),
            job_name: &manifests.name,
            instruction,
        },
    )
    .await
    .map_err(db)?;
    if let Err(error) = cluster.create_job(&manifests.job, &manifests.name).await {
        // A row recorded by this dispatch with no Job behind it must not read as a live attempt.
        if let Some(run) = begun
            && let Err(cleanup) = store::runner::finish(pool, tenant, run.id, "lost").await
        {
            tracing::warn!(%cleanup, job = %job.id, "could not mark the failed dispatch's attempt lost");
        }
        return Err(cluster_failure(error));
    }
    Ok(())
}

async fn poll(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    job: &store::jobs::Job,
    run: &store::runner::Run,
    cluster: &Cluster,
) -> Result<(), JobFailure> {
    let run_id = run.id;
    let instruction: Instruction =
        serde_json::from_value(run.instruction.clone()).map_err(|error| {
            JobFailure::permanent(format!("the stored instruction is unreadable: {error}"))
        })?;

    // `succeeded` and `failed` are here too: a worker that died between marking the attempt and
    // writing the job row left a verdict nobody recorded. Reading it again is safe, because
    // `runner::finish` never moves a terminal row and the job row is only written by the caller.
    if matches!(run.status.as_str(), "reported" | "succeeded" | "failed") {
        return finish_from_result(pool, tenant, job, run_id, &instruction).await;
    }

    let deadline = instruction
        .deadline()
        .ok_or_else(|| JobFailure::permanent("the instruction has no deadline"))?;
    if Utc::now() > deadline + ChronoDuration::seconds(DEADLINE_SLACK_SECS) {
        abandon(cluster, &run.job_name).await;
        store::runner::finish(pool, tenant, run_id, "lost")
            .await
            .map_err(db)?;
        return Err(JobFailure::permanent(format!(
            "attempt {} passed its deadline without a result",
            run.attempt
        )));
    }

    match cluster.job_state(&run.job_name).await {
        Ok(conveyor_runner::JobState::Running) => {
            if run.status == "dispatched" {
                store::runner::mark_running(pool, tenant, job.id, run.attempt)
                    .await
                    .map_err(db)?;
            }
            Err(JobFailure::deferred(
                "still running",
                std::time::Duration::from_secs(POLL_AFTER_SECS),
            ))
        }
        // The pod exited 0 but has not posted its result yet; give it the grace period.
        Ok(conveyor_runner::JobState::Succeeded) => Err(JobFailure::deferred(
            "the pod finished; waiting for its result",
            std::time::Duration::from_secs(POLL_AFTER_SECS),
        )),
        Ok(conveyor_runner::JobState::Failed { reason }) => {
            // Read before `abandon` deletes the Job and, with it, the pod's container status.
            let memory_kill = cluster
                .memory_kill(&run.job_name, &reason)
                .await
                .unwrap_or_else(|error| {
                    tracing::warn!(%error, job = %job.id, "could not read how the pod died");
                    None
                });
            abandon(cluster, &run.job_name).await;
            store::runner::finish(pool, tenant, run_id, "lost")
                .await
                .map_err(db)?;
            let message = match memory_kill {
                Some(how) => format!(
                    "{MEMORY_KILLED}: attempt {} {how}; its limit is {} MiB",
                    run.attempt,
                    instruction.limits.memory_bytes / (1024 * 1024)
                ),
                None => format!("attempt {} died without a result: {reason}", run.attempt),
            };
            // A pod that died before reporting is exactly the infrastructure failure the ledger
            // retries once; `max_attempts` is what stops a second death from looping.
            Err(retry_unless_spent(pool, tenant, &instruction, message).await)
        }
        // The Job is created before the first poll and a read by name is consistent, so a missing
        // one was deleted; it is not merely not visible yet.
        Err(conveyor_runner::RunnerError::NotFound { .. }) => {
            abandon(cluster, &run.job_name).await;
            store::runner::finish(pool, tenant, run_id, "lost")
                .await
                .map_err(db)?;
            let message = format!("attempt {}: the Kubernetes Job is gone", run.attempt);
            Err(retry_unless_spent(pool, tenant, &instruction, message).await)
        }
        Err(error) => {
            let message = format!("the Kubernetes API is not answering: {error}");
            // The pod may still be working. A new attempt could not log in, so keep polling this
            // one; the deadline check above bounds the wait.
            if one_time_input_served(pool, tenant, &instruction)
                .await
                .map_err(db)?
            {
                return Err(JobFailure::deferred(
                    message,
                    std::time::Duration::from_secs(POLL_AFTER_SECS),
                ));
            }
            Err(JobFailure::retryable(message))
        }
    }
}

/// True when the byte route has already served (and so deleted) a sealed session or login this
/// instruction declares. Only the row's existence is read; nothing is decrypted.
///
/// The one-time code is left out on purpose: its row does not exist until a person answers, so
/// its absence proves nothing, and it never travels without a login.
async fn one_time_input_served(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    instruction: &Instruction,
) -> Result<bool, sqlx::Error> {
    let names: Vec<&str> = ["session_secret", "login_secret"]
        .into_iter()
        .filter_map(|key| instruction.params.get(key).and_then(|name| name.as_str()))
        .collect();
    if names.is_empty() {
        return Ok(false);
    }
    let mut tx = store::begin_scoped(pool, tenant).await?;
    let mut served = false;
    for name in names {
        served |= !store::secret::exists_named_tx(&mut tx, tenant, name).await?;
    }
    tx.commit().await?;
    Ok(served)
}

fn login_spent(cause: &str) -> JobFailure {
    JobFailure::permanent(format!(
        "{cause}; not retried, the one-time login was already used"
    ))
}

/// Stop a second dispatch whose one-time input is gone, whatever counted the new attempt.
///
/// [`retry_unless_spent`] covers a failure the poll saw. A claim after an expired lease, or a
/// database error, counts an attempt without it. If the earlier pod is still working, or its
/// attempt holds a result, the job goes back to that attempt; otherwise it ends with the recorded
/// cause.
async fn refuse_spent_login(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    job: &store::jobs::Job,
    instruction: &Instruction,
    cluster: &Cluster,
) -> Result<(), JobFailure> {
    // An unreadable answer must not spend the last attempt and overwrite the first cause.
    let again = |error: sqlx::Error| {
        JobFailure::deferred(
            format!("database: {error}"),
            std::time::Duration::from_secs(POLL_AFTER_SECS),
        )
    };
    if !one_time_input_served(pool, tenant, instruction)
        .await
        .map_err(again)?
    {
        return Ok(());
    }
    let earlier = store::runner::latest(pool, tenant, job.id)
        .await
        .map_err(again)?;
    let holds_result = |run: &store::runner::Run| {
        run.result.is_some() && matches!(run.status.as_str(), "reported" | "succeeded" | "failed")
    };
    if let Some(run) = earlier.filter(|run| !run.is_terminal() || holds_result(run)) {
        let in_time = serde_json::from_value::<Instruction>(run.instruction.clone())
            .ok()
            .and_then(|instruction| instruction.deadline())
            .is_some_and(|deadline| {
                Utc::now() <= deadline + ChronoDuration::seconds(DEADLINE_SLACK_SECS)
            });
        if let Some(lease) = job.lease_token
            && (in_time || holds_result(&run))
        {
            store::jobs::resume_attempt(pool, tenant, job.id, lease, run.attempt)
                .await
                .map_err(again)?;
            return Err(JobFailure::deferred(
                format!("going back to attempt {}", run.attempt),
                std::time::Duration::from_secs(POLL_AFTER_SECS),
            ));
        }
        abandon(cluster, &run.job_name).await;
        store::runner::finish(pool, tenant, run.id, "lost")
            .await
            .map_err(again)?;
    }
    Err(login_spent(job.last_error.as_deref().unwrap_or(
        "the earlier attempt ended without a recorded cause",
    )))
}

/// Spend the ledger's retry, unless the attempt consumed a one-time input: a second attempt would
/// only fail `input_unavailable` and overwrite the cause that matters. The secret stays
/// serve-and-delete; the caller starts a new job with a new login instead.
async fn retry_unless_spent(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    instruction: &Instruction,
    message: String,
) -> JobFailure {
    match one_time_input_served(pool, tenant, instruction).await {
        Ok(false) => JobFailure::retryable(message),
        Ok(true) => login_spent(&message),
        Err(error) => {
            tracing::warn!(%error, "could not read whether the one-time input was served");
            JobFailure::retryable(message)
        }
    }
}

/// Consume a reported result: validate it, bind its artefacts to the bytes conveyor actually holds,
/// then finish the attempt and the job together.
async fn finish_from_result(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    job: &store::jobs::Job,
    run_id: uuid::Uuid,
    instruction: &Instruction,
) -> Result<(), JobFailure> {
    let value = store::runner::attempt(pool, tenant, job.id, job.attempts)
        .await
        .map_err(db)?
        .and_then(|run| run.result)
        .ok_or_else(|| JobFailure::permanent("the attempt reports a result it does not hold"))?;
    let result: RunResult = serde_json::from_value(value).map_err(|error| {
        JobFailure::permanent(format!("the stored result is unreadable: {error}"))
    })?;
    if let Err(error) = result.validate(instruction) {
        store::runner::finish(pool, tenant, run_id, "failed")
            .await
            .map_err(db)?;
        return Err(JobFailure::permanent(format!(
            "the result does not satisfy runner/v1: {error}"
        )));
    }

    let stored = store::runner::artefacts(pool, tenant, run_id)
        .await
        .map_err(db)?;
    for artefact in &result.artefacts {
        let Some(row) = stored.iter().find(|row| row.name == artefact.name) else {
            store::runner::finish(pool, tenant, run_id, "failed")
                .await
                .map_err(db)?;
            return Err(JobFailure::permanent(format!(
                "the result names artefact {:?}, which was never uploaded",
                artefact.name
            )));
        };
        if row.sha256 != artefact.sha256 || row.bytes != artefact.bytes {
            store::runner::finish(pool, tenant, run_id, "failed")
                .await
                .map_err(db)?;
            return Err(JobFailure::permanent(format!(
                "artefact {:?} does not match the bytes conveyor stored",
                artefact.name
            )));
        }
    }

    match result.status {
        Status::Succeeded => {
            store::runner::finish(pool, tenant, run_id, "succeeded")
                .await
                .map_err(db)?;
            Ok(())
        }
        Status::Failed => {
            store::runner::finish(pool, tenant, run_id, "failed")
                .await
                .map_err(db)?;
            let Some(error) = result.error else {
                return Err(JobFailure::permanent("a failed result carried no error"));
            };
            let message = format!("{}: {}", error.code, error.message);
            match error.class {
                ErrorClass::Transient => {
                    Err(retry_unless_spent(pool, tenant, instruction, message).await)
                }
                ErrorClass::Input | ErrorClass::Provider | ErrorClass::Permanent => {
                    Err(JobFailure::permanent(message))
                }
            }
        }
    }
}

/// Cancel a runner job: delete whatever the live attempt created, mark it lost, and dead-letter the
/// row.
///
/// The token needs no separate revocation: the byte routes fence on `status = 'running'`, and the
/// row is `dead` before this returns, so a pod that keeps polling gets 403 on its next request.
/// Cluster cleanup is best-effort — the row must become uncallable even when the API server is
/// unreachable.
pub async fn cancel(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    job_id: uuid::Uuid,
) -> Result<bool, JobFailure> {
    cancel_with(pool, tenant, job_id, Cluster::from_env().ok().as_ref()).await
}

/// [`cancel`] with the cluster supplied (or withheld), so a test can prove the Job is deleted and
/// a deployment without cluster credentials still makes the row uncallable.
pub async fn cancel_with(
    pool: &sqlx::PgPool,
    tenant: conveyor_domain::TenantId,
    job_id: uuid::Uuid,
    cluster: Option<&Cluster>,
) -> Result<bool, JobFailure> {
    if let Some(run) = store::runner::latest(pool, tenant, job_id)
        .await
        .map_err(db)?
        && !run.is_terminal()
    {
        if let Some(cluster) = cluster {
            abandon(cluster, &run.job_name).await;
        }
        store::runner::finish(pool, tenant, run.id, "lost")
            .await
            .map_err(db)?;
    }
    store::jobs::cancel(pool, tenant, job_id, "cancelled")
        .await
        .map_err(db)
}

/// `runner.reap` — delete the objects an abandoned attempt left behind.
///
/// The poll owns the job transitions; this is housekeeping for the cluster, so it never touches a
/// job row. Its own per-tick job row keeps it off the dispatch path.
pub async fn reap(
    pool: &sqlx::PgPool,
    _config: &Config,
    tenant: conveyor_domain::TenantId,
) -> Result<(), JobFailure> {
    let cluster = Cluster::from_env()
        .map_err(|error| JobFailure::permanent(format!("the runner is not configured: {error}")))?;
    let cutoff = Utc::now() - ChronoDuration::hours(REAP_AFTER_HOURS);
    for run in store::runner::stale_before(pool, tenant, cutoff)
        .await
        .map_err(db)?
    {
        abandon(&cluster, &run.job_name).await;
        store::runner::finish(pool, tenant, run.id, "lost")
            .await
            .map_err(db)?;
    }
    Ok(())
}

/// Delete the three objects of one attempt. A missing object is success — this is a reaper.
async fn abandon(cluster: &Cluster, name: &str) {
    if let Err(error) = cluster.delete_job(name).await {
        tracing::warn!(%error, job_name = name, "the reaper could not delete the Job");
    }
    if let Err(error) = cluster.delete_config_map(name).await {
        tracing::warn!(%error, job_name = name, "the reaper could not delete the ConfigMap");
    }
    if let Err(error) = cluster.delete_secret(name).await {
        tracing::warn!(%error, job_name = name, "the reaper could not delete the Secret");
    }
}

fn db(error: sqlx::Error) -> JobFailure {
    JobFailure::retryable(format!("database: {error}"))
}

fn cluster_failure(error: conveyor_runner::RunnerError) -> JobFailure {
    // A refused create is retryable: the API server may be restarting. A credential or
    // configuration fault is not, and `RunnerError` says which.
    match error {
        conveyor_runner::RunnerError::NotConfigured
        | conveyor_runner::RunnerError::Credential(_) => {
            JobFailure::permanent(format!("the runner is not configured: {error}"))
        }
        other => JobFailure::retryable(format!("the Kubernetes API refused the dispatch: {other}")),
    }
}
