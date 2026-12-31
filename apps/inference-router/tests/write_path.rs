//! The write path, end to end: a served request produces its `inference_call` row and its
//! `billing:costs` event.
//!
//! The parity targets are the oracle's own artifacts (`contract/golden/ledger_*.json`,
//! `cost_*.txt`), captured from the pinned old image. The hashes are compared verbatim: they are
//! deterministic for a fixed request, and they are the one part of the row that a plausible-looking
//! implementation gets wrong silently.

use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use axum::routing::post;
use conveyor_inference_router::billing::AllowAllGate;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::metering::{CostEvent, CostSink};
use conveyor_inference_router::provider::BoxFuture;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;
use tracing_subscriber::fmt::MakeWriter;

/// The oracle's request hash for `contract/golden/completion_attributed.request`.
const GOLDEN_REQUEST_SHA256: &str =
    "86e40348206a3f554dd6bf74ed35eef822db7ffe9e84f731b33da1dfd6f45813";

/// The upstream's own 400 reason, verbatim from the measured failure (2026-12-14).
const UPSTREAM_400: &str =
    "conflict thinking settings: enable_thinking=True reasoning_effort='off'";

const P21_TENANT: &str = "00000000-0000-4000-8000-0000000000d1";
const P23_TENANT: &str = "00000000-0000-4000-8000-0000000000d3";

/// A log buffer captured for a single test on its own thread.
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

/// The WARN lines logged for one (model, tenant): the pair identifies one request.
fn refusal_lines(log: &LogBuffer, model: &str, tenant: &str) -> Vec<String> {
    log.text()
        .lines()
        .filter(|line| {
            line.contains("completion request refused")
                && line.contains(model)
                && line.contains(tenant)
        })
        .map(str::to_owned)
        .collect()
}

/// Captures this test's WARN lines on its own thread, returning the buffer and the thread-local
/// subscriber guard (held for the test body).
///
/// The subscriber is thread-local (and dropped with the capture), so the merged integration-test
/// binary's other logging module (laya_runtime_defects) can hold the process-wide subscriber
/// without either capture going empty. A `#[tokio::test]` current-thread runtime runs the handler
/// on this thread, so the request's log lines reach this buffer wherever the test is ordered.
fn capture_log() -> (LogBuffer, tracing::subscriber::DefaultGuard) {
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(buffer.clone())
        .with_ansi(false)
        .with_max_level(tracing::Level::WARN)
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);
    (buffer, guard)
}

#[derive(Default)]
struct Recorder(Mutex<Vec<CostEvent>>);

impl CostSink for Recorder {
    fn emit<'a>(&'a self, event: &'a CostEvent) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            self.0.lock().expect("recorder").push(event.clone());
            true
        })
    }
}

async fn stub_provider() -> std::net::SocketAddr {
    async fn handler(axum::Json(_body): axum::Json<Value>) -> axum::Json<Value> {
        axum::Json(json!({
            "id": "chatcmpl-test",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "stub completion"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
    }
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

/// A provider that rejects the request with the upstream's own 400 reason (the measured shape).
async fn bad_request_stub_provider() -> std::net::SocketAddr {
    async fn handler(
        axum::Json(_body): axum::Json<Value>,
    ) -> (axum::http::StatusCode, axum::Json<Value>) {
        (
            axum::http::StatusCode::BAD_REQUEST,
            axum::Json(
                json!({"error": {"message": UPSTREAM_400, "type": "invalid_request_error"}}),
            ),
        )
    }
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

/// A provider that answers 200 with a usable payload but no content at all: a `Blank` attempt that
/// still reports usage. The live catalog marks this provider ground truth, so P3's pinned retry
/// does not fire and the caller still receives the blank answer.
async fn blank_stub_provider() -> std::net::SocketAddr {
    async fn handler(axum::Json(_body): axum::Json<Value>) -> axum::Json<Value> {
        axum::Json(json!({
            "id": "chatcmpl-blank",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "   "}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
    }
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

/// The `completion_attributed` request, byte for byte: model, content and max_tokens all feed the
/// request fingerprint, so changing any of them changes the hash this test pins.
fn attributed_request() -> Body {
    Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "attributed"}],
            "max_tokens": 8
        })
        .to_string(),
    )
}

/// A catalog price is what the event bills, at the reference's fixed 8 decimals: 7 prompt + 3
/// completion tokens at 1,000,000 per million is 10 USD. The provider is priced, so it cannot be
/// `customer_eligible` (the catalog refuses a priced customer-eligible provider at boot), and its
/// caller needs a paid entitlement.
#[tokio::test]
async fn a_priced_provider_is_billed_at_its_catalog_rate() {
    let address = stub_provider().await;
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-priced\n    enabled: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    cost_input_per_1m: 1000000\n    cost_output_per_1m: 1000000\ndefault_chain: [stub-priced]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let recorder = Arc::new(Recorder::default());
    let licences = stub_licence(json!({
        "active": true,
        "tenant_id": CALLER_TENANT,
        "license_id": "00000000-0000-4000-8000-0000000000c1",
        "app": {"key": "inference-router"},
        "plan": {"code": "paid", "entitlements": ["inference-router:large"]},
    }))
    .await;
    let introspect = format!("http://{licences}/license/introspect");
    let config = Config::from_lookup(move |key| match key {
        "INFERENCE_ROUTER_INTROSPECT_MODE" => Some("enforce".to_owned()),
        "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => Some(introspect.clone()),
        _ => None,
    })
    .expect("config");
    let state = AppState::with_deps(
        config,
        router,
        AppDeps {
            cost: recorder.clone(),
            ..AppDeps::default()
        },
    );

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {LICENCE_TOKEN}"))
                .body(attributed_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1, "one event per provider attempt");
    assert_eq!(events[0].provider, "stub-priced");
    assert_eq!(events[0].input_tokens, 7);
    assert_eq!(events[0].output_tokens, 3);
    assert_eq!(events[0].cost_usd, "10.00000000");
}

#[tokio::test]
async fn a_served_request_writes_its_row_and_one_cost_event() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");

    let address = stub_provider().await;
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let config = Config::from_lookup(|_| None).expect("defaults");
    let recorder = Arc::new(Recorder::default());
    let state = AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: recorder.clone(),
            ..AppDeps::default()
        },
    );

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", "00000000-0000-4000-8000-0000000000a1")
                .header("x-correlation-id", "00000000-0000-4000-8000-0000000000e1")
                .header("x-worker-name", "golden-worker")
                .header("x-aa-trace-id", "00000000-0000-4000-8000-0000000000f6")
                .header("x-aa-card-id", "00000000-0000-4000-8000-0000000000f7")
                .header("x-project-id", "00000000-0000-4000-8000-0000000000f5")
                .header("x-aa-parent-exec", "00000000-0000-4000-8000-0000000000f8")
                .header("x-stage", "golden")
                .body(attributed_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row: Value =
        sqlx::query_scalar("SELECT row_to_json(t) FROM (SELECT * FROM inference_call LIMIT 1) t")
            .fetch_one(&db.pool)
            .await
            .expect("the served request wrote a ledger row");

    assert_eq!(row["request_sha256"], GOLDEN_REQUEST_SHA256);
    assert_eq!(
        row["response_sha256"],
        "ba6f4f2b57c61a5dcf72a7b77e61340cfd9239c18f3e558200fb81b7d85637d1"
    );
    assert_eq!(row["tenant_id"], "00000000-0000-4000-8000-0000000000a1");
    assert_eq!(
        row["correlation_id"],
        "00000000-0000-4000-8000-0000000000e1"
    );
    assert_eq!(row["caller_worker"], "golden-worker");
    assert_eq!(row["trace_id"], "00000000-0000-4000-8000-0000000000f6");
    assert_eq!(row["card_id"], "00000000-0000-4000-8000-0000000000f7");
    assert_eq!(row["project_id"], "00000000-0000-4000-8000-0000000000f5");
    assert_eq!(
        row["parent_execution_id"],
        "00000000-0000-4000-8000-0000000000f8"
    );
    assert_eq!(row["requested_model"], "stub-model");
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["temperature"], 0.1);
    assert_eq!(row["max_tokens"], 8);
    assert_eq!(row["finish_reason"], "stop");
    assert_eq!(row["status"], "ok");
    assert_eq!(row["traffic_source"], "live");
    assert_eq!(row["streamed"], false);
    assert_eq!(row["prompt_tokens"], 7);
    assert_eq!(row["tool_count"], 0);
    assert_eq!(row["response_json_valid"], false);
    // No policy routed this request.
    assert!(row["policy_version"].is_null());
    assert!(row["hop_index"].is_null());
    // The request text hash is over OUR upstream bytes, so it is asserted as well-formed rather
    // than compared to the oracle's (the two clients serialise the same request differently).
    let text_sha = row["request_text_sha256"]
        .as_str()
        .expect("a served request hashes the text it sent");
    assert_eq!(text_sha.len(), 64);

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1, "one event per provider attempt");
    let event = &events[0];
    assert_eq!(event.provider, "stub-openai");
    assert_eq!(event.model, "stub-model");
    assert_eq!(event.served_model.as_deref(), Some("stub-model"));
    assert_eq!(
        event.correlation_id.as_deref(),
        Some("00000000-0000-4000-8000-0000000000e1")
    );
    assert_eq!(event.stage.as_deref(), Some("golden"));
    assert_eq!(event.worker_name.as_deref(), Some("golden-worker"));
    assert_eq!(event.service_key, "inference-router");
    assert_eq!(event.cost_source, "inference-router");
    assert_eq!(event.input_tokens, 7);
    assert_eq!(event.output_tokens, 3);
    // This provider declares no rates, so the fixed-width zero must survive.
    assert_eq!(event.cost_usd, "0.00000000");
    assert_eq!(event.schema_id.as_deref(), Some("default"));
    assert!(!event.fallback_used);
    assert_eq!(
        event.project_id.as_deref(),
        Some("00000000-0000-4000-8000-0000000000f5")
    );
    assert_eq!(
        event.card_id.as_deref(),
        Some("00000000-0000-4000-8000-0000000000f7")
    );
    assert_eq!(
        event.execution_id.as_deref(),
        Some("00000000-0000-4000-8000-0000000000f8")
    );

    // Field presence, in the reference's order: the six identity fields are always on the wire.
    let names: Vec<&str> = event.field_pairs().iter().map(|(name, _)| *name).collect();
    assert_eq!(
        &names[..8],
        &[
            "tenant_id",
            "license_id",
            "subject_id",
            "correlation_id",
            "stage",
            "worker_name",
            "service_key",
            "cost_source"
        ]
    );
}

