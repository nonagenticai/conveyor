//! A reasoning trace is never served as the answer (#3498).
//!
//! An OpenAI-compatible upstream that answers with `content: null` and a reasoning trace must
//! parse to empty content with the trace only in `reasoning_content`, so the blank-completion
//! retry/refusal path owns it. The Anthropic `/v1/messages` conversion renders the trace as one
//! `thinking` block and never repeats it as text.

use std::time::Duration;

use axum::routing::post;
use axum::{Json, Router};
use conveyor_inference_router::catalog::Catalog;
use conveyor_inference_router::contract::schemas::{ChatCompletionRequest, ChatCompletionResponse};
use conveyor_inference_router::provider::Provider;
use conveyor_inference_router::provider::openai::OpenAiProvider;
use conveyor_inference_router::router::messages::to_anthropic_response;
use serde_json::{Value, json};

/// A stub upstream that answers every completion with `body`.
async fn stub(body: Value) -> String {
    let app = Router::new().route(
        "/v1/chat/completions",
        post(move |Json(_request): Json<Value>| {
            let body = body.clone();
            async move { Json(body) }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move { axum::serve(listener, app).await.expect("stub serves") });
    format!("http://{address}/v1")
}

async fn provider(endpoint: &str) -> OpenAiProvider {
    let catalog = Catalog::from_yaml(&format!(
        "providers:\n  - name: stub\n    enabled: true\n    customer_eligible: true\n    protocol: openai\n    endpoint: {endpoint}\n    model: local-llm\ndefault_chain: [stub]\n"
    ))
    .expect("catalog");
    OpenAiProvider::new(
        catalog.provider("stub").expect("provider entry"),
        Duration::from_secs(2),
    )
    .expect("provider")
}

fn request(model: &str) -> ChatCompletionRequest {
    serde_json::from_value(json!({
        "model": model,
        "messages": [{"role": "user", "content": "hello"}],
        "max_tokens": 16,
        "temperature": 0.1
    }))
    .expect("request")
}

/// @verify=irr1.1
#[tokio::test]
async fn a_reasoning_only_response_parses_to_empty_content_with_its_trace_kept() {
    let endpoint = stub(json!({
        "id": "x",
        "model": "local-llm",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": null, "reasoning": "the answer"},
            "finish_reason": "stop"
        }],
        "usage": {}
    }))
    .await;
    let provider = provider(&endpoint).await;
    let response = provider
        .complete(&request("local-llm"), None)
        .await
        .expect("parsed");
    let message = &response.response.choices[0].message;
    assert_eq!(message.content, json!(""));
    assert_eq!(message.reasoning_content.as_deref(), Some("the answer"));
}

/// @verify=irr1.2
#[tokio::test]
async fn a_tool_call_response_with_null_content_keeps_null_content() {
    let endpoint = stub(json!({
        "id": "y",
        "model": "local-llm",
        "choices": [{
            "index": 0,
            "message": {
                "role": "assistant",
                "content": null,
                "reasoning": "planning the call",
                "tool_calls": [{
                    "id": "call_1",
                    "type": "function",
                    "function": {"name": "Bash", "arguments": "{\"cmd\":\"ls\"}"}
                }]
            },
            "finish_reason": "tool_calls"
        }],
        "usage": {}
    }))
    .await;
    let provider = provider(&endpoint).await;
    let response = provider
        .complete(&request("local-llm"), None)
        .await
        .expect("parsed");
    let message = &response.response.choices[0].message;
    assert_eq!(message.content, Value::Null);
    assert_eq!(
        message.reasoning_content.as_deref(),
        Some("planning the call")
    );
    let calls = message.tool_calls.as_ref().expect("tool call preserved");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].id, "call_1");
    assert_eq!(calls[0].function.name, "Bash");
    assert_eq!(calls[0].function.arguments, r#"{"cmd":"ls"}"#);
}

/// @verify=irr1.3
#[tokio::test]
async fn a_normal_answer_with_a_reasoning_trace_keeps_its_content() {
    let endpoint = stub(json!({
        "id": "z",
        "model": "local-llm",
        "choices": [{
            "index": 0,
            "message": {
                "role": "assistant",
                "content": "hello back",
                "reasoning_content": "reasoned first"
            },
            "finish_reason": "stop"
        }],
        "usage": {}
    }))
    .await;
    let provider = provider(&endpoint).await;
    let response = provider
        .complete(&request("local-llm"), None)
        .await
        .expect("parsed");
    let message = &response.response.choices[0].message;
    assert_eq!(message.content, json!("hello back"));
    assert_eq!(message.reasoning_content.as_deref(), Some("reasoned first"));
}

/// @verify=irr2.1
#[test]
fn reasoning_only_becomes_a_single_thinking_block() {
    let response: ChatCompletionResponse = serde_json::from_str(
        r#"{"id":"chatcmpl-4","model":"local-llm",
            "choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"","reasoning_content":"thought"}}],
            "usage":{"prompt_tokens":5,"completion_tokens":7,"total_tokens":12}}"#,
    )
    .expect("a valid completion");
    let message = to_anthropic_response(&response);
    let blocks = message["content"].as_array().expect("content");
    assert_eq!(blocks.len(), 1);
    assert_eq!(
        blocks[0],
        json!({"type":"thinking","thinking":"thought","signature":""})
    );
    assert!(
        blocks.iter().all(|block| block["type"] != "text"),
        "a reasoning-only answer carries no text block: {message}"
    );
}

/// @verify=irr2.2
#[test]
fn reasoning_content_becomes_a_thinking_block_before_text() {
    let response: ChatCompletionResponse = serde_json::from_str(
        r#"{"id":"chatcmpl-3","model":"local-llm",
            "choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"answer","reasoning_content":"thought"}}],
            "usage":{"prompt_tokens":5,"completion_tokens":7,"total_tokens":12}}"#,
    )
    .expect("a valid completion");
    let message = to_anthropic_response(&response);
    assert_eq!(
        message["content"][0],
        json!({"type":"thinking","thinking":"thought","signature":""})
    );
    assert_eq!(
        message["content"][1],
        json!({"type":"text","text":"answer"})
    );
    assert_eq!(message["content"].as_array().expect("content").len(), 2);
}
