//! Acceptance tests for the residual Laya router-layer defects (conveyor#3206):
//! LAYAR-1.1/1.2 streamed quality samples record first-chunk TTFT while an unopened stream writes
//! no quality sample (nothing served); LAYAR-2.1/2.2 a gate budget spent waiting for a permit is `Saturated` with no breaker
//! failure while a timeout after dialling records one failure; LAYAR-3.1/3.2 policy derivation
//! preserves an enabled policy without eligible judged evidence and still backs off on agreeing
//! low-quality samples; LAYAR-4.1 the Laya client exposes only `classify_within_for` as the gate
//! entry.
//!
//! Every external endpoint is an axum stub on an ephemeral localhost port; each database test
//! gets a fresh migrated Postgres database from `common`.

use crate::common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::{Config, LicenceToken};
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::{
    GateRequestFields, LayaClient, LayaError, PROMPT_VERSION, RUBRIC_VERSION, TrafficClass,
    request_sha,
};
use conveyor_inference_router::laya_policy::{
    EvidenceSample, LayaPolicy, LayaPolicyCache, PolicyActor, PolicyEvidence, PolicyMode,
    PolicyUpdate, QualitySummary, admin_put_default_policy, derive_policy, load_default_policy,
    load_default_policy_history, load_policy, store_policy,
};
use conveyor_inference_router::laya_worker::{JUDGE_RUBRIC_VERSION, run_policy_updater_once};
use conveyor_inference_router::ledger::{self, ShadowRow};
use conveyor_inference_router::metrics;
use conveyor_inference_router::quality::{self, QualityArm, QualitySample};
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

fn test_config(pairs: &[(&str, &str)]) -> Config {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    Config::from_lookup(|key| map.get(key).cloned()).expect("config parses")
}

fn enforce_policy(tenant_id: Uuid, class: TrafficClass, version: i64) -> LayaPolicy {
    let mut policy = LayaPolicy::shadow_default(tenant_id, class);
    policy.mode = PolicyMode::Enforce;
    policy.enabled = true;
    policy.small_safe_min_probability = 0.7;
    policy.corroborating_min_probability = 0.7;
    policy.min_margin = 0.1;
    policy.holdout_percent = 0.0;
    policy.quality_floor = 0.8;
    policy.version = version;
    policy
}

// ── stubs ─────────────────────────────────────────────────────────────────────────────────────

/// A small gate request field for direct `classify_within_for` calls.
fn gate_fields(text: &str) -> GateRequestFields {
    GateRequestFields {
        request: text.to_owned(),
        assistant_role: String::new(),
        chars: text.chars().count(),
        tokens: text.chars().count().div_ceil(4),
        dropped_tokens: 0,
        truncated: false,
    }
}

