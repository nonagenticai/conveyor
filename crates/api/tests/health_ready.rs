//! conveyor#1465 runtime-edge.3 — readiness covers the tenant action surface, not only Postgres.
//!
//! Discovery skips a malformed approved imported row; this probe must not. The row appears
//! after boot here, because the boot rule would refuse the process outright — the live case is
//! a row that goes bad (or is imported) while the process is already serving.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_api::routes::health::READINESS_TTL;
use serde_json::Value;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn readiness_resolves_the_tenant_action_surface() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let healthy = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        healthy.status(),
        200,
        "a tenant surface that resolves is ready"
    );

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

    // The action-surface sweep is cached for READINESS_TTL (#1918), and this row was written
    // out of band, so no request can invalidate the cached answer. Poll through the cache
    // window: three TTLs leave room for the stale sweep to lapse, the off-path refresh to run,
    // and a later probe to observe it.
    let deadline = std::time::Instant::now() + READINESS_TTL * 3;
    let mut response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    while response.status() != reqwest::StatusCode::SERVICE_UNAVAILABLE
        && std::time::Instant::now() < deadline
    {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        response = reqwest::get(format!("{}/health/ready", running.base()))
            .await
            .expect("the readiness probe");
    }
    assert_eq!(
        response.status(),
        reqwest::StatusCode::SERVICE_UNAVAILABLE,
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
