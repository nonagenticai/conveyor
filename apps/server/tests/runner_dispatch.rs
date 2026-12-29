//! #144 P5 — dispatch, poll, and the one retry. No cluster here: a stub Kubernetes API server plays
//! the API server, so the state machine is proved without a pod.
//!
//! Three properties:
//!
//! 1. **Dispatch then poll finishes the same attempt.** The first step creates the three objects
//!    and defers; the second reads the result the pod posted and finishes the job.
//! 2. **A pod that dies before reporting spends exactly one retry.** The step reports retryable,
//!    the ledger's `max_attempts` is what stops the second death from looping.
//! 3. **The reaper deletes what an abandoned attempt left behind**, and never touches a job row.

use crate::common;
use crate::runner_harness;

use std::time::Duration;

use chrono::Utc;
use conveyor_api::Config;
use conveyor_domain::runner::RunResult;
use conveyor_server::runner_dispatch;
use conveyor_store as store;
use serde_json::json;

use runner_harness::{a_claimed_job, a_claimed_job_with, a_tenant, cluster, config, start_stub};

/// P5.1: the first step dispatches, the second consumes the pod's result and finishes the job.
#[tokio::test]
async fn dispatch_then_poll_finishes_the_job() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let config = config();

    let job = a_claimed_job(&db.runtime, tenant).await;
    let first = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster).await;
    let failure = first.expect_err("a dispatch defers, it does not finish");
    assert!(
        failure.deferred,
        "the dispatch must come back on the SAME attempt"
    );
    assert_eq!(stub.job_names().len(), 1, "one Job was created");

    let run = store::runner::attempt(&db.runtime, tenant, job.id, 1)
        .await
        .expect("read the attempt")
        .expect("the dispatch recorded it");
    assert_eq!(run.status, "dispatched");
    assert!(
        stub.job_names()[0] == run.job_name,
        "the Job name is the attempt's deterministic name"
    );

    // The pod reports success with the one declared output, uploaded first.
    let bytes = b"the report".to_vec();
    use sha2::{Digest, Sha256};
    let artefact = conveyor_domain::runner::Artefact {
        name: "report.txt".to_owned(),
        sha256: Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        bytes: bytes.len() as i64,
        content_type: "text/plain".to_owned(),
    };
    store::runner::insert_artefact(
        &db.runtime,
        tenant,
        run.id,
        &store::runner::ArtefactRow {
            name: artefact.name.clone(),
            sha256: artefact.sha256.clone(),
            bytes: artefact.bytes,
            content_type: artefact.content_type.clone(),
            object_key: format!("t/{}/jobs/{}/1/report.txt", tenant.as_uuid(), job.id),
        },
    )
    .await
    .expect("artefact");

    let started = Utc::now();
    let result = RunResult {
        schema: conveyor_domain::runner::CONTRACT.to_owned(),
        job_id: job.id,
        attempt: 1,
        status: conveyor_domain::runner::Status::Succeeded,
        error: None,
        artefacts: vec![artefact],
        metrics: json!({}),
        result: None,
        started_at: started,
        finished_at: started,
    };
    let recorded = store::runner::record_result(
        &db.runtime,
        tenant,
        job.id,
        1,
        &serde_json::to_value(&result).expect("result json"),
    )
    .await
    .expect("record the result");
    assert!(recorded, "the live attempt accepts the result");

    let second = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster).await;
    assert!(second.is_ok(), "the poll accepts the result: {second:?}");

    // The step never finishes the row itself: the worker that holds the lease does (worker.rs).
    let finished = store::jobs::finish_succeeded(
        &db.runtime,
        tenant,
        job.id,
        job.lease_token.expect("the claimed lease"),
    )
    .await
    .expect("finish");
    assert!(finished, "the lease holder finishes the job");
    let finished = store::jobs::get(&db.runtime, tenant, job.id)
        .await
        .expect("read the job")
        .expect("the job exists");
    assert_eq!(finished.status, "succeeded");
    let run = store::runner::attempt(&db.runtime, tenant, job.id, 1)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert_eq!(run.status, "succeeded");
}

