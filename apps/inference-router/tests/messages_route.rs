//! `POST /v1/messages` driven end to end through a stubbed provider.
//!
//! The unit tests in `router::messages` prove the translation tables; these prove the route:
//! that a Claude-Code-shaped request reaches the provider through the one completions path and
//! comes back in the Anthropic dialect, that a body larger than axum's 2 MB default is accepted,
//! and that a tool call survives the round trip.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
use conveyor_inference_router::metering::{CostEvent, CostSink};
use conveyor_inference_router::metrics::{preseed, router as metrics_router};
use conveyor_inference_router::provider::BoxFuture;
use conveyor_inference_router::router::router as api_router;
use conveyor_inference_router::routing::RouterService;
use conveyor_inference_router::state::{AppDeps, AppState};
use serde_json::{Value, json};
use tower::ServiceExt;

/// One provider process: a completion, an SSE stream, or a tool call, chosen by `behaviour`.
async fn provider(behaviour: &'static str) -> std::net::SocketAddr {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(move |axum::Json(body): axum::Json<Value>| async move {
            let streaming = body
                .get("stream")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            if streaming {
                let text_frames = [
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{"role":"assistant","content":"stub "},"finish_reason":null}]}"#,
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{"content":"stream"},"finish_reason":"stop"}]}"#,
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[],"usage":{"prompt_tokens":9,"completion_tokens":2,"total_tokens":11}}"#,
                    "data: [DONE]",
                ];
                // A tool call arrives as two argument fragments, exactly as an OpenAI-compatible
                // backend streams it; the adapter must open ONE tool_use block and carry both.
                let tool_frames = [
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call_1","type":"function","function":{"name":"Bash","arguments":"{\"cmd\":"}}]}}]}"#,
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"arguments":"\"ls\"}"}}]},"finish_reason":"tool_calls"}]}"#,
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[],"usage":{"prompt_tokens":9,"completion_tokens":6,"total_tokens":15}}"#,
                    "data: [DONE]",
                ];
                let frames: &[&str] = if behaviour == "tool_stream" {
                    &tool_frames
                } else {
                    &text_frames
                };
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
            if behaviour == "tool" {
                return axum::Json(json!({
                    "id": "chatcmpl-stub",
                    "model": "metric-model",
                    "choices": [{
                        "index": 0,
                        "finish_reason": "tool_calls",
                        "message": {
                            "role": "assistant",
                            "content": null,
                            "tool_calls": [{
                                "id": "call_1",
                                "type": "function",
                                "function": {"name": "Bash", "arguments": "{\"command\":\"ls\"}"}
                            }]
                        }
                    }],
                    "usage": {"prompt_tokens": 12, "completion_tokens": 6, "total_tokens": 18}
                }))
                .into_response();
            }
            axum::Json(json!({
                "id": "chatcmpl-stub",
                "model": "metric-model",
                "served_model": "metric-model",
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "hello back"},
                    "finish_reason": "stop"
                }],
                "usage": {"prompt_tokens": 5, "completion_tokens": 2, "total_tokens": 7}
            }))
            .into_response()
        }),
    )
    // The provider side accepts the same body size the route does: a real backend takes the
    // prompt, so a 2 MB stub limit would fail the test for the stub's reason, not the router's.
    .layer(axum::extract::DefaultBodyLimit::max(32 * 1024 * 1024));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub serves");
    });
    address
}

/// The service with one hermetic provider: no ledger pool, no budget gate, no licence
/// introspector — the same dependency set the completions tests drive.
fn configured(address: std::net::SocketAddr) -> Router {
    configured_with_introspection(address, None)
}

/// [`configured`], with the licence gate's mode chosen by the test. `Some("enforce")` is the
/// production gate; the default (`None`) is `Mode::Off`, the hermetic path the other tests drive.
fn configured_with_introspection(
    address: std::net::SocketAddr,
    mode: Option<&'static str>,
) -> Router {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: metric-model\ndefault_chain: [stub]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let config = Config::from_lookup(|key| {
        if key == "INFERENCE_ROUTER_INTROSPECT_MODE" {
            mode.map(str::to_owned)
        } else {
            None
        }
    })
    .expect("defaults");
    let state = AppState::with_deps(config, router, AppDeps::default());
    api_router(state)
}

