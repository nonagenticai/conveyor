//! The Anthropic Messages protocol adapter.
//!
//! Translates the router's OpenAI-compatible request into `POST {base_url}/v1/messages`
//! (`x-api-key`, `anthropic-version: 2023-06-01`) and translates the response and streamed SSE
//! events back into the OpenAI shapes the contract serves. Only the text/tool surface the
//! router's schema accepts is translated; unknown sampling knobs are omitted rather than
//! forwarded as Anthropic 400s.

use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use serde_json::{Map, Value, json};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use uuid::Uuid;

use crate::contract::chunks::{ChatCompletionChunk, ChunkChoice, ChunkDelta, ToolCallDelta};
use crate::contract::schemas::{
    ChatCompletionRequest, ChatCompletionResponse, ChatMessage, Choice, Role, ToolCall,
    ToolCallFunction, Usage,
};

use super::{
    AttemptOptions, BoxFuture, BuildError, Provider, ProviderStatus, UpstreamBodies, UpstreamError,
    UpstreamResponse,
};

const ANTHROPIC_VERSION: &str = "2023-06-01";

/// The whole prompt and the part of it read from the cache. The Messages API reports the cached
/// and newly cached tokens beside `input_tokens`; the router's `prompt_tokens` includes them.
fn input_usage(usage: Option<&Value>) -> (i64, i64) {
    let count = |key: &str| {
        usage
            .and_then(|usage| usage.get(key))
            .and_then(Value::as_i64)
            .unwrap_or(0)
            .max(0)
    };
    let cached = count("cache_read_input_tokens");
    let total = count("input_tokens") + count("cache_creation_input_tokens") + cached;
    (total, cached)
}

/// One BYO Anthropic-protocol provider.
pub struct AnthropicProvider {
    name: String,
    endpoint: String,
    model_id: String,
    api_key: Option<String>,
    client: reqwest::Client,
    timeout: Duration,
    slot: Option<Arc<Semaphore>>,
    slot_wait: Duration,
}

impl AnthropicProvider {
    pub fn new(
        name: String,
        base_url: String,
        api_key: Option<String>,
        model_id: String,
        timeout: Duration,
        max_concurrent: Option<usize>,
        slot_wait: Duration,
    ) -> Result<Self, BuildError> {
        let trimmed = base_url.trim_end_matches('/');
        if trimmed.is_empty() {
            return Err(BuildError::MissingEndpoint { name });
        }
        super::reject_blocked_literal_target(
            &name,
            &base_url,
            super::loopback_targets_allowed_for_tests(),
        )?;
        let endpoint = if trimmed.ends_with("/v1") {
            format!("{trimmed}/messages")
        } else {
            format!("{trimmed}/v1/messages")
        };
        Ok(Self {
            name,
            endpoint,
            model_id,
            api_key,
            client: super::byo_http_client(),
            timeout,
            slot: max_concurrent.map(|slots| Arc::new(Semaphore::new(slots.max(1)))),
            slot_wait,
        })
    }

    fn map_request_error(&self, error: reqwest::Error) -> UpstreamError {
        if error.is_connect() {
            super::progress::unreached();
        }
        if error.is_timeout() {
            UpstreamError::Timeout {
                provider: self.name.clone(),
            }
        } else {
            UpstreamError::Transport {
                provider: self.name.clone(),
                message: format!("{error}"),
            }
        }
    }

    async fn acquire_slot(
        &self,
        options: AttemptOptions,
    ) -> Result<Option<OwnedSemaphorePermit>, UpstreamError> {
        let Some(semaphore) = &self.slot else {
            return Ok(None);
        };
        let wait = options.slot_wait.unwrap_or(self.slot_wait);
        let acquired = if wait.is_zero() {
            semaphore.clone().try_acquire_owned().map_err(|_| ())
        } else {
            match tokio::time::timeout(wait, semaphore.clone().acquire_owned()).await {
                Ok(result) => result.map_err(|_| ()),
                Err(_) => Err(()),
            }
        };
        acquired
            .map(Some)
            .map_err(|_| UpstreamError::QueueRejected {
                provider: self.name.clone(),
            })
    }

