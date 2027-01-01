//! `POST /v1/messages` — the Anthropic Messages dialect, translated onto the one completions path.
//!
//! Claude Code (and anything else pointed at an `ANTHROPIC_BASE_URL`) speaks the Messages API,
//! which an OpenAI-compatible service cannot answer. This module is a pure adapter: it parses the
//! Anthropic request, translates it into the router's own [`ChatCompletionRequest`], hands that to
//! [`create_chat_completion`], and translates the answer back. Nothing here dials a provider,
//! checks a licence or books a token on its own — licence introspection, policy, the budget gate,
//! provider routing, the ledger and `inference_router_tokens_total` all run in the one place they
//! already run, so a call through this route is metered exactly like a `/v1/chat/completions`
//! call. That is the point: a caller that must not be able to spend the local model unmetered.
//!
//! The route is deliberately **not** in `ROUTES`/utoipa. The served OpenAPI document is the
//! captured Python contract (`contract/openapi.lock.json`), which has no Messages API, and
//! `--check-lock` compares implementation to capture. `/v1/chat/completions` and `/v1/models`
//! are the existing precedent for a route that exists without being documented.
//!
//! ## Token accounting on the streaming path
//!
//! The provider's stream carries its usage only in the final chunk (`stream_options.include_usage`
//! is set by the provider client). Anthropic's protocol wants `input_tokens` in the FIRST event,
//! which is exactly the information a streaming proxy cannot have yet. So `message_start` carries
//! a deliberate over-estimate (three characters per token, never an under-estimate, so a client
//! that sizes its context window from it compacts early rather than running off the end), and the
//! closing `message_delta` carries the provider's true `output_tokens`. The non-streaming path
//! carries the provider's exact `usage` on both sides.

use std::collections::{BTreeMap, VecDeque};
use std::convert::Infallible;
use std::time::Duration;

use axum::Json;
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{Value, json};

use super::completions::create_chat_completion;
use crate::contract::chunks::{ChatCompletionChunk, ToolCallDelta};
use crate::contract::schemas::{
    ChatCompletionRequest, ChatCompletionResponse, ChatMessage, Role, ToolCall, ToolCallFunction,
    ToolFunctionSpec, ToolSpec,
};
use crate::routing::CLASSIFICATION_HEADER;
use crate::state::AppState;

/// The largest body this route accepts. Claude Code sends the whole conversation on every turn;
/// a long session was measured at 3.2 MB against the direct vLLM route, and axum's 2 MB default
/// would answer those with a 413 that looks like a router fault.
pub const MAX_BODY: usize = 32 * 1024 * 1024;

// ── the Anthropic wire types ──────────────────────────────────────────────────────────────────

/// `POST /v1/messages` request. Only the fields the adapter uses are typed; unknown fields
/// (`metadata`, …) are ignored rather than refused, because a client that adds one must not lose
/// inference. `thinking` and the effort fields map onto the router's reasoning controls.
#[derive(Debug, Deserialize)]
pub struct MessagesRequest {
    pub model: String,
    #[serde(default)]
    pub max_tokens: Option<u32>,
    #[serde(default)]
    pub system: Option<SystemPrompt>,
    #[serde(default)]
    pub messages: Vec<AnthropicMessage>,
    #[serde(default)]
    pub temperature: Option<f64>,
    #[serde(default)]
    pub top_p: Option<f64>,
    #[serde(default)]
    pub stop_sequences: Option<Vec<String>>,
    #[serde(default)]
    pub stream: bool,
    #[serde(default)]
    pub tools: Option<Vec<AnthropicTool>>,
    #[serde(default)]
    pub tool_choice: Option<Value>,
    #[serde(default)]
    pub thinking: Option<ThinkingConfig>,
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default)]
    pub output_config: Option<OutputConfig>,
}

/// Anthropic extended thinking: `{"type":"enabled","budget_tokens":N}` or `{"type":"disabled"}`.
#[derive(Debug, Deserialize)]
pub struct ThinkingConfig {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub budget_tokens: Option<u64>,
    #[serde(default)]
    pub effort: Option<String>,
}

/// Anthropic output configuration carrying the reasoning effort (`low`|`medium`|`high`|`max`).
#[derive(Debug, Deserialize)]
pub struct OutputConfig {
    #[serde(default)]
    pub effort: Option<String>,
}

/// `system` is a string or a list of text blocks.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum SystemPrompt {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

