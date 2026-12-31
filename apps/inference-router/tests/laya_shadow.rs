//! The Laya shadow signal, end to end: a tool-free request records a classification on a detached
//! task; a failing, hanging or absent Laya never changes or delays the completion; the off switch
//! and the sampling/concurrency bounds can only lose an observation.
//!
//! The Laya endpoint is an axum stub here (the same pattern as `write_path.rs`'s provider stub);
//! nothing in these tests reaches the network.
//!
//! The one scenario this file cannot run is `@verify=LS-7`: the live probe against the deployed
//! router (a short `model:"default"` request from the strata-rag tenant, then its
//! `inference_laya_calibration` row). It runs after the gitops lane deploys the image, and its
//! evidence is recorded on conveyor#1534 — the live half of the AC, not a unit-test substitute.

use crate::common;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::{
    LayaClient, LayaError, PROMPT_VERSION, RUBRIC_VERSION, SATURATION_WAIT_PERCENT, TrafficClass,
    build_state_for, parse_answer, request_body, request_sha, sampling_bucket, saturation_bucket,
    state_text,
};
use conveyor_inference_router::ledger::{self, ShadowRow};
use conveyor_inference_router::metrics;
use conveyor_inference_router::quality::{self, QualityArm, QualitySample};
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const CALLER_TENANT: &str = "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55";

// ── stubs ─────────────────────────────────────────────────────────────────────────────────────

/// What the Laya stub does with a classify call. `level == 0` answers small-safe; every other
/// value answers not-small, so the legacy tests still select one of two shapes with one integer.
#[derive(Clone, Copy)]
enum LayaKind {
    /// Answer the binary rubric after a short, realistic delay.
    Answer(i64),
    /// Answer the binary rubric after holding the request for 400 ms (for a saturated pool).
    SlowAnswer(i64),
    /// Answer every call with a 500.
    Down,
    /// Send 200 headers at once, then stall the body past the classify timeout.
    SlowBody,
    /// Never answer inside the test's lifetime.
    Hang,
}

#[derive(Clone)]
struct LayaHandle {
    kind: LayaKind,
    hits: Arc<AtomicUsize>,
    auth: Arc<Mutex<Vec<String>>>,
    states: Arc<Mutex<Vec<String>>>,
}

impl LayaHandle {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn authorizations(&self) -> Vec<String> {
        self.auth.lock().expect("stub auth").clone()
    }

    fn states(&self) -> Vec<String> {
        self.states.lock().expect("stub states").clone()
    }
}

/// Start the Jev stub on an ephemeral port. `kind` decides the answer.
async fn laya_stub(kind: LayaKind) -> (std::net::SocketAddr, LayaHandle) {
    async fn handler(
        State(handle): State<LayaHandle>,
        headers: HeaderMap,
        Json(body): Json<Value>,
    ) -> Response {
        handle.hits.fetch_add(1, Ordering::SeqCst);
        if let Some(value) = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
        {
            handle
                .auth
                .lock()
                .expect("stub auth")
                .push(value.to_owned());
        }
        let state = body
            .get("state")
            .and_then(Value::as_str)
            .expect("the shadow must send a state");
        handle
            .states
            .lock()
            .expect("stub states")
            .push(state.to_owned());
        match handle.kind {
            LayaKind::Answer(level) | LayaKind::SlowAnswer(level) => {
                let delay = if matches!(handle.kind, LayaKind::SlowAnswer(_)) {
                    400
                } else {
                    10
                };
                tokio::time::sleep(Duration::from_millis(delay)).await;
                let (small_choice, small_probs, corr_choice, corr_probs) = if level == 0 {
                    (
                        "small",
                        json!({"small": 0.9, "not_small": 0.1}),
                        "no_external_or_tools",
                        json!({"no_external_or_tools": 0.9, "needs_external_or_tools": 0.1}),
                    )
                } else {
                    (
                        "not_small",
                        json!({"small": 0.1, "not_small": 0.9}),
                        "needs_external_or_tools",
                        json!({"no_external_or_tools": 0.1, "needs_external_or_tools": 0.9}),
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
                        }
                    },
                    "usage": {
                        "input_tokens": 12,
                        "output_tokens": 0,
                        "state_tokens": 400,
                        "state_tokens_used": 17
                    }
                }))
                .into_response()
            }
            LayaKind::Down => (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"detail": "stub down"})),
            )
                .into_response(),
            LayaKind::SlowBody => {
                let stream = futures_util::stream::once(async {
                    tokio::time::sleep(Duration::from_secs(30)).await;
                    Ok::<_, std::io::Error>(axum::body::Bytes::from_static(b"{}"))
                });
                Response::builder()
                    .status(axum::http::StatusCode::OK)
                    .header(axum::http::header::CONTENT_TYPE, "application/json")
                    .body(axum::body::Body::from_stream(stream))
                    .expect("the slow-body response builds")
            }
            LayaKind::Hang => {
                tokio::time::sleep(Duration::from_secs(30)).await;
                Json(json!({})).into_response()
            }
        }
    }
    let handle = LayaHandle {
        kind,
        hits: Arc::new(AtomicUsize::new(0)),
        auth: Arc::new(Mutex::new(Vec::new())),
        states: Arc::new(Mutex::new(Vec::new())),
    };
    let app = Router::new()
        .route("/v1/systemone", post(handler))
        .with_state(handle.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the laya stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    (address, handle)
}

/// A port with nothing listening: the listener is dropped before the address is used.
async fn closed_port() -> std::net::SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    drop(listener);
    address
}

/// The provider stub: an OpenAI completion, and a five-frame SSE stream for `stream: true`.
async fn stub_provider() -> std::net::SocketAddr {
    async fn handler(Json(body): Json<Value>) -> Response {
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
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
            "id": "chatcmpl-test",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "stub completion"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

// ── state + requests ─────────────────────────────────────────────────────────────────────────

/// A router state whose catalog is the provider stub and whose Laya client is built from `env`
/// (the same `INFERENCE_ROUTER_LAYA_*` names the deployment uses).
async fn shadow_state(
    pool: sqlx::PgPool,
    provider: std::net::SocketAddr,
    env: &[(&str, &str)],
) -> AppState {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{provider}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let map: std::collections::HashMap<String, String> = env
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    let config = Config::from_lookup(|key| map.get(key).cloned()).expect("config");
    let laya = Arc::new(LayaClient::from_config(&config));
    AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            laya,
            ..AppDeps::default()
        },
    )
}

fn tool_free_request() -> axum::body::Body {
    axum::body::Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "What is the capital of France?"}],
            "max_tokens": 8
        })
        .to_string(),
    )
}

fn tool_bearing_request() -> axum::body::Body {
    axum::body::Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "look it up"}],
            "max_tokens": 8,
            "tools": [
                {"type": "function", "function": {
                    "name": "lookup",
                    "description": "Look up one stored record",
                    "parameters": {"type": "object", "properties": {"id": {"type": "string"}}}
                }},
                {"type": "function", "function": {
                    "name": "fetch",
                    "description": "Fetch a URL",
                    "parameters": {"type": "object", "properties": {"url": {"type": "string"}}}
                }}
            ]
        })
        .to_string(),
    )
}

/// A tool-free request carrying `text`, for bucket-selected tests.
fn tool_free_request_with_text(text: &str) -> axum::body::Body {
    axum::body::Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": text}],
            "max_tokens": 8
        })
        .to_string(),
    )
}

/// The request fingerprint and admission buckets for `text` (the same body the test sends).
fn buckets_for_text(text: &str) -> (String, u16, u16) {
    let value = json!({
        "model": "stub-model",
        "messages": [{"role": "user", "content": text}],
        "max_tokens": 8
    });
    let request: ChatCompletionRequest = serde_json::from_value(value).expect("a request");
    let sha = request_sha(&request);
    (sha.clone(), sampling_bucket(&sha), saturation_bucket(&sha))
}

/// Find a tool-free prompt whose saturation bucket is below (when `selected`) or at/above the
/// overflow threshold, so the deterministic admission test names a real fingerprint.
fn prompt_with_saturation_bucket(selected: bool) -> String {
    for index in 0..1000 {
        let text = format!("bucket probe {index}");
        let (_, _, bucket) = buckets_for_text(&text);
        if (bucket < SATURATION_WAIT_PERCENT) == selected {
            return text;
        }
    }
    panic!("no prompt found for selected={selected}");
}