    fn request_body(&self, request: &ChatCompletionRequest, model: &str, stream: bool) -> Value {
        let mut system = Vec::new();
        let mut messages = Vec::new();
        for message in &request.messages {
            match message.role {
                Role::System => {
                    let text = content_text(&message.content);
                    if !text.is_empty() {
                        system.push(text);
                    }
                }
                Role::Tool => {
                    let tool_use_id = message.tool_call_id.clone().unwrap_or_default();
                    messages.push(json!({
                        "role": "user",
                        "content": [{
                            "type": "tool_result",
                            "tool_use_id": tool_use_id,
                            "content": content_text(&message.content),
                        }],
                    }));
                }
                Role::User | Role::Assistant => {
                    let role = if message.role == Role::User {
                        "user"
                    } else {
                        "assistant"
                    };
                    let mut blocks = Vec::new();
                    let text = content_text(&message.content);
                    if !text.is_empty() {
                        blocks.push(json!({"type": "text", "text": text}));
                    }
                    if let Some(tool_calls) = &message.tool_calls {
                        for call in tool_calls {
                            let input: Value = serde_json::from_str(&call.function.arguments)
                                .unwrap_or_else(|_| json!({}));
                            blocks.push(json!({
                                "type": "tool_use",
                                "id": call.id,
                                "name": call.function.name,
                                "input": input,
                            }));
                        }
                    }
                    if blocks.is_empty() {
                        blocks.push(json!({"type": "text", "text": ""}));
                    }
                    messages.push(json!({"role": role, "content": blocks}));
                }
            }
        }
        if messages.is_empty() {
            messages.push(json!({"role": "user", "content": [{"type": "text", "text": ""}]}));
        }
        let mut body = Map::new();
        body.insert("model".to_owned(), json!(model));
        body.insert(
            "max_tokens".to_owned(),
            json!(request.max_tokens.unwrap_or(1024)),
        );
        body.insert("messages".to_owned(), Value::Array(messages));
        if !system.is_empty() {
            body.insert("system".to_owned(), json!(system.join("\n\n")));
        }
        body.insert(
            "temperature".to_owned(),
            json!(request.temperature.clamp(0.0, 1.0)),
        );
        if let Some(top_p) = request.top_p {
            body.insert("top_p".to_owned(), json!(top_p));
        }
        if let Some(stop) = &request.stop {
            let sequences = match stop {
                Value::String(text) => vec![text.clone()],
                Value::Array(items) => items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_owned))
                    .collect(),
                _ => Vec::new(),
            };
            if !sequences.is_empty() {
                body.insert("stop_sequences".to_owned(), json!(sequences));
            }
        }
        if let Some(tools) = &request.tools {
            let declared: Vec<Value> = tools
                .iter()
                .map(|tool| {
                    let mut schema = Map::new();
                    for (key, value) in &tool.function.parameters {
                        schema.insert(key.clone(), value.clone());
                    }
                    json!({
                        "name": tool.function.name,
                        "description": tool.function.description,
                        "input_schema": Value::Object(schema),
                    })
                })
                .collect();
            if !declared.is_empty() {
                body.insert("tools".to_owned(), Value::Array(declared));
            }
        }
        if let Some(choice) = translate_tool_choice(&request.tool_choice) {
            body.insert("tool_choice".to_owned(), choice);
        }
        body.insert("stream".to_owned(), json!(stream));
        Value::Object(body)
    }

    async fn complete_inner(
        &self,
        request: &ChatCompletionRequest,
        model_override: Option<&str>,
        options: AttemptOptions,
    ) -> Result<UpstreamResponse, UpstreamError> {
        let model = model_override.unwrap_or(&self.model_id);
        let body = serde_json::to_string(&self.request_body(request, model, false))
            .expect("the payload serializes");
        let deadline = options.budget.map(|budget| Instant::now() + budget);
        let _permit = self.acquire_slot(options).await?;
        let timeout = match deadline {
            Some(deadline) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(UpstreamError::Timeout {
                        provider: self.name.clone(),
                    });
                }
                self.timeout.min(remaining)
            }
            None => self.timeout,
        };
        let mut builder = self
            .client
            .post(&self.endpoint)
            .header("content-type", "application/json")
            .header("anthropic-version", ANTHROPIC_VERSION)
            .body(body.clone())
            .timeout(timeout);
        if let Some(key) = &self.api_key {
            builder = builder.header("x-api-key", key);
        }
        super::progress::contact();
        let response = builder
            .send()
            .await
            .map_err(|error| self.map_request_error(error))?;
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|error| self.map_request_error(error))?;
        if !status.is_success() {
            let message = upstream_error_message(&text);
            if status.as_u16() == 400 {
                return Err(UpstreamError::BadRequest {
                    provider: self.name.clone(),
                    message,
                });
            }
            return Err(UpstreamError::Status {
                provider: self.name.clone(),
                status: status.as_u16(),
                body: text,
                retry_after: None,
            });
        }
        let parsed: Value = serde_json::from_str(&text).map_err(|_| UpstreamError::Malformed {
            provider: self.name.clone(),
            body: text.clone(),
        })?;
        let response = parse_anthropic_message(&parsed, &request.model, model, &self.name)?;
        Ok(UpstreamResponse {
            response,
            bodies: UpstreamBodies {
                request_text: body,
                response_text: text,
            },
        })
    }

    async fn stream_inner(
        &self,
        request: &ChatCompletionRequest,
        model_override: Option<&str>,
        options: AttemptOptions,
    ) -> Result<super::ChunkStream, UpstreamError> {
        let started = Instant::now();
        let model = model_override.unwrap_or(&self.model_id);
        let body = serde_json::to_string(&self.request_body(request, model, true))
            .expect("the payload serializes");
        let deadline = options.budget.map(|budget| Instant::now() + budget);
        let permit = self.acquire_slot(options).await?;
        let timeout = match deadline {
            Some(deadline) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    return Err(UpstreamError::Timeout {
                        provider: self.name.clone(),
                    });
                }
                self.timeout.min(remaining)
            }
            None => self.timeout,
        };
        let mut builder = self
            .client
            .post(&self.endpoint)
            .header("content-type", "application/json")
            .header("anthropic-version", ANTHROPIC_VERSION)
            .header("accept", "text/event-stream")
            .body(body)
            .timeout(timeout);
        if let Some(key) = &self.api_key {
            builder = builder.header("x-api-key", key);
        }
        super::progress::contact();
        let response = builder
            .send()
            .await
            .map_err(|error| self.map_request_error(error))?;
        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            let message = upstream_error_message(&text);
            if status.as_u16() == 400 {
                return Err(UpstreamError::BadRequest {
                    provider: self.name.clone(),
                    message,
                });
            }
            return Err(UpstreamError::Status {
                provider: self.name.clone(),
                status: status.as_u16(),
                body: text,
                retry_after: None,
            });
        }
        let source = response.bytes_stream().map(|item| {
            item.map(|bytes| bytes.to_vec())
                .map_err(|error| format!("{error}"))
        });
        Ok(anthropic_sse_stream(
            source,
            self.name.clone(),
            self.model_id.clone(),
            request.model.clone(),
            started,
            permit,
        ))
    }
}

