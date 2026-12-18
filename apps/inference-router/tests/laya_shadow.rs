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

mod common;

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
    LayaClient, LayaError, SATURATION_WAIT_PERCENT, parse_answer, request_body, request_sha,
    sampling_bucket, saturation_bucket, state_text,
};
use conveyor_inference_router::ledger::{self, ShadowRow};
use conveyor_inference_router::metrics;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;

const CALLER_TENANT: &str = "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55";

// ── stubs ─────────────────────────────────────────────────────────────────────────────────────

/// What the Laya stub does with a classify call.
#[derive(Clone, Copy)]
enum LayaKind {
    /// Answer `score` (0-based) after a short, realistic delay.
    Answer(i64),
    /// Answer `score` (0-based) after holding the request for 400 ms (for a saturated pool).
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
}

impl LayaHandle {
    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }

    fn authorizations(&self) -> Vec<String> {
        self.auth.lock().expect("stub auth").clone()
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
        assert!(
            body.get("state").and_then(Value::as_str).is_some(),
            "the shadow must send a state: {body}"
        );
        match handle.kind {
            LayaKind::Answer(level) | LayaKind::SlowAnswer(level) => {
                let delay = if matches!(handle.kind, LayaKind::SlowAnswer(_)) {
                    400
                } else {
                    10
                };
                tokio::time::sleep(Duration::from_millis(delay)).await;
                // The LIVE shape: a float expected-level `score` plus the level distribution
                // (the parser takes the argmax; the fake must put it on `level`).
                let (score, probabilities) = match level {
                    0 => (0.1, json!({"0": 0.8, "1": 0.1, "2": 0.1})),
                    1 => (0.9, json!({"0": 0.1, "1": 0.8, "2": 0.1})),
                    _ => (1.9, json!({"0": 0.1, "1": 0.1, "2": 0.8})),
                };
                Json(json!({
                    "model": "laya-english-0.4.2",
                    "answers": {
                        "complexity": {
                            "type": "score",
                            "score": score,
                            "legend": {
                                "0": "a short, simple answer from general knowledge",
                                "1": "careful multi-step reasoning, with no external data",
                                "2": "external lookup, current facts, or tool use"
                            },
                            "probabilities": probabilities,
                            "confidence": 0.8
                        }
                    },
                    "usage": {"input_tokens": 12, "output_tokens": 0}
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
                {"type": "function", "function": {"name": "lookup", "parameters": {}}},
                {"type": "function", "function": {"name": "fetch", "parameters": {}}}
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

    // Shadow: the same request, a Laya that answers level 2, the same provider.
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
    assert_eq!(shadow["laya_level"], 2);
    assert_eq!(shadow["laya_error"], Value::Null);
    assert_eq!(shadow["laya_confidence"], 0.8);
    assert_eq!(shadow["laya_probabilities"]["1"], 0.8);
    assert_eq!(shadow["laya_model"], "laya-english-0.4.2");
    assert_eq!(shadow["route_hint"], "tier-small");
    assert_eq!(shadow["route_hint_reason"], "short_prompt");
    assert_eq!(shadow["tenant_id"], CALLER_TENANT);
    // The join key: the shadow row's fingerprint is the ledger row's own.
    assert_eq!(shadow["request_sha256"], row["request_sha256"]);

    assert_eq!(handle.hits(), 1);
    assert_eq!(
        handle.authorizations(),
        vec!["Bearer test-licence-token".to_owned()]
    );
}

/// @verify=LSR-3.1
#[tokio::test]
async fn a_tool_bearing_request_records_a_tool_abstain_row_without_a_laya_call() {
    let provider = stub_provider().await;
    let (laya, handle) = laya_stub(LayaKind::Answer(1)).await;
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

    // The structured abstain row replaces the old no-row path; Laya is never dialled.
    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    assert_eq!(rows.len(), 1);
    let shadow = &rows[0];
    assert_eq!(shadow["laya_error"], "abstain_tools");
    assert_eq!(shadow["laya_level"], Value::Null);
    assert_eq!(shadow["laya_probabilities"], Value::Null);
    assert_eq!(shadow["laya_confidence"], Value::Null);
    assert_eq!(shadow["laya_latency_ms"], 0);
    assert_eq!(shadow["tool_count"], 2);
    assert_eq!(shadow["tool_names"], json!(["lookup", "fetch"]));
    assert_eq!(shadow["route_hint"], "tier-medium");
    assert_eq!(shadow["route_hint_reason"], "tools");
    assert_eq!(shadow["tenant_id"], CALLER_TENANT);
    assert_eq!(handle.hits(), 0, "a tool-bearing request was classified");

    let row = one_ledger_row(&db.pool).await;
    assert_eq!(row["route_hint"], "tier-medium");
    assert_eq!(row["route_hint_reason"], "tools");
    assert_eq!(shadow["request_sha256"], row["request_sha256"]);
}

/// @verify=LSR-1.1
#[tokio::test]
async fn the_same_request_updates_one_shadow_row_to_the_latest_answer() {
    let db = migrated().await;
    let sha = "ab".repeat(32);
    let first = ShadowRow {
        request_sha256: sha.clone(),
        tenant_id: None,
        route_hint: Some("tier-small".to_owned()),
        route_hint_reason: Some("short_prompt".to_owned()),
        laya_level: Some(1),
        laya_probabilities: Some(json!({"0": 0.9, "1": 0.1, "2": 0.0})),
        laya_confidence: Some(0.9),
        laya_latency_ms: 12,
        laya_error: None,
        laya_model: "laya-english-0.4.1".to_owned(),
        tool_count: None,
        tool_names: None,
    };
    ledger::insert_shadow(&db.pool, &first)
        .await
        .expect("first insert");
    let second = ShadowRow {
        request_sha256: sha.clone(),
        tenant_id: None,
        route_hint: Some("tier-small".to_owned()),
        route_hint_reason: Some("short_prompt".to_owned()),
        laya_level: Some(3),
        laya_probabilities: Some(json!({"0": 0.05, "1": 0.05, "2": 0.9})),
        laya_confidence: Some(0.85),
        laya_latency_ms: 40,
        laya_error: None,
        laya_model: "laya-english-0.4.2".to_owned(),
        tool_count: None,
        tool_names: None,
    };
    ledger::insert_shadow(&db.pool, &second)
        .await
        .expect("second insert");

    assert_eq!(
        shadow_count(&db.pool).await,
        1,
        "one row per request_sha256"
    );
    let rows = wait_for_shadow_rows(&db.pool, 1).await;
    assert_eq!(rows[0]["laya_level"], 3, "latest answer wins");
    assert_eq!(rows[0]["laya_latency_ms"], 40);
    assert_eq!(rows[0]["laya_model"], "laya-english-0.4.2");
    assert_eq!(rows[0]["laya_probabilities"]["2"], 0.9);
    assert_eq!(rows[0]["laya_error"], Value::Null);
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
    assert_eq!(rows[0]["laya_level"], 1);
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
    assert_eq!(rows[0]["laya_level"], Value::Null);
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
    // SlowAnswer(1) is the probabilities argmax on key "1", which is Laya level 2.
    assert!(rows.iter().all(|row| row["laya_level"] == 2));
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
    assert_eq!(rows[0]["laya_level"], 2);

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
    let criteria = body["questions"]["complexity"]["criteria"]
        .as_array()
        .expect("criteria");
    let text = criteria
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(text.contains("small model"));
    assert!(text.contains("primary reasoning model"));
    assert!(text.contains("external data"));
    assert!(text.contains("code"));
    assert!(text.contains("e.g."));
}

/// @verify=LAYA-CTX-2.2
#[test]
fn a_live_float_score_uses_the_probability_argmax_for_the_level() {
    let answer = parse_answer(&json!({
        "model": "laya-english-0.4.2",
        "answers": {
            "complexity": {
                "type": "score",
                "score": 0.5987,
                "probabilities": {"0": 0.5959, "1": 0.2094, "2": 0.1946},
                "confidence": 0.102
            }
        }
    }))
    .expect("parses");
    assert_eq!(answer.level, 1);
    assert_eq!(answer.confidence, 0.102);
    let invalid = parse_answer(&json!({
        "answers": {"complexity": {"type": "score", "score": 3, "confidence": 0.5}}
    }));
    assert_eq!(invalid, Err(LayaError::InvalidLevel));
}