fn stream_request() -> axum::body::Body {
    axum::body::Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "stream this"}],
            "max_tokens": 8,
            "stream": true
        })
        .to_string(),
    )
}

async fn send_request(state: AppState, body: axum::body::Body) -> axum::response::Response {
    conveyor_inference_router::router::router(state)
        .oneshot(
            axum::http::Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", CALLER_TENANT)
                .body(body)
                .expect("request"),
        )
        .await
        .expect("router answers")
}

// ── row helpers ──────────────────────────────────────────────────────────────────────────────

async fn wait_for_shadow_rows(pool: &sqlx::PgPool, want: i64) -> Vec<Value> {
    for _ in 0..400 {
        let rows: Vec<Value> =
            sqlx::query_scalar("SELECT to_jsonb(s) FROM inference_laya_shadow s ORDER BY id")
                .fetch_all(pool)
                .await
                .expect("read the shadow rows");
        if rows.len() as i64 >= want {
            return rows;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the shadow row was not written");
}

async fn shadow_count(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM inference_laya_shadow")
        .fetch_one(pool)
        .await
        .expect("count the shadow rows")
}

async fn one_ledger_row(pool: &sqlx::PgPool) -> Value {
    sqlx::query_scalar("SELECT to_jsonb(c) FROM inference_call c ORDER BY created_at DESC LIMIT 1")
        .fetch_one(pool)
        .await
        .expect("the ledger row")
}

async fn migrated() -> common::TestDb {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    db
}

fn shadow_row(tenant: &str, sha: &str, rubric_version: &str) -> ShadowRow {
    ShadowRow {
        request_sha256: sha.to_owned(),
        tenant_id: Uuid::parse_str(tenant).expect("tenant uuid"),
        traffic_class: "tool_free_short".to_owned(),
        rubric_version: rubric_version.to_owned(),
        prompt_version: PROMPT_VERSION.to_owned(),
        laya_model: "jev-latest".to_owned(),
        laya_answer: Some(json!({})),
        called_laya: true,
        laya_latency_ms: 12,
        tool_count: 0,
        ..ShadowRow::default()
    }
}

// ── LS-1 / LS-2: the observation and its population ─────────────────────────────────────────

#[tokio::test]
async fn a_tool_free_shadow_row_records_the_laya_answer_and_keeps_the_choice() {
    let provider = stub_provider().await;

    // Baseline: mode off (the default) — the provider and status this test must reproduce.
    let off_db = migrated().await;
    let off_state = shadow_state(off_db.pool.clone(), provider, &[]).await;
    let off_response = send_request(off_state, tool_free_request()).await;
    assert_eq!(off_response.status(), axum::http::StatusCode::OK);
    let off_row = one_ledger_row(&off_db.pool).await;

    // Shadow: the same request, a Laya that answers not-small, the same provider.
    let (laya, handle) = laya_stub(LayaKind::Answer(1)).await;
    let shadow_db = migrated().await;
    let shadow_state = shadow_state(
        shadow_db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_ROUTE_HINT", "shadow"),
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
            ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "2000"),
        ],
    )
    .await;
    let response = send_request(shadow_state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row = one_ledger_row(&shadow_db.pool).await;
    assert_eq!(row["served_provider"], off_row["served_provider"]);
    assert_eq!(row["status"], off_row["status"]);
    assert_eq!(row["route_hint"], "tier-small");
    assert_eq!(row["route_hint_reason"], "short_prompt");

    let shadow = wait_for_shadow_rows(&shadow_db.pool, 1).await;
    let shadow = &shadow[0];
    assert_eq!(shadow["small_safe_choice"], "not_small");
    assert_eq!(shadow["corroborating_choice"], "needs_external_or_tools");
    assert_eq!(shadow["laya_error"], Value::Null);
    assert!((shadow["laya_confidence"].as_f64().unwrap() - 0.8).abs() < 1e-9);
    assert_eq!(shadow["laya_model"], "laya-english-0.4.2");
    assert_eq!(shadow["route_hint"], "tier-small");
    assert_eq!(shadow["route_hint_reason"], "short_prompt");
    assert_eq!(shadow["tenant_id"], CALLER_TENANT);
    // The join key: the shadow row's fingerprint is the ledger row's own.
    assert_eq!(shadow["request_sha256"], row["request_sha256"]);
    assert_eq!(shadow["called_laya"], Value::Bool(true));
    assert_eq!(shadow["traffic_class"], "tool_free_short");

    assert_eq!(handle.hits(), 1);
    assert_eq!(
        handle.authorizations(),
        vec!["Bearer test-licence-token".to_owned()]
    );
}

/// @verify=LAYAF-2.1
#[tokio::test]
async fn the_binary_rubric_answers_and_probabilities_are_persisted() {
    let provider = stub_provider().await;
    let (laya, _handle) = laya_stub(LayaKind::Answer(0)).await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    let shadow = &rows[0];
    assert_eq!(shadow["small_safe_choice"], "small");
    assert_eq!(shadow["corroborating_choice"], "no_external_or_tools");
    assert_eq!(shadow["small_safe_probability"], 0.9);
    assert!((shadow["small_safe_margin"].as_f64().unwrap() - 0.8).abs() < 1e-9);
    assert_eq!(shadow["corroborating_probability"], 0.9);
    assert!((shadow["corroborating_margin"].as_f64().unwrap() - 0.8).abs() < 1e-9);
    assert!((shadow["laya_confidence"].as_f64().unwrap() - 0.8).abs() < 1e-9);
    assert_eq!(shadow["rubric_version"], RUBRIC_VERSION);
    assert_eq!(shadow["prompt_version"], PROMPT_VERSION);
    assert_eq!(shadow["laya_probabilities"]["small_safe"]["small"], 0.9);
    assert_eq!(
        shadow["laya_probabilities"]["corroborating"]["no_external_or_tools"],
        0.9
    );
    assert_eq!(shadow["laya_answer"]["small_safe"]["choice"], "small");
}

/// @verify=LAYAF-2.2
#[tokio::test]
async fn a_tool_bearing_request_sends_tool_context_and_records_truncation() {
    let provider = stub_provider().await;
    let (laya, handle) = laya_stub(LayaKind::Answer(0)).await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_ROUTE_HINT", "shadow"),
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(state, tool_bearing_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    assert_eq!(rows.len(), 1);
    let shadow = &rows[0];
    assert_eq!(shadow["laya_error"], Value::Null);
    assert_eq!(shadow["called_laya"], Value::Bool(true));
    assert_eq!(shadow["traffic_class"], "tool_bearing");
    assert_eq!(shadow["tool_count"], 2);
    assert_eq!(shadow["tool_names"], json!(["lookup", "fetch"]));
    assert_eq!(shadow["truncated"], Value::Bool(false));
    let state_text = shadow["state_text"].as_str().expect("state stored");
    assert!(state_text.contains("tools=2: lookup, fetch"));
    assert!(!state_text.contains("Look up one stored record"));
    assert!(!state_text.contains("parameters="));
    assert_eq!(shadow["route_hint"], "tier-medium");
    assert_eq!(shadow["route_hint_reason"], "tools");
    assert_eq!(shadow["tenant_id"], CALLER_TENANT);
    assert_eq!(handle.hits(), 1, "tool-bearing traffic must be classified");

    let row = one_ledger_row(&db.pool).await;
    assert_eq!(row["route_hint"], "tier-medium");
    assert_eq!(row["route_hint_reason"], "tools");
    assert_eq!(shadow["request_sha256"], row["request_sha256"]);
}

/// @verify=LAYAF-2.3
#[tokio::test]
async fn an_oversized_state_records_truncation_and_the_exact_state() {
    let provider = stub_provider().await;
    let (laya, handle) = laya_stub(LayaKind::Answer(0)).await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
            ("INFERENCE_ROUTER_LAYA_MAX_STATE_TOKENS", "16"),
        ],
    )
    .await;
    let long_text = format!("{}TAIL_QUESTION", "x".repeat(600));
    let response = send_request(state, tool_free_request_with_text(&long_text)).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    let shadow = &rows[0];
    assert_eq!(shadow["truncated"], Value::Bool(true));
    assert!(
        shadow["state_tokens_router_dropped"].as_i64().unwrap_or(0) > 0,
        "router-dropped tokens must be recorded separately: {shadow}"
    );
    assert_eq!(
        shadow["state_tokens_dropped"],
        Value::Null,
        "model-reported drops stay distinct from router compaction drops"
    );
    let stored = shadow["state_text"].as_str().expect("state stored");
    assert!(stored.chars().count() <= 64);
    assert!(
        stored.contains("TAIL_QUESTION"),
        "the current message keeps its tail: {stored}"
    );
    assert_eq!(
        handle.states(),
        vec![stored.to_owned()],
        "the stored state is exactly what Laya received"
    );
    assert_eq!(shadow["state_chars"], stored.chars().count() as i64);
}