/// A Laya stub that waits `delay_ms` before answering with easy/answer gate scores (and the
/// legacy binary scores for shadow observation).
async fn start_laya_delay(delay_ms: u64) -> (SocketAddr, Arc<AtomicUsize>) {
    #[derive(Clone)]
    struct StubState {
        delay_ms: u64,
        hits: Arc<AtomicUsize>,
    }
    async fn handler(State(state): State<StubState>, Json(_body): Json<Value>) -> Response {
        state.hits.fetch_add(1, Ordering::SeqCst);
        if state.delay_ms > 0 {
            tokio::time::sleep(Duration::from_millis(state.delay_ms)).await;
        }
        Json(json!({
            "model": "laya-english-0.4.2",
            "answers": {
                "small_safe": {
                    "type": "choice",
                    "choice": "small",
                    "probabilities": {"small": 0.9, "not_small": 0.1},
                    "confidence": 0.8
                },
                "task_fit": {
                    "type": "choice",
                    "choice": "no_external_or_tools",
                    "probabilities": {"no_external_or_tools": 0.9, "needs_external_or_tools": 0.1},
                    "confidence": 0.8
                },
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
    let state = StubState {
        delay_ms,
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
    (address, hits)
}

/// A provider stub whose SSE first chunk is delayed by `delay_ms` before any frame is sent.
async fn start_delayed_stream_provider(delay_ms: u64) -> SocketAddr {
    #[derive(Clone)]
    struct StubState {
        delay_ms: u64,
    }
    async fn handler(State(state): State<StubState>, Json(body): Json<Value>) -> Response {
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
            if state.delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(state.delay_ms)).await;
            }
            let frames = [
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"role":"assistant","content":""},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"content":"stub"},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#,
                "data: [DONE]",
            ];
            let mut text = String::new();
            for frame in frames {
                text.push_str(frame);
                text.push_str("\n\n");
            }
            return (
                [(axum::http::header::CONTENT_TYPE, "text/event-stream")],
                text,
            )
                .into_response();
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
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state(StubState { delay_ms });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

/// A provider stub that refuses a streaming request before any chunk opens.
async fn start_refusing_stream_provider() -> SocketAddr {
    async fn handler(Json(body): Json<Value>) -> Response {
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"detail": "stream refused before first chunk"})),
            )
                .into_response();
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
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

fn one_provider_catalog(provider: SocketAddr) -> Catalog {
    Catalog::from_yaml(&format!(
        r#"
providers:
  - name: stub-openai
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://{provider}/v1
    model: stub-model
    model_aliases:
      stub-model: stub-model
default_chain: [stub-openai]
"#
    ))
    .expect("one-provider catalog")
}

fn stream_state(
    config: Config,
    pool: &sqlx::PgPool,
    provider: SocketAddr,
    cache: Arc<LayaPolicyCache>,
) -> AppState {
    let catalog = one_provider_catalog(provider);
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

fn stream_config() -> Config {
    test_config(&[
        ("INFERENCE_ROUTER_LAYA_MODE", "enforce"),
        ("INFERENCE_ROUTER_LAYA_URL", "http://127.0.0.1:9"),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "2000"),
        ("INFERENCE_ROUTER_LAYA_QUALITY_SAMPLE_PERCENT", "100"),
    ])
}

fn stream_body(text: &str) -> Value {
    json!({
        "model": "stub-model",
        "stream": true,
        "messages": [{"role": "user", "content": text}],
        "max_tokens": 8
    })
}

fn request_for(body: &Value) -> ChatCompletionRequest {
    serde_json::from_value(body.clone()).expect("a chat completion request")
}

fn sha_for(body: &Value) -> String {
    request_sha(&request_for(body))
}

async fn post_stream(state: AppState, body: &Value) -> (StatusCode, String) {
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

async fn wait_hits(hits: &AtomicUsize, want: usize) {
    let deadline = Instant::now() + Duration::from_secs(2);
    while hits.load(Ordering::SeqCst) < want {
        assert!(Instant::now() < deadline, "stub never reached {want} hits");
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

// ── P1: streaming quality samples record TTFT ────────────────────────────────────────────────

/// @verify=LAYAR-1.1
#[tokio::test]
async fn streaming_quality_sample_records_ttft_from_first_chunk() {
    const DELAY_MS: u64 = 150;
    let db = migrated().await;
    let provider = start_delayed_stream_provider(DELAY_MS).await;
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort, 7);
    // Holdout=100 selects the control arm without calling Laya, so the sample context exists.
    policy.holdout_percent = 100.0;
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    let state = stream_state(stream_config(), &db.pool, provider, cache);

    let body = stream_body("delayed first chunk probe");
    let sha = sha_for(&body);
    let (status, text) = post_stream(state, &body).await;
    assert_eq!(status, StatusCode::OK, "stream response: {text}");
    assert!(
        text.contains("data: [DONE]"),
        "the stream did not complete: {text}"
    );

    let sample = wait_quality_sample_for(&db.pool, &sha).await;
    assert_eq!(sample["outcome_flags"]["streamed"], json!(true));
    assert_eq!(sample["outcome_flags"]["status"], "completed");
    let ttft = sample["ttft_ms"]
        .as_i64()
        .expect("a streamed sample with a first chunk must record ttft_ms");
    let latency = sample["latency_ms"]
        .as_i64()
        .expect("a streamed sample must record latency_ms");
    assert!(
        ttft >= DELAY_MS as i64,
        "ttft_ms {ttft} must be at least the first-chunk delay {DELAY_MS}"
    );
    assert!(
        ttft <= latency,
        "ttft_ms {ttft} must not exceed latency_ms {latency}"
    );
}

/// @verify=LAYAR-1.2
#[tokio::test]
async fn unopened_stream_writes_no_quality_sample() {
    let db = migrated().await;
    let provider = start_refusing_stream_provider().await;
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort, 7);
    policy.holdout_percent = 100.0;
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);
    let state = stream_state(stream_config(), &db.pool, provider, cache);

    let body = stream_body("unopened stream probe");
    let sha = sha_for(&body);
    let (status, text) = post_stream(state, &body).await;
    assert_ne!(status, StatusCode::OK, "refused stream: {text}");

    // Nothing served means there is no response to judge: no quality sample is written.
    tokio::time::sleep(Duration::from_millis(250)).await;
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_quality_sample WHERE request_sha256 = $1",
    )
    .bind(&sha)
    .fetch_one(&db.pool)
    .await
    .expect("quality sample count");
    assert_eq!(
        count, 0,
        "an unopened stream must not write a quality sample"
    );
}

// ── P2: permit-wait exhaustion does not fail the breaker ─────────────────────────────────────

/// @verify=LAYAR-2.1
#[tokio::test]
async fn permit_wait_timeout_returns_saturated_without_breaker_failure() {
    let (address, hits) = start_laya_delay(300).await;
    let client = Arc::new(
        LayaClient::new(
            format!("http://{address}"),
            "jev-latest".to_owned(),
            2000,
            1,
            4000,
            Some(LicenceToken::new("test-token".to_owned())),
        )
        .with_breaker(1, Duration::from_secs(60)),
    );

    // One slow classify holds the sole permit.
    let holder_client = Arc::clone(&client);
    let holder = tokio::spawn(async move {
        holder_client
            .classify_within_for(&gate_fields("diagnose this"), Duration::from_millis(1500))
            .await
    });
    wait_hits(&hits, 1).await;

    // The waiter exhausts its tiny budget in the permit wait: Saturated, no breaker failure.
    let waiter = client
        .classify_within_for(&gate_fields("diagnose that"), Duration::from_millis(50))
        .await;
    assert!(
        matches!(waiter, Err(LayaError::Saturated)),
        "a permit-wait timeout must be Saturated, got {waiter:?}"
    );
    assert!(
        !client.breaker_open(),
        "a permit wait that never dialled Laya must not record a breaker failure"
    );
    assert_eq!(
        hits.load(Ordering::SeqCst),
        1,
        "the waiter never dialled Laya"
    );

    let holder_result = tokio::time::timeout(Duration::from_secs(3), holder)
        .await
        .expect("the holder finishes")
        .expect("the holder joins");
    assert!(holder_result.is_ok(), "the holder: {holder_result:?}");

    // A zero budget after the permit is free is also Saturated and never touches the breaker.
    let expired = client
        .classify_within_for(&gate_fields("expired budget"), Duration::ZERO)
        .await;
    assert!(
        matches!(expired, Err(LayaError::Saturated)),
        "zero remaining budget must be Saturated, got {expired:?}"
    );
    assert!(!client.breaker_open());

    // The breaker is still closed, so the next call dials Laya and succeeds.
    let next = tokio::time::timeout(
        Duration::from_secs(3),
        client.classify_within_for(&gate_fields("next call"), Duration::from_millis(1500)),
    )
    .await
    .expect("the next call finishes")
    .expect("the next call dials Laya once the breaker is closed");
    assert_eq!(next.0.difficulty.choice, "easy");
    assert!(!client.breaker_open());
    assert_eq!(
        hits.load(Ordering::SeqCst),
        2,
        "only the holder and the following call dialled Laya"
    );
}

/// @verify=LAYAR-2.2
#[tokio::test]
async fn dial_timeout_after_permit_records_breaker_failure() {
    let (address, hits) = start_laya_delay(1000).await;
    // Threshold 2 proves each wrapper timeout records exactly one failure: the first leaves the
    // breaker closed and the second opens it.
    let client = LayaClient::new(
        format!("http://{address}"),
        "jev-latest".to_owned(),
        5000,
        1,
        4000,
        Some(LicenceToken::new("test-token".to_owned())),
    )
    .with_breaker(2, Duration::from_secs(60));

    let first = client
        .classify_within_for(&gate_fields("slow dial one"), Duration::from_millis(100))
        .await;
    assert!(
        matches!(first, Err(LayaError::Timeout)),
        "a wrapper timeout after dialling must be Timeout, got {first:?}"
    );
    wait_hits(&hits, 1).await;
    assert_eq!(hits.load(Ordering::SeqCst), 1, "the call dialled Laya");
    assert!(
        !client.breaker_open(),
        "one failure must not open a threshold-2 breaker"
    );

    let second = client
        .classify_within_for(&gate_fields("slow dial two"), Duration::from_millis(100))
        .await;
    assert!(
        matches!(second, Err(LayaError::Timeout)),
        "the second wrapper timeout must be Timeout, got {second:?}"
    );
    wait_hits(&hits, 2).await;
    assert_eq!(hits.load(Ordering::SeqCst), 2);
    assert!(
        client.breaker_open(),
        "the second recorded failure opens the threshold-2 breaker"
    );

    let third = client
        .classify_within_for(&gate_fields("open breaker"), Duration::from_millis(100))
        .await;
    assert!(
        matches!(third, Err(LayaError::BreakerOpen)),
        "an open breaker must skip the dial, got {third:?}"
    );
    assert_eq!(
        hits.load(Ordering::SeqCst),
        2,
        "the open breaker must not dial Laya"
    );
}

// ── P3: preserve enabled policy without eligible judged samples ──────────────────────────────

fn evidence_shadow(
    tenant_id: Uuid,
    class: TrafficClass,
    request_sha256: &str,
    small_safe_probability: f64,
    corroborating_probability: f64,
    corroborating_choice: &str,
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
        small_safe_margin: Some(0.8),
        corroborating_choice: Some(corroborating_choice.to_owned()),
        corroborating_probability: Some(corroborating_probability),
        corroborating_margin: Some(0.8),
        laya_latency_ms: 10,
        called_laya: true,
        tool_count: 0,
        truncated: false,
        ..ShadowRow::default()
    }
}

