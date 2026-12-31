//! conveyor#1465 runtime-edge.3 — readiness covers the tenant action surface, not only Postgres.
//!
//! Discovery skips a malformed approved imported row; this probe must not. The row appears
//! after boot here, because the boot rule would refuse the process outright — the live case is
//! a row that goes bad (or is imported) while the process is already serving.
//!
//! #2206 folds the registry fingerprint into the cache too, so a registry change is seen within
//! one `FINGERPRINT_TTL` rather than at the very next probe (the accepted bounded-staleness
//! trade). The surface contract still holds: once the fingerprint moves, the probe re-sweeps and
//! a surface that can no longer resolve is NotReady.

use crate::support;

use std::time::{Duration, Instant};

use conveyor_api::routes::health::{
    READINESS_TTL, SWEEP_TIMEOUT, action_surface_with_delay, fingerprint_reads,
};
use conveyor_store::worker_heartbeat;
use serde_json::Value;

/// Record a fresh worker heartbeat through the runtime role, as a live poll tick would.
async fn install_fresh_heartbeat(pg: &support::Pg) {
    worker_heartbeat::record(&pg.runtime)
        .await
        .expect("record a fresh worker heartbeat");
}

/// @verify=readyfp.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn readiness_resolves_the_tenant_action_surface() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    install_fresh_heartbeat(&pg).await;
    let running = support::Running::start(&pg).await;

    let healthy = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        healthy.status(),
        200,
        "a tenant surface that resolves is ready"
    );
    let old = running
        .state
        .readiness
        .fingerprint_last()
        .expect("the boot fingerprint");

    // A malformed approved row: external, but its spec names no path.
    sqlx::query(
        "INSERT INTO action_registry \
             (tenant_id, name, spec_version, kind, service, spec, schema_hash, timeout_ms, \
              idempotent, approved_at) \
         VALUES ($1, 'probe.broken', 1, 'external', 'widgets', \
                 '{\"method\":\"GET\"}'::jsonb, 'h', 30000, true, now())",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the malformed approved row");

    // Bounded staleness: the cached fingerprint is still the boot one, so this probe answers it
    // while a refresh runs off the path (#2206). Expire the cached fingerprint so the refresh
    // recomputes it now, rather than waiting out the real 30 s TTL. Freeze the sweep fresh for
    // the old fingerprint so this first probe is guaranteed to answer it.
    running.state.readiness.store_at(
        old.clone(),
        Instant::now() + Duration::from_secs(600),
        Ok(()),
    );
    running.state.readiness.store_fingerprint_at(
        old.clone(),
        Instant::now() - READINESS_TTL - Duration::from_secs(1),
    );
    let during = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        during.status(),
        200,
        "a registry change is not seen until the fingerprint TTL lapses (bounded staleness)"
    );

    // The off-path refresh picks the moved fingerprint up; the next probe re-sweeps and reports
    // the surface that can no longer resolve.
    tokio::time::timeout(Duration::from_secs(5), async {
        while running.state.readiness.fingerprint_last().as_deref() == Some(old.as_str()) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the fingerprint moved off the request path");

    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        503,
        "a tenant surface that cannot resolve is not ready"
    );
    let body: Value = response.json().await.expect("the problem document");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("dev-a"),
        "the refusal names the tenant: {detail}"
    );
    assert!(
        detail.contains("probe.broken"),
        "the refusal names the action: {detail}"
    );
}

/// Warm both readiness slots at `fingerprint` so only a registry read could change the answer.
///
/// The stored instant is far in the future so the entry stays fresh for the whole test even on a
/// slow runner: freshness is `now.saturating_duration_since(at) < ttl`, which is zero when `at` is
/// ahead of `now`, so the warm path is frozen rather than racing the real 30 s TTL.
fn warm(running: &support::Running, fingerprint: String) {
    let far_future = Instant::now() + Duration::from_secs(600);
    running
        .state
        .readiness
        .store_fingerprint_at(fingerprint.clone(), far_future);
    running
        .state
        .readiness
        .store_at(fingerprint, far_future, Ok(()));
}

/// Break the registry so any fingerprint recompute fails: a probe that still answers 200 must not
/// have read it.
async fn make_registry_unreadable(pg: &support::Pg) {
    sqlx::query("ALTER TABLE action_registry RENAME TO action_registry_unreadable")
        .execute(&pg.super_pool)
        .await
        .expect("make the registry unreadable");
}

