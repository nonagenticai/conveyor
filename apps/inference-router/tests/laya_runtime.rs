//! The Laya runtime wiring acceptance tests (conveyor#3105): the synchronous policy gate,
//! per-class guards, deterministic holdout + quality-sample capture, the lease-owned policy
//! updater, the asynchronous pgx-vLLM judge worker and the retention task.
//!
//! Every external endpoint is an axum stub on an ephemeral localhost port; each test gets a fresh
//! migrated Postgres database from `common`.

use crate::common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::{
    LayaClient, PROMPT_VERSION, RUBRIC_VERSION, TrafficClass, request_sha,
};
use conveyor_inference_router::laya_policy::{
    LayaPolicy, LayaPolicyCache, PolicyMode, load_policy, store_policy,
};
use conveyor_inference_router::laya_worker::{
    JUDGE_RUBRIC_VERSION, JudgeClient, acquire_lease, run_judge_once, run_policy_updater_once,
    run_retention_once, spawn_laya_workers,
};
use conveyor_inference_router::ledger::{self, ShadowRow};
use conveyor_inference_router::metrics;
use conveyor_inference_router::quality::{self, QualityArm, QualitySample};
use conveyor_inference_router::routing::{
    DispatchAccess, HintCanaryRoute, LayaSmallRoute, RouterService,
};
use conveyor_inference_router::state::{AppDeps, AppState};
use futures_util::StreamExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const TENANT: &str = "018f3d5e-0000-7000-8000-000000000001";
const TENANT_B: &str = "018f3d5e-0000-7000-8000-000000000002";

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).expect("tenant uuid")
}

fn tenant_b() -> Uuid {
    Uuid::parse_str(TENANT_B).expect("tenant uuid")
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    db
}

fn test_config(pairs: &[(&str, &str)]) -> Config {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    Config::from_lookup(|key| map.get(key).cloned()).expect("config parses")
}

/// The enforce-mode config every request-path gate test uses; `extra` overrides/adds pairs.
fn gate_config(laya_url: &str, timeout_ms: &str, extra: &[(&str, &str)]) -> Config {
    let mut pairs: Vec<(&str, &str)> = vec![
        ("INFERENCE_ROUTER_LAYA_MODE", "enforce"),
        ("INFERENCE_ROUTER_LAYA_URL", laya_url),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", timeout_ms),
    ];
    pairs.extend_from_slice(extra);
    test_config(&pairs)
}

// ── stubs ─────────────────────────────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum LayaBehavior {
    Answer {
        small_safe: bool,
        corroborating_safe: bool,
        probability: f64,
        delay_ms: u64,
    },
    Down,
    Hang,
}

#[derive(Clone)]
struct LayaStubState {
    behavior: LayaBehavior,
    hits: Arc<AtomicUsize>,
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

async fn start_laya(behavior: LayaBehavior) -> LayaStub {
    async fn handler(State(state): State<LayaStubState>, Json(_body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        match state.behavior {
            LayaBehavior::Answer {
                small_safe,
                corroborating_safe,
                probability,
                delay_ms,
            } => {
                if delay_ms > 0 {
                    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                }
                let other = 1.0 - probability;
                let (small_choice, small_probs) = if small_safe {
                    ("small", json!({"small": probability, "not_small": other}))
                } else {
                    (
                        "not_small",
                        json!({"small": other, "not_small": probability}),
                    )
                };
                let (corr_choice, corr_probs) = if corroborating_safe {
                    (
                        "no_external_or_tools",
                        json!({"no_external_or_tools": probability, "needs_external_or_tools": other}),
                    )
                } else {
                    (
                        "needs_external_or_tools",
                        json!({"no_external_or_tools": other, "needs_external_or_tools": probability}),
                    )
                };
                // Answer both the legacy binary observation rubric (shadow observation) and the
                // gate's work_kind / difficulty questions from the same flags.
                let (difficulty_choice, difficulty_probs) = if small_safe {
                    (
                        "easy",
                        json!({"easy": probability, "hard": other, "unclear": 0.0}),
                    )
                } else {
                    (
                        "hard",
                        json!({"hard": probability, "easy": other, "unclear": 0.0}),
                    )
                };
                let (work_kind_choice, work_kind_probs) = if corroborating_safe {
                    (
                        "answer",
                        json!({"answer": probability, "reasoning": other, "external": 0.0}),
                    )
                } else {
                    (
                        "reasoning",
                        json!({"reasoning": probability, "answer": other, "external": 0.0}),
                    )
                };
                Json(json!({
                    "model": "laya-english-0.4.2",
                    "answers": {
                        "small_safe": {
                            "type": "choice",
                            "choice": small_choice,
                            "probabilities": small_probs,
                            "confidence": 0.8
                        },
                        "task_fit": {
                            "type": "choice",
                            "choice": corr_choice,
                            "probabilities": corr_probs,
                            "confidence": 0.8
                        },
                        "difficulty": {
                            "type": "choice",
                            "choice": difficulty_choice,
                            "probabilities": difficulty_probs,
                            "confidence": 0.8
                        },
                        "work_kind": {
                            "type": "choice",
                            "choice": work_kind_choice,
                            "probabilities": work_kind_probs,
                            "confidence": 0.8
                        }
                    },
                    "usage": {"input_tokens": 12, "output_tokens": 0}
                }))
                .into_response()
            }
            LayaBehavior::Down => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"detail": "laya stub down"})),
            )
                .into_response(),
            LayaBehavior::Hang => {
                tokio::time::sleep(Duration::from_secs(30)).await;
                Json(json!({})).into_response()
            }
        }
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let state = LayaStubState {
        behavior,
        hits: Arc::clone(&hits),
    };
    let app = Router::new()
        .route("/v1/systemone", post(handler))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the Laya stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    LayaStub { address, hits }
}

