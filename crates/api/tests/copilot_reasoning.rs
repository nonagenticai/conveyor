// @verify=AGUI.4.1 — think_trace_and_reasoning_prefix_are_stripped
// @verify=AGUI.4.2 — reasoning_only_reply_fails_with_terminal_run_error
// @verify=AGUI.4.3 — planning_prelude_only_dropped_from_first_paragraph
// @verify=AGUI.4.4 — tool_call_reply_allows_empty_content
// @verify=AGUI.8.2 — every_status_ends_with_one_terminal_event
// @verify=AGUI.9.1 — content_parts_filter_thought_and_join_text
// @verify=AGUI.9.2 — repeated_and_unclosed_think_blocks_strip_to_empty
//! Reasoning-safe copilot replies and fail-closed empty replies (issue #3767, P4/P8/P9).
//!
//! `parse_answer` reads `content` (string or OpenAI content-part array) and `reasoning_content`/
//! `reasoning`; the cleaner drops repeated case-insensitive `<think>` blocks (an unclosed block
//! is all reasoning), a reasoning-identical prefix only when the trace ends a statement or is
//! long, and a planning prelude from the first paragraph only. An empty or reasoning-only reply
//! fails the turn as `assistant_empty` / `assistant_reasoning_only`, and the AG-UI v1 stream
//! closes with a terminal `RUN_ERROR` carrying that code.

use crate::copilot;

use conveyor_api::copilot::agui;
use conveyor_api::copilot::turns::parse_answer;
use conveyor_domain::copilot::{TurnError, TurnMeta, TurnStatus};
use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("a fixture uuid")
}

fn answer_message(message: Value) -> Value {
    json!({
        "output": {
            "model": "stub-model",
            "choices": [{"message": message}],
        }
    })
}

fn meta(status: TurnStatus) -> TurnMeta {
    TurnMeta {
        status,
        ..TurnMeta::default()
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn think_trace_and_reasoning_prefix_are_stripped() {
    let trace = "The user is asking about the board and I should respond with the current status.";
    let content = format!(
        "<think>first draft</think><THINK>second draft</THINK>\n{trace}\n\nVisible answer."
    );
    let parsed = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": content,
        "reasoning_content": trace,
    })))
    .expect("a cleaned answer");
    assert_eq!(parsed.content, "Visible answer.");

    // The stored turn carries only the cleaned body.
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let conversation = copilot::conversation(&running, "dev:alice").await;
    model.push(json!({
        "model": "stub-model",
        "choices": [{
            "message": {
                "role": "assistant",
                "content": format!(
                    "<think>first draft</think><THINK>second draft</THINK>\n{trace}\n\nVisible answer."
                ),
                "reasoning_content": trace,
            }
        }],
    }));
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "status?").await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["turn"]["body"], "Visible answer.", "{body}");
    let page = copilot::turns(&running, "dev:alice", conversation).await;
    assert_eq!(page["items"][1]["body"], "Visible answer.", "{page}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reasoning_only_reply_fails_with_terminal_run_error() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let trace = "The user is asking about pricing. I should respond with the pricing page.";
    model.push(json!({
        "model": "stub-model",
        "choices": [{
            "message": {
                "role": "assistant",
                "content": trace,
                "reasoning_content": trace,
            }
        }],
    }));
    let (status, body) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/turns?agui=1"),
            Some("dev:alice"),
            &[],
            Some(json!({"body": "how much?"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let last = body
        .as_array()
        .expect("an event array")
        .last()
        .expect("a terminal event");
    assert_eq!(last["type"], "RUN_ERROR", "{body}");
    assert_eq!(last["code"], "assistant_reasoning_only", "{body}");
    assert!(
        body.as_array()
            .expect("events")
            .iter()
            .all(|event| event["type"] != "RUN_FINISHED"),
        "{body}"
    );
    let page = copilot::turns(&running, "dev:alice", conversation).await;
    assert_eq!(page["items"][1]["meta"]["status"], "failed", "{page}");
    assert_eq!(
        page["items"][1]["meta"]["error"]["type"], "/problems/assistant_reasoning_only",
        "{page}"
    );

    let empty_conversation = copilot::conversation(&running, "dev:alice").await;
    model.push(json!({
        "model": "stub-model",
        "choices": [{
            "message": {"role": "assistant", "content": ""}
        }],
    }));
    let (status, body) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{empty_conversation}/turns?agui=1"),
            Some("dev:alice"),
            &[],
            Some(json!({"body": "anything there?"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let last = body
        .as_array()
        .expect("an event array")
        .last()
        .expect("a terminal event");
    assert_eq!(last["type"], "RUN_ERROR", "{body}");
    assert_eq!(last["code"], "assistant_empty", "{body}");
    let page = copilot::turns(&running, "dev:alice", empty_conversation).await;
    assert_eq!(page["items"][1]["meta"]["status"], "failed", "{page}");
    assert_eq!(
        page["items"][1]["meta"]["error"]["type"], "/problems/assistant_empty",
        "{page}"
    );
}

#[test]
fn planning_prelude_only_dropped_from_first_paragraph() {
    let prelude = "The user is asking about refunds. I should respond with the returns policy.";
    let parsed = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": format!("{prelude}\n\nYou can return an item within 30 days."),
    })))
    .expect("a cleaned answer");
    assert_eq!(parsed.content, "You can return an item within 30 days.");

    // A planning phrase inside a later paragraph of a real answer is preserved.
    let answer = format!("You can return an item within 30 days.\n\n{prelude}");
    let parsed = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": answer,
    })))
    .expect("the real answer is kept");
    assert_eq!(parsed.content, answer);

    // A planning-only single paragraph is no reply.
    let error = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": prelude,
    })))
    .expect_err("planning-only text is reasoning");
    assert_eq!(error.code, "assistant_reasoning_only");
    assert_eq!(error.status, 422);
}

