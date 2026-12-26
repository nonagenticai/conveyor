#![forbid(unsafe_code)]
//! AG-UI serialization of a conveyor turn (S10 §5.6, S10-D7).
//!
//! Pure: no IO, no registry. The native SSE stream stays the source of truth; this module maps one
//! terminal turn (with its tool calls and proposal) into fr's frozen wire names — eight types,
//! snake_case, no dots (`fr/backend/src/agui/protocol.types.ts`, measured 2026-11-07).
//!
//! ⭐ **Kept because S0 measured a live consumer**: `GET /api/agui/threads` is `used` (P-0121,
//! 6 and 7 hits in the two 24h samples) and the session endpoints are `rare`, so the AG-UI client is
//! real. The adapter is a serializer, not a second stream: it adds no route and no state.
//!
//! ⚠️ **`tool_call.input` and `tool_result.output` are `null` by construction.** The turn record
//! stores the invocation id and the outcome, never the tool's input or output document — a design
//! decision (S10 §5.4: tool calls land in `action_invocation`, not in the turn). A client that needs
//! the payload reads the invocation's own record; the frame is an index, and fabricating a payload
//! here would be a second copy that drifts.

use std::collections::BTreeSet;

use conveyor_domain::copilot::{ToolCallRecord, TurnError, TurnMeta, TurnStatus};
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// The media type that selects the AG-UI 1.0 serializer on the turn route (P6). The legacy
/// eight-type adapter stays the default; a caller opts in with `?agui=1` or this type in `Accept`.
pub const AGUI_V1_MEDIA_TYPE: &str = "application/agui+json";

/// The maximum serialized byte length of one v1 frame. `TEXT_MESSAGE_CONTENT` chunks are sized so
/// their serialized frame never exceeds it (P7).
pub const V1_FRAME_CAP: usize = 4096;

/// The maximum characters of a redacted error detail on `RUN_ERROR` (P7).
pub const ERROR_DETAIL_CAP: usize = 240;

/// The closed AG-UI error vocabulary of the v1 serializer (P8). Every `RUN_ERROR` code is one of
/// these; an unknown turn failure maps to `turn_failed`.
pub const ERROR_CODES: [&str; 14] = [
    "assistant_empty",
    "assistant_reasoning_only",
    "copilot_refused",
    "inference_unavailable",
    "inference_truncated",
    "inference_shape",
    "inference_bad_tool_call",
    "inference_bad_tool_arguments",
    "seat_no_actor",
    "internal",
    "action_forbidden",
    "turn_interrupted",
    "turn_incomplete",
    "turn_failed",
];

/// The declared action names of one surface, supplied explicitly by the caller. The serializer
/// never invents an action name (P2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceActions {
    /// The surface the actions are declared by.
    pub surface_id: String,
    /// The declared action names (Button event names).
    pub actions: Vec<String>,
}

/// Everything the v1 serializer cannot derive from [`TurnMeta`], passed explicitly (P2).
#[derive(Clone, Debug, Default)]
pub struct V1Input<'a> {
    /// The conversation id.
    pub conversation_id: &'a str,
    /// The AG-UI thread id; defaults to the conversation id.
    pub thread_id: Option<&'a str>,
    /// The AG-UI run id; defaults to the turn id string. Seeds the deterministic `msg-<run_id>`.
    pub run_id: Option<&'a str>,
    /// Declared action names per surface.
    pub actions: &'a [SurfaceActions],
    /// Citations, when present.
    pub citations: &'a [Value],
    /// Whether this turn's surface is new or changed (drives `ACTIVITY_SNAPSHOT` and the cursor).
    pub surface_changed: bool,
    /// Strings that must never appear in any frame (a reasoning trace, system-prompt text, a raw
    /// tool payload). Every emitted string scrubs them to `[redacted]` (P7).
    pub withheld: &'a [&'a str],
}