#[derive(Clone)]
struct ProviderStubState {
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

struct ProviderStub {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<String>>>,
}

impl ProviderStub {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn seen(&self) -> Vec<String> {
        self.seen.lock().expect("provider seen").clone()
    }
}

async fn start_provider() -> ProviderStub {
    async fn handler(State(state): State<ProviderStubState>, Json(body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if let Some(model) = body.get("model").and_then(Value::as_str) {
            state
                .seen
                .lock()
                .expect("provider seen")
                .push(model.to_owned());
        }
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
            let first = json!({
                "id": "chatcmpl-stub",
                "object": "chat.completion.chunk",
                "created": 0,
                "model": "stub-model",
                "choices": [{
                    "index": 0,
                    "delta": {"role": "assistant", "content": "stub completion"},
                    "finish_reason": null
                }]
            });
            let last = json!({
                "id": "chatcmpl-stub",
                "object": "chat.completion.chunk",
                "created": 0,
                "model": "stub-model",
                "choices": [{
                    "index": 0,
                    "delta": {},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
            });
            let stream = format!("data: {first}\n\ndata: {last}\n\ndata: [DONE]\n\n");
            return Response::builder()
                .status(200)
                .header("content-type", "text/event-stream")
                .body(axum::body::Body::from(stream))
                .expect("SSE response");
        }
        Json(json!({
            "id": "chatcmpl-stub",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "stub completion"},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(ProviderStubState {
            hits: Arc::clone(&hits),
            seen: Arc::clone(&seen),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    ProviderStub {
        address,
        hits,
        seen,
    }
}

fn two_provider_catalog(normal: SocketAddr, small: SocketAddr) -> Catalog {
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
    .expect("two-provider catalog")
}

fn state_for(
    config: Config,
    pool: &sqlx::PgPool,
    normal: SocketAddr,
    small: SocketAddr,
    cache: Arc<LayaPolicyCache>,
) -> AppState {
    let catalog = two_provider_catalog(normal, small);
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router builds");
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

// ── request / policy helpers ─────────────────────────────────────────────────────────────────

fn chat_body(text: &str, max_tokens: Option<u32>) -> Value {
    let mut body = json!({
        "model": "stub-model",
        "messages": [{"role": "user", "content": text}],
    });
    if let Some(limit) = max_tokens {
        body["max_tokens"] = json!(limit);
    }
    body
}

fn chat_body_with_model(model: &str, text: &str, max_tokens: Option<u32>) -> Value {
    let mut body = json!({
        "model": model,
        "messages": [{"role": "user", "content": text}],
    });
    if let Some(limit) = max_tokens {
        body["max_tokens"] = json!(limit);
    }
    body
}

fn request_for(body: &Value) -> ChatCompletionRequest {
    serde_json::from_value(body.clone()).expect("a chat completion request")
}

fn sha_for(body: &Value) -> String {
    request_sha(&request_for(body))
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

async fn post_stream_completion(state: AppState, body: &Value) -> (StatusCode, String) {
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
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

async fn wait_leases(pool: &sqlx::PgPool, worker: &str, present: bool) {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM inference_laya_lease WHERE worker = $1")
                .bind(worker)
                .fetch_one(pool)
                .await
                .expect("lease count");
        if (count > 0) == present {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "lease for {worker} never became present={present}"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

fn enforce_policy(tenant_id: Uuid, class: TrafficClass) -> LayaPolicy {
    let mut policy = LayaPolicy::shadow_default(tenant_id, class);
    policy.mode = PolicyMode::Enforce;
    policy.enabled = true;
    policy.small_safe_min_probability = 0.7;
    policy.corroborating_min_probability = 0.7;
    policy.min_margin = 0.1;
    policy.holdout_percent = 0.0;
    policy.version = 7;
    policy
}

fn sha(seed: char) -> String {
    seed.to_string().repeat(64)
}

fn evidence_shadow(
    tenant_id: Uuid,
    class: TrafficClass,
    request_sha256: &str,
    small_safe_probability: f64,
    corroborating_probability: f64,
    margin: f64,
) -> ShadowRow {
    ShadowRow {
        request_sha256: request_sha256.to_owned(),
        tenant_id,
        traffic_class: class.as_str().to_owned(),
        rubric_version: RUBRIC_VERSION.to_owned(),
        prompt_version: PROMPT_VERSION.to_owned(),
        laya_model: "jev-latest".to_owned(),
        laya_answer: Some(json!({})),
        small_safe_choice: Some("small".to_owned()),
        small_safe_probability: Some(small_safe_probability),
        small_safe_margin: Some(margin),
        corroborating_choice: Some("no_external_or_tools".to_owned()),
        corroborating_probability: Some(corroborating_probability),
        corroborating_margin: Some(margin),
        laya_latency_ms: 10,
        called_laya: true,
        tool_count: 0,
        truncated: false,
        ..ShadowRow::default()
    }
}

async fn pending_sample(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    class: TrafficClass,
    request_sha256: &str,
    text: &str,
) -> i64 {
    let mut sample = QualitySample::new(
        tenant_id,
        class,
        request_sha256.to_owned(),
        QualityArm::Candidate,
    );
    sample.response_text = Some(text.to_owned());
    quality::insert_quality_sample(pool, &sample)
        .await
        .expect("insert quality sample")
}

async fn judged_sample(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    class: TrafficClass,
    request_sha256: &str,
    score: f64,
) {
    let id = pending_sample(pool, tenant_id, class, request_sha256, "evidence answer").await;
    quality::record_judge_result(pool, id, "judge-model", JUDGE_RUBRIC_VERSION, Ok(score))
        .await
        .expect("record judge result");
}

async fn judged_sample_arm(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    class: TrafficClass,
    request_sha256: &str,
    arm: QualityArm,
    score: f64,
) {
    let mut sample = QualitySample::new(tenant_id, class, request_sha256.to_owned(), arm);
    sample.response_text = Some("evidence answer".to_owned());
    sample.request_excerpt = Some("QUESTION:\nevidence question".to_owned());
    let id = quality::insert_quality_sample(pool, &sample)
        .await
        .expect("insert quality sample");
    quality::record_judge_result(pool, id, "judge-model", JUDGE_RUBRIC_VERSION, Ok(score))
        .await
        .expect("record judge result");
}

async fn quality_sample_count(pool: &sqlx::PgPool, request_sha256: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inference_quality_sample WHERE request_sha256 = $1")
        .bind(request_sha256)
        .fetch_one(pool)
        .await
        .expect("quality sample count")
}

async fn wait_quality_sample_for(pool: &sqlx::PgPool, request_sha256: &str) -> Value {
    for _ in 0..100 {
        let row: Option<Value> = sqlx::query_scalar(
            "SELECT to_jsonb(q) FROM inference_quality_sample q
              WHERE q.request_sha256 = $1
              ORDER BY q.id DESC
              LIMIT 1",
        )
        .bind(request_sha256)
        .fetch_optional(pool)
        .await
        .expect("read quality sample");
        if let Some(row) = row {
            return row;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("quality sample for {request_sha256} was not written");
}

async fn scrape_metrics() -> String {
    let response = metrics::router()
        .oneshot(
            axum::http::Request::builder()
                .uri("/metrics")
                .body(axum::body::Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("metrics answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .expect("metrics body");
    String::from_utf8(bytes.to_vec()).expect("metrics body is UTF-8")
}

fn metric_value(body: &str, metric: &str, labels: &[(&str, &str)]) -> f64 {
    body.lines()
        .filter(|line| line.starts_with(metric) && line.as_bytes().get(metric.len()) != Some(&b'_'))
        .filter(|line| {
            labels
                .iter()
                .all(|(key, value)| line.contains(&format!("{key}=\"{value}\"")))
        })
        .filter_map(|line| line.rsplit(' ').next())
        .filter_map(|value| value.parse::<f64>().ok())
        .sum()
}

/// A quality sample is inserted and counted by a detached task after the response returns, so a
/// committed row can become visible a scheduling tick before its counter is incremented. Poll the
/// scrape until the expected series have appeared; the caller's assertions still check the body.
async fn wait_for_metrics(ready: impl Fn(&str) -> bool) -> String {
    for _ in 0..100 {
        let body = scrape_metrics().await;
        if ready(&body) {
            return body;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let body = scrape_metrics().await;
    assert!(
        ready(&body),
        "metrics never reached the expected state:\n{body}"
    );
    body
}

// ── LAYAB-1.1 / 1.2 / 1.3: the synchronous gate ─────────────────────────────────────────────

/// @verify=LAYAB-1.1
#[tokio::test]
async fn enforce_policy_routes_small_only_on_both_answers_and_thresholds() {
    let _ = metrics::router();
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy.clone()]);

    // Both binary answers agree above the configured thresholds -> the small tier serves.
    let agreed = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let agreed_url = format!("http://{}", agreed.address);
    let agreed_state = state_for(
        gate_config(&agreed_url, "2000", &[]),
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );
    let agreed_body = chat_body("What is the capital of France?", Some(8));
    let agreed_sha = sha_for(&agreed_body);
    let (status, response) = post_completion(agreed_state, &agreed_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "pgx-local");
    assert_eq!(agreed.hits(), 1);
    assert_eq!(normal.hits(), 0, "the normal route must not be dialled");
    assert_eq!(small.hits(), 1);
    let sample = wait_quality_sample_for(&db.pool, &agreed_sha).await;
    assert_eq!(sample["policy_version"], json!(7));
    assert_eq!(
        sample["outcome_flags"]["laya_reason"],
        "both_agree_above_threshold"
    );
    assert_eq!(sample["outcome_flags"]["laya_decision"], "route_small");
    let body = scrape_metrics().await;
    assert!(
        metric_value(
            &body,
            "inference_router_laya_gate_decisions_total",
            &[
                ("decision", "route_small"),
                ("reason", "both_agree_above_threshold"),
                ("traffic_class", "tool_free_short"),
            ],
        ) >= 1.0,
        "the route_small decision metric is missing:\n{body}"
    );

    // The two binary answers disagree -> the normal route stays with a bounded reason.
    let disagree = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: false,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let disagree_url = format!("http://{}", disagree.address);
    let disagree_state = state_for(
        gate_config(&disagree_url, "2000", &[]),
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );
    let disagree_body = chat_body("disagree probe", Some(8));
    let disagree_sha = sha_for(&disagree_body);
    let (status, response) = post_completion(disagree_state, &disagree_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(disagree.hits(), 1);
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 1, "disagreeing answers must not route small");
    assert_eq!(
        quality_sample_count(&db.pool, &disagree_sha).await,
        0,
        "a stay_normal decision must not create a candidate quality sample"
    );

    // Both answers agree but fall below the probability threshold -> the normal route.
    let below = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.6,
        delay_ms: 10,
    })
    .await;
    let below_url = format!("http://{}", below.address);
    let below_state = state_for(
        gate_config(&below_url, "2000", &[]),
        &db.pool,
        normal.address,
        small.address,
        cache,
    );
    let below_body = chat_body("threshold probe", Some(8));
    let below_sha = sha_for(&below_body);
    let (status, response) = post_completion(below_state, &below_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(below.hits(), 1);
    assert_eq!(normal.hits(), 2);
    assert_eq!(
        small.hits(),
        1,
        "below-threshold answers must not route small"
    );
    assert_eq!(
        quality_sample_count(&db.pool, &below_sha).await,
        0,
        "a below-threshold stay_normal must not create a candidate quality sample"
    );
}

/// @verify=LAYAB-1.2
#[tokio::test]
async fn laya_error_timeout_and_open_breaker_fall_back_to_normal_route() {
    let _ = metrics::router();
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);

    // A Laya 500 falls back to the normal route and records the failure on the breaker.
    let down = start_laya(LayaBehavior::Down).await;
    let down_url = format!("http://{}", down.address);
    let down_state = state_for(
        gate_config(
            &down_url,
            "2000",
            &[
                ("INFERENCE_ROUTER_LAYA_BREAKER_FAILURES", "1"),
                ("INFERENCE_ROUTER_LAYA_BREAKER_COOLDOWN_MS", "60000"),
            ],
        ),
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );
    let error_body = chat_body("error probe", Some(8));
    let error_sha = sha_for(&error_body);
    let (status, response) = post_completion(down_state.clone(), &error_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(down.hits(), 1);
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 0);
    assert_eq!(quality_sample_count(&db.pool, &error_sha).await, 0);
    let body = scrape_metrics().await;
    assert!(
        metric_value(
            &body,
            "inference_router_laya_gate_decisions_total",
            &[("decision", "fallback"), ("reason", "http_5xx")],
        ) >= 1.0,
        "the error fallback decision metric is missing:\n{body}"
    );
    assert!(
        metric_value(
            &body,
            "inference_router_laya_breaker_transitions_total",
            &[("state", "open")],
        ) >= 1.0,
        "the breaker open transition metric is missing:\n{body}"
    );
    assert!(
        (metric_value(&body, "inference_router_laya_breaker_open", &[]) - 1.0).abs() < 1e-9,
        "the breaker must expose its open state:\n{body}"
    );

    // The now-open breaker skips Laya entirely and stays on the normal route.
    let breaker_body = chat_body("breaker probe", Some(8));
    let breaker_sha = sha_for(&breaker_body);
    let (status, response) = post_completion(down_state, &breaker_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(down.hits(), 1, "an open breaker must not dial Laya");
    assert_eq!(normal.hits(), 2);
    assert_eq!(small.hits(), 0);
    assert_eq!(quality_sample_count(&db.pool, &breaker_sha).await, 0);

    // A Laya call that exceeds the configured timeout falls back immediately.
    let hang = start_laya(LayaBehavior::Hang).await;
    let hang_url = format!("http://{}", hang.address);
    let hang_state = state_for(
        gate_config(
            &hang_url,
            "200",
            &[
                ("INFERENCE_ROUTER_LAYA_BREAKER_FAILURES", "1"),
                ("INFERENCE_ROUTER_LAYA_BREAKER_COOLDOWN_MS", "60000"),
            ],
        ),
        &db.pool,
        normal.address,
        small.address,
        cache,
    );
    let timeout_body = chat_body("timeout probe", Some(8));
    let timeout_sha = sha_for(&timeout_body);
    let started = Instant::now();
    let (status, response) = post_completion(hang_state, &timeout_body).await;
    let elapsed = started.elapsed();
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert!(
        elapsed < Duration::from_secs(3),
        "the completion waited on the hanging classifier: {elapsed:?}"
    );
    assert_eq!(hang.hits(), 1);
    assert_eq!(normal.hits(), 3);
    assert_eq!(small.hits(), 0);
    assert_eq!(quality_sample_count(&db.pool, &timeout_sha).await, 0);
    let body = scrape_metrics().await;
    assert!(
        metric_value(
            &body,
            "inference_router_laya_gate_decisions_total",
            &[("decision", "fallback"), ("reason", "timeout")],
        ) >= 1.0,
        "the timeout fallback decision metric is missing:\n{body}"
    );
}

/// @verify=LAYAB-1.3
#[tokio::test]
async fn off_and_shadow_leave_routing_unchanged() {
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);

    let laya = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let laya_url = format!("http://{}", laya.address);

    // Off: the URL and token are configured, but no Laya call is made and the route is unchanged.
    let off_config = test_config(&[
        ("INFERENCE_ROUTER_LAYA_URL", &laya_url),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
    ]);
    let off_state = state_for(
        off_config,
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );
    let body = chat_body("mode probe", Some(8));
    let (status, response) = post_completion(off_state, &body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 0);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(laya.hits(), 0, "off mode must never dial Laya");
    let shadow_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_shadow")
        .fetch_one(&db.pool)
        .await
        .expect("shadow row count");
    assert_eq!(shadow_rows, 0, "off mode writes no shadow observation");

    // Shadow: even with an enforce policy cached, routing is identical and nothing is sampled
    // for the quality loop by the gate.
    let shadow_config = test_config(&[
        ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
        ("INFERENCE_ROUTER_LAYA_URL", &laya_url),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
    ]);
    let shadow_state = state_for(
        shadow_config,
        &db.pool,
        normal.address,
        small.address,
        cache,
    );
    let (status, response) = post_completion(shadow_state, &body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(normal.hits(), 2);
    assert_eq!(small.hits(), 0);
    let mut observed = 0_i64;
    for _ in 0..100 {
        observed = sqlx::query_scalar("SELECT count(*) FROM inference_laya_shadow")
            .fetch_one(&db.pool)
            .await
            .expect("shadow row count");
        if observed >= 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(observed, 1, "shadow mode still observes the request");
    let quality_samples: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_quality_sample")
        .fetch_one(&db.pool)
        .await
        .expect("quality sample count");
    assert_eq!(
        quality_samples, 0,
        "shadow mode must not capture paired quality samples"
    );
}

// ── LAYAB-2.1: lease-owned policy updater ────────────────────────────────────────────────────

/// @verify=LAYAB-2.1
#[tokio::test]
async fn policy_updater_stores_audited_versions_and_backs_off_on_floor_breach() {
    let _ = metrics::router();
    let db = migrated().await;
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let cache = Arc::new(LayaPolicyCache::new());

    // Good shadow + judged quality evidence for tenant A / tool_free_long.
    let previous = LayaPolicy::shadow_default(tenant(), TrafficClass::ToolFreeLong);
    store_policy(&db.pool, &previous)
        .await
        .expect("store previous policy");
    let sample_a_sha = sha('1');
    let sample_b_sha = sha('2');
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeLong,
            &sample_a_sha,
            0.9,
            0.9,
            0.8,
        ),
    )
    .await
    .expect("first evidence row");
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeLong,
            &sample_b_sha,
            0.85,
            0.85,
            0.7,
        ),
    )
    .await
    .expect("second evidence row");
    judged_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeLong,
        &sample_a_sha,
        0.95,
    )
    .await;
    judged_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeLong,
        &sample_b_sha,
        0.9,
    )
    .await;

    // A held lease makes the updater pass a no-op.
    assert!(
        acquire_lease(&db.pool, "policy_updater", "other-holder", 60)
            .await
            .expect("acquire lease")
            .is_some()
    );
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("updater under held lease");
    assert_eq!(stored, 0, "a held lease must skip the pass");
    assert!(cache.is_empty());

    // Expire the other holder's lease: the next pass sees fewer than 20 judged candidate
    // samples, preserves the stored policy and stores nothing.
    sqlx::query(
        "UPDATE inference_laya_lease SET expires_at = now() - interval '1 second'
          WHERE worker = 'policy_updater'",
    )
    .execute(&db.pool)
    .await
    .expect("expire lease");
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("updater pass");
    assert_eq!(
        stored, 0,
        "insufficient judged samples must store no version"
    );
    let loaded = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeLong)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(loaded, previous);
    assert_eq!(
        cache
            .get(tenant(), TrafficClass::ToolFreeLong)
            .expect("cached policy"),
        loaded
    );
    let history: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_laya_policy_history
          WHERE tenant_id = $1 AND traffic_class = $2",
    )
    .bind(tenant())
    .bind("tool_free_long")
    .fetch_one(&db.pool)
    .await
    .expect("policy history count");
    assert_eq!(history, 1, "the seeded version is the only audited row");
    let body = scrape_metrics().await;
    assert!(
        (metric_value(
            &body,
            "inference_router_laya_policy_version",
            &[("traffic_class", "tool_free_long")],
        ) - 1.0)
            .abs()
            < 1e-9,
        "the policy version gauge must reflect version 1:\n{body}"
    );
    assert!(
        (metric_value(
            &body,
            "inference_router_laya_policy_threshold",
            &[
                ("traffic_class", "tool_free_long"),
                ("question", "small_safe"),
            ],
        ) - loaded.small_safe_min_probability)
            .abs()
            < 1e-9,
        "the policy threshold gauge must reflect the stored policy:\n{body}"
    );

    // A second pass over the same evidence stores no new version.
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("second updater pass");
    assert_eq!(stored, 0, "no new evidence must store no new version");
    let loaded_again = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeLong)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(loaded_again.version, 1);
    let history: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_laya_policy_history
          WHERE tenant_id = $1 AND traffic_class = $2",
    )
    .bind(tenant())
    .bind("tool_free_long")
    .fetch_one(&db.pool)
    .await
    .expect("policy history count");
    assert_eq!(history, 1);

    // Low judged quality under an enabled enforce policy triggers a backoff to shadow.
    let mut enforced = LayaPolicy::shadow_default(tenant_b(), TrafficClass::ToolBearing);
    enforced.mode = PolicyMode::Enforce;
    enforced.enabled = true;
    enforced.small_safe_min_probability = 0.7;
    enforced.corroborating_min_probability = 0.7;
    enforced.min_margin = 0.1;
    enforced.quality_floor = 0.8;
    enforced.holdout_percent = 0.0;
    enforced.version = 1;
    store_policy(&db.pool, &enforced)
        .await
        .expect("store enforced policy");
    let breach_sha = format!("0000{:060x}", 3);
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant_b(),
            TrafficClass::ToolBearing,
            &breach_sha,
            0.95,
            0.95,
            0.9,
        ),
    )
    .await
    .expect("breach evidence row");
    for index in 0..20u64 {
        judged_sample_arm(
            &db.pool,
            tenant_b(),
            TrafficClass::ToolBearing,
            &format!("0001{:060x}", index),
            QualityArm::Candidate,
            0.2,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            tenant_b(),
            TrafficClass::ToolBearing,
            &format!("0002{:060x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("breach updater pass");
    assert_eq!(
        stored, 1,
        "the backoff policy must be stored as a new version"
    );
    let backed_off = load_policy(&db.pool, tenant_b(), TrafficClass::ToolBearing)
        .await
        .expect("load backed-off policy")
        .expect("policy exists");
    assert_eq!(backed_off.version, 2);
    assert_eq!(backed_off.mode, PolicyMode::Shadow);
    assert!(!backed_off.enabled);
    assert_eq!(backed_off.evidence["backoff"], json!(true));
    assert_eq!(backed_off.evidence["reason"], "quality_floor_breach");
    assert_eq!(
        cache
            .get(tenant_b(), TrafficClass::ToolBearing)
            .expect("cached backed-off policy"),
        backed_off
    );
    let breach_history: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_laya_policy_history
          WHERE tenant_id = $1 AND traffic_class = $2",
    )
    .bind(tenant_b())
    .bind("tool_bearing")
    .fetch_one(&db.pool)
    .await
    .expect("breach history count");
    assert_eq!(breach_history, 2);
    let body = scrape_metrics().await;
    assert!(
        metric_value(
            &body,
            "inference_router_laya_quality_floor_breaches_total",
            &[("traffic_class", "tool_bearing")],
        ) >= 1.0,
        "the quality floor breach metric is missing:\n{body}"
    );
}

// ── LAYAB-3.1: holdout + quality-sample capture ──────────────────────────────────────────────

fn prompt_not_in_holdout(label: &str) -> String {
    for index in 0..10_000 {
        let text = format!("{label} {index}");
        let sha = sha_for(&chat_body(&text, Some(8)));
        if !quality::holdout_selected(&sha, 2.0) {
            return text;
        }
    }
    panic!("no non-holdout prompt found for {label}");
}

fn prompt_with_holdout(selected: bool, percent: f64) -> String {
    for index in 0..10_000 {
        let text = format!("holdout probe {index}");
        let sha = sha_for(&chat_body(&text, Some(8)));
        if quality::holdout_selected(&sha, percent) == selected {
            return text;
        }
    }
    panic!("no prompt found for holdout selected={selected}");
}

/// @verify=LAYAB-3.1
#[tokio::test]
async fn holdout_control_skips_laya_and_captures_paired_quality_samples() {
    let _ = metrics::router();
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    policy.holdout_percent = 2.0;
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    let laya = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let laya_url = format!("http://{}", laya.address);
    let state = state_for(
        gate_config(&laya_url, "2000", &[]),
        &db.pool,
        normal.address,
        small.address,
        cache,
    );

    // Control arm: the request falls in the deterministic holdout, so Laya is skipped.
    let holdout_body = chat_body(&prompt_with_holdout(true, 2.0), Some(8));
    let holdout_sha = sha_for(&holdout_body);
    assert!(quality::holdout_selected(&holdout_sha, 2.0));
    let (status, response) = post_completion(state.clone(), &holdout_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(laya.hits(), 0, "the holdout control arm must not call Laya");
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 0);

    // Candidate arm: not in the holdout, so the gate calls Laya and routes small.
    let candidate_body = chat_body(&prompt_with_holdout(false, 2.0), Some(8));
    let candidate_sha = sha_for(&candidate_body);
    assert!(!quality::holdout_selected(&candidate_sha, 2.0));
    let (status, response) = post_completion(state, &candidate_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "pgx-local");
    assert_eq!(laya.hits(), 1);
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 1);

    let control = wait_quality_sample_for(&db.pool, &holdout_sha).await;
    assert_eq!(control["arm"], "control");
    assert_eq!(control["traffic_class"], "tool_free_short");
    assert_eq!(control["policy_version"], json!(7));
    assert_eq!(control["provider"], "stub-openai");
    assert_eq!(control["model"], "stub-model");
    assert_eq!(control["response_text"], "stub completion");
    assert_eq!(control["prompt_tokens"], json!(7));
    assert_eq!(control["completion_tokens"], json!(3));
    assert_eq!(control["ttft_ms"], Value::Null);
    assert!(control["latency_ms"].as_i64().is_some_and(|v| v >= 0));
    assert_eq!(control["judge_model"], Value::Null);
    assert_eq!(control["judge_rubric_version"], Value::Null);
    assert_eq!(control["judge_score"], Value::Null);
    assert_eq!(control["judge_error"], Value::Null);
    assert_eq!(control["outcome_flags"]["laya_reason"], "holdout");
    assert_eq!(control["outcome_flags"]["laya_decision"], "stay_normal");
    assert_eq!(control["outcome_flags"]["status"], json!(200));
    assert_eq!(control["outcome_flags"]["streamed"], json!(false));

    let candidate = wait_quality_sample_for(&db.pool, &candidate_sha).await;
    assert_eq!(candidate["arm"], "candidate");
    assert_eq!(candidate["traffic_class"], "tool_free_short");
    assert_eq!(candidate["policy_version"], json!(7));
    assert_eq!(candidate["provider"], "pgx-local");
    assert_eq!(candidate["model"], "stub-model");
    assert_eq!(candidate["response_text"], "stub completion");
    assert_eq!(candidate["prompt_tokens"], json!(7));
    assert_eq!(candidate["completion_tokens"], json!(3));
    assert_eq!(candidate["ttft_ms"], Value::Null);
    assert!(candidate["latency_ms"].as_i64().is_some_and(|v| v >= 0));
    assert_eq!(candidate["judge_model"], Value::Null);
    assert_eq!(candidate["judge_score"], Value::Null);
    assert_eq!(candidate["judge_error"], Value::Null);
    assert_eq!(
        candidate["outcome_flags"]["laya_reason"],
        "both_agree_above_threshold"
    );
    assert_eq!(candidate["outcome_flags"]["laya_decision"], "route_small");

    let body = wait_for_metrics(|body| {
        metric_value(
            body,
            "inference_router_laya_holdout_requests_total",
            &[("traffic_class", "tool_free_short")],
        ) >= 1.0
            && metric_value(
                body,
                "inference_router_laya_quality_samples_total",
                &[("arm", "control")],
            ) >= 1.0
            && metric_value(
                body,
                "inference_router_laya_quality_samples_total",
                &[("arm", "candidate")],
            ) >= 1.0
    })
    .await;
    assert!(
        metric_value(
            &body,
            "inference_router_laya_holdout_requests_total",
            &[("traffic_class", "tool_free_short")],
        ) >= 1.0,
        "the holdout metric is missing:\n{body}"
    );
    assert!(
        metric_value(
            &body,
            "inference_router_laya_quality_samples_total",
            &[("arm", "control")],
        ) >= 1.0,
        "the control quality-sample metric is missing:\n{body}"
    );
    assert!(
        metric_value(
            &body,
            "inference_router_laya_quality_samples_total",
            &[("arm", "candidate")],
        ) >= 1.0,
        "the candidate quality-sample metric is missing:\n{body}"
    );
}

// ── LAYAB-4.1: asynchronous pgx-vLLM judge worker ────────────────────────────────────────────

#[derive(Clone, Copy)]
enum JudgeBehavior {
    Score,
    ProseScore,
    Invalid,
    Fail,
}

#[derive(Clone)]
struct JudgeStubState {
    behavior: JudgeBehavior,
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<Value>>>,
}

struct JudgeStub {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
    seen: Arc<Mutex<Vec<Value>>>,
}

impl JudgeStub {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn seen(&self) -> Vec<Value> {
        self.seen.lock().expect("judge seen").clone()
    }
}

async fn start_judge(behavior: JudgeBehavior) -> JudgeStub {
    async fn handler(
        State(state): State<JudgeStubState>,
        headers: HeaderMap,
        Json(body): Json<Value>,
    ) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        let auth = headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        state
            .seen
            .lock()
            .expect("judge seen")
            .push(json!({"auth": auth, "body": body}));
        let content = match state.behavior {
            JudgeBehavior::Score => Some("{\"score\": 0.9}"),
            JudgeBehavior::ProseScore => {
                Some("Sure, here is the score: {\"score\": 0.75} — hope that helps.")
            }
            JudgeBehavior::Invalid => Some("I cannot score that answer."),
            JudgeBehavior::Fail => None,
        };
        match content {
            Some(content) => Json(json!({
                "id": "chatcmpl-judge",
                "model": "judge-model",
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": content},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 12, "completion_tokens": 5, "total_tokens": 17}
            }))
            .into_response(),
            None => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"detail": "judge down"})),
            )
                .into_response(),
        }
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let state = JudgeStubState {
        behavior,
        hits: Arc::clone(&hits),
        seen: Arc::clone(&seen),
    };
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the judge stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    JudgeStub {
        address,
        hits,
        seen,
    }
}

fn judge_config(judge: SocketAddr, model: &str) -> Config {
    let url = format!("http://{judge}/v1");
    test_config(&[
        ("INFERENCE_ROUTER_LAYA_JUDGE_URL", &url),
        ("INFERENCE_ROUTER_LAYA_JUDGE_MODEL", model),
        ("INFERENCE_ROUTER_LAYA_JUDGE_TIMEOUT_MS", "2000"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_MAX_CONCURRENCY", "1"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_BATCH_SIZE", "10"),
        ("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60"),
        ("INFERENCE_ROUTER_VLLM_LICENCE_TOKEN", "vllm-test-token"),
    ])
}

/// @verify=LAYAB-4.1
#[tokio::test]
async fn judge_worker_scores_pending_samples_on_vllm_and_records_errors() {
    let _ = metrics::router();
    let db = migrated().await;
    let stub = start_judge(JudgeBehavior::Score).await;
    let config = judge_config(stub.address, "judge-model");
    let judge = JudgeClient::from_config(&config);
    assert_eq!(judge.model(), "judge-model");

    let sha_ok = sha('e');
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        &sha_ok,
        "the first answer",
    )
    .await;

    // A held lease makes the judge pass a no-op.
    assert!(
        acquire_lease(&db.pool, "judge", "other-holder", 60)
            .await
            .expect("acquire lease")
            .is_some()
    );
    let processed = run_judge_once(&db.pool, &judge, &config, "test-holder")
        .await
        .expect("judge under held lease");
    assert_eq!(processed, 0);
    assert_eq!(stub.hits(), 0);
    assert_eq!(
        quality::pending_judge_samples(&db.pool, 10)
            .await
            .expect("pending")
            .len(),
        1
    );
    sqlx::query(
        "UPDATE inference_laya_lease SET expires_at = now() - interval '1 second'
          WHERE worker = 'judge'",
    )
    .execute(&db.pool)
    .await
    .expect("expire lease");

    let processed = run_judge_once(&db.pool, &judge, &config, "test-holder")
        .await
        .expect("judge pass");
    assert_eq!(processed, 1);
    assert_eq!(stub.hits(), 1);
    let seen = stub.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0]["auth"], "Bearer vllm-test-token");
    assert_eq!(seen[0]["body"]["model"], "judge-model");
    let row: Value = sqlx::query_scalar(
        "SELECT to_jsonb(q) FROM inference_quality_sample q WHERE q.request_sha256 = $1",
    )
    .bind(&sha_ok)
    .fetch_one(&db.pool)
    .await
    .expect("read judged sample");
    assert_eq!(row["judge_model"], "judge-model");
    assert_eq!(row["judge_rubric_version"], JUDGE_RUBRIC_VERSION);
    assert!((row["judge_score"].as_f64().expect("score") - 0.9).abs() < 1e-9);
    assert_eq!(row["judge_error"], Value::Null);

