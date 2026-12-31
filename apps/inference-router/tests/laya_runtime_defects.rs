//! Acceptance tests for the Laya runtime audit defects (conveyor#3194):
//! LAYAB-F1.1 the policy updater leaves an audited policy untouched without judged quality
//! evidence and updates it once judged evidence exists; LAYAB-F2.1 the synchronous gate stays
//! within one `laya_timeout_ms` budget even when Laya is slow or the permit pool is saturated;
//! LAYAB-F3.1 pinned / policy-routed requests win before holdout, and the judge worker stays
//! quiet when no vLLM licence token is configured.
//!
//! Every external endpoint is an axum stub on an ephemeral localhost port; each test gets a
//! fresh migrated Postgres database from `common`.

use crate::common;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::{
    LayaClient, PROMPT_VERSION, RUBRIC_VERSION, TrafficClass, request_sha,
};
use conveyor_inference_router::laya_gate::evaluate_gate;
use conveyor_inference_router::laya_policy::{
    LayaPolicy, LayaPolicyCache, PolicyMode, load_policy, store_policy,
};
use conveyor_inference_router::laya_worker::{
    JUDGE_RUBRIC_VERSION, JudgeClient, run_judge_once, run_policy_updater_once, spawn_laya_workers,
};
use conveyor_inference_router::ledger::{self, ShadowRow};
use conveyor_inference_router::metrics;
use conveyor_inference_router::quality::{self, QualityArm, QualitySample};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;
use tracing_subscriber::fmt::MakeWriter;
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

#[derive(Clone)]
struct LayaStubState {
    delay_ms: u64,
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

/// A Laya stub that waits `delay_ms` before answering (a long delay models a slow/hanging Laya).
async fn start_laya(delay_ms: u64) -> LayaStub {
    async fn handler(State(state): State<LayaStubState>, Json(_body): Json<Value>) -> Response {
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
    let state = LayaStubState {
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

fn request_for(body: &Value) -> ChatCompletionRequest {
    serde_json::from_value(body.clone()).expect("a chat completion request")
}

fn sha_for(body: &Value) -> String {
    request_sha(&request_for(body))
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

// ── log capture for the no-token judge worker ────────────────────────────────────────────────

/// The one log buffer this test binary writes through; installed once, shared by every test.
#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl LogBuffer {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().expect("log buffer")).to_string()
    }
}

struct LogWriter(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("log buffer").extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for LogBuffer {
    type Writer = LogWriter;

    fn make_writer(&'a self) -> Self::Writer {
        LogWriter(self.0.clone())
    }
}

fn capture_log() -> LogBuffer {
    static BUFFER: OnceLock<LogBuffer> = OnceLock::new();
    BUFFER
        .get_or_init(|| {
            let buffer = LogBuffer::default();
            let _ = tracing_subscriber::fmt()
                .with_writer(buffer.clone())
                .with_ansi(false)
                .with_max_level(tracing::Level::INFO)
                .try_init();
            buffer
        })
        .clone()
}

// ── LAYAB-F1.1: policy updater requires judged evidence ──────────────────────────────────────

/// @verify=LAYAB-F1.1
#[tokio::test]
async fn updater_keeps_policy_without_judged_evidence_and_updates_with_it() {
    let _ = metrics::router();
    let db = migrated().await;
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let cache = Arc::new(LayaPolicyCache::new());

    // Seed an audited enforce policy for tenant A / tool_free_short at version 5.
    let seeded = enforce_policy(tenant(), TrafficClass::ToolFreeShort, 5);
    store_policy(&db.pool, &seeded)
        .await
        .expect("store seeded policy");

    // (a) Zero shadow rows: the updater runs under its lease, stores nothing, and leaves the
    // live version, mode, enabled flag, history and cache untouched.
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("updater pass with an empty window");
    assert_eq!(
        stored, 0,
        "an empty evidence window must store no policy version"
    );
    assert_eq!(
        load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
            .await
            .expect("load policy")
            .expect("policy exists"),
        seeded,
        "zero shadow rows must leave version, mode and enabled unchanged"
    );
    assert_eq!(
        history_rows(&db.pool, tenant(), "tool_free_short").await,
        1,
        "no history row may be added without judged evidence"
    );
    assert_eq!(
        cache
            .get(tenant(), TrafficClass::ToolFreeShort)
            .expect("cached policy"),
        seeded
    );
    let leases: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_laya_lease WHERE worker = 'policy_updater'",
    )
    .fetch_one(&db.pool)
    .await
    .expect("lease count");
    assert_eq!(
        leases, 0,
        "the updater pass runs under the lease and releases it"
    );

    // (b) Shadow rows and an unjudged sample are not judged evidence: the updater preserves the
    // seeded policy, stores no version and keeps the audit trail and cache untouched.
    let unjudged_sha = format!("0000{:060x}", 0x11);
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeShort,
            &unjudged_sha,
            0.9,
            0.9,
            0.8,
        ),
    )
    .await
    .expect("unjudged shadow row");
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        &format!("0001{:060x}", 0x11),
        "unjudged answer",
    )
    .await;
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("updater pass with shadow-only evidence");
    assert_eq!(stored, 0, "shadow rows alone must not rewrite thresholds");
    let derived = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load preserved policy")
        .expect("policy exists");
    assert_eq!(
        derived, seeded,
        "shadow-only evidence preserves the stored policy"
    );
    assert_eq!(derived.version, seeded.version);
    assert_eq!(
        cache
            .get(tenant(), TrafficClass::ToolFreeShort)
            .expect("cached policy"),
        seeded
    );
    assert_eq!(history_rows(&db.pool, tenant(), "tool_free_short").await, 1);

