#![forbid(unsafe_code)]
//! Fold the router's SSE stream back into a non-streamed chat-completion document (#972).
//!
//! **Why the transport streams.** The inference service's public path (`api.nonagentic.ai`) sits
//! behind a CDN that answers **524** to an origin that stays silent for ~100 s. A model call that
//! takes longer — the largest SWE-bench prompts do — is cut unless bytes keep flowing, so the
//! engine asks for `stream: true` and reassembles the chunks here. What the caller receives is the
//! same `chat.completion` document a non-streamed call returns: the agent loop, the ledger's usage
//! capture and the idempotency replay never learn that the transport streamed.
//!
//! **Assembly, not interpretation.** Chunks are OpenAI-compatible deltas
//! (`apps/inference-router/src/contract/chunks.rs`): `content` is concatenated, `tool_calls` are
//! folded by index (the id and type arrive once, the name and arguments arrive in pieces), the
//! terminal `usage` is kept as-is. Nothing is invented: a stream that carried no content and no
//! tool calls assembles to an empty assistant message — but a stream that served NOTHING at all
//! (no content, no tool calls, no usage) is a FAILED call (`failure()`), never an empty answer.
//!
//! **A malformed chunk is skipped, never fatal.** The router relays upstream bytes; one chunk the
//! fold cannot read must not discard a generation the tenant was billed for. The stream's own
//! terminator (`data: [DONE]`) or its close ends the fold, whichever comes first.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

/// The progress payload a `data:` frame carries, when it carries one.
///
/// A destination may interleave `data: {"progress": …}` frames with its completion chunks
/// (conveyor#2359 P9). Such a frame is NOT a completion chunk: it is returned here so the caller
/// can record it in the bounded progress sink, and it never touches
/// [`CompletionAssembler`]'s state. Comments, blank lines, non-`data` fields and the terminator
/// are not progress frames.
pub fn feed_progress_line(line: &str) -> Option<Value> {
    let line = line.trim_end_matches('\r');
    let payload = line.strip_prefix("data:")?.trim();
    if payload == "[DONE]" {
        return None;
    }
    let chunk = serde_json::from_str::<Value>(payload).ok()?;
    chunk
        .get("progress")
        .filter(|progress| !progress.is_null())
        .cloned()
}

/// One chat completion, folded from SSE chunks in arrival order.
#[derive(Default, Debug)]
pub struct CompletionAssembler {
    id: Option<String>,
    created: Option<i64>,
    model: Option<String>,
    choices: BTreeMap<i64, Choice>,
    usage: Option<Value>,
    done: bool,
    malformed: usize,
    error: Option<String>,
}

#[derive(Default, Debug)]
struct Choice {
    role: Option<String>,
    content: String,
    finish_reason: Option<String>,
    tool_calls: BTreeMap<i64, ToolCall>,
}

#[derive(Default, Debug)]
struct ToolCall {
    id: Option<String>,
    kind: Option<String>,
    name: String,
    arguments: String,
}

impl CompletionAssembler {
    /// Whether the stream has sent its terminator (`data: [DONE]`).
    pub fn done(&self) -> bool {
        self.done
    }

    /// How many `data:` lines could not be read as a chunk (kept for the caller's log line).
    pub fn malformed(&self) -> usize {
        self.malformed
    }

    /// Why this stream is a FAILED call, when it is — measured against the router's wire contract
    /// (2026-11-29, `apps/inference-router`):
    ///
    /// - a mid-stream upstream failure closes the stream with **no `data: [DONE]`**;
    /// - an open failure after the headers sends a `data: {"error": …}` frame, then `[DONE]`;
    /// - a `[DONE]` with zero deltas is a legitimate SERVED EMPTY answer and is not a failure.
    ///
    /// Without this distinction an abrupt close was folded into an empty answer, and the producer
    /// wrote a terminal `no_attempt` for a call the model never served (#1017, measured: five
    /// calls of ~1100 s each with zero prompt and completion tokens).
    pub fn failure(&self) -> Option<String> {
        // ⚠️ The terminator alone is NOT the signal: the router synthesises `data: [DONE]` when the
        // upstream provider hits a clean EOF before any token (`completions.rs:1113-1117,
        // provider/openai.rs:337-342`), so the measured zero-token failure arrives WITH `[DONE]`.
        // The signal that survives that rewrite is what was SERVED: no content, no tool calls and
        // no usage means the provider never ran, whatever terminator the router stamped on it.
        let served = self
            .choices
            .values()
            .any(|choice| !choice.content.is_empty() || !choice.tool_calls.is_empty());
        let billed = self.usage.as_ref().is_some_and(|usage| {
            ["prompt_tokens", "completion_tokens", "total_tokens"]
                .iter()
                .any(|field| usage.get(*field).and_then(Value::as_u64).unwrap_or(0) > 0)
        });
        // SERVED WINS over an error frame. The router's measured contract puts `{"error":…}` before
        // any token, but if a stream ever delivered content and then failed, the caller has an
        // answer and a retry would bill the same tokens twice
        // (`an_error_after_served_content_is_still_a_served_answer`).
        if served || billed {
            return None;
        }
        if let Some(error) = &self.error {
            return Some(error.clone());
        }
        Some(String::from(
            "the stream carried no content, no tool calls and no usage",
        ))
    }