    // A failing judge call stores a bounded judge_error and leaves the score empty.
    let fail_stub = start_judge(JudgeBehavior::Fail).await;
    let fail_config = judge_config(fail_stub.address, "judge-model");
    let fail_judge = JudgeClient::from_config(&fail_config);
    let sha_err = sha('f');
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        &sha_err,
        "the second answer",
    )
    .await;
    let processed = run_judge_once(&db.pool, &fail_judge, &fail_config, "test-holder")
        .await
        .expect("judge error pass");
    assert_eq!(processed, 1);
    assert_eq!(fail_stub.hits(), 1);
    let row: Value = sqlx::query_scalar(
        "SELECT to_jsonb(q) FROM inference_quality_sample q WHERE q.request_sha256 = $1",
    )
    .bind(&sha_err)
    .fetch_one(&db.pool)
    .await
    .expect("read failed sample");
    assert_eq!(row["judge_model"], "judge-model");
    assert_eq!(row["judge_rubric_version"], JUDGE_RUBRIC_VERSION);
    assert_eq!(row["judge_score"], Value::Null);
    assert_eq!(row["judge_error"], "http_500");
    assert_eq!(row["judge_attempts"], 1);
    assert_eq!(
        quality::pending_judge_samples(&db.pool, 10)
            .await
            .expect("pending after first judge error")
            .len(),
        1,
        "a judge error remains pending for its bounded retry"
    );
    for _ in 0..2 {
        let processed = run_judge_once(&db.pool, &fail_judge, &fail_config, "test-holder")
            .await
            .expect("judge retry pass");
        assert_eq!(processed, 1);
    }
    assert_eq!(fail_stub.hits(), 3);
    let row: Value = sqlx::query_scalar(
        "SELECT to_jsonb(q) FROM inference_quality_sample q WHERE q.request_sha256 = $1",
    )
    .bind(&sha_err)
    .fetch_one(&db.pool)
    .await
    .expect("read exhausted sample");
    assert_eq!(row["judge_attempts"], 3);
    assert_eq!(row["judge_score"], Value::Null);
    assert_eq!(row["judge_error"], "http_500");
    assert!(
        quality::pending_judge_samples(&db.pool, 10)
            .await
            .expect("pending after exhausted retries")
            .is_empty()
    );

    let body = scrape_metrics().await;
    assert!(
        metric_value(
            &body,
            "inference_router_laya_judge_total",
            &[("outcome", "ok")],
        ) >= 1.0,
        "the judge ok metric is missing:\n{body}"
    );
    assert!(
        metric_value(
            &body,
            "inference_router_laya_judge_total",
            &[("outcome", "error")],
        ) >= 1.0,
        "the judge error metric is missing:\n{body}"
    );
}