/// @verify=RIR.7
#[tokio::test]
async fn a_served_row_records_tool_count_max_tokens_and_prompt_tokens() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            ..AppDeps::default()
        },
    );

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", "00000000-0000-4000-8000-0000000000a1")
                .body(Body::from(
                    json!({
                        "model": "stub-model",
                        "messages": [{"role": "user", "content": "two tools"}],
                        "max_tokens": 64,
                        "tools": [
                            {"type": "function", "function": {"name": "one", "parameters": {}}},
                            {"type": "function", "function": {"name": "two", "parameters": {}}}
                        ]
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row = one_row(&db.pool).await;
    assert_eq!(row["prompt_tokens"], 7);
    assert_eq!(row["tool_count"], 2);
    assert_eq!(row["max_tokens"], 64);
    assert_eq!(row["streamed"], false);
}

#[tokio::test]
async fn a_failover_bills_each_attempt_with_its_own_tokens() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");

    let failing = failing_stub_provider().await;
    let serving = stub_provider().await;
    // The router-pick sentinel walks the whole chain, so a failure fails over. (A name no provider
    // declares would be a 404 by contract, which is a different test.)
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-fail\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{failing}/v1\n    model: stub-model\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{serving}/v1\n    model: stub-model\ndefault_chain: [stub-fail, stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let recorder = Arc::new(Recorder::default());
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: recorder.clone(),
            ..AppDeps::default()
        },
    );

    let body = Body::from(
        json!({
            "model": "default",
            "messages": [{"role": "user", "content": "failover"}],
            "max_tokens": 8
        })
        .to_string(),
    );
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", TENANT)
                .body(body)
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");

    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 2, "one event per provider attempt");
    // The failed first attempt spent nothing billable, and must not inherit the served usage.
    assert_eq!(events[0].provider, "stub-fail");
    assert_eq!(events[0].input_tokens, 0);
    assert_eq!(events[0].output_tokens, 0);
    assert!(!events[0].fallback_used);
    // The attempt that served carries its own usage.
    assert_eq!(events[1].provider, "stub-openai");
    assert_eq!(events[1].input_tokens, 7);
    assert_eq!(events[1].output_tokens, 3);
    assert!(events[1].fallback_used);
}

#[tokio::test]
async fn a_blank_attempt_is_recorded_as_served_and_still_bills_its_usage() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");

    let address = blank_stub_provider().await;
    // Ground truth: the reference does not retry this provider's blank answer, it serves it.
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    is_ground_truth: true\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let recorder = Arc::new(Recorder::default());
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: recorder.clone(),
            ..AppDeps::default()
        },
    );

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", TENANT)
                .body(attributed_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    // A ground-truth provider's blank is not retried: the caller receives it, so it served.
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.pool)
        .await
        .expect("count");
    assert_eq!(
        rows, 1,
        "the blank answer was returned, so it is the served row"
    );

    // It is still an attempt that spent tokens, so it is still billed its own usage.
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].input_tokens, 7);
    assert_eq!(events[0].output_tokens, 3);
}

#[tokio::test]
async fn a_second_blank_writes_the_refusal_row_the_reference_records() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");

    let address = blank_stub_provider().await;
    // NOT ground truth: the pinned path retries the blank once and refuses the second.
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let recorder = Arc::new(Recorder::default());
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: recorder.clone(),
            ..AppDeps::default()
        },
    );

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", TENANT)
                .body(attributed_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::BAD_GATEWAY);

    // The reference records the call it paid for: one row with the refusal's status and none of
    // the response columns — captured from the oracle's second-blank case on 2026-11-15.
    let row = one_row(&db.pool).await;
    assert_eq!(row["status"], "502");
    assert_eq!(row["streamed"], false);
    assert_eq!(row["served_provider"], Value::Null);
    assert_eq!(row["served_model"], Value::Null);
    assert_eq!(row["finish_reason"], Value::Null);
    assert!(row["request_sha256"].is_string());
    assert_eq!(row["response_sha256"], Value::Null);
    assert_eq!(row["response_json_valid"], Value::Null);
    assert_eq!(row["request_text_sha256"], Value::Null);

    // Both attempts spent their own tokens, so both are billed.
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 2, "every attempt is a cost event");
    assert_eq!(events[0].input_tokens, 7);
    assert!(events[1].fallback_used);
}