/// @verify=LAYAF-1.1
#[tokio::test]
async fn two_tenants_with_the_same_request_keep_separate_shadow_rows_and_versions_append() {
    let db = migrated().await;
    let sha = "ab".repeat(32);
    let tenant_a = "018f3d5e-0000-7000-8000-000000000001";
    let tenant_b = "018f3d5e-0000-7000-8000-000000000002";
    let first = shadow_row(tenant_a, &sha, "small_safe_corroborated_v1");
    ledger::insert_shadow(&db.pool, &first)
        .await
        .expect("tenant A insert");
    let second = shadow_row(tenant_b, &sha, "small_safe_corroborated_v1");
    ledger::insert_shadow(&db.pool, &second)
        .await
        .expect("tenant B insert with the same fingerprint");
    assert_eq!(shadow_count(&db.pool).await, 2, "tenants do not collide");

    let mut updated = shadow_row(tenant_a, &sha, "small_safe_corroborated_v1");
    updated.laya_latency_ms = 99;
    ledger::insert_shadow(&db.pool, &updated)
        .await
        .expect("same-version update");
    assert_eq!(
        shadow_count(&db.pool).await,
        2,
        "same tenant + version updates in place"
    );
    let rows = wait_for_shadow_rows(&db.pool, 2).await;
    let tenant_a_row = rows
        .iter()
        .find(|row| row["tenant_id"] == tenant_a)
        .expect("tenant A row");
    assert_eq!(tenant_a_row["laya_latency_ms"], 99);

    let next_version = shadow_row(tenant_a, &sha, "small_safe_corroborated_v2");
    ledger::insert_shadow(&db.pool, &next_version)
        .await
        .expect("new rubric version");
    assert_eq!(
        shadow_count(&db.pool).await,
        3,
        "a new rubric version appends history instead of overwriting"
    );
}

#[tokio::test]
async fn a_streamed_request_writes_one_shadow_row() {
    let provider = stub_provider().await;
    let (laya, _handle) = laya_stub(LayaKind::Answer(0)).await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(state, stream_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    // Drain the body so the streamed ledger row is written.
    let _ = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("the stream body");

    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["small_safe_choice"], "small");
    assert_eq!(rows[0]["corroborating_choice"], "no_external_or_tools");
}

// ── LS-3 / LS-4: fail-open ──────────────────────────────────────────────────────────────────

#[tokio::test]
async fn a_hanging_laya_does_not_delay_the_completion() {
    let provider = stub_provider().await;
    let (laya, _handle) = laya_stub(LayaKind::Hang).await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
            ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "200"),
        ],
    )
    .await;
    let started = Instant::now();
    let response = send_request(state, tool_free_request()).await;
    let elapsed = started.elapsed();
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    // The stub hangs for 30 s; the shadow's own 200 ms timeout is the only bound in play, and the
    // handler never waits for either.
    assert!(
        elapsed < Duration::from_millis(1500),
        "the completion waited on the hanging classifier: {elapsed:?}"
    );

    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    assert_eq!(rows[0]["laya_error"], "timeout");
    assert_eq!(rows[0]["laya_answer"], Value::Null);
    assert_eq!(rows[0]["small_safe_choice"], Value::Null);
}