// ── LAYAB-5.1: retention task ────────────────────────────────────────────────────────────────

/// @verify=LAYAB-5.1
#[tokio::test]
async fn retention_task_purges_expired_rows_and_emits_counter() {
    let _ = metrics::router();
    let db = migrated().await;
    let config = test_config(&[
        ("INFERENCE_ROUTER_LAYA_RETENTION_DAYS", "90"),
        ("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60"),
    ]);

    let old_shadow_sha = sha('a');
    let new_shadow_sha = sha('b');
    let old_quality_sha = sha('c');
    let new_quality_sha = sha('d');
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeShort,
            &old_shadow_sha,
            0.9,
            0.9,
            0.8,
        ),
    )
    .await
    .expect("old shadow row");
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeShort,
            &new_shadow_sha,
            0.9,
            0.9,
            0.8,
        ),
    )
    .await
    .expect("new shadow row");
    sqlx::query(
        "UPDATE inference_laya_shadow SET created_at = now() - interval '100 days'
          WHERE request_sha256 = $1",
    )
    .bind(&old_shadow_sha)
    .execute(&db.pool)
    .await
    .expect("age old shadow row");
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        &old_quality_sha,
        "old answer",
    )
    .await;
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        &new_quality_sha,
        "new answer",
    )
    .await;
    sqlx::query(
        "UPDATE inference_quality_sample SET created_at = now() - interval '100 days'
          WHERE request_sha256 = $1",
    )
    .bind(&old_quality_sha)
    .execute(&db.pool)
    .await
    .expect("age old quality row");
    let policy = LayaPolicy::shadow_default(tenant(), TrafficClass::ToolFreeShort);
    store_policy(&db.pool, &policy)
        .await
        .expect("policy and history");
    sqlx::query(
        "UPDATE inference_laya_policy_history SET recorded_at = now() - interval '200 days'
          WHERE tenant_id = $1",
    )
    .bind(tenant())
    .execute(&db.pool)
    .await
    .expect("age policy history");

    // A held lease makes the retention pass a no-op.
    assert!(
        acquire_lease(&db.pool, "retention", "other-holder", 60)
            .await
            .expect("acquire lease")
            .is_some()
    );
    let held = run_retention_once(&db.pool, &config, "test-holder")
        .await
        .expect("retention under held lease");
    assert_eq!(held, (0, 0));
    sqlx::query(
        "UPDATE inference_laya_lease SET expires_at = now() - interval '1 second'
          WHERE worker = 'retention'",
    )
    .execute(&db.pool)
    .await
    .expect("expire lease");

    let before = scrape_metrics().await;
    let before_shadow = metric_value(
        &before,
        "inference_router_laya_purged_rows_total",
        &[("table", "shadow")],
    );
    let before_quality = metric_value(
        &before,
        "inference_router_laya_purged_rows_total",
        &[("table", "quality")],
    );
    let (shadow_deleted, quality_deleted) = run_retention_once(&db.pool, &config, "test-holder")
        .await
        .expect("retention pass");
    assert_eq!((shadow_deleted, quality_deleted), (1, 1));

    let shadow_left: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_shadow")
        .fetch_one(&db.pool)
        .await
        .expect("shadow count");
    assert_eq!(shadow_left, 1, "the newer shadow row stays");
    let remaining_shadow: Vec<String> =
        sqlx::query_scalar("SELECT request_sha256::text FROM inference_laya_shadow")
            .fetch_all(&db.pool)
            .await
            .expect("remaining shadow rows");
    assert_eq!(remaining_shadow, vec![new_shadow_sha]);
    let quality_left: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_quality_sample")
        .fetch_one(&db.pool)
        .await
        .expect("quality count");
    assert_eq!(quality_left, 1, "the newer quality row stays");
    let remaining_quality: Vec<String> =
        sqlx::query_scalar("SELECT request_sha256::text FROM inference_quality_sample")
            .fetch_all(&db.pool)
            .await
            .expect("remaining quality rows");
    assert_eq!(remaining_quality, vec![new_quality_sha]);
    let history_left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM inference_laya_policy_history")
            .fetch_one(&db.pool)
            .await
            .expect("history count");
    assert_eq!(history_left, 1, "policy history is never purged");

    let after = scrape_metrics().await;
    let after_shadow = metric_value(
        &after,
        "inference_router_laya_purged_rows_total",
        &[("table", "shadow")],
    );
    let after_quality = metric_value(
        &after,
        "inference_router_laya_purged_rows_total",
        &[("table", "quality")],
    );
    assert!(
        (after_shadow - before_shadow - 1.0).abs() < 1e-9,
        "the shadow purge counter must increase by the deleted count:\n{after}"
    );
    assert!(
        (after_quality - before_quality - 1.0).abs() < 1e-9,
        "the quality purge counter must increase by the deleted count:\n{after}"
    );
}

// ── LAYAB-6.1: per-class guards ──────────────────────────────────────────────────────────────

/// @verify=LAYAB-6.1
#[tokio::test]
async fn per_class_guards_exclude_outliers_and_keep_normal_route() {
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    policy.max_prompt_tokens = Some(20);
    policy.max_completion_tokens = Some(16);
    policy.max_laya_latency_ms = Some(200);
    store_policy(&db.pool, &policy)
        .await
        .expect("store guarded policy");
    let guards: (Option<i64>, Option<i64>, Option<i64>) = sqlx::query_as(
        "SELECT max_prompt_tokens, max_completion_tokens, max_laya_latency_ms
           FROM inference_laya_policy_history
          WHERE tenant_id = $1 AND traffic_class = $2 AND version = $3",
    )
    .bind(tenant())
    .bind("tool_free_short")
    .bind(policy.version)
    .fetch_one(&db.pool)
    .await
    .expect("history guards");
    assert_eq!(guards, (Some(20), Some(16), Some(200)));
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);

    let fast = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let fast_url = format!("http://{}", fast.address);
    let fast_state = state_for(
        gate_config(&fast_url, "1500", &[]),
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );

    // Prompt guard: the request's prompt exceeds max_prompt_tokens and never calls Laya.
    let prompt_body = chat_body(&"x".repeat(200), Some(8));
    let prompt_sha = sha_for(&prompt_body);
    let (status, response) = post_completion(fast_state.clone(), &prompt_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 0);
    assert_eq!(fast.hits(), 0, "the prompt guard runs before any Laya call");
    assert_eq!(quality_sample_count(&db.pool, &prompt_sha).await, 0);

    // Completion guard: a missing max_tokens is refused as max_tokens_missing.
    let missing_body = chat_body("missing limit", None);
    let missing_sha = sha_for(&missing_body);
    let (status, response) = post_completion(fast_state.clone(), &missing_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(normal.hits(), 2);
    assert_eq!(small.hits(), 0);
    assert_eq!(fast.hits(), 0);
    assert_eq!(quality_sample_count(&db.pool, &missing_sha).await, 0);

    // Completion guard: an oversized max_tokens is refused as max_tokens_too_large.
    let large_body = chat_body("too many tokens", Some(64));
    let large_sha = sha_for(&large_body);
    let (status, response) = post_completion(fast_state.clone(), &large_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(normal.hits(), 3);
    assert_eq!(small.hits(), 0);
    assert_eq!(fast.hits(), 0);
    assert_eq!(quality_sample_count(&db.pool, &large_sha).await, 0);

    // Within every guard: the gate evaluates normally and routes small.
    let within_body = chat_body("within the guards", Some(8));
    let within_sha = sha_for(&within_body);
    let (status, response) = post_completion(fast_state, &within_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "pgx-local");
    assert_eq!(normal.hits(), 3);
    assert_eq!(small.hits(), 1);
    assert_eq!(fast.hits(), 1);
    let sample = wait_quality_sample_for(&db.pool, &within_sha).await;
    assert_eq!(
        sample["outcome_flags"]["laya_reason"],
        "both_agree_above_threshold"
    );
    assert_eq!(sample["outcome_flags"]["laya_decision"], "route_small");

    // Latency guard: a slow Laya answer above max_laya_latency_ms keeps the normal route.
    let slow = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 600,
    })
    .await;
    let slow_url = format!("http://{}", slow.address);
    let slow_state = state_for(
        gate_config(&slow_url, "1500", &[]),
        &db.pool,
        normal.address,
        small.address,
        cache,
    );
    let slow_body = chat_body("latency probe", Some(8));
    let slow_sha = sha_for(&slow_body);
    let (status, response) = post_completion(slow_state, &slow_body).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(slow.hits(), 1);
    assert_eq!(normal.hits(), 4);
    assert_eq!(small.hits(), 1);
    assert_eq!(quality_sample_count(&db.pool, &slow_sha).await, 0);
}