#[tokio::test]
async fn a_database_failure_never_fails_the_customers_request() {
    // The pool points at a database that does not have the ledger table: the insert fails, and the
    // response must still be the provider's 200.
    let address = stub_provider().await;
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let config = Config::from_lookup(|_| None).expect("defaults");
    let db = common::fresh().await; // migrated? no: no tables, so every INSERT fails
    let state = AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            ..AppDeps::default()
        },
    );
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .body(attributed_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
}

/// The oracle's own policy document (`contract/stubs/policy-local.json`) — the same bytes the
/// pinned image was seeded with. Using the file, not a copy of its shape, is the point.
const POLICY_DOC: &str = include_str!("../contract/stubs/policy-local.json");

const TENANT: &str = "00000000-0000-4000-8000-0000000000a1";

async fn seed_policy(pool: &sqlx::PgPool, doc: &str) {
    let tenant = uuid::Uuid::parse_str(TENANT).expect("tenant uuid");
    let doc: Value = serde_json::from_str(doc).expect("a policy document");
    sqlx::query(
        "INSERT INTO tenant_inference_policy_version (tenant_id, version, doc, doc_sha256, actor_kind, actor_ref_hash)
         VALUES ($1, 1, $2, 'test', 'test', 'test')",
    )
    .bind(tenant)
    .bind(&doc)
    .execute(pool)
    .await
    .expect("the version row");
    sqlx::query("INSERT INTO tenant_inference_policy (tenant_id, active_version) VALUES ($1, 1)")
        .bind(tenant)
        .execute(pool)
        .await
        .expect("the active row");
}

fn policy_config() -> Config {
    Config::from_lookup(|key| (key == "INFERENCE_ROUTER_POLICY_MODE").then(|| "on".to_owned()))
        .expect("policy mode on")
}

async fn policy_state(pool: sqlx::PgPool, address: std::net::SocketAddr) -> AppState {
    let policy_store = Arc::new(conveyor_inference_router::policy::PolicyStore::new(
        Some(pool.clone()),
        Duration::from_secs(15),
    ));
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\n      local-llm: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    AppState::with_deps(
        policy_config(),
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            policy: policy_store,
            laya: Arc::new(conveyor_inference_router::laya::LayaClient::disabled()),
            ..AppDeps::default()
        },
    )
}

fn policy_request(model: &str) -> Body {
    Body::from(
        json!({
            "model": model,
            "messages": [{"role": "user", "content": "attributed"}],
            "max_tokens": 8
        })
        .to_string(),
    )
}

fn policy_headers() -> axum::http::request::Builder {
    Request::post("/api/chat/completions")
        .header("content-type", "application/json")
        .header("x-tenant-id", TENANT)
}

#[tokio::test]
async fn a_policy_routed_request_records_the_hop_it_took() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    seed_policy(&db.pool, POLICY_DOC).await;

    let address = stub_provider().await;
    let state = policy_state(db.pool.clone(), address).await;
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            policy_headers()
                // The policy's platform hop is named by the reserved model.
                .body(policy_request("local-llm"))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row: Value =
        sqlx::query_scalar("SELECT row_to_json(t) FROM (SELECT * FROM inference_call LIMIT 1) t")
            .fetch_one(&db.pool)
            .await
            .expect("a ledger row");
    // The oracle's own policy-routed row (`contract/golden/ledger_policy_routed.json`).
    assert_eq!(row["requested_model"], "local-llm");
    assert_eq!(row["served_model"], "stub-model");
    assert_eq!(row["policy_version"], 1);
    assert_eq!(row["llm_setup"], 1);
    assert_eq!(row["hop_index"], 0);
    assert_eq!(row["hop_reason"], "first");
    assert_eq!(row["key_owner"], "platform");
    assert!(
        row["credential_id"].is_null(),
        "platform hops carry no credential_id"
    );
}

/// @verify=P2.2
#[tokio::test]
async fn a_policy_refusal_happens_before_anything_is_dialled_or_written() {
    let (log, _guard) = capture_log();
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    seed_policy(&db.pool, POLICY_DOC).await;

    let address = stub_provider().await;
    let state = policy_state(db.pool.clone(), address).await;
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            policy_headers()
                // A concrete model the policy does not name: refused, not served outside it.
                .body(policy_request("stub-model"))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);

    let lines = refusal_lines(&log, "stub-model", TENANT);
    assert_eq!(
        lines.len(),
        1,
        "the policy refusal is logged once: {lines:?}"
    );
    let line = &lines[0];
    for needle in ["status=400", "outside_policy", "stub-model", TENANT] {
        assert!(line.contains(needle), "the line carries {needle:?}: {line}");
    }

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.pool)
        .await
        .expect("count");
    assert_eq!(rows, 0, "a refused request must not reach the ledger");
}

/// @verify=P2.1
#[tokio::test]
async fn a_pinned_upstream_400_logs_the_provider_and_its_message() {
    let (log, _guard) = capture_log();
    let address = bad_request_stub_provider().await;
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-refusing\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: p21-model\n    model_aliases:\n      p21-model: p21-model\ndefault_chain: [stub-refusing]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps::default(),
    );

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", P21_TENANT)
                .body(policy_request("p21-model"))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(
        body["error"]["message"],
        json!(UPSTREAM_400),
        "the response body carries the upstream's message as today: {body}"
    );

    let lines = refusal_lines(&log, "p21-model", P21_TENANT);
    assert_eq!(lines.len(), 1, "exactly one warn line: {lines:?}");
    let line = &lines[0];
    for needle in [
        "status=400",
        "upstream_400",
        "p21-model",
        "provider=stub-refusing",
        UPSTREAM_400,
    ] {
        assert!(line.contains(needle), "the line carries {needle:?}: {line}");
    }
}

/// @verify=P2.3
#[tokio::test]
async fn no_request_message_text_reaches_the_log() {
    let (log, _guard) = capture_log();
    let secret = "NEVER-LOG-SECRET-PROMPT-TEXT";
    let address = bad_request_stub_provider().await;
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-refusing\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: p23-model\n    model_aliases:\n      p23-model: p23-model\ndefault_chain: [stub-refusing]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps::default(),
    );

    let body = json!({
        "model": "p23-model",
        "messages": [{"role": "user", "content": secret}],
    });
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", P23_TENANT)
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::BAD_REQUEST);

    let lines = refusal_lines(&log, "p23-model", P23_TENANT);
    assert_eq!(lines.len(), 1, "the refusal is logged: {lines:?}");
    assert!(
        !log.text().contains(secret),
        "no log line carries a request message: {}",
        log.text()
    );
}

/// The oracle's own 429 body for an over-budget tenant.
const OVER_BUDGET_BODY: &str = include_str!("../contract/golden/completion_over_budget.body");

/// A billing double that answers by the caller's tenant: `over` breaches, `nobudget` has no
/// active budget (a 429 that must NOT refuse), anyone else is allowed with a handle.
async fn billing_stub() -> std::net::SocketAddr {
    async fn reserve(
        axum::extract::State(_): axum::extract::State<()>,
        headers: axum::http::HeaderMap,
    ) -> axum::response::Response {
        let tenant = headers
            .get("x-tenant-id")
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
            .to_owned();
        if tenant.contains("over") {
            return axum::response::IntoResponse::into_response((
                axum::http::StatusCode::TOO_MANY_REQUESTS,
                axum::Json(json!({"error": {"details": {
                    "reason": "over_budget", "remaining_tokens": 0, "cap_tokens": 1000
                }}})),
            ));
        }
        if tenant.contains("nobudget") {
            return axum::response::IntoResponse::into_response((
                axum::http::StatusCode::TOO_MANY_REQUESTS,
                axum::Json(json!({"error": {"details": {"reason": "no_active_budget"}}})),
            ));
        }
        axum::response::IntoResponse::into_response(axum::Json(json!({"data": {
            "allowed": true,
            "remaining_tokens": 999999,
            "cap_tokens": 1000000,
            "reservation_id": "00000000-0000-4000-8000-0000000000d1"
        }})))
    }
    let app = Router::new()
        .route("/api/budget/reserve", post(reserve))
        .with_state(());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind billing stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("billing stub") });
    address
}

