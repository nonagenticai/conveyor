//! The forced-dialect merge sends exactly ONE reasoning spelling: the provider's own.
//!
//! A caller that sends the other spelling (e.g. vLLM's `enable_thinking` to a provider whose
//! template keys on `reasoning_effort`) must not produce a payload carrying both — the upstream
//! answers 400 "conflict thinking settings" (measured 2026-12-14). These tests drive the real
//! HTTP handler and read the payload the provider actually sent, so the merge is proven end to
//! end rather than at the helper alone.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::routing::post;
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::metering::NoopCostSink;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;

const INTERNAL_SECRET: &str = "stub-internal-secret";

type Recorded = Arc<Mutex<Vec<Value>>>;

/// A stub upstream that records every body it receives and answers a valid completion.
async fn recording_stub(recorded: Recorded) -> std::net::SocketAddr {
    async fn handler(
        State(recorded): State<Recorded>,
        axum::Json(body): axum::Json<Value>,
    ) -> axum::Json<Value> {
        recorded.lock().expect("recorded").push(body);
        axum::Json(json!({
            "id": "chatcmpl-test",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "stub completion"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
    }
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(recorded);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

fn config() -> Config {
    Config::from_lookup(|key| match key {
        "INFERENCE_ROUTER_INTERNAL_SECRET" => Some(INTERNAL_SECRET.to_owned()),
        _ => None,
    })
    .expect("config")
}

/// Build the app around a stub whose catalog entry forces (or does not force) the dialect.
async fn state(recorded: Recorded, forced: bool, dialect: &str) -> AppState {
    let address = recording_stub(recorded).await;
    let forcing = if forced {
        format!("    force_chat_template_kwargs: true\n    reasoning_dialect: {dialect}\n")
    } else {
        String::new()
    };
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\n{forcing}default_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    AppState::with_deps(
        config(),
        router,
        AppDeps {
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(NoopCostSink),
            ..AppDeps::default()
        },
    )
}

async fn completion(state: &AppState, body: Value) -> (StatusCode, Value) {
    let response = conveyor_inference_router::router::router(state.clone())
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", "00000000-0000-4000-8000-0000000000a1")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn request(kwargs: Value, enable_reasoning: bool) -> Value {
    json!({
        "model": "stub-model",
        "messages": [{"role": "user", "content": "hi"}],
        "enable_reasoning": enable_reasoning,
        "chat_template_kwargs": kwargs,
    })
}

fn last_payload(recorded: &Recorded) -> Value {
    recorded
        .lock()
        .expect("recorded")
        .last()
        .cloned()
        .expect("the provider was called")
}

/// @verify=P1.1
#[tokio::test]
async fn a_callers_vllm_spelling_is_dropped_for_a_reasoning_effort_provider() {
    let recorded: Recorded = Arc::new(Mutex::new(Vec::new()));
    let state = state(recorded.clone(), true, "reasoning_effort").await;
    let (status, body) = completion(
        &state,
        request(json!({"enable_thinking": true, "min_p": 0.05}), true),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "the request is served: {body}");

    let payload = last_payload(&recorded);
    assert_eq!(
        payload["chat_template_kwargs"],
        json!({"reasoning_effort": "high", "min_p": 0.05}),
        "one reasoning spelling, the caller's non-reasoning keys intact: {payload}"
    );
}

/// @verify=P1.2
#[tokio::test]
async fn a_callers_reasoning_effort_is_dropped_for_an_enable_thinking_provider() {
    let recorded: Recorded = Arc::new(Mutex::new(Vec::new()));
    let state = state(recorded.clone(), true, "enable_thinking").await;
    let (status, body) =
        completion(&state, request(json!({"reasoning_effort": "high"}), false)).await;
    assert_eq!(status, StatusCode::OK, "the request is served: {body}");

    let payload = last_payload(&recorded);
    assert_eq!(
        payload["chat_template_kwargs"],
        json!({"enable_thinking": false}),
        "only the provider's spelling is sent: {payload}"
    );
}

/// @verify=P1.3
#[tokio::test]
async fn a_provider_that_forces_nothing_keeps_the_callers_keys_verbatim() {
    let recorded: Recorded = Arc::new(Mutex::new(Vec::new()));
    let state = state(recorded.clone(), false, "enable_thinking").await;
    let (status, body) = completion(
        &state,
        request(json!({"enable_thinking": false, "min_p": 0.05}), false),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "the request is served: {body}");

    let payload = last_payload(&recorded);
    assert_eq!(
        payload["chat_template_kwargs"],
        json!({"enable_thinking": false, "min_p": 0.05}),
        "an unforced provider forwards the caller's keys unchanged: {payload}"
    );
}
