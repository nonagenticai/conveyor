//! Capability-aware scheduler tests for issue #2850.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::scheduler::SchedulerConfig;
use serde_json::json;
use tokio::sync::Notify;

#[derive(Clone)]
struct StubState {
    hits: Arc<AtomicUsize>,
    status: u16,
    started: Option<Arc<Notify>>,
    release: Option<Arc<Notify>>,
}

async fn start_stub(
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
        if state.status == 200 {
            Json(json!({
                "id": "chatcmpl-sched",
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

fn request(model: &str, body: serde_json::Value) -> ChatCompletionRequest {
    let mut value = json!({
        "model": model,
        "messages": [{"role": "user", "content": "hello world"}],
        "max_tokens": 4
    });
    if let (Some(object), Some(extra)) = (value.as_object_mut(), body.as_object()) {
        for (key, val) in extra {
            object.insert(key.clone(), val.clone());
        }
    }
    serde_json::from_value(value).expect("request")
}

fn service(yaml: &str) -> RouterService {
    let catalog = Catalog::from_yaml(yaml).expect("catalog");
    RouterService::with_scheduler_config(
        catalog,
        Duration::from_secs(2),
        Some(Duration::from_secs(30)),
        Duration::from_secs(1),
        SchedulerConfig {
            failure_threshold: 3,
            cooldown: Duration::from_secs(30),
        },
    )
    .expect("router")
}

fn provider(name: &str, address: SocketAddr, extra: &str) -> String {
    format!(
        "  - name: {name}\n    enabled: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: {name}-model\n    timeout: 2\n{extra}"
    )
}

/// @verify=IRH-2.1
#[tokio::test]
async fn tools_request_skips_tool_incapable_provider() {
    let (a, hits_a) = start_stub(200, None).await;
    let (b, hits_b) = start_stub(200, None).await;
    let yaml = format!(
        "providers:\n{}    capabilities:\n      supports_tools: false\n{}default_chain: [p1, p2]\n",
        provider("p1", a, ""),
        provider("p2", b, "    capabilities:\n      supports_tools: true\n"),
    );
    let router = service(&yaml);
    let req = request(
        "default",
        json!({"tools": [{"type": "function", "function": {"name": "f", "parameters": {}}}]}),
    );
    let outcome = router.complete(&req, None, None).await;
    let response = outcome.response.expect("served");
    assert_eq!(response.served_provider.as_deref(), Some("p2"));
    assert_eq!(hits_a.load(Ordering::SeqCst), 0);
    assert_eq!(hits_b.load(Ordering::SeqCst), 1);

    // Pinned dispatch is unchanged: an explicit pin still reaches the tool-incapable provider.
    let pinned = router.complete(&req, Some("p1"), None).await;
    assert_eq!(
        pinned
            .response
            .expect("pinned served")
            .served_provider
            .as_deref(),
        Some("p1")
    );
}

/// @verify=IRH-2.2
#[tokio::test]
async fn context_window_excludes_oversized_prompt() {
    let (a, hits_a) = start_stub(200, None).await;
    let (b, hits_b) = start_stub(200, None).await;
    let yaml = format!(
        "providers:\n{}    capabilities:\n      context_window: 10\n{}default_chain: [p1, p2]\n",
        provider("p1", a, ""),
        provider("p2", b, ""),
    );
    let router = service(&yaml);
    let req = request(
        "default",
        json!({"messages": [{"role": "user", "content": "this prompt is definitely longer than ten tokens"}]}),
    );
    let outcome = router.complete(&req, None, None).await;
    assert_eq!(
        outcome.response.expect("served").served_provider.as_deref(),
        Some("p2")
    );
    assert_eq!(hits_a.load(Ordering::SeqCst), 0);
    assert_eq!(hits_b.load(Ordering::SeqCst), 1);
}

/// @verify=IRH-2.3
#[tokio::test]
async fn saturated_provider_is_ordered_last() {
    let (started, release) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let (a, hits_a) = start_stub(200, Some((started.clone(), release.clone()))).await;
    let (b, hits_b) = start_stub(200, None).await;
    let yaml = format!(
        "providers:\n{}    max_concurrent: 1\n{}default_chain: [p1, p2]\nrouting_aliases:\n  auto: {{}}\n",
        provider("p1", a, ""),
        provider("p2", b, ""),
    );
    let router = service(&yaml);
    let first = {
        let router = router.clone();
        tokio::spawn(async move {
            router
                .complete(&request("default", json!({})), None, None)
                .await
        })
    };
    started.notified().await;
    let outcome = router
        .complete(&request("auto", json!({})), None, None)
        .await;
    assert_eq!(
        outcome.response.expect("served").served_provider.as_deref(),
        Some("p2"),
        "a saturated p1 must not be tried before a free p2"
    );
    release.notify_waiters();
    let first = first.await.expect("first joins");
    assert!(first.response.is_ok());
    assert_eq!(hits_a.load(Ordering::SeqCst), 1);
    assert_eq!(hits_b.load(Ordering::SeqCst), 1);
}

/// @verify=IRH-2.4
#[tokio::test]
async fn breaker_skips_consecutively_failing_provider() {
    let (a, hits_a) = start_stub(500, None).await;
    let (b, _) = start_stub(200, None).await;
    let yaml = format!(
        "providers:\n{}{}default_chain: [p1, p2]\n",
        provider("p1", a, ""),
        provider("p2", b, "")
    );
    let router = service(&yaml);
    for _ in 0..3 {
        let outcome = router
            .complete(&request("default", json!({})), None, None)
            .await;
        assert_eq!(
            outcome
                .response
                .expect("p2 serves")
                .served_provider
                .as_deref(),
            Some("p2")
        );
    }
    assert_eq!(hits_a.load(Ordering::SeqCst), 3);
    let outcome = router
        .complete(&request("default", json!({})), None, None)
        .await;
    assert_eq!(
        outcome
            .response
            .expect("p2 serves")
            .served_provider
            .as_deref(),
        Some("p2")
    );
    assert_eq!(
        hits_a.load(Ordering::SeqCst),
        3,
        "open breaker must skip p1"
    );
    assert_eq!(router.status_json()["breakers"]["p1"], "open");
}

/// @verify=IRH-5.1
#[tokio::test]
async fn routing_alias_resolves_through_scheduler() {
    let (a, hits_a) = start_stub(200, None).await;
    let (b, hits_b) = start_stub(200, None).await;
    let yaml = format!(
        "providers:\n{}    capabilities:\n      quality_tier: small\n{}    capabilities:\n      quality_tier: high\ndefault_chain: [p1, p2]\nrouting_aliases:\n  auto:\n    quality_tier: high\n",
        provider("p1", a, ""),
        provider("p2", b, ""),
    );
    let router = service(&yaml);
    let outcome = router
        .complete(&request("auto", json!({})), None, None)
        .await;
    assert_eq!(
        outcome.response.expect("served").served_provider.as_deref(),
        Some("p2"),
        "quality preference must order the high-tier provider first"
    );
    assert_eq!(hits_a.load(Ordering::SeqCst), 0);
    assert_eq!(hits_b.load(Ordering::SeqCst), 1);
}