fn budget_config(billing: &str) -> Config {
    let billing = billing.to_owned();
    Config::from_lookup(move |key| match key {
        "INFERENCE_ROUTER_BUDGET_GATE_MODE" => Some("enforce".to_owned()),
        "INFERENCE_ROUTER_BUDGET_GATE_BILLING_BASE_URL" => Some(billing.clone()),
        _ => None,
    })
    .expect("budget config")
}

async fn gated_state(
    pool: sqlx::PgPool,
    provider: std::net::SocketAddr,
    billing: &str,
    recorder: Arc<Recorder>,
) -> AppState {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{provider}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let gate = conveyor_inference_router::billing::HttpBudgetGate::new(
        billing.to_owned(),
        Duration::from_millis(750),
        60,
        conveyor_inference_router::config::GateMode::Enforce,
    )
    .expect("gate");
    AppState::with_deps(
        budget_config(billing),
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(gate),
            cost: recorder,
            ..AppDeps::default()
        },
    )
}

fn tenant_headers(
    builder: axum::http::request::Builder,
    tenant: &str,
) -> axum::http::request::Builder {
    builder
        .header("content-type", "application/json")
        .header("x-tenant-id", tenant)
}

#[tokio::test]
async fn an_over_budget_request_is_refused_with_the_measured_body() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let provider = stub_provider().await;
    let billing = billing_stub().await;
    let state = gated_state(
        db.pool.clone(),
        provider,
        &format!("http://{billing}"),
        Arc::new(Recorder::default()),
    )
    .await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            tenant_headers(Request::post("/api/chat/completions"), "over")
                .body(attributed_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::TOO_MANY_REQUESTS);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let got: Value = serde_json::from_slice(&bytes).expect("json");
    let want: Value = serde_json::from_str(OVER_BUDGET_BODY).expect("the golden body");
    assert_eq!(got, want, "the refusal body must match the captured one");

    // Refused at admission: nothing was dialled and nothing was written.
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.pool)
        .await
        .expect("count");
    assert_eq!(rows, 0);
}

#[tokio::test]
async fn a_budget_that_is_not_armed_for_this_tenant_is_refused() {
    // `no_active_budget` is a refusal now: a tenant with no armed budget does not spend.
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let provider = stub_provider().await;
    let billing = billing_stub().await;
    let recorder = Arc::new(Recorder::default());
    let state = gated_state(
        db.pool.clone(),
        provider,
        &format!("http://{billing}"),
        recorder.clone(),
    )
    .await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            tenant_headers(Request::post("/api/chat/completions"), "nobudget")
                .body(attributed_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(recorder.0.lock().expect("recorder").len(), 0);
}

#[tokio::test]
async fn an_unreachable_billing_fails_open() {
    // A port nothing listens on: transport error, allow, serve.
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let provider = stub_provider().await;
    let state = gated_state(
        db.pool.clone(),
        provider,
        "http://127.0.0.1:1",
        Arc::new(Recorder::default()),
    )
    .await;
    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            tenant_headers(
                Request::post("/api/chat/completions"),
                "00000000-0000-4000-8000-0000000000b4",
            )
            .body(attributed_request())
            .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
}

// --- effective-tenant delegation (S8a.0) -------------------------------------------
//
// `AUTH_DELEGATING_SUBJECTS` is armed in the live deployment, so a platform service can name the
// tenant a call is FOR. Only an INTROSPECTED subject may vouch; anything else keeps the caller's
// own tenant. The billed tenant and the cost event's `delegated_by` are what these assert.

const LICENCE_TOKEN: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const CALLER_TENANT: &str = "00000000-0000-4000-8000-0000000000a1";
const DELEGATED_TENANT: &str = "00000000-0000-4000-8000-0000000000b2";
const DELEGATING_SUBJECT: &str = "8382f0b3-c082-4f97-8d47-120ce5a18e05";
const OTHER_SUBJECT: &str = "01a0dd02-d324-77bb-acd8-7c31fb6e95ec";

async fn stub_licences(subject: &str) -> std::net::SocketAddr {
    stub_licence(json!({
        "active": true,
        "tenant_id": CALLER_TENANT,
        "license_id": "00000000-0000-4000-8000-0000000000c1",
        "app": {"key": "inference-router"},
        "expires_at": "2030-01-01T00:00:00Z",
        "subject_id": subject,
    }))
    .await
}

async fn stub_licence(payload: Value) -> std::net::SocketAddr {
    async fn handler(
        axum::extract::State(payload): axum::extract::State<Value>,
    ) -> axum::Json<Value> {
        axum::Json(payload)
    }
    let app = Router::new()
        .route("/license/introspect", post(handler))
        .with_state(payload);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind licences");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("licences stub serves")
    });
    address
}

async fn delegation_state(
    pool: sqlx::PgPool,
    provider: std::net::SocketAddr,
    licences: std::net::SocketAddr,
    allowlist: &str,
    recorder: Arc<Recorder>,
) -> AppState {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{provider}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let url = format!("http://{licences}/license/introspect");
    let allowlist = allowlist.to_owned();
    let config = Config::from_lookup(move |key| match key {
        "INFERENCE_ROUTER_INTROSPECT_MODE" => Some("enforce".to_owned()),
        "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => Some(url.clone()),
        "AUTH_DELEGATING_SUBJECTS" => Some(allowlist.clone()),
        _ => None,
    })
    .expect("delegation config");
    AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            cost: recorder,
            ..AppDeps::default()
        },
    )
}

fn delegated_request() -> axum::http::request::Builder {
    Request::post("/api/chat/completions")
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {LICENCE_TOKEN}"))
        .header("x-effective-tenant-id", DELEGATED_TENANT)
}

/// The `completion_delegated` golden's body, byte for byte — the fingerprints below are the
/// oracle's for exactly this request (`contract/golden/ledger_delegated.json`).
fn delegated_body() -> Body {
    Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "delegated"}],
            "max_tokens": 8
        })
        .to_string(),
    )
}

async fn one_row(pool: &sqlx::PgPool) -> Value {
    sqlx::query_scalar("SELECT row_to_json(t) FROM (SELECT * FROM inference_call LIMIT 1) t")
        .fetch_one(pool)
        .await
        .expect("a ledger row")
}

