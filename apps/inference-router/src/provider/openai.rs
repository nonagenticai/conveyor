//! The OpenAI-compatible provider — vLLM (pgx-local), DeepSeek, xAI, any
//! `/v1/chat/completions` backend.
//!
//! The upstream body carries no explicit JSON nulls: `temperature` is always present, `max_tokens`
//! only when the caller set one, the sampling extensions appear only when set, and
//! `response_format`/`tools` drop their `None` members. An absent value must leave the upstream
//! body as if the feature had never been added. ds4.c rejects an explicit null with a 400; vLLM
//! treats absent and null the same, so omission is the one spelling both engines accept.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use serde_json::{Map, Value, json};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use uuid::Uuid;

use crate::catalog::{ProviderEntry, ReasoningDialect};
use crate::contract::schemas::{
    ChatCompletionRequest, ChatCompletionResponse, ChatMessage, Choice, ResponseFormatType, Role,
    ToolCall, Usage,
};

use super::{
    AttemptOptions, BoxFuture, BuildError, Provider, ProviderStatus, UpstreamBodies, UpstreamError,
    UpstreamResponse,
};

/// The per-provider knobs that shape the upstream body. One value, so `chat_payload` stays a
/// four-argument function and its two call sites (streaming and not) cannot drift apart.
#[derive(Debug, Clone, Default)]
pub(crate) struct RenderOptions {
    /// `json_object` downgrades a `json_schema` request (an upstream with no guided JSON).
    pub response_format_mode: Option<String>,
    /// Send `chat_template_kwargs` at all.
    pub force_chat_template_kwargs: bool,
    /// How a boolean `enable_reasoning` is spelled for this upstream.
    pub reasoning_dialect: ReasoningDialect,
    /// Raise-only floor for `max_tokens`.
    pub min_completion_tokens: Option<u32>,
}

/// One OpenAI-compatible provider.
pub struct OpenAiProvider {
    pub(super) name: String,
    pub(super) endpoint: String,
    pub(super) model_id: String,
    pub(super) api_key: Option<String>,
    pub(super) client: reqwest::Client,
    pub(super) timeout: Duration,
    pub(super) slot: Option<Arc<Semaphore>>,
    /// Configured `max_concurrent` ceiling (`None` = unbounded), kept for the status snapshot.
    pub(super) max_concurrent: Option<usize>,
    pub(super) slot_wait: Duration,
    pub(super) waiters: AtomicUsize,
    pub(super) success_total: AtomicU64,
    pub(super) error_total: AtomicU64,
    pub(super) render: RenderOptions,
}

/// Tracks a caller waiting for a concurrency slot. Dropping it — on acquire, timeout, future
/// cancellation or task abort — decrements the waiter count exactly once.
struct SlotWaiter<'a> {
    waiters: &'a AtomicUsize,
}

impl<'a> SlotWaiter<'a> {
    fn enter(waiters: &'a AtomicUsize) -> Self {
        waiters.fetch_add(1, Ordering::SeqCst);
        Self { waiters }
    }
}

impl Drop for SlotWaiter<'_> {
    fn drop(&mut self) {
        self.waiters.fetch_sub(1, Ordering::SeqCst);
    }
}

impl OpenAiProvider {
    pub fn new(entry: &ProviderEntry, slot_wait: Duration) -> Result<Self, BuildError> {
        let endpoint = entry
            .endpoint
            .clone()
            .ok_or_else(|| BuildError::MissingEndpoint {
                name: entry.name.clone(),
            })?;
        let api_key = super::entry_api_key(entry)?;
        // An operator-selected URL is input, not deployment config: it gets the guarded client.
        let client = if entry.overlay.is_some() {
            super::reject_blocked_literal_target(
                &entry.name,
                &endpoint,
                super::loopback_targets_allowed_for_tests(),
            )?;
            super::byo_http_client()
        } else {
            reqwest::Client::new()
        };
        let max_concurrent = entry.max_concurrent;
        Ok(Self {
            name: entry.name.clone(),
            endpoint: endpoint.trim_end_matches('/').to_owned(),
            model_id: entry.model.clone(),
            api_key,
            client,
            timeout: Duration::from_secs_f64(entry.timeout),
            slot: max_concurrent.map(|slots| Arc::new(Semaphore::new(slots))),
            max_concurrent,
            slot_wait,
            waiters: AtomicUsize::new(0),
            success_total: AtomicU64::new(0),
            error_total: AtomicU64::new(0),
            render: RenderOptions {
                response_format_mode: entry.response_format_mode.clone(),
                force_chat_template_kwargs: entry.force_chat_template_kwargs,
                reasoning_dialect: entry.reasoning_dialect,
                min_completion_tokens: entry.min_completion_tokens,
            },
        })
    }

    /// Build a BYO tenant provider with its decrypted key held in memory only.
    pub fn new_byo(
        name: String,
        endpoint: String,
        api_key: Option<String>,
        model_id: String,
        timeout: Duration,
        max_concurrent: Option<usize>,
        slot_wait: Duration,
    ) -> Result<Self, BuildError> {
        super::reject_blocked_literal_target(
            &name,
            &endpoint,
            super::loopback_targets_allowed_for_tests(),
        )?;
        Ok(Self {
            name,
            endpoint: endpoint.trim_end_matches('/').to_owned(),
            model_id,
            api_key,
            client: super::byo_http_client(),
            timeout,
            slot: max_concurrent.map(|slots| Arc::new(Semaphore::new(slots.max(1)))),
            max_concurrent,
            slot_wait,
            waiters: AtomicUsize::new(0),
            success_total: AtomicU64::new(0),
            error_total: AtomicU64::new(0),
            render: RenderOptions::default(),
        })
    }

    /// Acquire the provider's concurrency slot, clamped to the attempt deadline and honouring
    /// an explicit slot-wait override (a zero wait sheds a saturated provider immediately).
    ///
    /// Dropping the [`SlotWaiter`] on every path — acquire, timeout, future cancellation or task
    /// abort — keeps the waiter count exact without blocking the status snapshot.
    async fn acquire_slot(
        &self,
        options: AttemptOptions,
        deadline: Option<Instant>,
        path: &'static str,
    ) -> Result<Option<OwnedSemaphorePermit>, UpstreamError> {
        let Some(semaphore) = &self.slot else {
            return Ok(None);
        };
        let configured = options.slot_wait.unwrap_or(self.slot_wait);
        let wait = match deadline {
            Some(deadline) => configured.min(deadline.saturating_duration_since(Instant::now())),
            None => configured,
        };
        let started = Instant::now();
        let waiter = SlotWaiter::enter(&self.waiters);
        let acquired = if wait.is_zero() {
            match semaphore.clone().try_acquire_owned() {
                Ok(permit) => Ok(Some(permit)),
                Err(_) => Err(UpstreamError::QueueRejected {
                    provider: self.name.clone(),
                }),
            }
        } else {
            match tokio::time::timeout(wait, semaphore.clone().acquire_owned()).await {
                Ok(Ok(permit)) => Ok(Some(permit)),
                _ => Err(UpstreamError::QueueRejected {
                    provider: self.name.clone(),
                }),
            }
        };
        let waited = started.elapsed();
        match acquired {
            Ok(permit) => {
                drop(waiter);
                crate::metrics::record_provider_slot_wait(&self.name, path, "acquired", waited);
                Ok(permit)
            }
            Err(error) => {
                drop(waiter);
                crate::metrics::record_provider_slot_wait(&self.name, path, "timeout", waited);
                Err(error)
            }
        }
    }