#[tokio::test]
async fn a_failing_laya_records_the_error_and_keeps_the_completion() {
    let provider = stub_provider().await;

    // Upstream 500.
    let (laya, _handle) = laya_stub(LayaKind::Down).await;
    let down_db = migrated().await;
    let state = shadow_state(
        down_db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let rows = wait_for_shadow_rows(&down_db.pool, 1).await;
    assert_eq!(rows[0]["laya_error"], "http_500");
    assert_eq!(
        one_ledger_row(&down_db.pool).await["served_provider"],
        "stub-openai"
    );

    // Nothing listening.
    let closed = closed_port().await;
    let closed_db = migrated().await;
    let state = shadow_state(
        closed_db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{closed}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let rows = wait_for_shadow_rows(&closed_db.pool, 1).await;
    assert_eq!(rows[0]["laya_error"], "connect");
}

// ── LS-5 / LS-6: the off switch and the bounds ──────────────────────────────────────────────

#[tokio::test]
async fn off_makes_no_call_and_writes_no_row() {
    let provider = stub_provider().await;
    let (laya, handle) = laya_stub(LayaKind::Answer(1)).await;
    let db = migrated().await;
    // The URL and token are configured, but the mode is absent (off): nothing may be dialled.
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(handle.hits(), 0);
    assert_eq!(shadow_count(&db.pool).await, 0);
    assert_eq!(
        one_ledger_row(&db.pool).await["served_provider"],
        "stub-openai"
    );
}

#[tokio::test]
async fn zero_sampling_skips_without_a_row() {
    let provider = stub_provider().await;

    // 0% sampling: a sampled-out request is never dialled.
    let (laya, handle) = laya_stub(LayaKind::Answer(1)).await;
    let zero_db = migrated().await;
    let state = shadow_state(
        zero_db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
            ("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "0"),
        ],
    )
    .await;
    let response = send_request(state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert_eq!(handle.hits(), 0, "a 0% sample made a call");
    assert_eq!(shadow_count(&zero_db.pool).await, 0);
}

/// @verify=LSR-2.1
#[tokio::test]
async fn a_full_permit_pool_admits_only_the_deterministic_subset() {
    let provider = stub_provider().await;

    // One permit, held for 400 ms by the first observation.
    let (laya, handle) = laya_stub(LayaKind::SlowAnswer(1)).await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_ROUTE_HINT", "shadow"),
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
            ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "2000"),
            ("INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY", "1"),
        ],
    )
    .await;
    let first = send_request(state.clone(), tool_free_request()).await;
    assert_eq!(first.status(), axum::http::StatusCode::OK);
    // Wait until the first observation is in flight and holding the only permit.
    for _ in 0..200 {
        if handle.hits() == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(handle.hits(), 1, "the first observation never started");

    // Pick two real prompts whose fingerprints fall on opposite sides of the overflow bucket.
    let selected_text = prompt_with_saturation_bucket(true);
    let skipped_text = prompt_with_saturation_bucket(false);
    let (selected_sha, selected_sample, selected_sat) = buckets_for_text(&selected_text);
    let (skipped_sha, skipped_sample, skipped_sat) = buckets_for_text(&skipped_text);
    assert!(selected_sat < SATURATION_WAIT_PERCENT);
    assert!(skipped_sat >= SATURATION_WAIT_PERCENT);
    assert!(selected_sample < 100 && skipped_sample < 100);

    // Sat at the handler: the selected request's task waits for the permit; the skipped one is
    // dropped deterministically at admission.
    let selected = send_request(state.clone(), tool_free_request_with_text(&selected_text)).await;
    assert_eq!(selected.status(), axum::http::StatusCode::OK);
    let skipped = send_request(state, tool_free_request_with_text(&skipped_text)).await;
    assert_eq!(skipped.status(), axum::http::StatusCode::OK);

    // Two rows, one per admitted request fingerprint: the first and the selected overflow one.
    let rows = wait_for_shadow_rows(&db.pool, 2).await;
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(shadow_count(&db.pool).await, 2);
    assert_eq!(handle.hits(), 2, "the selected request was not classified");
    let shas: Vec<String> = rows
        .iter()
        .map(|row| {
            row["request_sha256"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .collect();
    assert!(
        shas.contains(&selected_sha),
        "the selected request wrote no row"
    );
    assert!(
        !shas.contains(&skipped_sha),
        "the skipped request wrote a row"
    );
    assert!(
        rows.iter()
            .all(|row| row["small_safe_choice"] == "not_small")
    );
}

// ── observability: pod/version/model labels and the body-timeout error class ─────────────────

async fn metrics_text() -> String {
    let response = metrics::router()
        .oneshot(
            axum::http::Request::builder()
                .uri("/metrics")
                .body(axum::body::Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("metrics answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .expect("metrics body");
    String::from_utf8(bytes.to_vec()).expect("metrics body is UTF-8")
}

/// @verify=LSR-4.1
#[tokio::test]
async fn laya_metrics_carry_pod_version_model_and_error_labels() {
    // Install the process-wide recorder BEFORE the request records its metrics: a metrics call
    // made before any recorder is installed is dropped, so the scrape would miss the series.
    let _ = metrics::router();
    let provider = stub_provider().await;

    // One successful classification: the shadow family carries pod/version/model labels.
    let (laya, _handle) = laya_stub(LayaKind::Answer(1)).await;
    let ok_db = migrated().await;
    let ok_state = shadow_state(
        ok_db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
        ],
    )
    .await;
    let response = send_request(ok_state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let rows = wait_for_shadow_rows(&ok_db.pool, 1).await;
    assert_eq!(rows[0]["small_safe_choice"], "not_small");

    let exposition = metrics_text().await;
    let ok_line = exposition
        .lines()
        .find(|line| {
            line.starts_with("inference_router_laya_shadow_total{")
                && line.contains("outcome=\"ok\"")
                && line.contains("model=\"laya-english-0.4.2\"")
        })
        .unwrap_or_else(|| panic!("no labelled ok shadow series:\n{exposition}"));
    assert!(ok_line.contains("pod=\""), "pod label missing: {ok_line}");
    assert!(
        ok_line.contains("version=\""),
        "version label missing: {ok_line}"
    );
    assert!(
        !ok_line.contains("pod=\"\""),
        "pod label must be bounded non-empty: {ok_line}"
    );

    // A 200 whose body stalls past the classify timeout is `timeout`, not `invalid_body`.
    let (slow_body, _handle) = laya_stub(LayaKind::SlowBody).await;
    let timeout_db = migrated().await;
    let timeout_state = shadow_state(
        timeout_db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{slow_body}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
            ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "200"),
        ],
    )
    .await;
    let response = send_request(timeout_state, tool_free_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let rows = wait_for_shadow_rows(&timeout_db.pool, 1).await;
    assert_eq!(rows[0]["laya_error"], "timeout");

    let exposition = metrics_text().await;
    let error_line = exposition
        .lines()
        .find(|line| {
            line.starts_with("inference_router_laya_shadow_errors_total{")
                && line.contains("reason=\"timeout\"")
        })
        .unwrap_or_else(|| panic!("no timeout error series:\n{exposition}"));
    assert!(
        error_line.contains("pod=\"")
            && error_line.contains("version=\"")
            && error_line.contains("model=\""),
        "error series labels missing: {error_line}"
    );
    let invalid_body = exposition
        .lines()
        .filter(|line| {
            line.starts_with("inference_router_laya_shadow_errors_total{")
                && line.contains("reason=\"invalid_body\"")
                && line.contains("model=\"jev-latest\"")
        })
        .map(|line| {
            line.rsplit(' ')
                .next()
                .unwrap_or("0")
                .trim()
                .parse::<f64>()
                .unwrap_or(0.0)
        })
        .sum::<f64>();
    assert_eq!(
        invalid_body, 0.0,
        "a stalled body must not be counted as invalid_body"
    );
}

// ── extra CA certificate (INFERENCE_ROUTER_EXTRA_CA_CERT) ───────────────────────────────────

/// A throwaway self-signed certificate used only to prove a PEM CA file loads into the Laya
/// client; it is never a secret and authenticates nothing.
const TEST_CA_PEM: &str = "\
-----BEGIN CERTIFICATE-----
MIIBhDCCASmgAwIBAgIUaXL18Owb16FZMiKOLOti4FTDAtowCgYIKoZIzj0EAwIw
FzEVMBMGA1UEAwwMbGF5YS10ZXN0LWNhMB4XDTI2MTIxODA5NTk0MVoXDTM2MTIx
NTA5NTk0MVowFzEVMBMGA1UEAwwMbGF5YS10ZXN0LWNhMFkwEwYHKoZIzj0CAQYI
KoZIzj0DAQcDQgAEDLaGErQB31t+DdOdgZj+Tn7EHl73TaReNx11w5U18XmmVdi4
OORjUChxlyZur8bOgMP7ZFXNLVOPdAmmR8S28KNTMFEwHQYDVR0OBBYEFFYtJ9lx
1M2xz8YQvBgXOZOshTufMB8GA1UdIwQYMBaAFFYtJ9lx1M2xz8YQvBgXOZOshTuf
MA8GA1UdEwEB/wQFMAMBAf8wCgYIKoZIzj0EAwIDSQAwRgIhAJd6oohZ9OHbbDLt
D3viTJHcxu+N2e9WwXr0VgfvnqO1AiEAtNlaLBK7n2XB4DZqt9XeFNjiDk+rPT6v
Avi4eqWR6X8=
-----END CERTIFICATE-----
";

/// @verify=LSR-5.1
#[test]
fn extra_ca_cert_is_loaded_and_unset_keeps_defaults() {
    // Unset and blank keep the default public roots (no extra certificate loaded).
    let unset = Config::from_lookup(|_| None).expect("config");
    assert!(!LayaClient::from_config(&unset).extra_ca_loaded());
    let blank = Config::from_lookup(|key| {
        (key == "INFERENCE_ROUTER_EXTRA_CA_CERT").then(|| "   ".to_owned())
    })
    .expect("config");
    assert!(!LayaClient::from_config(&blank).extra_ca_loaded());

    // A readable PEM path is loaded and added to the client's roots.
    let path = std::env::temp_dir().join(format!(
        "laya-extra-ca-{}-{}.pem",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::write(&path, TEST_CA_PEM).expect("write the test CA");
    let path_text = path.to_string_lossy().into_owned();
    let loaded_config = Config::from_lookup(|key| {
        (key == "INFERENCE_ROUTER_EXTRA_CA_CERT").then(|| path_text.clone())
    })
    .expect("config");
    let loaded = LayaClient::from_config(&loaded_config);
    assert!(
        loaded.extra_ca_loaded(),
        "the extra CA certificate was not loaded"
    );

    // An unreadable path is logged and leaves the default roots; it never panics or fails boot.
    let missing = format!("{path_text}.missing");
    let missing_config = Config::from_lookup(|key| {
        (key == "INFERENCE_ROUTER_EXTRA_CA_CERT").then(|| missing.clone())
    })
    .expect("config");
    assert!(!LayaClient::from_config(&missing_config).extra_ca_loaded());

    let _ = std::fs::remove_file(&path);
}

// ── context-aware state and rubric ───────────────────────────────────────────────────────────

fn context_request(value: Value) -> ChatCompletionRequest {
    serde_json::from_value(value).expect("a request")
}

/// @verify=LAYA-CTX-1.1
#[test]
fn state_text_keeps_context_and_both_ends_of_the_current_message() {
    let long = format!("{}TAIL_QUESTION", "x".repeat(500));
    let request = context_request(json!({
        "messages": [
            {"role": "system", "content": "Follow repo rules"},
            {"role": "user", "content": "earlier"},
            {"role": "assistant", "content": "noted"},
            {"role": "user", "content": long}
        ]
    }));
    let state = state_text(&request, 200).expect("state");
    assert!(state.chars().count() <= 200);
    assert!(state.starts_with("system: Follow repo rules"));
    assert!(state.contains("TAIL_QUESTION"));
    assert!(state.contains('…'));
}

/// @verify=LAYA-CTX-1.2
#[test]
fn no_user_text_is_no_observation() {
    let system_only = context_request(json!({
        "messages": [{"role": "system", "content": "only a system prompt"}]
    }));
    assert_eq!(state_text(&system_only, 4000), None);
    let blank = context_request(json!({
        "messages": [{"role": "user", "content": "   "}]
    }));
    assert_eq!(state_text(&blank, 4000), None);
}

/// @verify=LAYA-CTX-2.1
#[test]
fn criteria_are_actionable_route_bands() {
    let body = request_body("jev-latest", "hello");
    let criteria = body["questions"]["small_safe"]["criteria"]
        .as_object()
        .expect("small_safe criteria");
    let text = serde_json::to_string(criteria).expect("criteria text");
    assert!(text.contains("small local model"));
    assert!(text.contains("primary reasoning model"));
    assert!(text.contains("external data"));
    assert!(text.contains("code"));
    let corroborating = body["questions"]["task_fit"]["criteria"]
        .as_object()
        .expect("task_fit criteria");
    let corr_text = serde_json::to_string(corroborating).expect("corroborating text");
    assert!(corr_text.contains("current facts"));
    assert!(corr_text.contains("tool"));
    assert!(corr_text.contains("multi-step work"));
}

/// @verify=LAYA-CTX-2.2
#[test]
fn the_binary_rubric_parses_probabilities_and_rejects_unknown_choices() {
    let answer = parse_answer(&json!({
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
                "probabilities": {"no_external_or_tools": 0.8, "needs_external_or_tools": 0.2},
                "confidence": 0.6
            }
        }
    }))
    .expect("parses");
    assert_eq!(answer.small_safe.choice, "small");
    assert!((answer.small_safe.margin - 0.8).abs() < 1e-9);
    assert!((answer.small_safe.confidence - 0.8).abs() < 1e-9);
    assert_eq!(answer.corroborating.choice, "no_external_or_tools");
    let invalid = parse_answer(&json!({
        "answers": {
            "small_safe": {
                "type": "choice",
                "probabilities": {"bogus": 0.9, "not_small": 0.1}
            },
            "task_fit": {
                "type": "choice",
                "probabilities": {"no_external_or_tools": 0.9, "needs_external_or_tools": 0.1}
            }
        }
    }));
    assert_eq!(invalid, Err(LayaError::InvalidChoice));
}

// ── LAYAF-1.3 calibration report ─────────────────────────────────────────────────────────────

/// @verify=LAYAF-1.3
#[tokio::test]
async fn the_calibration_report_counts_outcomes_and_sweeps_thresholds() {
    let db = migrated().await;
    let tenant = "018f3d5e-0000-7000-8000-000000000001";
    let mut answered = shadow_row(tenant, &"1".repeat(64), RUBRIC_VERSION);
    answered.small_safe_choice = Some("small".to_owned());
    answered.small_safe_probability = Some(0.9);
    answered.small_safe_margin = Some(0.8);
    answered.corroborating_choice = Some("no_external_or_tools".to_owned());
    answered.corroborating_probability = Some(0.8);
    answered.corroborating_margin = Some(0.6);
    ledger::insert_shadow(&db.pool, &answered)
        .await
        .expect("answered row");

    let mut abstain = shadow_row(tenant, &"2".repeat(64), RUBRIC_VERSION);
    abstain.laya_error = Some("abstain_top_probability".to_owned());
    ledger::insert_shadow(&db.pool, &abstain)
        .await
        .expect("abstain row");

    let mut error = shadow_row(tenant, &"3".repeat(64), RUBRIC_VERSION);
    error.laya_answer = None;
    error.laya_error = Some("timeout".to_owned());
    ledger::insert_shadow(&db.pool, &error)
        .await
        .expect("error row");

    let mut skip = shadow_row(tenant, &"4".repeat(64), RUBRIC_VERSION);
    skip.laya_answer = None;
    skip.laya_error = None;
    skip.called_laya = false;
    skip.skip_reason = Some("sampled_out".to_owned());
    ledger::insert_shadow(&db.pool, &skip)
        .await
        .expect("skip row");

    let script = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("scripts/laya-calibration-report.sql"),
    )
    .expect("read calibration script");
    sqlx::raw_sql(sqlx::AssertSqlSafe(script.as_str()))
        .execute(&db.pool)
        .await
        .expect("the calibration report runs");

    let (answered_count, abstain_count, error_count, skip_count): (i64, i64, i64, i64) =
        sqlx::query_as(
            "SELECT count(*) FILTER (WHERE laya_error IS NULL AND skip_reason IS NULL),
                    count(*) FILTER (WHERE laya_error LIKE 'abstain_%'),
                    count(*) FILTER (WHERE laya_error IS NOT NULL AND laya_error NOT LIKE 'abstain_%'),
                    count(*) FILTER (WHERE skip_reason IS NOT NULL)
               FROM inference_laya_shadow",
        )
        .fetch_one(&db.pool)
        .await
        .expect("outcome counts");
    assert_eq!(
        (answered_count, abstain_count, error_count, skip_count),
        (1, 1, 1, 1)
    );

    let sweep: Vec<(i64, i64)> = sqlx::query_as(
        "SELECT threshold::text::float8::int8,
                count(*) FILTER (WHERE agree AND probability >= threshold)
           FROM (SELECT 0.8::float8 AS threshold,
                        (small_safe_choice = 'small'
                         AND corroborating_choice = 'no_external_or_tools') AS agree,
                        least(small_safe_probability, corroborating_probability) AS probability
                   FROM inference_laya_shadow
                  WHERE laya_answer IS NOT NULL) s
          GROUP BY threshold",
    )
    .fetch_all(&db.pool)
    .await
    .expect("threshold sweep");
    assert_eq!(sweep.len(), 1);
    assert_eq!(sweep[0].1, 1, "the answered row clears the 0.8 sweep");
}

// ── LAYAF-4.1 retention ──────────────────────────────────────────────────────────────────────

/// @verify=LAYAF-4.1
#[tokio::test]
async fn retention_purges_expired_shadow_and_quality_rows_and_keeps_policy_history() {
    let db = migrated().await;
    let tenant = "018f3d5e-0000-7000-8000-000000000001";
    let old = shadow_row(tenant, &"a".repeat(64), RUBRIC_VERSION);
    ledger::insert_shadow(&db.pool, &old)
        .await
        .expect("old shadow row");
    let new = shadow_row(tenant, &"b".repeat(64), RUBRIC_VERSION);
    ledger::insert_shadow(&db.pool, &new)
        .await
        .expect("new shadow row");
    sqlx::query(
        "UPDATE inference_laya_shadow SET created_at = now() - interval '100 days'
          WHERE request_sha256 = $1",
    )
    .bind("a".repeat(64))
    .execute(&db.pool)
    .await
    .expect("age the old shadow row");

    let mut old_sample = QualitySample::new(
        Uuid::parse_str(tenant).expect("tenant"),
        conveyor_inference_router::laya::TrafficClass::ToolFreeShort,
        "c".repeat(64),
        QualityArm::Control,
    );
    old_sample.response_text = Some("old".to_owned());
    let _ = quality::insert_quality_sample(&db.pool, &old_sample)
        .await
        .expect("old quality row");
    let mut new_sample = QualitySample::new(
        Uuid::parse_str(tenant).expect("tenant"),
        conveyor_inference_router::laya::TrafficClass::ToolFreeShort,
        "d".repeat(64),
        QualityArm::Control,
    );
    new_sample.response_text = Some("new".to_owned());
    let _ = quality::insert_quality_sample(&db.pool, &new_sample)
        .await
        .expect("new quality row");
    sqlx::query(
        "UPDATE inference_quality_sample SET created_at = now() - interval '100 days'
          WHERE request_sha256 = $1",
    )
    .bind("c".repeat(64))
    .execute(&db.pool)
    .await
    .expect("age the old quality row");

    let policy = conveyor_inference_router::laya_policy::LayaPolicy::shadow_default(
        Uuid::parse_str(tenant).expect("tenant"),
        conveyor_inference_router::laya::TrafficClass::ToolFreeShort,
    );
    conveyor_inference_router::laya_policy::store_policy(&db.pool, &policy)
        .await
        .expect("policy and history");

    let (shadow_deleted, quality_deleted) = ledger::purge_laya_retention(&db.pool, 90)
        .await
        .expect("retention");
    assert_eq!(shadow_deleted, 1);
    assert_eq!(quality_deleted, 1);
    assert_eq!(
        shadow_count(&db.pool).await,
        1,
        "the newer shadow row stays"
    );
    let samples: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_quality_sample")
        .fetch_one(&db.pool)
        .await
        .expect("count quality rows");
    assert_eq!(samples, 1, "the newer quality row stays");
    let history: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_laya_policy_history")
        .fetch_one(&db.pool)
        .await
        .expect("count policy history");
    assert_eq!(history, 1, "policy history is never purged");
}

// ── layagolive.state: laya_state_v3 class budgets and honest accounting ───────────────────────

/// @verify=layagolive.state
/// @verify=layastate.accounting
/// @verify=layacap.regression
#[tokio::test]
async fn state_v3_class_budgets_and_honest_accounting() {
    let tools = |count: usize, prefix: &str| -> Vec<Value> {
        (0..count)
            .map(|index| {
                json!({
                    "type": "function",
                    "function": {
                        "name": format!("{prefix}_{index:03}"),
                        "description": "description that must never enter the classifier state ".repeat(20),
                        "parameters": {
                            "type": "object",
                            "properties": {"id": {"type": "string"}}
                        }
                    }
                })
            })
            .collect()
    };

    // 134 tools: names-only section within 768 chars, schema omission is not truncation.
    let request_134: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": "latest question"}],
        "tools": tools(134, "tool")
    }))
    .expect("request");
    let built_134 = build_state_for(&request_134, TrafficClass::ToolBearing, 16384, 4096)
        .expect("134-tool state");
    assert!(built_134.text.contains("tools=134: tool_000"));
    assert!(!built_134.text.contains("description that must never enter"));
    assert!(!built_134.text.contains("parameters"));
    assert!(built_134.chars <= 6144);
    assert!(
        built_134.truncated,
        "134 tool names exceed the 768-char tools cap"
    );
    assert!(built_134.dropped_tokens > 0);
    assert!(
        !built_134.text.contains('{'),
        "tool parameter JSON must not enter the state"
    );
    let full_134 = format!(
        "tools=134: {}\nlatest question",
        (0..134)
            .map(|index| format!("tool_{index:03}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert_eq!(
        built_134.dropped_tokens,
        (full_134.chars().count() - built_134.chars).div_ceil(4),
        "dropped tokens track the chars actually cut from the names-only state"
    );
    assert!(
        !built_134
            .text
            .contains(&full_134[..full_134.find("latest question").unwrap() - 1]),
        "the overlong tool name list was cut"
    );

    // A tool with no JSON schema still renders only its count and name.
    let no_json: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": "ping"}],
        "tools": [{
            "type": "function",
            "function": {"name": "ping", "description": "drop this", "parameters": {}}
        }]
    }))
    .expect("no-json request");
    let built_no_json =
        build_state_for(&no_json, TrafficClass::ToolBearing, 4096, 1024).expect("no-json state");
    assert!(built_no_json.text.contains("tools=1: ping"));
    assert!(!built_no_json.text.contains("drop this"));
    assert!(!built_no_json.text.contains('{'));
    assert!(!built_no_json.truncated);

    // 149 tools with oversized context and current message: per-class caps and total budget hold.
    let request_149: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": format!("SYSTEM_HEAD{}", "s".repeat(3000))},
            {"role": "user", "content": "earlier"},
            {"role": "assistant", "content": "noted"},
            {"role": "user", "content": format!("LATEST_HEAD{}LATEST_TAIL", "z".repeat(5000))}
        ],
        "tools": tools(149, "very_long_tool_name_prefix")
    }))
    .expect("request");
    let built_149 = build_state_for(&request_149, TrafficClass::ToolBearing, 16384, 4096)
        .expect("149-tool state");
    assert!(built_149.text.contains("tools=149: "));
    assert!(!built_149.text.contains("description that must never enter"));
    assert!(!built_149.text.contains("parameters"));
    assert!(built_149.text.starts_with("system: SYSTEM_HEAD"));
    assert!(built_149.text.contains("LATEST_TAIL"));
    assert!(built_149.chars <= 6144);
    assert!(built_149.truncated);

    // A single tool with a 3000-char message still enforces the 2304-char current-message cap
    // even though the whole state would fit inside the 6144-character budget.
    let single_tool: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": format!("HEAD{}TAIL", "m".repeat(2990))}],
        "tools": [{
            "type": "function",
            "function": {"name": "lookup", "description": "drop", "parameters": {}}
        }]
    }))
    .expect("single-tool request");
    let built_single = build_state_for(&single_tool, TrafficClass::ToolBearing, 16384, 4096)
        .expect("single-tool state");
    assert!(built_single.text.contains("tools=1: lookup"));
    assert!(built_single.text.contains("HEAD"));
    assert!(built_single.text.contains("TAIL"));
    assert!(
        built_single.truncated,
        "the 2304-char current cap was bypassed"
    );
    let tools_len = "tools=1: lookup".chars().count();
    let full_single_chars = tools_len + 1 + 2998;
    let kept_single_chars = tools_len + 1 + 2304;
    assert_eq!(built_single.chars, kept_single_chars);
    assert_eq!(
        built_single.dropped_tokens,
        (full_single_chars - kept_single_chars).div_ceil(4)
    );
    let message_part = built_single
        .text
        .split_once("tools=1: lookup\n")
        .expect("tools line precedes the current message")
        .1;
    assert_eq!(message_part.chars().count(), 2304);

    // Tool-free short: a 3500-char message exceeds the 3072-char cap while still fitting 4096.
    let short_long_message: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": format!("SHORT_HEAD{}SHORT_TAIL", "q".repeat(3480))}]
    }))
    .expect("short long-message request");
    let built_short_long = build_state_for(
        &short_long_message,
        TrafficClass::ToolFreeShort,
        16384,
        4096,
    )
    .expect("short long-message state");
    assert!(built_short_long.truncated);
    assert!(built_short_long.dropped_tokens > 0);
    assert!(built_short_long.chars <= 3072);
    assert!(built_short_long.text.contains("SHORT_HEAD"));
    assert!(built_short_long.text.contains("SHORT_TAIL"));
    assert_eq!(built_short_long.chars, 3072);
    assert_eq!(
        built_short_long.dropped_tokens,
        (3500 - 3072usize).div_ceil(4)
    );

    // Tool-free long: a 5018-char message exceeds the raised 4608-char cap and is cut honestly
    // within the 6144-character total budget.
    let long_long_message: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": format!("LONG_HEAD{}LONG_TAIL", "w".repeat(5000))}]
    }))
    .expect("long long-message request");
    let built_long_message =
        build_state_for(&long_long_message, TrafficClass::ToolFreeLong, 16384, 4096)
            .expect("long long-message state");
    assert!(built_long_message.truncated);
    assert!(built_long_message.dropped_tokens > 0);
    assert!(built_long_message.chars <= 6144);
    assert!(built_long_message.text.contains("LONG_HEAD"));
    assert!(built_long_message.text.contains("LONG_TAIL"));
    assert_eq!(built_long_message.chars, 4608);
    assert_eq!(
        built_long_message.dropped_tokens,
        (5018 - 4608usize).div_ceil(4)
    );

    // Tool-free context has no fixed 1024-char cap: full context + current <= 6144 stays whole.
    let long_context_short_current: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": format!("CTX_HEAD{}CTX_TAIL", "c".repeat(1500))},
            {"role": "user", "content": "hi"}
        ]
    }))
    .expect("long context request");
    let built_context = build_state_for(
        &long_context_short_current,
        TrafficClass::ToolFreeLong,
        16384,
        4096,
    )
    .expect("long context state");
    assert!(
        !built_context.truncated,
        "a 1500-char context fits the 6144-char budget whole"
    );
    assert_eq!(built_context.dropped_tokens, 0);
    assert_eq!(built_context.chars, 1527);
    assert!(built_context.text.contains("CTX_HEAD"));
    assert!(built_context.text.contains("CTX_TAIL"));
    assert!(built_context.text.ends_with("\nhi"));

    // Tool-free short is natural (no cuts); tool-free long caps context and latest message.
    let short: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": "hello"}]
    }))
    .expect("short request");
    let built_short =
        build_state_for(&short, TrafficClass::ToolFreeShort, 4096, 1024).expect("short state");
    assert_eq!(built_short.text, "hello");
    assert!(!built_short.truncated);
    assert_eq!(built_short.dropped_tokens, 0);

    let long: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": format!("system {}", "s".repeat(3000))},
            {"role": "user", "content": format!("LATEST_HEAD{}LATEST_TAIL", "z".repeat(5000))}
        ]
    }))
    .expect("long request");
    let built_long =
        build_state_for(&long, TrafficClass::ToolFreeLong, 4096, 1024).expect("long state");
    assert!(built_long.chars <= 4096);
    assert!(built_long.truncated);
    assert!(built_long.text.starts_with("system: system "));
    assert!(built_long.text.contains("LATEST_TAIL"));

    // Both truncation sources: router cut and bridge-reported cut both set truncated.
    let model_cut = parse_answer(&json!({
        "model": "laya-english-0.4.2",
        "answers": {
            "small_safe": {"type": "choice", "probabilities": {"small": 0.9, "not_small": 0.1}},
            "task_fit": {"type": "choice", "probabilities": {"no_external_or_tools": 0.9, "needs_external_or_tools": 0.1}}
        },
        "usage": {"state_tokens": 400, "state_tokens_used": 33, "state_tokens_dropped": 4}
    }))
    .expect("truncated answer");
    assert!(model_cut.truncated);
    assert_eq!(model_cut.state_tokens_used, Some(33));
    assert_eq!(model_cut.state_tokens_dropped, Some(4));

    // Recorded shadow accounting: state_tokens is the bridge's state_tokens_used, router drops
    // live in state_tokens_router_dropped, model drops stay null when the bridge reports none.
    let provider = stub_provider().await;
    let (laya, _handle) = laya_stub(LayaKind::Answer(0)).await;
    let db = migrated().await;
    let state = shadow_state(
        db.pool.clone(),
        provider,
        &[
            ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
            ("INFERENCE_ROUTER_LAYA_URL", &format!("http://{laya}")),
            ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-licence-token"),
            ("INFERENCE_ROUTER_LAYA_MAX_STATE_TOKENS", "16"),
        ],
    )
    .await;
    let long_text = format!("{}TAIL_QUESTION", "x".repeat(600));
    let response = send_request(state, tool_free_request_with_text(&long_text)).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    let shadow = &rows[0];
    assert_eq!(shadow["prompt_version"], "laya_state_v3");
    assert_eq!(
        shadow["state_tokens"], 17,
        "tokens actually used come from state_tokens_used"
    );
    assert_eq!(shadow["laya_answer"]["state_tokens_original"], 400);
    assert!(
        shadow["state_tokens_router_dropped"].as_i64().unwrap_or(0) > 0,
        "router cuts are recorded separately: {shadow}"
    );
    assert_eq!(shadow["state_tokens_dropped"], Value::Null);
    assert_eq!(shadow["truncated"], Value::Bool(true));
}

