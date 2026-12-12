#![forbid(unsafe_code)]
//! S17's run driver and reaper (`benchmark.run.poll`, `benchmark.reap`).
//!
//! **One driver, one bounded tick.** `poll` starts at most `concurrency` sandbox Jobs, reads the
//! state of the ones already running, grades their logs, writes the cases, deletes the finished
//! Jobs and re-enqueues the
//! next tick as a NEW job (`max_attempts = 1`, per-tick dedupe key). It never loops and never
//! sleeps: a tick that overran the job lease would be reclaimed and delivered twice.
//!
//! **Patch sources.** `gold` submits the instance's gold patch and `empty` an empty patch; both are
//! grader-adjacent controls whose logs exercise the whole eval path. The model arms `baseline` and
//! `conveyor` are produced by `benchmark.case.produce` (S18) and graded with the patch recorded on
//! the case; only a produced case that reaches the grader without a patch is refused.
//!
//! **Logs are evidence.** A finished Job's log is stored as an S09 document before the case is
//! finalised; an unconfigured object store is a permanent driver fault, not a reason to record a
//! verdict whose evidence was thrown away.

use bytes::Bytes;
use chrono::{Duration as ChronoDuration, Utc};
use conveyor_actions::integrations::objects::{Objects, key_for};
use conveyor_domain::TenantId;
use conveyor_domain::benchmark::grade::{
    Grade, GradeStatus, InstanceSpec, TestReport, TestStatuses, grade_log,
};
use conveyor_runner::session::Session;
use conveyor_store as store;
use conveyor_store::benchmark::{BenchmarkStoreError, CaseOutcome, Run, RunningCase};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::sandbox::{JobState, Sandbox, SandboxError};
use crate::worker::JobFailure;

/// How often a live run gets its next tick.
const TICK: ChronoDuration = ChronoDuration::seconds(30);
/// A driver with no heartbeat for this long is dead, not slow (CONTRACT §19).
const DRIVER_STALE_AFTER: ChronoDuration = ChronoDuration::minutes(5);
/// The most jobs one tick may start when a run's options carry no concurrency.
const DEFAULT_CONCURRENCY: usize = 5;

/// `benchmark.run.poll` — one bounded driver tick.
pub async fn poll(pool: &PgPool, tenant: TenantId, payload: &Value) -> Result<(), JobFailure> {
    let sandbox = sandbox()?;
    let objects = Objects::from_env().ok_or_else(|| {
        JobFailure::permanent(
            "the object store is not configured (CONVEYOR_S3_*), so the eval log cannot be kept",
        )
    })?;
    poll_with(pool, tenant, payload, &sandbox, &objects).await
}

