//! #4621 P3 — every evaluated decision is recorded: an enforce decision stores one row with
//! its reason, scores, requested model and added delay and no request text; a shadow policy
//! records without delaying or rerouting the request.

use crate::common;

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
use conveyor_inference_router::laya::{LayaClient, TrafficClass, request_sha};
use conveyor_inference_router::laya_policy::{
    LayaPolicy, LayaPolicyCache, PolicyMode, store_policy,
};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const TENANT: &str = "018f3d5e-0000-7000-8000-000000000001";

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).expect("tenant uuid")
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    db
}

fn gate_config(laya_url: &str, route_hint_small_max_tokens: &str) -> Config {
    let map: HashMap<String, String> = [
        ("INFERENCE_ROUTER_LAYA_MODE", "enforce"),
        ("INFERENCE_ROUTER_LAYA_URL", laya_url),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "5000"),
        (
            "INFERENCE_ROUTER_ROUTE_HINT_SMALL_MAX_TOKENS",
            route_hint_small_max_tokens,
        ),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value.to_owned()))
    .collect();
    Config::from_lookup(|key| map.get(key).cloned()).expect("config parses")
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

async fn start_laya(delay: Duration) -> LayaStub {
    #[derive(Clone)]
    struct StubState {
        delay: Duration,
        hits: Arc<AtomicUsize>,
    }
    async fn handler(State(state): State<StubState>, Json(_body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if !state.delay.is_zero() {
            tokio::time::sleep(state.delay).await;
        }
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
        .with_state(StubState {
            delay,
            hits: Arc::clone(&hits),
        });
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

async fn start_provider() -> ProviderStub {
    async fn handler(State(hits): State<Arc<AtomicUsize>>, Json(_body): Json<Value>) -> Response {
        hits.fetch_add(1, Ordering::SeqCst);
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
        .with_state(Arc::clone(&hits));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    ProviderStub { address, hits }
}

fn catalog(normal: SocketAddr, small: SocketAddr) -> Catalog {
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
default_chain: [stub-openai]
"#
    ))
    .expect("catalog")
}

fn state_for(
    config: Config,
    pool: &sqlx::PgPool,
    normal: SocketAddr,
    small: SocketAddr,
    cache: Arc<LayaPolicyCache>,
) -> AppState {
    let router =
        RouterService::new(catalog(normal, small), Duration::from_secs(1)).expect("router builds");
    let laya = Arc::new(LayaClient::from_config(&config));
    AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(pool.clone()),
            laya,
            laya_policy: cache,
            ..AppDeps::default()
        },
    )
}