// ── layastate: dynamic laya_state_v3 context sizing ─────────────────────────────────────────

/// @verify=layastate.toolfree_fit
#[test]
fn state_v3_tool_free_fits_whole_context() {
    let context = format!("SYSTEM_RULES_START{}SYSTEM_RULES_END", "c".repeat(3000));

    let short: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": context.clone()},
            {"role": "user", "content": "summarize this"}
        ]
    }))
    .expect("short request");
    let expected = format!("system: {context}\nsummarize this");
    let built =
        build_state_for(&short, TrafficClass::ToolFreeShort, 16384, 4096).expect("short state");
    assert!(expected.chars().count() <= 4096);
    assert_eq!(
        built.text, expected,
        "full context and current are preserved"
    );
    assert_eq!(built.chars, expected.chars().count());
    assert_eq!(built.tokens, expected.chars().count().div_ceil(4));
    assert_eq!(built.dropped_tokens, 0);
    assert!(!built.truncated);
    assert!(built.text.contains("SYSTEM_RULES_START"));
    assert!(built.text.contains("SYSTEM_RULES_END"));
    assert!(built.text.ends_with("summarize this"));

    // tool_free_long fits whole too when its context + current stay within 4096.
    let long_current = format!("LONG_CURRENT_HEAD{}LONG_CURRENT_TAIL", "u".repeat(880));
    let long: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": context.clone()},
            {"role": "user", "content": long_current.clone()}
        ]
    }))
    .expect("long request");
    let expected_long = format!("system: {context}\n{long_current}");
    assert!(expected_long.chars().count() <= 4096);
    let built_long =
        build_state_for(&long, TrafficClass::ToolFreeLong, 16384, 4096).expect("long state");
    assert_eq!(built_long.text, expected_long);
    assert_eq!(built_long.chars, expected_long.chars().count());
    assert_eq!(built_long.dropped_tokens, 0);
    assert!(!built_long.truncated);
}