impl Provider for AnthropicProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn available_slots(&self) -> Option<usize> {
        self.slot.as_ref().map(|slot| slot.available_permits())
    }

    fn status(&self) -> ProviderStatus {
        ProviderStatus {
            capacity: self.slot.as_ref().map(|slot| slot.available_permits()),
            available_slots: self.available_slots(),
            ..ProviderStatus::default()
        }
    }

    fn complete<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
    ) -> BoxFuture<'a, Result<UpstreamResponse, UpstreamError>> {
        self.complete_attempt(request, model_override, AttemptOptions::default())
    }

    fn complete_attempt<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
        options: AttemptOptions,
    ) -> BoxFuture<'a, Result<UpstreamResponse, UpstreamError>> {
        Box::pin(async move { self.complete_inner(request, model_override, options).await })
    }

    fn stream<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
    ) -> BoxFuture<'a, Result<super::ChunkStream, UpstreamError>> {
        self.stream_attempt(request, model_override, AttemptOptions::default())
    }

    fn stream_attempt<'a>(
        &'a self,
        request: &'a ChatCompletionRequest,
        model_override: Option<&'a str>,
        options: AttemptOptions,
    ) -> BoxFuture<'a, Result<super::ChunkStream, UpstreamError>> {
        Box::pin(async move { self.stream_inner(request, model_override, options).await })
    }
}

fn content_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(parts) => parts
            .iter()
            .filter_map(|part| {
                part.get("text")
                    .and_then(Value::as_str)
                    .or_else(|| part.as_str())
                    .map(str::to_owned)
            })
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Null => String::new(),
        other => other.as_str().unwrap_or("").to_owned(),
    }
}