/// @verify=runner-dispatch.attempt-before-job
///
/// A fast-starting pod must find its attempt row already committed when the Job object exists.
///
/// The stub holds the Job create response while the test reads the ledger: a dispatch that writes
/// `runner_run` only after `create_job` returns leaves the row absent here, and the live pod's
/// first `/api/jobs/{id}/inputs` call is refused `job_token_refused` (measured 2026-12-24).
#[tokio::test]
async fn the_attempt_row_exists_before_the_job_is_created() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    stub.hold_jobs();
    let cluster = cluster(&api_url);
    let config = config();
    let job = a_claimed_job(&db.runtime, tenant).await;
    let job_id = job.id;

    let pool = db.runtime.clone();
    let spawned_cluster = cluster.clone();
    let step = tokio::spawn(async move {
        runner_dispatch::step_with(&pool, &config, tenant, &job, &spawned_cluster).await
    });

    stub.wait_for_job_post().await;
    let recorded = store::runner::attempt(&db.runtime, tenant, job_id, 1)
        .await
        .expect("read the attempt");
    let recorded = recorded.expect(
        "runner_run must be committed before the Kubernetes Job exists, or a fast pod is fenced out",
    );
    assert_eq!(recorded.status, "dispatched");
    assert!(
        stub.job_names().is_empty(),
        "the Job create has not answered yet"
    );
    stub.release_job_post();

    let failure = step
        .await
        .expect("the dispatch task joins")
        .expect_err("a dispatch defers, it does not finish");
    assert!(
        failure.deferred,
        "the dispatch still comes back on the same attempt"
    );
    assert_eq!(stub.job_names().len(), 1, "one Job was created");
}

/// A kind with no image is not a runner kind: the step refuses it permanently and names the gap.
#[tokio::test]
async fn a_kind_without_an_image_is_permanent() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let configured = config();
    let mut config = configured.clone();
    config.runner_images.clear();

    let job = a_claimed_job(&db.runtime, tenant).await;
    let failure = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster)
        .await
        .expect_err("no image, no dispatch");
    assert!(failure.permanent, "a missing image is never retried");
    assert!(
        failure.message.contains("no image"),
        "the failure names what is missing: {}",
        failure.message
    );
    assert!(
        failure.message.contains("media.compile"),
        "the failure names the kind: {}",
        failure.message
    );
    assert!(
        stub.job_names().is_empty(),
        "an unconfigured kind never creates a Kubernetes Job"
    );
    assert!(
        !runner_dispatch::handles(&config, "media.compile"),
        "a kind absent from the map is not a runner kind"
    );
    assert!(runner_dispatch::handles(&configured, "media.compile"));
}

/// A payload the producer should never have written is refused before any pod is dispatched.
///
/// The dispatcher reads the SAME `JobEnvelope` type the media actions serialize. A malformed byte
/// list used to be an absent-key shrug (`inputs: []`), which is how a job that could not read its
/// input still reported success — the #185 defect. Now it is one typed refusal.
#[tokio::test]
async fn a_malformed_envelope_is_permanent() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let config = config();

    let job = a_claimed_job_with(
        &db.runtime,
        tenant,
        "media.compile",
        json!({
            "params": { "profile": "720p" },
            "inputs": "not-a-list",
            "outputs": [],
        }),
    )
    .await;
    let failure = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster)
        .await
        .expect_err("a malformed envelope is not dispatchable");
    assert!(failure.permanent, "a malformed envelope is never retried");
    assert!(
        failure.message.contains("envelope"),
        "the failure names the boundary: {}",
        failure.message
    );
    assert!(
        stub.job_names().is_empty(),
        "no Kubernetes Job is created for an unreadable envelope"
    );
    assert!(
        store::runner::attempt(&db.runtime, tenant, job.id, job.attempts)
            .await
            .expect("read the attempt")
            .is_none(),
        "no attempt row records a dispatch that never happened"
    );
}