/// @verify=layacap.toolfree_long_fits — a long tool-free conversation inside the raised budget
/// is kept whole; overflow past the raised budget truncates honestly.
#[test]
fn state_v3_tool_free_long_fits_raised_budget() {
    let context = format!("SYSTEM_RULES_START{}SYSTEM_RULES_END", "c".repeat(3000));
    let current = format!("LONG_CURRENT_HEAD{}LONG_CURRENT_TAIL", "u".repeat(1800));
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": context.clone()},
            {"role": "user", "content": current.clone()}
        ]
    }))
    .expect("raised-budget request");
    let expected = format!("system: {context}\n{current}");
    let full_chars = expected.chars().count();
    assert!(
        full_chars > 4096 && full_chars <= 6144,
        "fixture length {full_chars} must exceed the old 4096 cap and fit the raised budget"
    );
    let built = build_state_for(&request, TrafficClass::ToolFreeLong, 6144, 1536)
        .expect("raised-budget state");
    assert_eq!(
        built.text, expected,
        "full context and current are preserved"
    );
    assert_eq!(built.chars, full_chars);
    assert_eq!(built.dropped_tokens, 0);
    assert!(!built.truncated);

    let over_current = format!("OVER_HEAD{}OVER_TAIL", "v".repeat(5000));
    let over: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": context.clone()},
            {"role": "user", "content": over_current.clone()}
        ]
    }))
    .expect("overflow request");
    let full_over = format!("system: {context}\n{over_current}");
    let built_over =
        build_state_for(&over, TrafficClass::ToolFreeLong, 6144, 1536).expect("overflow state");
    assert!(built_over.truncated);
    assert_eq!(built_over.chars, 6144);
    assert!(built_over.text.contains("OVER_HEAD"));
    assert!(built_over.text.contains("OVER_TAIL"));
    assert!(built_over.text.contains('…'));
    assert_eq!(
        built_over.dropped_tokens,
        (full_over.chars().count() - 6144).div_ceil(4)
    );
}