fn translate_tool_choice(choice: &Value) -> Option<Value> {
    match choice {
        Value::String(text) => match text.as_str() {
            "auto" => Some(json!({"type": "auto"})),
            "required" | "any" => Some(json!({"type": "any"})),
            _ => None,
        },
        Value::Object(map) => {
            if map.get("type").and_then(Value::as_str) == Some("function") {
                let name = map
                    .get("function")
                    .and_then(|function| function.get("name"))
                    .and_then(Value::as_str)?;
                Some(json!({"type": "tool", "name": name}))
            } else {
                map.get("type")
                    .and_then(Value::as_str)
                    .map(|kind| json!({"type": kind}))
            }
        }
        _ => None,
    }
}

fn map_stop_reason(reason: Option<&str>) -> String {
    match reason {
        Some("end_turn") => "stop",
        Some("max_tokens") => "length",
        Some("tool_use") => "tool_calls",
        Some("stop_sequence") => "stop",
        Some(other) => other,
        None => "stop",
    }
    .to_owned()
}

fn upstream_error_message(text: &str) -> String {
    if let Ok(value) = serde_json::from_str::<Value>(text)
        && let Some(message) = value
            .get("error")
            .and_then(|error| error.get("message"))
            .and_then(Value::as_str)
    {
        return message.to_owned();
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        "upstream rejected the request".to_owned()
    } else {
        trimmed.chars().take(500).collect()
    }
}

fn parse_anthropic_message(
    data: &Value,
    requested_model: &str,
    default_model: &str,
    provider: &str,
) -> Result<ChatCompletionResponse, UpstreamError> {
    let id = data
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let model = data
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or(default_model)
        .to_owned();
    let mut text = String::new();
    let mut tool_calls = Vec::new();
    for block in data
        .get("content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        match block.get("type").and_then(Value::as_str) {
            Some("text") => {
                if let Some(chunk) = block.get("text").and_then(Value::as_str) {
                    text.push_str(chunk);
                }
            }
            Some("tool_use") => {
                let id = block
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let name = block
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let input = block.get("input").cloned().unwrap_or_else(|| json!({}));
                tool_calls.push(ToolCall {
                    id,
                    r#type: "function".to_owned(),
                    function: ToolCallFunction {
                        name,
                        arguments: serde_json::to_string(&input)
                            .unwrap_or_else(|_| "{}".to_owned()),
                    },
                });
            }
            _ => {}
        }
    }
    let finish_reason = map_stop_reason(data.get("stop_reason").and_then(Value::as_str));
    if text.is_empty() && tool_calls.is_empty() && data.get("content").is_none() {
        return Err(UpstreamError::Malformed {
            provider: provider.to_owned(),
            body: data.to_string(),
        });
    }
    let (input_tokens, cached_tokens) = input_usage(data.get("usage"));
    let output_tokens = data
        .pointer("/usage/output_tokens")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let usage = Usage {
        prompt_tokens: input_tokens,
        completion_tokens: output_tokens,
        total_tokens: input_tokens + output_tokens,
        cache_read_input_tokens: cached_tokens,
        ..Usage::default()
    };
    let message = ChatMessage {
        role: Role::Assistant,
        content: if text.is_empty() {
            Value::Null
        } else {
            Value::String(text)
        },
        reasoning_content: None,
        tool_call_id: None,
        tool_calls: if tool_calls.is_empty() {
            None
        } else {
            Some(tool_calls)
        },
    };
    Ok(ChatCompletionResponse {
        id: if id.is_empty() {
            Uuid::now_v7().to_string()
        } else {
            id.clone()
        },
        object: "chat.completion".to_owned(),
        created: chrono::Utc::now().timestamp(),
        model: requested_model.to_owned(),
        choices: vec![Choice {
            index: 0,
            finish_reason,
            message,
        }],
        provider_request_id: (!id.is_empty()).then_some(id),
        served_model: Some(model),
        served_model_root: None,
        served_provider: None,
        usage,
    })
}