/// A provider that records every request body it receives, so a test can assert what the adapter
/// actually put on the wire rather than what a translation helper returns in isolation.
async fn recording_provider() -> (std::net::SocketAddr, Arc<Mutex<Vec<Value>>>) {
    let captured = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&captured);
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(move |axum::Json(body): axum::Json<Value>| {
                let sink = Arc::clone(&sink);
                async move {
                    sink.lock().expect("capture lock").push(body);
                    axum::Json(json!({
                        "id": "chatcmpl-stub",
                        "model": "metric-model",
                        "served_model": "metric-model",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "ok"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
                    }))
                }
            }),
        )
        .layer(axum::extract::DefaultBodyLimit::max(32 * 1024 * 1024));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub serves");
    });
    (address, captured)
}

/// A provider that counts the requests it receives. Zero after a refusal is the direct evidence
/// that the licence gate ran before anything was dialled, not merely that the status looked right.
async fn counting_provider() -> (std::net::SocketAddr, Arc<AtomicUsize>) {
    let attempts = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&attempts);
    let app = Router::new()
        .route(
            "/v1/chat/completions",
            post(move |axum::Json(_body): axum::Json<Value>| {
                let counter = Arc::clone(&counter);
                async move {
                    counter.fetch_add(1, Ordering::SeqCst);
                    axum::Json(json!({
                        "id": "chatcmpl-stub",
                        "model": "metric-model",
                        "served_model": "metric-model",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "hello back"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"prompt_tokens": 5, "completion_tokens": 2, "total_tokens": 7}
                    }))
                }
            }),
        )
        .layer(axum::extract::DefaultBodyLimit::max(32 * 1024 * 1024));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub serves");
    });
    (address, attempts)
}

/// A cost sink that always confirms delivery, so `inference_router_tokens_total` is booked.
struct DeliveringSink;

impl CostSink for DeliveringSink {
    fn emit<'a>(&'a self, _event: &'a CostEvent) -> BoxFuture<'a, bool> {
        Box::pin(async move { true })
    }
}

/// The one-provider service with a confirming cost sink and its token series pre-seeded at zero.
fn configured_metered(
    provider: &str,
    address: std::net::SocketAddr,
    cost: Arc<dyn CostSink>,
) -> Router {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: {provider}\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: metric-model\ndefault_chain: [{provider}]\n"
    ))
    .expect("catalog");
    preseed(&[provider.to_owned()]);
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps {
            cost,
            ..AppDeps::default()
        },
    );
    api_router(state)
}

async fn scrape() -> String {
    let response = metrics_router()
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .expect("metrics request"),
        )
        .await
        .expect("the metrics router answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 4 * 1024 * 1024)
        .await
        .expect("metrics body");
    String::from_utf8(bytes.to_vec()).expect("metrics body is UTF-8")
}

/// The value of the `tokens_total` series for one provider and kind (0.0 when pre-seeded at zero).
fn tokens_total(body: &str, provider: &str, kind: &str) -> f64 {
    body.lines()
        .filter(|line| line.starts_with("inference_router_tokens_total"))
        .find(|line| {
            line.contains(&format!("provider=\"{provider}\""))
                && line.contains(&format!("kind=\"{kind}\""))
        })
        .and_then(|line| line.rsplit(' ').next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0.0)
}

fn message_request(body: Value) -> Request<Body> {
    message_request_as(body, None)
}

/// The same request, optionally asserting a tenant. `Mode::Off` takes the asserted tenant from
/// `X-Tenant-Id`; `Mode::Enforce` (the unlicensed test) sends no credential at all.
fn message_request_as(body: Value, tenant: Option<&str>) -> Request<Body> {
    let mut builder = Request::builder()
        .method("POST")
        .uri("/v1/messages")
        .header("content-type", "application/json");
    if let Some(tenant) = tenant {
        builder = builder.header("x-tenant-id", tenant);
    }
    builder.body(Body::from(body.to_string())).expect("request")
}

