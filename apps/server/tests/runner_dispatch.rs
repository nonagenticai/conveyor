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

mod common;
mod runner_harness;

use std::time::Duration;

use chrono::Utc;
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
