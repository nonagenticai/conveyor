#![cfg(debug_assertions)]
//! The explicit test-only loopback hatch for BYO providers: literal loopback targets are refused
//! before the hatch is enabled, allowed only for loopback test stubs after it is enabled, and
//! private/link-local/metadata literals and loopback-resolving hostnames stay blocked.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use conveyor_inference_router::contract::schemas::ChatCompletionRequest;
use conveyor_inference_router::provider::{self, UpstreamError};
use serde_json::{Value, json};

#[derive(Clone)]
struct Stub {
    hits: Arc<AtomicUsize>,
}

async fn chat_stub(State(stub): State<Stub>, Json(body): Json<Value>) -> Response {
    stub.hits.fetch_add(1, Ordering::SeqCst);
    let model = body
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or("byo-model");
    Json(json!({
        "id": "chatcmpl-hatch",
        "model": model,
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "ok"},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
    }))
    .into_response()
}

/// @verify=IRDEF.11
#[tokio::test]
async fn test_loopback_hatch_is_explicit_and_loopback_only() {
    let hits = Arc::new(AtomicUsize::new(0));
    let app = Router::new()
        .route("/v1/chat/completions", post(chat_stub))
        .with_state(Stub {
            hits: Arc::clone(&hits),
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let endpoint = format!("http://127.0.0.1:{}/v1", address.port());
    let request: ChatCompletionRequest = serde_json::from_value(json!({
        "model": "byo-model",
        "messages": [{"role": "user", "content": "hi"}],
        "max_tokens": 1
    }))
    .expect("request");

    let before = provider::build_byo(
        "byo:before",
        "openai",
        &endpoint,
        Some("sk-test".to_owned()),
        "byo-model",
        &json!({}),
        Duration::from_secs(2),
    )
    .err()
    .expect("literal loopback is refused before the test hatch");
    assert!(
        before
            .to_string()
            .contains("loopback, private, link-local or metadata"),
        "{before}"
    );
    assert_eq!(hits.load(Ordering::SeqCst), 0);

    provider::allow_loopback_targets_for_tests();
    let allowed = provider::build_byo(
        "byo:allowed",
        "openai",
        &endpoint,
        Some("sk-test".to_owned()),
        "byo-model",
        &json!({}),
        Duration::from_secs(2),
    )
    .expect("the explicit hatch allows a literal loopback test stub");
    let response = allowed
        .complete(&request, None)
        .await
        .expect("stub answers");
    assert_eq!(response.response.choices.len(), 1);
    assert_eq!(hits.load(Ordering::SeqCst), 1);

    // The hatch is loopback-only: RFC1918, link-local and metadata literals stay blocked.
    for target in [
        "https://10.0.0.1/v1",
        "https://169.254.169.254/latest",
        "https://[fe80::1]/v1",
    ] {
        let error = provider::build_byo(
            "byo:other",
            "openai",
            target,
            Some("sk-test".to_owned()),
            "byo-model",
            &json!({}),
            Duration::from_secs(2),
        )
        .err()
        .expect(target);
        assert!(
            error
                .to_string()
                .contains("loopback, private, link-local or metadata"),
            "{target}: {error}"
        );
    }

    // The hatch does not weaken the connect-time DNS guard for loopback-resolving hostnames.
    let hostname = provider::build_byo(
        "byo:host",
        "openai",
        &format!("http://localhost:{}/v1", address.port()),
        Some("sk-test".to_owned()),
        "byo-model",
        &json!({}),
        Duration::from_secs(2),
    )
    .expect("build hostname provider");
    let error = hostname
        .complete(&request, None)
        .await
        .expect_err("loopback-resolving hostname stays refused");
    assert!(
        matches!(error, UpstreamError::Transport { .. }),
        "{error:?}"
    );
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}