/// The job row's result channel is not part of the producer's envelope: a payload carrying the
/// previous report's `result` (written by `POST /result` when an attempt succeeds) still
/// dispatches. `JobEnvelope` denies unknown keys, so without the strip a job re-dispatched after
/// a report would be refused as a malformed envelope.
#[tokio::test]
async fn a_payload_carrying_a_recorded_result_still_dispatches() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let config = config();

    let job = a_claimed_job_with(
        &db.runtime,
        tenant,
        "media.compile",
        json!({
            "params": { "profile": "720p" },
            "inputs": [],
            "outputs": [{"name": "report.txt", "content_type": "text/plain", "max_bytes": 1024}],
            "result": {"output": "report.txt", "segments": []},
        }),
    )
    .await;
    let failure = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster)
        .await
        .expect_err("a dispatch defers, it does not finish");
    assert!(
        failure.deferred,
        "the result channel does not break the envelope: {}",
        failure.message
    );
    assert_eq!(stub.job_names().len(), 1, "the Job was created");
}

/// Cancelling deletes the attempt's objects and dead-letters the row, which is what makes the pod's
/// still-valid token useless on its next request.
#[tokio::test]
async fn cancelled_job_deletes_the_kubernetes_job() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let config = config();

    let job = a_claimed_job(&db.runtime, tenant).await;
    let dispatched = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster).await;
    assert!(dispatched.expect_err("dispatch defers").deferred);
    let name = stub.job_names()[0].clone();

    let cancelled = runner_dispatch::cancel_with(&db.runtime, tenant, job.id, Some(&cluster))
        .await
        .expect("cancel");
    assert!(cancelled, "a running job can be cancelled");
    assert!(
        stub.deleted_names().contains(&name),
        "the Kubernetes Job is deleted"
    );

    let row = store::jobs::get(&db.runtime, tenant, job.id)
        .await
        .expect("read the job")
        .expect("the job exists");
    assert_eq!(
        row.status, "dead",
        "not a status the byte routes' `status = 'running'` fence can accept"
    );
    let run = store::runner::latest(&db.runtime, tenant, job.id)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert_eq!(run.status, "lost");
}

/// P5.2: a pod that dies before reporting spends the retry, and the second attempt is a new Job.
#[tokio::test]
async fn infrastructure_failure_retries_once() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let config = config();

    let job = a_claimed_job(&db.runtime, tenant).await;
    let dispatched = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster).await;
    assert!(
        dispatched.expect_err("dispatch defers").deferred,
        "the first step is a dispatch"
    );
    let first_name = stub.job_names()[0].clone();

    // The pod dies without a result.
    stub.fail(&first_name, "DeadlineExceeded");
    let polled = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster).await;
    let failure = polled.expect_err("a dead pod is a failure");
    assert!(!failure.permanent, "an infrastructure failure is retryable");
    assert!(!failure.deferred);

    let run = store::runner::attempt(&db.runtime, tenant, job.id, 1)
        .await
        .expect("read attempt 1")
        .expect("attempt 1 exists");
    assert_eq!(run.status, "lost");
    assert!(
        stub.deleted_names().contains(&first_name),
        "the dead Job is cleaned up before the retry"
    );

    // What the worker does with that failure: the row returns to pending and is claimed again.
    store::jobs::fail(
        &db.runtime,
        tenant,
        job.id,
        job.lease_token.expect("the claimed lease"),
        &failure.message,
        Duration::from_secs(0),
    )
    .await
    .expect("fail");
    let retry = store::jobs::claim(&db.runtime, tenant, 60)
        .await
        .expect("claim")
        .expect("the retry is due");
    assert_eq!(retry.attempts, 2, "the retry is attempt 2");

    let second = runner_dispatch::step_with(&db.runtime, &config, tenant, &retry, &cluster).await;
    assert!(
        second.expect_err("dispatch defers").deferred,
        "attempt 2 dispatches its own Job"
    );
    assert_eq!(stub.job_names().len(), 2, "one Job per attempt");
    assert!(
        store::runner::attempt(&db.runtime, tenant, job.id, 2)
            .await
            .expect("read attempt 2")
            .expect("attempt 2 exists")
            .job_name
            != first_name,
        "a new attempt never reuses the dead Job's name"
    );
}