/// @verify=LAYAA-R1.1
#[test]
fn tool_bearing_requests_use_the_tool_rubric_and_version() {
    use conveyor_inference_router::laya::{
        CORROBORATING_QUESTION_ID, SMALL_SAFE_QUESTION_ID, TOOL_RUBRIC_VERSION, parse_answer,
        request_body, request_body_for, rubric_version,
    };

    let plain = request_body("jev-latest", "rewrite this sentence");
    let tool = request_body_for("jev-latest", "look up order 42", TrafficClass::ToolBearing);
    let plain_small = plain["questions"][SMALL_SAFE_QUESTION_ID]["instructions"]
        .as_str()
        .unwrap_or_default();
    let tool_small = tool["questions"][SMALL_SAFE_QUESTION_ID]["instructions"]
        .as_str()
        .unwrap_or_default();
    let plain_corr = plain["questions"][CORROBORATING_QUESTION_ID]["instructions"]
        .as_str()
        .unwrap_or_default();
    let tool_corr = tool["questions"][CORROBORATING_QUESTION_ID]["instructions"]
        .as_str()
        .unwrap_or_default();
    assert_ne!(tool_small, plain_small);
    assert_ne!(tool_corr, plain_corr);
    assert!(tool_small.to_lowercase().contains("declared tools"));
    assert!(
        tool["questions"][SMALL_SAFE_QUESTION_ID]["criteria"]["small"]
            .as_str()
            .unwrap_or_default()
            .contains("declared tools")
    );
    // Same question ids and choice keys keep the stored columns and gate unchanged.
    assert!(tool["questions"][SMALL_SAFE_QUESTION_ID]["criteria"]["not_small"].is_string());
    assert!(
        tool["questions"][CORROBORATING_QUESTION_ID]["criteria"]["needs_external_or_tools"]
            .is_string()
    );

    assert_eq!(
        rubric_version(TrafficClass::ToolBearing),
        TOOL_RUBRIC_VERSION
    );
    assert_eq!(rubric_version(TrafficClass::ToolFreeShort), RUBRIC_VERSION);
    assert_eq!(rubric_version(TrafficClass::ToolFreeLong), RUBRIC_VERSION);

    let answer = json!({
        "answers": {
            SMALL_SAFE_QUESTION_ID: {"type": "choice", "probabilities": {"small": 0.82, "not_small": 0.18}},
            CORROBORATING_QUESTION_ID: {"type": "choice", "probabilities": {"no_external_or_tools": 0.77, "needs_external_or_tools": 0.23}}
        },
        "model": "laya-english-0.6.0"
    });
    let parsed = parse_answer(&answer).expect("tool answer parses");
    assert!(parsed.agrees_small());

    // The state renders the declared tool count and names only (never descriptions or params).
    let tool_request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "local-llm",
        "messages": [{"role": "user", "content": "look up order 42"}],
        "tools": [{
            "type": "function",
            "function": {
                "name": "lookup_order",
                "description": "Fetch one order by id",
                "parameters": {"type": "object", "properties": {"id": {"type": "string"}}}
            }
        }]
    }))
    .expect("tool request");
    assert_eq!(
        conveyor_inference_router::laya::traffic_class(&tool_request, 512),
        TrafficClass::ToolBearing
    );
    let state = conveyor_inference_router::laya::build_state(&tool_request, 4096, 1024)
        .expect("tool state");
    assert!(state.text.contains("tools=1: lookup_order"));
    assert!(!state.text.contains("Fetch one order by id"));
    assert!(!state.text.contains("parameters="));
    assert!(!state.truncated, "omitting schema params is not truncation");
}

/// @verify=LAYAA-R2.1
#[test]
fn state_budget_keeps_4096_tokens_and_reports_truncation() {
    use conveyor_inference_router::laya::build_state;

    let config = test_config(&[]);
    assert_eq!(config.laya_max_state_chars, 6144);
    assert_eq!(config.laya_max_state_tokens, 1536);

    let inside = chat_body(&"x".repeat(2_000), None);
    let inside_state = build_state(
        &request_for(&inside),
        config.laya_max_state_chars,
        config.laya_max_state_tokens,
    )
    .expect("inside state");
    assert!(!inside_state.truncated);
    assert_eq!(inside_state.dropped_tokens, 0);
    assert_eq!(inside_state.tokens, 500);

    let over = chat_body(&"y".repeat(24_000), None);
    let over_state = build_state(
        &request_for(&over),
        config.laya_max_state_chars,
        config.laya_max_state_tokens,
    )
    .expect("over state");
    assert!(over_state.truncated);
    assert!(over_state.dropped_tokens > 0);
    assert!(over_state.chars <= 6144);
    assert_eq!(
        over_state.chars, 4608,
        "largest user message cap (tool-free long) under the raised state budget"
    );
}

// ── Laya all-tenant go-live acceptance (conveyor#3234) ───────────────────────────────────────

#[derive(Clone)]
struct SlowProviderState {
    hits: Arc<AtomicUsize>,
    delay: Duration,
}

struct SlowProvider {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
}