    /// Feed one complete SSE line (no trailing newline).
    ///
    /// Comments (`: keepalive`), blank lines and fields other than `data` are ignored, as the SSE
    /// grammar says. `data: [DONE]` ends the stream.
    pub fn feed_line(&mut self, line: &str) {
        let line = line.trim_end_matches('\r');
        if line.is_empty() || line.starts_with(':') {
            return;
        }
        let Some(payload) = line.strip_prefix("data:") else {
            return;
        };
        let payload = payload.trim();
        if payload == "[DONE]" {
            self.done = true;
            return;
        }
        match serde_json::from_str::<Value>(payload) {
            Ok(chunk) => self.apply(&chunk),
            Err(_) => self.malformed += 1,
        }
    }

    /// Fold one parsed chunk into the completion.
    fn apply(&mut self, chunk: &Value) {
        if let Some(error) = chunk.get("error").filter(|error| !error.is_null()) {
            // The router's open-failure frame: `{"error":{"message":…,"type":"upstream_error"}}`.
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .unwrap_or_else(|| error.to_string());
            self.error.get_or_insert(message);
        }
        if self.id.is_none() {
            self.id = chunk.get("id").and_then(Value::as_str).map(str::to_owned);
        }
        if self.created.is_none() {
            self.created = chunk.get("created").and_then(Value::as_i64);
        }
        if self.model.is_none() {
            self.model = chunk
                .get("model")
                .and_then(Value::as_str)
                .map(str::to_owned);
        }
        if let Some(usage) = chunk.get("usage").filter(|usage| !usage.is_null()) {
            self.usage = Some(usage.clone());
        }
        let Some(choices) = chunk.get("choices").and_then(Value::as_array) else {
            return;
        };
        for (position, choice) in choices.iter().enumerate() {
            let index = choice
                .get("index")
                .and_then(Value::as_i64)
                .unwrap_or(position as i64);
            let slot = self.choices.entry(index).or_default();
            if let Some(delta) = choice.get("delta") {
                if let Some(role) = delta.get("role").and_then(Value::as_str) {
                    slot.role = Some(role.to_owned());
                }
                if let Some(content) = delta.get("content").and_then(Value::as_str) {
                    slot.content.push_str(content);
                }
                if let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) {
                    for (call_position, call) in calls.iter().enumerate() {
                        let call_index = call
                            .get("index")
                            .and_then(Value::as_i64)
                            .unwrap_or(call_position as i64);
                        let tool = slot.tool_calls.entry(call_index).or_default();
                        if tool.id.is_none() {
                            tool.id = call.get("id").and_then(Value::as_str).map(str::to_owned);
                        }
                        if tool.kind.is_none() {
                            tool.kind = call.get("type").and_then(Value::as_str).map(str::to_owned);
                        }
                        if let Some(function) = call.get("function") {
                            if let Some(name) = function.get("name").and_then(Value::as_str) {
                                tool.name.push_str(name);
                            }
                            if let Some(arguments) =
                                function.get("arguments").and_then(Value::as_str)
                            {
                                tool.arguments.push_str(arguments);
                            }
                        }
                    }
                }
            }
            if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str) {
                slot.finish_reason = Some(reason.to_owned());
            }
        }
    }

    /// The `chat.completion` document the stream assembles to.
    pub fn finish(self) -> Value {
        let mut document = Map::new();
        if let Some(id) = self.id {
            document.insert("id".to_owned(), json!(id));
        }
        document.insert("object".to_owned(), json!("chat.completion"));
        if let Some(created) = self.created {
            document.insert("created".to_owned(), json!(created));
        }
        if let Some(model) = self.model {
            document.insert("model".to_owned(), json!(model));
        }
        let mut choices = Vec::with_capacity(self.choices.len());
        for (index, choice) in self.choices {
            let mut message = Map::new();
            message.insert(
                "role".to_owned(),
                json!(choice.role.unwrap_or_else(|| "assistant".to_owned())),
            );
            message.insert("content".to_owned(), json!(choice.content));
            if !choice.tool_calls.is_empty() {
                let calls: Vec<Value> = choice
                    .tool_calls
                    .into_values()
                    .map(|call| {
                        json!({
                            "id": call.id,
                            "type": call.kind.unwrap_or_else(|| "function".to_owned()),
                            "function": {"name": call.name, "arguments": call.arguments},
                        })
                    })
                    .collect();
                message.insert("tool_calls".to_owned(), Value::Array(calls));
            }
            choices.push(json!({
                "index": index,
                "message": Value::Object(message),
                "finish_reason": choice.finish_reason,
            }));
        }
        document.insert("choices".to_owned(), Value::Array(choices));
        if let Some(usage) = self.usage {
            document.insert("usage".to_owned(), usage);
        }
        Value::Object(document)
    }
}