fn anthropic_sse_stream<S, B, E>(
    source: S,
    provider: String,
    default_model: String,
    requested_model: String,
    _started: Instant,
    permit: Option<OwnedSemaphorePermit>,
) -> super::ChunkStream
where
    S: futures_util::Stream<Item = Result<B, E>> + Send + 'static,
    B: AsRef<[u8]> + Send + 'static,
    E: Into<String> + Send + 'static,
{
    let source = source.map(|item| {
        item.map(|bytes| bytes.as_ref().to_vec())
            .map_err(Into::into)
    });
    let source: std::pin::Pin<
        Box<dyn futures_util::Stream<Item = Result<Vec<u8>, String>> + Send>,
    > = Box::pin(source);
    let state = AnthropicSseState {
        source,
        buffer: Vec::new(),
        done: false,
        provider,
        default_model,
        requested_model,
        message_id: String::new(),
        served_model: None,
        input_tokens: 0,
        cached_tokens: 0,
        output_tokens: 0,
        stop_reason: None,
        pending: std::collections::VecDeque::new(),
        tool_indices: std::collections::BTreeMap::new(),
        next_tool_index: 0,
        failure: None,
        began: false,
        _permit: permit,
    };
    Box::pin(futures_util::stream::unfold(
        state,
        |mut state| async move {
            loop {
                if let Some(next) = state.pending.pop_front() {
                    return Some((Ok(next), state));
                }
                if let Some(failure) = state.failure.take() {
                    return Some((Err(failure), state));
                }
                if state.done {
                    return None;
                }
                if let Some(frame) = state.take_frame() {
                    let chunks = state.parse_frame(&frame);
                    let mut iter = chunks.into_iter();
                    if let Some(first) = iter.next() {
                        state.pending.extend(iter);
                        return Some((Ok(first), state));
                    }
                    continue;
                }
                match state.source.next().await {
                    Some(Ok(bytes)) => state.buffer.extend_from_slice(&bytes),
                    Some(Err(message)) => {
                        state.done = true;
                        return Some((
                            Err(UpstreamError::Transport {
                                provider: state.provider.clone(),
                                message,
                            }),
                            state,
                        ));
                    }
                    None => {
                        return None;
                    }
                }
            }
        },
    ))
}

struct AnthropicSseState {
    source: std::pin::Pin<Box<dyn futures_util::Stream<Item = Result<Vec<u8>, String>> + Send>>,
    buffer: Vec<u8>,
    done: bool,
    provider: String,
    default_model: String,
    requested_model: String,
    message_id: String,
    served_model: Option<String>,
    input_tokens: i64,
    cached_tokens: i64,
    output_tokens: i64,
    stop_reason: Option<String>,
    pending: std::collections::VecDeque<ChatCompletionChunk>,
    tool_indices: std::collections::BTreeMap<i64, i32>,
    next_tool_index: i32,
    failure: Option<UpstreamError>,
    /// The model began to answer, also with a block that is not relayed.
    began: bool,
    _permit: Option<OwnedSemaphorePermit>,
}

impl AnthropicSseState {
    fn take_frame(&mut self) -> Option<String> {
        let position = self
            .buffer
            .windows(2)
            .position(|window| window == b"\n\n")?;
        let frame: Vec<u8> = self.buffer.drain(..position + 2).collect();
        Some(String::from_utf8_lossy(&frame[..position]).into_owned())
    }

