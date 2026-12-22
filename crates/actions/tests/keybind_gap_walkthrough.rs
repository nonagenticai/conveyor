//! Dedicated gap-unit tests for closed issue #2958 (conveyor#3411): the `produce.walkthrough`
//! recording duration ceiling is ten minutes.
//!
//! New tests in a new file: the existing successor unit test `duration_ceiling_is_ten_minutes` in
//! `crates/actions/src/produce/walkthrough.rs` carries no legacy tags. These invoke the
//! registered `produce.walkthrough` action through the engine's detached door (`Authority::Internal`),
//! the only caller path the action has.
//!
// @verify=MED.REC.3
// @verify=MED.REC.4

use crate::support;

use conveyor_actions::invoke::{Authority, InvokeRequest};
use serde_json::{Value, json};

const ACTION: &str = "produce.walkthrough";

fn request(seeded: &support::Seeded, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: ACTION.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "service".to_owned(),
        role: conveyor_auth::Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("keybind-gap-walkthrough".to_owned()),
        trace_id: None,
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None,
        credential_alias: None,
    }
}

async fn job_count(pg: &support::Pg) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM job")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the jobs")
}

/// @verify=MED.REC.3 — a produce.walkthrough input whose record.duration_ms is 180000 passes
/// the duration validation (the request is then refused on the invalid `record.fps` which is
/// validated after it, so no job is enqueued).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn walkthrough_accepts_180_seconds() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "html": "<p>a page</p>",
                "record": {"duration_ms": 180_000, "fps": 0},
            }),
        ),
    )
    .await
    .expect_err("the invalid fps is refused after the 180000 ms duration was accepted");
    assert_eq!(error.status, 422, "{error:?}");
    assert!(
        error.errors.iter().any(|field| field.field == "record.fps"),
        "the refusal is the field after duration: {:?}",
        error.errors
    );
    assert!(
        !error
            .errors
            .iter()
            .any(|field| field.field == "record.duration_ms"),
        "180000 ms must pass the duration validation: {:?}",
        error.errors
    );
    assert_eq!(job_count(&pg).await, 0, "no job was enqueued");
}

/// @verify=MED.REC.4 — a produce.walkthrough input whose record.duration_ms is 600001 is
/// refused naming the range 100 and 600000.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn walkthrough_refuses_past_600_seconds() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let error = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request(
            &seeded,
            json!({
                "html": "<p>a page</p>",
                "record": {"duration_ms": 600_001},
            }),
        ),
    )
    .await
    .expect_err("600001 ms is refused");
    assert_eq!(error.status, 422, "{error:?}");
    assert!(
        error.errors.iter().any(|field| {
            field.field == "record.duration_ms" && field.detail.contains("100, 600000")
        }),
        "the refusal names the new range: {:?}",
        error.errors
    );
    assert_eq!(job_count(&pg).await, 0, "no job was enqueued");
}