async fn start_slow_provider(delay: Duration) -> SlowProvider {
    async fn handler(State(state): State<SlowProviderState>, Json(_body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(state.delay).await;
        Json(json!({
            "id": "chatcmpl-slow",
            "model": "judge-model",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": "{\"score\": 0.9}"},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
        }))
        .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(SlowProviderState {
            hits: Arc::clone(&hits),
            delay,
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind slow provider");
    let address = listener.local_addr().expect("slow address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("slow serves") });
    SlowProvider { address, hits }
}

async fn start_tool_call_provider() -> ProviderStub {
    async fn handler(State(state): State<ProviderStubState>, Json(body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if let Some(model) = body.get("model").and_then(Value::as_str) {
            state.seen.lock().expect("seen").push(model.to_owned());
        }
        Json(json!({
            "id": "chatcmpl-tool",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{
                "index": 0,
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "lookup_order", "arguments": "{\"id\":42}"}
                    }]
                },
                "finish_reason": "tool_calls"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(ProviderStubState {
            hits: Arc::clone(&hits),
            seen: Arc::clone(&seen),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind tool-call provider");
    let address = listener.local_addr().expect("tool provider address");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("tool provider serves")
    });
    ProviderStub {
        address,
        hits,
        seen,
    }
}

async fn start_failing_provider() -> ProviderStub {
    async fn handler(State(state): State<ProviderStubState>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"detail": "provider down"})),
        )
            .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(ProviderStubState {
            hits: Arc::clone(&hits),
            seen: Arc::clone(&seen),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind failing provider");
    let address = listener.local_addr().expect("failing provider address");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("failing provider serves")
    });
    ProviderStub {
        address,
        hits,
        seen,
    }
}

async fn start_blank_provider() -> ProviderStub {
    async fn handler(State(state): State<ProviderStubState>, Json(body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if let Some(model) = body.get("model").and_then(Value::as_str) {
            state.seen.lock().expect("seen").push(model.to_owned());
        }
        Json(json!({
            "id": "chatcmpl-blank",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": ""},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 0, "total_tokens": 7}
        }))
        .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(ProviderStubState {
            hits: Arc::clone(&hits),
            seen: Arc::clone(&seen),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind blank provider");
    let address = listener.local_addr().expect("blank provider address");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("blank provider serves")
    });
    ProviderStub {
        address,
        hits,
        seen,
    }
}

async fn start_tool_call_stream_provider() -> ProviderStub {
    async fn handler(State(state): State<ProviderStubState>, Json(_body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        let first = json!({
            "id": "chatcmpl-tool-stream",
            "object": "chat.completion.chunk",
            "created": 0,
            "model": "stub-model",
            "choices": [{
                "index": 0,
                "delta": {
                    "role": "assistant",
                    "tool_calls": [{
                        "index": 0,
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "lookup_order", "arguments": "{\"id\":42}"}
                    }]
                },
                "finish_reason": null
            }]
        });
        let last = json!({
            "id": "chatcmpl-tool-stream",
            "object": "chat.completion.chunk",
            "created": 0,
            "model": "stub-model",
            "choices": [{
                "index": 0,
                "delta": {},
                "finish_reason": "tool_calls"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        });
        let stream = format!("data: {first}\n\ndata: {last}\n\ndata: [DONE]\n\n");
        Response::builder()
            .status(200)
            .header("content-type", "text/event-stream")
            .body(axum::body::Body::from(stream))
            .expect("SSE response")
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(ProviderStubState {
            hits: Arc::clone(&hits),
            seen: Arc::clone(&seen),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind tool-call stream provider");
    let address = listener.local_addr().expect("tool-call stream address");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("tool-call stream provider serves")
    });
    ProviderStub {
        address,
        hits,
        seen,
    }
}

/// @verify=layagolive.judge
#[tokio::test]
async fn judge_v2_uses_question_excerpt_and_bounded_retries() {
    let _ = metrics::router();
    let db = migrated().await;
    let stub = start_judge(JudgeBehavior::ProseScore).await;
    let config = judge_config(stub.address, "judge-model");
    let judge = JudgeClient::from_config(&config);
    assert_eq!(JUDGE_RUBRIC_VERSION, "laya_response_v3");

    let mut sample = QualitySample::new(
        tenant(),
        TrafficClass::ToolFreeShort,
        "1000000000000000000000000000000000000000000000000000000000000001".to_owned(),
        QualityArm::Candidate,
    );
    let judge_request = request_for(&chat_body("What is the capital of France?", Some(8)));
    let excerpt = quality::request_excerpt(&judge_request).expect("request excerpt");
    assert!(excerpt.starts_with("QUESTION:\n"));
    sample.request_excerpt = Some(excerpt);
    sample.response_text = Some("tool_calls: lookup_order({\"id\":42})".to_owned());
    let id = quality::insert_quality_sample(&db.pool, &sample)
        .await
        .expect("insert pending sample");
    let processed = run_judge_once(&db.pool, &judge, &config, "test-holder")
        .await
        .expect("judge pass");
    assert_eq!(processed, 1);
    let seen = stub.seen();
    assert_eq!(seen.len(), 1);
    let body = &seen[0]["body"];
    let system = body["messages"][0]["content"]
        .as_str()
        .expect("system prompt");
    assert!(
        system.contains("0.25"),
        "rubric bands must be explicit: {system}"
    );
    assert!(
        system.contains("strict JSON"),
        "rubric must request strict JSON: {system}"
    );
    let user = body["messages"][1]["content"]
        .as_str()
        .expect("user prompt");
    assert!(
        user.contains("QUESTION:\nWhat is the capital of France?"),
        "{user}"
    );
    assert_eq!(
        user.matches("QUESTION:").count(),
        1,
        "the judge prompt must carry exactly one QUESTION prefix: {user}"
    );
    assert!(user.contains("ANSWER:\ntool_calls: lookup_order"), "{user}");
    assert_eq!(body["temperature"], json!(0));
    assert_eq!(body["max_tokens"], json!(256));
    assert_eq!(body["reasoning_effort"], json!("none"));
    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(q) FROM inference_quality_sample q WHERE id = $1")
            .bind(id)
            .fetch_one(&db.pool)
            .await
            .expect("read scored sample");
    assert_eq!(row["judge_rubric_version"], "laya_response_v3");
    assert_eq!(row["judge_error"], Value::Null);
    assert!((row["judge_score"].as_f64().expect("score") - 0.75).abs() < 1e-9);
    assert_eq!(row["judge_attempts"], 1);

    // Invalid prose records a judge error, never a fake zero score.
    let invalid = start_judge(JudgeBehavior::Invalid).await;
    let invalid_config = judge_config(invalid.address, "judge-model");
    let invalid_judge = JudgeClient::from_config(&invalid_config);
    let mut bad_sample = QualitySample::new(
        tenant(),
        TrafficClass::ToolFreeShort,
        "1000000000000000000000000000000000000000000000000000000000000002".to_owned(),
        QualityArm::Candidate,
    );
    bad_sample.request_excerpt = Some("QUESTION:\nUnanswerable".to_owned());
    bad_sample.response_text = Some("an answer".to_owned());
    let bad_id = quality::insert_quality_sample(&db.pool, &bad_sample)
        .await
        .expect("insert invalid sample");
    let processed = run_judge_once(&db.pool, &invalid_judge, &invalid_config, "test-holder")
        .await
        .expect("invalid judge pass");
    assert_eq!(processed, 1);
    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(q) FROM inference_quality_sample q WHERE id = $1")
            .bind(bad_id)
            .fetch_one(&db.pool)
            .await
            .expect("read invalid sample");
    assert_eq!(row["judge_score"], Value::Null);
    assert_eq!(row["judge_error"], "invalid_body");
    assert_eq!(row["judge_attempts"], 1);
    // Retire the invalid row from pending so the retry section isolates its own sample.
    sqlx::query("UPDATE inference_quality_sample SET judge_attempts = 3 WHERE id = $1")
        .bind(bad_id)
        .execute(&db.pool)
        .await
        .expect("retire invalid row");

    // Failures retry at most three times (judge_attempts <= 3) and metrics count only hits.
    let fail_stub = start_judge(JudgeBehavior::Fail).await;
    let fail_config = judge_config(fail_stub.address, "judge-model");
    let fail_judge = JudgeClient::from_config(&fail_config);
    let mut retry_sample = QualitySample::new(
        tenant(),
        TrafficClass::ToolFreeShort,
        "1000000000000000000000000000000000000000000000000000000000000003".to_owned(),
        QualityArm::Candidate,
    );
    retry_sample.request_excerpt = Some("QUESTION:\nRetry".to_owned());
    retry_sample.response_text = Some("retry answer".to_owned());
    let retry_id = quality::insert_quality_sample(&db.pool, &retry_sample)
        .await
        .expect("insert retry sample");
    for _ in 0..3 {
        let processed = run_judge_once(&db.pool, &fail_judge, &fail_config, "test-holder")
            .await
            .expect("judge retry pass");
        assert_eq!(processed, 1);
    }
    let row: Value =
        sqlx::query_scalar("SELECT to_jsonb(q) FROM inference_quality_sample q WHERE id = $1")
            .bind(retry_id)
            .fetch_one(&db.pool)
            .await
            .expect("read retry sample");
    assert_eq!(row["judge_attempts"], 3);
    assert_eq!(row["judge_score"], Value::Null);
    assert_eq!(row["judge_error"], "http_500");
    assert!(
        quality::pending_judge_samples(&db.pool, 10)
            .await
            .expect("pending after retries")
            .is_empty()
    );
    let ok_before = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_judge_total",
        &[("outcome", "ok")],
    );
    let hit =
        quality::record_judge_result(&db.pool, id, "judge-model", "laya_response_v2", Ok(0.8))
            .await
            .expect("stale write");
    assert!(!hit, "a scored row loses the conditional update");
    let ok_after = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_judge_total",
        &[("outcome", "ok")],
    );
    assert!(
        (ok_after - ok_before).abs() < 1e-9,
        "a skipped conditional update must not count a judge metric"
    );
}

/// @verify=layagolive.quality
#[tokio::test]
async fn quality_floor_uses_disjoint_bucket_samples_and_min_n() {
    let _ = metrics::router();
    let db = migrated().await;
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let cache = Arc::new(LayaPolicyCache::new());

    let shadow_sha = format!(
        "{:04x}{:04x}{:04x}{:04x}{:048x}",
        0x000a, 0, 0x0050, 0x0060, 0u64
    );
    assert_eq!(
        conveyor_inference_router::laya::sampling_bucket(&shadow_sha),
        10
    );
    assert_eq!(quality::holdout_bucket(&shadow_sha), 80);
    assert!(!conveyor_inference_router::laya_gate::quality_selected(
        &shadow_sha,
        5
    ));

    let mut seeded = enforce_policy(tenant(), TrafficClass::ToolFreeLong);
    seeded.version = 5;
    store_policy(&db.pool, &seeded)
        .await
        .expect("store seeded policy");
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeLong,
            &shadow_sha,
            0.9,
            0.9,
            0.8,
        ),
    )
    .await
    .expect("shadow row");

    let candidate_sha = |index: u64| {
        format!(
            "{:04x}{:04x}{:04x}{:04x}{:048x}",
            0x0014, 0, 0x0040, 0x0003, index
        )
    };
    let control_sha = |index: u64| {
        format!(
            "{:04x}{:04x}{:04x}{:04x}{:048x}",
            0x0015, 0, 0x0041, 0x0004, index
        )
    };
    assert!(conveyor_inference_router::laya_gate::quality_selected(
        &candidate_sha(0),
        5
    ));
    assert_ne!(shadow_sha, candidate_sha(0));
    assert_ne!(shadow_sha, control_sha(0));

    for index in 0..20u64 {
        judged_sample_arm(
            &db.pool,
            tenant(),
            TrafficClass::ToolFreeLong,
            &candidate_sha(index),
            QualityArm::Candidate,
            0.2,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            tenant(),
            TrafficClass::ToolFreeLong,
            &control_sha(index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("floor updater pass");
    assert_eq!(stored, 1, "a 20-sample breach backs off one version");
    let backed_off = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeLong)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(backed_off.version, 6);
    assert_eq!(backed_off.mode, PolicyMode::Shadow);
    assert!(!backed_off.enabled);
    assert_eq!(backed_off.evidence["backoff"], json!(true));
    assert_eq!(backed_off.evidence["reason"], "quality_floor_breach");
    assert_eq!(backed_off.evidence["candidate_samples"], 20);
    assert_eq!(backed_off.evidence["control_samples"], 20);
    assert!((backed_off.evidence["candidate_avg"].as_f64().unwrap() - 0.2).abs() < 1e-9);
    assert!((backed_off.evidence["control_avg"].as_f64().unwrap() - 0.9).abs() < 1e-9);
    assert_eq!(
        cache
            .get(tenant(), TrafficClass::ToolFreeLong)
            .expect("cached policy"),
        backed_off
    );

    // Fewer than 20 judged candidate samples never trigger a floor breach (no 1-sample knee-jerk).
    let mut second = enforce_policy(tenant_b(), TrafficClass::ToolFreeLong);
    second.version = 1;
    store_policy(&db.pool, &second)
        .await
        .expect("store tenant B policy");
    let shadow_b = format!(
        "{:04x}{:04x}{:04x}{:04x}{:048x}",
        0x000b, 0, 0x0051, 0x0061, 0u64
    );
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant_b(),
            TrafficClass::ToolFreeLong,
            &shadow_b,
            0.9,
            0.9,
            0.8,
        ),
    )
    .await
    .expect("tenant B shadow row");
    for index in 0..19u64 {
        judged_sample_arm(
            &db.pool,
            tenant_b(),
            TrafficClass::ToolFreeLong,
            &format!(
                "{:04x}{:04x}{:04x}{:04x}{:048x}",
                0x0024, 0, 0x0042, 0x0003, index
            ),
            QualityArm::Candidate,
            0.1,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            tenant_b(),
            TrafficClass::ToolFreeLong,
            &format!(
                "{:04x}{:04x}{:04x}{:04x}{:048x}",
                0x0025, 0, 0x0043, 0x0004, index
            ),
            QualityArm::Control,
            0.95,
        )
        .await;
    }
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("insufficient-sample updater pass");
    assert_eq!(
        stored, 0,
        "19 judged candidate samples must neither breach nor rewrite tenant B; tenant A off is untouched"
    );
    let maintained = load_policy(&db.pool, tenant_b(), TrafficClass::ToolFreeLong)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(
        maintained, second,
        "insufficient samples preserve the seeded policy unchanged"
    );
    assert_eq!(maintained.version, 1);
    assert_eq!(maintained.mode, PolicyMode::Enforce);
    assert!(maintained.enabled);
    assert_eq!(maintained.small_safe_min_probability, 0.7);
    assert_eq!(maintained.corroborating_min_probability, 0.7);
    assert_eq!(maintained.min_margin, 0.1);
    let tenant_a = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeLong)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(
        tenant_a.version, 6,
        "the returned shadow policy is not churned"
    );
    assert_eq!(tenant_a.mode, PolicyMode::Shadow);
}

/// @verify=layagolive.arms
#[tokio::test]
async fn quality_arms_require_route_small_on_small_provider() {
    let _ = metrics::router();
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_tool_call_provider().await;
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    policy.holdout_percent = 2.0;
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy.clone()]);
    let laya = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let laya_url = format!("http://{}", laya.address);
    let state = state_for(
        gate_config(&laya_url, "2000", &[]),
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );

    // Holdout stays control.
    let holdout_body = chat_body(&prompt_with_holdout(true, 2.0), Some(8));
    let holdout_sha = sha_for(&holdout_body);
    let (status, response) = post_completion(state.clone(), &holdout_body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let control = wait_quality_sample_for(&db.pool, &holdout_sha).await;
    assert_eq!(control["arm"], "control");
    assert_eq!(control["provider"], "stub-openai");
    assert_eq!(control["outcome_flags"]["has_tool_calls"], json!(false));
    assert_eq!(control["outcome_flags"]["finish_reason"], "stop");
    assert!(control["request_excerpt"].is_string());

    // route_small served by the small provider is candidate; a tool-call-only answer is summarized.
    let candidate_body = chat_body(&prompt_with_holdout(false, 2.0), Some(8));
    let candidate_sha = sha_for(&candidate_body);
    let (status, response) = post_completion(state, &candidate_body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "pgx-local");
    let candidate = wait_quality_sample_for(&db.pool, &candidate_sha).await;
    assert_eq!(candidate["arm"], "candidate");
    assert_eq!(candidate["provider"], "pgx-local");
    let text = candidate["response_text"]
        .as_str()
        .expect("tool-call summary");
    assert!(text.contains("tool_calls: lookup_order("), "{text}");
    assert_eq!(candidate["outcome_flags"]["has_tool_calls"], json!(true));
    assert_eq!(candidate["outcome_flags"]["finish_reason"], "tool_calls");
    assert!(
        candidate["request_excerpt"]
            .as_str()
            .is_some_and(|excerpt| excerpt.starts_with("QUESTION:"))
    );

    // stay_normal creates no quality sample.
    let disagree = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: false,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let disagree_state = state_for(
        gate_config(&format!("http://{}", disagree.address), "2000", &[]),
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );
    let stay_body = chat_body(&prompt_not_in_holdout("stay normal probe"), Some(8));
    let stay_sha = sha_for(&stay_body);
    let (status, response) = post_completion(disagree_state, &stay_body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(quality_sample_count(&db.pool, &stay_sha).await, 0);

    // route_small whose small provider fails falls back to the base provider: control, provider recorded.
    let failing_small = start_failing_provider().await;
    let good_laya = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 10,
    })
    .await;
    let fallback_state = state_for(
        gate_config(&format!("http://{}", good_laya.address), "2000", &[]),
        &db.pool,
        normal.address,
        failing_small.address,
        cache,
    );
    let fallback_body = chat_body(&prompt_not_in_holdout("fallback probe"), Some(8));
    let fallback_sha = sha_for(&fallback_body);
    let (status, response) = post_completion(fallback_state, &fallback_body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "stub-openai");
    let fallback = wait_quality_sample_for(&db.pool, &fallback_sha).await;
    assert_eq!(fallback["arm"], "control");
    assert_eq!(fallback["provider"], "stub-openai");
    assert_eq!(fallback["outcome_flags"]["laya_decision"], "route_small");
}

/// @verify=layagolive.arms
#[tokio::test]
async fn quality_arms_reject_blank_small_and_attribute_only_served_outcomes() {
    let _ = metrics::router();
    let db = migrated().await;
    let laya = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 0,
    })
    .await;
    let laya_url = format!("http://{}", laya.address);
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    policy.holdout_percent = 0.0;
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    let config = gate_config(&laya_url, "2000", &[]);

    // Blank small 200 + failed base 503: nothing served, so no quality sample may be written
    // (previously the failure=None blank attempt was attributed as a small-provider candidate).
    let blank_small = start_blank_provider().await;
    let failing_base = start_failing_provider().await;
    let blank_failed_state = state_for(
        config.clone(),
        &db.pool,
        failing_base.address,
        blank_small.address,
        Arc::clone(&cache),
    );
    let blank_failed_body = chat_body("blank small failed base probe", Some(8));
    let blank_failed_sha = sha_for(&blank_failed_body);
    let (status, response) = post_completion(blank_failed_state, &blank_failed_body).await;
    assert_ne!(status, StatusCode::OK, "nothing served: {response}");
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(
        quality_sample_count(&db.pool, &blank_failed_sha).await,
        0,
        "a blank small attempt plus failed base must produce no sample"
    );

    // Blank small 200 + successful base: base served, so the sample is control on the base provider.
    let normal = start_provider().await;
    let blank_small_two = start_blank_provider().await;
    let blank_base_ok_state = state_for(
        config.clone(),
        &db.pool,
        normal.address,
        blank_small_two.address,
        Arc::clone(&cache),
    );
    let blank_base_ok_body = chat_body("blank small base ok probe", Some(8));
    let blank_base_ok_sha = sha_for(&blank_base_ok_body);
    let (status, response) = post_completion(blank_base_ok_state, &blank_base_ok_body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(response["served_provider"], "stub-openai");
    let control = wait_quality_sample_for(&db.pool, &blank_base_ok_sha).await;
    assert_eq!(control["arm"], "control");
    assert_eq!(control["provider"], "stub-openai");
    assert_eq!(control["response_text"], "stub completion");
    assert_eq!(control["outcome_flags"]["laya_decision"], "route_small");

    // Small provider succeeds with a tool-call-only answer: candidate, tool summary, has_tool_calls.
    let tool_small = start_tool_call_provider().await;
    let tool_state = state_for(config, &db.pool, normal.address, tool_small.address, cache);
    let tool_body = chat_body("tool call candidate probe", Some(8));
    let tool_sha = sha_for(&tool_body);
    let (status, response) = post_completion(tool_state, &tool_body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let candidate = wait_quality_sample_for(&db.pool, &tool_sha).await;
    assert_eq!(candidate["arm"], "candidate");
    assert_eq!(candidate["provider"], "pgx-local");
    assert!(
        candidate["response_text"]
            .as_str()
            .is_some_and(|text| text.contains("tool_calls: lookup_order("))
    );
    assert_eq!(candidate["outcome_flags"]["has_tool_calls"], json!(true));
}

/// @verify=layagolive.arms
#[tokio::test]
async fn streaming_quality_samples_capture_excerpt_downgrade_and_tool_calls() {
    let _ = metrics::router();
    let db = migrated().await;
    let laya = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 0,
    })
    .await;
    let laya_url = format!("http://{}", laya.address);
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    policy.holdout_percent = 0.0;
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    let config = gate_config(&laya_url, "2000", &[]);

    let streaming_body = |text: &str| {
        let mut body = chat_body(text, Some(8));
        body["stream"] = json!(true);
        body
    };

    // Small provider serves the stream: candidate arm, excerpt captured, tool-call-only summary.
    let normal = start_provider().await;
    let tool_small = start_tool_call_stream_provider().await;
    let tool_state = state_for(
        config.clone(),
        &db.pool,
        normal.address,
        tool_small.address,
        Arc::clone(&cache),
    );
    let tool_probe = "stream tool call probe";
    let tool_body = streaming_body(tool_probe);
    let tool_sha = sha_for(&tool_body);
    let (status, text) = post_stream_completion(tool_state, &tool_body).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(text.contains("data: [DONE]"), "{text}");
    let tool_sample = wait_quality_sample_for(&db.pool, &tool_sha).await;
    assert_eq!(tool_sample["arm"], "candidate");
    assert_eq!(tool_sample["provider"], "pgx-local");
    assert_eq!(tool_sample["outcome_flags"]["streamed"], json!(true));
    assert_eq!(tool_sample["outcome_flags"]["has_tool_calls"], json!(true));
    assert_eq!(tool_sample["outcome_flags"]["finish_reason"], "tool_calls");
    assert!(tool_sample["ttft_ms"].as_i64().is_some());
    assert!(
        tool_sample["response_text"]
            .as_str()
            .is_some_and(|text| text.contains("tool_calls: lookup_order(")),
        "{tool_sample}"
    );
    let excerpt = tool_sample["request_excerpt"]
        .as_str()
        .expect("request excerpt");
    assert!(excerpt.starts_with("QUESTION:\n"), "{excerpt}");
    assert!(excerpt.contains(tool_probe), "{excerpt}");

    // Small provider succeeds with normal text: candidate sample with content summary.
    let small_ok = start_provider().await;
    let ok_state = state_for(
        config.clone(),
        &db.pool,
        normal.address,
        small_ok.address,
        Arc::clone(&cache),
    );
    let ok_probe = "stream candidate text probe";
    let ok_body = streaming_body(ok_probe);
    let ok_sha = sha_for(&ok_body);
    let (status, text) = post_stream_completion(ok_state, &ok_body).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let candidate = wait_quality_sample_for(&db.pool, &ok_sha).await;
    assert_eq!(candidate["arm"], "candidate");
    assert_eq!(candidate["provider"], "pgx-local");
    assert_eq!(candidate["response_text"], "stub completion");
    assert_eq!(candidate["outcome_flags"]["has_tool_calls"], json!(false));
    assert!(
        candidate["request_excerpt"]
            .as_str()
            .is_some_and(|excerpt| excerpt.starts_with("QUESTION:") && excerpt.contains(ok_probe))
    );

    // Small provider fails before opening; base provider opens and serves: control arm on base.
    let failing_small = start_failing_provider().await;
    let normal_fallback = start_provider().await;
    let fallback_state = state_for(
        config.clone(),
        &db.pool,
        normal_fallback.address,
        failing_small.address,
        Arc::clone(&cache),
    );
    let fallback_body = streaming_body("stream fallback probe");
    let fallback_sha = sha_for(&fallback_body);
    let (status, text) = post_stream_completion(fallback_state, &fallback_body).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    let fallback = wait_quality_sample_for(&db.pool, &fallback_sha).await;
    assert_eq!(fallback["arm"], "control");
    assert_eq!(fallback["provider"], "stub-openai");
    assert_eq!(fallback["response_text"], "stub completion");
    assert_eq!(fallback["outcome_flags"]["laya_decision"], "route_small");
    assert!(
        fallback["request_excerpt"]
            .as_str()
            .is_some_and(|excerpt| excerpt.contains("stream fallback probe"))
    );

    // Unopened stream (small and base both fail): nothing served, so no quality sample is written.
    let failing_small_two = start_failing_provider().await;
    let failing_base = start_failing_provider().await;
    let unopened_state = state_for(
        config,
        &db.pool,
        failing_base.address,
        failing_small_two.address,
        cache,
    );
    let unopened_body = streaming_body("stream unopened probe");
    let unopened_sha = sha_for(&unopened_body);
    let (status, text) = post_stream_completion(unopened_state, &unopened_body).await;
    assert_ne!(status, StatusCode::OK, "{text}");
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(
        quality_sample_count(&db.pool, &unopened_sha).await,
        0,
        "an unopened stream has no served response and must not write a sample"
    );
}