/// @verify=RFR.1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_warm_cache_does_not_read_the_registry_per_probe() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    install_fresh_heartbeat(&pg).await;
    let running = support::Running::start(&pg).await;

    let fingerprint = running
        .state
        .readiness
        .fingerprint_last()
        .expect("the boot fingerprint");
    warm(&running, fingerprint);

    // With the registry unreadable, a per-probe recompute would 503; a warmed cache answers 200.
    make_registry_unreadable(&pg).await;
    let reads = fingerprint_reads();
    for probe in 0..3 {
        let response = reqwest::get(format!("{}/health/ready", running.base()))
            .await
            .expect("the readiness probe");
        assert_eq!(
            response.status(),
            200,
            "probe {probe}: a warm cache answers without reading the registry"
        );
    }
    assert_eq!(
        fingerprint_reads(),
        reads,
        "the probe recomputed the registry fingerprint on a warm cache"
    );
}

/// @verify=RFR.1.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_fingerprint_is_refreshed_off_path_and_the_probe_answers_the_last_value() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    install_fresh_heartbeat(&pg).await;
    let running = support::Running::start(&pg).await;

    // A stale last value with a fresh sweep keyed to it: the probe must answer the last value
    // and spawn a recompute, never compute the fingerprint inline on the request path.
    let stale = "stale-fingerprint".to_owned();
    running.state.readiness.store_fingerprint_at(
        stale.clone(),
        Instant::now() - READINESS_TTL - Duration::from_secs(1),
    );
    running.state.readiness.store_at(
        stale.clone(),
        Instant::now() + Duration::from_secs(600),
        Ok(()),
    );

    // With the registry unreadable, an inline recompute would 503; only the last value answers 200.
    make_registry_unreadable(&pg).await;
    let reads = fingerprint_reads();

    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        200,
        "the probe answered the last fingerprint, not an inline recompute"
    );

    // The recompute ran off the request path (and failed against the broken registry), leaving
    // the last value in place rather than clearing it.
    tokio::time::timeout(Duration::from_secs(5), async {
        while fingerprint_reads() == reads {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the fingerprint refresh ran off the request path");
    assert_eq!(
        running.state.readiness.fingerprint_last(),
        Some(stale),
        "a failed refresh keeps the last value"
    );
}

/// @verify=RFR.1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dead_database_still_yields_the_typed_503() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    install_fresh_heartbeat(&pg).await;
    let running = support::Running::start(&pg).await;

    // Warm both slots so only the ping can fail: the cache must never mask a dead database.
    let fingerprint = running
        .state
        .readiness
        .fingerprint_last()
        .expect("the boot fingerprint");
    warm(&running, fingerprint);
    running.state.pool.close().await;

    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        503,
        "a dead database is 503 even with a warm readiness cache"
    );
    let body: Value = response.json().await.expect("the problem document");
    assert!(
        body.get("detail").is_some() || body.get("title").is_some(),
        "the refusal is a typed problem document: {body}"
    );
}

/// @verify=WR9.1
/// @verify=TR.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn fresh_worker_heartbeat_is_ready() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    install_fresh_heartbeat(&pg).await;
    let running = support::Running::start(&pg).await;

    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        200,
        "a fresh worker heartbeat keeps readiness 200"
    );
    let body: Value = response.json().await.expect("the readiness document");
    assert_eq!(body["status"], "ok", "the probe succeeded: {body}");
    assert_eq!(
        body["components"]["worker"]["status"], "ok",
        "the response reports the worker component ok: {body}"
    );
    assert_eq!(
        body["components"]["database"]["status"], "ok",
        "the database component is reported: {body}"
    );
    assert_eq!(
        body["components"]["action_registry"]["status"], "ok",
        "the action-registry component is reported: {body}"
    );
}

/// @verify=WR9.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_or_absent_worker_not_ready() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // Absent: no worker has ever recorded a heartbeat.
    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        503,
        "an absent worker heartbeat is not ready"
    );
    let body: Value = response.json().await.expect("the problem document");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("worker"),
        "the refusal names the worker: {detail}"
    );
    assert!(
        detail.contains("absent"),
        "the refusal names the absent state: {detail}"
    );

    // Stale: a heartbeat older than the freshness window.
    let stale_secs = worker_heartbeat::FRESHNESS.as_secs() as i64 * 2;
    sqlx::query(
        "INSERT INTO worker_heartbeat (worker, last_seen_at) \
         VALUES ($1, now() - ($2::bigint * interval '1 second'))",
    )
    .bind(worker_heartbeat::WORKER_NAME)
    .bind(stale_secs)
    .execute(&pg.super_pool)
    .await
    .expect("plant a stale heartbeat");

    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        503,
        "a stale worker heartbeat is not ready"
    );
    let body: Value = response.json().await.expect("the problem document");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("worker"),
        "the stale refusal names the worker: {detail}"
    );
    assert!(
        detail.contains("stale"),
        "the stale refusal names the stale state: {detail}"
    );

    // A fresh heartbeat restores readiness.
    install_fresh_heartbeat(&pg).await;
    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(response.status(), 200, "a fresh heartbeat is ready again");
}