async fn post_completion(state: AppState, body: &Value) -> (StatusCode, Value) {
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            axum::http::Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", TENANT)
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

fn sha_for(body: &Value) -> String {
    let request: ChatCompletionRequest =
        serde_json::from_value(body.clone()).expect("a chat completion request");
    request_sha(&request)
}

/// @verify=LAYAG.6
#[tokio::test]
async fn an_evaluated_decision_is_stored() {
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let mut policy = LayaPolicy::shadow_default(tenant(), TrafficClass::ToolFreeLong);
    policy.mode = PolicyMode::Enforce;
    policy.enabled = true;
    policy.small_safe_min_probability = 0.7;
    policy.corroborating_min_probability = 0.7;
    policy.min_margin = 0.1;
    policy.holdout_percent = 0.0;
    policy.version = 4;
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    let laya = start_laya(Duration::from_millis(10)).await;
    let config = gate_config(&format!("http://{}", laya.address), "8");
    let state = state_for(config, &db.pool, normal.address, small.address, cache);

    let canary = "canary-request-text-9f3a";
    let body = json!({
        "model": "stub-model",
        "max_tokens": 8,
        "messages": [{"role": "user", "content": format!("What is the capital of France? {canary}")}]
    });
    let (status, response) = post_completion(state, &body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local");
    assert_eq!(laya.hits(), 1);

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_decision")
        .fetch_one(&db.pool)
        .await
        .expect("decision row count");
    assert_eq!(count, 1, "one evaluated decision stores one row");
    let row: Value = sqlx::query_scalar(
        "SELECT to_jsonb(d) FROM inference_laya_decision d ORDER BY d.id DESC LIMIT 1",
    )
    .fetch_one(&db.pool)
    .await
    .expect("read the decision row");
    assert_eq!(row["reason"], "both_agree_above_threshold");
    assert_eq!(row["route_small"], json!(true));
    assert_eq!(row["requested_model"], "stub-model");
    assert_eq!(row["policy_version"], json!(4));
    assert_eq!(row["mode"], "enforce");
    assert_eq!(row["traffic_class"], "tool_free_long");
    assert_eq!(row["tenant_id"].as_str(), Some(TENANT));
    let expected_sha = sha_for(&body);
    assert_eq!(row["request_sha256"].as_str(), Some(expected_sha.as_str()));
    assert!(row["added_delay_ms"].as_i64().is_some_and(|ms| ms >= 0));
    assert_eq!(row["scores"]["difficulty"]["choice"], "easy");
    assert_eq!(row["scores"]["work_kind"]["choice"], "answer");
    assert!(
        (row["scores"]["difficulty"]["probability"]
            .as_f64()
            .expect("probability")
            - 0.9)
            .abs()
            < 1e-9
    );
    assert!(
        !row.to_string().contains(canary),
        "the decision row must not carry request text: {row}"
    );
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns
          WHERE table_schema = 'public' AND table_name = 'inference_laya_decision'",
    )
    .fetch_all(&db.pool)
    .await
    .expect("read decision columns");
    for forbidden in ["request", "request_text", "prompt", "prompt_text"] {
        assert!(
            !columns.iter().any(|column| column == forbidden),
            "no {forbidden} column may exist: {columns:?}"
        );
    }
}

/// @verify=LAYAG.7
#[tokio::test]
async fn a_shadow_policy_records_without_delay() {
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let mut policy = LayaPolicy::shadow_default(tenant(), TrafficClass::ToolFreeShort);
    policy.mode = PolicyMode::Shadow;
    policy.enabled = false;
    policy.holdout_percent = 0.0;
    policy.version = 3;
    store_policy(&db.pool, &policy)
        .await
        .expect("store shadow policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    // A slow classifier: 1500 ms. The request must not wait for it.
    let laya = start_laya(Duration::from_millis(1500)).await;
    let config = gate_config(&format!("http://{}", laya.address), "1500");
    let state = state_for(config, &db.pool, normal.address, small.address, cache);

    let body = json!({
        "model": "stub-model",
        "max_tokens": 8,
        "messages": [{"role": "user", "content": "shadow policy slow probe"}]
    });
    let started = Instant::now();
    let (status, response) = post_completion(state, &body).await;
    let elapsed = started.elapsed();
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(
        response["served_provider"], "stub-openai",
        "a shadow policy must not change the route"
    );
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 0);
    assert!(
        elapsed < Duration::from_millis(1000),
        "the answer must not wait for the slow classifier: {elapsed:?}"
    );

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut row: Option<Value> = None;
    while row.is_none() {
        row = sqlx::query_scalar(
            "SELECT to_jsonb(d) FROM inference_laya_decision d ORDER BY d.id DESC LIMIT 1",
        )
        .fetch_optional(&db.pool)
        .await
        .expect("read the decision row");
        if row.is_none() {
            assert!(
                Instant::now() < deadline,
                "the shadow decision row was not stored"
            );
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
    }
    let row = row.expect("decision row");
    assert_eq!(row["mode"], "shadow");
    assert_eq!(row["route_small"], json!(false));
    assert_eq!(row["reason"], "shadow");
    assert_eq!(row["requested_model"], "stub-model");
    assert_eq!(row["scores"]["difficulty"]["choice"], "easy");
    assert_eq!(row["scores"]["work_kind"]["choice"], "answer");
    assert!(
        row["added_delay_ms"].as_i64().is_some_and(|ms| ms >= 1000),
        "the stored added delay records the slow classifier: {row}"
    );
    assert_eq!(
        laya.hits(),
        1,
        "the shadow policy evaluated the classifier once"
    );
}