/// Map a turn error kind (e.g. `/problems/inference-unavailable`) to the closed AG-UI error
/// vocabulary (P6/P8).
pub fn error_code(kind: &str) -> &'static str {
    let normalized = kind
        .trim_start_matches("/problems/")
        .replace('-', "_")
        .to_ascii_lowercase();
    match normalized.as_str() {
        "assistant_empty" => "assistant_empty",
        "assistant_reasoning_only" => "assistant_reasoning_only",
        "copilot_refused" => "copilot_refused",
        "inference_unavailable" | "unconfigured" => "inference_unavailable",
        "inference_truncated" => "inference_truncated",
        "inference_shape" => "inference_shape",
        "inference_bad_tool_call" => "inference_bad_tool_call",
        "inference_bad_tool_arguments" => "inference_bad_tool_arguments",
        "seat_no_actor" => "seat_no_actor",
        "internal" => "internal",
        "action_forbidden" => "action_forbidden",
        _ => "turn_failed",
    }
}

/// The deterministic state cursor: derived from the turn id and the surface id, and changed when
/// the surface changed (P2/P8).
pub fn state_cursor(turn_id: Uuid, surface_id: Option<&str>, surface_changed: bool) -> String {
    match (surface_id, surface_changed) {
        (Some(id), true) => format!("{turn_id}:{id}:changed"),
        (Some(id), false) => format!("{turn_id}:{id}"),
        (None, _) => format!("{turn_id}:none"),
    }
}

/// The declared action names (Button `action.event.name`) in a hydrated A2UI surface document,
/// sorted and deduplicated deterministically.
pub fn declared_action_names(document: &Value) -> Vec<String> {
    let mut names = BTreeSet::new();
    if let Some(components) = document
        .pointer("/createSurface/components")
        .and_then(Value::as_array)
    {
        for component in components {
            if component.get("component").and_then(Value::as_str) != Some("Button") {
                continue;
            }
            if let Some(name) = component
                .pointer("/action/event/name")
                .and_then(Value::as_str)
            {
                names.insert(name.to_owned());
            }
        }
    }
    names.into_iter().collect()
}

