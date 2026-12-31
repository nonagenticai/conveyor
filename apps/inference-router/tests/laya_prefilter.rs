//! #4621 P1 — deterministic rules before the classifier: a request that can never move to the
//! small model (cannot fit its context, state would be cut, tools/images/strict output, or a
//! busy small host) is decided without a classifier call and without added delay.

use std::collections::HashMap;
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
use conveyor_inference_router::config::Config;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::{LayaClient, TrafficClass};
use conveyor_inference_router::laya_gate::evaluate_gate;
use conveyor_inference_router::laya_policy::{LayaPolicy, LayaPolicyCache, PolicyMode};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const TENANT: &str = "018f3d5e-0000-7000-8000-000000000001";

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).expect("tenant uuid")
}

fn gate_config(laya_url: &str) -> Config {
    let map: HashMap<String, String> = [
        ("INFERENCE_ROUTER_LAYA_MODE", "enforce"),
        ("INFERENCE_ROUTER_LAYA_URL", laya_url),
        (
            "INFERENCE_ROUTER_LAYA_LICENCE_TOKEN",
            "test-licence-token",
        ),
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "2000"),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect();
    Config::from_lookup(|key| map.get(key).cloned()).expect("config parses")
}

fn enforce_cache() -> Arc<LayaPolicyCache> {
    let cache = Arc::new(LayaPolicyCache::new());
    let mut policies = Vec::new();
    for class in [
        TrafficClass::ToolFreeShort,
        TrafficClass::ToolFreeLong,
        TrafficClass::ToolBearing,
    ] {
        let mut policy = LayaPolicy::shadow_default(tenant(), class);
        policy.mode = PolicyMode::Enforce;
        policy.enabled = true;
        policy.small_safe_min_probability = 0.7;
        policy.corroborating_min_probability = 0.7;
        policy.min_margin = 0.1;
        policy.holdout_percent = 0.0;
        policy.version = 9;
        policies.push(policy);
    }
    cache.replace_all(policies);
    cache
}

struct LayaStub {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
}