#[test]
fn tool_call_reply_allows_empty_content() {
    let parsed = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": "",
        "tool_calls": [{
            "id": "call-1",
            "type": "function",
            "function": {"name": "cards.get", "arguments": "{}"}
        }]
    })))
    .expect("a tool-call reply parses with empty content");
    assert_eq!(parsed.tool_calls.len(), 1);
    assert_eq!(parsed.tool_calls[0].name, "cards.get");
    assert!(parsed.content.is_empty());

    let parsed = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": [
            {"type": "text", "text": "Visible "},
            {"type": "text", "text": "hidden thought", "thought": true},
            {"type": "text", "text": "answer"}
        ]
    })))
    .expect("the text parts are joined");
    assert_eq!(parsed.content, "Visible answer");
}

#[test]
fn every_status_ends_with_one_terminal_event() {
    let mut failed = meta(TurnStatus::Failed);
    failed.error = Some(TurnError {
        kind: "/problems/inference-unavailable".to_owned(),
        status: 503,
        detail: "the router is not configured".to_owned(),
    });
    let mut refused = meta(TurnStatus::Refused);
    refused.error = Some(TurnError {
        kind: "/problems/copilot-refused".to_owned(),
        status: 422,
        detail: "the turn was refused".to_owned(),
    });
    let mut empty_reply = meta(TurnStatus::Failed);
    empty_reply.error = Some(TurnError {
        kind: "/problems/assistant_empty".to_owned(),
        status: 422,
        detail: "the model returned an empty reply".to_owned(),
    });
    let mut reasoning_only = meta(TurnStatus::Failed);
    reasoning_only.error = Some(TurnError {
        kind: "/problems/assistant_reasoning_only".to_owned(),
        status: 422,
        detail: "the model returned only reasoning".to_owned(),
    });

    let cases: Vec<(&str, TurnMeta, &str)> = vec![
        ("completed", meta(TurnStatus::Completed), "Done."),
        ("proposed", meta(TurnStatus::Proposed), "Proposed action."),
        ("failed", failed, "unused"),
        ("refused", refused, "unused"),
        ("interrupted", meta(TurnStatus::Interrupted), "unused"),
        ("empty", empty_reply, "unused"),
        ("reasoning_only", reasoning_only, "unused"),
        ("completed_empty", meta(TurnStatus::Completed), ""),
    ];
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let input = agui::V1Input {
        conversation_id: "C",
        ..agui::V1Input::default()
    };
    for (name, meta, body) in cases {
        let frames = agui::v1_frames(turn_id, &meta, body, &input);
        let terminals: Vec<&Value> = frames
            .iter()
            .filter(|frame| matches!(frame["type"].as_str(), Some("RUN_FINISHED" | "RUN_ERROR")))
            .collect();
        assert_eq!(
            terminals.len(),
            1,
            "{name}: exactly one terminal event: {frames:?}"
        );
        let last = frames.last().expect("a frame");
        assert_eq!(
            last["type"], terminals[0]["type"],
            "{name}: the terminal is last"
        );
        match last["type"].as_str() {
            Some("RUN_FINISHED") => {
                assert_eq!(
                    last["result"]["status"],
                    meta.status.as_str(),
                    "{name}: the result names the status"
                );
            }
            Some("RUN_ERROR") => {
                let code = last["code"].as_str().expect("a code");
                assert!(
                    agui::ERROR_CODES.contains(&code),
                    "{name}: {code} is not in the closed vocabulary"
                );
                assert!(
                    last["detail"]
                        .as_str()
                        .is_some_and(|detail| !detail.is_empty()),
                    "{name}: a detail"
                );
            }
            other => panic!("{name}: unexpected terminal {other:?}"),
        }
    }
}

#[test]
fn content_parts_filter_thought_and_join_text() {
    let parsed = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": [
            {"type": "text", "text": "Hello "},
            {"type": "text", "text": "internal reasoning", "thought": true},
            {"type": "text", "text": "world"}
        ]
    })))
    .expect("content parts parse");
    assert_eq!(parsed.content, "Hello world");
    assert!(!parsed.content.contains("internal reasoning"));
}

#[test]
fn repeated_and_unclosed_think_blocks_strip_to_empty() {
    let parsed = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": "<THINK>one</THINK><think>two</think>Visible answer.",
    })))
    .expect("closed lead blocks are stripped");
    assert_eq!(parsed.content, "Visible answer.");

    for content in [
        "<THINK>one</THINK><think>two</think>",
        "<think>unclosed reasoning",
        "<think>closed</think><think>unclosed",
    ] {
        let error = parse_answer(&answer_message(json!({
            "role": "assistant",
            "content": content,
        })))
        .expect_err("unclosed or reasoning-only content fails closed");
        assert_eq!(error.code, "assistant_reasoning_only", "{content}");
        assert_eq!(error.status, 422, "{content}");
    }
    let error = parse_answer(&answer_message(json!({
        "role": "assistant",
        "content": "   ",
    })))
    .expect_err("an empty reply fails closed");
    assert_eq!(error.code, "assistant_empty");
    assert_eq!(error.status, 422);
}