#[tokio::test]
async fn a_vouched_delegation_moves_the_billed_tenant_and_stamps_delegated_by() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let provider = stub_provider().await;
    let licences = stub_licences(DELEGATING_SUBJECT).await;
    let recorder = Arc::new(Recorder::default());
    let state = delegation_state(
        db.pool.clone(),
        provider,
        licences,
        DELEGATING_SUBJECT,
        recorder.clone(),
    )
    .await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(delegated_request().body(delegated_body()).expect("request"))
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row = one_row(&db.pool).await;
    // The oracle's own row for this request: the billed tenant is the DELEGATED one, the licence
    // still belongs to the caller, and the fingerprints are unchanged by delegation.
    assert_eq!(row["tenant_id"], DELEGATED_TENANT);
    assert_eq!(row["licence_id"], "00000000-0000-4000-8000-0000000000c1");
    assert_eq!(
        row["request_sha256"],
        "4b5b9232f60197f46d643854e179f2df84c99bded7cc7aee97fc1cfea4568eec"
    );
    assert_eq!(
        row["response_sha256"],
        "ba6f4f2b57c61a5dcf72a7b77e61340cfd9239c18f3e558200fb81b7d85637d1"
    );
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].tenant_id.as_deref(), Some(DELEGATED_TENANT));
    assert_eq!(events[0].delegated_by.as_deref(), Some(DELEGATING_SUBJECT));
}

#[tokio::test]
async fn an_unvouched_delegation_keeps_the_callers_tenant() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let provider = stub_provider().await;
    // The licence server vouches for a subject that is NOT on the fleet allowlist.
    let licences = stub_licences(OTHER_SUBJECT).await;
    let recorder = Arc::new(Recorder::default());
    let state = delegation_state(
        db.pool.clone(),
        provider,
        licences,
        DELEGATING_SUBJECT,
        recorder.clone(),
    )
    .await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(delegated_request().body(delegated_body()).expect("request"))
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row = one_row(&db.pool).await;
    assert_eq!(row["tenant_id"], CALLER_TENANT);
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].tenant_id.as_deref(), Some(CALLER_TENANT));
    assert_eq!(events[0].delegated_by, None);
}

// ── streaming ─────────────────────────────────────────────────────────────────────────────────

/// A stub that answers a streaming request with the oracle's five frames plus `[DONE]`.
async fn stream_stub_provider() -> std::net::SocketAddr {
    stream_stub_provider_with(Duration::ZERO, false).await
}

/// The same frames, optionally delayed and/or failed. The delay is what pushes the router past
/// its header-flush grace, so these tests exercise the body that opens after the head.
async fn stream_stub_provider_with(delay: Duration, fail: bool) -> std::net::SocketAddr {
    async fn handler(
        axum::extract::State((delay, fail)): axum::extract::State<(Duration, bool)>,
        axum::Json(body): axum::Json<Value>,
    ) -> axum::response::Response {
        use axum::response::IntoResponse;

        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
        if fail {
            return (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                axum::Json(
                    json!({"error": {"message": "stub provider failure", "type": "server_error"}}),
                ),
            )
                .into_response();
        }
        if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
            let frames = [
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"role":"assistant","content":""},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"content":"stub "},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{"content":"completion"},"finish_reason":null}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#,
                r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"stub-model","choices":[],"usage":{"prompt_tokens":7,"completion_tokens":3,"total_tokens":10}}"#,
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
        axum::Json(json!({
            "id": "chatcmpl-test",
            "model": "stub-model",
            "served_model": "stub-model",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "stub completion"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 3, "total_tokens": 10}
        }))
        .into_response()
    }
    let app = Router::new()
        .route("/v1/chat/completions", post(handler))
        .with_state((delay, fail));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

/// A stub whose provider always fails, so the stream never opens.
async fn failing_stub_provider() -> std::net::SocketAddr {
    async fn handler() -> axum::response::Response {
        use axum::response::IntoResponse;
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(
                json!({"error": {"message": "stub provider failure", "type": "server_error"}}),
            ),
        )
            .into_response()
    }
    let app = Router::new().route("/v1/chat/completions", post(handler));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    address
}

async fn streaming_state(
    pool: sqlx::PgPool,
    address: std::net::SocketAddr,
    recorder: Arc<Recorder>,
) -> AppState {
    streaming_state_with(pool, address, recorder, &[]).await
}

async fn streaming_state_with(
    pool: sqlx::PgPool,
    address: std::net::SocketAddr,
    recorder: Arc<Recorder>,
    env: &[(&str, &str)],
) -> AppState {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\ndefault_chain: [stub-openai]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let map: std::collections::HashMap<String, String> = env
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    let config = Config::from_lookup(|key| map.get(key).cloned()).expect("config");
    AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            cost: recorder,
            ..AppDeps::default()
        },
    )
}

fn stream_request() -> Body {
    Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "stream"}],
            "max_tokens": 8,
            "stream": true
        })
        .to_string(),
    )
}

async fn wait_for_rows(pool: &sqlx::PgPool, want: i64) {
    for _ in 0..200 {
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
            .fetch_one(pool)
            .await
            .expect("count");
        if count >= want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the streamed row was not written");
}

async fn wait_for_events(recorder: &Recorder, want: usize) {
    for _ in 0..200 {
        if recorder.0.lock().expect("recorder").len() >= want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the streamed cost event was not emitted");
}

/// @verify=RIR.8
#[tokio::test]
async fn a_stream_writes_one_completed_row_and_one_cost_event() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    let address = stream_stub_provider().await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state(db.pool.clone(), address, recorder.clone()).await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                // The cost event is refused without an attributable tenant (the reference's
                // `metering.py:574` gate); these tests assert the streamed event is emitted.
                .header("x-tenant-id", "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55")
                .body(stream_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(text.ends_with("data: [DONE]\n\n"));

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    assert_eq!(row["stream_status"], "completed");
    assert_eq!(row["status"], "ok");
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["served_model"], "stub-model");
    assert_eq!(row["finish_reason"], "stop");
    assert_eq!(row["prompt_tokens"], 7);
    assert_eq!(row["tool_count"], 0);
    assert_eq!(row["max_tokens"], 8);
    // A streamed row never stores text.
    assert_eq!(row["request_text_sha256"], Value::Null);
    // The same generation hashes identically streamed and non-streamed.
    assert_eq!(
        row["response_sha256"],
        "ba6f4f2b57c61a5dcf72a7b77e61340cfd9239c18f3e558200fb81b7d85637d1"
    );

    wait_for_events(&recorder, 1).await;
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].input_tokens, 7);
    assert_eq!(events[0].output_tokens, 3);
    assert_eq!(events[0].served_model.as_deref(), Some("stub-model"));
}