async fn judged_sample(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    class: TrafficClass,
    request_sha256: &str,
    score: f64,
) {
    let mut sample = QualitySample::new(
        tenant_id,
        class,
        request_sha256.to_owned(),
        QualityArm::Candidate,
    );
    sample.response_text = Some("evidence answer".to_owned());
    let id = quality::insert_quality_sample(pool, &sample)
        .await
        .expect("insert quality sample");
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

async fn seed_enabled_default(pool: &sqlx::PgPool, class: TrafficClass) -> LayaPolicy {
    let update = PolicyUpdate {
        mode: PolicyMode::Enforce,
        enabled: true,
        small_safe_min_probability: 0.7,
        corroborating_min_probability: 0.7,
        min_margin: 0.1,
        holdout_percent: 0.0,
        quality_floor: 0.8,
        max_routed_share_percent: 100.0,
        min_net_saving_ms: 0.0,
        allow_truncated: false,
        max_prompt_tokens: None,
        max_completion_tokens: None,
        max_laya_latency_ms: None,
        expected_version: 0,
        note: Some("seed default policy".to_owned()),
    };
    let ref_hash = "d".repeat(64);
    let actor = PolicyActor::admin("super_admin", &ref_hash);
    admin_put_default_policy(pool, class, &update, &actor)
        .await
        .expect("seed default policy")
}

async fn policy_epoch(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT epoch FROM policy_epoch WHERE id = 1")
        .fetch_one(pool)
        .await
        .expect("policy epoch")
}

async fn history_rows(pool: &sqlx::PgPool, tenant_id: Uuid, class: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM inference_laya_policy_history
          WHERE tenant_id = $1 AND traffic_class = $2",
    )
    .bind(tenant_id)
    .bind(class)
    .fetch_one(pool)
    .await
    .expect("policy history count")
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

/// @verify=LAYAR-3.1
#[tokio::test]
async fn derive_policy_preserves_enabled_policy_without_eligible_judged_samples() {
    let _ = metrics::router();
    let db = migrated().await;
    let previous = enforce_policy(tenant(), TrafficClass::ToolFreeShort, 5);
    let evidence = PolicyEvidence {
        samples: vec![EvidenceSample {
            small_safe_probability: 0.9,
            corroborating_probability: 0.9,
            margin: 0.8,
            agrees: false,
            truncated: false,
            expected_saving_ms: 100.0,
            laya_latency_ms: 10.0,
        }],
        previous: Some(previous.clone()),
        holdout_percent: previous.holdout_percent,
        quality_floor: previous.quality_floor,
        max_routed_share_percent: previous.max_routed_share_percent,
        min_net_saving_ms: previous.min_net_saving_ms,
        quality: Some(QualitySummary {
            candidate_samples: 20,
            control_samples: 20,
            candidate_avg: Some(0.9),
            control_avg: Some(0.9),
        }),
    };
    let derived = derive_policy(tenant(), TrafficClass::ToolFreeShort, &evidence);
    assert_eq!(
        derived, previous,
        "a judged sample that does not agree must leave the enabled policy unchanged"
    );

    // The policy updater stores no new version and records no quality-floor breach metric.
    store_policy(&db.pool, &previous)
        .await
        .expect("store enabled policy");
    let cache = Arc::new(LayaPolicyCache::new());
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let sha = "a".repeat(64);
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeShort,
            &sha,
            0.9,
            0.9,
            "needs_external_or_tools",
        ),
    )
    .await
    .expect("disagreeing shadow row");
    judged_sample(&db.pool, tenant(), TrafficClass::ToolFreeShort, &sha, 0.9).await;

    let metric = "inference_router_laya_quality_floor_breaches_total";
    let labels = [("traffic_class", "tool_free_short")];
    let before = metric_value(&scrape_metrics().await, metric, &labels);
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("updater pass");
    assert_eq!(
        stored, 0,
        "no eligible judged sample must store no new policy version"
    );
    let after = metric_value(&scrape_metrics().await, metric, &labels);
    assert!(
        (after - before).abs() < 1e-9,
        "preserving a policy must not increment the quality-floor breach metric: {before} -> {after}"
    );
    let loaded = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(loaded, previous, "the stored policy must be unchanged");
    assert_eq!(history_rows(&db.pool, tenant(), "tool_free_short").await, 1);
    assert_eq!(
        cache
            .get(tenant(), TrafficClass::ToolFreeShort)
            .expect("cached policy"),
        previous
    );
}

