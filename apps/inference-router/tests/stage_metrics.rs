//! IRM-4.1 / IRM-4.2: operational stage metrics and bounded Laya coverage counters.
//!
//! The recorder is process-wide; every test uses a unique provider name and asserts movement
//! (or deltas on its own closed-set outcome), never a global absolute count.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::laya::{
    LayaClient, SATURATION_WAIT_PERCENT, record_shadow, request_sha, saturation_bucket,
};
use conveyor_inference_router::metrics;
use conveyor_inference_router::provider::Provider;
use conveyor_inference_router::provider::openai::OpenAiProvider;
use conveyor_inference_router::router::router as api_router;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tower::ServiceExt;

// ── scrape helpers ───────────────────────────────────────────────────────────────────────────

async fn scrape() -> String {
    let response = metrics::router()
        .oneshot(
            Request::get("/metrics")
                .body(Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("the metrics router answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .expect("metrics body");
    String::from_utf8(bytes.to_vec()).expect("metrics body is UTF-8")
}

/// The value of the single series belonging to `metric` that carries every `key="value"` pair.
fn series_value(body: &str, metric: &str, labels: &[(&str, &str)]) -> Option<f64> {
    body.lines()
        .filter(|line| line.starts_with(metric) && line.as_bytes().get(metric.len()) != Some(&b'_'))
        .find(|line| {
            labels
                .iter()
                .all(|(key, value)| line.contains(&format!("{key}=\"{value}\"")))
        })
        .and_then(|line| line.rsplit(' ').next())
        .and_then(|value| value.parse().ok())
}

fn quantity(body: &str, metric: &str, labels: &[(&str, &str)]) -> f64 {
    series_value(body, metric, labels).unwrap_or(0.0)
}

/// Sum every series of `metric` whose labels include `key="value"` — used where one attempt
/// spreads across outcome/caller/path label sets.
fn sum_for_label(body: &str, metric: &str, key: &str, value: &str) -> f64 {
    let needle = format!("{key}=\"{value}\"");
    body.lines()
        .filter(|line| {
            line.starts_with(metric)
                && line.as_bytes().get(metric.len()) != Some(&b'_')
                && line.contains(&needle)
        })
        .filter_map(|line| line.rsplit(' ').next())
        .filter_map(|value| value.parse::<f64>().ok())
        .sum()
}

/// Sum every series of `metric` whose labels include every `key="value"` pair. Laya families
/// carry per-model series (the configured model for a drop/error, the reported model for an
/// answer), so a global delta sums them.
fn laya_total(body: &str, metric: &str, labels: &[(&str, &str)]) -> f64 {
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

/// A tool-free `test-model` request whose saturation bucket lands at or above the overflow
/// threshold, so a saturated admission deterministically skips it.
fn skipped_saturation_request() -> ChatCompletionRequest {
    for index in 0..1000 {
        let request: ChatCompletionRequest = serde_json::from_value(json!({
            "model": "test-model",
            "messages": [{"role": "user", "content": format!("saturated probe {index}")}],
            "max_tokens": 8
        }))
        .expect("request");
        let sha = request_sha(&request);
        if saturation_bucket(&sha) >= SATURATION_WAIT_PERCENT {
            return request;
        }
    }
    panic!("no request found above the saturation threshold");
}

/// Poll the scrape until `condition` holds (spawned ledger finalisation can trail the response).
async fn wait_for(condition: impl Fn(&str) -> bool) -> String {
    for _ in 0..300 {
        let body = scrape().await;
        if condition(&body) {
            return body;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the expected metric observation never appeared");
}

// ── IRM-4.1: provider stub, slot wait, pre-dispatch, attempt duration, TTFT ──────────────────

struct ProviderStub {
    arrived: Notify,
    release: Notify,
    buffered_calls: AtomicUsize,
}

async fn provider_stub_handler(
    State(stub): State<Arc<ProviderStub>>,
    Json(body): Json<Value>,
) -> Response {
    let content = body
        .get("messages")
        .and_then(Value::as_array)
        .and_then(|messages| messages.first())
        .and_then(|message| message.get("content"))
        .and_then(Value::as_str);
    if content == Some("fail-stream") {
        return (StatusCode::INTERNAL_SERVER_ERROR, "upstream broke").into_response();
    }
    if body.get("stream").and_then(Value::as_bool).unwrap_or(false) {
        let frames = [
            r#"data: {"id":"chatcmpl-stage","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{"role":"assistant","content":"hi"},"finish_reason":null}]}"#,
            r#"data: {"id":"chatcmpl-stage","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{},"finish_reason":"stop"}]}"#,
            r#"data: {"id":"chatcmpl-stage","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[],"usage":{"prompt_tokens":1,"completion_tokens":1,"total_tokens":2}}"#,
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
    if stub.buffered_calls.fetch_add(1, Ordering::SeqCst) == 0 {
        stub.arrived.notify_one();
        stub.release.notified().await;
    }
    Json(json!({
        "id": "chatcmpl-stage-completion",
        "model": "metric-model",
        "served_model": "metric-model",
        "choices": [{"index": 0, "message": {"role": "assistant", "content": "done"}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 2, "completion_tokens": 1, "total_tokens": 3}
    }))
    .into_response()
}

async fn start_provider_stub() -> (std::net::SocketAddr, Arc<ProviderStub>) {
    let stub = Arc::new(ProviderStub {
        arrived: Notify::new(),
        release: Notify::new(),
        buffered_calls: AtomicUsize::new(0),
    });
    let app = Router::new()
        .route("/v1/chat/completions", post(provider_stub_handler))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the provider stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    (address, stub)
}

/// @verify=IRM-4.1
#[tokio::test]
async fn slot_wait_and_first_token_are_observed() {
    let _ = metrics::router();
    let provider_name = "stage-metrics-provider";
    let (address, stub) = start_provider_stub().await;
    let yaml = format!(
        "providers:\n  - name: {provider_name}\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: metric-model\n    max_concurrent: 1\ndefault_chain: [{provider_name}]\n"
    );
    let catalog = Catalog::from_yaml(&yaml).expect("catalog");
    let router = RouterService::new(catalog, Duration::from_millis(60)).expect("router");
    let state = AppState::new(Config::from_lookup(|_| None).expect("config"), router);
    let app = api_router(state);

    let before = scrape().await;
    let slot_acquired_before = quantity(
        &before,
        "inference_router_provider_slot_wait_seconds_count",
        &[
            ("provider", provider_name),
            ("path", "buffered"),
            ("outcome", "acquired"),
        ],
    );
    let slot_timeout_before = quantity(
        &before,
        "inference_router_provider_slot_wait_seconds_count",
        &[
            ("provider", provider_name),
            ("path", "buffered"),
            ("outcome", "timeout"),
        ],
    );
    let stream_acquired_before = quantity(
        &before,
        "inference_router_provider_slot_wait_seconds_count",
        &[
            ("provider", provider_name),
            ("path", "stream"),
            ("outcome", "acquired"),
        ],
    );
    let attempt_duration_before = sum_for_label(
        &before,
        "inference_router_provider_attempt_duration_seconds_count",
        "provider",
        provider_name,
    );
    let attempts_before = sum_for_label(
        &before,
        "inference_router_provider_attempts_total",
        "provider",
        provider_name,
    );
    let pre_buffered_before = quantity(
        &before,
        "inference_router_router_pre_dispatch_seconds_count",
        &[("path", "buffered"), ("outcome", "admitted")],
    );
    let pre_stream_before = quantity(
        &before,
        "inference_router_router_pre_dispatch_seconds_count",
        &[("path", "stream"), ("outcome", "admitted")],
    );
    let ledger_write_before = quantity(
        &before,
        "inference_router_ledger_write_seconds_count",
        &[("outcome", "db_not_initialised")],
    );

    // First buffered request: acquires the only slot and holds it inside the stub.
    let buffered_body = json!({
        "model": "metric-model",
        "messages": [{"role": "user", "content": "stage"}],
        "max_tokens": 8
    })
    .to_string();
    let first_app = app.clone();
    let first_body = Body::from(buffered_body.clone());
    let first = tokio::spawn(async move {
        first_app
            .oneshot(
                Request::post("/api/chat/completions")
                    .header("content-type", "application/json")
                    .body(first_body)
                    .expect("request"),
            )
            .await
            .expect("router answers")
            .status()
    });
    tokio::time::timeout(Duration::from_secs(2), stub.arrived.notified())
        .await
        .expect("the first buffered request reached the stub");

    // Second buffered request: waits on the held slot and times out promptly.
    let second = app
        .clone()
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .body(Body::from(buffered_body))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(second.status(), StatusCode::SERVICE_UNAVAILABLE);

    stub.release.notify_one();
    let first_status = tokio::time::timeout(Duration::from_secs(2), first)
        .await
        .expect("the first buffered request completed")
        .expect("task");
    assert_eq!(first_status, StatusCode::OK);

    // Streaming request: succeeds, consumes its first chunk, records TTFT.
    let stream_body = json!({
        "model": "metric-model",
        "messages": [{"role": "user", "content": "stage stream"}],
        "max_tokens": 8,
        "stream": true
    })
    .to_string();
    let stream_response = app
        .clone()
        .oneshot(
            Request::post("/api/chat/completions")
                .header("content-type", "application/json")
                .body(Body::from(stream_body))
                .expect("request"),
        )
        .await
        .expect("router answers");
    assert_eq!(stream_response.status(), StatusCode::OK);
    let streamed = axum::body::to_bytes(stream_response.into_body(), 1024 * 1024)
        .await
        .expect("stream body");
    assert!(!streamed.is_empty());

    // The streamed attempt's ledger/metrics write is spawned at stream end; wait for it.
    let expected_attempts = attempts_before + 3.0;
    let body = wait_for(|current| {
        sum_for_label(
            current,
            "inference_router_provider_attempts_total",
            "provider",
            provider_name,
        ) >= expected_attempts
    })
    .await;

    // Slot wait: one acquired and one timed out on the buffered path, one acquired streaming.
    assert_eq!(
        quantity(
            &body,
            "inference_router_provider_slot_wait_seconds_count",
            &[
                ("provider", provider_name),
                ("path", "buffered"),
                ("outcome", "acquired"),
            ],
        ) - slot_acquired_before,
        1.0,
        "the first buffered call acquired the slot"
    );
    assert_eq!(
        quantity(
            &body,
            "inference_router_provider_slot_wait_seconds_count",
            &[
                ("provider", provider_name),
                ("path", "buffered"),
                ("outcome", "timeout"),
            ],
        ) - slot_timeout_before,
        1.0,
        "the saturated buffered call timed out"
    );
    assert_eq!(
        quantity(
            &body,
            "inference_router_provider_slot_wait_seconds_count",
            &[
                ("provider", provider_name),
                ("path", "stream"),
                ("outcome", "acquired"),
            ],
        ) - stream_acquired_before,
        1.0,
        "the streamed call acquired the slot"
    );
    assert!(
        quantity(
            &body,
            "inference_router_provider_slot_wait_seconds_sum",
            &[
                ("provider", provider_name),
                ("path", "buffered"),
                ("outcome", "acquired"),
            ],
        ) > 0.0,
        "slot wait records a duration, not a zero-only marker"
    );

    // Provider attempt duration shares timing and labels with record_attempt.
    let attempt_duration_count = sum_for_label(
        &body,
        "inference_router_provider_attempt_duration_seconds_count",
        "provider",
        provider_name,
    ) - attempt_duration_before;
    let attempts = sum_for_label(
        &body,
        "inference_router_provider_attempts_total",
        "provider",
        provider_name,
    ) - attempts_before;
    assert_eq!(
        attempts, 3.0,
        "two buffered attempts and one streamed attempt"
    );
    assert_eq!(
        attempt_duration_count, attempts,
        "the attempt-duration histogram count must align with attempts_total"
    );
    assert!(
        sum_for_label(
            &body,
            "inference_router_provider_attempt_duration_seconds_sum",
            "provider",
            provider_name,
        ) > 0.0
    );

    // Router pre-dispatch duration: two buffered admissions and one stream admission.
    assert!(
        quantity(
            &body,
            "inference_router_router_pre_dispatch_seconds_count",
            &[("path", "buffered"), ("outcome", "admitted")],
        ) - pre_buffered_before
            >= 2.0
    );
    assert!(
        quantity(
            &body,
            "inference_router_router_pre_dispatch_seconds_count",
            &[("path", "stream"), ("outcome", "admitted")],
        ) - pre_stream_before
            >= 1.0
    );
    assert!(
        quantity(
            &body,
            "inference_router_router_pre_dispatch_seconds_sum",
            &[("path", "buffered"), ("outcome", "admitted")],
        ) > 0.0
    );

    // Ledger write duration observes the refused-write path too.
    assert!(
        quantity(
            &body,
            "inference_router_ledger_write_seconds_count",
            &[("outcome", "db_not_initialised")],
        ) - ledger_write_before
            >= 3.0,
        "three completions with no ledger pool book three write durations"
    );

    // Time-to-first-token: exactly one observation for the one successful stream.
    assert_eq!(
        quantity(
            &body,
            "inference_router_stream_first_token_seconds_count",
            &[("provider", provider_name)],
        ),
        1.0,
        "a successful stream records one first-token observation"
    );
    assert!(
        quantity(
            &body,
            "inference_router_stream_first_token_seconds_sum",
            &[("provider", provider_name)],
        ) > 0.0
    );

    // A stream whose open fails records NO first-token observation.
    let fail_name = "stage-stream-fail";
    let fail_catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: {fail_name}\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: metric-model\ndefault_chain: [{fail_name}]\n"
    ))
    .expect("fail catalog");
    let fail_provider = OpenAiProvider::new(
        fail_catalog
            .provider(fail_name)
            .expect("fail provider entry"),
        Duration::from_millis(60),
    )
    .expect("fail provider");
    let fail_request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "metric-model",
        "messages": [{"role": "user", "content": "fail-stream"}],
        "max_tokens": 8
    }))
    .expect("fail request");
    assert!(
        Provider::stream(&fail_provider, &fail_request, None)
            .await
            .is_err()
    );
    let after_fail = scrape().await;
    assert_eq!(
        series_value(
            &after_fail,
            "inference_router_stream_first_token_seconds_count",
            &[("provider", fail_name)],
        ),
        None,
        "a failed stream open must not record first-token time"
    );
}

// ── IRM-4.2: Laya coverage counters ──────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq)]
enum LayaStubKind {
    Answer,
    Down,
    Hang,
}

#[derive(Clone)]
struct LayaStub {
    kind: LayaStubKind,
    hits: Arc<AtomicUsize>,
    arrived: Arc<Notify>,
}

async fn laya_stub_handler(State(stub): State<LayaStub>, Json(_body): Json<Value>) -> Response {
    stub.hits.fetch_add(1, Ordering::SeqCst);
    stub.arrived.notify_one();
    match stub.kind {
        LayaStubKind::Answer => Json(json!({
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
                }
            }
        }))
        .into_response(),
        LayaStubKind::Down => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"detail": "down"})),
        )
            .into_response(),
        LayaStubKind::Hang => {
            tokio::time::sleep(Duration::from_secs(5)).await;
            Json(json!({})).into_response()
        }
    }
}