/// A claimed job that carries a sealed login, dispatched once. `served` consumes the login the
/// way the byte route does.
async fn a_dispatched_login_job(
    db: &common::TestDb,
    tenant: conveyor_domain::TenantId,
    cluster: &conveyor_runner::Cluster,
    served: bool,
) -> store::jobs::Job {
    let secret = "media.login.test";
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope");
    sqlx::query(
        "INSERT INTO secret (tenant_id, name, ciphertext, key_id, scope)
         VALUES ($1, $2, $3, 'test', 'job')",
    )
    .bind(tenant.as_uuid())
    .bind(secret)
    .bind(b"sealed".to_vec())
    .execute(&mut *tx)
    .await
    .expect("seal the login");
    tx.commit().await.expect("commit");

    let job = a_claimed_job_with(
        &db.runtime,
        tenant,
        "media.compile",
        json!({ "params": { "login": "inputs/login.json", "login_secret": secret } }),
    )
    .await;
    let dispatched =
        runner_dispatch::step_with(&db.runtime, &config(), tenant, &job, cluster).await;
    assert!(dispatched.expect_err("dispatch defers").deferred);
    if served {
        let mut tx = store::begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope");
        let gone = store::secret::delete_named_tx(&mut tx, tenant, secret)
            .await
            .expect("serve and delete");
        assert_eq!(gone, 1);
        tx.commit().await.expect("commit");
    }
    job
}

/// @verify=WALK-BROWSER.2
///
/// A memory kill after the login was served is final and names the memory kill: a second attempt
/// could only fail `input_unavailable` and hide it.
#[tokio::test]
async fn a_killed_attempt_that_used_its_login_is_not_retried() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let job = a_dispatched_login_job(&db, tenant, &cluster, true).await;

    stub.oom_kill(&stub.job_names()[0]);
    let failure = runner_dispatch::step_with(&db.runtime, &config(), tenant, &job, &cluster)
        .await
        .expect_err("a killed pod is a failure");
    assert!(failure.permanent, "{failure:?}");
    assert!(
        failure.message.starts_with("memory_killed: attempt 1"),
        "{failure:?}"
    );
    assert!(failure.message.contains("OOMKilled"), "{failure:?}");
    assert!(
        !failure.message.contains("media.login."),
        "the message never names the secret: {failure:?}"
    );
}

/// @verify=WALK-BROWSER.2
///
/// A pod killed before it fetched the login left the sealed row in place, so the retry can work.
#[tokio::test]
async fn a_killed_attempt_with_an_unused_login_is_retried() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let job = a_dispatched_login_job(&db, tenant, &cluster, false).await;

    stub.oom_kill(&stub.job_names()[0]);
    let failure = runner_dispatch::step_with(&db.runtime, &config(), tenant, &job, &cluster)
        .await
        .expect_err("a killed pod is a failure");
    assert!(!failure.permanent && !failure.deferred, "{failure:?}");
    assert!(failure.message.starts_with("memory_killed:"), "{failure:?}");
}