/// @verify=IRD.5
#[tokio::test]
async fn stream_finalisation_is_awaited_before_shutdown_returns() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    let address = stream_stub_provider().await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state(db.pool.clone(), address, recorder.clone()).await;
    let tasks = state.stream_tasks();

    // Hold an exclusive lock so the finalising INSERT cannot complete while the drain is checked.
    let mut lock = db.pool.begin().await.expect("begin lock transaction");
    sqlx::query("LOCK TABLE inference_call IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *lock)
        .await
        .expect("lock inference_call");

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55")
                .body(stream_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(text.ends_with("data: [DONE]\n\n"));

    assert!(
        tasks.pending() > 0,
        "a completed stream registers its finaliser task"
    );
    assert!(
        !tasks.wait_idle(Duration::from_millis(50)).await,
        "the drain must not report idle while the ledger insert is blocked"
    );

    lock.commit().await.expect("release the ledger lock");
    assert!(
        tasks.wait_idle(Duration::from_secs(5)).await,
        "the drain must wait for the streamed ledger row to be committed"
    );
    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    assert_eq!(row["stream_status"], "completed");
    assert_eq!(row["status"], "ok");
}

#[tokio::test]
async fn an_aborted_stream_is_booked_as_a_client_disconnect() {
    use futures_util::StreamExt;

    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    let address = stream_stub_provider().await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state(db.pool.clone(), address, recorder.clone()).await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                // The cost event is refused without an attributable tenant (the reference's
                // `metering.py:574` gate); these tests assert the streamed event is emitted.
                .header("x-tenant-id", "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55")
                .body(stream_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let mut body = response.into_body().into_data_stream();
    // Read one frame, then walk away: that is what a client disconnect looks like.
    let _ = body.next().await;
    drop(body);

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    assert_eq!(row["stream_status"], "client_disconnect");
    assert_eq!(row["status"], "error");
    assert!(row["response_sha256"].is_string());

    wait_for_events(&recorder, 1).await;
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    // The usage chunk never arrived, so the meter is zero, never a dropped event.
    assert_eq!(events[0].input_tokens, 0);
    assert_eq!(events[0].output_tokens, 0);
}

#[tokio::test]
async fn a_stream_that_never_opens_is_one_row_with_its_http_code() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    let address = failing_stub_provider().await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state(db.pool.clone(), address, recorder.clone()).await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                // The cost event is refused without an attributable tenant (the reference's
                // `metering.py:574` gate); these tests assert the streamed event is emitted.
                .header("x-tenant-id", "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55")
                .body(stream_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    // `stub-model` is an alias exactly one provider declares, so the route is PINNED and a
    // failure is returned, never answered by another model (502, the pinned refusal).
    assert_eq!(response.status(), axum::http::StatusCode::BAD_GATEWAY);

    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    assert_eq!(row["stream_status"], Value::Null);
    assert_eq!(row["status"], "502");
    // The failed attempt was still billed, at zero tokens.
    let events = recorder.0.lock().expect("recorder");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].output_tokens, 0);
}

#[tokio::test]
async fn an_open_that_fails_after_the_head_is_flushed_is_still_one_row() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    let address = stream_stub_provider_with(Duration::from_millis(300), true).await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state_with(
        db.pool.clone(),
        address,
        recorder.clone(),
        &[
            ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"),
            ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
            ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
        ],
    )
    .await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55")
                .body(stream_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    // The head went out before the failure; the failure is a frame, never a status.
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let text = String::from_utf8(bytes.to_vec()).expect("utf8");
    assert!(text.contains("data: {\"error\""), "{text}");
    assert!(text.ends_with("data: [DONE]\n\n"), "{text}");

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    // The same row the buffered never-opened path writes: the refusal's code, no stream status.
    assert_eq!(row["stream_status"], Value::Null);
    assert_eq!(row["status"], "502");
}

#[tokio::test]
async fn a_disconnect_while_the_open_is_pending_is_booked() {
    use futures_util::StreamExt;

    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("the service's own migrations");
    let address = stream_stub_provider_with(Duration::from_millis(300), false).await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state_with(
        db.pool.clone(),
        address,
        recorder.clone(),
        &[
            ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"),
            ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
            ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
        ],
    )
    .await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55")
                .body(stream_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let mut body = response.into_body().into_data_stream();
    let first = body
        .next()
        .await
        .expect("a frame arrives while the open is pending")
        .expect("frame bytes");
    assert!(
        first.starts_with(b": keepalive"),
        "the first body byte must be the keepalive: {first:?}"
    );
    // Walk away while the upstream is still opening: that is the pre-open disconnect.
    drop(body);

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    assert_eq!(row["stream_status"], "client_disconnect");
    assert_eq!(row["status"], "error");
    // No chunk was ever relayed, so there is nothing to hash.
    assert_eq!(row["response_sha256"], Value::Null);
}

// ── the shadow route hint ───────────────────────────────────────────────────────────────────

/// The same attributed request, carrying tool definitions: the tools rule fires first.
fn tools_request() -> Body {
    Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "attributed"}],
            "max_tokens": 8,
            "tools": [{"type": "function", "function": {"name": "lookup", "parameters": {}}}]
        })
        .to_string(),
    )
}

/// A streamed request whose prompt is over the default threshold (~2000 estimated tokens).
fn long_stream_request() -> Body {
    Body::from(
        json!({
            "model": "stub-model",
            "messages": [{"role": "user", "content": "x".repeat(8000)}],
            "max_tokens": 8,
            "stream": true
        })
        .to_string(),
    )
}

async fn send_request(state: AppState, body: Body) -> axum::response::Response {
    conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("x-tenant-id", "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55")
                .body(body)
                .expect("request"),
        )
        .await
        .expect("router answers")
}

#[tokio::test]
async fn a_shadowed_request_records_the_hint_and_chooses_exactly_what_off_chooses() {
    let address = stub_provider().await;
    let recorder = Arc::new(Recorder::default());

    // Mode off (the default): the row carries NULL in both hint columns.
    let off_db = common::fresh().await;
    conveyor_inference_router::db::migrate(&off_db.pool)
        .await
        .expect("migrations");
    let off_state = streaming_state_with(off_db.pool.clone(), address, recorder.clone(), &[]).await;
    let response = send_request(off_state, tools_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let off_row = one_row(&off_db.pool).await;
    assert_eq!(off_row["route_hint"], Value::Null);
    assert_eq!(off_row["route_hint_reason"], Value::Null);

    // Shadow mode: the SAME request records the hint and chooses the SAME provider.
    let shadow_db = common::fresh().await;
    conveyor_inference_router::db::migrate(&shadow_db.pool)
        .await
        .expect("migrations");
    let shadow_state = streaming_state_with(
        shadow_db.pool.clone(),
        address,
        recorder.clone(),
        &[("INFERENCE_ROUTER_ROUTE_HINT", "shadow")],
    )
    .await;
    let response = send_request(shadow_state, tools_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let shadow_row = one_row(&shadow_db.pool).await;
    assert_eq!(shadow_row["route_hint"], "tier-medium");
    assert_eq!(shadow_row["route_hint_reason"], "tools");
    for key in [
        "served_provider",
        "requested_model",
        "served_model",
        "served_model_root",
        "status",
    ] {
        assert_eq!(shadow_row[key], off_row[key], "{key} must be unchanged");
    }
}

#[tokio::test]
async fn a_streamed_request_carries_the_hint() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stream_stub_provider().await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state_with(
        db.pool.clone(),
        address,
        recorder.clone(),
        &[("INFERENCE_ROUTER_ROUTE_HINT", "shadow")],
    )
    .await;

    let response = send_request(state, long_stream_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    assert_eq!(row["route_hint"], "tier-medium");
    assert_eq!(row["route_hint_reason"], "long_prompt");
}

#[tokio::test]
async fn a_stream_that_fails_after_the_head_still_carries_the_hint() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stream_stub_provider_with(Duration::from_millis(300), true).await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state_with(
        db.pool.clone(),
        address,
        recorder.clone(),
        &[
            ("INFERENCE_ROUTER_ROUTE_HINT", "shadow"),
            ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"),
            ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
            ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
        ],
    )
    .await;

    let response = send_request(state, stream_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["status"], "502");
    // The never-opened row the early-head path writes still carries the hint.
    assert_eq!(row["route_hint"], "tier-small");
    assert_eq!(row["route_hint_reason"], "short_prompt");
}

#[tokio::test]
async fn a_pinned_caller_gets_the_hint_beside_the_pin() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    // Two providers: the alias `tier-low` is owned by stub-low alone, so it auto-pins there.
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\n  - name: stub-low\n    enabled: true\n    customer_eligible: false\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      tier-low: stub-model\ndefault_chain: [stub-openai]\nno_failover_aliases:\n  - tier-low\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let recorder = Arc::new(Recorder::default());
    let map: std::collections::HashMap<String, String> = [(
        "INFERENCE_ROUTER_ROUTE_HINT".to_owned(),
        "shadow".to_owned(),
    )]
    .into_iter()
    .collect();
    let config = Config::from_lookup(|key| map.get(key).cloned()).expect("config");
    let state = AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: recorder.clone(),
            ..AppDeps::default()
        },
    );

    let body = Body::from(
        json!({
            "model": "tier-low",
            "messages": [{"role": "user", "content": "hi"}],
            "max_tokens": 8
        })
        .to_string(),
    );
    let response = send_request(state, body).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);

    let row = one_row(&db.pool).await;
    // The pin decided the provider; the hint is recorded beside it, not instead of it.
    assert_eq!(row["served_provider"], "stub-low");
    assert_eq!(row["requested_model"], "tier-low");
    assert_eq!(row["route_hint"], "tier-small");
    assert_eq!(row["route_hint_reason"], "short_prompt");
}