/// @verify=LAYAR-3.2
#[tokio::test]
async fn derive_policy_still_backs_off_on_agreeing_low_quality_samples() {
    let previous = enforce_policy(tenant(), TrafficClass::ToolBearing, 7);
    let evidence = PolicyEvidence {
        samples: vec![EvidenceSample {
            small_safe_probability: 0.95,
            corroborating_probability: 0.95,
            margin: 0.9,
            agrees: true,
            truncated: false,
            expected_saving_ms: 100.0,
            laya_latency_ms: 10.0,
        }],
        previous: Some(previous.clone()),
        holdout_percent: previous.holdout_percent,
        quality_floor: previous.quality_floor,
        max_routed_share_percent: previous.max_routed_share_percent,
        min_net_saving_ms: previous.min_net_saving_ms,
        quality: Some(QualitySummary {
            candidate_samples: 20,
            control_samples: 20,
            candidate_avg: Some(0.2),
            control_avg: Some(0.9),
        }),
    };
    let derived = derive_policy(tenant(), TrafficClass::ToolBearing, &evidence);
    assert_eq!(derived.mode, PolicyMode::Shadow);
    assert!(!derived.enabled);
    assert_eq!(derived.version, previous.version + 1);
    assert_eq!(derived.evidence["backoff"], json!(true));
    assert_eq!(derived.evidence["reason"], "quality_floor_breach");
}