/// Let the job's lease lapse and claim it again, as a second worker does after a crash.
async fn reclaim_after_expired_lease(
    db: &common::TestDb,
    tenant: conveyor_domain::TenantId,
    job: &store::jobs::Job,
) -> store::jobs::Job {
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope");
    sqlx::query("UPDATE job SET lease_until = now() - interval '1 second' WHERE id = $1")
        .bind(job.id)
        .execute(&mut *tx)
        .await
        .expect("expire the lease");
    tx.commit().await.expect("commit");
    let again = store::jobs::claim(&db.runtime, tenant, 60)
        .await
        .expect("claim")
        .expect("the expired lease is reclaimable");
    assert_eq!(again.id, job.id);
    assert_eq!(again.attempts, 2, "a reclaim counts an attempt");
    again
}

/// @verify=WALK-BROWSER.2
///
/// Another worker picks the job up while the first pod still works: that pod keeps the job.
#[tokio::test]
async fn a_reclaimed_job_goes_back_to_its_live_attempt() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let job = a_dispatched_login_job(&db, tenant, &cluster, true).await;

    let again = reclaim_after_expired_lease(&db, tenant, &job).await;
    let failure = runner_dispatch::step_with(&db.runtime, &config(), tenant, &again, &cluster)
        .await
        .expect_err("the live attempt is polled, not replaced");
    assert!(failure.deferred, "{failure:?}");
    assert_eq!(stub.job_names().len(), 1, "no second pod");
    assert!(stub.deleted_names().is_empty(), "the live pod is kept");
    let row = store::jobs::get(&db.runtime, tenant, job.id)
        .await
        .expect("read the job")
        .expect("the job exists");
    assert_eq!(row.attempts, 1, "the pod's token names attempt 1");
    let run = store::runner::attempt(&db.runtime, tenant, job.id, 1)
        .await
        .expect("read the attempt")
        .expect("attempt 1 exists");
    assert!(!run.is_terminal(), "{run:?}");
}

/// @verify=WALK-BROWSER.2
///
/// The first attempt is over and its cause is recorded: a reclaim ends the job with that cause.
#[tokio::test]
async fn a_reclaimed_job_with_a_used_login_keeps_the_first_cause() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let job = a_dispatched_login_job(&db, tenant, &cluster, true).await;

    let run = store::runner::attempt(&db.runtime, tenant, job.id, 1)
        .await
        .expect("read the attempt")
        .expect("attempt 1 exists");
    store::runner::finish(&db.runtime, tenant, run.id, "lost")
        .await
        .expect("finish the attempt");
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope");
    sqlx::query("UPDATE job SET last_error = 'memory_killed: attempt 1' WHERE id = $1")
        .bind(job.id)
        .execute(&mut *tx)
        .await
        .expect("record the cause");
    tx.commit().await.expect("commit");

    let again = reclaim_after_expired_lease(&db, tenant, &job).await;
    let failure = runner_dispatch::step_with(&db.runtime, &config(), tenant, &again, &cluster)
        .await
        .expect_err("a used login cannot be dispatched again");
    assert!(failure.permanent, "{failure:?}");
    assert!(
        failure.message.starts_with("memory_killed: attempt 1"),
        "{failure:?}"
    );
    assert_eq!(stub.job_names().len(), 1, "no second pod");
}

