//! Chain-budget and saturated-hop failover tests for issue #2842.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::routing::{CHAIN_DEADLINE_EXCEEDED, RouterService};
use serde_json::json;
use tokio::sync::Notify;

#[derive(Clone)]
struct StubState {
    hits: Arc<AtomicUsize>,
    delay: Duration,
    status: u16,
    started: Option<Arc<Notify>>,
    release: Option<Arc<Notify>>,
}

async fn start_stub(
    delay: Duration,
    status: u16,
    gate: Option<(Arc<Notify>, Arc<Notify>)>,
) -> (SocketAddr, Arc<AtomicUsize>) {
    async fn handler(State(state): State<StubState>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if let Some(started) = &state.started {
            started.notify_one();
        }
        if let Some(release) = &state.release {
            release.notified().await;
        }
        if !state.delay.is_zero() {
            tokio::time::sleep(state.delay).await;
        }
        if state.status == 200 {
            Json(json!({
                "id": "chatcmpl-budget",
                "model": "stub-model",
                "served_model": "stub-model",
                "choices": [{"index": 0, "message": {"role": "assistant", "content": "ok"}, "finish_reason": "stop"}],
                "usage": {"prompt_tokens": 3, "completion_tokens": 1, "total_tokens": 4}
            }))
            .into_response()
        } else {
            (
                StatusCode::from_u16(state.status).expect("status"),
                Json(json!({"error": {"message": "stub failure"}})),
            )
                .into_response()
        }
    }

    let hits = Arc::new(AtomicUsize::new(0));
    let state = StubState {
        hits: Arc::clone(&hits),
        delay,
        status,
        started: gate.as_ref().map(|(started, _)| Arc::clone(started)),
        release: gate.map(|(_, release)| release),
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    (address, hits)
}

fn request(model: &str) -> ChatCompletionRequest {
    serde_json::from_value(json!({
        "model": model,
        "messages": [{"role": "user", "content": "hello"}],
        "max_tokens": 4
    }))
    .expect("request")
}

fn catalog_yaml(first: SocketAddr, second: SocketAddr, first_slots: Option<usize>) -> String {
    let max = first_slots
        .map(|slots| format!("    max_concurrent: {slots}\n"))
        .unwrap_or_default();
    format!(
        "providers:\n  - name: p1\n    enabled: true\n    protocol: openai\n    endpoint: http://{first}/v1\n    model: model-one\n    timeout: 2\n{max}  - name: p2\n    enabled: true\n    protocol: openai\n    endpoint: http://{second}/v1\n    model: model-two\n    timeout: 2\ndefault_chain: [p1, p2]\n"
    )
}

fn router(
    first: SocketAddr,
    second: SocketAddr,
    slots: Option<usize>,
    deadline: Option<Duration>,
    min_hop: Duration,
) -> RouterService {
    let catalog = Catalog::from_yaml(&catalog_yaml(first, second, slots)).expect("catalog");
    RouterService::with_chain_budget(catalog, Duration::from_secs(5), deadline, min_hop)
        .expect("router")
}

fn classification(refusal: &conveyor_inference_router::routing::Refusal) -> Option<&str> {
    refusal
        .headers
        .iter()
        .find(|(name, _)| *name == "X-IR-Error-Classification")
        .map(|(_, value)| value.as_str())
}

/// @verify=IRM-2.1
#[tokio::test]
async fn chain_deadline_stops_before_the_next_provider() {
    let (first, _) = start_stub(Duration::from_millis(500), 500, None).await;
    let (second, second_hits) = start_stub(Duration::ZERO, 200, None).await;
    let router = router(
        first,
        second,
        None,
        Some(Duration::from_millis(150)),
        Duration::from_millis(80),
    );
    let outcome = router.complete(&request("default"), None, None).await;
    let refusal = outcome.response.expect_err("deadline refusal");
    assert_eq!(refusal.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(classification(&refusal), Some(CHAIN_DEADLINE_EXCEEDED));
    assert_eq!(
        outcome.attempts.len(),
        1,
        "second hop must not be dispatched"
    );
    assert_eq!(second_hits.load(Ordering::SeqCst), 0);
}

/// @verify=IRM-2.2
#[tokio::test]
async fn slow_first_hop_reserves_budget_for_failover() {
    // Generous deadline and min-hop: the first hop is a real HTTP round trip and a loaded shard
    // runner can pause it; the same slow-hop-to-min-hop ratio still exercises the reservation
    // without flaking when the scheduler stalls for a few hundred milliseconds.
    let (first, _) = start_stub(Duration::from_millis(150), 500, None).await;
    let (second, second_hits) = start_stub(Duration::ZERO, 200, None).await;
    let router = router(
        first,
        second,
        None,
        Some(Duration::from_millis(3000)),
        Duration::from_millis(500),
    );
    let outcome = router.complete(&request("default"), None, None).await;
    assert!(
        outcome.response.is_ok(),
        "second hop serves inside the budget"
    );
    assert_eq!(outcome.attempts.len(), 2);
    assert_eq!(second_hits.load(Ordering::SeqCst), 1);
}

/// @verify=IRM-2.3
#[tokio::test]
async fn saturated_first_hop_fails_over_fast() {
    let started = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let (first, _) = start_stub(
        Duration::ZERO,
        200,
        Some((Arc::clone(&started), Arc::clone(&release))),
    )
    .await;
    let (second, second_hits) = start_stub(Duration::ZERO, 200, None).await;
    let router = Arc::new(router(
        first,
        second,
        Some(1),
        Some(Duration::from_secs(2)),
        Duration::from_millis(100),
    ));

    let held = {
        let router = Arc::clone(&router);
        tokio::spawn(async move { router.complete(&request("model-one"), None, None).await })
    };
    started.notified().await;

    let began = Instant::now();
    let outcome = router.complete(&request("default"), None, None).await;
    assert!(outcome.response.is_ok(), "later free hop serves");
    assert!(
        began.elapsed() < Duration::from_millis(400),
        "saturated hop must shed promptly, not wait the 5s slot budget"
    );
    assert_eq!(outcome.attempts.len(), 2);
    assert_eq!(
        outcome.attempts[0]
            .failure
            .as_ref()
            .map(|f| f.classification),
        Some("queue_rejected")
    );
    assert_eq!(second_hits.load(Ordering::SeqCst), 1);

    release.notify_one();
    let _ = held.await.expect("held request");
}

/// @verify=IRM-2.4
#[tokio::test]
async fn pinned_dispatch_is_exempt_from_chain_deadline() {
    let (first, _) = start_stub(Duration::from_millis(120), 200, None).await;
    let (second, second_hits) = start_stub(Duration::ZERO, 200, None).await;
    let router = router(
        first,
        second,
        None,
        Some(Duration::from_millis(50)),
        Duration::from_millis(20),
    );
    let began = Instant::now();
    let outcome = router.complete(&request("model-one"), None, None).await;
    assert!(
        outcome.response.is_ok(),
        "pinned path ignores the chain deadline"
    );
    assert!(began.elapsed() >= Duration::from_millis(100));
    assert_eq!(second_hits.load(Ordering::SeqCst), 0);
    assert_eq!(outcome.attempts.len(), 1);
}