/// @verify=WR9.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn worker_heartbeat_refreshes() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let worker = std::sync::Arc::new(
        conveyor_server::worker::Worker::connect(support::config(&pg))
            .await
            .expect("connect the worker"),
    );

    // A poll tick over an empty queue records a heartbeat.
    worker.poll_once().await.expect("the first poll tick");
    let first: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT max(last_seen_at) FROM worker_heartbeat")
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the heartbeat");
    let first = first.expect("the polling worker recorded a heartbeat");

    // Two freshness windows elapse with no poll: the stored heartbeat is stale.
    let aged_secs = worker_heartbeat::FRESHNESS.as_secs() as i64 * 2 + 1;
    sqlx::query(
        "UPDATE worker_heartbeat SET last_seen_at = now() - ($1::bigint * interval '1 second')",
    )
    .bind(aged_secs)
    .execute(&pg.super_pool)
    .await
    .expect("age the heartbeat past the freshness window");
    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(response.status(), 503, "the aged heartbeat is stale");

    // The next poll writes a new heartbeat time.
    tokio::time::sleep(Duration::from_millis(10)).await;
    worker.poll_once().await.expect("the second poll tick");
    let second: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT max(last_seen_at) FROM worker_heartbeat")
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the refreshed heartbeat");
    let second = second.expect("the refreshed heartbeat");
    assert!(
        second > first,
        "the second poll recorded a new heartbeat time: {first} -> {second}"
    );
    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        200,
        "the refreshed heartbeat is ready again"
    );
}

/// @verify=DB.LAT.3 — the readiness tenant sweep checks several tenants concurrently so a
/// per-tenant latency that would exceed SWEEP_TIMEOUT serially finishes inside the deadline.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_tenant_sweep_finishes_inside_the_deadline_under_serial_exceeding_latency() {
    let pg = support::Pg::fresh().await;
    const TENANTS: usize = 6;
    for index in 0..TENANTS {
        sqlx::query("INSERT INTO tenant (slug, name) VALUES ($1, $2)")
            .bind(format!("sweep-{index}"))
            .bind(format!("Sweep {index}"))
            .execute(&pg.super_pool)
            .await
            .expect("seed a sweep tenant");
    }
    // 6 tenants × 2 s = 12 s serially, which exceeds the 10 s SWEEP_TIMEOUT; concurrent fan-out
    // finishes in about one delay.
    let delay = Duration::from_secs(2);
    let started = Instant::now();
    tokio::time::timeout(SWEEP_TIMEOUT, action_surface_with_delay(&pg.runtime, delay))
        .await
        .expect("the concurrent sweep finished within SWEEP_TIMEOUT where serial would not")
        .expect("the healthy tenant surface resolves");
    let elapsed = started.elapsed();
    assert!(
        elapsed < Duration::from_secs(6),
        "the tenant checks overlapped (took {elapsed:?}; serial floor is 12 s)"
    );
}

/// @verify=DB.LAT.3 — a genuinely failing tenant check still fails readiness after the sweep
/// fans out, naming the tenant and the action as the serial sweep did.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failing_tenant_still_fails_the_concurrent_sweep() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    sqlx::query(
        "INSERT INTO action_registry \
             (tenant_id, name, spec_version, kind, service, spec, schema_hash, timeout_ms, \
              idempotent, approved_at) \
         VALUES ($1, 'probe.broken', 1, 'external', 'widgets', \
                 '{\"method\":\"GET\"}'::jsonb, 'h', 30000, true, now())",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the malformed approved row");

    let error = action_surface_with_delay(&pg.runtime, Duration::from_millis(25))
        .await
        .expect_err("a failing tenant check must still fail the sweep");
    assert!(
        error.contains("dev-a"),
        "the refusal names the failing tenant: {error}"
    );
    assert!(
        error.contains("probe.broken"),
        "the refusal names the failing action: {error}"
    );
}