async fn start_laya_stub(kind: LayaStubKind) -> (std::net::SocketAddr, LayaStub) {
    let stub = LayaStub {
        kind,
        hits: Arc::new(AtomicUsize::new(0)),
        arrived: Arc::new(Notify::new()),
    };
    let app = Router::new()
        .route("/v1/systemone", post(laya_stub_handler))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the laya stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    (address, stub)
}

fn config_with(pairs: &[(&str, &str)]) -> Config {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    Config::from_lookup(|key| map.get(key).cloned()).expect("config")
}

fn laya_state(config: Config, ledger: Option<sqlx::PgPool>) -> AppState {
    let catalog = Catalog::from_yaml(
        "providers:\n  - name: laya-test-provider\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://127.0.0.1:1/v1\n    model: test-model\ndefault_chain: [laya-test-provider]\n",
    )
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let laya = Arc::new(LayaClient::from_config(&config));
    AppState::with_deps(
        config,
        router,
        AppDeps {
            ledger,
            laya,
            ..AppDeps::default()
        },
    )
}

fn failing_pool() -> sqlx::PgPool {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    drop(listener);
    sqlx::postgres::PgPoolOptions::new()
        .acquire_timeout(Duration::from_millis(200))
        .connect_lazy(&format!("postgres://unused:unused@127.0.0.1:{port}/unused"))
        .expect("lazy pool")
}