impl SystemPrompt {
    fn text(&self) -> String {
        match self {
            SystemPrompt::Text(text) => text.clone(),
            SystemPrompt::Blocks(blocks) => blocks
                .iter()
                .filter_map(|block| match block {
                    ContentBlock::Text { text } => Some(text.as_str()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

/// One turn. `role` is `user` or `assistant`; Anthropic has no other role inside `messages`.
#[derive(Debug, Deserialize)]
pub struct AnthropicMessage {
    pub role: String,
    pub content: MessageContent,
}

/// `content` is a plain string or a list of blocks.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum MessageContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

/// One content block. Tagged by `type`; an unknown block type is a deserialization error, which
/// the handler reports as `invalid_request_error` rather than silently dropping content.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentBlock {
    Text {
        text: String,
    },
    Image {
        source: ImageSource,
    },
    ToolUse {
        id: String,
        name: String,
        #[serde(default)]
        input: Value,
    },
    ToolResult {
        tool_use_id: String,
        #[serde(default)]
        content: Option<ToolResultContent>,
    },
    Thinking {
        #[serde(default)]
        thinking: String,
        #[serde(default, rename = "signature")]
        _signature: Option<String>,
    },
    /// Thinking another provider encrypted. No other model can read it, so it is accepted and
    /// left out of the translated turn.
    RedactedThinking {},
}

/// An image is either inline base64 or a URL.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ImageSource {
    Base64 { media_type: String, data: String },
    Url { url: String },
}

/// A tool result's payload: a string or a list of blocks (text and images).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ToolResultContent {
    Text(String),
    Blocks(Vec<ContentBlock>),
}

/// A tool declaration in the Anthropic shape.
#[derive(Debug, Deserialize)]
pub struct AnthropicTool {
    /// Absent or `custom` for a tool the client runs; anything else names a tool that the vendor's
    /// own servers run, which no provider behind this router can.
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub input_schema: Value,
}

impl AnthropicTool {
    fn runs_on_the_client(&self) -> bool {
        self.kind.as_deref().is_none_or(|kind| kind == "custom")
    }
}

/// The refusal for a request whose only tools are run by the vendor's servers: answering it
/// without them would present a guess as a search result.
fn unsupported_tools(request: &MessagesRequest) -> Option<String> {
    let tools = request.tools.as_deref().filter(|tools| !tools.is_empty())?;
    if tools.iter().any(AnthropicTool::runs_on_the_client) {
        return None;
    }
    let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
    Some(format!(
        "server-side tools are not available through this router: {}",
        names.join(", ")
    ))
}

// ── handlers ─────────────────────────────────────────────────────────────────────────────────

/// `POST /v1/messages` — translate in, delegate, translate out.
pub async fn create_message(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let request: MessagesRequest = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(error) => {
            return anthropic_error(
                StatusCode::BAD_REQUEST,
                "invalid_request_error",
                &format!("invalid request body: {error}"),
            );
        }
    };
    if let Some(message) = unsupported_tools(&request) {
        return anthropic_error(StatusCode::BAD_REQUEST, "invalid_request_error", &message);
    }
    let chat = to_chat_request(&request);
    let input_estimate = estimate_prompt_tokens(&chat);
    let ping_interval = Duration::from_millis(state.config().stream_keepalive_ms);
    let chat_body = match serde_json::to_vec(&chat) {
        Ok(body) => body,
        Err(error) => {
            return anthropic_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "api_error",
                &format!("could not serialize the translated request: {error}"),
            );
        }
    };
    let response = create_chat_completion(
        State(state),
        bearer_from_api_key(headers),
        Bytes::from(chat_body),
    )
    .await;
    if !response.status().is_success() {
        return relay_error(response).await;
    }
    if request.stream {
        return stream_response(response, &request.model, input_estimate, ping_interval);
    }
    let bytes = match axum::body::to_bytes(response.into_body(), MAX_BODY).await {
        Ok(bytes) => bytes,
        Err(error) => {
            return anthropic_error(
                StatusCode::BAD_GATEWAY,
                "api_error",
                &format!("reading the completion: {error}"),
            );
        }
    };
    match serde_json::from_slice::<ChatCompletionResponse>(&bytes) {
        Ok(mut completion) => {
            // The client is told the name it asked for, not the tier that name was mapped to.
            completion.model = request.model;
            completion.served_model = None;
            Json(to_anthropic_response(&completion)).into_response()
        }
        Err(error) => anthropic_error(
            StatusCode::BAD_GATEWAY,
            "api_error",
            &format!("decoding the completion: {error}"),
        ),
    }
}

/// `POST /v1/messages/count_tokens` — the client's own context accounting.
///
/// The router has no tokenizer, so this is the same deliberate over-estimate the streaming path
/// uses (three characters per token). Over, never under: a client that sizes its window from this
/// compacts early, while an under-estimate runs off the end of the context.
pub async fn count_tokens(
    State(_state): State<AppState>,
    _headers: HeaderMap,
    body: Bytes,
) -> Response {
    let request: MessagesRequest = match serde_json::from_slice(&body) {
        Ok(request) => request,
        Err(error) => {
            return anthropic_error(
                StatusCode::BAD_REQUEST,
                "invalid_request_error",
                &format!("invalid request body: {error}"),
            );
        }
    };
    let chat = to_chat_request(&request);
    Json(json!({ "input_tokens": estimate_prompt_tokens(&chat) })).into_response()
}

/// `x-api-key` is the Anthropic SDK's credential header; an `ANTHROPIC_API_KEY` client sends it
/// instead of `Authorization`. The router authenticates on `Authorization: Bearer`, so the key is
/// lifted onto that header when it is the only credential present.
fn bearer_from_api_key(mut headers: HeaderMap) -> HeaderMap {
    if headers.contains_key(header::AUTHORIZATION) {
        return headers;
    }
    let Some(key) = headers
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
    else {
        return headers;
    };
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return headers;
    }
    if let Ok(value) = HeaderValue::from_str(&format!("Bearer {trimmed}")) {
        headers.insert(header::AUTHORIZATION, value);
    }
    headers
}

/// Put the upstream's own status and message inside the Anthropic error envelope, so the client
/// prints the reason it already knows how to print instead of a parse failure. The envelope has no
/// place for the router's own reason or for how long to wait, so those stay the headers they were.
async fn relay_error(response: Response) -> Response {
    let status = response.status();
    let kept = [header::RETRY_AFTER.as_str(), CLASSIFICATION_HEADER]
        .map(|name| (name, response.headers().get(name).cloned()));
    let bytes = axum::body::to_bytes(response.into_body(), MAX_BODY)
        .await
        .unwrap_or_default();
    let message = serde_json::from_slice::<Value>(&bytes)
        .ok()
        .and_then(|value| {
            value.get("detail").map(|detail| match detail {
                Value::String(text) => text.clone(),
                other => other.to_string(),
            })
        })
        .unwrap_or_else(|| String::from_utf8_lossy(&bytes).trim().to_owned());
    let mut relayed = anthropic_error(status, error_type(status), &message);
    for (name, value) in kept {
        if let (Ok(name), Some(value)) = (HeaderName::try_from(name), value) {
            relayed.headers_mut().insert(name, value);
        }
    }
    relayed
}

fn anthropic_error(status: StatusCode, kind: &str, message: &str) -> Response {
    let body = json!({"type": "error", "error": {"type": kind, "message": message}});
    (status, Json(body)).into_response()
}

fn error_type(status: StatusCode) -> &'static str {
    match status.as_u16() {
        401 => "authentication_error",
        403 => "permission_error",
        404 => "not_found_error",
        413 => "request_too_large",
        429 => "rate_limit_error",
        code if code >= 500 => "api_error",
        _ => "invalid_request_error",
    }
}

// ── the request translation ──────────────────────────────────────────────────────────────────

/// Translate the Anthropic request into the router's own request.
pub fn to_chat_request(request: &MessagesRequest) -> ChatCompletionRequest {
    let mut messages: Vec<ChatMessage> = Vec::new();
    if let Some(system) = &request.system {
        let text = system.text();
        if !text.is_empty() {
            messages.push(plain(Role::System, Value::String(text)));
        }
    }
    for message in &request.messages {
        append_message(message, &mut messages);
    }
    let (enable_reasoning, reasoning_effort) = reasoning_controls(request);
    ChatCompletionRequest {
        enable_reasoning,
        frequency_penalty: None,
        presence_penalty: None,
        stop: stop_sequences(request.stop_sequences.as_deref()),
        parallel_tool_calls: None,
        chat_template_kwargs: None,
        top_p: request.top_p,
        max_tokens: request.max_tokens,
        messages,
        model: request.model.clone(),
        repetition_penalty: None,
        response_format: None,
        seed: None,
        stream: request.stream,
        // Anthropic's sampling default is 1.0; the router's own default (0.1) belongs to its
        // OpenAI callers, not to a caller that never asked for it.
        temperature: request.temperature.unwrap_or(1.0),
        tool_choice: tool_choice(request.tool_choice.as_ref()),
        tools: request.tools.as_ref().map(|tools| {
            tools
                .iter()
                .filter(|tool| tool.runs_on_the_client())
                .map(to_tool_spec)
                .collect()
        }),
        reasoning_effort,
    }
}

