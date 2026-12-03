//! #1317 (GEMBA-WALK U5) — the live lease and the answering build.
//!
//! P1.1: a claimed job with a runner attempt lists its deadline, attempts and the attempt's
//! image/status, and no fencing token is ever serialised.
//! P1.2: an expired lease is not a live lease.
//! P1.3: a `run.execute` lease names the run it drives.
//! P2.1/P2.2: the build object is the process's own stamp, verbatim — unset stays null.

mod support;

use conveyor_store::{begin_scoped, jobs, runner};
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// Every object anywhere in the response must be free of the fencing token: a lease is a
/// read-only view, and the token is the worker's write authority.
fn assert_no_lease_token(value: &Value, path: &str) {
    match value {
        Value::Object(map) => {
            assert!(
                !map.contains_key("lease_token"),
                "a lease_token was serialised at {path}"
            );
            for (key, child) in map {
                assert_no_lease_token(child, &format!("{path}.{key}"));
            }
        }
        Value::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                assert_no_lease_token(child, &format!("{path}[{index}]"));
            }
        }
        _ => {}
    }
}

/// One claimed job with one dispatched runner attempt, in a fresh tenant.
async fn claimed_job(
    pg: &support::Pg,
    seeded: &support::Seeded,
    kind: &str,
    dedupe_key: &str,
    payload: Value,
) -> jobs::Job {
    jobs::enqueue(
        &pg.runtime,
        seeded.tenant,
        kind,
        dedupe_key,
        payload,
        None,
        5,
    )
    .await
    .expect("enqueue the job");
    jobs::claim(&pg.runtime, seeded.tenant, 60)
        .await
        .expect("claim")
        .expect("a due job")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_live_lease_lists_its_deadline_attempts_and_runner() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let job = claimed_job(&pg, &seeded, "licence.sync", "lease-p1-1", json!({})).await;
    runner::begin(
        &pg.runtime,
        seeded.tenant,
        &runner::NewRun {
            job_id: job.id,
            attempt: job.attempts,
            image: "registry.internal:5000/conveyor:lease-test",
            namespace: "conveyor",
            job_name: "runner-lease-p1-1",
            instruction: json!({"job_id": job.id}),
        },
    )
    .await
    .expect("record the attempt")
    .expect("a first attempt");

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke("workers.leases", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");

    let rows = output(&body)["items"].as_array().expect("items");
    assert_eq!(rows.len(), 1, "{body}");
    let row = &rows[0];
    assert_eq!(row["id"], job.id.to_string(), "{body}");
    assert_eq!(row["kind"], "licence.sync", "{body}");
    assert_eq!(row["status"], "running", "{body}");
    assert_eq!(row["attempts"], 1, "{body}");
    assert!(
        row["lease_until"].is_string(),
        "a live lease has a deadline: {body}"
    );
    assert_eq!(
        row["runner"]["image"], "registry.internal:5000/conveyor:lease-test",
        "{body}"
    );
    assert_eq!(row["runner"]["job_name"], "runner-lease-p1-1", "{body}");
    assert_eq!(row["runner"]["status"], "dispatched", "{body}");
    assert_no_lease_token(&body, "response");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_expired_lease_is_not_a_live_lease() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let job = claimed_job(&pg, &seeded, "licence.sync", "lease-p1-2", json!({})).await;
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    sqlx::query("UPDATE job SET lease_until = now() - interval '1 second' WHERE id = $1")
        .bind(job.id)
        .execute(&mut *tx)
        .await
        .expect("expire the lease");
    tx.commit().await.expect("commit");

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke("workers.leases", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["items"].as_array().expect("items").len(),
        0,
        "an expired lease is reclaimable work, not a live lease: {body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_runs_driving_job_names_the_run() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let run_id = Uuid::now_v7();
    let job = claimed_job(
        &pg,
        &seeded,
        conveyor_store::run::RUN_EXECUTE_KIND,
        &conveyor_store::run::run_execute_dedupe_key(run_id),
        json!({"run_id": run_id}),
    )
    .await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke("workers.leases", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = output(&body)["items"].as_array().expect("items");
    let row = rows
        .iter()
        .find(|row| row["id"] == job.id.to_string())
        .unwrap_or_else(|| panic!("the run.execute lease is missing: {body}"));
    assert_eq!(row["run_id"], run_id.to_string(), "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_read_reports_the_process_build_verbatim() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start_with_config(support::config_with_build(
        &pg,
        "build-sha-1317",
        "2026-12-03T00:00:00Z",
    ))
    .await;
    let (status, body) = running
        .invoke("workers.leases", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["build"]["git_sha"],
        "build-sha-1317",
        "{body}"
    );
    assert_eq!(
        output(&body)["build"]["build_time"],
        "2026-12-03T00:00:00Z",
        "{body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unstamped_process_is_null_not_a_guess() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    // `support::config` sets neither build variable: this is the unstamped image.
    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke("workers.leases", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "an unstamped build is not an error: {body}");
    assert!(output(&body)["build"]["git_sha"].is_null(), "{body}");
    assert!(output(&body)["build"]["build_time"].is_null(), "{body}");
}