/// One bounded driver tick with the sandbox and the log sink supplied by the caller.
///
/// Split from [`poll`] so a test can drive the exact tick against a stub Kubernetes API and the
/// in-memory object store; production always passes the env-configured pair.
pub async fn poll_with(
    pool: &PgPool,
    tenant: TenantId,
    payload: &Value,
    sandbox: &Sandbox,
    objects: &Objects,
) -> Result<(), JobFailure> {
    let run_id = want_uuid(payload, "run_id", store::benchmark::POLL_KIND)?;

    // ── 1. load, cancel, heartbeat (one short transaction) ──────────────────────────────
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let run = store::benchmark::get_run_tx(&mut tx, tenant, run_id)
        .await
        .map_err(store_failure)?;
    if matches!(run.status.as_str(), "succeeded" | "failed" | "cancelled") {
        return Ok(());
    }
    if run.cancel_requested_at.is_some() {
        let refs = store::benchmark::sandbox_refs_tx(&mut tx, tenant, run_id)
            .await
            .map_err(store_failure)?;
        // A cancelled run owns no live case session (#1735 P4): clear every binding in the same
        // transaction that finishes the run, and delete the Jobs by the run label after commit.
        store::benchmark::clear_session_refs_tx(&mut tx, tenant, run_id)
            .await
            .map_err(store_failure)?;
        let run = store::benchmark::finish_run_tx(&mut tx, tenant, run_id, "cancelled", None, None)
            .await
            .map_err(store_failure)?;
        store::benchmark::append_run_event_tx(&mut tx, tenant, &run, "benchmark_run.changed")
            .await
            .map_err(store_failure)?;
        tx.commit().await.map_err(db)?;
        delete_jobs(sandbox, &refs).await;
        delete_run_sessions(run_id).await;
        return Ok(());
    }
    let run = store::benchmark::touch_run_tx(&mut tx, tenant, run_id)
        .await
        .map_err(store_failure)?;
    store::benchmark::append_run_event_tx(&mut tx, tenant, &run, "benchmark_run.changed")
        .await
        .map_err(store_failure)?;
    let running = store::benchmark::running_cases_tx(&mut tx, tenant, run_id)
        .await
        .map_err(store_failure)?;
    tx.commit().await.map_err(db)?;

    // ── 2. poll the Jobs already running (never hold a transaction across HTTP) ─────────
    let mut completed = 0usize;
    for case in &running {
        // A case whose producer is still working in its session has no grading Job to poll: it
        // occupies an in-flight slot (see `running_cases_tx`) but is not this tick's business.
        let Some(sandbox_ref) = case.sandbox_ref.as_deref() else {
            continue;
        };
        let finished = match sandbox.state(sandbox_ref).await {
            Ok(JobState::Running) => false,
            Ok(JobState::Succeeded) => {
                let log = sandbox
                    .logs(sandbox_ref)
                    .await
                    .map_err(|error| JobFailure::retryable(format!("sandbox log: {error}")))?;
                finalise_graded(pool, tenant, &run, case, &log, objects).await?;
                true
            }
            Ok(JobState::Failed { reason }) => {
                finalise_infra(pool, tenant, &run, case, &reason).await?;
                true
            }
            Err(SandboxError::NotFound { .. } | SandboxError::NoPod(_)) => {
                finalise_infra(pool, tenant, &run, case, "sandbox job disappeared").await?;
                true
            }
            Err(error) => {
                return Err(JobFailure::retryable(format!(
                    "sandbox state {sandbox_ref}: {error}"
                )));
            }
        };
        if finished {
            completed += 1;
            // P1.2: the log is stored and the case recorded first, then the pod is removed. A
            // delete failure is a warning, never a reason to lose a recorded verdict.
            delete_jobs(sandbox, &[sandbox_ref.to_owned()]).await;
        }
    }

    // ── 3. start new cases while there is room ──────────────────────────────────────────
    let concurrency = run
        .options
        .get("concurrency")
        .and_then(Value::as_u64)
        .map(|value| value as usize)
        .unwrap_or(DEFAULT_CONCURRENCY);
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let still_running = store::benchmark::running_cases_tx(&mut tx, tenant, run_id)
        .await
        .map_err(store_failure)?;
    let slots = concurrency.saturating_sub(still_running.len());
    let pending = if slots > 0 {
        store::benchmark::pending_cases_tx(&mut tx, tenant, run_id, slots as i64)
            .await
            .map_err(store_failure)?
    } else {
        Vec::new()
    };
    tx.commit().await.map_err(db)?;

    if !pending.is_empty() {
        // **A produced case is produced before it is graded** (S18 step 1): the model arms run
        // an `agent.run`, and the process arm starts a card-scoped process (S18 P3c). Both are
        // bounded but long, so neither can happen inline in a tick; the driver enqueues one
        // producer job per case and moves on. Every other arm already holds its patch, so it
        // goes straight to a grading Job.
        let produced_arm =
            matches!(run.arm.as_str(), "conveyor" | "baseline") || run.subject_kind == "process";
        let (to_grade, to_produce): (Vec<_>, Vec<_>) = pending
            .into_iter()
            .partition(|case| !produced_arm || case.produce_status == "ok");
        if !to_produce.is_empty() {
            let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
            for case in &to_produce {
                // The producer's budget bounds the run: a case that spent every attempt is written
                // `no_attempt` here, so a broken arm cannot hold the run live for ever.
                if case.attempts >= store::benchmark::MAX_PRODUCE_ATTEMPTS {
                    // The producer job's last_error is the only surviving retryable cause: keep
                    // it on the case note so a withheld case names why the last attempt failed.
                    let producer_history = store::jobs::by_dedupe(
                        &mut tx,
                        tenant,
                        conveyor_actions::benchmark::runs::PRODUCE_KIND,
                        &format!("benchmark:produce:{}", case.id),
                    )
                    .await
                    .map_err(db)?;
                    let last_error = producer_history.iter().find_map(|job| {
                        job.last_error
                            .as_deref()
                            .filter(|error| !error.trim().is_empty())
                    });
                    store::benchmark::record_produced_tx(
                        &mut tx,
                        tenant,
                        case.id,
                        "no_attempt",
                        None,
                        None,
                        &attempt_cap_note(last_error),
                    )
                    .await
                    .map_err(store_failure)?;
                    continue;
                }
                // Dedupe by case: a live producer makes the enqueue a no-op, and a dead one is
                // replaced on the next tick rather than stalling the run forever.
                store::jobs::enqueue_tx(
                    &mut tx,
                    tenant,
                    conveyor_actions::benchmark::runs::PRODUCE_KIND,
                    &format!("benchmark:produce:{}", case.id),
                    json!({"run_id": run_id, "instance_id": case.instance_id}),
                    None,
                    3,
                )
                .await
                .map_err(|error| {
                    JobFailure::retryable(format!("enqueue the conveyor producer: {error}"))
                })?;
            }
            tx.commit().await.map_err(db)?;
        }

        // Resolve the answers in one short scoped transaction, then produce and start the Jobs
        // outside it: `set_config(..., true)` is transaction-local, so a bare pool connection
        // would lose the tenant before the next statement.
        let mut resolved = Vec::with_capacity(to_grade.len());
        let mut answers = store::begin_scoped(pool, tenant).await.map_err(db)?;
        for case in &to_grade {
            resolved.push((
                case.clone(),
                store::benchmark::grader_instance_tx(
                    &mut answers,
                    tenant,
                    run.suite_id,
                    &case.instance_id,
                )
                .await
                .map_err(store_failure)?,
            ));
        }
        answers.commit().await.map_err(db)?;

        let mut started = Vec::with_capacity(resolved.len());
        for (case, instance) in &resolved {
            let patch = match run.arm.as_str() {
                "gold" => instance.gold_patch.clone(),
                "empty" => String::new(),
                arm => produced_patch(arm, case.patch.as_deref())?,
            };
            if patch.len() > store::benchmark::MAX_PATCH_BYTES {
                finalise_infra(
                    pool,
                    tenant,
                    &run,
                    &RunningCase {
                        instance_id: instance.instance_id.clone(),
                        sandbox_ref: None,
                        session_ref: None,
                        attempts: 0,
                        patch: None,
                    },
                    &format!("the produced patch is {} bytes, over the cap", patch.len()),
                )
                .await?;
                completed += 1;
                continue;
            }
            let hash = sha256_hex(&patch);
            let name = sandbox
                .start(
                    run.id,
                    &instance.instance_id,
                    &instance.image,
                    &instance.eval_script,
                    &patch,
                )
                .await
                .map_err(|error| JobFailure::retryable(format!("sandbox start: {error}")))?;
            started.push((instance.instance_id.clone(), name, patch, hash));
        }

        let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
        for (instance_id, name, patch, hash) in &started {
            store::benchmark::attach_sandbox_tx(
                &mut tx,
                tenant,
                run_id,
                instance_id,
                name,
                Some(patch),
                Some(hash),
            )
            .await
            .map_err(store_failure)?;
        }
        tx.commit().await.map_err(db)?;
    }

    // ── 4. finish, or schedule the next tick ────────────────────────────────────────────
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let run = store::benchmark::refresh_run_counts_tx(&mut tx, tenant, run_id)
        .await
        .map_err(store_failure)?;
    let running_left = store::benchmark::running_cases_tx(&mut tx, tenant, run_id)
        .await
        .map_err(store_failure)?;
    // The terminal rule reads the refreshed classification, not the two raw case lists: a
    // withheld (`no_attempt` or `infra_error`) case is terminal and named in `counts`, while a
    // genuinely ungraded case keeps `counts.pending` non-zero and the run live (#1495).
    let pending_count = run
        .counts
        .get("pending")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    if pending_count == 0 && running_left.is_empty() {
        let control_ok = control_ok(&run);
        let run =
            store::benchmark::finish_run_tx(&mut tx, tenant, run_id, "succeeded", None, control_ok)
                .await
                .map_err(store_failure)?;
        store::benchmark::append_run_event_tx(&mut tx, tenant, &run, "benchmark_run.changed")
            .await
            .map_err(store_failure)?;
        tx.commit().await.map_err(db)?;
        tracing::info!(run = %run_id, completed, "benchmark run finished");
        return Ok(());
    }
    store::benchmark::enqueue_poll_tx(
        &mut tx,
        tenant,
        run_id,
        &format!("benchmark:{run_id}:{}", Utc::now().timestamp_millis()),
        Some(Utc::now() + TICK),
    )
    .await
    .map_err(store_failure)?;
    tx.commit().await.map_err(db)?;
    Ok(())
}