/// @verify=WALK-BROWSER.2
///
/// The worker died after it marked the attempt and before it wrote the job: the stored verdict
/// still becomes the job's, for a success and for a failure.
#[tokio::test]
async fn a_reclaimed_job_still_gets_its_stored_verdict() {
    use conveyor_domain::runner::{ErrorClass, ErrorInfo, Status};
    for (status, marked) in [(Status::Succeeded, "succeeded"), (Status::Failed, "failed")] {
        let db = common::TestDb::fresh().await;
        let tenant = a_tenant(&db.runtime).await;
        let (stub, api_url) = start_stub().await;
        let cluster = cluster(&api_url);
        let job = a_dispatched_login_job(&db, tenant, &cluster, true).await;

        let now = Utc::now();
        let result = RunResult {
            schema: conveyor_domain::runner::CONTRACT.to_owned(),
            job_id: job.id,
            attempt: 1,
            status,
            error: (status == Status::Failed).then(|| ErrorInfo {
                class: ErrorClass::Input,
                code: "scenario_failed".to_owned(),
                message: "1 scenario(s) failed".to_owned(),
            }),
            artefacts: Vec::new(),
            metrics: json!({}),
            result: None,
            started_at: now,
            finished_at: now,
        };
        let value = serde_json::to_value(&result).expect("result json");
        assert!(
            store::runner::record_result(&db.runtime, tenant, job.id, 1, &value)
                .await
                .expect("record the result")
        );
        let run = store::runner::attempt(&db.runtime, tenant, job.id, 1)
            .await
            .expect("read the attempt")
            .expect("attempt 1 exists");
        assert!(
            store::runner::finish(&db.runtime, tenant, run.id, marked)
                .await
                .expect("mark the attempt")
        );

        let again = reclaim_after_expired_lease(&db, tenant, &job).await;
        let back = runner_dispatch::step_with(&db.runtime, &config(), tenant, &again, &cluster)
            .await
            .expect_err("the job goes back to attempt 1");
        assert!(back.deferred, "{marked}: {back:?}");
        store::jobs::defer(
            &db.runtime,
            tenant,
            again.id,
            again.lease_token.expect("the claimed lease"),
            Duration::from_secs(0),
        )
        .await
        .expect("defer");
        let resumed = store::jobs::claim(&db.runtime, tenant, 60)
            .await
            .expect("claim")
            .expect("the deferred job is due");
        assert_eq!(resumed.attempts, 1, "{marked}");

        let outcome =
            runner_dispatch::step_with(&db.runtime, &config(), tenant, &resumed, &cluster).await;
        match status {
            Status::Succeeded => assert!(outcome.is_ok(), "{outcome:?}"),
            Status::Failed => {
                let failure = outcome.expect_err("the stored failure");
                assert!(failure.permanent, "{failure:?}");
                assert_eq!(failure.message, "scenario_failed: 1 scenario(s) failed");
            }
        }
        assert_eq!(stub.job_names().len(), 1, "no second pod");
    }
}

/// @verify=WALK-BROWSER.2
///
/// A deleted Kubernetes Job is a lost attempt, not an API outage to wait out.
#[tokio::test]
async fn a_deleted_kubernetes_job_ends_the_attempt() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let job = a_dispatched_login_job(&db, tenant, &cluster, true).await;

    cluster
        .delete_job(&stub.job_names()[0])
        .await
        .expect("delete the Job");
    let failure = runner_dispatch::step_with(&db.runtime, &config(), tenant, &job, &cluster)
        .await
        .expect_err("the Job is gone");
    assert!(failure.permanent, "{failure:?}");
    assert!(
        failure.message.contains("the Kubernetes Job is gone"),
        "{failure:?}"
    );
    let run = store::runner::attempt(&db.runtime, tenant, job.id, 1)
        .await
        .expect("read the attempt")
        .expect("attempt 1 exists");
    assert_eq!(run.status, "lost");
}