#[tokio::test]
async fn a_disconnect_while_the_open_is_pending_carries_the_hint() {
    use futures_util::StreamExt;

    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stream_stub_provider_with(Duration::from_millis(300), false).await;
    let recorder = Arc::new(Recorder::default());
    let state = streaming_state_with(
        db.pool.clone(),
        address,
        recorder.clone(),
        &[
            ("INFERENCE_ROUTER_ROUTE_HINT", "shadow"),
            ("INFERENCE_ROUTER_STREAM_HEADERS_GRACE_MS", "50"),
            ("INFERENCE_ROUTER_STREAM_KEEPALIVE_MS", "20"),
            ("INFERENCE_ROUTER_PROVIDER_SLOT_WAIT_TIMEOUT", "0.05"),
        ],
    )
    .await;

    let response = send_request(state, stream_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let mut body = response.into_body().into_data_stream();
    // One keepalive proves the head went out while the open was pending; then walk away, which
    // is the Drop path that finalises the stream row.
    body.next()
        .await
        .expect("a keepalive frame")
        .expect("frame bytes");
    drop(body);

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["stream_status"], "client_disconnect");
    // The Drop-rebuilt context carries the same hint the open path would have.
    assert_eq!(row["route_hint"], "tier-small");
    assert_eq!(row["route_hint_reason"], "short_prompt");
}

// ── the enforced route hint ─────────────────────────────────────────────────────────────────

/// A config with the given route-hint mode, plus any caller-supplied keys.
fn hint_config(mode: &str, pairs: &[(&str, &str)]) -> Config {
    Config::from_lookup(|key| {
        if key == "INFERENCE_ROUTER_ROUTE_HINT" {
            return Some(mode.to_owned());
        }
        pairs
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, value)| (*value).to_owned())
    })
    .expect("hint config")
}

/// A config with enforce mode on, plus any caller-supplied keys.
fn enforce_config(pairs: &[(&str, &str)]) -> Config {
    hint_config("enforce", pairs)
}

/// Two providers behind the same stub: `stub-openai` is customer-eligible and owns `local-llm`;
/// `stub-low` owns `tier-low`, and `low_eligible` decides its `customer_eligible` flag.
async fn hint_catalog_yaml(address: std::net::SocketAddr, low_eligible: bool) -> String {
    format!(
        "providers:\n  - name: stub-openai\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      stub-model: stub-model\n      local-llm: stub-model\n  - name: stub-low\n    enabled: true\n    customer_eligible: {low_eligible}\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: stub-model\n    model_aliases:\n      tier-low: stub-model\ndefault_chain: [stub-openai]\nno_failover_aliases:\n  - tier-low\n"
    )
}

fn hint_request() -> Body {
    Body::from(
        json!({
            "model": "gemma",
            "messages": [{"role": "user", "content": "classify this"}],
            "max_tokens": 8
        })
        .to_string(),
    )
}

/// AR-5: the catalog's eligibility rule still governs — an ineligible low tier leaves the caller
/// on today's provider and only records the hint beside it.
#[tokio::test]
async fn a_non_commercial_caller_keeps_todays_provider_while_the_hint_is_recorded() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    let catalog = Catalog::from_yaml(&hint_catalog_yaml(address, false).await).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let state = AppState::with_deps(
        enforce_config(&[]),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            ..AppDeps::default()
        },
    );

    let response = send_request(state, hint_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-small");
    assert_eq!(row["route_hint_reason"], "short_prompt");
}

#[tokio::test]
async fn commercial_caller_records_small_hint_without_rerouting() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    let licences = stub_licences(OTHER_SUBJECT).await;
    let catalog = Catalog::from_yaml(&hint_catalog_yaml(address, false).await).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let config = Config::from_lookup({
        let url = format!("http://{licences}/license/introspect");
        move |key| match key {
            "INFERENCE_ROUTER_ROUTE_HINT" => Some("enforce".to_owned()),
            "INFERENCE_ROUTER_INTROSPECT_MODE" => Some("enforce".to_owned()),
            "INFERENCE_ROUTER_LICENSE_INTROSPECT_URL" => Some(url.clone()),
            "COMMERCIAL_PLATFORM_TENANT_IDS" => Some(CALLER_TENANT.to_owned()),
            _ => None,
        }
    })
    .expect("commercial config");
    let state = AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            ..AppDeps::default()
        },
    );

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .header("authorization", format!("Bearer {LICENCE_TOKEN}"))
                .body(hint_request())
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["requested_model"], "local-llm");
    assert_eq!(row["route_hint"], "tier-small");
}

const ENFORCE_SMALL_DOC: &str = r#"{"schema":1,"setup":"local","tiers":{"small":[{"target":{"kind":"platform","provider":"stub-low"},"model":"stub-model"}],"medium":[{"target":{"kind":"platform","provider":"stub-openai"},"model":"stub-model"}]},"tier_inheritance":"nearest_larger_then_smaller"}"#;
const ENFORCE_MEDIUM_ONLY_DOC: &str = r#"{"schema":1,"setup":"local","tiers":{"medium":[{"target":{"kind":"platform","provider":"stub-openai"},"model":"stub-model"}]},"tier_inheritance":"nearest_larger_then_smaller"}"#;

async fn enforce_policy_state(pool: sqlx::PgPool, address: std::net::SocketAddr) -> AppState {
    let policy_store = Arc::new(conveyor_inference_router::policy::PolicyStore::new(
        Some(pool.clone()),
        Duration::from_secs(15),
    ));
    let catalog = Catalog::from_yaml(&hint_catalog_yaml(address, false).await).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let config = enforce_config(&[("INFERENCE_ROUTER_POLICY_MODE", "on")]);
    AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            policy: policy_store,
            laya: Arc::new(conveyor_inference_router::laya::LayaClient::disabled()),
            ..AppDeps::default()
        },
    )
}

/// @verify=IRM-1.2
#[tokio::test]
async fn policy_short_prompt_does_not_use_small_tier_by_length() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    seed_policy(&db.pool, ENFORCE_SMALL_DOC).await;
    let address = stub_provider().await;
    let state = enforce_policy_state(db.pool.clone(), address).await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            policy_headers()
                .body(policy_request("gemma"))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-small");
    assert_eq!(row["policy_version"], 1);
    assert_eq!(row["hop_index"], 0);
}

#[tokio::test]
async fn a_policy_with_no_small_tier_inherits_exactly_as_today() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    seed_policy(&db.pool, ENFORCE_MEDIUM_ONLY_DOC).await;
    let address = stub_provider().await;
    let state = enforce_policy_state(db.pool.clone(), address).await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            policy_headers()
                .body(policy_request("gemma"))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-small");
}