/// `benchmark.reap` — fail runs whose driver is dead and delete their orphaned Jobs.
pub async fn reap(pool: &PgPool, tenant: TenantId) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let reaped = store::benchmark::reap_stale_runs_tx(&mut tx, tenant, DRIVER_STALE_AFTER)
        .await
        .map_err(store_failure)?;
    let mut refs = Vec::new();
    for run in &reaped {
        refs.extend(
            store::benchmark::sandbox_refs_tx(&mut tx, tenant, run.id)
                .await
                .map_err(store_failure)?,
        );
        // A dead driver owns no live session: clear the bindings and delete the Jobs by label.
        store::benchmark::clear_session_refs_tx(&mut tx, tenant, run.id)
            .await
            .map_err(store_failure)?;
        store::benchmark::append_run_event_tx(&mut tx, tenant, run, "benchmark_run.changed")
            .await
            .map_err(store_failure)?;
    }
    tx.commit().await.map_err(db)?;
    if !reaped.is_empty() {
        tracing::warn!(
            runs = reaped.len(),
            "benchmark: driver stalled, runs failed"
        );
    }
    if let Ok(sandbox) = Sandbox::from_env() {
        delete_jobs(&sandbox, &refs).await;
    }
    for run in &reaped {
        delete_run_sessions(run.id).await;
    }
    Ok(())
}