/// Serialize one turn into the AG-UI 1.0 event set (P1/P2/P5/P7/P8).
///
/// Order: `RUN_STARTED`, exactly one `STATE_SNAPSHOT`, `TEXT_MESSAGE_START/CONTENT/END` (only for
/// a non-blank cleaned body on a non-error turn), `TOOL_CALL_START/ARGS/END` per tool call (null
/// payloads), one `ACTIVITY_SNAPSHOT` only for a new/changed surface, and exactly one terminal
/// event — `RUN_FINISHED` for `completed`/`proposed`, `RUN_ERROR` for every other status.
///
/// Deterministic: all ids, the cursor and the order derive from the turn/surface ids, so repeated
/// serializations are byte-identical. The legacy [`frames`] adapter is untouched.
pub fn v1_frames(turn_id: Uuid, meta: &TurnMeta, body: &str, input: &V1Input<'_>) -> Vec<Value> {
    let cleaner = Cleaner {
        withheld: input.withheld,
    };
    let conversation_id = cleaner.clean(input.conversation_id);
    let raw_run_id = input
        .run_id
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| turn_id.to_string());
    let raw_thread_id = input
        .thread_id
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| input.conversation_id.to_owned());
    let run_id = cleaner.clean(&raw_run_id);
    let thread_id = cleaner.clean(&raw_thread_id);

    let surface_id = meta
        .surface
        .as_ref()
        .map(|surface| cleaner.clean(&surface.surface_id))
        .filter(|id| !id.is_empty());
    let cursor = state_cursor(turn_id, surface_id.as_deref(), input.surface_changed);

    let declared_actions: Vec<String> = surface_id
        .as_ref()
        .map(|id| {
            let mut names = BTreeSet::new();
            for surface in input.actions {
                if cleaner.clean(&surface.surface_id) != *id {
                    continue;
                }
                for name in &surface.actions {
                    let name = cleaner.clean(name);
                    if !name.is_empty() {
                        names.insert(name);
                    }
                }
            }
            names.into_iter().collect()
        })
        .unwrap_or_default();

    let citations: Vec<Value> = input
        .citations
        .iter()
        .map(|citation| cleaner.clean_value(citation))
        .collect();

    let mut snapshot = Map::new();
    snapshot.insert("threadId".to_owned(), json!(&thread_id));
    snapshot.insert("runId".to_owned(), json!(&run_id));
    snapshot.insert("conversationId".to_owned(), json!(&conversation_id));
    snapshot.insert("cursor".to_owned(), json!(&cursor));
    if let Some(id) = &surface_id {
        snapshot.insert("surfaceId".to_owned(), json!(id));
        snapshot.insert("surfaceIds".to_owned(), json!([id]));
        if !declared_actions.is_empty() {
            let actions: Vec<Value> = declared_actions
                .iter()
                .map(|name| json!({"surfaceId": id, "name": name}))
                .collect();
            snapshot.insert("actions".to_owned(), Value::Array(actions));
        }
    }
    if !citations.is_empty() {
        snapshot.insert("citations".to_owned(), Value::Array(citations.clone()));
    }

    let mut events = vec![
        json!({"type": "RUN_STARTED", "threadId": &thread_id, "runId": &run_id}),
        json!({"type": "STATE_SNAPSHOT", "snapshot": Value::Object(snapshot)}),
    ];

    let is_error = matches!(
        meta.status,
        TurnStatus::Failed | TurnStatus::Refused | TurnStatus::Interrupted | TurnStatus::Streaming
    );

    if !is_error {
        let cleaned_body = cleaner.clean(body);
        if !cleaned_body.trim().is_empty() {
            let message_id = format!("msg-{run_id}");
            events.push(json!({
                "type": "TEXT_MESSAGE_START",
                "messageId": &message_id,
                "role": "assistant",
            }));
            for chunk in chunk_text(&message_id, &cleaned_body) {
                events.push(json!({
                    "type": "TEXT_MESSAGE_CONTENT",
                    "messageId": &message_id,
                    "delta": chunk,
                }));
            }
            events.push(json!({
                "type": "TEXT_MESSAGE_END",
                "messageId": &message_id,
            }));
        }
    }

    for (index, call) in meta.tool_calls.iter().enumerate() {
        let id = call
            .invocation_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| format!("{turn_id}:{index}"));
        let id = cleaner.clean(&id);
        let name = cleaner.clean(&call.action);
        events.push(json!({
            "type": "TOOL_CALL_START",
            "toolCallId": &id,
            "toolCallName": &name,
        }));
        events.push(json!({
            "type": "TOOL_CALL_ARGS",
            "toolCallId": &id,
            "delta": Value::Null,
        }));
        events.push(json!({"type": "TOOL_CALL_END", "toolCallId": &id}));
    }

    if input.surface_changed
        && let Some(surface) = &meta.surface
        && let Some(id) = &surface_id
    {
        let mut content = Map::new();
        content.insert("surfaceId".to_owned(), json!(id));
        content.insert("kind".to_owned(), json!(cleaner.clean(&surface.kind)));
        content.insert(
            "subjectKind".to_owned(),
            json!(cleaner.clean(&surface.subject_kind)),
        );
        content.insert(
            "subjectId".to_owned(),
            json!(surface.subject_id.to_string()),
        );
        if !declared_actions.is_empty() {
            content.insert("actions".to_owned(), json!(declared_actions.clone()));
        }
        events.push(json!({
            "type": "ACTIVITY_SNAPSHOT",
            "messageId": format!("activity-{turn_id}-{id}"),
            "activityType": "a2ui-surface",
            "content": Value::Object(content),
            "replace": true,
        }));
    }

    match meta.status {
        TurnStatus::Completed | TurnStatus::Proposed => {
            let mut result = Map::new();
            result.insert("status".to_owned(), json!(meta.status.as_str()));
            result.insert("conversationId".to_owned(), json!(&conversation_id));
            if !citations.is_empty() {
                result.insert("citations".to_owned(), Value::Array(citations));
            }
            events.push(json!({
                "type": "RUN_FINISHED",
                "threadId": &thread_id,
                "runId": &run_id,
                "result": Value::Object(result),
            }));
        }
        status => {
            let code = match status {
                TurnStatus::Failed => meta
                    .error
                    .as_ref()
                    .map(|error| error_code(&error.kind))
                    .unwrap_or("turn_failed"),
                TurnStatus::Refused => meta
                    .error
                    .as_ref()
                    .map(|error| error_code(&error.kind))
                    .unwrap_or("copilot_refused"),
                TurnStatus::Interrupted => "turn_interrupted",
                TurnStatus::Streaming => "turn_incomplete",
                TurnStatus::Completed | TurnStatus::Proposed => "turn_failed",
            };
            let raw_detail = meta
                .error
                .as_ref()
                .map(|error| error.detail.as_str())
                .unwrap_or(match status {
                    TurnStatus::Refused => "the turn was refused",
                    TurnStatus::Interrupted => "the turn was interrupted",
                    TurnStatus::Streaming => "the turn has not finished",
                    _ => "the turn failed",
                });
            let detail = cleaner.clean_detail(raw_detail);
            events.push(json!({
                "type": "RUN_ERROR",
                "code": code,
                "message": &detail,
                "detail": &detail,
                "threadId": &thread_id,
                "runId": &run_id,
            }));
        }
    }

    events
}