/// The router's reasoning controls from the Anthropic request: `(enable_reasoning, effort)`.
///
/// A client that sends neither `thinking` nor an effort field keeps the historical default
/// (`false`, `None`), so the upstream payload is byte-identical to before. `thinking: disabled`
/// or an effort of `none` turns reasoning off explicitly; `thinking: enabled` or a valid effort
/// turns it on (so does `thinking: adaptive`), defaulting to `high` when only the switch is present (the provider's own
/// default). Effort values map into the provider vocabularies: `minimal`/`low` → `low`,
/// `medium` → `high` (no provider dialect accepts `medium`; measured 400 expected
/// `xhigh`/`high`/`low`/`off`), `high`/`max`/`xhigh` → `high`.
fn reasoning_controls(request: &MessagesRequest) -> (bool, Option<String>) {
    let thinking = request
        .thinking
        .as_ref()
        .map(|thinking| thinking.kind.trim().to_ascii_lowercase());
    let raw_effort = request
        .effort
        .as_deref()
        .or_else(|| {
            request
                .output_config
                .as_ref()
                .and_then(|config| config.effort.as_deref())
        })
        .or_else(|| request.thinking.as_ref().and_then(|t| t.effort.as_deref()));
    let effort = normalize_effort(raw_effort);
    if effort.as_deref() == Some("none") || thinking.as_deref() == Some("disabled") {
        return (false, Some("none".to_owned()));
    }
    if matches!(thinking.as_deref(), Some("enabled" | "adaptive")) || effort.is_some() {
        return (true, Some(effort.unwrap_or_else(|| "high".to_owned())));
    }
    (false, None)
}

fn normalize_effort(raw: Option<&str>) -> Option<String> {
    let value = raw?.trim().to_ascii_lowercase();
    let mapped = match value.as_str() {
        "none" | "off" | "disabled" => "none",
        "minimal" | "low" => "low",
        // Provider reasoning_effort vocabularies have no `medium`; round up so a request above
        // `low` never receives less reasoning than it asked for.
        "medium" | "high" | "max" | "xhigh" => "high",
        _ => return None,
    };
    Some(mapped.to_owned())
}

fn plain(role: Role, content: Value) -> ChatMessage {
    ChatMessage {
        content,
        reasoning_content: None,
        role,
        tool_call_id: None,
        tool_calls: None,
    }
}

fn append_message(message: &AnthropicMessage, out: &mut Vec<ChatMessage>) {
    let mut text: Vec<String> = Vec::new();
    let mut reasoning: Vec<String> = Vec::new();
    let mut parts: Vec<Value> = Vec::new();
    let mut tool_calls: Vec<ToolCall> = Vec::new();
    let mut tool_results: Vec<(String, String)> = Vec::new();
    match &message.content {
        MessageContent::Text(content) => text.push(content.clone()),
        MessageContent::Blocks(blocks) => {
            for block in blocks {
                match block {
                    ContentBlock::Text { text: body } => text.push(body.clone()),
                    ContentBlock::Image { source } => parts.push(image_part(source)),
                    ContentBlock::ToolUse { id, name, input } => tool_calls.push(ToolCall {
                        function: ToolCallFunction {
                            arguments: input.to_string(),
                            name: name.clone(),
                        },
                        id: id.clone(),
                        r#type: "function".to_owned(),
                    }),
                    ContentBlock::ToolResult {
                        tool_use_id,
                        content,
                    } => {
                        tool_results.push((tool_use_id.clone(), tool_result_text(content.as_ref())))
                    }
                    ContentBlock::Thinking { thinking, .. } => reasoning.push(thinking.clone()),
                    ContentBlock::RedactedThinking {} => {}
                }
            }
        }
    }
    let joined = text.join("\n");
    let content = if parts.is_empty() {
        if joined.is_empty() {
            Value::Null
        } else {
            Value::String(joined)
        }
    } else {
        let mut all = Vec::with_capacity(parts.len() + 1);
        if !joined.is_empty() {
            all.push(json!({"type": "text", "text": joined}));
        }
        all.extend(parts);
        Value::Array(all)
    };
    match message.role.as_str() {
        "assistant" => out.push(ChatMessage {
            content,
            reasoning_content: (!reasoning.is_empty()).then(|| reasoning.join("\n")),
            role: Role::Assistant,
            tool_call_id: None,
            tool_calls: (!tool_calls.is_empty()).then_some(tool_calls),
        }),
        // `tool` messages must follow the assistant call they answer, so they are emitted before
        // any accompanying user text — the ordering an OpenAI-compatible server validates.
        _ => {
            for (id, body) in tool_results {
                out.push(ChatMessage {
                    content: Value::String(body),
                    reasoning_content: None,
                    role: Role::Tool,
                    tool_call_id: Some(id),
                    tool_calls: None,
                });
            }
            if content != Value::Null {
                out.push(plain(Role::User, content));
            }
        }
    }
}

fn image_part(source: &ImageSource) -> Value {
    let url = match source {
        ImageSource::Base64 { media_type, data } => format!("data:{media_type};base64,{data}"),
        ImageSource::Url { url } => url.clone(),
    };
    json!({"type": "image_url", "image_url": {"url": url}})
}

