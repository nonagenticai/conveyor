//! Upstream `Retry-After` capture on the two external response paths the jeveration tests do not
//! exercise directly: the streamed inference call (`read_stream`) and an unmetered external
//! action (`send_once`). Replacing either helper's capture with `None` makes these tests fail.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::json;

const SENTINEL: &str = "upstream-secret-body-sentinel";

async fn serve(app: axum::Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// The streamed inference path (`read_stream`): a 429 from the router carries `Retry-After`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_inference_stream_429_carries_the_upstream_retry_after() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let hits = Arc::new(AtomicUsize::new(0));
    let state = hits.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move || {
            let state = state.clone();
            async move {
                state.fetch_add(1, Ordering::SeqCst);
                (
                    axum::http::StatusCode::TOO_MANY_REQUESTS,
                    [(axum::http::header::RETRY_AFTER, "7")],
                    axum::Json(json!({"error": {"message": SENTINEL, "type": "rate_limit"}})),
                )
            }
        }),
    );
    let base = serve(app).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;

    let request = InvokeRequest {
        credential_alias: None,
        action: "inference.chat".to_owned(),
        input: json!({"messages": [{"role": "user", "content": "hello"}]}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-read-stream".to_owned()),
        trace_id: Some("trace-read-stream".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::Other,
            run_id: None,
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: Some("corr-read-stream".to_owned()),
            benchmark_case_id: None,
            call_role: None,
        }),
    };
    let error = invoke(&pg.runtime, registry(), seeded.tenant, request)
        .await
        .expect_err("a 429 stream refusal is a throttled refusal");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-throttled");
    assert_eq!(
        error.retry_after_secs,
        Some(7),
        "read_stream must carry the upstream Retry-After hint"
    );
    assert!(
        !error.detail.contains(SENTINEL),
        "the upstream body is never echoed: {}",
        error.detail
    );
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the engine does not retry a 429 inside the call"
    );
}

/// The unmetered external path (`send_once`): `<service>.token` supplies the bearer, the tenant
/// row supplies the destination, and a 429 carries `Retry-After`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unmetered_external_429_carries_the_upstream_retry_after() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seal_tenant_secret(&pg, seeded.tenant, "lean4.token", "test-lean4-token").await;
    let hits = Arc::new(AtomicUsize::new(0));
    let state = hits.clone();
    let app = axum::Router::new().route(
        "/api/check",
        axum::routing::post(move || {
            let state = state.clone();
            async move {
                state.fetch_add(1, Ordering::SeqCst);
                (
                    axum::http::StatusCode::TOO_MANY_REQUESTS,
                    [(axum::http::header::RETRY_AFTER, "9")],
                    axum::Json(json!({"error": {"message": SENTINEL}})),
                )
            }
        }),
    );
    let base = serve(app).await;
    support::register_service_endpoint(&pg, seeded.tenant, "lean4", &base, None).await;

    let request = InvokeRequest {
        credential_alias: None,
        action: "lean4.check".to_owned(),
        input: json!({"source": "#check 1"}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-send-once".to_owned()),
        trace_id: Some("trace-send-once".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    };
    let error = invoke(&pg.runtime, registry(), seeded.tenant, request)
        .await
        .expect_err("a 429 refusal is a throttled refusal");
    assert_eq!(error.status, 503, "{}", error.detail);
    assert_eq!(error.code, "action-upstream-throttled");
    assert_eq!(
        error.retry_after_secs,
        Some(9),
        "send_once must carry the upstream Retry-After hint"
    );
    assert!(
        !error.detail.contains(SENTINEL),
        "the upstream body is never echoed: {}",
        error.detail
    );
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the engine does not retry a 429 inside the call"
    );
}