/// Scrub and chunk one content frame under [`V1_FRAME_CAP`]: each chunk's serialized frame is at
/// most the cap and joining the chunks reproduces `text`.
fn chunk_text(message_id: &str, text: &str) -> Vec<String> {
    let overhead = serde_json::to_string(&json!({
        "type": "TEXT_MESSAGE_CONTENT",
        "messageId": message_id,
        "delta": "",
    }))
    .map(|serialized| serialized.len())
    .unwrap_or(0);
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut used = 0usize;
    for ch in text.chars() {
        let escaped = serde_json::to_string(&ch.to_string())
            .map(|serialized| serialized.len().saturating_sub(2))
            .unwrap_or(1);
        if !current.is_empty() && overhead + used + escaped > V1_FRAME_CAP {
            chunks.push(std::mem::take(&mut current));
            used = 0;
        }
        current.push(ch);
        used += escaped;
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

/// The leakage guard, control-character stripper and redactor shared by every emitted string.
struct Cleaner<'a> {
    withheld: &'a [&'a str],
}

impl Cleaner<'_> {
    fn clean(&self, text: &str) -> String {
        let stripped = strip_think_blocks(text);
        let sanitized = strip_control_chars(stripped);
        let mut out = sanitized;
        for secret in self.withheld {
            if secret.is_empty() {
                continue;
            }
            if out.contains(secret) {
                out = out.replace(secret, "[redacted]");
            }
        }
        out
    }

    fn clean_detail(&self, detail: &str) -> String {
        let cleaned = self.clean(detail);
        if cleaned.chars().count() <= ERROR_DETAIL_CAP {
            return cleaned;
        }
        let mut capped: String = cleaned
            .chars()
            .take(ERROR_DETAIL_CAP.saturating_sub(1))
            .collect();
        capped.push('…');
        capped
    }

    fn clean_value(&self, value: &Value) -> Value {
        match value {
            Value::String(text) => Value::String(self.clean(text)),
            Value::Array(items) => {
                Value::Array(items.iter().map(|item| self.clean_value(item)).collect())
            }
            Value::Object(map) => Value::Object(
                map.iter()
                    .map(|(key, nested)| (self.clean(key), self.clean_value(nested)))
                    .collect(),
            ),
            other => other.clone(),
        }
    }
}