/// Delete every case session of a run, found by the `conveyor/run` label.
///
/// An unconfigured runner is skipped: the bindings were already cleared in the database, and the
/// returned session carries, at most, the Job's own TTL.
async fn delete_run_sessions(run_id: Uuid) {
    let Ok(session) = Session::from_env() else {
        return;
    };
    if let Err(error) = session.delete_for_run(run_id).await {
        tracing::warn!(run = %run_id, %error, "benchmark: could not delete the run's sessions");
    }
}

/// Grade a finished Job's log and write the case.
async fn finalise_graded(
    pool: &PgPool,
    tenant: TenantId,
    run: &Run,
    case: &RunningCase,
    log: &str,
    objects: &Objects,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let instance =
        store::benchmark::grader_instance_tx(&mut tx, tenant, run.suite_id, &case.instance_id)
            .await
            .map_err(store_failure)?;
    let spec = InstanceSpec {
        instance_id: &instance.instance_id,
        repo: &instance.repo,
        fail_to_pass: &instance.fail_to_pass,
        pass_to_pass: &instance.pass_to_pass,
        parser: &instance.parser,
    };
    let grade = grade_log(&spec, case.patch.as_deref(), log)
        .map_err(|error| JobFailure::permanent(format!("grade: {error}")))?;
    let log_document_id =
        store_log(&mut tx, tenant, run.id, &case.instance_id, log, objects).await?;
    let detail = grade_json(&grade, log_document_id.is_none());
    let verdict = grade.status.as_str();
    store::benchmark::finalise_case_tx(
        &mut tx,
        tenant,
        run.id,
        &case.instance_id,
        &CaseOutcome {
            produce_status: "ok",
            patch: case.patch.as_deref(),
            patch_sha256: None,
            verdict,
            attempts: case.attempts,
            seconds: None,
            sandbox_ref: case.sandbox_ref.as_deref(),
            log_document_id,
            detail: &detail,
        },
    )
    .await
    .map_err(store_failure)?;
    store::benchmark::append_case_event_tx(&mut tx, tenant, run.id, &case.instance_id, verdict)
        .await
        .map_err(store_failure)?;
    let refreshed = store::benchmark::refresh_run_counts_tx(&mut tx, tenant, run.id)
        .await
        .map_err(store_failure)?;
    store::benchmark::append_run_event_tx(&mut tx, tenant, &refreshed, "benchmark_run.changed")
        .await
        .map_err(store_failure)?;
    tx.commit().await.map_err(db)?;
    Ok(())
}