/// @verify=layagolive.lifecycle
#[tokio::test]
async fn workers_cancel_and_release_leases() {
    let _ = metrics::router();
    let db = migrated().await;
    let slow_judge = start_slow_provider(Duration::from_secs(30)).await;
    let config = test_config(&[
        (
            "INFERENCE_ROUTER_LAYA_JUDGE_URL",
            &format!("http://{}/v1", slow_judge.address),
        ),
        ("INFERENCE_ROUTER_LAYA_JUDGE_MODEL", "judge-model"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_TIMEOUT_MS", "30000"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_MAX_CONCURRENCY", "1"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_BATCH_SIZE", "10"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_INTERVAL_SECONDS", "60"),
        ("INFERENCE_ROUTER_LAYA_UPDATER_INTERVAL_SECONDS", "60"),
        ("INFERENCE_ROUTER_LAYA_RETENTION_INTERVAL_SECONDS", "60"),
        ("INFERENCE_ROUTER_POLICY_EPOCH_POLL_SECONDS", "0.2"),
        ("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60"),
        ("INFERENCE_ROUTER_VLLM_LICENCE_TOKEN", "vllm-test-token"),
    ]);
    let id = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        "2000000000000000000000000000000000000000000000000000000000000001",
        "pending for shutdown",
    )
    .await;
    assert!(id > 0);
    let workers = spawn_laya_workers(db.pool.clone(), Arc::new(LayaPolicyCache::new()), config);
    let deadline = Instant::now() + Duration::from_secs(2);
    while slow_judge.hits.load(Ordering::SeqCst) == 0 {
        assert!(
            Instant::now() < deadline,
            "judge worker never started its request"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let clean = workers.shutdown(Duration::from_secs(2)).await;
    assert!(clean, "workers must stop within the bounded drain");
    let leases: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_laya_lease
          WHERE worker IN ('judge', 'policy_updater', 'retention')",
    )
    .fetch_one(&db.pool)
    .await
    .expect("lease count");
    assert_eq!(leases, 0, "every worker lease is released on shutdown");
    let hits_after = slow_judge.hits.load(Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        slow_judge.hits.load(Ordering::SeqCst),
        hits_after,
        "no judge call is dialled after shutdown"
    );
}