/// Drop repeated leading `<think>…</think>` blocks case-insensitively; an unclosed `<think>` is
/// all reasoning and leaves nothing. Linear scan, no regex.
fn strip_think_blocks(text: &str) -> &str {
    let mut rest = text.trim_start();
    loop {
        let Some(prefix) = rest.get(..7) else {
            break;
        };
        if !prefix.eq_ignore_ascii_case("<think>") {
            break;
        }
        let after_open = &rest[7..];
        let Some(at) = find_think_close(after_open) else {
            return "";
        };
        rest = after_open[at + 8..].trim_start();
    }
    rest.trim_end()
}

fn find_think_close(text: &str) -> Option<usize> {
    let needle = b"</think>";
    let bytes = text.as_bytes();
    if bytes.len() < needle.len() {
        return None;
    }
    bytes
        .windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}

/// Strip C0 controls except `\n`/`\t`, DEL, U+0085, U+2028 and U+2029 (P7).
fn strip_control_chars(text: &str) -> String {
    text.chars()
        .filter(|&ch| {
            if matches!(ch, '\n' | '\t') {
                return true;
            }
            let code = ch as u32;
            !(code < 0x20 || matches!(code, 0x7F | 0x85 | 0x2028 | 0x2029))
        })
        .collect()
}

/// The wire types, in the order one turn can emit them. Asserted against fr's union.
pub const TYPES: [&str; 8] = [
    "tool_call",
    "tool_result",
    "tool_error",
    "approval_pending",
    "approval_resolved",
    "stream_delta",
    "error",
    "done",
];

/// Serialize one terminal turn into its AG-UI frames.
///
/// Exactly one `done` closes the stream; its `reason` is the turn's own status vocabulary, so a
/// client never has to infer the outcome from the absence of a frame.
pub fn frames(turn_id: Uuid, meta: &TurnMeta) -> Vec<Value> {
    let mut out = Vec::new();
    for (index, call) in meta.tool_calls.iter().enumerate() {
        let id = call
            .invocation_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| format!("{turn_id}:{index}"));
        out.push(json!({
            "type": "tool_call",
            "id": id,
            "name": call.action,
            "input": Value::Null,
        }));
        if call.outcome == "ok" {
            out.push(json!({
                "type": "tool_result",
                "id": id,
                "output": Value::Null,
            }));
        } else {
            out.push(json!({
                "type": "tool_error",
                "id": id,
                "error": {
                    "code": call.outcome.trim_start_matches("error:"),
                    "message": format!("{} failed: {}", call.action, call.outcome),
                },
            }));
        }
    }
    if let Some(approval_id) = meta.approval_id {
        out.push(approval_pending(approval_id, meta));
    }
    if let Some(error) = &meta.error {
        out.push(error_frame(error));
    }
    out.push(json!({
        "type": "done",
        "reason": done_reason(meta.status),
    }));
    out
}

/// `approval_pending`: the proposal card's frame. `actionId` and `approvalId` are both the gate a
/// decision closes — the conveyor's proposal id *is* its approval id (S10-D2).
pub fn approval_pending(approval_id: Uuid, meta: &TurnMeta) -> Value {
    let summary = meta
        .tool_calls
        .last()
        .map(|call| call.action.clone())
        .unwrap_or_default();
    json!({
        "type": "approval_pending",
        "actionId": approval_id,
        "approvalId": approval_id,
        "summary": summary,
    })
}

/// `approval_resolved`: emitted when a decision lands, by the channel that serializes approval events.
pub fn approval_resolved(approval_id: Uuid, approved: bool) -> Value {
    json!({
        "type": "approval_resolved",
        "actionId": approval_id,
        "status": if approved { "approved" } else { "rejected" },
    })
}

/// `stream_delta`: one chunk of assistant text. The native stream carries whole turns, so a caller
/// that emits deltas builds them here — the framing is shared, the cadence is not.
pub fn stream_delta(id: impl Into<String>, delta: impl Into<String>) -> Value {
    json!({ "type": "stream_delta", "id": id.into(), "delta": delta.into() })
}