/// @verify=DI-1.4
///
/// Every runner job kind this build knows — the media action kinds, the executor-only
/// `media.proxy`/`media.waveform`, `verify.command` and `content.build_verify` — is explicitly
/// classified and maps to an image; a deployment that leaves one unmapped is refused permanently
/// naming the kind before any Kubernetes object exists, so no kind can be enqueued-and-dropped.
#[tokio::test]
async fn every_runner_job_kind_maps_to_an_image() {
    use std::collections::BTreeSet;

    use conveyor_actions::content::build_verify::KIND as BUILD_VERIFY;
    use conveyor_actions::media::{EXECUTOR_ONLY_KINDS, KINDS};
    use conveyor_actions::verify::VERIFY_COMMAND;

    let browser: BTreeSet<&str> = conveyor_media::browser::KINDS.iter().copied().collect();
    let ffmpeg: BTreeSet<&str> = conveyor_media::ffmpeg::KINDS.iter().copied().collect();
    assert!(
        browser.is_disjoint(&ffmpeg),
        "each image kind belongs to exactly one executor image"
    );
    let media: BTreeSet<&str> = KINDS
        .iter()
        .chain(EXECUTOR_ONLY_KINDS.iter())
        .copied()
        .collect();
    let image_kinds: BTreeSet<&str> = browser.union(&ffmpeg).copied().collect();
    assert_eq!(
        media, image_kinds,
        "the media kinds are exactly the union of the two executor images' kind lists"
    );
    assert!(
        media.contains("media.proxy") && media.contains("media.waveform"),
        "the executor-only kinds are classified as media runner kinds"
    );

    let known: BTreeSet<&str> = runner_dispatch::runner_job_kinds().collect();
    let mut expected = image_kinds.clone();
    expected.insert(VERIFY_COMMAND);
    expected.insert(BUILD_VERIFY);
    assert_eq!(
        known, expected,
        "every runner job kind is explicitly classified; none can be enqueued-and-dropped"
    );

    let mut entries: Vec<String> = Vec::new();
    for kind in &browser {
        entries.push(format!(
            "{kind}=registry.invalid/conveyor-media-browser:test"
        ));
    }
    for kind in &ffmpeg {
        entries.push(format!(
            "{kind}=registry.invalid/conveyor-media-ffmpeg:test"
        ));
    }
    entries.push(format!(
        "{VERIFY_COMMAND}=registry.invalid/conveyor-verify:test"
    ));
    entries.push(format!(
        "{BUILD_VERIFY}=registry.invalid/conveyor-content-verify:test"
    ));
    let mapping = entries.join(",");
    let mapped = Config::from_lookup(|key| match key {
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_RUNNER_IMAGES" => Some(mapping.clone()),
        _ => None,
    })
    .expect("the mapped runner config parses");
    for &kind in &known {
        assert!(
            mapped.runner_image(kind).is_some(),
            "runner kind {kind} maps to no image"
        );
        assert!(
            runner_dispatch::handles(&mapped, kind),
            "a mapped runner kind is handled: {kind}"
        );
        assert!(
            runner_dispatch::routes_to_runner(&mapped, kind),
            "a mapped runner kind routes to the dispatcher: {kind}"
        );
    }

    // With no image configured, a known kind still routes to the dispatcher (not the ordinary
    // handler) so its refusal names the kind and no Kubernetes object is created.
    let unconfigured = Config::from_lookup(|key| match key {
        "APP_KEY" => Some("conveyor".into()),
        _ => None,
    })
    .expect("the unconfigured runner config parses");
    for &kind in &known {
        assert!(
            !runner_dispatch::handles(&unconfigured, kind),
            "an unmapped kind is not handled directly: {kind}"
        );
        assert!(
            runner_dispatch::routes_to_runner(&unconfigured, kind),
            "an unmapped known kind still routes to the dispatcher: {kind}"
        );
    }

    // One unmapped kind is refused permanently naming the kind, with zero Kubernetes objects.
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let mut missing_one = mapped.clone();
    assert!(
        missing_one.runner_images.remove("media.waveform").is_some(),
        "the fixture maps media.waveform before removing it"
    );
    let job = a_claimed_job_with(&db.runtime, tenant, "media.waveform", json!({})).await;
    let failure = runner_dispatch::step_with(&db.runtime, &missing_one, tenant, &job, &cluster)
        .await
        .expect_err("an unmapped kind is refused");
    assert!(failure.permanent, "a missing image is never retried");
    assert!(
        failure.message.contains("no image"),
        "the failure names what is missing: {}",
        failure.message
    );
    assert!(
        failure.message.contains("media.waveform"),
        "the failure names the unmapped kind: {}",
        failure.message
    );
    assert!(
        stub.job_names().is_empty(),
        "an unmapped kind never creates a Kubernetes Job"
    );
}