// ── P4: single Laya gate classify entry ──────────────────────────────────────────────────────

fn collect_rust_sources(dir: &Path, sources: &mut Vec<(PathBuf, String)>) {
    for entry in std::fs::read_dir(dir).expect("read src directory") {
        let path = entry.expect("src entry").path();
        if path.is_dir() {
            collect_rust_sources(&path, sources);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            let text = std::fs::read_to_string(&path).expect("read source file");
            sources.push((path, text));
        }
    }
}

/// @verify=LAYAR-4.1
#[test]
fn laya_client_exposes_only_classify_within_for_gate_entry() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = Vec::new();
    collect_rust_sources(&src_dir, &mut sources);

    for (path, text) in &sources {
        assert!(
            !text.contains("classify_permit"),
            "{} must not mention the removed classify_permit symbol",
            path.display()
        );
        assert!(
            !text.contains("fn classify_within("),
            "{} must not define the removed classify_within wrapper",
            path.display()
        );
    }

    let laya_path = src_dir.join("laya.rs");
    let laya = std::fs::read_to_string(&laya_path).expect("read laya.rs");
    assert!(
        laya.contains("pub async fn classify_within_for("),
        "laya.rs must keep classify_within_for as the gate entry"
    );
    assert!(
        !laya.contains("classify_within("),
        "laya.rs must not keep any non-_for classify_within wrapper"
    );

    let gate_path = src_dir.join("laya_gate.rs");
    let gate = std::fs::read_to_string(&gate_path).expect("read laya_gate.rs");
    assert!(
        gate.contains(".classify_within_for("),
        "laya_gate.rs must call classify_within_for"
    );
    assert!(
        !gate.contains("classify_permit"),
        "laya_gate.rs must not call the removed classify_permit"
    );
}