/// `error`: the problem a failed turn ended with.
pub fn error_frame(error: &TurnError) -> Value {
    json!({
        "type": "error",
        "code": error.kind.trim_start_matches("/problems/"),
        "message": error.detail,
    })
}

fn done_reason(status: TurnStatus) -> &'static str {
    match status {
        TurnStatus::Completed | TurnStatus::Proposed => "complete",
        TurnStatus::Failed | TurnStatus::Refused => "error",
        TurnStatus::Interrupted | TurnStatus::Streaming => "interrupted",
    }
}

/// One tool call's frame pair, exposed for callers that frame as they run rather than at the end.
pub fn tool_frames(call: &ToolCallRecord, turn_id: Uuid, index: usize) -> (Value, Value) {
    let id = call
        .invocation_id
        .map(|id| id.to_string())
        .unwrap_or_else(|| format!("{turn_id}:{index}"));
    let call_frame = json!({
        "type": "tool_call",
        "id": id,
        "name": call.action,
        "input": Value::Null,
    });
    let result_frame = if call.outcome == "ok" {
        json!({ "type": "tool_result", "id": id, "output": Value::Null })
    } else {
        json!({
            "type": "tool_error",
            "id": id,
            "error": {
                "code": call.outcome.trim_start_matches("error:"),
                "message": format!("{} failed: {}", call.action, call.outcome),
            },
        })
    };
    (call_frame, result_frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use conveyor_domain::copilot::ModelRun;

    fn meta(tool_calls: Vec<ToolCallRecord>, status: TurnStatus) -> TurnMeta {
        TurnMeta {
            status,
            model: Some(ModelRun {
                action: "completions.create".to_owned(),
                model: "test".to_owned(),
                request_id: None,
            }),
            tool_calls,
            error: None,
            approval_id: None,
            surface: None,
            position_id: None,
            queue: None,
        }
    }

    #[test]
    fn the_vocabulary_is_frs_eight_and_nothing_else() {
        assert_eq!(TYPES.len(), 8);
        let frames = frames(
            Uuid::nil(),
            &meta(
                vec![ToolCallRecord {
                    action: "cards.move".to_owned(),
                    invocation_id: Some(Uuid::nil()),
                    outcome: "ok".to_owned(),
                }],
                TurnStatus::Completed,
            ),
        );
        for frame in &frames {
            let kind = frame["type"].as_str().expect("a type");
            assert!(TYPES.contains(&kind), "unknown frame type {kind}");
        }
        // Exactly one done, always last.
        assert_eq!(
            frames
                .iter()
                .filter(|frame| frame["type"] == "done")
                .count(),
            1
        );
        assert_eq!(frames.last().expect("a frame")["type"], "done");
    }

    #[test]
    fn a_proposed_turn_carries_approval_pending_and_completes() {
        let mut meta = meta(Vec::new(), TurnStatus::Proposed);
        let approval = Uuid::nil();
        meta.approval_id = Some(approval);
        let frames = frames(Uuid::nil(), &meta);
        let pending = frames
            .iter()
            .find(|frame| frame["type"] == "approval_pending")
            .expect("a pending frame");
        assert_eq!(pending["approvalId"], approval.to_string());
        assert_eq!(frames.last().expect("a frame")["reason"], "complete");
    }

    #[test]
    fn a_failed_turn_carries_error_and_ends_with_error() {
        let mut meta = meta(Vec::new(), TurnStatus::Failed);
        meta.error = Some(TurnError {
            kind: "/problems/inference-unavailable".to_owned(),
            status: 503,
            detail: "the router is not configured".to_owned(),
        });
        let frames = frames(Uuid::nil(), &meta);
        let error = frames
            .iter()
            .find(|frame| frame["type"] == "error")
            .expect("an error frame");
        assert_eq!(error["code"], "inference-unavailable");
        assert_eq!(frames.last().expect("a frame")["reason"], "error");
    }
}
