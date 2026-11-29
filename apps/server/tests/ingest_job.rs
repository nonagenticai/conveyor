//! `procedure.ingest` through the worker's own dispatch: the failure classification the queue
//! acts on, and the re-pend it produces.
//!
//! `cargo test -p conveyor-server --test ingest_job`. The converter is an HTTP stub on a loopback
//! port; `CONVEYOR_EXTERNAL_INFERENCE_URL` is process-global, so this binary binds one failing
//! destination before its first dispatch (the pattern `prompt_audit_run.rs` established).

mod common;

use axum::Router;
use axum::http::StatusCode;
use axum::routing::post;
use conveyor_api::Config;
use conveyor_domain::TenantId;
use conveyor_server::worker;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use uuid::Uuid;

/// The inference destination is process-global; set it before the first dispatch in this binary.
fn set_router(base: &str) {
    // SAFETY: set before the first invocation in this binary; the converter reads it per call.
    unsafe {
        std::env::set_var("CONVEYOR_EXTERNAL_INFERENCE_URL", base);
    }
}

/// A converter that does not answer: every call is a 500, the failure a retry can fix.
async fn failing_converter() -> String {
    let app = Router::new().route(
        "/api/chat/completions",
        post(|| async { (StatusCode::INTERNAL_SERVER_ERROR, "the converter is down") }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().expect("addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve the stub");
    });
    format!("http://{addr}")
}

fn config() -> Config {
    Config::from_lookup(|_| None).expect("a default config")
}

async fn tenant(db: &common::TestDb) -> TenantId {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('ingest-job', 'Ingest job') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a tenant");
    TenantId::from_uuid(id).expect("non-nil")
}

/// A well-formed `IngestJobIn`: the converter is the only thing that can fail.
fn payload() -> Value {
    json!({
        "source_asset_id": Uuid::now_v7(),
        "actor_id": Uuid::now_v7(),
        "actor_kind": "user",
        "title": "Retry me",
        "process_key": "retry-me",
        "project_id": null,
        "industry_id": null,
        "department_id": null,
        "model": null,
        "source": {"kind": "text", "media_type": "text/plain", "text": "A synthetic SOP"},
        "knowledge_pack_ref": "",
    })
}

#[tokio::test]
async fn a_converter_failure_is_retryable_and_repends_the_job() {
    set_router(&failing_converter().await);
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    let payload = payload();
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload, max_attempts)
         VALUES ($1, 'procedure.ingest', 'source:dispatch-test', $2, 3)",
    )
    .bind(tenant.as_uuid())
    .bind(&payload)
    .execute(&db.super_pool)
    .await
    .expect("seed the queued conversion");
    let job =
        conveyor_store::jobs::claim_with(&db.runtime, tenant, 60, Some(&["procedure.ingest"]))
            .await
            .expect("claim the queued conversion")
            .expect("the seeded job is due");

    // The real dispatch arm: the converter is down, so the failure must be retryable.
    let failure = worker::run_kind(
        &db.runtime,
        &config(),
        None,
        tenant,
        "procedure.ingest",
        &job.payload,
    )
    .await
    .expect_err("the converter is down");
    println!("dispatch failure: {failure}");
    assert!(!failure.permanent, "{failure}");
    assert!(failure.message.contains("converter"), "{failure}");

    // The worker's retry decision, applied to the row it claimed: pending again, attempt counted.
    let finish = conveyor_store::jobs::fail(
        &db.runtime,
        tenant,
        job.id,
        job.lease_token.expect("the claim's lease token"),
        &failure.message,
        failure.retry_after,
    )
    .await
    .expect("record the failed attempt");
    assert_eq!(finish.status.as_deref(), Some("pending"), "{finish:?}");
    let row: (String, i32) = sqlx::query_as("SELECT status, attempts FROM job WHERE id = $1")
        .bind(job.id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the job row");
    assert_eq!(
        row,
        ("pending".to_owned(), 1),
        "a retryable failure re-pends the row and counts the attempt"
    );
}

#[tokio::test]
async fn an_invalid_payload_is_a_permanent_failure() {
    let db = common::TestDb::fresh().await;
    let tenant = tenant(&db).await;
    // Bad JSON is not a converter problem: no retry can make the payload deserialize.
    let failure = worker::run_kind(
        &db.runtime,
        &config(),
        None,
        tenant,
        "procedure.ingest",
        &json!({"source_asset_id": "not-a-uuid"}),
    )
    .await
    .expect_err("the payload is not an ingest job");
    println!("invalid-payload failure: {failure}");
    assert!(failure.permanent, "{failure}");
    assert!(failure.message.contains("ingest payload"), "{failure}");
}