/// A case whose sandbox failed: `infra_error`, never a model verdict (CONTRACT §19).
async fn finalise_infra(
    pool: &PgPool,
    tenant: TenantId,
    run: &Run,
    case: &RunningCase,
    reason: &str,
) -> Result<(), JobFailure> {
    let mut tx = store::begin_scoped(pool, tenant).await.map_err(db)?;
    let detail = json!({
        "status": GradeStatus::InfraError.as_str(),
        "resolved": false,
        "infra_failure": true,
        "infra_failure_reason": reason,
    });
    store::benchmark::finalise_case_tx(
        &mut tx,
        tenant,
        run.id,
        &case.instance_id,
        &CaseOutcome {
            produce_status: "ok",
            patch: case.patch.as_deref(),
            patch_sha256: None,
            verdict: GradeStatus::InfraError.as_str(),
            attempts: case.attempts,
            seconds: None,
            sandbox_ref: case.sandbox_ref.as_deref(),
            log_document_id: None,
            detail: &detail,
        },
    )
    .await
    .map_err(store_failure)?;
    store::benchmark::append_case_event_tx(
        &mut tx,
        tenant,
        run.id,
        &case.instance_id,
        GradeStatus::InfraError.as_str(),
    )
    .await
    .map_err(store_failure)?;
    let refreshed = store::benchmark::refresh_run_counts_tx(&mut tx, tenant, run.id)
        .await
        .map_err(store_failure)?;
    store::benchmark::append_run_event_tx(&mut tx, tenant, &refreshed, "benchmark_run.changed")
        .await
        .map_err(store_failure)?;
    tx.commit().await.map_err(db)?;
    Ok(())
}

/// Store the log as an S09 document; an unconfigured store is a permanent driver fault.
async fn store_log(
    conn: &mut PgConnection,
    tenant: TenantId,
    run_id: Uuid,
    instance_id: &str,
    log: &str,
    objects: &Objects,
) -> Result<Option<Uuid>, JobFailure> {
    let id = Uuid::now_v7();
    let hash = sha256_hex(log);
    let key = key_for(tenant.as_uuid(), id, &hash);
    objects
        .put(&key, Bytes::from(log.as_bytes().to_vec()))
        .await
        .map_err(|error| JobFailure::retryable(format!("object store: {error}")))?;
    let document = store::document::create_document_tx(
        &mut *conn,
        tenant,
        &store::document::NewDocument {
            id,
            project_id: None,
            kind: "document".to_owned(),
            title: format!("benchmark log {instance_id}"),
            status: "active".to_owned(),
            object_key: Some(key),
            content_hash: Some(hash),
            card_id: None,
            parent_document_id: None,
            body: None,
            external_ref: None,
            meta: json!({ "benchmark_run_id": run_id, "instance_id": instance_id }),
            publishable: false,
            category: None,
            unit: None,
            created_by: None,
            updated_by: None,
        },
    )
    .await
    .map_err(document_failure)?;
    Ok(Some(document.id))
}

fn grade_json(grade: &Grade, log_was_unstored: bool) -> Value {
    json!({
        "status": grade.status.as_str(),
        "resolved": grade.resolved,
        "tests_status": grade.tests_status.as_ref().map(tests_status_json),
        "infra_failure": grade.infra_failure,
        "infra_failure_reason": grade.infra_failure_reason,
        "patch_is_none": grade.patch_is_none,
        "patch_exists": grade.patch_exists,
        "patch_successfully_applied": grade.patch_successfully_applied,
        "detail": grade.detail,
        "log_unstored": log_was_unstored,
    })
}

fn tests_status_json(report: &TestReport) -> Value {
    json!({
        "fail_to_pass": statuses_json(&report.fail_to_pass),
        "pass_to_pass": statuses_json(&report.pass_to_pass),
        "fail_to_fail": statuses_json(&report.fail_to_fail),
        "pass_to_fail": statuses_json(&report.pass_to_fail),
    })
}

fn statuses_json(statuses: &TestStatuses) -> Value {
    json!({ "success": statuses.success, "failure": statuses.failure })
}

/// The note written on a case whose producer attempts are spent (#2184).
///
/// The producer job's own `last_error` is the only place its last retryable cause survives;
/// without it every withheld case reads "budget spent" even when the job named, say, a 300 s
/// session-ready timeout.
pub fn attempt_cap_note(last_error: Option<&str>) -> String {
    match last_error.map(str::trim).filter(|error| !error.is_empty()) {
        Some(error) => format!("the producer attempt budget is spent; last attempt: {error}"),
        None => "the producer attempt budget is spent".to_owned(),
    }
}

/// The patch a produced case is graded with.
///
/// `to_grade` only carries a case whose producer recorded `ok`, so a missing patch is a driver
/// invariant, not a model failure: grading a phantom patch would publish a false verdict. The
/// refusal names the arm because `baseline` and `conveyor` are produced by the same job but are
/// diagnosed separately.
fn produced_patch(arm: &str, patch: Option<&str>) -> Result<String, JobFailure> {
    match arm {
        "conveyor" | "baseline" => patch.map(str::to_owned).ok_or_else(|| {
            JobFailure::permanent(format!(
                "a {arm} case reached the grader with no produced patch"
            ))
        }),
        other => Err(JobFailure::permanent(format!(
            "unknown benchmark arm {other}"
        ))),
    }
}