fn plain_request() -> ChatCompletionRequest {
    serde_json::from_value(json!({
        "model": "test-model",
        "messages": [{"role": "user", "content": "please classify this"}],
        "max_tokens": 8
    }))
    .expect("request")
}

fn tool_request() -> ChatCompletionRequest {
    serde_json::from_value(json!({
        "model": "test-model",
        "messages": [{"role": "user", "content": "use a tool"}],
        "max_tokens": 8,
        "tools": [{"type": "function", "function": {"name": "lookup", "parameters": {}}}]
    }))
    .expect("request")
}

fn no_text_request() -> ChatCompletionRequest {
    serde_json::from_value(json!({
        "model": "test-model",
        "messages": [{"role": "system", "content": "system only"}],
        "max_tokens": 8
    }))
    .expect("request")
}

/// @verify=IRM-4.2
#[tokio::test]
async fn laya_coverage_outcomes_are_counted() {
    let _ = metrics::router();
    let before = scrape().await;

    // mode_off: default config (Laya mode off) — the kill switch.
    record_shadow(
        &laya_state(config_with(&[]), None),
        None,
        &plain_request(),
        None,
    );

    // disabled: shadow mode but no licence token — the client is disabled.
    record_shadow(
        &laya_state(
            config_with(&[("INFERENCE_ROUTER_LAYA_MODE", "shadow")]),
            None,
        ),
        None,
        &plain_request(),
        None,
    );

    let enabled_base = [
        ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-token"),
        ("INFERENCE_ROUTER_LAYA_URL", "http://127.0.0.1:1/laya"),
        ("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "100"),
    ];

    // tool-bearing: now sampled and classified; without a ledger pool it ends at no_ledger,
    // and its tool-count bucket is still published.
    record_shadow(
        &laya_state(config_with(&enabled_base), None),
        None,
        &tool_request(),
        None,
    );

    // no_text: a request with no usable user text.
    record_shadow(
        &laya_state(config_with(&enabled_base), None),
        None,
        &no_text_request(),
        None,
    );

    // sampled_out: 0% sampling.
    record_shadow(
        &laya_state(
            config_with(&[
                ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
                ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-token"),
                ("INFERENCE_ROUTER_LAYA_URL", "http://127.0.0.1:1/laya"),
                ("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "0"),
            ]),
            None,
        ),
        None,
        &plain_request(),
        None,
    );

    // no_ledger: sampled and permitted, but no ledger pool to write the row to.
    record_shadow(
        &laya_state(config_with(&enabled_base), None),
        None,
        &plain_request(),
        None,
    );

    let after_early = scrape().await;
    for outcome in [
        "mode_off",
        "disabled",
        "no_text",
        "sampled_out",
        "no_ledger",
    ] {
        let labels = [("outcome", outcome)];
        assert!(
            laya_total(&after_early, "inference_router_laya_shadow_total", &labels)
                - laya_total(&before, "inference_router_laya_shadow_total", &labels)
                >= 1.0,
            "early-drop outcome {outcome} must be counted"
        );
    }
    assert_eq!(
        laya_total(
            &after_early,
            "inference_router_laya_shadow_total",
            &[("outcome", "sampled")]
        ) - laya_total(
            &before,
            "inference_router_laya_shadow_total",
            &[("outcome", "sampled")]
        ),
        2.0,
        "the tool-bearing and plain requests both passed the sample check"
    );
    assert!(
        laya_total(
            &after_early,
            "inference_router_laya_shadow_tools_total",
            &[("tool_bucket", "1")]
        ) >= 1.0,
        "the tool-bearing request publishes its tool-count bucket"
    );

    // Saturated: a hanging first call holds the only permit; the second is dropped.
    let (hang_addr, hang_stub) = start_laya_stub(LayaStubKind::Hang).await;
    let hang_url = format!("http://{hang_addr}");
    let sat_config = config_with(&[
        ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-token"),
        ("INFERENCE_ROUTER_LAYA_URL", &hang_url),
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "1000"),
        ("INFERENCE_ROUTER_LAYA_MAX_CONCURRENCY", "1"),
        ("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "100"),
    ]);
    let sat_state = laya_state(sat_config, Some(failing_pool()));
    let before_sat = scrape().await;
    record_shadow(&sat_state, None, &plain_request(), None);
    tokio::time::timeout(Duration::from_secs(2), hang_stub.arrived.notified())
        .await
        .expect("the first laya observation reached the stub");
    record_shadow(&sat_state, None, &skipped_saturation_request(), None);
    let after_sat = scrape().await;
    assert_eq!(
        laya_total(
            &after_sat,
            "inference_router_laya_shadow_total",
            &[("outcome", "saturated")]
        ) - laya_total(
            &before_sat,
            "inference_router_laya_shadow_total",
            &[("outcome", "saturated")]
        ),
        1.0,
        "the second observation is dropped as saturated"
    );
    assert_eq!(
        laya_total(
            &after_sat,
            "inference_router_laya_shadow_total",
            &[("outcome", "sampled")]
        ) - laya_total(
            &before_sat,
            "inference_router_laya_shadow_total",
            &[("outcome", "sampled")]
        ),
        2.0,
        "both calls passed the sample check"
    );
    assert_eq!(
        laya_total(
            &after_sat,
            "inference_router_laya_shadow_total",
            &[("outcome", "started")]
        ) - laya_total(
            &before_sat,
            "inference_router_laya_shadow_total",
            &[("outcome", "started")]
        ),
        1.0,
        "only the permitted call started classification"
    );
    assert_eq!(hang_stub.hits.load(Ordering::SeqCst), 1);

    // Let the hanging observation time out before the next scenario so it cannot race deltas.
    let timeout_before = laya_total(
        &after_sat,
        "inference_router_laya_shadow_errors_total",
        &[("reason", "timeout")],
    );
    let write_failed_before = laya_total(
        &after_sat,
        "inference_router_laya_shadow_total",
        &[("outcome", "write_failed")],
    );
    let after_timeout = wait_for(|current| {
        laya_total(
            current,
            "inference_router_laya_shadow_errors_total",
            &[("reason", "timeout")],
        ) >= timeout_before + 1.0
            && laya_total(
                current,
                "inference_router_laya_shadow_total",
                &[("outcome", "write_failed")],
            ) >= write_failed_before + 1.0
    })
    .await;
    assert!(
        laya_total(
            &after_timeout,
            "inference_router_laya_shadow_total",
            &[("outcome", "error")]
        ) > laya_total(
            &after_sat,
            "inference_router_laya_shadow_total",
            &[("outcome", "error")]
        )
    );

    // ok: an answering classifier records ok and its latency, then write_failed.
    let (answer_addr, _answer_stub) = start_laya_stub(LayaStubKind::Answer).await;
    let answer_url = format!("http://{answer_addr}");
    let ok_config = config_with(&[
        ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-token"),
        ("INFERENCE_ROUTER_LAYA_URL", &answer_url),
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "2000"),
        ("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "100"),
    ]);
    let ok_state = laya_state(ok_config, Some(failing_pool()));
    let before_ok = scrape().await;
    let ok_before = laya_total(
        &before_ok,
        "inference_router_laya_shadow_total",
        &[("outcome", "ok")],
    );
    let ok_duration_before = laya_total(
        &before_ok,
        "inference_router_laya_shadow_duration_seconds_count",
        &[("outcome", "ok")],
    );
    let ok_write_failed_before = laya_total(
        &before_ok,
        "inference_router_laya_shadow_total",
        &[("outcome", "write_failed")],
    );
    record_shadow(&ok_state, None, &plain_request(), None);
    let after_ok = wait_for(|current| {
        laya_total(
            current,
            "inference_router_laya_shadow_total",
            &[("outcome", "ok")],
        ) >= ok_before + 1.0
            && laya_total(
                current,
                "inference_router_laya_shadow_total",
                &[("outcome", "write_failed")],
            ) >= ok_write_failed_before + 1.0
    })
    .await;
    assert_eq!(
        laya_total(
            &after_ok,
            "inference_router_laya_shadow_duration_seconds_count",
            &[("outcome", "ok")]
        ) - ok_duration_before,
        1.0,
        "a successful classification records the ok latency bucket"
    );
    assert!(
        laya_total(
            &after_ok,
            "inference_router_laya_shadow_duration_seconds_sum",
            &[("outcome", "ok")]
        ) > 0.0
    );
    assert!(
        after_ok
            .lines()
            .filter(|line| line.starts_with("inference_router_laya_shadow"))
            .all(|line| !line.contains("test-model") && !line.contains("http://")),
        "Laya metric labels must never carry model/url/body values"
    );

    // error: a 500 is normalized to http_5xx and records the error latency bucket.
    let (down_addr, _down_stub) = start_laya_stub(LayaStubKind::Down).await;
    let down_url = format!("http://{down_addr}");
    let down_config = config_with(&[
        ("INFERENCE_ROUTER_LAYA_MODE", "shadow"),
        ("INFERENCE_ROUTER_LAYA_LICENCE_TOKEN", "test-token"),
        ("INFERENCE_ROUTER_LAYA_URL", &down_url),
        ("INFERENCE_ROUTER_LAYA_TIMEOUT_MS", "2000"),
        ("INFERENCE_ROUTER_LAYA_SAMPLE_PERCENT", "100"),
    ]);
    let down_state = laya_state(down_config, Some(failing_pool()));
    let before_down = scrape().await;
    let error_before = laya_total(
        &before_down,
        "inference_router_laya_shadow_total",
        &[("outcome", "error")],
    );
    let http_5xx_before = laya_total(
        &before_down,
        "inference_router_laya_shadow_errors_total",
        &[("reason", "http_5xx")],
    );
    let error_duration_before = laya_total(
        &before_down,
        "inference_router_laya_shadow_duration_seconds_count",
        &[("outcome", "error")],
    );
    let down_write_failed_before = laya_total(
        &before_down,
        "inference_router_laya_shadow_total",
        &[("outcome", "write_failed")],
    );
    record_shadow(&down_state, None, &plain_request(), None);
    let after_down = wait_for(|current| {
        laya_total(
            current,
            "inference_router_laya_shadow_total",
            &[("outcome", "error")],
        ) >= error_before + 1.0
            && laya_total(
                current,
                "inference_router_laya_shadow_errors_total",
                &[("reason", "http_5xx")],
            ) >= http_5xx_before + 1.0
            && laya_total(
                current,
                "inference_router_laya_shadow_total",
                &[("outcome", "write_failed")],
            ) >= down_write_failed_before + 1.0
    })
    .await;
    assert_eq!(
        laya_total(
            &after_down,
            "inference_router_laya_shadow_duration_seconds_count",
            &[("outcome", "error")]
        ) - error_duration_before,
        1.0,
        "a failed classification records the error latency bucket"
    );
    assert!(
        laya_total(
            &after_down,
            "inference_router_laya_shadow_duration_seconds_sum",
            &[("outcome", "error")]
        ) > 0.0
    );
    assert_eq!(
        series_value(
            &after_down,
            "inference_router_laya_shadow_errors_total",
            &[("reason", "http_500")],
        ),
        None,
        "raw HTTP status codes must not become labels"
    );
}