#[cfg(test)]
mod tests {
    use super::CompletionAssembler;
    use serde_json::{Value, json};

    fn feed_all(assembler: &mut CompletionAssembler, lines: &[&str]) {
        for line in lines {
            assembler.feed_line(line);
        }
    }

    #[test]
    fn content_deltas_assemble_into_one_message() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                ": keepalive",
                "",
                r#"data: {"id":"cc-1","object":"chat.completion.chunk","created":7,"model":"local-llm","choices":[{"index":0,"delta":{"role":"assistant","content":"Hel"},"finish_reason":null}]}"#,
                r#"data: {"id":"cc-1","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"content":"lo"},"finish_reason":null}]}"#,
                r#"data: {"id":"cc-1","object":"chat.completion.chunk","choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens":11,"completion_tokens":2,"total_tokens":13}}"#,
                "data: [DONE]",
            ],
        );
        assert!(assembler.done());
        let document = assembler.finish();
        assert_eq!(document["id"], "cc-1");
        assert_eq!(document["object"], "chat.completion");
        assert_eq!(document["created"], 7);
        assert_eq!(document["model"], "local-llm");
        assert_eq!(document["choices"][0]["message"]["role"], "assistant");
        assert_eq!(document["choices"][0]["message"]["content"], "Hello");
        assert_eq!(document["choices"][0]["finish_reason"], "stop");
        assert_eq!(document["usage"]["total_tokens"], 13);
    }

    #[test]
    fn tool_calls_are_folded_by_index() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                r#"data: {"choices":[{"index":0,"delta":{"role":"assistant","content":""},"finish_reason":null}]}"#,
                r#"data: {"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call_a","type":"function","function":{"name":"docs.","arguments":"{\"a\":"}}]},"finish_reason":null}]}"#,
                r#"data: {"choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"name":"read","arguments":"1}"}}]},"finish_reason":null}]}"#,
                r#"data: {"choices":[{"index":0,"delta":{},"finish_reason":"tool_calls"}]}"#,
                "data: [DONE]",
            ],
        );
        let document = assembler.finish();
        let message = &document["choices"][0]["message"];
        assert_eq!(message["content"], "");
        let call = &message["tool_calls"][0];
        assert_eq!(call["id"], "call_a");
        assert_eq!(call["type"], "function");
        assert_eq!(call["function"]["name"], "docs.read");
        assert_eq!(call["function"]["arguments"], "{\"a\":1}");
        assert!(
            call.get("index").is_none(),
            "the message shape carries no index"
        );
        assert_eq!(document["choices"][0]["finish_reason"], "tool_calls");
    }

    #[test]
    fn a_comment_only_stream_is_an_empty_completion() {
        let mut assembler = CompletionAssembler::default();
        feed_all(&mut assembler, &[": keepalive", "", ": keepalive"]);
        let document = assembler.finish();
        assert_eq!(document["object"], "chat.completion");
        assert_eq!(document["choices"], json!([]));
    }

    #[test]
    fn a_malformed_chunk_is_skipped_and_counted() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                "data: {not json",
                r#"data: {"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":"stop"}]}"#,
                "data: [DONE]",
            ],
        );
        assert_eq!(assembler.malformed(), 1);
        assert_eq!(assembler.finish()["choices"][0]["message"]["content"], "ok");
    }

    #[test]
    fn the_document_carries_no_usage_when_the_stream_sends_none() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[r#"data: {"choices":[{"index":0,"delta":{"content":"x"},"finish_reason":"stop"}]}"#],
        );
        let document: Value = assembler.finish();
        assert!(document.get("usage").is_none());
    }

    #[test]
    fn nullable_chunk_fields_do_not_stop_the_fold() {
        // The router's chunks carry `"tool_calls":null` and `"usage":null` on intermediate frames.
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                r#"data: {"id":"cc-2","choices":[{"index":0,"delta":{"role":"assistant","content":null,"tool_calls":null},"finish_reason":null}],"usage":null}"#,
                r#"data: {"choices":[{"index":0,"delta":{"content":"done"},"finish_reason":"stop"}],"usage":null}"#,
            ],
        );
        let document = assembler.finish();
        assert_eq!(document["choices"][0]["message"]["content"], "done");
        assert!(
            document["choices"][0]["message"]
                .get("tool_calls")
                .is_none()
        );
    }

    #[test]
    fn content_that_closes_without_done_is_still_a_served_answer() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[r#"data: {"choices":[{"index":0,"delta":{"content":"par"},"finish_reason":null}]}"#],
        );
        assert!(!assembler.done(), "an abrupt close carries no terminator");
        assert_eq!(
            assembler.failure(),
            None,
            "content was served; a missing terminator must not double-bill a retry"
        );
    }

    #[test]
    fn keepalives_alone_without_done_are_a_failure() {
        let mut assembler = CompletionAssembler::default();
        feed_all(&mut assembler, &[": keepalive", "", ": keepalive"]);
        assert!(
            assembler.failure().is_some(),
            "a silent upstream is not an empty answer"
        );
    }

    #[test]
    fn done_with_no_content_and_no_usage_is_a_failure() {
        // The router SYNTHESISES [DONE] for a provider that EOF'd before any token, so this is the
        // measured zero-token failure's exact shape — it must not read as a served empty answer.
        let mut assembler = CompletionAssembler::default();
        feed_all(&mut assembler, &["data: [DONE]"]);
        assert_eq!(
            assembler.failure().as_deref(),
            Some("the stream carried no content, no tool calls and no usage")
        );
    }

    #[test]
    fn an_error_frame_fails_the_call_and_a_later_done_does_not_hide_it() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                r#"data: {"error":{"message":"upstream_error","type":"upstream_error","code":503}}"#,
                "data: [DONE]",
            ],
        );
        assert_eq!(assembler.failure().as_deref(), Some("upstream_error"));
    }

    #[test]
    fn an_error_after_served_content_is_still_a_served_answer() {
        // Not a shape the router produces — its error frames precede any token — but the
        // precedence is deliberate: content already delivered is an answer, and a retry would
        // bill the same tokens twice.
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                r#"data: {"choices":[{"index":0,"delta":{"content":"par"},"finish_reason":null}]}"#,
                r#"data: {"error":{"message":"upstream reset","type":"upstream_error"}}"#,
            ],
        );
        assert_eq!(assembler.failure(), None);
        assert_eq!(
            assembler.finish()["choices"][0]["message"]["content"],
            "par"
        );
    }

    #[test]
    fn usage_only_after_done_is_a_served_answer() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                r#"data: {"choices":[{"index":0,"delta":{},"finish_reason":"stop"}],"usage":{"prompt_tokens":12,"completion_tokens":0,"total_tokens":12}}"#,
                "data: [DONE]",
            ],
        );
        assert_eq!(
            assembler.failure(),
            None,
            "the provider ran and billed; an empty answer is served"
        );
    }

    #[test]
    fn done_after_content_is_not_a_failure() {
        let mut assembler = CompletionAssembler::default();
        feed_all(
            &mut assembler,
            &[
                r#"data: {"choices":[{"index":0,"delta":{"content":"ok"},"finish_reason":"stop"}]}"#,
                "data: [DONE]",
            ],
        );
        assert_eq!(assembler.failure(), None);
    }
}