    /// The upstream read timeout for this attempt: the provider's own timeout, clamped to what
    /// remains before the attempt deadline. `None` means the deadline has already expired.
    fn read_timeout(&self, deadline: Option<Instant>) -> Option<Duration> {
        match deadline {
            None => Some(self.timeout),
            Some(deadline) => {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() {
                    None
                } else {
                    Some(self.timeout.min(remaining))
                }
            }
        }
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
                message: describe_reqwest(&error),
            }
        }
    }

    fn record_health(&self, ok: bool) {
        if ok {
            self.success_total.fetch_add(1, Ordering::Relaxed);
        } else {
            self.error_total.fetch_add(1, Ordering::Relaxed);
        }
    }

    async fn complete_inner(
        &self,
        request: &ChatCompletionRequest,
        model_override: Option<&str>,
        options: AttemptOptions,
    ) -> Result<UpstreamResponse, UpstreamError> {
        let model = model_override.unwrap_or(&self.model_id);
        let payload = chat_payload(request, model, false, &self.render);
        let body = serde_json::to_string(&payload).expect("the payload serializes");
        let deadline = options.budget.map(|budget| Instant::now() + budget);

        // The slot wait is OUTSIDE the HTTP timeout, exactly as the live service has it: a
        // saturated provider sheds with `queue_rejected` instead of holding the caller. Both the
        // wait and the read timeout are clamped to the attempt budget so one hop cannot overrun
        // the chain deadline.
        let _permit = self.acquire_slot(options, deadline, "buffered").await?;
        let Some(timeout) = self.read_timeout(deadline) else {
            return Err(UpstreamError::Timeout {
                provider: self.name.clone(),
            });
        };

        let url = format!("{}/chat/completions", self.endpoint);
        let mut builder = self
            .client
            .post(&url)
            .header("content-type", "application/json")
            .body(body.clone())
            .timeout(timeout);
        if let Some(key) = &self.api_key {
            builder = builder.header("authorization", format!("Bearer {key}"));
        }
        super::progress::contact();
        let response = builder
            .send()
            .await
            .map_err(|error| self.map_request_error(error))?;

        let status = response.status();
        let retry_after = retry_after_secs(response.headers());
        let text = response
            .text()
            .await
            .map_err(|error| self.map_request_error(error))?;
        if !status.is_success() {
            if status.as_u16() == 400 {
                return Err(UpstreamError::BadRequest {
                    provider: self.name.clone(),
                    message: upstream_message(&text),
                });
            }
            return Err(UpstreamError::Status {
                provider: self.name.clone(),
                status: status.as_u16(),
                body: text,
                retry_after,
            });
        }

        let parsed: Value = serde_json::from_str(&text).map_err(|_| UpstreamError::Malformed {
            provider: self.name.clone(),
            body: text.clone(),
        })?;
        let response = parse_openai_response(&parsed, &request.model, model, &self.name)?;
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
        let payload = chat_payload(request, model, true, &self.render);
        let body = serde_json::to_string(&payload).expect("the payload serializes");
        let deadline = options.budget.map(|budget| Instant::now() + budget);

        // The slot is held for the whole stream, not just the open: dropping the permit when the
        // future returned would free a slot while the upstream was still generating. It rides
        // the stream state and releases when the stream is dropped. Both wait and open timeout
        // are clamped to the attempt budget.
        let permit = self.acquire_slot(options, deadline, "stream").await?;
        let Some(timeout) = self.read_timeout(deadline) else {
            return Err(UpstreamError::Timeout {
                provider: self.name.clone(),
            });
        };

        let url = format!("{}/chat/completions", self.endpoint);
        let mut builder = self
            .client
            .post(&url)
            .header("content-type", "application/json")
            .header("accept", "text/event-stream")
            .body(body)
            .timeout(timeout);
        if let Some(key) = &self.api_key {
            builder = builder.header("authorization", format!("Bearer {key}"));
        }
        super::progress::contact();
        let response = builder
            .send()
            .await
            .map_err(|error| self.map_request_error(error))?;

        let status = response.status();
        if !status.is_success() {
            let retry_after = retry_after_secs(response.headers());
            let text = response.text().await.unwrap_or_default();
            if status.as_u16() == 400 {
                return Err(UpstreamError::BadRequest {
                    provider: self.name.clone(),
                    message: upstream_message(&text),
                });
            }
            return Err(UpstreamError::Status {
                provider: self.name.clone(),
                status: status.as_u16(),
                body: text,
                retry_after,
            });
        }

        let source = response.bytes_stream().map(|item| {
            item.map(|bytes| bytes.to_vec())
                .map_err(|error| describe_reqwest(&error))
        });
        Ok(sse_stream(
            source,
            self.name.clone(),
            self.model_id.clone(),
            request.model.clone(),
            started,
            permit,
        ))
    }
}

impl Provider for OpenAiProvider {
    fn name(&self) -> &str {
        &self.name
    }

    fn available_slots(&self) -> Option<usize> {
        self.slot
            .as_ref()
            .map(|semaphore| semaphore.available_permits())
    }

    fn status(&self) -> ProviderStatus {
        ProviderStatus {
            capacity: self.max_concurrent,
            available_slots: self.available_slots(),
            waiters: self.waiters.load(Ordering::SeqCst),
            success_total: self.success_total.load(Ordering::Relaxed),
            error_total: self.error_total.load(Ordering::Relaxed),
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
        Box::pin(async move {
            let result = self.complete_inner(request, model_override, options).await;
            self.record_health(result.is_ok());
            result
        })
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
        Box::pin(async move {
            let result = self.stream_inner(request, model_override, options).await;
            self.record_health(result.is_ok());
            result
        })
    }
}

/// One provider's SSE byte source, parsed into chunks.
///
/// The source is erased to `Result<Vec<u8>, String>` so the state is nameable without the
/// `reqwest`/`bytes` types. Frames are split on `\n\n` **at the byte level** before UTF-8
/// decoding: a multi-byte character split across two network reads must not corrupt the frame
/// that follows it.
fn sse_stream<S, B, E>(
    source: S,
    provider: String,
    default_served_model: String,
    requested_model: String,
    started: Instant,
    permit: Option<tokio::sync::OwnedSemaphorePermit>,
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
    let state = SseState {
        source,
        buffer: Vec::new(),
        done: false,
        provider,
        default_served_model,
        requested_model,
        started,
        first_token_recorded: false,
        _permit: permit,
    };
    Box::pin(futures_util::stream::unfold(
        state,
        |mut state| async move {
            loop {
                if state.done {
                    return None;
                }
                if let Some(frame) = state.take_frame() {
                    match state.parse_frame(&frame) {
                        Frame::Skip => continue,
                        Frame::Done => {
                            return None;
                        }
                        Frame::Chunk(chunk) => {
                            if !state.first_token_recorded {
                                state.first_token_recorded = true;
                                crate::metrics::record_stream_first_token(
                                    &state.provider,
                                    state.started.elapsed(),
                                );
                            }
                            return Some((Ok(chunk), state));
                        }
                        Frame::Failure(error) => {
                            state.done = true;
                            return Some((Err(error), state));
                        }
                    }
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
                    // An upstream that closes without `[DONE]` ends the stream, exactly as an
                    // exhausted iterator does in the reference; the router books it as a
                    // completion and the capture decides whether it looks complete.
                    None => {
                        return None;
                    }
                }
            }
        },
    ))
}

struct SseState {
    source: std::pin::Pin<Box<dyn futures_util::Stream<Item = Result<Vec<u8>, String>> + Send>>,
    buffer: Vec<u8>,
    done: bool,
    provider: String,
    default_served_model: String,
    requested_model: String,
    started: Instant,
    first_token_recorded: bool,
    /// Held for the stream's lifetime; see `stream()`.
    _permit: Option<tokio::sync::OwnedSemaphorePermit>,
}

enum Frame {
    Skip,
    Done,
    Chunk(crate::contract::chunks::ChatCompletionChunk),
    Failure(UpstreamError),
}

impl SseState {
    fn take_frame(&mut self) -> Option<String> {
        let position = self
            .buffer
            .windows(2)
            .position(|window| window == b"\n\n")?;
        let frame: Vec<u8> = self.buffer.drain(..position + 2).collect();
        Some(String::from_utf8_lossy(&frame[..position]).into_owned())
    }