/// @verify=LAYAGR-2.1
#[tokio::test]
async fn default_policy_updater_backs_off_on_quality_floor_breach() {
    let _ = metrics::router();
    let db = migrated().await;
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let cache = Arc::new(LayaPolicyCache::new());
    let class = TrafficClass::ToolBearing;

    let seeded = seed_enabled_default(&db.pool, class).await;
    assert_eq!(seeded.version, 1);
    assert_eq!(seeded.mode, PolicyMode::Enforce);
    assert!(seeded.enabled);
    let epoch_before = policy_epoch(&db.pool).await;
    let metric_before = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_quality_floor_breaches_total",
        &[("traffic_class", "tool_bearing")],
    );

    let tenant_a = tenant();
    let tenant_b = Uuid::parse_str("018f3d5e-0000-7000-8000-000000000002").expect("tenant b");
    for index in 0..20u64 {
        let sample_tenant = if index < 12 { tenant_a } else { tenant_b };
        judged_sample_arm(
            &db.pool,
            sample_tenant,
            class,
            &format!("a{:063x}", index),
            QualityArm::Candidate,
            0.2,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            sample_tenant,
            class,
            &format!("b{:063x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }

    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("default breach updater pass");
    assert_eq!(stored, 1, "the default backoff must store one new version");
    let backed_off = load_default_policy(&db.pool, class)
        .await
        .expect("load default policy")
        .expect("default policy exists");
    assert_eq!(backed_off.version, 2);
    assert_eq!(backed_off.mode, PolicyMode::Shadow);
    assert!(!backed_off.enabled);
    assert_eq!(backed_off.evidence["backoff"], json!(true));
    assert_eq!(backed_off.evidence["reason"], "quality_floor_breach");
    assert_eq!(backed_off.evidence["scope"], "default");
    assert_eq!(backed_off.evidence["candidate_samples"], 20);
    assert_eq!(backed_off.evidence["control_samples"], 20);
    assert!((backed_off.evidence["candidate_avg"].as_f64().unwrap() - 0.2).abs() < 1e-9);
    assert!((backed_off.evidence["control_avg"].as_f64().unwrap() - 0.9).abs() < 1e-9);
    assert_eq!(backed_off.evidence["quality_floor"], 0.8);
    assert_eq!(backed_off.evidence["epsilon"], 0.05);
    assert_eq!(backed_off.evidence["outcome"], "quality_floor_breach");
    assert_eq!(backed_off.evidence["breached_by"], "relative_control");

    let history = load_default_policy_history(&db.pool, class)
        .await
        .expect("default history");
    assert_eq!(
        history.len(),
        2,
        "admin seed plus updater backoff are audited"
    );
    assert_eq!(history[0]["version"], 2);
    assert_eq!(history[0]["mode"], "shadow");
    assert_eq!(history[0]["enabled"], json!(false));
    assert_eq!(history[0]["actor_kind"], "policy_updater");
    assert!(history[0]["actor_ref_hash"].is_null());
    assert_eq!(history[0]["evidence"]["reason"], "quality_floor_breach");
    assert_eq!(history[0]["evidence"]["candidate_samples"], 20);
    assert_eq!(history[0]["evidence"]["control_samples"], 20);
    assert_eq!(history[0]["evidence"]["quality_floor"], 0.8);
    assert_eq!(history[0]["evidence"]["epsilon"], 0.05);

    assert_eq!(
        policy_epoch(&db.pool).await,
        epoch_before + 1,
        "the default backoff bumps policy_epoch once"
    );
    assert_eq!(
        cache.get_default(class).expect("cached default"),
        backed_off
    );
    let metric_after = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_quality_floor_breaches_total",
        &[("traffic_class", "tool_bearing")],
    );
    assert!(
        metric_after - metric_before >= 1.0,
        "the quality-floor breach metric must increment: {metric_before} -> {metric_after}"
    );

    // A second pass sees an off default policy and stores/changes nothing.
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("second default updater pass");
    assert_eq!(stored, 0, "the backed-off default must not churn");
    let still = load_default_policy(&db.pool, class)
        .await
        .expect("load default policy")
        .expect("default policy exists");
    assert_eq!(still, backed_off);
    assert_eq!(still.version, 2);
    assert_eq!(
        load_default_policy_history(&db.pool, class)
            .await
            .expect("default history")
            .len(),
        2
    );
    assert_eq!(policy_epoch(&db.pool).await, epoch_before + 1);
}

/// @verify=LAYAGR-2.2
#[tokio::test]
async fn default_policy_updater_excludes_overrides_and_does_not_churn() {
    let _ = metrics::router();
    let db = migrated().await;
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let cache = Arc::new(LayaPolicyCache::new());
    let class = TrafficClass::ToolFreeLong;

    let seeded = seed_enabled_default(&db.pool, class).await;
    assert_eq!(seeded.version, 1);

    // A per-class tenant override (mode=off kill switch) must exclude all its samples from the
    // default quality summary even though its judged scores are poor.
    let overridden = tenant();
    let mut override_policy = LayaPolicy::shadow_default(overridden, class);
    override_policy.mode = PolicyMode::Off;
    override_policy.enabled = false;
    store_policy(&db.pool, &override_policy)
        .await
        .expect("store override row");
    for index in 0..20u64 {
        judged_sample_arm(
            &db.pool,
            overridden,
            class,
            &format!("c{:063x}", index),
            QualityArm::Candidate,
            0.1,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            overridden,
            class,
            &format!("d{:063x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }

    // The non-overridden tenant has only 10 judged candidate samples: insufficient to breach.
    let non_overridden =
        Uuid::parse_str("018f3d5e-0000-7000-8000-000000000003").expect("non-overridden tenant");
    for index in 0..10u64 {
        judged_sample_arm(
            &db.pool,
            non_overridden,
            class,
            &format!("e{:063x}", index),
            QualityArm::Candidate,
            0.9,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            non_overridden,
            class,
            &format!("f{:063x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }

    let epoch_before = policy_epoch(&db.pool).await;
    let metric_before = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_quality_floor_breaches_total",
        &[("traffic_class", "tool_free_long")],
    );
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("insufficient-samples default updater pass");
    assert_eq!(
        stored, 0,
        "excluded override + 10 candidate samples must not breach the default"
    );

    // Another 10 floor_ok samples bring the non-overridden tenant to 20; the aggregate is still
    // floor_ok once the overridden tenant is excluded, so nothing churns.
    for index in 10..20u64 {
        judged_sample_arm(
            &db.pool,
            non_overridden,
            class,
            &format!("e{:063x}", index),
            QualityArm::Candidate,
            0.9,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            non_overridden,
            class,
            &format!("f{:063x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("floor-ok default updater pass");
    assert_eq!(stored, 0, "floor_ok default must not churn");

    let maintained = load_default_policy(&db.pool, class)
        .await
        .expect("load default policy")
        .expect("default policy exists");
    assert_eq!(
        maintained, seeded,
        "the default row must be unchanged by excluded/insufficient/floor_ok evidence"
    );
    assert_eq!(maintained.version, 1);
    assert_eq!(maintained.mode, PolicyMode::Enforce);
    assert!(maintained.enabled);
    assert_eq!(
        load_default_policy_history(&db.pool, class)
            .await
            .expect("default history")
            .len(),
        1
    );
    assert_eq!(policy_epoch(&db.pool).await, epoch_before);
    assert_eq!(cache.get_default(class).expect("cached default"), seeded);
    let metric_after = metric_value(
        &scrape_metrics().await,
        "inference_router_laya_quality_floor_breaches_total",
        &[("traffic_class", "tool_free_long")],
    );
    assert!(
        (metric_after - metric_before).abs() < 1e-9,
        "no breach metric for excluded/floor_ok evidence: {metric_before} -> {metric_after}"
    );
}