/// @verify=layacap.ceiling — the raised state cap stays inside laya-serve's 8192-position window.
#[test]
fn state_v3_raised_cap_inside_laya_window() {
    const RAISED_STATE_TOTAL_CHARS: usize = 6144;
    const QUESTION_HEAD_TOKENS: usize = 120;
    const LAYA_WINDOW_POSITIONS: usize = 8192;
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": format!("CTX_START{}CTX_END", "c".repeat(6000))},
            {"role": "user", "content": format!("CUR_START{}CUR_END", "u".repeat(6000))}
        ]
    }))
    .expect("ceiling request");
    let built = build_state_for(&request, TrafficClass::ToolFreeLong, usize::MAX, usize::MAX)
        .expect("ceiling state");
    assert_eq!(built.chars, RAISED_STATE_TOTAL_CHARS);
    assert_eq!(built.tokens, RAISED_STATE_TOTAL_CHARS / 4);
    // Worst-case tokenisation is one token per state character plus the question head.
    let worst_case_tokens = built.chars + QUESTION_HEAD_TOKENS;
    assert!(
        worst_case_tokens < LAYA_WINDOW_POSITIONS,
        "raised state cap plus the question head must stay inside the 8192-position window"
    );
    let default_budget = build_state_for(&request, TrafficClass::ToolFreeLong, 6144, 1536)
        .expect("default-budget state");
    assert_eq!(default_budget.chars, RAISED_STATE_TOTAL_CHARS);
    assert_eq!(default_budget.tokens, 1536);
}

