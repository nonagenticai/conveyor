//! conveyor#2692 — tenant readiness is separate from worker process liveness.
//!
//! `/health/ready` reports the process components (database, action registry, worker heartbeat);
//! the tenant readiness read reports whether ONE tenant owns its default schedules, published
//! process catalogue and active prompts. A fresh worker heartbeat must not hide an incomplete
//! tenant, and an incomplete tenant must not pull the API pod out of service.

#[path = "../../actions/tests/support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::worker_heartbeat;
use serde_json::Value;
use uuid::Uuid;

async fn install_fresh_heartbeat(pg: &support::Pg) {
    worker_heartbeat::record(&pg.runtime)
        .await
        .expect("record a fresh worker heartbeat");
}

async fn make_super_admin(pg: &support::Pg, login: &str) {
    let subject = format!("dev:{login}");
    sqlx::query(
        "INSERT INTO platform_admin (user_id)
         SELECT id FROM app_user WHERE oidc_subject = $1
         ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(subject)
    .execute(&pg.owner)
    .await
    .expect("grant platform_admin");
}

/// @verify=TR.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn readiness_distinguishes_worker_up_from_tenant_schedulable() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;

    // A tenant with its default schedules (platform::create seeds them) but no catalogue: no
    // published process and no active prompt.
    let tenant_id = Uuid::now_v7();
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    conveyor_store::platform::create(
        &pg.owner,
        conveyor_store::platform::NewTenant {
            tenant,
            slug: "incomplete",
            name: "Incomplete",
            email: "owner@incomplete.example",
            display_name: "Incomplete Owner",
            actor: Some(seeded.user_id),
            request_id: Some("tenant-readiness-test"),
        },
    )
    .await
    .expect("create the incomplete tenant");
    install_fresh_heartbeat(&pg).await;
    let running = support::Running::start(&pg).await;

    // The worker is up and the process readiness probe stays green: one tenant's missing
    // catalogue must not pull the API pods out of service.
    let response = reqwest::get(format!("{}/health/ready", running.base()))
        .await
        .expect("the readiness probe");
    assert_eq!(
        response.status(),
        200,
        "a fresh worker heartbeat keeps /health/ready 200"
    );
    let health: Value = response.json().await.expect("the readiness document");
    assert_eq!(health["status"], "ok", "{health}");
    assert_eq!(
        health["components"]["worker"]["status"], "ok",
        "the worker component is ok: {health}"
    );
    assert_eq!(
        health["components"]["database"]["status"], "ok",
        "the database component is ok: {health}"
    );

    // The tenant readiness read names the gaps and reports the tenant not schedulable.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/platform/tenants/{tenant_id}/readiness"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["schedulable"], false,
        "the incomplete tenant is not schedulable: {body}"
    );
    let gaps = body["gaps"].as_array().cloned().unwrap_or_default();
    assert!(
        gaps.iter().any(|gap| gap == "process_catalogue"),
        "names the process-catalogue gap: {body}"
    );
    assert!(
        gaps.iter().any(|gap| gap == "prompt_catalogue"),
        "names the prompt-catalogue gap: {body}"
    );
    assert!(
        !gaps.iter().any(|gap| gap == "default_schedules"),
        "default schedules exist on the tenant: {body}"
    );
    assert_eq!(body["tenant_id"], tenant_id.to_string());
    assert_eq!(body["slug"], "incomplete");
}