#[tokio::test]
async fn a_shadow_mode_never_routes_on_the_hint() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    let catalog = Catalog::from_yaml(&hint_catalog_yaml(address, false).await).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let state = AppState::with_deps(
        hint_config("shadow", &[]),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            ..AppDeps::default()
        },
    );

    // The same short sentinel request still records the small hint without rerouting.
    let response = send_request(state, hint_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-small");
}

#[tokio::test]
async fn a_listed_but_unproven_caller_keeps_todays_provider() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    let catalog = Catalog::from_yaml(&hint_catalog_yaml(address, false).await).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    // The caller's tenant IS in the list, but nothing verified it (asserted header only,
    // introspection off): `has_commercial_access` must refuse to treat it as proven.
    let state = AppState::with_deps(
        enforce_config(&[("COMMERCIAL_PLATFORM_TENANT_IDS", TENANT)]),
        router,
        AppDeps {
            ledger: Some(db.pool.clone()),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            ..AppDeps::default()
        },
    );

    let response = send_request(state, hint_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
}

const ENFORCE_UNBUILT_SMALL_DOC: &str = r#"{"schema":1,"setup":"local","tiers":{"small":[{"target":{"kind":"platform","provider":"disabled-low"},"model":"stub-model"}],"medium":[{"target":{"kind":"platform","provider":"stub-openai"},"model":"stub-model"}]},"tier_inheritance":"nearest_larger_then_smaller"}"#;

/// AR-3: a hinted hop that cannot take the request falls back to today's chain instead of an
/// empty chain — the unbuilt half here, the saturated half in
/// `routing::tests::a_saturated_hinted_backend_leaves_the_chain_as_today`.
#[tokio::test]
async fn a_small_tier_hop_that_is_not_built_falls_back_to_todays_route() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    seed_policy(&db.pool, ENFORCE_UNBUILT_SMALL_DOC).await;
    let address = stub_provider().await;
    let state = enforce_policy_state(db.pool.clone(), address).await;

    let response = conveyor_inference_router::router::router(state)
        .oneshot(
            policy_headers()
                .body(policy_request("gemma"))
                .expect("request"),
        )
        .await
        .expect("router answers");
    // The hinted tier names a provider this process never built: the request must keep today's
    // route (medium -> stub-openai), never an empty chain.
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-small");
}

// ── the catalog's eligibility rule opens the automatic path ──────────────────────────────────

/// Enforce (or the given hint mode) against the two-provider catalog, `low_eligible` deciding
/// whether the low tier may serve customers.
async fn hint_state(
    pool: sqlx::PgPool,
    address: std::net::SocketAddr,
    low_eligible: bool,
    mode: &str,
) -> AppState {
    let catalog =
        Catalog::from_yaml(&hint_catalog_yaml(address, low_eligible).await).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    AppState::with_deps(
        hint_config(mode, &[]),
        router,
        AppDeps {
            ledger: Some(pool),
            budget: Arc::new(AllowAllGate),
            cost: Arc::new(Recorder::default()),
            ..AppDeps::default()
        },
    )
}

/// IRM-1.1: a short prompt records the small hint, but length alone no longer reroutes to the
/// customer-eligible small provider; the baseline chain serves it.
/// @verify=IRM-1.1
#[tokio::test]
async fn short_prompt_records_small_hint_without_rerouting() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    let state = hint_state(db.pool.clone(), address, true, "enforce").await;

    let response = send_request(state, hint_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["requested_model"], "local-llm");
    assert_eq!(row["route_hint"], "tier-small");
    assert_eq!(row["route_hint_reason"], "short_prompt");
}

/// Streamed half of IRM-1.1: the hint is recorded in shadow, but the baseline provider serves.
#[tokio::test]
async fn streamed_router_pick_records_small_hint_without_rerouting() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stream_stub_provider().await;
    let state = hint_state(db.pool.clone(), address, true, "enforce").await;

    let body = Body::from(
        json!({
            "model": "gemma",
            "messages": [{"role": "user", "content": "stream"}],
            "max_tokens": 8,
            "stream": true
        })
        .to_string(),
    );
    let response = send_request(state, body).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");

    wait_for_rows(&db.pool, 1).await;
    let row = one_row(&db.pool).await;
    assert_eq!(row["streamed"], true);
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-small");
}

/// AR-2: eligibility changes the population, not the shape rules — tools and long prompts keep
/// the default chain (and so the primary engine).
#[tokio::test]
async fn a_long_or_tool_bearing_router_pick_keeps_the_default_chain() {
    let address = stub_provider().await;

    let with_tools = common::fresh().await;
    conveyor_inference_router::db::migrate(&with_tools.pool)
        .await
        .expect("migrations");
    let state = hint_state(with_tools.pool.clone(), address, true, "enforce").await;
    let body = Body::from(
        json!({
            "model": "gemma",
            "messages": [{"role": "user", "content": "use the lookup tool"}],
            "max_tokens": 8,
            "tools": [{"type": "function", "function": {"name": "lookup", "parameters": {}}}]
        })
        .to_string(),
    );
    let response = send_request(state, body).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&with_tools.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-medium");
    assert_eq!(row["route_hint_reason"], "tools");

    let long = common::fresh().await;
    conveyor_inference_router::db::migrate(&long.pool)
        .await
        .expect("migrations");
    let state = hint_state(long.pool.clone(), address, true, "enforce").await;
    let body = Body::from(
        json!({
            "model": "gemma",
            "messages": [{"role": "user", "content": "x".repeat(8000)}],
            "max_tokens": 8
        })
        .to_string(),
    );
    let response = send_request(state, body).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&long.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-medium");
    assert_eq!(row["route_hint_reason"], "long_prompt");
}

/// AR-4: an explicit model is the caller's own choice; an eligible hint never overrides it.
#[tokio::test]
async fn an_explicit_pin_beats_an_eligible_hinted_owner() {
    let db = common::fresh().await;
    conveyor_inference_router::db::migrate(&db.pool)
        .await
        .expect("migrations");
    let address = stub_provider().await;
    let state = hint_state(db.pool.clone(), address, true, "enforce").await;

    // `local-llm` is owned by stub-openai; the hint would pick stub-low for this short prompt.
    let body = Body::from(
        json!({
            "model": "local-llm",
            "messages": [{"role": "user", "content": "classify this"}],
            "max_tokens": 8
        })
        .to_string(),
    );
    let response = send_request(state, body).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&db.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["requested_model"], "local-llm");
    assert_eq!(row["route_hint"], "tier-small");
}

/// AR-7: the kill switch leaves selection byte-identical even with an eligible low tier.
#[tokio::test]
async fn off_and_shadow_keep_the_chain_for_an_eligible_owner() {
    let address = stub_provider().await;

    let off = common::fresh().await;
    conveyor_inference_router::db::migrate(&off.pool)
        .await
        .expect("migrations");
    let state = hint_state(off.pool.clone(), address, true, "off").await;
    let response = send_request(state, hint_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&off.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], Value::Null);

    let shadow = common::fresh().await;
    conveyor_inference_router::db::migrate(&shadow.pool)
        .await
        .expect("migrations");
    let state = hint_state(shadow.pool.clone(), address, true, "shadow").await;
    let response = send_request(state, hint_request()).await;
    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let row = one_row(&shadow.pool).await;
    assert_eq!(row["served_provider"], "stub-openai");
    assert_eq!(row["route_hint"], "tier-small");
}