/// @verify=IRMSG.1.1
#[tokio::test]
async fn a_turn_comes_back_as_an_anthropic_message() {
    let address = provider("text").await;
    let response = configured(address)
        .oneshot(message_request(json!({
            "model": "metric-model",
            "max_tokens": 64,
            "system": "be terse",
            "messages": [{"role": "user", "content": "hello"}]
        })))
        .await
        .expect("the route answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("an Anthropic message");
    assert_eq!(body["type"], "message");
    assert_eq!(body["role"], "assistant");
    assert_eq!(body["content"][0]["type"], "text");
    assert_eq!(body["content"][0]["text"], "hello back");
    assert_eq!(body["usage"]["input_tokens"], 5);
    assert_eq!(body["usage"]["output_tokens"], 2);
}

/// @verify=IRMSG.1.2
#[tokio::test]
async fn a_streamed_turn_comes_back_as_the_anthropic_event_sequence() {
    let address = provider("text").await;
    let response = configured(address)
        .oneshot(message_request(json!({
            "model": "metric-model",
            "max_tokens": 64,
            "stream": true,
            "messages": [{"role": "user", "content": "hello"}]
        })))
        .await
        .expect("the route answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let body = String::from_utf8(bytes.to_vec()).expect("UTF-8 SSE");
    assert!(
        body.contains("event: message_start"),
        "opening event: {body}"
    );
    assert_eq!(
        body.matches("\"text_delta\"").count(),
        2,
        "two deltas: {body}"
    );
    assert!(body.contains("\"text\":\"stub \""));
    assert!(body.contains("\"text\":\"stream\""));
    assert_eq!(body.matches("event: content_block_stop").count(), 1);
    assert!(body.contains("event: message_delta"));
    assert!(body.contains("\"output_tokens\":2"));
    assert!(
        body.trim_end()
            .ends_with("event: message_stop\ndata: {\"type\":\"message_stop\"}")
    );
}

#[tokio::test]
async fn a_tool_call_comes_back_as_a_tool_use_block() {
    let address = provider("tool").await;
    let response = configured(address)
        .oneshot(message_request(json!({
            "model": "metric-model",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "list the files"}],
            "tools": [{"name": "Bash", "description": "run a command", "input_schema": {"type": "object"}}]
        })))
        .await
        .expect("the route answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("an Anthropic message");
    assert_eq!(body["stop_reason"], "tool_use");
    assert_eq!(body["content"][0]["type"], "tool_use");
    assert_eq!(body["content"][0]["name"], "Bash");
    assert_eq!(body["content"][0]["input"]["command"], "ls");
}

/// @verify=IRMSG.4.1
#[tokio::test]
async fn a_body_larger_than_the_default_limit_is_accepted() {
    let address = provider("text").await;
    // Four megabytes of user text: larger than axum's 2 MB default and larger than the 3.2 MB a
    // measured Claude Code turn carried.
    let long = "x".repeat(4 * 1024 * 1024);
    let response = configured(address)
        .oneshot(message_request(json!({
            "model": "metric-model",
            "max_tokens": 16,
            "messages": [{"role": "user", "content": long}]
        })))
        .await
        .expect("the route answers");
    assert_ne!(
        response.status(),
        StatusCode::PAYLOAD_TOO_LARGE,
        "the route must not be limited to axum's 2 MB default"
    );
    assert_eq!(response.status(), StatusCode::OK);
}

/// @verify=IRMSG.2.1
#[tokio::test]
async fn a_tool_round_trip_reaches_the_provider_with_the_tool_message_before_user_text() {
    let (address, captured) = recording_provider().await;
    let response = configured(address)
        .oneshot(message_request(json!({
            "model": "metric-model",
            "max_tokens": 64,
            "messages": [
                {
                    "role": "assistant",
                    "content": [
                        {"type": "text", "text": "running it"},
                        {"type": "tool_use", "id": "toolu_1", "name": "Bash", "input": {"cmd": "ls"}}
                    ]
                },
                {
                    "role": "user",
                    "content": [
                        {"type": "tool_result", "tool_use_id": "toolu_1", "content": "a.txt"},
                        {"type": "text", "text": "what next?"}
                    ]
                }
            ]
        })))
        .await
        .expect("the route answers");
    assert_eq!(response.status(), StatusCode::OK);

    let seen = captured.lock().expect("capture lock");
    let body = seen.last().expect("the provider was dialled once");
    let messages = body["messages"].as_array().expect("messages");
    assert_eq!(
        messages.len(),
        3,
        "assistant, tool, then user — the ordering an OpenAI-compatible backend validates: {body}"
    );
    assert_eq!(messages[0]["role"], "assistant");
    assert_eq!(messages[0]["content"], "running it");
    assert_eq!(messages[0]["tool_calls"][0]["id"], "toolu_1");
    assert_eq!(messages[0]["tool_calls"][0]["function"]["name"], "Bash");
    assert_eq!(
        messages[0]["tool_calls"][0]["function"]["arguments"],
        r#"{"cmd":"ls"}"#
    );
    assert_eq!(messages[1]["role"], "tool");
    assert_eq!(messages[1]["tool_call_id"], "toolu_1");
    assert_eq!(messages[1]["content"], "a.txt");
    assert_eq!(messages[2]["role"], "user");
    assert_eq!(messages[2]["content"], "what next?");
}

/// @verify=IRMSG.2.2
#[tokio::test]
async fn a_streamed_tool_call_opens_one_tool_use_block_with_two_json_deltas() {
    let address = provider("tool_stream").await;
    let response = configured(address)
        .oneshot(message_request(json!({
            "model": "metric-model",
            "max_tokens": 64,
            "stream": true,
            "messages": [{"role": "user", "content": "list the files"}],
            "tools": [{"name": "Bash", "description": "run a command", "input_schema": {"type": "object"}}]
        })))
        .await
        .expect("the route answers");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let body = String::from_utf8(bytes.to_vec()).expect("UTF-8 SSE");
    assert_eq!(
        body.matches("\"type\":\"tool_use\"").count(),
        1,
        "exactly one tool_use block opens: {body}"
    );
    assert!(body.contains("\"id\":\"call_1\""));
    assert!(body.contains("\"name\":\"Bash\""));
    assert_eq!(
        body.matches("\"type\":\"input_json_delta\"").count(),
        2,
        "the two argument fragments are two input_json_delta events: {body}"
    );
    assert_eq!(
        body.matches("\"type\":\"content_block_start\"").count(),
        1,
        "the fragments share one content block: {body}"
    );
    assert!(
        body.contains("\"stop_reason\":\"tool_use\""),
        "the closing delta names tool_use: {body}"
    );
}

/// @verify=IRMSG.3.1
#[tokio::test]
async fn a_messages_turn_books_the_tokens_on_the_router_counter() {
    let provider_name = "stub-messages-metered";
    // `Mode::Off` reads the asserted tenant from `X-Tenant-Id`; a cost event without one is
    // correctly refused before the token families, so the row is the precondition for this test.
    const ATTRIBUTABLE_TENANT: &str = "7d9c2b6e-0f3a-4a57-9c1e-2b6a1f0e4d55";
    let address = provider("text").await;
    let router = configured_metered(provider_name, address, Arc::new(DeliveringSink));

    let before = scrape().await;
    let response = router
        .oneshot(message_request_as(
            json!({
                "model": "metric-model",
                "max_tokens": 64,
                "messages": [{"role": "user", "content": "hello"}]
            }),
            Some(ATTRIBUTABLE_TENANT),
        ))
        .await
        .expect("the route answers");
    assert_eq!(response.status(), StatusCode::OK);
    let after = scrape().await;

    assert_eq!(
        tokens_total(&after, provider_name, "prompt")
            - tokens_total(&before, provider_name, "prompt"),
        5.0,
        "the served prompt's 5 tokens are booked on inference_router_tokens_total"
    );
    assert_eq!(
        tokens_total(&after, provider_name, "completion")
            - tokens_total(&before, provider_name, "completion"),
        2.0,
        "the served completion's 2 tokens are booked on inference_router_tokens_total"
    );
}

/// @verify=IRMSG.3.2
#[tokio::test]
async fn an_unlicensed_messages_turn_is_refused_without_dialling_a_provider() {
    let (address, attempts) = counting_provider().await;
    let response = configured_with_introspection(address, Some("enforce"))
        .oneshot(message_request(json!({
            "model": "metric-model",
            "max_tokens": 64,
            "messages": [{"role": "user", "content": "hello"}]
        })))
        .await
        .expect("the route answers");
    assert_eq!(
        response.status(),
        StatusCode::UNAUTHORIZED,
        "the delegate's licence gate refuses before the adapter can do anything"
    );
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("an Anthropic error envelope");
    assert_eq!(body["type"], "error");
    assert_eq!(body["error"]["type"], "authentication_error");
    assert_eq!(
        attempts.load(Ordering::SeqCst),
        0,
        "no provider attempt is recorded for an unlicensed caller"
    );
}