/// `None` for a non-control arm; a control that missed is recorded `false`, never hidden.
fn control_ok(run: &Run) -> Option<bool> {
    match run.arm.as_str() {
        "gold" => Some(run.n_graded > 0 && run.n_resolved == run.n_graded),
        "empty" => Some(run.n_graded > 0 && run.n_resolved == 0),
        _ => None,
    }
}

fn sandbox() -> Result<Sandbox, JobFailure> {
    Sandbox::from_env().map_err(|error| match error {
        SandboxError::NotConfigured => {
            JobFailure::permanent("the sandbox is not configured (SANDBOX_NAMESPACE is unset)")
        }
        other => JobFailure::permanent(format!("sandbox: {other}")),
    })
}

async fn delete_jobs(sandbox: &Sandbox, names: &[String]) {
    for name in names.iter().filter(|name| !name.is_empty()) {
        if let Err(error) = sandbox.delete(name).await {
            tracing::warn!(job = %name, %error, "benchmark: could not delete sandbox job");
        }
    }
}

fn db(error: sqlx::Error) -> JobFailure {
    JobFailure::retryable(format!("database: {error}"))
}

fn store_failure(error: BenchmarkStoreError) -> JobFailure {
    match error {
        BenchmarkStoreError::Database(error) => JobFailure::retryable(format!("database: {error}")),
        other => JobFailure::permanent(other.to_string()),
    }
}

fn document_failure(error: store::document::DocumentStoreError) -> JobFailure {
    match error {
        store::document::DocumentStoreError::Database(error) => {
            JobFailure::retryable(format!("database: {error}"))
        }
        other => JobFailure::permanent(other.to_string()),
    }
}

fn want_uuid(payload: &Value, field: &str, kind: &str) -> Result<Uuid, JobFailure> {
    payload
        .get(field)
        .and_then(Value::as_str)
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .ok_or_else(|| JobFailure::permanent(format!("{kind} payload has no usable {field}")))
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::{attempt_cap_note, produced_patch};

    #[test]
    fn attempt_cap_note_without_a_producer_error_keeps_the_base() {
        // No producer history, or one whose last_error is blank: the note stays the fixed
        // sentence, never a dangling "last attempt: ".
        for absent in [None, Some(""), Some("   \n")] {
            assert_eq!(
                attempt_cap_note(absent),
                "the producer attempt budget is spent",
                "unexpected note for {absent:?}"
            );
        }
    }

    #[test]
    fn an_attempt_cap_note_keeps_the_last_retryable_cause() {
        // #2184: measured on a live run, withheld cases carried only "budget spent" while
        // their producer jobs' last_error named the real cause.
        let error = "the case session is not ready: the sandbox did not become ready within 300s";
        let note = attempt_cap_note(Some(error));
        assert!(note.contains("attempt budget"), "{note}");
        assert!(note.contains(error), "{note}");
    }

    #[test]
    fn the_baseline_produced_patch_is_graded() {
        // #635: the S18 producer records the baseline's patch on the case. The driver must grade
        // that patch; the stale S17 refusal made every produced baseline case fail the run.
        let patch = "diff --git a/x b/x\n--- a/x\n+++ b/x\n";
        assert_eq!(produced_patch("baseline", Some(patch)).unwrap(), patch);
    }

    #[test]
    fn the_conveyor_produced_patch_is_graded() {
        assert_eq!(
            produced_patch("conveyor", Some("diff --git a/x b/x\n")).unwrap(),
            "diff --git a/x b/x\n"
        );
    }

    #[test]
    fn a_produced_arm_without_a_patch_is_refused_by_name() {
        // `to_grade` only carries produced cases, so this is a driver invariant: fail
        // permanently and name the arm instead of grading a phantom patch.
        for arm in ["baseline", "conveyor"] {
            let error = produced_patch(arm, None).unwrap_err();
            assert!(error.permanent);
            assert!(
                error.message.contains(arm),
                "refusal did not name {arm}: {}",
                error.message
            );
        }
    }

    #[test]
    fn an_unknown_arm_is_refused() {
        let error = produced_patch("gold", Some("diff")).unwrap_err();
        assert!(error.permanent);
        assert!(error.message.contains("gold"), "{}", error.message);
    }
}