impl LayaStub {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

async fn start_laya() -> LayaStub {
    async fn handler(State(hits): State<Arc<AtomicUsize>>, Json(_body): Json<Value>) -> Response {
        hits.fetch_add(1, Ordering::SeqCst);
        Json(json!({
            "model": "laya-english-0.4.2",
            "answers": {
                "difficulty": {
                    "type": "choice",
                    "choice": "easy",
                    "probabilities": {"easy": 0.9, "hard": 0.1, "unclear": 0.0},
                    "confidence": 0.8
                },
                "work_kind": {
                    "type": "choice",
                    "choice": "answer",
                    "probabilities": {"answer": 0.9, "reasoning": 0.1, "external": 0.0},
                    "confidence": 0.8
                }
            },
            "usage": {"input_tokens": 12, "output_tokens": 0}
        }))
        .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/v1/systemone", post(handler))
        .with_state(Arc::clone(&hits));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the Laya stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    LayaStub { address, hits }
}

struct ProviderStub {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
}

impl ProviderStub {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

async fn start_provider(delay: Duration) -> ProviderStub {
    async fn handler(
        State((hits, delay)): State<(Arc<AtomicUsize>, Duration)>,
        Json(_body): Json<Value>,
    ) -> Response {
        hits.fetch_add(1, Ordering::SeqCst);
        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
        Json(json!({
            "id": "c",
            "model": "stub-model",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "ok"},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state((Arc::clone(&hits), delay));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    ProviderStub { address, hits }
}

fn catalog(normal: SocketAddr, small: SocketAddr, small_extra: &str) -> Catalog {
    Catalog::from_yaml(&format!(
        r#"
providers:
  - name: stub-openai
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{normal}/v1
    model: stub-model
    model_aliases:
      stub-model: stub-model
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{small}/v1
    model: local-llm
{small_extra}
default_chain: [stub-openai]
"#
    ))
    .expect("catalog")
}

fn state_for(
    config: Config,
    normal: SocketAddr,
    small: SocketAddr,
    small_extra: &str,
    cache: Arc<LayaPolicyCache>,
) -> AppState {
    let router = RouterService::new(catalog(normal, small, small_extra), Duration::from_secs(1))
        .expect("router builds");
    let laya = Arc::new(LayaClient::from_config(&config));
    AppState::with_deps(
        config,
        router,
        AppDeps {
            laya,
            laya_policy: cache,
            ..AppDeps::default()
        },
    )
}

fn request_for(body: &Value) -> ChatCompletionRequest {
    serde_json::from_value(body.clone()).expect("a chat completion request")
}

async fn post_completion(state: AppState, body: &Value) -> (StatusCode, Value) {
    post_completion_with_headers(state, body, &[]).await
}

async fn post_completion_with_headers(
    state: AppState,
    body: &Value,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut builder = axum::http::Request::post("/api/chat/completions")
        .header("content-type", "application/json")
        .header("x-tenant-id", TENANT);
    for &(name, value) in headers {
        builder = builder.header(name, value);
    }
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            builder
                .body(axum::body::Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .expect("response body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

fn chat_body(text: &str, max_tokens: u32) -> Value {
    json!({
        "model": "stub-model",
        "messages": [{"role": "user", "content": text}],
        "max_tokens": max_tokens
    })
}

const SMALL_CAPACITY_AND_CONTEXT: &str = r#"    max_concurrent: 1
    capabilities:
      context_window: 8192"#;

/// @verify=LAYAG.1
#[tokio::test]
async fn a_request_that_cannot_fit_skips_the_classifier() {
    let normal = start_provider(Duration::ZERO).await;
    let small = start_provider(Duration::ZERO).await;
    let laya = start_laya().await;
    let config = gate_config(&format!("http://{}", laya.address));
    let state = state_for(
        config,
        normal.address,
        small.address,
        SMALL_CAPACITY_AND_CONTEXT,
        enforce_cache(),
    );

    // Prompt + margin + answer budget exceed the small model's declared 8192-token context.
    let too_long = chat_body(&format!("{}!", "word ".repeat(6500)), 64);
    let request = request_for(&too_long);
    let evaluation = evaluate_gate(&state, Some(TENANT), &request, None, false)
        .await
        .expect("the enforce policy evaluates");
    assert!(!evaluation.decision.route_small);
    assert_eq!(evaluation.decision.reason, "cannot_fit");
    assert_eq!(laya.hits(), 0, "the classifier receives no call");
    let (status, response) = post_completion(state.clone(), &too_long).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(small.hits(), 0);
    assert_eq!(laya.hits(), 0);

    // The state would be cut: 7000 chars fits the 8192-token context (1750 tokens) but exceeds
    // the 6144-character classifier state budget.
    let state_would_cut = chat_body(&"x".repeat(7000), 8);
    let request = request_for(&state_would_cut);
    let evaluation = evaluate_gate(&state, Some(TENANT), &request, None, false)
        .await
        .expect("the enforce policy evaluates");
    assert!(!evaluation.decision.route_small);
    assert_eq!(evaluation.decision.reason, "state_truncated");
    assert!(evaluation.truncated);
    assert_eq!(laya.hits(), 0, "the classifier receives no call");
    let (status, response) = post_completion(state, &state_would_cut).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(small.hits(), 0);
    assert_eq!(laya.hits(), 0);
}

/// @verify=LAYAG.2
#[tokio::test]
async fn tools_images_and_strict_output_skip_the_classifier() {
    let normal = start_provider(Duration::ZERO).await;
    let small = start_provider(Duration::ZERO).await;
    let laya = start_laya().await;
    let config = gate_config(&format!("http://{}", laya.address));
    let state = state_for(
        config,
        normal.address,
        small.address,
        SMALL_CAPACITY_AND_CONTEXT,
        enforce_cache(),
    );

    let with_tools = json!({
        "model": "stub-model",
        "max_tokens": 8,
        "messages": [{"role": "user", "content": "look up the record"}],
        "tools": [{
            "type": "function",
            "function": {
                "name": "lookup_record",
                "description": "Fetch one record by id",
                "parameters": {"type": "object", "properties": {"id": {"type": "string"}}}
            }
        }]
    });
    let with_image = json!({
        "model": "stub-model",
        "max_tokens": 8,
        "messages": [{
            "role": "user",
            "content": [
                {"type": "text", "text": "what is in this image?"},
                {"type": "image_url", "image_url": {"url": "data:image/png;base64,AAAA"}}
            ]
        }]
    });
    let strict_schema = json!({
        "model": "stub-model",
        "max_tokens": 8,
        "messages": [{"role": "user", "content": "give the verdict"}],
        "response_format": {
            "type": "json_schema",
            "json_schema": {
                "name": "verdict",
                "schema": {"type": "object"},
                "strict": true
            }
        }
    });
    let strict_json = json!({
        "model": "stub-model",
        "max_tokens": 8,
        "messages": [{"role": "user", "content": "give the verdict"}],
        "response_format": {"type": "json_object"}
    });

    for (label, body, reason) in [
        ("tools", with_tools, "tools"),
        ("image", with_image, "image"),
        ("json_schema", strict_schema, "strict_output"),
        ("json_object", strict_json, "strict_output"),
    ] {
        let before_normal = normal.hits();
        let request = request_for(&body);
        let evaluation = evaluate_gate(&state, Some(TENANT), &request, None, false)
            .await
            .expect("the enforce policy evaluates");
        assert!(!evaluation.decision.route_small, "{label}");
        assert_eq!(evaluation.decision.reason, reason, "{label}");
        assert_eq!(laya.hits(), 0, "{label}: the classifier receives no call");
        let (status, response) = post_completion(state.clone(), &body).await;
        assert_eq!(status, StatusCode::OK, "{label}: {response}");
        assert_eq!(response["served_provider"], "stub-openai", "{label}");
        assert_eq!(normal.hits(), before_normal + 1, "{label}");
        assert_eq!(small.hits(), 0, "{label}");
        assert_eq!(laya.hits(), 0, "{label}");
    }
}

/// @verify=LAYAG.3
#[tokio::test]
async fn a_busy_small_host_skips_the_classifier() {
    let normal = start_provider(Duration::ZERO).await;
    // The small host is serial and slow: one in-flight request holds its only slot for 1500 ms.
    let small = start_provider(Duration::from_millis(1500)).await;
    let laya = start_laya().await;
    let config = gate_config(&format!("http://{}", laya.address));
    let state = state_for(
        config,
        normal.address,
        small.address,
        SMALL_CAPACITY_AND_CONTEXT,
        enforce_cache(),
    );

    // Pin one request to the small host so it occupies the only slot.
    let holder_body = chat_body("occupy the small host", 8);
    let holder_state = state.clone();
    let holder = tokio::spawn(async move {
        post_completion_with_headers(holder_state, &holder_body, &[("x-provider", "pgx-local")])
            .await
    });
    let deadline = Instant::now() + Duration::from_secs(5);
    while small.hits() == 0 {
        assert!(
            Instant::now() < deadline,
            "the small host was never occupied"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    // An eligible request arrives while the small host has no free slot: no classifier call.
    let eligible = chat_body("What is the capital of France?", 8);
    let request = request_for(&eligible);
    let evaluation = evaluate_gate(&state, Some(TENANT), &request, None, false)
        .await
        .expect("the enforce policy evaluates");
    assert!(!evaluation.decision.route_small);
    assert_eq!(evaluation.decision.reason, "small_busy");
    assert_eq!(laya.hits(), 0, "the classifier receives no call");
    let (status, response) = post_completion(state, &eligible).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(small.hits(), 1, "the busy small host was not dialled again");
    assert_eq!(laya.hits(), 0);

    let (status, response) = holder.await.expect("the holder task joins");
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local");
}