/// @verify=layastate.toolfree_overflow
#[test]
fn state_v3_tool_free_truncates_only_on_overflow() {
    // A 3000-char short user message fits under the 3072-char cap whole: no truncation.
    let fits = format!("SHORT_HEAD{}SHORT_TAIL", "q".repeat(2980));
    assert_eq!(fits.chars().count(), 3000);
    let fit_request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": fits.clone()}]
    }))
    .expect("fit request");
    let built_fit =
        build_state_for(&fit_request, TrafficClass::ToolFreeShort, 16384, 4096).expect("fit state");
    assert_eq!(built_fit.text, fits);
    assert_eq!(built_fit.chars, 3000);
    assert_eq!(built_fit.dropped_tokens, 0);
    assert!(!built_fit.truncated);

    // A 3500-char short message exceeds the 3072-char cap and is cut honestly.
    let over = format!("SHORT_HEAD{}SHORT_TAIL", "q".repeat(3480));
    assert_eq!(over.chars().count(), 3500);
    let over_request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": over.clone()}]
    }))
    .expect("over request");
    let built_over = build_state_for(&over_request, TrafficClass::ToolFreeShort, 16384, 4096)
        .expect("over state");
    assert!(built_over.truncated);
    assert_eq!(built_over.chars, 3072);
    assert!(built_over.text.contains("SHORT_HEAD"));
    assert!(built_over.text.contains("SHORT_TAIL"));
    assert_eq!(built_over.dropped_tokens, (3500 - 3072usize).div_ceil(4));

    // tool_free_long overflow: current keeps its raised 4608 cap and context gets the remainder
    // within the 6144-character total.
    let system = format!("SYSTEM_START{}SYSTEM_END", "s".repeat(3000));
    let current = format!("CURRENT_HEAD{}CURRENT_TAIL", "z".repeat(5000));
    let long_request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": system.clone()},
            {"role": "user", "content": current.clone()}
        ]
    }))
    .expect("long request");
    let full = format!("system: {system}\n{current}");
    let built_long = build_state_for(&long_request, TrafficClass::ToolFreeLong, 16384, 4096)
        .expect("long state");
    assert!(built_long.truncated);
    assert_eq!(built_long.chars, 6144);
    assert!(built_long.text.starts_with("system: SYSTEM_START"));
    assert!(built_long.text.contains("CURRENT_HEAD"));
    assert!(built_long.text.ends_with("CURRENT_TAIL"));
    assert_eq!(
        built_long.dropped_tokens,
        (full.chars().count() - 6144).div_ceil(4)
    );
    let (context_part, current_part) = built_long
        .text
        .rsplit_once('\n')
        .expect("context and current are separated");
    assert_eq!(current_part.chars().count(), 4608);
    assert_eq!(context_part.chars().count(), 6144 - 1 - 4608);
}

/// @verify=layastate.toolbearing_fit
#[test]
fn state_v3_tool_bearing_fits_whole_with_context() {
    let context = format!("SYSTEM_HEAD{}SYSTEM_TAIL", "c".repeat(3000));
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": context.clone()},
            {"role": "user", "content": "look up the record"}
        ],
        "tools": [
            {
                "type": "function",
                "function": {
                    "name": "lookup",
                    "description": "Fetch one record description that must never enter ".repeat(20),
                    "parameters": {"type": "object", "properties": {"id": {"type": "string"}}}
                }
            },
            {
                "type": "function",
                "function": {
                    "name": "fetch",
                    "description": "Fetch two records description that must never enter ".repeat(20),
                    "parameters": {"type": "object", "properties": {"id": {"type": "string"}}}
                }
            }
        ]
    }))
    .expect("tool-bearing request");
    let expected = format!("system: {context}\ntools=2: lookup, fetch\nlook up the record");
    assert!(expected.chars().count() <= 4096);
    let built = build_state_for(&request, TrafficClass::ToolBearing, 16384, 4096)
        .expect("tool-bearing state");
    assert_eq!(built.text, expected);
    assert!(built.chars <= 6144);
    assert_eq!(built.dropped_tokens, 0);
    assert!(!built.truncated, "omitted tool schemas are not truncation");
    assert!(!built.text.contains("description that must never enter"));
    assert!(!built.text.contains("parameters"));
    assert!(!built.text.contains('{'));
}

/// @verify=layastate.toolbearing_cap
#[test]
fn state_v3_tool_bearing_caps_names_and_overflow() {
    let tools = |count: usize, prefix: &str| -> Vec<Value> {
        (0..count)
            .map(|index| {
                json!({
                    "type": "function",
                    "function": {
                        "name": format!("{prefix}_{index:03}"),
                        "description": "description that must never enter the classifier state ".repeat(20),
                        "parameters": {
                            "type": "object",
                            "properties": {"id": {"type": "string"}}
                        }
                    }
                })
            })
            .collect()
    };

    // 134 tool names still cap at 768 chars and set truncated with honest dropped tokens.
    let request_134: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [{"role": "user", "content": "latest question"}],
        "tools": tools(134, "tool")
    }))
    .expect("134-tool request");
    let built_134 = build_state_for(&request_134, TrafficClass::ToolBearing, 16384, 4096)
        .expect("134-tool state");
    let full_134 = format!(
        "tools=134: {}\nlatest question",
        (0..134)
            .map(|index| format!("tool_{index:03}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert!(built_134.truncated);
    assert_eq!(built_134.chars, 768 + 1 + "latest question".len());
    assert_eq!(
        built_134.dropped_tokens,
        (full_134.chars().count() - built_134.chars).div_ceil(4)
    );
    assert!(built_134.text.contains("tools=134: tool_000"));
    assert!(!built_134.text.contains("description that must never enter"));
    assert!(!built_134.text.contains("parameters"));
    assert!(!built_134.text.contains('{'));

    // 149 tools with oversize context and current: tools 768, current 2304, context remainder.
    let system = format!("SYSTEM_HEAD{}", "s".repeat(3000));
    let current = format!("LATEST_HEAD{}LATEST_TAIL", "z".repeat(5000));
    let request_149: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "m",
        "messages": [
            {"role": "system", "content": system.clone()},
            {"role": "user", "content": "earlier"},
            {"role": "assistant", "content": "noted"},
            {"role": "user", "content": current.clone()}
        ],
        "tools": tools(149, "very_long_tool_name_prefix")
    }))
    .expect("149-tool request");
    let built_149 = build_state_for(&request_149, TrafficClass::ToolBearing, 16384, 4096)
        .expect("149-tool state");
    let context = format!("system: {system}\nuser: earlier\nassistant: noted");
    let tools_149 = format!(
        "tools=149: {}",
        (0..149)
            .map(|index| format!("very_long_tool_name_prefix_{index:03}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let full_149 = format!("{context}\n{tools_149}\n{current}");
    assert!(built_149.truncated);
    assert_eq!(built_149.chars, 6124);
    assert_eq!(
        built_149.dropped_tokens,
        (full_149.chars().count() - 6124).div_ceil(4)
    );
    assert!(built_149.text.starts_with("system: SYSTEM_HEAD"));
    assert!(built_149.text.contains("LATEST_TAIL"));
    assert!(built_149.text.contains("tools=149: "));
    assert!(!built_149.text.contains("description that must never enter"));
    assert!(!built_149.text.contains("parameters"));
    assert!(!built_149.text.contains('{'));
    let (context_part, rest) = built_149
        .text
        .split_once("\ntools=149: ")
        .expect("context precedes the tools line");
    assert_eq!(context_part.chars().count(), 3050);
    assert_eq!(format!("tools=149: {rest}").chars().count(), 768 + 1 + 2304);
}