    /// The failure an upstream reports inside a stream it already answered 200 to. Its `code` is
    /// an HTTP status on the engines that send one; a 400 stays the request's own fault.
    fn error_frame(&self, error: &Value, payload: &str) -> UpstreamError {
        let status = error
            .get("code")
            .and_then(Value::as_u64)
            .and_then(|code| u16::try_from(code).ok())
            .filter(|code| (400..600).contains(code))
            .unwrap_or(502);
        if status == 400 {
            return UpstreamError::BadRequest {
                provider: self.provider.clone(),
                message: upstream_message(payload),
            };
        }
        UpstreamError::Status {
            provider: self.provider.clone(),
            status,
            body: payload.to_owned(),
            retry_after: None,
        }
    }

    fn parse_frame(&self, frame: &str) -> Frame {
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
            return Frame::Skip; // an SSE comment (`: keepalive`) or an empty frame
        }
        if payload.trim() == "[DONE]" {
            return Frame::Done;
        }
        let Ok(value) = serde_json::from_str::<Value>(&payload) else {
            return Frame::Failure(UpstreamError::Malformed {
                provider: self.provider.clone(),
                body: payload,
            });
        };
        if !value.is_object() {
            return Frame::Failure(UpstreamError::Malformed {
                provider: self.provider.clone(),
                body: payload,
            });
        }
        if let Some(error) = value.get("error").filter(|error| !error.is_null()) {
            return Frame::Failure(self.error_frame(error, &payload));
        }
        match parse_openai_chunk(&value, &self.requested_model, &self.default_served_model) {
            Ok(chunk) => Frame::Chunk(chunk),
            Err(error) => Frame::Failure(error),
        }
    }
}

/// The reasoning fragment in one message or delta, whichever spelling the upstream uses.
///
/// `reasoning_content` is the OpenAI-compatible name; `reasoning` is what vLLM streams and is
/// the only one the Inkling build emits. A null or empty first key must not shadow a populated
/// second — `.or_else` on the key alone would — and an empty fragment is treated as absent:
/// emitting `"reasoning_content":""` would stop an inert frame being byte-identical to the
/// parity oracle's captured stream.
fn reasoning_text(object: &Value) -> Option<String> {
    ["reasoning_content", "reasoning"].iter().find_map(|key| {
        object
            .get(*key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    })
}

/// The prompt tokens the upstream served from its cache: DeepSeek's own key, or the OpenAI one.
/// They are part of `prompt_tokens`, not in addition to it.
fn cached_tokens(usage: &Value) -> i64 {
    usage
        .get("prompt_cache_hit_tokens")
        .or_else(|| usage.pointer("/prompt_tokens_details/cached_tokens"))
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0)
}