fn tool_result_text(content: Option<&ToolResultContent>) -> String {
    match content {
        None => String::new(),
        Some(ToolResultContent::Text(text)) => text.clone(),
        Some(ToolResultContent::Blocks(blocks)) => blocks
            .iter()
            .filter_map(|block| match block {
                ContentBlock::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn stop_sequences(sequences: Option<&[String]>) -> Option<Value> {
    match sequences {
        Some(sequences) if !sequences.is_empty() => Some(json!(sequences)),
        _ => None,
    }
}

fn to_tool_spec(tool: &AnthropicTool) -> ToolSpec {
    let parameters = match &tool.input_schema {
        Value::Object(map) => map
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        _ => BTreeMap::new(),
    };
    ToolSpec {
        function: ToolFunctionSpec {
            description: tool.description.clone(),
            name: tool.name.clone(),
            parameters,
        },
        r#type: "function".to_owned(),
    }
}

fn tool_choice(choice: Option<&Value>) -> Value {
    let Some(choice) = choice else {
        return Value::Null;
    };
    match choice.get("type").and_then(Value::as_str) {
        Some("auto") => json!("auto"),
        Some("any") => json!("required"),
        Some("none") => json!("none"),
        Some("tool") => json!({
            "type": "function",
            "function": {"name": choice.get("name").and_then(Value::as_str).unwrap_or_default()},
        }),
        _ => Value::Null,
    }
}

// ── the response translation ────────────────────────────────────────────────────────────────

/// Translate a completed chat completion into an Anthropic message.
pub fn to_anthropic_response(response: &ChatCompletionResponse) -> Value {
    let choice = response.choices.first();
    let mut content: Vec<Value> = Vec::new();
    if let Some(choice) = choice {
        let reasoning = choice
            .message
            .reasoning_content
            .as_deref()
            .filter(|reasoning| !reasoning.is_empty());
        if let Some(reasoning) = reasoning {
            content.push(json!({
                "type": "thinking",
                "thinking": reasoning,
                "signature": "",
            }));
        }
        let text = content_text(&choice.message.content).unwrap_or_default();
        // The upstream parser never substitutes reasoning into `content`: a reasoning-only
        // answer parses with empty content and its trace lives only in the thinking block
        // above, so it adds no text block. The equality guard still refuses to repeat a
        // trace a caller passed through as content.
        if !text.is_empty() && Some(text.as_str()) != reasoning {
            content.push(json!({"type": "text", "text": text}));
        }
        if let Some(tool_calls) = &choice.message.tool_calls {
            for call in tool_calls {
                let input: Value =
                    serde_json::from_str(&call.function.arguments).unwrap_or_else(|_| json!({}));
                content.push(json!({
                    "type": "tool_use",
                    "id": call.id,
                    "name": call.function.name,
                    "input": input,
                }));
            }
        }
    }
    let usage = &response.usage;
    let mut usage_json = json!({
        "input_tokens": usage.prompt_tokens,
        "output_tokens": usage.completion_tokens,
    });
    if usage.cache_creation_input_tokens > 0 {
        usage_json["cache_creation_input_tokens"] = json!(usage.cache_creation_input_tokens);
    }
    if usage.cache_read_input_tokens > 0 {
        usage_json["cache_read_input_tokens"] = json!(usage.cache_read_input_tokens);
    }
    json!({
        "id": response.id,
        "type": "message",
        "role": "assistant",
        "model": response.served_model.clone().unwrap_or_else(|| response.model.clone()),
        "content": content,
        "stop_reason": stop_reason(choice.map(|choice| choice.finish_reason.as_str())),
        "stop_sequence": Value::Null,
        "usage": usage_json,
    })
}

fn content_text(content: &Value) -> Option<String> {
    match content {
        Value::String(text) => Some(text.clone()),
        Value::Array(parts) => {
            let text = parts
                .iter()
                .filter_map(|part| {
                    (part.get("type").and_then(Value::as_str) == Some("text"))
                        .then(|| part.get("text").and_then(Value::as_str))
                        .flatten()
                })
                .collect::<Vec<_>>()
                .join("");
            Some(text)
        }
        _ => None,
    }
}

/// OpenAI's finish reason in Anthropic's vocabulary.
fn stop_reason(finish_reason: Option<&str>) -> &'static str {
    match finish_reason {
        Some("length") => "max_tokens",
        Some("tool_calls") | Some("function_call") => "tool_use",
        Some("stop") | Some("content_filter") => "end_turn",
        _ => "end_turn",
    }
}

// ── the streaming translation ───────────────────────────────────────────────────────────────

/// Wrap the upstream OpenAI SSE stream in the Anthropic event sequence.
///
/// While the upstream has not produced its first chunk (a long prefill), the stream emits an
/// Anthropic `event: ping` every `ping_interval` so the client's first-response/idle watchdog
/// sees traffic; pings stop once `message_start` has been emitted.
///
/// `model` is the name the client asked for; every event carries it, not the tier it was mapped to.
fn stream_response(
    upstream: Response,
    model: &str,
    input_estimate: i64,
    ping_interval: Duration,
) -> Response {
    let body = upstream.into_body().into_data_stream();
    let state = StreamState {
        model: model.to_owned(),
        input_tokens: input_estimate.max(1),
        ..StreamState::default()
    };
    let ping = Box::pin(tokio::time::sleep(ping_interval));
    let stream = futures_util::stream::unfold(
        (
            body,
            state,
            VecDeque::<Bytes>::new(),
            false, // done
            ping,
        ),
        move |(mut body, mut state, mut out, mut done, mut ping)| async move {
            loop {
                if let Some(frame) = out.pop_front() {
                    return Some((
                        Ok::<Bytes, Infallible>(frame),
                        (body, state, out, done, ping),
                    ));
                }
                if done {
                    return None;
                }
                if state.awaiting_first_chunk() {
                    tokio::select! {
                        biased;
                        chunk = body.next() => match chunk {
                            Some(Ok(chunk)) => state.feed(&chunk, &mut out),
                            Some(Err(error)) => {
                                state.fail(&error.to_string(), &mut out);
                                done = true;
                            }
                            None => {
                                state.close(&mut out);
                                done = true;
                            }
                        },
                        _ = ping.as_mut() => {
                            state.ping(&mut out);
                            ping.as_mut().reset(tokio::time::Instant::now() + ping_interval);
                        }
                    }
                } else {
                    match body.next().await {
                        Some(Ok(chunk)) => state.feed(&chunk, &mut out),
                        Some(Err(error)) => {
                            state.fail(&error.to_string(), &mut out);
                            done = true;
                        }
                        None => {
                            state.close(&mut out);
                            done = true;
                        }
                    }
                }
            }
        },
    );
    Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "text/event-stream; charset=utf-8")
        .header("cache-control", "no-cache")
        .header("connection", "keep-alive")
        .header("x-accel-buffering", "no")
        .body(Body::from_stream(stream))
        .expect("a static response head is valid")
}

#[derive(Default)]
struct StreamState {
    buffer: String,
    started: bool,
    finished: bool,
    id: String,
    model: String,
    input_tokens: i64,
    output_tokens: i64,
    next_index: usize,
    thinking_index: Option<usize>,
    text_index: Option<usize>,
    tool_index: BTreeMap<i32, usize>,
    stop_reason: Option<&'static str>,
}

impl StreamState {
    /// True until the first upstream chunk has emitted `message_start` (or the stream ended).
    fn awaiting_first_chunk(&self) -> bool {
        !self.started && !self.finished
    }

    /// Emit one Anthropic `ping` while the first chunk is still outstanding; after
    /// `message_start` or `message_stop` it is a no-op.
    fn ping(&mut self, out: &mut VecDeque<Bytes>) {
        if self.awaiting_first_chunk() {
            push_event(out, "ping", json!({"type": "ping"}));
        }
    }

    /// Consume one chunk of the upstream body, emitting whatever SSE frames it completes.
    fn feed(&mut self, chunk: &[u8], out: &mut VecDeque<Bytes>) {
        self.buffer.push_str(&String::from_utf8_lossy(chunk));
        while let Some(position) = self.buffer.find("\n\n") {
            let frame: String = self.buffer.drain(..position + 2).collect();
            let payload = frame
                .lines()
                .filter_map(|line| line.strip_prefix("data:"))
                .map(str::trim)
                .find(|payload| !payload.is_empty());
            let Some(payload) = payload else {
                continue;
            };
            if payload == "[DONE]" {
                self.finish(out);
                continue;
            }
            let Ok(value) = serde_json::from_str::<Value>(payload) else {
                continue;
            };
            // The router reports a failure after the response head as an `error` frame. Dropping
            // it would end the turn as an empty success, and the client would never retry.
            if let Some(error) = value.get("error").filter(|error| !error.is_null()) {
                let message = error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("the upstream stream failed");
                self.fail(message, out);
                continue;
            }
            if let Ok(chunk) = serde_json::from_value::<ChatCompletionChunk>(value) {
                self.chunk(&chunk, out);
            }
        }
    }

    fn chunk(&mut self, chunk: &ChatCompletionChunk, out: &mut VecDeque<Bytes>) {
        if !chunk.id.is_empty() {
            self.id = chunk.id.clone();
        }
        if self.model.is_empty() {
            self.model = chunk.model.clone();
        }
        self.start(out);
        if let Some(usage) = &chunk.usage {
            self.output_tokens = usage.completion_tokens;
        }
        for choice in &chunk.choices {
            if let Some(reasoning) = &choice.delta.reasoning_content {
                self.thinking(reasoning, out);
            }
            if let Some(text) = &choice.delta.content {
                self.text(text, out);
            }
            if let Some(calls) = &choice.delta.tool_calls {
                for call in calls {
                    self.tool_call(call, out);
                }
            }
            if let Some(reason) = &choice.finish_reason {
                self.stop_reason = Some(stop_reason(Some(reason.as_str())));
            }
        }
    }

    fn start(&mut self, out: &mut VecDeque<Bytes>) {
        if self.started {
            return;
        }
        self.started = true;
        let id = if self.id.is_empty() {
            "msg_local".to_owned()
        } else {
            self.id.clone()
        };
        push_event(
            out,
            "message_start",
            json!({
                "type": "message_start",
                "message": {
                    "id": id,
                    "type": "message",
                    "role": "assistant",
                    "model": self.model.clone(),
                    "content": [],
                    "stop_reason": Value::Null,
                    "stop_sequence": Value::Null,
                    "usage": {"input_tokens": self.input_tokens, "output_tokens": 0},
                }
            }),
        );
    }

    /// Emit the provider's reasoning as Anthropic `thinking` content: one block opened on the
    /// first non-empty delta and closed before any text or tool block.
    fn thinking(&mut self, thinking: &str, out: &mut VecDeque<Bytes>) {
        if thinking.is_empty() && self.thinking_index.is_none() {
            return;
        }
        self.close_text(out);
        let index = match self.thinking_index {
            Some(index) => index,
            None => {
                let index = self.open_index();
                self.thinking_index = Some(index);
                push_event(
                    out,
                    "content_block_start",
                    json!({
                        "type": "content_block_start",
                        "index": index,
                        "content_block": {
                            "type": "thinking",
                            "thinking": "",
                            "signature": "",
                        },
                    }),
                );
                index
            }
        };
        if !thinking.is_empty() {
            push_event(
                out,
                "content_block_delta",
                json!({
                    "type": "content_block_delta",
                    "index": index,
                    "delta": {"type": "thinking_delta", "thinking": thinking},
                }),
            );
        }
    }

    fn text(&mut self, text: &str, out: &mut VecDeque<Bytes>) {
        self.close_thinking(out);
        let index = match self.text_index {
            Some(index) => index,
            None => {
                let index = self.open_index();
                self.text_index = Some(index);
                push_event(
                    out,
                    "content_block_start",
                    json!({
                        "type": "content_block_start",
                        "index": index,
                        "content_block": {"type": "text", "text": ""},
                    }),
                );
                index
            }
        };
        if !text.is_empty() {
            push_event(
                out,
                "content_block_delta",
                json!({
                    "type": "content_block_delta",
                    "index": index,
                    "delta": {"type": "text_delta", "text": text},
                }),
            );
        }
    }

    fn tool_call(&mut self, call: &ToolCallDelta, out: &mut VecDeque<Bytes>) {
        let index = match self.tool_index.get(&call.index).copied() {
            Some(index) => index,
            None => {
                self.close_thinking(out);
                self.close_text(out);
                let index = self.open_index();
                self.tool_index.insert(call.index, index);
                let name = call
                    .function
                    .as_ref()
                    .and_then(|function| function.get("name"))
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let id = call.id.clone().unwrap_or_else(|| format!("toolu_{index}"));
                push_event(
                    out,
                    "content_block_start",
                    json!({
                        "type": "content_block_start",
                        "index": index,
                        "content_block": {
                            "type": "tool_use",
                            "id": id,
                            "name": name,
                            "input": {},
                        },
                    }),
                );
                index
            }
        };
        let partial = call
            .function
            .as_ref()
            .and_then(|function| function.get("arguments"))
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !partial.is_empty() {
            push_event(
                out,
                "content_block_delta",
                json!({
                    "type": "content_block_delta",
                    "index": index,
                    "delta": {"type": "input_json_delta", "partial_json": partial},
                }),
            );
        }
    }

    fn close_thinking(&mut self, out: &mut VecDeque<Bytes>) {
        if let Some(index) = self.thinking_index.take() {
            push_event(
                out,
                "content_block_stop",
                json!({"type": "content_block_stop", "index": index}),
            );
        }
    }

    fn close_text(&mut self, out: &mut VecDeque<Bytes>) {
        if let Some(index) = self.text_index.take() {
            push_event(
                out,
                "content_block_stop",
                json!({"type": "content_block_stop", "index": index}),
            );
        }
    }

    fn finish(&mut self, out: &mut VecDeque<Bytes>) {
        if self.finished {
            return;
        }
        self.start(out);
        self.close_thinking(out);
        self.close_text(out);
        let mut tool_indices: Vec<usize> = self.tool_index.values().copied().collect();
        tool_indices.sort_unstable();
        for index in tool_indices {
            push_event(
                out,
                "content_block_stop",
                json!({"type": "content_block_stop", "index": index}),
            );
        }
        push_event(
            out,
            "message_delta",
            json!({
                "type": "message_delta",
                "delta": {
                    "stop_reason": self.stop_reason.unwrap_or("end_turn"),
                    "stop_sequence": Value::Null,
                },
                "usage": {"output_tokens": self.output_tokens},
            }),
        );
        push_event(out, "message_stop", json!({"type": "message_stop"}));
        self.finished = true;
    }

    /// The upstream body closed. The router ends every complete answer with `[DONE]`, so a close
    /// without it is an answer cut off in the middle, not a finished turn.
    fn close(&mut self, out: &mut VecDeque<Bytes>) {
        self.fail(
            "the upstream stream ended before the answer was complete",
            out,
        );
    }

    fn fail(&mut self, message: &str, out: &mut VecDeque<Bytes>) {
        if self.finished {
            return;
        }
        push_event(
            out,
            "error",
            json!({"type": "error", "error": {"type": "api_error", "message": message}}),
        );
        self.finished = true;
    }

    fn open_index(&mut self) -> usize {
        let index = self.next_index;
        self.next_index += 1;
        index
    }
}

fn push_event(out: &mut VecDeque<Bytes>, event: &str, data: Value) {
    out.push_back(Bytes::from(format!("event: {event}\ndata: {data}\n\n")));
}

// ── the streaming-path token estimate ───────────────────────────────────────────────────────

/// A deliberate over-estimate of the prompt's token count (three characters per token).
///
/// The router has no tokenizer and the provider reports usage only at the end of a stream, so the
/// opening `message_start` needs a number now. Over, never under: a client that sizes its context
/// window from this compacts early rather than running off the end of the model's window.
pub fn estimate_prompt_tokens(chat: &ChatCompletionRequest) -> i64 {
    let mut chars = 0usize;
    for message in &chat.messages {
        chars += content_chars(&message.content);
        if let Some(calls) = &message.tool_calls {
            for call in calls {
                chars += call.function.name.chars().count();
                chars += call.function.arguments.chars().count();
            }
        }
    }
    if let Some(tools) = &chat.tools {
        for tool in tools {
            chars += tool.function.name.chars().count();
            chars += tool
                .function
                .description
                .as_deref()
                .map(str::len)
                .unwrap_or_default();
            for (key, value) in &tool.function.parameters {
                chars += key.chars().count() + value.to_string().chars().count();
            }
        }
    }
    ((chars as f64) / 3.0).ceil().max(1.0) as i64
}

fn content_chars(content: &Value) -> usize {
    match content {
        Value::String(text) => text.chars().count(),
        Value::Array(parts) => parts
            .iter()
            .map(|part| {
                part.get("text")
                    .and_then(Value::as_str)
                    .map(|text| text.chars().count())
                    .unwrap_or_else(|| part.to_string().chars().count())
            })
            .sum(),
        other => other.to_string().chars().count(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(body: &str) -> MessagesRequest {
        serde_json::from_str(body).expect("a valid request")
    }

    #[test]
    fn a_plain_turn_becomes_a_system_message_and_a_user_message() {
        let request = parse(
            r#"{"model":"local-llm","max_tokens":64,"system":"be terse",
                "messages":[{"role":"user","content":"hello"}]}"#,
        );
        let chat = to_chat_request(&request);
        assert_eq!(chat.messages.len(), 2);
        assert_eq!(chat.messages[0].role, Role::System);
        assert_eq!(chat.messages[0].content, json!("be terse"));
        assert_eq!(chat.messages[1].role, Role::User);
        assert_eq!(chat.messages[1].content, json!("hello"));
        assert_eq!(chat.model, "local-llm");
        assert_eq!(chat.max_tokens, Some(64));
        assert!(!chat.stream);
    }

    #[test]
    fn tool_results_are_emitted_before_the_user_text_that_carries_them() {
        let request = parse(
            r#"{"model":"local-llm","messages":[
                {"role":"assistant","content":[
                    {"type":"text","text":"running it"},
                    {"type":"tool_use","id":"toolu_1","name":"Bash","input":{"cmd":"ls"}}]},
                {"role":"user","content":[
                    {"type":"tool_result","tool_use_id":"toolu_1","content":"a.txt"},
                    {"type":"text","text":"what next?"}]}]}"#,
        );
        let chat = to_chat_request(&request);
        assert_eq!(chat.messages.len(), 3, "assistant, tool, then user");
        let assistant = &chat.messages[0];
        assert_eq!(assistant.role, Role::Assistant);
        assert_eq!(assistant.content, json!("running it"));
        let calls = assistant.tool_calls.as_ref().expect("one tool call");
        assert_eq!(calls[0].id, "toolu_1");
        assert_eq!(calls[0].function.name, "Bash");
        assert_eq!(calls[0].function.arguments, r#"{"cmd":"ls"}"#);
        assert_eq!(chat.messages[1].role, Role::Tool);
        assert_eq!(chat.messages[1].tool_call_id.as_deref(), Some("toolu_1"));
        assert_eq!(chat.messages[1].content, json!("a.txt"));
        assert_eq!(chat.messages[2].role, Role::User);
        assert_eq!(chat.messages[2].content, json!("what next?"));
    }

    #[test]
    fn tools_and_tool_choice_cross_over() {
        let request = parse(
            r#"{"model":"m","messages":[{"role":"user","content":"x"}],
                "tools":[{"name":"Bash","description":"run","input_schema":{"type":"object"}}],
                "tool_choice":{"type":"tool","name":"Bash"}}"#,
        );
        let chat = to_chat_request(&request);
        let tools = chat.tools.as_ref().expect("tools forwarded");
        assert_eq!(tools[0].function.name, "Bash");
        assert_eq!(tools[0].r#type, "function");
        assert_eq!(
            chat.tool_choice,
            json!({"type":"function","function":{"name":"Bash"}})
        );
    }

    #[test]
    fn a_completion_becomes_an_anthropic_message_with_usage() {
        let response: ChatCompletionResponse = serde_json::from_str(
            r#"{"id":"chatcmpl-1","model":"local-llm","served_model":"local-llm",
                "choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"hi there"}}],
                "usage":{"prompt_tokens":11,"completion_tokens":3,"total_tokens":14}}"#,
        )
        .expect("a valid completion");
        let message = to_anthropic_response(&response);
        assert_eq!(message["type"], "message");
        assert_eq!(message["role"], "assistant");
        assert_eq!(
            message["content"][0],
            json!({"type":"text","text":"hi there"})
        );
        assert_eq!(message["stop_reason"], "end_turn");
        assert_eq!(message["usage"]["input_tokens"], 11);
        assert_eq!(message["usage"]["output_tokens"], 3);
    }

    #[test]
    fn a_tool_call_becomes_a_tool_use_block() {
        let response: ChatCompletionResponse = serde_json::from_str(
            r#"{"id":"chatcmpl-2","model":"local-llm",
                "choices":[{"index":0,"finish_reason":"tool_calls","message":{"role":"assistant","content":null,
                  "tool_calls":[{"id":"call_1","type":"function","function":{"name":"Bash","arguments":"{\"cmd\":\"ls\"}"}}]}}],
                "usage":{"prompt_tokens":5,"completion_tokens":7,"total_tokens":12}}"#,
        )
        .expect("a valid completion");
        let message = to_anthropic_response(&response);
        assert_eq!(message["stop_reason"], "tool_use");
        assert_eq!(
            message["content"][0],
            json!({"type":"tool_use","id":"call_1","name":"Bash","input":{"cmd":"ls"}})
        );
    }

    fn chunk(json_line: &str) -> Bytes {
        Bytes::from(format!("data: {json_line}\n\n"))
    }

    fn events(out: &VecDeque<Bytes>) -> Vec<String> {
        out.iter()
            .map(|frame| String::from_utf8_lossy(frame).into_owned())
            .collect()
    }

    #[test]
    fn a_text_stream_opens_and_closes_one_block_and_closes_with_usage() {
        let mut state = StreamState {
            input_tokens: 42,
            ..StreamState::default()
        };
        let mut out = VecDeque::new();
        state.feed(
            &chunk(r#"{"id":"c1","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[{"index":0,"delta":{"role":"assistant","content":"he"}}]}"#),
            &mut out,
        );
        state.feed(
            &chunk(r#"{"id":"c1","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[{"index":0,"delta":{"content":"llo"},"finish_reason":"stop"}]}"#),
            &mut out,
        );
        state.feed(
            &chunk(r#"{"id":"c1","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[],"usage":{"prompt_tokens":42,"completion_tokens":2,"total_tokens":44}}"#),
            &mut out,
        );
        state.feed(b"data: [DONE]\n\n", &mut out);
        let frames = events(&out);
        assert!(frames[0].contains("event: message_start"));
        assert!(frames[0].contains("\"input_tokens\":42"));
        let text: String = frames.concat();
        assert_eq!(text.matches("\"text_delta\"").count(), 2);
        assert!(text.contains("\"text\":\"he\""));
        assert!(text.contains("\"text\":\"llo\""));
        assert_eq!(text.matches("event: content_block_start").count(), 1);
        assert_eq!(text.matches("event: content_block_stop").count(), 1);
        assert!(
            !text.contains("thinking"),
            "a text-only stream gains no thinking events: {text}"
        );
        assert!(text.contains("\"output_tokens\":2"));
        assert!(frames.last().expect("frames").contains("message_stop"));
    }

    #[test]
    fn a_tool_stream_opens_a_tool_block_and_carries_the_partial_json() {
        let mut state = StreamState::default();
        let mut out = VecDeque::new();
        state.feed(
            &chunk(r#"{"id":"c2","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call_1","type":"function","function":{"name":"Bash","arguments":"{\"cmd\":"}}]}}]}"#),
            &mut out,
        );
        state.feed(
            &chunk(r#"{"id":"c2","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"arguments":"\"ls\"}"}}]},"finish_reason":"tool_calls"}]}"#),
            &mut out,
        );
        state.finish(&mut out);
        let text: String = events(&out).concat();
        assert!(text.contains("\"type\":\"tool_use\""));
        assert!(text.contains("\"id\":\"call_1\""));
        assert!(text.contains("\"name\":\"Bash\""));
        assert_eq!(text.matches("input_json_delta").count(), 2);
        assert!(text.contains("partial_json"));
        assert!(text.contains("tool_use"));
        assert!(text.contains("\"stop_reason\":\"tool_use\""));
        assert_eq!(text.matches("event: content_block_stop").count(), 1);
    }

    #[test]
    fn the_estimate_rounds_up_never_down() {
        let request = parse(r#"{"model":"m","messages":[{"role":"user","content":"1234567890"}]}"#);
        let chat = to_chat_request(&request);
        // ten characters, three per token, rounded up
        assert_eq!(estimate_prompt_tokens(&chat), 4);
    }

    #[test]
    fn absent_reasoning_fields_leave_the_default_untouched() {
        let request = parse(r#"{"model":"m","messages":[{"role":"user","content":"hi"}]}"#);
        let chat = to_chat_request(&request);
        assert!(!chat.enable_reasoning);
        assert!(chat.reasoning_effort.is_none());
    }

    #[test]
    fn thinking_and_effort_map_to_the_reasoning_controls() {
        let enabled = parse(
            r#"{"model":"m","thinking":{"type":"enabled","budget_tokens":2048},
                "messages":[{"role":"user","content":"hi"}]}"#,
        );
        let chat = to_chat_request(&enabled);
        assert!(chat.enable_reasoning);
        assert_eq!(chat.reasoning_effort.as_deref(), Some("high"));

        let output_effort = parse(
            r#"{"model":"m","output_config":{"effort":"medium"},
                "messages":[{"role":"user","content":"hi"}]}"#,
        );
        let chat = to_chat_request(&output_effort);
        assert!(chat.enable_reasoning);
        assert_eq!(chat.reasoning_effort.as_deref(), Some("high"));

        let top_level =
            parse(r#"{"model":"m","effort":"max","messages":[{"role":"user","content":"hi"}]}"#);
        let chat = to_chat_request(&top_level);
        assert!(chat.enable_reasoning);
        assert_eq!(chat.reasoning_effort.as_deref(), Some("high"));
    }

    #[test]
    fn a_replayed_thinking_block_is_preserved_as_reasoning_content() {
        let request = parse(
            r#"{"model":"m","messages":[
                {"role":"assistant","content":[
                    {"type":"thinking","thinking":"thought","signature":""},
                    {"type":"text","text":"done"}]},
                {"role":"user","content":"next"}]}"#,
        );
        let chat = to_chat_request(&request);
        let assistant = &chat.messages[0];
        assert_eq!(assistant.reasoning_content.as_deref(), Some("thought"));
        assert_eq!(assistant.content, json!("done"));
    }

    /// `@verify=irr2.1` — a reasoning-only response becomes a single thinking block.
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

    /// `@verify=irr2.2` — thinking followed by a real answer yields thinking then text.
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

    #[test]
    fn a_thinking_stream_emits_thinking_deltas_before_text() {
        let mut state = StreamState::default();
        let mut out = VecDeque::new();
        state.feed(
            &chunk(r#"{"id":"c3","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[{"index":0,"delta":{"reasoning_content":"think "}}]}"#),
            &mut out,
        );
        state.feed(
            &chunk(r#"{"id":"c3","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[{"index":0,"delta":{"reasoning_content":"more","content":"answer"},"finish_reason":"stop"}]}"#),
            &mut out,
        );
        state.finish(&mut out);
        let text: String = events(&out).concat();
        assert!(text.contains("\"type\":\"thinking\""));
        assert_eq!(text.matches("\"type\":\"thinking_delta\"").count(), 2);
        assert!(text.contains("\"thinking\":\"think \""));
        assert!(text.contains("\"thinking\":\"more\""));
        let thinking = text.find("\"type\":\"thinking\"").expect("thinking start");
        let answer = text.find("\"text_delta\"").expect("text delta");
        assert!(thinking < answer, "thinking must precede text: {text}");
        assert_eq!(text.matches("\"type\":\"content_block_start\"").count(), 2);
        assert_eq!(text.matches("\"type\":\"content_block_stop\"").count(), 2);
    }

    #[test]
    fn thinking_disabled_or_effort_none_turns_reasoning_off() {
        let disabled = parse(
            r#"{"model":"m","thinking":{"type":"disabled"},
                "messages":[{"role":"user","content":"hi"}]}"#,
        );
        let chat = to_chat_request(&disabled);
        assert!(!chat.enable_reasoning);
        assert_eq!(chat.reasoning_effort.as_deref(), Some("none"));

        let none =
            parse(r#"{"model":"m","effort":"none","messages":[{"role":"user","content":"hi"}]}"#);
        let chat = to_chat_request(&none);
        assert!(!chat.enable_reasoning);
        assert_eq!(chat.reasoning_effort.as_deref(), Some("none"));
    }

    #[test]
    fn pings_are_emitted_only_before_the_first_chunk_starts_the_message() {
        let mut state = StreamState {
            input_tokens: 12,
            ..StreamState::default()
        };
        let mut out = VecDeque::new();
        assert!(state.awaiting_first_chunk());
        state.ping(&mut out);
        assert_eq!(
            events(&out),
            vec!["event: ping\ndata: {\"type\":\"ping\"}\n\n".to_owned()]
        );

        out.clear();
        state.feed(
            &chunk(r#"{"id":"c1","object":"chat.completion.chunk","created":1,"model":"local-llm","choices":[{"index":0,"delta":{"content":"hi"}}]}"#),
            &mut out,
        );
        assert!(state.started);
        assert!(!state.awaiting_first_chunk());
        out.clear();
        state.ping(&mut out);
        assert!(
            out.is_empty(),
            "no ping may follow message_start: {:?}",
            events(&out)
        );

        state.finish(&mut out);
        out.clear();
        state.ping(&mut out);
        assert!(out.is_empty(), "no ping may follow message_stop");
    }

    /// @verify=TIER.8
    #[test]
    fn an_upstream_error_frame_ends_the_stream_with_an_error_event() {
        let mut state = StreamState::default();
        let mut out = VecDeque::new();
        state.feed(
            b"data: {\"error\":{\"message\":\"prompt too long\",\"type\":\"upstream_error\"}}\n\ndata: [DONE]\n\n",
            &mut out,
        );
        state.close(&mut out);
        let text: String = out
            .iter()
            .map(|frame| String::from_utf8_lossy(frame).into_owned())
            .collect();
        assert_eq!(text.matches("event: error").count(), 1, "{text}");
        assert!(text.contains("prompt too long"), "{text}");
        assert!(!text.contains("message_stop"), "{text}");
    }

    #[test]
    fn a_stream_cut_off_in_the_middle_is_an_error_and_a_finished_one_is_not() {
        let mut state = StreamState::default();
        let mut out = VecDeque::new();
        state.close(&mut out);
        assert_eq!(out.len(), 1);
        assert!(String::from_utf8_lossy(&out[0]).contains("event: error"));

        let mut state = StreamState::default();
        let mut out = VecDeque::new();
        state.feed(b"data: [DONE]\n\n", &mut out);
        let finished = out.len();
        state.close(&mut out);
        assert_eq!(out.len(), finished);
    }

    #[test]
    fn a_claude_code_turn_with_adaptive_and_redacted_thinking_is_accepted() {
        let request = parse(
            r#"{"model":"m","thinking":{"type":"adaptive"},
                "tools":[{"name":"Read","input_schema":{"type":"object"}},
                         {"type":"web_search_20250305","name":"web_search"}],
                "messages":[
                    {"role":"assistant","content":[
                        {"type":"redacted_thinking","data":"abc"},
                        {"type":"text","text":"hello"}]},
                    {"role":"user","content":"hi"}]}"#,
        );
        assert!(unsupported_tools(&request).is_none());
        let chat = to_chat_request(&request);
        assert!(chat.enable_reasoning);
        assert_eq!(chat.messages[0].content, json!("hello"));
        let tools = chat.tools.expect("the client's own tool");
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].function.name, "Read");
    }

    #[test]
    fn a_request_with_only_server_side_tools_is_refused() {
        let request = parse(
            r#"{"model":"m","tools":[{"type":"web_search_20250305","name":"web_search"}],
                "messages":[{"role":"user","content":"search"}]}"#,
        );
        assert!(
            unsupported_tools(&request)
                .expect("a refusal")
                .contains("web_search")
        );
    }
}