    fn parse_frame(&mut self, frame: &str) -> Vec<ChatCompletionChunk> {
        let mut payload = String::new();
        for line in frame.split('\n') {
            let line = line.trim_end_matches('\r');
            if let Some(rest) = line.strip_prefix("data:") {
                if !payload.is_empty() {
                    payload.push('\n');
                }
                payload.push_str(rest.trim_start());
            }
        }
        if payload.is_empty() {
            return Vec::new();
        }
        let Ok(value) = serde_json::from_str::<Value>(&payload) else {
            return Vec::new();
        };
        let kind = value.get("type").and_then(Value::as_str).unwrap_or("");
        let mut chunks = Vec::new();
        match kind {
            "message_start" => {
                if let Some(message) = value.get("message") {
                    self.message_id = message
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                    self.served_model = message
                        .get("model")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    (self.input_tokens, self.cached_tokens) = input_usage(message.get("usage"));
                    chunks.push(self.chunk(
                        ChunkDelta {
                            role: Some("assistant".to_owned()),
                            ..ChunkDelta::default()
                        },
                        None,
                        None,
                    ));
                }
            }
            "content_block_delta" => {
                let delta = value.get("delta").cloned().unwrap_or(Value::Null);
                match delta.get("type").and_then(Value::as_str) {
                    Some("text_delta") => {
                        if let Some(text) = delta.get("text").and_then(Value::as_str) {
                            chunks.push(self.chunk(
                                ChunkDelta {
                                    content: Some(text.to_owned()),
                                    ..ChunkDelta::default()
                                },
                                None,
                                None,
                            ));
                        }
                    }
                    Some("input_json_delta") => {
                        let partial = delta
                            .get("partial_json")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let block_index = value.get("index").and_then(Value::as_i64).unwrap_or(0);
                        let index = *self.tool_indices.get(&block_index).unwrap_or(&0);
                        chunks.push(self.chunk(
                            ChunkDelta {
                                tool_calls: Some(vec![ToolCallDelta {
                                    index,
                                    id: None,
                                    kind: None,
                                    function: Some(json!({"arguments": partial})),
                                }]),
                                ..ChunkDelta::default()
                            },
                            None,
                            None,
                        ));
                    }
                    _ => {}
                }
            }
            "content_block_start" => {
                self.began = true;
                if let Some(block) = value.get("content_block")
                    && block.get("type").and_then(Value::as_str) == Some("tool_use")
                {
                    let block_index = value.get("index").and_then(Value::as_i64).unwrap_or(0);
                    let index = self.next_tool_index;
                    self.tool_indices.insert(block_index, index);
                    self.next_tool_index += 1;
                    let id = block.get("id").and_then(Value::as_str).map(str::to_owned);
                    let name = block.get("name").and_then(Value::as_str).unwrap_or("");
                    chunks.push(self.chunk(
                        ChunkDelta {
                            tool_calls: Some(vec![ToolCallDelta {
                                index,
                                id,
                                kind: Some("function".to_owned()),
                                function: Some(json!({"name": name, "arguments": ""})),
                            }]),
                            ..ChunkDelta::default()
                        },
                        None,
                        None,
                    ));
                }
            }
            "message_delta" => {
                if let Some(reason) = value.pointer("/delta/stop_reason").and_then(Value::as_str) {
                    self.stop_reason = Some(reason.to_owned());
                }
                if let Some(output) = value
                    .pointer("/usage/output_tokens")
                    .and_then(Value::as_i64)
                {
                    self.output_tokens = output;
                }
                let finish = map_stop_reason(self.stop_reason.as_deref());
                let usage = Usage {
                    prompt_tokens: self.input_tokens,
                    completion_tokens: self.output_tokens,
                    total_tokens: self.input_tokens + self.output_tokens,
                    cache_read_input_tokens: self.cached_tokens,
                    ..Usage::default()
                };
                chunks.push(self.chunk(ChunkDelta::default(), Some(finish), Some(usage)));
            }
            "message_stop" => {
                self.done = true;
            }
            "error" => {
                let overloaded = UpstreamError::Status {
                    provider: self.provider.clone(),
                    status: 529,
                    body: payload,
                    retry_after: None,
                };
                let kind = value.pointer("/error/type").and_then(Value::as_str);
                self.failure = Some(if kind == Some("overloaded_error") && !self.began {
                    overloaded
                } else {
                    let message = value
                        .pointer("/error/message")
                        .and_then(Value::as_str)
                        .unwrap_or("upstream stream error");
                    UpstreamError::Transport {
                        provider: self.provider.clone(),
                        message: message.to_owned(),
                    }
                });
                self.done = true;
            }
            _ => {}
        }
        chunks
    }

    fn chunk(
        &self,
        delta: ChunkDelta,
        finish_reason: Option<String>,
        usage: Option<Usage>,
    ) -> ChatCompletionChunk {
        ChatCompletionChunk {
            id: if self.message_id.is_empty() {
                "msg-byo".to_owned()
            } else {
                self.message_id.clone()
            },
            object: "chat.completion.chunk".to_owned(),
            created: chrono::Utc::now().timestamp(),
            model: self.requested_model.clone(),
            served_model: self
                .served_model
                .clone()
                .or_else(|| Some(self.default_model.clone())),
            served_provider: None,
            provider_request_id: (!self.message_id.is_empty()).then(|| self.message_id.clone()),
            choices: vec![ChunkChoice {
                index: 0,
                delta,
                finish_reason,
            }],
            usage,
        }
    }
}