/// Parse one upstream chunk dict, with the reference's own rules.
///
/// `model` is the REQUESTED model (what the caller named); `served_model` and
/// `provider_request_id` are populated only on the usage-bearing terminal chunk, and
/// `served_provider` is left null for the router to stamp.
fn parse_openai_chunk(
    data: &Value,
    requested_model: &str,
    default_served_model: &str,
) -> Result<crate::contract::chunks::ChatCompletionChunk, UpstreamError> {
    use crate::contract::chunks::{ChatCompletionChunk, ChunkChoice, ChunkDelta, ToolCallDelta};

    let choices: Vec<ChunkChoice> = data
        .get("choices")
        .and_then(Value::as_array)
        .map(|choices| {
            choices
                .iter()
                .map(|choice| {
                    let delta = choice.get("delta").cloned().unwrap_or(Value::Null);
                    ChunkChoice {
                        index: choice.get("index").and_then(Value::as_i64).unwrap_or(0) as i32,
                        delta: ChunkDelta {
                            role: delta.get("role").and_then(Value::as_str).map(str::to_owned),
                            content: delta
                                .get("content")
                                .and_then(Value::as_str)
                                .map(str::to_owned),
                            // vLLM's Inkling build streams the trace under `reasoning`; the
                            // OpenAI-compatible spelling is `reasoning_content`. Both land on
                            // one field, exactly as the non-streamed message already does.
                            reasoning_content: reasoning_text(&delta),
                            tool_calls: delta.get("tool_calls").and_then(Value::as_array).map(
                                |calls| {
                                    calls
                                        .iter()
                                        .map(|call| ToolCallDelta {
                                            index: call
                                                .get("index")
                                                .and_then(Value::as_i64)
                                                .unwrap_or(0)
                                                as i32,
                                            id: call
                                                .get("id")
                                                .and_then(Value::as_str)
                                                .map(str::to_owned),
                                            kind: call
                                                .get("type")
                                                .and_then(Value::as_str)
                                                .map(str::to_owned),
                                            function: call.get("function").cloned(),
                                        })
                                        .collect()
                                },
                            ),
                        },
                        finish_reason: choice
                            .get("finish_reason")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let usage = data
        .get("usage")
        .filter(|usage| !usage.is_null())
        .map(|usage| Usage {
            prompt_tokens: usage
                .get("prompt_tokens")
                .and_then(Value::as_i64)
                .unwrap_or(0),
            completion_tokens: usage
                .get("completion_tokens")
                .and_then(Value::as_i64)
                .unwrap_or(0),
            total_tokens: usage
                .get("total_tokens")
                .and_then(Value::as_i64)
                .unwrap_or(0),
            cache_read_input_tokens: cached_tokens(usage),
            ..Usage::default()
        });

    let served_model = if usage.is_some() {
        data.get("model")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .or_else(|| Some(default_served_model.to_owned()).filter(|model| !model.is_empty()))
            .or_else(|| Some(requested_model.to_owned()))
    } else {
        None
    };
    let provider_request_id = if usage.is_some() {
        data.get("id").and_then(Value::as_str).map(str::to_owned)
    } else {
        None
    };

    Ok(ChatCompletionChunk {
        id: data
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_default(),
        object: "chat.completion.chunk".to_owned(),
        created: data.get("created").and_then(Value::as_i64).unwrap_or(0),
        model: requested_model.to_owned(),
        served_model,
        served_provider: None,
        provider_request_id,
        choices,
        usage,
    })
}

fn describe_reqwest(error: &reqwest::Error) -> String {
    let text = error.to_string();
    if text.trim().is_empty() {
        "request failed without a message".to_owned()
    } else {
        text
    }
}

/// The upstream's `Retry-After` in whole seconds: a delay-seconds value or an HTTP-date
/// (IMF-fixdate, which `parse_from_rfc2822` accepts). A date in the past is zero.
fn retry_after_secs(headers: &reqwest::header::HeaderMap) -> Option<u64> {
    let value = headers
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?
        .trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(seconds);
    }
    let when = chrono::DateTime::parse_from_rfc2822(value).ok()?;
    let wait = when.with_timezone(&chrono::Utc) - chrono::Utc::now();
    Some(wait.num_seconds().max(0) as u64)
}

/// The upstream's own reason for a 400, from its OpenAI envelope when it has one.
fn upstream_message(body: &str) -> String {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("error")
                .and_then(|error| error.get("message"))
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| body.to_owned())
}

fn format_type_str(format: ResponseFormatType) -> &'static str {
    match format {
        ResponseFormatType::Text => "text",
        ResponseFormatType::JsonObject => "json_object",
        ResponseFormatType::JsonSchema => "json_schema",
    }
}

/// The upstream `/chat/completions` body.
pub(crate) fn chat_payload(
    request: &ChatCompletionRequest,
    model: &str,
    stream: bool,
    render: &RenderOptions,
) -> Value {
    let mut payload = Map::new();
    payload.insert("model".to_owned(), json!(model));
    payload.insert("messages".to_owned(), normalise_messages(&request.messages));
    payload.insert("temperature".to_owned(), json!(request.temperature));
    // Raise-only floor: the caller's cap is honoured unless it cannot possibly produce content
    // (Inkling-2-Mini spends ~130 reasoning tokens even at effort `none`, so a 64-token budget
    // returns an empty answer). Raising a cap never forces generation — the model still stops at
    // EOS — it only stops the answer being cut off.
    let max_tokens = match (request.max_tokens, render.min_completion_tokens) {
        (Some(requested), Some(floor)) => Some(requested.max(floor)),
        (requested, _) => requested,
    };
    if let Some(max_tokens) = max_tokens {
        payload.insert("max_tokens".to_owned(), json!(max_tokens));
    }
    if let Some(seed) = request.seed {
        payload.insert("seed".to_owned(), json!(seed));
    }
    if let Some(penalty) = request.repetition_penalty {
        payload.insert("repetition_penalty".to_owned(), json!(penalty));
    }
    if let Some(penalty) = request.frequency_penalty {
        payload.insert("frequency_penalty".to_owned(), json!(penalty));
    }
    if let Some(penalty) = request.presence_penalty {
        payload.insert("presence_penalty".to_owned(), json!(penalty));
    }
    if let Some(top_p) = request.top_p {
        payload.insert("top_p".to_owned(), json!(top_p));
    }
    if let Some(stop) = request.stop.as_ref().filter(|stop| !stop.is_null()) {
        payload.insert("stop".to_owned(), stop.clone());
    }
    if let Some(parallel) = request.parallel_tool_calls {
        payload.insert("parallel_tool_calls".to_owned(), json!(parallel));
    }
    if stream {
        payload.insert("stream".to_owned(), json!(true));
        payload.insert("stream_options".to_owned(), json!({"include_usage": true}));
    }

    if let Some(format) = &request.response_format {
        if render.response_format_mode.as_deref() == Some("json_object")
            && format.r#type == ResponseFormatType::JsonSchema
        {
            // The upstream cannot do guided JSON: basic JSON mode plus the schema in-prompt.
            payload.insert("response_format".to_owned(), json!({"type": "json_object"}));
            if let Some(spec) = &format.json_schema {
                inject_schema_prompt(
                    &mut payload,
                    &serde_json::to_string(&spec.schema).unwrap_or_default(),
                );
            }
        } else {
            let mut value = Map::new();
            value.insert("type".to_owned(), json!(format_type_str(format.r#type)));
            if let Some(spec) = &format.json_schema {
                let mut schema = Map::new();
                if let Some(name) = &spec.name {
                    schema.insert("name".to_owned(), json!(name));
                }
                schema.insert(
                    "schema".to_owned(),
                    serde_json::to_value(&spec.schema).unwrap_or(Value::Null),
                );
                if spec.strict {
                    schema.insert("strict".to_owned(), json!(true));
                }
                value.insert("json_schema".to_owned(), Value::Object(schema));
            }
            payload.insert("response_format".to_owned(), Value::Object(value));
        }
    }

    if let Some(tools) = &request.tools {
        let tools: Vec<Value> = tools
            .iter()
            .map(|tool| {
                let mut function = Map::new();
                function.insert("name".to_owned(), json!(tool.function.name));
                if let Some(description) = &tool.function.description {
                    function.insert("description".to_owned(), json!(description));
                }
                function.insert(
                    "parameters".to_owned(),
                    serde_json::to_value(&tool.function.parameters).unwrap_or(Value::Null),
                );
                json!({"type": tool.r#type, "function": function})
            })
            .collect();
        payload.insert("tools".to_owned(), json!(tools));
    }
    if !request.tool_choice.is_null() {
        payload.insert("tool_choice".to_owned(), request.tool_choice.clone());
    }
    // The caller's chat-template kwargs pass through; a provider whose entry forces them speaks
    // exactly ONE reasoning spelling (`enable_thinking` xor `reasoning_effort`). Inserting the
    // dialect key alone would leave a caller's other spelling beside it, and an upstream that
    // refuses conflicting thinking settings answers 400 (measured 2026-12-14). Both spellings
    // are dropped before the dialect's own key is inserted; the caller's other keys still pass
    // through unchanged.
    if let Some(vendor) = VendorApi::of(render.reasoning_dialect) {
        vendor.shape(&mut payload, request);
        return Value::Object(payload);
    }
    let mut template_kwargs = request
        .chat_template_kwargs
        .as_ref()
        .map(|kwargs| kwargs.0.clone())
        .unwrap_or_default();
    if (render.force_chat_template_kwargs || request.reasoning_effort.is_some())
        && let Value::Object(forced) = chat_template_kwargs(
            render.reasoning_dialect,
            request.enable_reasoning,
            request.reasoning_effort.as_deref(),
        )
    {
        template_kwargs.remove("enable_thinking");
        template_kwargs.remove("reasoning_effort");
        for (key, value) in forced {
            template_kwargs.insert(key, value);
        }
    }
    if !template_kwargs.is_empty() {
        payload.insert(
            "chat_template_kwargs".to_owned(),
            serde_json::to_value(template_kwargs).expect("chat template kwargs serialize"),
        );
    }
    Value::Object(payload)
}

/// A vendor's own API, as opposed to an engine we host. It refuses fields it does not know, so the
/// engine-only ones are dropped and reasoning is asked for in the vendor's own spelling.
enum VendorApi {
    Deepseek,
    Openai,
    Other,
}

impl VendorApi {
    fn of(dialect: ReasoningDialect) -> Option<Self> {
        match dialect {
            ReasoningDialect::Deepseek => Some(Self::Deepseek),
            ReasoningDialect::Openai => Some(Self::Openai),
            ReasoningDialect::None => Some(Self::Other),
            ReasoningDialect::EnableThinking | ReasoningDialect::ReasoningEffort => None,
        }
    }

    fn shape(&self, payload: &mut Map<String, Value>, request: &ChatCompletionRequest) {
        payload.remove("repetition_penalty");
        let effort = request
            .reasoning_effort
            .as_deref()
            .map(|effort| effort.trim().to_ascii_lowercase());
        let effort = effort.as_deref().filter(|effort| !effort.is_empty());
        let enabled =
            request.enable_reasoning && !matches!(effort, Some("none" | "off" | "disabled"));
        let level = match effort {
            Some("low" | "minimal") => "low",
            Some("max" | "xhigh") if matches!(self, Self::Deepseek) => "max",
            _ => "high",
        };
        match self {
            Self::Deepseek => {
                let thinking = enabled && deepseek_can_think(request);
                let kind = if thinking { "enabled" } else { "disabled" };
                payload.insert("thinking".to_owned(), json!({"type": kind}));
                if thinking {
                    payload.insert("reasoning_effort".to_owned(), json!(level));
                } else {
                    drop_reasoning_history(payload);
                }
            }
            Self::Openai => {
                // Its reasoning models refuse the sampling fields and the old token-limit name.
                for field in [
                    "temperature",
                    "top_p",
                    "frequency_penalty",
                    "presence_penalty",
                ] {
                    payload.remove(field);
                }
                if let Some(limit) = payload.remove("max_tokens") {
                    payload.insert("max_completion_tokens".to_owned(), limit);
                }
                if enabled {
                    payload.insert("reasoning_effort".to_owned(), json!(level));
                }
                drop_reasoning_history(payload);
            }
            Self::Other => drop_reasoning_history(payload),
        }
    }
}

/// Whether DeepSeek accepts this request in thinking mode. It answers 400 to a forced tool choice,
/// and to a tool conversation whose earlier assistant turns come without their reasoning, which is
/// what a conversation started on another model looks like.
fn deepseek_can_think(request: &ChatCompletionRequest) -> bool {
    let forced = match &request.tool_choice {
        Value::Null => false,
        Value::String(choice) => !matches!(choice.as_str(), "auto" | "none"),
        _ => true,
    };
    let has_tools = request
        .tools
        .as_ref()
        .is_some_and(|tools| !tools.is_empty());
    let reasoning_replayed = request
        .messages
        .iter()
        .filter(|message| message.role == Role::Assistant)
        .all(|message| {
            message
                .reasoning_content
                .as_deref()
                .is_some_and(|text| !text.is_empty())
        });
    !forced && (!has_tools || reasoning_replayed)
}

fn drop_reasoning_history(payload: &mut Map<String, Value>) {
    if let Some(Value::Array(messages)) = payload.get_mut("messages") {
        for message in messages.iter_mut().filter_map(Value::as_object_mut) {
            message.remove("reasoning_content");
        }
    }
}

/// The messages as the upstream sees them: an assistant replay may carry `content: null` (an
/// OpenAI client's tool-call turn), and vLLM's templates expect the empty string there. Every
/// other null-valued field is dropped: ds4.c rejects an explicit null in the message objects, and
/// vLLM treats absent and null identically.
fn normalise_messages(messages: &[ChatMessage]) -> Value {
    let mut value = serde_json::to_value(messages).expect("messages serialize");
    if let Value::Array(items) = &mut value {
        for item in items {
            if let Value::Object(fields) = item {
                if fields.get("content").is_some_and(Value::is_null) {
                    fields.insert("content".to_owned(), json!(""));
                }
                // Content was normalised first, so the vLLM empty-string replay rule survives.
                fields.retain(|_, value| !value.is_null());
            }
        }
    }
    value
}

/// The `chat_template_kwargs` object for one dialect. The two spellings are mutually exclusive: a
/// template that reads one treats the other as an undefined variable and drops it, which is how a
/// request for "no reasoning" reached Inkling-2-Mini as effort 0.9. `high` is that model's own
/// default (0.9), so opting IN keeps the behaviour it has had since the swap.
///
/// `reasoning_effort` providers accept only `xhigh`/`high`/`low`/`off` (measured 400 on
/// `medium`: `expected one of ('xhigh', 'high', 'low', 'off')`), so every incoming level is
/// mapped onto that closed set: `medium` rounds up to `high` and an explicit off maps to `off`.
pub(crate) fn chat_template_kwargs(
    dialect: ReasoningDialect,
    enable_reasoning: bool,
    effort: Option<&str>,
) -> Value {
    let effort = effort.map(str::trim).filter(|value| !value.is_empty());
    let explicit_off = matches!(
        effort.map(|value| value.to_ascii_lowercase()).as_deref(),
        Some("none" | "off" | "disabled")
    );
    let enabled = enable_reasoning && !explicit_off;
    match dialect {
        ReasoningDialect::EnableThinking => json!({"enable_thinking": enabled}),
        ReasoningDialect::ReasoningEffort => json!({
            "reasoning_effort": reasoning_effort_value(effort, enabled)
        }),
        // A vendor API has no chat template; `VendorApi` writes its reasoning fields.
        ReasoningDialect::Deepseek | ReasoningDialect::Openai | ReasoningDialect::None => {
            json!({})
        }
    }
}

/// Map a requested level onto the `reasoning_effort` dialect's accepted vocabulary.
fn reasoning_effort_value(effort: Option<&str>, enabled: bool) -> &'static str {
    if !enabled {
        return "off";
    }
    match effort.map(|value| value.to_ascii_lowercase()).as_deref() {
        Some("xhigh") => "xhigh",
        Some("low" | "minimal") => "low",
        // `high` is the dialect's default; `medium`/`max` are unsupported and round up to it.
        _ => "high",
    }
}

fn inject_schema_prompt(payload: &mut Map<String, Value>, schema_json: &str) {
    let Some(Value::Array(messages)) = payload.get_mut("messages") else {
        return;
    };
    messages.insert(
        0,
        json!({
            "role": "system",
            "content": format!(
                "Respond with ONLY a single JSON object conforming to this JSON schema. \
                 Output no prose, markdown, or code fences. JSON schema: {schema_json}"
            ),
        }),
    );
}

/// Parse an OpenAI-compatible response into the contract type.
fn parse_openai_response(
    data: &Value,
    requested_model: &str,
    default_served_model: &str,
    provider: &str,
) -> Result<ChatCompletionResponse, UpstreamError> {
    let mut choices = Vec::new();
    if let Some(items) = data.get("choices").and_then(Value::as_array) {
        for (index, choice) in items.iter().enumerate() {
            let message = choice.get("message").cloned().unwrap_or(Value::Null);
            let content = message.get("content").cloned().unwrap_or(Value::Null);
            let tool_calls = message
                .get("tool_calls")
                .cloned()
                .filter(|value| !value.is_null());

            // A reasoning trace (vLLM's `reasoning_content` or `reasoning`) is never
            // substituted into `content`: a reasoning-only answer stays blank so the
            // blank-completion retry/refusal path owns it, and the trace reaches the
            // caller only as `reasoning_content`. Tool-call replies keep content null so
            // callers can branch on tool_calls.
            let content = if !content.is_null() {
                content
            } else if tool_calls.is_some() {
                Value::Null
            } else {
                json!("")
            };

            let role = message
                .get("role")
                .cloned()
                .map(|role| serde_json::from_value::<Role>(role).unwrap_or(Role::Assistant))
                .unwrap_or(Role::Assistant);
            let tool_calls: Option<Vec<ToolCall>> =
                match tool_calls {
                    Some(value) => Some(serde_json::from_value(value).map_err(|_| {
                        UpstreamError::Malformed {
                            provider: provider.to_owned(),
                            body: "tool_calls did not match the contract".to_owned(),
                        }
                    })?),
                    None => None,
                };
            let reasoning_content = reasoning_text(&message);

            choices.push(Choice {
                index: index as i64,
                message: ChatMessage {
                    content,
                    reasoning_content,
                    role,
                    tool_call_id: message
                        .get("tool_call_id")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                    tool_calls,
                },
                finish_reason: choice
                    .get("finish_reason")
                    .and_then(Value::as_str)
                    .unwrap_or("stop")
                    .to_owned(),
            });
        }
    }

    if choices.is_empty() {
        // A backend that answered outside the OpenAI shape but DID produce an answer: salvage it.
        // An empty body is a FAILURE, never an empty-but-valid choice.
        let salvaged = data
            .get("content")
            .or_else(|| data.get("response"))
            .filter(|value| !value.is_null() && value.as_str().is_none_or(|text| !text.is_empty()));
        match salvaged {
            Some(salvaged) => choices.push(Choice {
                index: 0,
                message: ChatMessage {
                    content: salvaged.clone(),
                    reasoning_content: None,
                    role: Role::Assistant,
                    tool_call_id: None,
                    tool_calls: None,
                },
                finish_reason: "stop".to_owned(),
            }),
            None => {
                return Err(UpstreamError::Empty {
                    provider: provider.to_owned(),
                    body: crate::provider::truncate_json(data),
                });
            }
        }
    }

    let usage = data.get("usage").cloned().unwrap_or(Value::Null);
    let usage = Usage {
        prompt_tokens: usage
            .get("prompt_tokens")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        completion_tokens: usage
            .get("completion_tokens")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        total_tokens: usage
            .get("total_tokens")
            .and_then(Value::as_i64)
            .unwrap_or(0),
        cache_read_input_tokens: cached_tokens(&usage),
        ..Usage::default()
    };
    let upstream_id = data.get("id").and_then(Value::as_str);
    let served_model = data
        .get("model")
        .and_then(Value::as_str)
        .unwrap_or(default_served_model);
    Ok(ChatCompletionResponse {
        choices,
        created: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .unwrap_or(0),
        id: upstream_id.map_or_else(
            || format!("chatcmpl-{}", &Uuid::now_v7().simple().to_string()[..12]),
            str::to_owned,
        ),
        model: requested_model.to_owned(),
        object: "chat.completion".to_owned(),
        provider_request_id: upstream_id.map(str::to_owned),
        served_model: Some(served_model.to_owned()),
        served_model_root: None,
        served_provider: None,
        usage,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::extract::State;
    use axum::routing::post;
    use axum::{Json, Router};
    use tokio::sync::Mutex;

    use super::*;
    use crate::contract::schemas::AnyObject;

    struct Stub {
        status: u16,
        body: Value,
        last_request: Mutex<Option<Value>>,
    }

    async fn stub_handler(
        State(stub): State<Arc<Stub>>,
        Json(body): Json<Value>,
    ) -> (axum::http::StatusCode, Json<Value>) {
        *stub.last_request.lock().await = Some(body);
        let status = axum::http::StatusCode::from_u16(stub.status).expect("status");
        (status, Json(stub.body.clone()))
    }

    async fn start_stub(status: u16, body: Value) -> (Arc<Stub>, String) {
        let stub = Arc::new(Stub {
            status,
            body,
            last_request: Mutex::new(None),
        });
        let app = Router::new()
            .route("/v1/chat/completions", post(stub_handler))
            .with_state(stub.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let address = listener.local_addr().expect("address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("stub serves");
        });
        (stub, format!("http://{address}/v1"))
    }

    fn provider(endpoint: &str) -> OpenAiProvider {
        OpenAiProvider {
            name: "stub".to_owned(),
            endpoint: endpoint.to_owned(),
            model_id: "local-llm".to_owned(),
            api_key: None,
            client: reqwest::Client::new(),
            timeout: Duration::from_secs(10),
            slot: None,
            max_concurrent: None,
            slot_wait: Duration::from_secs(1),
            waiters: AtomicUsize::new(0),
            success_total: AtomicU64::new(0),
            error_total: AtomicU64::new(0),
            render: RenderOptions::default(),
        }
    }

    fn request(model: &str) -> ChatCompletionRequest {
        ChatCompletionRequest {
            enable_reasoning: false,
            frequency_penalty: None,
            presence_penalty: None,
            stop: None,
            parallel_tool_calls: None,
            chat_template_kwargs: None,
            top_p: None,
            max_tokens: Some(16),
            messages: vec![ChatMessage {
                content: json!("hello"),
                reasoning_content: None,
                role: Role::User,
                tool_call_id: None,
                tool_calls: None,
            }],
            model: model.to_owned(),
            repetition_penalty: None,
            response_format: None,
            seed: None,
            stream: false,
            temperature: 0.1,
            tool_choice: Value::Null,
            tools: None,
            reasoning_effort: None,
        }
    }

    fn upstream_body() -> Value {
        json!({
            "id": "chatcmpl-abc123",
            "object": "chat.completion",
            "created": 1,
            "model": "local-llm",
            "choices": [{"index": 0, "message": {"role": "assistant", "content": "hi"}, "finish_reason": "stop"}],
            "usage": {"prompt_tokens": 3, "completion_tokens": 2, "total_tokens": 5}
        })
    }

    #[tokio::test]
    async fn a_completion_round_trips_and_echoes_the_requested_alias() {
        let (stub, endpoint) = start_stub(200, upstream_body()).await;
        let provider = provider(&endpoint);
        let response = provider
            .complete(&request("alias-name"), Some("local-llm"))
            .await
            .expect("completion");

        // The upstream model is the resolved id; the caller's alias is echoed back.
        assert_eq!(response.response.model, "alias-name");
        assert_eq!(response.response.served_model.as_deref(), Some("local-llm"));
        assert_eq!(response.response.id, "chatcmpl-abc123");
        assert_eq!(
            response.response.provider_request_id.as_deref(),
            Some("chatcmpl-abc123")
        );
        assert_eq!(response.response.choices[0].message.content, json!("hi"));
        assert!(response.response.created > 0);

        let sent = stub
            .last_request
            .lock()
            .await
            .clone()
            .expect("the stub saw the request");
        assert_eq!(sent["model"], "local-llm");
        assert_eq!(sent["temperature"], 0.1);
        assert_eq!(sent["max_tokens"], 16);
        // An unset sampling extension is absent, not null.
        assert!(sent.get("seed").is_none());
        assert!(sent.get("stream").is_none());
        assert_eq!(sent["messages"][0]["role"], "user");
    }

    #[tokio::test]
    async fn an_upstream_400_passes_its_reason_through() {
        let (_stub, endpoint) = start_stub(
            400,
            json!({"error": {"message": "prompt too long", "type": "invalid_request_error"}}),
        )
        .await;
        let error = provider(&endpoint)
            .complete(&request("m"), None)
            .await
            .expect_err("400");
        assert!(
            matches!(error, UpstreamError::BadRequest { ref message, .. } if message == "prompt too long"),
            "{error}"
        );
        assert_eq!(error.classification(), "upstream_400");
    }

    #[tokio::test]
    async fn an_upstream_5xx_is_a_status_error() {
        let (_stub, endpoint) = start_stub(503, json!({"error": "overloaded"})).await;
        let error = provider(&endpoint)
            .complete(&request("m"), None)
            .await
            .expect_err("503");
        assert!(
            matches!(error, UpstreamError::Status { status: 503, .. }),
            "{error}"
        );
        assert_eq!(error.classification(), "upstream_5xx");
    }

    #[tokio::test]
    async fn empty_choices_are_a_failure_not_an_empty_answer() {
        let (_stub, endpoint) = start_stub(
            200,
            json!({"id": "x", "model": "m", "choices": [], "usage": {}}),
        )
        .await;
        let error = provider(&endpoint)
            .complete(&request("m"), None)
            .await
            .expect_err("empty");
        assert!(matches!(error, UpstreamError::Empty { .. }), "{error}");
        assert_eq!(error.classification(), "upstream_empty_response");
    }

    /// `@verify=irr1.1` — a reasoning-only response parses to empty content and keeps its trace.
    /// `@verify=irr1.2` — a tool-call response with null content keeps null content.
    #[test]
    fn a_reasoning_only_answer_is_blank_content_not_the_answer() {
        let parsed = parse_openai_response(
            &json!({
                "id": "x",
                "model": "m",
                "choices": [{"index": 0, "message": {"role": "assistant", "content": null, "reasoning": "the answer"}, "finish_reason": "stop"}],
                "usage": {}
            }),
            "m",
            "m",
            "stub",
        )
        .expect("parsed");
        let message = &parsed.choices[0].message;
        assert_eq!(message.content, json!(""));
        assert_eq!(message.reasoning_content.as_deref(), Some("the answer"));
        assert_eq!(
            crate::empty::completion_reason(&parsed),
            Some(crate::empty::EmptyReason::Blank)
        );
        assert!(crate::empty::every_choice_blank(&parsed));

        // A tool-call reply with null content keeps null content and its tool call.
        let tool_parsed = parse_openai_response(
            &json!({
                "id": "y",
                "model": "m",
                "choices": [{"index": 0, "message": {
                    "role": "assistant",
                    "content": null,
                    "reasoning": "planning the call",
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {"name": "Bash", "arguments": "{\"cmd\":\"ls\"}"}
                    }]
                }, "finish_reason": "tool_calls"}],
                "usage": {}
            }),
            "m",
            "m",
            "stub",
        )
        .expect("parsed");
        let tool_message = &tool_parsed.choices[0].message;
        assert_eq!(tool_message.content, Value::Null);
        assert_eq!(
            tool_message.reasoning_content.as_deref(),
            Some("planning the call")
        );
        let calls = tool_message
            .tool_calls
            .as_ref()
            .expect("tool call preserved");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].id, "call_1");
        assert_eq!(calls[0].function.name, "Bash");
        assert_eq!(calls[0].function.arguments, r#"{"cmd":"ls"}"#);
    }

    /// `@verify=irr1.3` — a normal answer with a reasoning trace keeps its content.
    #[test]
    fn reasoning_with_content_keeps_the_content() {
        let parsed = parse_openai_response(
            &json!({
                "id": "z",
                "model": "m",
                "choices": [{"index": 0, "message": {"role": "assistant", "content": "hello back", "reasoning_content": "reasoned first"}, "finish_reason": "stop"}],
                "usage": {}
            }),
            "m",
            "m",
            "stub",
        )
        .expect("parsed");
        let message = &parsed.choices[0].message;
        assert_eq!(message.content, json!("hello back"));
        assert_eq!(message.reasoning_content.as_deref(), Some("reasoned first"));
    }

    #[test]
    fn response_format_and_tools_omit_their_absent_members() {
        let mut request = request("m");
        request.response_format = Some(crate::contract::schemas::ResponseFormat {
            json_schema: Some(crate::contract::schemas::JsonSchemaSpec {
                name: None,
                schema: [("type".to_owned(), json!("object"))].into(),
                strict: false,
            }),
            r#type: ResponseFormatType::JsonSchema,
        });
        let payload = chat_payload(&request, "m", false, &RenderOptions::default());
        assert_eq!(payload["response_format"]["type"], "json_schema");
        assert_eq!(
            payload["response_format"]["json_schema"]["schema"]["type"],
            "object"
        );
        assert!(
            payload["response_format"]["json_schema"]
                .get("name")
                .is_none()
        );
        assert!(
            payload["response_format"]["json_schema"]
                .get("strict")
                .is_none()
        );
        assert!(payload.get("tools").is_none());
    }

    #[test]
    fn the_openai_knobs_are_forwarded_verbatim() {
        let mut request = request("m");
        request.top_p = Some(0.9);
        request.presence_penalty = Some(-0.5);
        request.stop = Some(json!(["</answer>", "\n\n"]));
        request.parallel_tool_calls = Some(false);
        request.chat_template_kwargs = Some(AnyObject(
            [
                ("min_p".to_owned(), json!(0.05)),
                ("enable_thinking".to_owned(), json!(false)),
            ]
            .into(),
        ));
        let payload = chat_payload(&request, "m", false, &RenderOptions::default());
        assert_eq!(payload["top_p"], 0.9);
        assert_eq!(payload["presence_penalty"], -0.5);
        assert_eq!(payload["stop"], json!(["</answer>", "\n\n"]));
        assert_eq!(payload["parallel_tool_calls"], false);
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"min_p": 0.05, "enable_thinking": false})
        );
    }

    #[test]
    fn a_stop_string_is_accepted_too() {
        let request: ChatCompletionRequest = serde_json::from_value(json!({
            "model": "m",
            "messages": [{"role": "user", "content": "hi"}],
            "stop": "END",
        }))
        .expect("a stop string decodes");
        let payload = chat_payload(&request, "m", false, &RenderOptions::default());
        assert_eq!(payload["stop"], "END");
    }

    #[test]
    fn the_forced_dialect_key_wins_and_the_callers_other_keys_survive() {
        let mut request = request("m");
        request.chat_template_kwargs = Some(AnyObject(
            [
                ("enable_thinking".to_owned(), json!(true)),
                ("min_p".to_owned(), json!(0.05)),
            ]
            .into(),
        ));
        // enable_reasoning is false, so the provider's forced dialect says "no thinking".
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::EnableThinking, None),
        );
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"enable_thinking": false, "min_p": 0.05})
        );
    }

    #[test]
    fn a_null_or_absent_message_content_reaches_the_upstream_as_empty() {
        // An OpenAI client replaying an assistant tool call may omit `content` or send null; the
        // vLLM template expects the empty string in that slot (gh #620's sibling on this side).
        let request: ChatCompletionRequest = serde_json::from_value(json!({
            "model": "m",
            "messages": [
                {"role": "user", "content": "hi"},
                {"role": "assistant", "tool_calls": [{
                    "id": "c1",
                    "type": "function",
                    "function": {"name": "get_weather", "arguments": "{\"city\":\"Amsterdam\"}"}
                }]},
                {"role": "tool", "content": "12C", "tool_call_id": "c1"},
                {"role": "assistant", "content": null}
            ],
        }))
        .expect("a message without content decodes");
        let payload = chat_payload(&request, "m", false, &RenderOptions::default());
        assert_eq!(payload["messages"][1]["content"], "");
        assert_eq!(payload["messages"][3]["content"], "");
    }

    #[test]
    fn unset_message_fields_are_omitted_not_null() {
        // ds4.c rejects explicit nulls in the message objects; vLLM treats absent as unset. A
        // populated field must still reach the engine, or tool replay and reasoning replay break.
        let request: ChatCompletionRequest = serde_json::from_value(json!({
            "model": "m",
            "messages": [
                {"role": "user", "content": "hi"},
                {
                    "role": "assistant",
                    "content": "",
                    "reasoning_content": "thought",
                    "tool_calls": [{
                        "id": "c1",
                        "type": "function",
                        "function": {"name": "get_weather", "arguments": "{}"}
                    }]
                },
                {"role": "tool", "content": "12C", "tool_call_id": "c1"},
                {"role": "assistant", "content": null}
            ],
        }))
        .expect("a replay request decodes");
        let payload = chat_payload(&request, "m", false, &RenderOptions::default());
        assert!(
            payload
                .as_object()
                .expect("payload object")
                .values()
                .all(|value| !value.is_null()),
            "the upstream envelope carries an explicit null: {payload}"
        );
        let messages = payload["messages"].as_array().expect("messages array");
        for message in messages {
            let object = message.as_object().expect("message object");
            assert!(
                object.values().all(|value| !value.is_null()),
                "a message carries an explicit null: {message}"
            );
        }
        assert_eq!(messages[1]["reasoning_content"], "thought");
        assert_eq!(messages[1]["tool_calls"][0]["id"], "c1");
        assert_eq!(messages[2]["tool_call_id"], "c1");
        assert_eq!(messages[3]["content"], "");
    }

    #[test]
    fn a_numeric_retry_after_is_whole_seconds() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(reqwest::header::RETRY_AFTER, "30".parse().expect("value"));
        assert_eq!(retry_after_secs(&headers), Some(30));
    }

    #[test]
    fn an_http_date_retry_after_is_converted_to_seconds() {
        let when = chrono::Utc::now() + chrono::Duration::seconds(60);
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert(
            reqwest::header::RETRY_AFTER,
            when.to_rfc2822().parse().expect("value"),
        );
        let seconds = retry_after_secs(&headers).expect("a date parses");
        assert!((55..=60).contains(&seconds), "got {seconds}");
    }

    fn render(dialect: ReasoningDialect, floor: Option<u32>) -> RenderOptions {
        RenderOptions {
            force_chat_template_kwargs: true,
            reasoning_dialect: dialect,
            min_completion_tokens: floor,
            ..RenderOptions::default()
        }
    }

    #[test]
    fn the_default_dialect_keeps_the_enable_thinking_kwarg() {
        let mut request = request("m");
        request.enable_reasoning = true;
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::EnableThinking, None),
        );
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"enable_thinking": true})
        );
    }

    #[test]
    fn the_reasoning_effort_dialect_spells_off_as_off() {
        let payload = chat_payload(
            &request("m"),
            "m",
            false,
            &render(ReasoningDialect::ReasoningEffort, None),
        );
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"reasoning_effort": "off"})
        );
    }

    #[test]
    fn the_reasoning_effort_dialect_spells_on_as_high() {
        let mut request = request("m");
        request.enable_reasoning = true;
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::ReasoningEffort, None),
        );
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"reasoning_effort": "high"})
        );
    }

    #[test]
    fn a_requested_effort_rides_the_forced_reasoning_effort_dialect() {
        let mut request = request("m");
        request.enable_reasoning = true;
        request.reasoning_effort = Some("low".to_owned());
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::ReasoningEffort, None),
        );
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"reasoning_effort": "low"})
        );
    }

    #[test]
    fn the_enable_thinking_dialect_ignores_effort_and_stays_boolean() {
        let mut request = request("m");
        request.enable_reasoning = true;
        request.reasoning_effort = Some("medium".to_owned());
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::EnableThinking, None),
        );
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"enable_thinking": true})
        );
    }

    #[test]
    fn an_explicit_effort_reaches_an_unforced_provider_in_its_dialect() {
        let mut request = request("m");
        request.enable_reasoning = true;
        request.reasoning_effort = Some("medium".to_owned());
        let options = RenderOptions {
            reasoning_dialect: ReasoningDialect::ReasoningEffort,
            ..RenderOptions::default()
        };
        let payload = chat_payload(&request, "m", false, &options);
        assert_eq!(
            payload["chat_template_kwargs"],
            json!({"reasoning_effort": "high"}),
            "medium is outside the provider vocabulary and must map onto a supported level"
        );
    }

    #[test]
    fn every_effort_maps_into_the_reasoning_effort_dialect_vocabulary() {
        for (effort, expected) in [
            ("minimal", "low"),
            ("low", "low"),
            ("medium", "high"),
            ("high", "high"),
            ("max", "high"),
            ("xhigh", "xhigh"),
            ("none", "off"),
            ("off", "off"),
            ("disabled", "off"),
        ] {
            let mut request = request("m");
            request.enable_reasoning = true;
            request.reasoning_effort = Some(effort.to_owned());
            let payload = chat_payload(
                &request,
                "m",
                false,
                &render(ReasoningDialect::ReasoningEffort, None),
            );
            let value = payload["chat_template_kwargs"]["reasoning_effort"]
                .as_str()
                .expect("the dialect carries a string effort");
            assert_eq!(value, expected, "effort {effort} mapped to {value}");
            assert!(
                ["xhigh", "high", "low", "off"].contains(&value),
                "effort {effort} produced an unsupported provider value {value}"
            );
        }
    }

    #[test]
    fn no_chat_template_kwargs_are_sent_when_the_flag_is_false() {
        let options = RenderOptions {
            reasoning_dialect: ReasoningDialect::ReasoningEffort,
            ..RenderOptions::default()
        };
        let payload = chat_payload(&request("m"), "m", false, &options);
        assert!(payload.get("chat_template_kwargs").is_none());
    }

    #[test]
    fn the_completion_floor_raises_a_budget_that_cannot_produce_content() {
        let mut request = request("m");
        request.max_tokens = Some(64);
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::EnableThinking, Some(256)),
        );
        assert_eq!(payload["max_tokens"], 256);
    }

    #[test]
    fn the_completion_floor_leaves_a_larger_budget_alone() {
        let mut request = request("m");
        request.max_tokens = Some(1024);
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::EnableThinking, Some(256)),
        );
        assert_eq!(payload["max_tokens"], 1024);
    }

    #[test]
    fn an_absent_budget_is_omitted_not_null() {
        let mut request = request("m");
        request.max_tokens = None;
        let payload = chat_payload(
            &request,
            "m",
            false,
            &render(ReasoningDialect::EnableThinking, Some(256)),
        );
        // ds4.c rejects `"max_tokens": null`; an absent cap lets the engine use its default.
        assert!(payload.get("max_tokens").is_none());
    }

    #[test]
    fn an_upstream_reasoning_delta_surfaces_as_reasoning_content() {
        let chunk = parse_openai_chunk(
            &json!({
                "id": "chatcmpl-1",
                "created": 5,
                "choices": [{"index": 0, "delta": {"reasoning": "The user asks"}}],
            }),
            "alias",
            "local-llm",
        )
        .expect("parses");
        assert_eq!(
            chunk.choices[0].delta.reasoning_content.as_deref(),
            Some("The user asks")
        );
        let frame = chunk.to_sse();
        let body: Value =
            serde_json::from_str(frame.trim_start_matches("data: ").trim()).expect("json frame");
        assert_eq!(
            body["choices"][0]["delta"]["reasoning_content"],
            "The user asks"
        );
        // The upstream's own spelling must not leak into the contract.
        assert!(body["choices"][0]["delta"].get("reasoning").is_none());
    }

    #[test]
    fn a_content_only_frame_omits_the_reasoning_key() {
        let chunk = parse_openai_chunk(
            &json!({
                "id": "chatcmpl-1",
                "created": 5,
                "choices": [{"index": 0, "delta": {"role": "assistant", "content": ""}}],
            }),
            "alias",
            "local-llm",
        )
        .expect("parses");
        let frame = chunk.to_sse();
        let body: Value =
            serde_json::from_str(frame.trim_start_matches("data: ").trim()).expect("json frame");
        // Parity: the oracle's captured stream has no such key, so an inert chunk must not
        // gain one. Presence here would diff every frame of every non-reasoning stream.
        assert!(
            body["choices"][0]["delta"]
                .get("reasoning_content")
                .is_none()
        );
        assert_eq!(body["choices"][0]["delta"]["content"], "");
    }

    #[test]
    fn a_null_reasoning_content_does_not_shadow_a_populated_reasoning() {
        // `.or_else` on the key alone would take the null and lose the text beside it.
        let text = reasoning_text(&json!({"reasoning_content": null, "reasoning": "text"}));
        assert_eq!(text.as_deref(), Some("text"));
    }

    #[test]
    fn an_empty_reasoning_fragment_is_absent_not_present_but_empty() {
        assert_eq!(reasoning_text(&json!({"reasoning": ""})), None);
        let chunk = parse_openai_chunk(
            &json!({"id": "c1", "created": 1, "choices": [{"index": 0, "delta": {"reasoning": ""}}]}),
            "alias",
            "local-llm",
        )
        .expect("parses");
        let frame = chunk.to_sse();
        let body: Value =
            serde_json::from_str(frame.trim_start_matches("data: ").trim()).expect("json frame");
        assert!(
            body["choices"][0]["delta"]
                .get("reasoning_content")
                .is_none()
        );
    }

    #[test]
    fn the_slot_semaphore_is_readable_as_free_capacity() {
        let mut subject = provider("http://127.0.0.1:1/v1");
        assert_eq!(Provider::available_slots(&subject), None);
        subject.slot = Some(Arc::new(Semaphore::new(1)));
        assert_eq!(Provider::available_slots(&subject), Some(1));
        let held = subject
            .slot
            .as_ref()
            .expect("the slot")
            .try_acquire()
            .expect("a free permit");
        assert_eq!(Provider::available_slots(&subject), Some(0));
        drop(held);
        assert_eq!(Provider::available_slots(&subject), Some(1));
    }

    #[test]
    fn deepseek_reasoning_is_top_level_and_off_when_the_history_cannot_carry_it() {
        let ask = |extra: Value| {
            let mut body = json!({
                "model": "large",
                "messages": [{"role": "user", "content": "hi"}],
                "enable_reasoning": true,
                "reasoning_effort": "high",
                "chat_template_kwargs": {"enable_thinking": true}
            });
            for (key, value) in extra.as_object().expect("an object") {
                body[key] = value.clone();
            }
            let request: ChatCompletionRequest = serde_json::from_value(body).expect("request");
            chat_payload(
                &request,
                "deepseek-flash",
                false,
                &RenderOptions {
                    reasoning_dialect: ReasoningDialect::Deepseek,
                    ..RenderOptions::default()
                },
            )
        };
        let tools = json!([{"type": "function", "function": {"name": "f", "parameters": {}}}]);

        let plain = ask(json!({}));
        assert_eq!(plain["thinking"], json!({"type": "enabled"}));
        assert_eq!(plain["reasoning_effort"], "high");
        assert!(plain.get("chat_template_kwargs").is_none());

        let off = ask(json!({"reasoning_effort": "none"}));
        assert_eq!(off["thinking"], json!({"type": "disabled"}));
        assert!(off.get("reasoning_effort").is_none());

        let forced = ask(json!({"tools": tools, "tool_choice": "required"}));
        assert_eq!(forced["thinking"], json!({"type": "disabled"}));

        let switched = ask(json!({"tools": tools, "messages": [
            {"role": "user", "content": "hi"},
            {"role": "assistant", "content": "answered by another model"},
            {"role": "user", "content": "go on"}
        ]}));
        assert_eq!(switched["thinking"], json!({"type": "disabled"}));

        let replayed = ask(json!({"tools": tools, "messages": [
            {"role": "user", "content": "hi"},
            {"role": "assistant", "content": "ok", "reasoning_content": "because"},
            {"role": "user", "content": "go on"}
        ]}));
        assert_eq!(replayed["thinking"], json!({"type": "enabled"}));
        assert_eq!(replayed["messages"][1]["reasoning_content"], "because");
    }

    #[test]
    fn the_openai_dialect_drops_the_fields_its_api_refuses() {
        let mut request = request("large");
        request.max_tokens = Some(64);
        request.enable_reasoning = true;
        let payload = chat_payload(
            &request,
            "gpt-6-sol",
            false,
            &RenderOptions {
                reasoning_dialect: ReasoningDialect::Openai,
                ..RenderOptions::default()
            },
        );
        assert_eq!(payload["max_completion_tokens"], 64);
        assert_eq!(payload["reasoning_effort"], "high");
        assert!(payload.get("max_tokens").is_none());
        assert!(payload.get("temperature").is_none());
    }

    #[test]
    fn cached_prompt_tokens_are_read_in_both_spellings() {
        assert_eq!(cached_tokens(&json!({"prompt_cache_hit_tokens": 7})), 7);
        assert_eq!(
            cached_tokens(&json!({"prompt_tokens_details": {"cached_tokens": 9}})),
            9
        );
        assert_eq!(cached_tokens(&json!({"prompt_tokens_details": null})), 0);
    }
}