/// @verify=layagolive.lifecycle
#[tokio::test]
async fn slow_updater_and_retention_passes_cancel_and_release_leases() {
    let _ = metrics::router();
    let db = migrated().await;
    let worker_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(4)
        .connect(&db.url)
        .await
        .expect("worker pool");
    let lock_pool = sqlx::PgPool::connect(&db.url).await.expect("lock pool");

    // Phase 1: block the updater's snapshot read with an ACCESS EXCLUSIVE lock, so its pass is
    // in flight with the lease held when cancel arrives.
    let mut lock = lock_pool.begin().await.expect("policy lock tx");
    sqlx::query("LOCK TABLE inference_laya_policy IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("lock policy table");
    let updater_config = test_config(&[
        ("INFERENCE_ROUTER_LAYA_UPDATER_INTERVAL_SECONDS", "60"),
        ("INFERENCE_ROUTER_LAYA_RETENTION_INTERVAL_SECONDS", "60"),
        ("INFERENCE_ROUTER_POLICY_EPOCH_POLL_SECONDS", "5"),
        ("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60"),
    ]);
    let workers = spawn_laya_workers(
        worker_pool.clone(),
        Arc::new(LayaPolicyCache::new()),
        updater_config,
    );
    wait_leases(&db.pool, "policy_updater", true).await;
    let cancel = workers.cancel_handle();
    cancel.cancel();
    let started = Instant::now();
    let clean = tokio::time::timeout(
        Duration::from_secs(2),
        workers.shutdown(Duration::from_secs(2)),
    )
    .await
    .expect("updater shutdown bounded");
    assert!(clean, "the slow updater pass must cancel cooperatively");
    assert!(
        started.elapsed() < Duration::from_millis(1500),
        "cancel must end the blocked pass promptly: {:?}",
        started.elapsed()
    );
    let leases: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_lease")
        .fetch_one(&db.pool)
        .await
        .expect("lease count");
    assert_eq!(leases, 0, "updater lease must be released on cancel");
    lock.rollback().await.expect("release policy lock");

    // Phase 2: block the retention DELETE on both purge tables; cancel must stop the pass, release
    // the retention lease, and finish within the drain rather than aborting the task.
    let mut lock = lock_pool.begin().await.expect("retention lock tx");
    sqlx::query("LOCK TABLE inference_laya_shadow IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("lock shadow table");
    sqlx::query("LOCK TABLE inference_quality_sample IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("lock quality table");
    let retention_config = test_config(&[
        ("INFERENCE_ROUTER_LAYA_UPDATER_INTERVAL_SECONDS", "60"),
        ("INFERENCE_ROUTER_LAYA_RETENTION_INTERVAL_SECONDS", "60"),
        ("INFERENCE_ROUTER_POLICY_EPOCH_POLL_SECONDS", "5"),
        ("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60"),
    ]);
    let workers = spawn_laya_workers(
        worker_pool,
        Arc::new(LayaPolicyCache::new()),
        retention_config,
    );
    wait_leases(&db.pool, "retention", true).await;
    let cancel = workers.cancel_handle();
    cancel.cancel();
    let started = Instant::now();
    let clean = tokio::time::timeout(
        Duration::from_secs(2),
        workers.shutdown(Duration::from_secs(2)),
    )
    .await
    .expect("retention shutdown bounded");
    assert!(clean, "the slow retention pass must cancel cooperatively");
    assert!(
        started.elapsed() < Duration::from_millis(1500),
        "cancel must end the blocked retention pass promptly: {:?}",
        started.elapsed()
    );
    let leases: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_lease")
        .fetch_one(&db.pool)
        .await
        .expect("lease count");
    assert_eq!(leases, 0, "retention lease must be released on cancel");
    lock.rollback().await.expect("release retention locks");
}

/// @verify=layagolive.metrics
#[tokio::test]
async fn metrics_report_backlog_updater_and_shadow_modes() {
    let _ = metrics::router();
    let db = migrated().await;
    let pending_sha = "3000000000000000000000000000000000000000000000000000000000000001";
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        pending_sha,
        "pending metrics answer",
    )
    .await;
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        "3000000000000000000000000000000000000000000000000000000000000002",
        "second pending answer",
    )
    .await;
    sqlx::query(
        "UPDATE inference_quality_sample SET created_at = now() - interval '120 seconds'
          WHERE request_sha256 = $1",
    )
    .bind(pending_sha)
    .execute(&db.pool)
    .await
    .expect("age pending sample");
    let (pending, oldest) = quality::refresh_judge_metrics(&db.pool)
        .await
        .expect("refresh judge metrics");
    assert_eq!(pending, 2);
    assert!(oldest >= 100.0, "oldest pending seconds: {oldest}");
    let exposition = scrape_metrics().await;
    assert!(
        (metric_value(&exposition, "inference_router_laya_judge_backlog", &[],) - 2.0).abs() < 1e-9,
        "backlog gauge: {exposition}"
    );
    assert!(
        metric_value(
            &exposition,
            "inference_router_laya_judge_oldest_pending_seconds",
            &[],
        ) >= 100.0
    );

    // Updater freshness gauges move with a completed pass.
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let cache = Arc::new(LayaPolicyCache::new());
    let _ = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "metrics-holder")
        .await
        .expect("updater pass");
    let exposition = scrape_metrics().await;
    assert!(
        metric_value(
            &exposition,
            "inference_router_laya_updater_last_success_timestamp_seconds",
            &[],
        ) > 1_600_000_000.0,
        "updater last success timestamp: {exposition}"
    );
    assert!(
        metric_value(
            &exposition,
            "inference_router_laya_updater_runs_total",
            &[("outcome", "ok")],
        ) >= 1.0
    );

    // mode_off counts only under Laya Off, never under Enforce.
    let normal = start_provider().await;
    let small = start_provider().await;
    let request = request_for(&chat_body("mode probe", Some(8)));
    let off_state = state_for(
        test_config(&[]),
        &db.pool,
        normal.address,
        small.address,
        Arc::new(LayaPolicyCache::new()),
    );
    let enforce_state = state_for(
        gate_config("http://127.0.0.1:1", "1000", &[]),
        &db.pool,
        normal.address,
        small.address,
        Arc::new(LayaPolicyCache::new()),
    );
    let before = scrape_metrics().await;
    let before_mode_off = metric_value(
        &before,
        "inference_router_laya_shadow_total",
        &[("outcome", "mode_off")],
    );
    conveyor_inference_router::laya::record_shadow(&off_state, Some(TENANT), &request, None);
    let after_off = scrape_metrics().await;
    let after_off_mode_off = metric_value(
        &after_off,
        "inference_router_laya_shadow_total",
        &[("outcome", "mode_off")],
    );
    assert!(
        (after_off_mode_off - before_mode_off - 1.0).abs() < 1e-9,
        "Off records mode_off"
    );
    conveyor_inference_router::laya::record_shadow(&enforce_state, Some(TENANT), &request, None);
    let after_enforce = scrape_metrics().await;
    assert!(
        (metric_value(
            &after_enforce,
            "inference_router_laya_shadow_total",
            &[("outcome", "mode_off")],
        ) - after_off_mode_off)
            .abs()
            < 1e-9,
        "Enforce must not record mode_off"
    );

    // Judge metrics count only conditional update hits.
    let mut sample = QualitySample::new(
        tenant_b(),
        TrafficClass::ToolFreeShort,
        "3000000000000000000000000000000000000000000000000000000000000003".to_owned(),
        QualityArm::Candidate,
    );
    sample.response_text = Some("answer".to_owned());
    let id = quality::insert_quality_sample(&db.pool, &sample)
        .await
        .expect("insert sample");
    let ok_before = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_judge_total",
        &[("outcome", "ok")],
    );
    assert!(
        quality::record_judge_result(&db.pool, id, "judge-model", JUDGE_RUBRIC_VERSION, Ok(0.8))
            .await
            .expect("first write")
    );
    let ok_after_first = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_judge_total",
        &[("outcome", "ok")],
    );
    assert!((ok_after_first - ok_before - 1.0).abs() < 1e-9);
    assert!(
        !quality::record_judge_result(&db.pool, id, "judge-model", JUDGE_RUBRIC_VERSION, Ok(0.1))
            .await
            .expect("second write")
    );
    let ok_after_second = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_judge_total",
        &[("outcome", "ok")],
    );
    assert!((ok_after_second - ok_after_first).abs() < 1e-9);
}

/// @verify=layagolive.routesmall
#[tokio::test]
async fn laya_small_and_hint_canary_use_provider_model_mapping() {
    let normal = start_provider().await;
    let small = start_provider().await;
    let canary = start_provider().await;
    let catalog = Catalog::from_yaml(&format!(
        r#"
providers:
  - name: stub-openai
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{}/v1
    model: base-model
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{}/v1
    model: local-llm
    model_aliases:
      local-llm: local-llm
  - name: small-provider
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{}/v1
    model: catalog-small-model
    model_aliases:
      stub-model: mapped-stub-model
      small: alias-small-model
  - name: canary-provider
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{}/v1
    model: canary-catalog-model
default_chain: [stub-openai]
"#,
        normal.address, normal.address, small.address, canary.address
    ))
    .expect("routing catalog");
    let service = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let route = LayaSmallRoute {
        provider: "small-provider".to_owned(),
        timeout: Duration::from_secs(2),
    };

    // Explicit model alias wins.
    let direct = request_for(&chat_body_with_model("stub-model", "hello", Some(8)));
    let outcome = service
        .complete_with_laya_route(
            &direct,
            None,
            None,
            DispatchAccess::default(),
            None,
            Some(&route),
        )
        .await;
    assert!(outcome.response.is_ok(), "{:?}", outcome.response);
    assert_eq!(outcome.attempts[0].provider, "small-provider");
    assert_eq!(
        outcome.attempts[0].model_override.as_deref(),
        Some("mapped-stub-model")
    );
    assert_eq!(small.seen(), vec!["mapped-stub-model".to_owned()]);

    // No alias for the requested model -> the provider's `small` alias.
    let fallback_alias = request_for(&chat_body_with_model("local-llm", "hello", Some(8)));
    let outcome = service
        .complete_with_laya_route(
            &fallback_alias,
            None,
            None,
            DispatchAccess::default(),
            None,
            Some(&route),
        )
        .await;
    assert!(outcome.response.is_ok(), "{:?}", outcome.response);
    assert_eq!(
        outcome.attempts[0].model_override.as_deref(),
        Some("alias-small-model")
    );
    assert_eq!(
        small.seen(),
        vec![
            "mapped-stub-model".to_owned(),
            "alias-small-model".to_owned()
        ]
    );

    // Streaming Laya route carries the same override.
    let mut stream_body = chat_body_with_model("local-llm", "hello", Some(8));
    stream_body["stream"] = json!(true);
    let stream_request = request_for(&stream_body);
    let stream_outcome = service
        .stream_with_laya_route(
            &stream_request,
            None,
            None,
            DispatchAccess::default(),
            None,
            Some(&route),
        )
        .await;
    match stream_outcome.stream {
        Ok(mut served) => {
            assert_eq!(served.model_override.as_deref(), Some("alias-small-model"));
            while let Some(chunk) = served.rest.next().await {
                assert!(chunk.is_ok(), "stream chunk failed: {chunk:?}");
            }
        }
        Err(stream_error) => panic!("stream failed: {stream_error:?}"),
    }
    assert_eq!(
        small.seen(),
        vec![
            "mapped-stub-model".to_owned(),
            "alias-small-model".to_owned(),
            "alias-small-model".to_owned()
        ]
    );

    // Hint canary uses the canary provider's catalog model when it has no alias for the caller's model.
    let canary_outcome = service
        .complete_with_hint_canary(
            &fallback_alias,
            None,
            None,
            DispatchAccess::default(),
            None,
            &HintCanaryRoute {
                provider: "canary-provider".to_owned(),
                timeout: Duration::from_secs(2),
            },
        )
        .await;
    assert!(
        canary_outcome.response.is_ok(),
        "{:?}",
        canary_outcome.response
    );
    assert_eq!(canary_outcome.attempts[0].provider, "canary-provider");
    assert_eq!(
        canary_outcome.attempts[0].model_override.as_deref(),
        Some("canary-catalog-model")
    );
    assert_eq!(canary.seen(), vec!["canary-catalog-model".to_owned()]);
    assert_eq!(normal.hits(), 0, "the normal provider is not dialled");
}

struct SlowRouteProvider {
    address: SocketAddr,
    hits: Arc<AtomicUsize>,
}

impl SlowRouteProvider {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

async fn start_slow_route_provider(delay: Duration, content: &'static str) -> SlowRouteProvider {
    #[derive(Clone)]
    struct SlowRouteState {
        hits: Arc<AtomicUsize>,
        delay: Duration,
        content: &'static str,
    }
    async fn handler(State(state): State<SlowRouteState>, Json(body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(state.delay).await;
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
            let first = json!({
                "id": "chatcmpl-slow-route",
                "object": "chat.completion.chunk",
                "created": 0,
                "model": "local-llm",
                "choices": [{
                    "index": 0,
                    "delta": {"role": "assistant", "content": state.content},
                    "finish_reason": null
                }]
            });
            let last = json!({
                "id": "chatcmpl-slow-route",
                "object": "chat.completion.chunk",
                "created": 0,
                "model": "local-llm",
                "choices": [{
                    "index": 0,
                    "delta": {},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
            });
            let stream = format!("data: {first}\n\ndata: {last}\n\ndata: [DONE]\n\n");
            return Response::builder()
                .status(200)
                .header("content-type", "text/event-stream")
                .body(axum::body::Body::from(stream))
                .expect("SSE response");
        }
        Json(json!({
            "id": "chatcmpl-slow-route",
            "model": "local-llm",
            "served_model": "local-llm",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": state.content},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let hits = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(SlowRouteState {
            hits: Arc::clone(&hits),
            delay,
            content,
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind slow route provider");
    let address = listener.local_addr().expect("slow route address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("slow route serves") });
    SlowRouteProvider { address, hits }
}

/// @verify=LAYAGR-4.2
#[tokio::test]
async fn laya_small_route_uses_small_timeout_for_buffered_and_streaming_dispatch() {
    let _ = metrics::router();
    let db = migrated().await;
    let normal = start_provider().await;
    let slow_small =
        start_slow_route_provider(Duration::from_millis(1500), "small completion").await;
    let laya = start_laya(LayaBehavior::Answer {
        small_safe: true,
        corroborating_safe: true,
        probability: 0.9,
        delay_ms: 0,
    })
    .await;
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort);
    policy.holdout_percent = 0.0;
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    let config = gate_config(
        &format!("http://{}", laya.address),
        "3000",
        &[("INFERENCE_ROUTER_LAYA_SMALL_TIMEOUT_MS", "150")],
    );
    assert_eq!(config.laya_timeout_ms, 3000);
    assert_eq!(config.laya_small_timeout_ms, 150);
    let state = state_for(config, &db.pool, normal.address, slow_small.address, cache);

    let buffered_body = chat_body("small timeout buffered probe", Some(8));
    let (status, response) = post_completion(state.clone(), &buffered_body).await;
    assert_eq!(status, StatusCode::OK, "{response}");
    assert_eq!(
        response["served_provider"], "stub-openai",
        "buffered completion must fall back when the small budget expires: {response}"
    );
    assert_eq!(
        slow_small.hits(),
        1,
        "the small provider was attempted once and timed out"
    );
    assert_eq!(
        normal.hits(),
        1,
        "the normal provider served after the small timeout"
    );

    let mut streaming_body = chat_body("small timeout streaming probe", Some(8));
    streaming_body["stream"] = json!(true);
    let (status, text) = post_stream_completion(state, &streaming_body).await;
    assert_eq!(status, StatusCode::OK, "{text}");
    assert!(
        text.contains("stub completion"),
        "streaming completion must fall back when the small budget expires: {text}"
    );
    assert!(
        !text.contains("small completion"),
        "the slow small stream must not serve: {text}"
    );
    assert_eq!(slow_small.hits(), 2);
    assert_eq!(normal.hits(), 2);
}