    // (c) A full judged candidate/control set with floor_ok is not a breach: automatic updates
    // back off only, so the stored policy and thresholds stay unchanged with no new version.
    for index in 0..20u64 {
        judged_sample_arm(
            &db.pool,
            tenant(),
            TrafficClass::ToolFreeShort,
            &format!("0002{:060x}", index),
            QualityArm::Candidate,
            0.95,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            tenant(),
            TrafficClass::ToolFreeShort,
            &format!("0003{:060x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("updater pass with judged evidence");
    assert_eq!(stored, 0, "floor_ok judged evidence stores no new version");
    let still = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(
        still, seeded,
        "floor_ok must not rewrite calibrated thresholds"
    );
    assert_eq!(still.version, seeded.version);
    assert_eq!(history_rows(&db.pool, tenant(), "tool_free_short").await, 1);

    // (d) Low judged quality under an enabled enforce policy backs off to Shadow/disabled, bumps
    // the version, records the backoff evidence and counts the quality-floor breach.
    let enforced_b = enforce_policy(tenant_b(), TrafficClass::ToolBearing, 1);
    store_policy(&db.pool, &enforced_b)
        .await
        .expect("store enforced policy");
    let breach_sha = format!("0000{:060x}", 0x33);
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
    .expect("breach shadow row");
    for index in 0..20u64 {
        judged_sample_arm(
            &db.pool,
            tenant_b(),
            TrafficClass::ToolBearing,
            &format!("0004{:060x}", index),
            QualityArm::Candidate,
            0.2,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            tenant_b(),
            TrafficClass::ToolBearing,
            &format!("0005{:060x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("backoff updater pass");
    assert_eq!(
        stored, 1,
        "the quality-floor backoff must store one new version"
    );
    let backed_off = load_policy(&db.pool, tenant_b(), TrafficClass::ToolBearing)
        .await
        .expect("load backed-off policy")
        .expect("backed-off policy exists");
    assert_eq!(backed_off.version, enforced_b.version + 1);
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
    assert_eq!(history_rows(&db.pool, tenant_b(), "tool_bearing").await, 2);
    // Tenant A re-derives the same routing from the same judged sample (hysteresis), so the
    // pass that backs off tenant B leaves tenant A's audited version unchanged.
    let still_a = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load policy a")
        .expect("policy a exists");
    assert_eq!(still_a, seeded);
    assert_eq!(still_a.version, seeded.version);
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

// ── LAYAB-F2.1: one synchronous gate timeout budget ──────────────────────────────────────────

/// @verify=LAYAB-F2.1
#[tokio::test]
async fn gate_total_latency_stays_within_one_timeout_budget() {
    let _ = metrics::router();
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort, 7);
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy]);

    // One LayaClient permit; the breaker threshold is raised so the timeouts below cannot open
    // it and turn a later fallback reason into breaker_open.
    let limits = [
        ("INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY", "1"),
        ("INFERENCE_ROUTER_LAYA_BREAKER_FAILURES", "100"),
        ("INFERENCE_ROUTER_LAYA_BREAKER_COOLDOWN_MS", "60000"),
    ];

    // (1) Laya answers much slower than laya_timeout_ms: the gate falls back to the normal
    // route at one budget, with the bounded `timeout` reason.
    let slow = start_laya(10_000).await;
    let slow_url = format!("http://{}", slow.address);
    let slow_state = state_for(
        gate_config(&slow_url, "300", &limits),
        &db.pool,
        normal.address,
        small.address,
        Arc::clone(&cache),
    );
    let hang_body = chat_body("slow laya probe", Some(8));
    let hang_sha = sha_for(&hang_body);
    let started = Instant::now();
    let (status, response) = post_completion(slow_state, &hang_body).await;
    let elapsed = started.elapsed();
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert!(
        elapsed < Duration::from_millis(550),
        "a slow Laya call must return within one 300 ms budget: {elapsed:?}"
    );
    assert_eq!(slow.hits(), 1);
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 0);
    assert_eq!(quality_sample_count(&db.pool, &hang_sha).await, 0);
    let body = scrape_metrics().await;
    assert!(
        metric_value(
            &body,
            "inference_router_laya_gate_decisions_total",
            &[("decision", "fallback"), ("reason", "timeout")],
        ) >= 1.0,
        "the timeout fallback decision metric is missing:\n{body}"
    );

    // (2) Permit saturation: the one permit is held by a request stuck inside Laya, so a
    // second request must wait for the permit. With the single-budget gate its total (permit
    // wait + classify) stays inside one 300 ms budget; the pre-fix gate waited one budget for
    // the permit and then allowed a second full budget for classify (~600 ms).
    let slow_second = start_laya(10_000).await;
    let slow_second_url = format!("http://{}", slow_second.address);
    let sat_state = state_for(
        gate_config(&slow_second_url, "300", &limits),
        &db.pool,
        normal.address,
        small.address,
        cache,
    );
    let first_body = chat_body("saturation holder probe", Some(8));
    let first_state = sat_state.clone();
    let first = tokio::spawn(async move {
        let started = Instant::now();
        let (status, response) = post_completion(first_state, &first_body).await;
        (status, response, started.elapsed())
    });
    // Fire the second request only once the first holds the sole permit inside the Laya stub.
    let deadline = Instant::now() + Duration::from_secs(2);
    while slow_second.hits() == 0 {
        assert!(
            Instant::now() < deadline,
            "the first request never reached the Laya stub"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let second_body = chat_body("saturation waiter probe", Some(8));
    let second_sha = sha_for(&second_body);
    let second_started = Instant::now();
    let (status, response) = post_completion(sat_state, &second_body).await;
    let second_elapsed = second_started.elapsed();
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert!(
        second_elapsed < Duration::from_millis(550),
        "a saturated permit pool must not push the gate to two 300 ms budgets: {second_elapsed:?}"
    );
    let (first_status, first_response, first_elapsed) = first.await.expect("the first task");
    assert_eq!(first_status, StatusCode::OK, "response: {first_response}");
    assert_eq!(first_response["served_provider"], "stub-openai");
    assert!(
        first_elapsed < Duration::from_secs(1),
        "the first request hung on the slow Laya call: {first_elapsed:?}"
    );
    assert_eq!(
        normal.hits(),
        3,
        "both slow and saturated requests fall back to the normal route"
    );
    assert_eq!(small.hits(), 0);
    assert_eq!(quality_sample_count(&db.pool, &second_sha).await, 0);
}

// ── LAYAB-F3.1: precedence and quiet judge ───────────────────────────────────────────────────

/// @verify=LAYAB-F3.1
#[tokio::test]
async fn pinned_and_policy_routed_beat_holdout_and_judge_skips_without_token() {
    let _ = metrics::router();
    let db = migrated().await;
    let normal = start_provider().await;
    let small = start_provider().await;
    let mut policy = enforce_policy(tenant(), TrafficClass::ToolFreeShort, 7);
    policy.holdout_percent = 100.0;
    store_policy(&db.pool, &policy).await.expect("store policy");
    let cache = Arc::new(LayaPolicyCache::new());
    cache.replace_all(vec![policy.clone()]);
    let laya = start_laya(0).await;
    let laya_url = format!("http://{}", laya.address);
    let state = state_for(
        gate_config(&laya_url, "2000", &[]),
        &db.pool,
        normal.address,
        small.address,
        cache,
    );

    let request = request_for(&chat_body("pinned probe", Some(8)));
    let probe_sha = request_sha(&request);
    assert!(
        quality::holdout_selected(&probe_sha, 100.0),
        "holdout=100 selects every request, so precedence is what decides"
    );

    let decisions_metric = "inference_router_laya_gate_decisions_total";
    let holdout_metric = "inference_router_laya_holdout_requests_total";
    let holdout_labels = [("traffic_class", "tool_free_short")];
    let pinned_labels = [
        ("decision", "stay_normal"),
        ("reason", "pinned"),
        ("traffic_class", "tool_free_short"),
    ];
    let refused_labels = [
        ("decision", "stay_normal"),
        ("reason", "policy_refused"),
        ("traffic_class", "tool_free_short"),
    ];
    let before = scrape_metrics().await;
    let holdout_before = metric_value(&before, holdout_metric, &holdout_labels);
    let pinned_before = metric_value(&before, decisions_metric, &pinned_labels);
    let refused_before = metric_value(&before, decisions_metric, &refused_labels);

    // An X-Provider pin wins over holdout: reason pinned, no quality arm, no Laya call.
    let pinned = evaluate_gate(&state, Some(TENANT), &request, Some("stub-openai"), false)
        .await
        .expect("the enforce policy evaluates");
    assert_eq!(pinned.decision.reason, "pinned");
    assert!(!pinned.decision.route_small);
    assert_eq!(pinned.decision.policy_version, policy.version);
    assert!(
        pinned.arm.is_none(),
        "a pinned request must not join a quality arm"
    );
    assert_eq!(pinned.policy_version, Some(policy.version));
    assert_eq!(pinned.traffic_class, TrafficClass::ToolFreeShort);
    assert_eq!(pinned.request_sha256, probe_sha);
    assert!(!pinned.truncated);

    // A tenant policy route wins over holdout with the bounded policy_refused reason.
    let routed = evaluate_gate(&state, Some(TENANT), &request, None, true)
        .await
        .expect("the enforce policy evaluates");
    assert_eq!(routed.decision.reason, "policy_refused");
    assert!(!routed.decision.route_small);
    assert!(routed.arm.is_none());

    // Pinned wins when both are set, matching decide_gate precedence.
    let both = evaluate_gate(&state, Some(TENANT), &request, Some("stub-openai"), true)
        .await
        .expect("the enforce policy evaluates");
    assert_eq!(both.decision.reason, "pinned");
    assert!(both.arm.is_none());

    assert_eq!(
        laya.hits(),
        0,
        "pinned and policy-routed requests must not call Laya"
    );
    let after_blocked = scrape_metrics().await;
    assert_eq!(
        metric_value(&after_blocked, holdout_metric, &holdout_labels),
        holdout_before,
        "pinned and policy-routed requests must not increment the holdout metric"
    );
    assert_eq!(
        metric_value(&after_blocked, decisions_metric, &pinned_labels),
        pinned_before + 2.0
    );
    assert_eq!(
        metric_value(&after_blocked, decisions_metric, &refused_labels),
        refused_before + 1.0
    );

    // The same request with no pin and no policy route is the holdout control arm.
    let control = evaluate_gate(&state, Some(TENANT), &request, None, false)
        .await
        .expect("the enforce policy evaluates");
    assert_eq!(control.decision.reason, "holdout");
    assert_eq!(control.arm, Some(QualityArm::Control));
    assert!(!control.decision.route_small);
    let after_control = scrape_metrics().await;
    assert_eq!(
        metric_value(&after_control, holdout_metric, &holdout_labels),
        holdout_before + 1.0,
        "the unpinned, unrouted request is the holdout control arm"
    );

    // A caller that names a tier gets that tier: the gate neither samples nor reroutes it.
    for tier in ["small", "medium", "large", "extra-large", "tier-medium"] {
        let mut named = request.clone();
        named.model = tier.to_owned();
        let named = evaluate_gate(&state, Some(TENANT), &named, None, false)
            .await
            .expect("the enforce policy evaluates");
        assert_eq!(named.decision.reason, "pinned", "{tier}");
        assert!(named.arm.is_none(), "{tier}");
    }

    // Through the HTTP path a pinned request serves the pinned provider, records the pinned
    // gate reason, and spawns no quality sample (arm None).
    let pinned_body = chat_body("pinned http probe", Some(8));
    let pinned_sha = sha_for(&pinned_body);
    let before_http = scrape_metrics().await;
    let (status, response) =
        post_completion_with_headers(state, &pinned_body, &[("x-provider", "stub-openai")]).await;
    assert_eq!(status, StatusCode::OK, "response: {response}");
    assert_eq!(response["served_provider"], "stub-openai");
    assert_eq!(normal.hits(), 1);
    assert_eq!(small.hits(), 0);
    assert_eq!(laya.hits(), 0, "a pinned HTTP request must not call Laya");
    let after_http = scrape_metrics().await;
    assert_eq!(
        metric_value(&after_http, holdout_metric, &holdout_labels),
        metric_value(&before_http, holdout_metric, &holdout_labels),
        "the pinned HTTP request must not increment the holdout metric"
    );
    assert_eq!(
        metric_value(&after_http, decisions_metric, &pinned_labels),
        metric_value(&before_http, decisions_metric, &pinned_labels) + 1.0,
        "the pinned HTTP request must record the pinned gate reason"
    );
    // A pinned evaluation has arm None, so the completion path spawns no quality sample; the
    // insert is detached, so wait briefly before asserting the row is absent.
    tokio::time::sleep(Duration::from_millis(250)).await;
    let pinned_samples: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_quality_sample WHERE request_sha256 = $1",
    )
    .bind(&pinned_sha)
    .fetch_one(&db.pool)
    .await
    .expect("quality sample count");
    assert_eq!(
        pinned_samples, 0,
        "a pinned request (arm None) must not capture a quality sample"
    );

    // ── Judge worker without a vLLM token ────────────────────────────────────────────────────
    // `spawn_laya_workers` returns (), so the no-token judge is checked two ways: the worker
    // run directly (bounded Ok(0), pending sample untouched, no judge HTTP call), and the
    // logs of `spawn_laya_workers` under a no-token config (the not-spawned info line and no
    // repeated missing-token warning).
    let logs = capture_log();
    let judge_stub = start_provider().await;
    let judge_url = format!("http://{}/v1", judge_stub.address);
    let no_token_config = test_config(&[
        ("INFERENCE_ROUTER_LAYA_MODE", "enforce"),
        ("INFERENCE_ROUTER_LAYA_URL", &laya_url),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_URL", &judge_url),
        ("INFERENCE_ROUTER_LAYA_JUDGE_MODEL", "judge-model"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_TIMEOUT_MS", "2000"),
        ("INFERENCE_ROUTER_LAYA_JUDGE_INTERVAL_SECONDS", "0.05"),
        ("INFERENCE_ROUTER_LAYA_UPDATER_INTERVAL_SECONDS", "5"),
        ("INFERENCE_ROUTER_LAYA_RETENTION_INTERVAL_SECONDS", "5"),
        ("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60"),
    ]);
    assert!(no_token_config.vllm_licence_token.is_none());
    let judge = JudgeClient::from_config(&no_token_config);
    assert_eq!(judge.model(), "judge-model");

    let pending_sha = sha('e');
    let _ = pending_sample(
        &db.pool,
        tenant(),
        TrafficClass::ToolFreeShort,
        &pending_sha,
        "an unjudged answer",
    )
    .await;
    let processed = run_judge_once(&db.pool, &judge, &no_token_config, "test-holder")
        .await
        .expect("judge pass without a token");
    assert_eq!(processed, 0, "a judge without a token processes nothing");
    assert_eq!(
        judge_stub.hits(),
        0,
        "a judge without a token must not dial the judge endpoint"
    );
    let row: Value = sqlx::query_scalar(
        "SELECT to_jsonb(q) FROM inference_quality_sample q
          WHERE q.request_sha256 = $1
          ORDER BY q.id DESC
          LIMIT 1",
    )
    .bind(&pending_sha)
    .fetch_one(&db.pool)
    .await
    .expect("read pending sample");
    assert_eq!(row["judge_score"], Value::Null);
    assert_eq!(row["judge_error"], Value::Null);
    assert_eq!(row["judge_model"], Value::Null);
    assert_eq!(row["judge_rubric_version"], Value::Null);
    assert_eq!(
        quality::pending_judge_samples(&db.pool, 10)
            .await
            .expect("pending judge samples")
            .len(),
        1,
        "the pending sample stays unsent without a token"
    );

    let warning = "pending Laya quality samples are not judged";
    let text = logs.text();
    assert_eq!(
        text.matches(warning).count(),
        1,
        "the direct no-token judge pass logs one bounded warning:\n{text}"
    );

    spawn_laya_workers(
        db.pool.clone(),
        Arc::new(LayaPolicyCache::new()),
        no_token_config,
    );
    tokio::time::sleep(Duration::from_millis(400)).await;
    let text = logs.text();
    assert!(
        text.contains("laya judge worker not spawned"),
        "the no-token branch must log that the judge worker was not spawned:\n{text}"
    );
    assert_eq!(
        text.matches(warning).count(),
        1,
        "the unspawned judge worker must not repeat the missing-token warning:\n{text}"
    );
    assert_eq!(judge_stub.hits(), 0);
    assert_eq!(
        quality::pending_judge_samples(&db.pool, 10)
            .await
            .expect("pending judge samples after spawn")
            .len(),
        1,
        "the pending sample stays unsent without a token"
    );
}

/// @verify=LAYAGR-3.2
#[tokio::test]
async fn updater_preserves_calibrated_tenant_thresholds_without_judged_evidence() {
    let _ = metrics::router();
    let db = migrated().await;
    let config = test_config(&[("INFERENCE_ROUTER_LAYA_LEASE_TTL_SECONDS", "60")]);
    let cache = Arc::new(LayaPolicyCache::new());

    let mut calibrated = enforce_policy(tenant(), TrafficClass::ToolFreeShort, 5);
    calibrated.small_safe_min_probability = 0.72;
    calibrated.corroborating_min_probability = 0.68;
    calibrated.min_margin = 0.12;
    store_policy(&db.pool, &calibrated)
        .await
        .expect("store calibrated policy");
    let shadow_sha = format!("0000{:060x}", 0x44);
    ledger::insert_shadow(
        &db.pool,
        &evidence_shadow(
            tenant(),
            TrafficClass::ToolFreeShort,
            &shadow_sha,
            0.95,
            0.95,
            0.9,
        ),
    )
    .await
    .expect("shadow row");

    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("shadow-only updater pass");
    assert_eq!(stored, 0, "no judged evidence must store no new version");
    let loaded = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(
        loaded, calibrated,
        "shadow-only evidence must leave calibrated thresholds untouched"
    );
    assert_eq!(loaded.small_safe_min_probability, 0.72);
    assert_eq!(loaded.corroborating_min_probability, 0.68);
    assert_eq!(loaded.min_margin, 0.12);
    assert_eq!(history_rows(&db.pool, tenant(), "tool_free_short").await, 1);
    assert_eq!(
        cache
            .get(tenant(), TrafficClass::ToolFreeShort)
            .expect("cached policy"),
        calibrated
    );

    for index in 0..20u64 {
        judged_sample_arm(
            &db.pool,
            tenant(),
            TrafficClass::ToolFreeShort,
            &format!("0002{:060x}", index),
            QualityArm::Candidate,
            0.95,
        )
        .await;
        judged_sample_arm(
            &db.pool,
            tenant(),
            TrafficClass::ToolFreeShort,
            &format!("0003{:060x}", index),
            QualityArm::Control,
            0.9,
        )
        .await;
    }
    let stored = run_policy_updater_once(&db.pool, cache.as_ref(), &config, "test-holder")
        .await
        .expect("floor-ok updater pass");
    assert_eq!(
        stored, 0,
        "floor_ok evidence must not lower calibrated thresholds"
    );
    let still = load_policy(&db.pool, tenant(), TrafficClass::ToolFreeShort)
        .await
        .expect("load policy")
        .expect("policy exists");
    assert_eq!(
        still, calibrated,
        "calibrated thresholds must not be zeroed"
    );
    assert_eq!(still.version, 5);
    assert_eq!(history_rows(&db.pool, tenant(), "tool_free_short").await, 1);
}
