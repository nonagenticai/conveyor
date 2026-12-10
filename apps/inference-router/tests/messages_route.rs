//! `POST /v1/messages` driven end to end through a stubbed provider.
//!
//! The unit tests in `router::messages` prove the translation tables; these prove the route:
//! that a Claude-Code-shaped request reaches the provider through the one completions path and
//! comes back in the Anthropic dialect, that a body larger than axum's 2 MB default is accepted,
//! and that a tool call survives the round trip.

use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::response::IntoResponse;
use axum::routing::post;
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::config::Config;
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
                let frames = [
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{"role":"assistant","content":"stub "},"finish_reason":null}]}"#,
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[{"index":0,"delta":{"content":"stream"},"finish_reason":"stop"}]}"#,
                    r#"data: {"id":"chatcmpl-stub","object":"chat.completion.chunk","created":0,"model":"metric-model","choices":[],"usage":{"prompt_tokens":9,"completion_tokens":2,"total_tokens":11}}"#,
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
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: http://{address}/v1\n    model: metric-model\ndefault_chain: [stub]\n"
    ))
    .expect("catalog");
    let router = RouterService::new(catalog, Duration::from_secs(1)).expect("router");
    let state = AppState::with_deps(
        Config::from_lookup(|_| None).expect("defaults"),
        router,
        AppDeps::default(),
    );
    api_router(state)
}

fn message_request(body: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/v1/messages")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request")
}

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
