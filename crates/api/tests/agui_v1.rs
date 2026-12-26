// @verify=AGUI.1.1 — completed_turn_emits_deterministic_message_and_run_finished
// @verify=AGUI.1.2 — failed_turn_closes_with_terminal_run_error
// @verify=AGUI.2.1 — state_snapshot_names_conversation_surface_and_cursor
// @verify=AGUI.2.2 — state_snapshot_without_surface_invents_nothing
// @verify=AGUI.5.1 — full_event_sequence_is_ordered
// @verify=AGUI.5.2 — activity_snapshot_only_for_changed_surfaces
// @verify=AGUI.6.1 — run_agent_input_maps_to_turn
// @verify=AGUI.6.2 — version_selector_chooses_v1_and_legacy_is_default
// @verify=AGUI.7.1 — frames_never_contain_reasoning_or_tool_payloads
// @verify=AGUI.7.2 — control_chars_are_stripped_from_text_and_error
// @verify=AGUI.7.3 — large_body_is_chunked_under_frame_cap
// @verify=AGUI.8.1 — serialization_is_deterministic_across_calls
//! AG-UI 1.0 serialization (issue #3767, P1/P2/P5/P6/P7/P8).
//!
//! Pure golden tests of the v1 serializer beside `agui::frames`: deterministic message ids,
//! the state snapshot with real ids, the ordered event sequence, the leakage guard, control
//! character stripping, content chunking and retry-stable output. The route tests map a standard
//! `RunAgentInput` and prove the explicit selector leaves the legacy default response untouched.

use crate::copilot;

use conveyor_api::copilot::agui::{self, SurfaceActions, V1Input};
use conveyor_domain::copilot::{
    ModelRun, SurfaceRef, ToolCallRecord, TurnError, TurnMeta, TurnStatus,
};
use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

fn uuid(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("a fixture uuid")
}

fn meta(status: TurnStatus) -> TurnMeta {
    TurnMeta {
        status,
        ..TurnMeta::default()
    }
}

fn snapshot(frames: &[Value]) -> Value {
    frames
        .iter()
        .find(|frame| frame["type"] == "STATE_SNAPSHOT")
        .expect("a STATE_SNAPSHOT")["snapshot"]
        .clone()
}

fn content(frames: &[Value]) -> String {
    frames
        .iter()
        .filter(|frame| frame["type"] == "TEXT_MESSAGE_CONTENT")
        .filter_map(|frame| frame["delta"].as_str())
        .collect()
}

fn types(frames: &[Value]) -> Vec<&str> {
    frames
        .iter()
        .filter_map(|frame| frame["type"].as_str())
        .collect()
}

#[test]
fn completed_turn_emits_deterministic_message_and_run_finished() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let mut meta = meta(TurnStatus::Completed);
    meta.model = Some(ModelRun {
        action: "completions.create".to_owned(),
        model: "test-model".to_owned(),
        request_id: Some("req-1".to_owned()),
    });
    let input = V1Input {
        conversation_id: "conv-1",
        ..V1Input::default()
    };
    let body = "Hello from the copilot.";
    let frames = agui::v1_frames(turn_id, &meta, body, &input);

    let message_id = format!("msg-{turn_id}");
    let message_types: Vec<&str> = frames
        .iter()
        .filter(|frame| frame["messageId"].as_str() == Some(message_id.as_str()))
        .filter_map(|frame| frame["type"].as_str())
        .collect();
    assert!(message_types.len() >= 3, "{message_types:?}");
    assert_eq!(message_types[0], "TEXT_MESSAGE_START");
    assert_eq!(message_types[message_types.len() - 1], "TEXT_MESSAGE_END");
    assert!(
        message_types[1..message_types.len() - 1]
            .iter()
            .all(|kind| *kind == "TEXT_MESSAGE_CONTENT"),
        "{message_types:?}"
    );
    assert_eq!(content(&frames), body);

    let terminal: Vec<&str> = types(&frames)
        .into_iter()
        .filter(|kind| matches!(*kind, "RUN_FINISHED" | "RUN_ERROR"))
        .collect();
    assert_eq!(terminal, ["RUN_FINISHED"]);
    assert_eq!(frames.last().expect("a frame")["type"], "RUN_FINISHED");
}

#[test]
fn failed_turn_closes_with_terminal_run_error() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let mut meta = meta(TurnStatus::Failed);
    meta.error = Some(TurnError {
        kind: "/problems/inference-unavailable".to_owned(),
        status: 503,
        detail: "the router is not configured".to_owned(),
    });
    let input = V1Input {
        conversation_id: "conv-1",
        ..V1Input::default()
    };
    let frames = agui::v1_frames(turn_id, &meta, "the router is not configured", &input);

    let last = frames.last().expect("a frame");
    assert_eq!(last["type"], "RUN_ERROR");
    assert_eq!(last["code"], "inference_unavailable");
    assert_eq!(last["detail"], "the router is not configured");
    assert!(
        agui::ERROR_CODES.contains(&last["code"].as_str().expect("a code")),
        "the code belongs to the closed vocabulary"
    );
    assert!(frames.iter().all(|frame| frame["type"] != "RUN_FINISHED"));
}

#[test]
fn state_snapshot_names_conversation_surface_and_cursor() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let subject_id = uuid("0197a0c0-7000-7000-8000-0000000000bb");
    let surface_id = format!("intake:project_request:{subject_id}");
    let mut meta = meta(TurnStatus::Completed);
    meta.surface = Some(SurfaceRef {
        surface_id: surface_id.clone(),
        kind: "intake".to_owned(),
        subject_kind: "project_request".to_owned(),
        subject_id,
    });
    meta.tool_calls = vec![ToolCallRecord {
        action: "surfaces.show".to_owned(),
        invocation_id: Some(uuid("0197a0c0-7000-7000-8000-0000000000cc")),
        outcome: "ok".to_owned(),
    }];
    let actions = [SurfaceActions {
        surface_id: surface_id.clone(),
        actions: vec!["submit".to_owned(), "feedback".to_owned()],
    }];
    let citations = [json!({"title": "Intake brief"})];
    let input = V1Input {
        conversation_id: "C",
        actions: &actions,
        citations: &citations,
        ..V1Input::default()
    };
    let frames = agui::v1_frames(turn_id, &meta, "Here is the surface.", &input);

    let snapshots: Vec<&Value> = frames
        .iter()
        .filter(|frame| frame["type"] == "STATE_SNAPSHOT")
        .collect();
    assert_eq!(snapshots.len(), 1);
    let snapshot = &snapshots[0]["snapshot"];
    assert_eq!(snapshot["conversationId"], "C");
    assert_eq!(snapshot["surfaceId"], surface_id);
    assert!(
        snapshot["surfaceIds"]
            .as_array()
            .expect("surface ids")
            .iter()
            .any(|id| id.as_str() == Some(surface_id.as_str()))
    );
    let names: Vec<&str> = snapshot["actions"]
        .as_array()
        .expect("declared actions")
        .iter()
        .filter_map(|action| action["name"].as_str())
        .collect();
    assert!(names.contains(&"submit"), "{names:?}");
    assert!(names.contains(&"feedback"), "{names:?}");
    assert!(
        snapshot["cursor"]
            .as_str()
            .is_some_and(|cursor| !cursor.is_empty()),
        "{snapshot}"
    );
    assert_eq!(snapshot["citations"][0]["title"], "Intake brief");

    let tool_frames: Vec<&Value> = frames
        .iter()
        .filter(|frame| {
            frame["type"]
                .as_str()
                .is_some_and(|kind| kind.starts_with("TOOL_CALL_"))
        })
        .collect();
    assert!(!tool_frames.is_empty());
    for frame in tool_frames {
        assert!(frame.get("input").is_none_or(Value::is_null), "{frame}");
        assert!(frame.get("output").is_none_or(Value::is_null), "{frame}");
        if frame["type"] == "TOOL_CALL_ARGS" {
            assert!(frame["delta"].is_null(), "{frame}");
        }
    }
}

#[test]
fn state_snapshot_without_surface_invents_nothing() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let meta = meta(TurnStatus::Completed);
    let input = V1Input {
        conversation_id: "C",
        ..V1Input::default()
    };
    let frames = agui::v1_frames(turn_id, &meta, "Done.", &input);

    let snapshot = snapshot(&frames);
    assert_eq!(snapshot["conversationId"], "C");
    assert!(
        snapshot["cursor"]
            .as_str()
            .is_some_and(|cursor| !cursor.is_empty()),
        "{snapshot}"
    );
    assert!(snapshot.get("surfaceId").is_none(), "{snapshot}");
    assert!(snapshot.get("surfaceIds").is_none(), "{snapshot}");
    assert!(snapshot.get("actions").is_none(), "{snapshot}");
    assert_eq!(frames.last().expect("a frame")["type"], "RUN_FINISHED");
}

#[test]
fn full_event_sequence_is_ordered() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let subject_id = uuid("0197a0c0-7000-7000-8000-0000000000bb");
    let surface_id = format!("intake:project_request:{subject_id}");
    let mut meta = meta(TurnStatus::Completed);
    meta.surface = Some(SurfaceRef {
        surface_id: surface_id.clone(),
        kind: "intake".to_owned(),
        subject_kind: "project_request".to_owned(),
        subject_id,
    });
    let actions = [SurfaceActions {
        surface_id: surface_id.clone(),
        actions: vec!["submit".to_owned()],
    }];
    let input = V1Input {
        conversation_id: "C",
        actions: &actions,
        ..V1Input::default()
    };
    let frames = agui::v1_frames(turn_id, &meta, "Done.", &input);
    let kinds = types(&frames);

    assert_eq!(kinds[0], "RUN_STARTED");
    assert_eq!(kinds[1], "STATE_SNAPSHOT");
    assert_eq!(
        kinds
            .iter()
            .filter(|kind| **kind == "STATE_SNAPSHOT")
            .count(),
        1
    );
    let start = kinds
        .iter()
        .position(|kind| *kind == "TEXT_MESSAGE_START")
        .expect("a message start");
    let content = kinds
        .iter()
        .position(|kind| *kind == "TEXT_MESSAGE_CONTENT")
        .expect("a message content");
    let end = kinds
        .iter()
        .position(|kind| *kind == "TEXT_MESSAGE_END")
        .expect("a message end");
    let finished = kinds
        .iter()
        .position(|kind| *kind == "RUN_FINISHED")
        .expect("a run finish");
    assert!(start < content && content < end && end < finished);
    assert_eq!(finished, kinds.len() - 1, "{kinds:?}");
    assert_eq!(
        kinds
            .iter()
            .filter(|kind| matches!(**kind, "RUN_FINISHED" | "RUN_ERROR"))
            .count(),
        1
    );

    let snapshot = snapshot(&frames);
    assert_eq!(snapshot["conversationId"], "C");
    assert_eq!(snapshot["surfaceId"], surface_id);
    assert_eq!(snapshot["actions"][0]["name"], "submit");
    assert!(
        snapshot["cursor"]
            .as_str()
            .is_some_and(|cursor| !cursor.is_empty())
    );
}

#[test]
fn activity_snapshot_only_for_changed_surfaces() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let subject_id = uuid("0197a0c0-7000-7000-8000-0000000000bb");
    let surface_id = format!("intake:project_request:{subject_id}");
    let mut meta = meta(TurnStatus::Completed);
    meta.surface = Some(SurfaceRef {
        surface_id,
        kind: "intake".to_owned(),
        subject_kind: "project_request".to_owned(),
        subject_id,
    });
    meta.tool_calls = vec![ToolCallRecord {
        action: "surfaces.show".to_owned(),
        invocation_id: None,
        outcome: "ok".to_owned(),
    }];
    let unchanged_input = V1Input {
        conversation_id: "C",
        surface_changed: false,
        ..V1Input::default()
    };
    let changed_input = V1Input {
        conversation_id: "C",
        surface_changed: true,
        ..V1Input::default()
    };
    let unchanged = agui::v1_frames(turn_id, &meta, "Done.", &unchanged_input);
    let changed = agui::v1_frames(turn_id, &meta, "Done.", &changed_input);

    let activity_count = |frames: &[Value]| {
        frames
            .iter()
            .filter(|frame| frame["type"] == "ACTIVITY_SNAPSHOT")
            .count()
    };
    assert_eq!(activity_count(&unchanged), 0);
    assert_eq!(activity_count(&changed), 1);

    for frames in [&unchanged, &changed] {
        assert_eq!(
            types(frames)
                .into_iter()
                .filter(|kind| *kind == "TOOL_CALL_START")
                .count(),
            1
        );
        let args = frames
            .iter()
            .find(|frame| frame["type"] == "TOOL_CALL_ARGS")
            .expect("tool call args");
        assert!(args["delta"].is_null(), "{args}");
        for frame in frames.iter().filter(|frame| {
            frame["type"]
                .as_str()
                .is_some_and(|kind| kind.starts_with("TOOL_CALL_"))
        }) {
            assert!(frame.get("input").is_none_or(Value::is_null), "{frame}");
            assert!(frame.get("output").is_none_or(Value::is_null), "{frame}");
            assert!(frame.get("args").is_none_or(Value::is_null), "{frame}");
        }
    }
}

#[test]
fn frames_never_contain_reasoning_or_tool_payloads() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let reasoning = "INTERNAL_REASONING_TRACE_9f3a";
    let system_prompt = "SYSTEM_PROMPT_FRAGMENT_7c2b";
    let payload = "RAW_TOOL_PAYLOAD_secret_payload";
    let withheld = [reasoning, system_prompt, payload];
    let input = V1Input {
        conversation_id: "conv-1",
        withheld: &withheld,
        ..V1Input::default()
    };

    let mut failed = meta(TurnStatus::Failed);
    failed.error = Some(TurnError {
        kind: "/problems/inference-unavailable".to_owned(),
        status: 503,
        detail: format!(
            "failed while {reasoning}; {system_prompt}; {payload}; {}",
            "detail ".repeat(120)
        ),
    });
    failed.tool_calls = vec![ToolCallRecord {
        action: "cards.move".to_owned(),
        invocation_id: None,
        outcome: "ok".to_owned(),
    }];
    let frames = agui::v1_frames(turn_id, &failed, "unused", &input);
    for frame in &frames {
        let serialized = serde_json::to_string(frame).expect("serialize");
        assert!(!serialized.contains(reasoning), "{serialized}");
        assert!(!serialized.contains(system_prompt), "{serialized}");
        assert!(!serialized.contains(payload), "{serialized}");
    }
    let last = frames.last().expect("a frame");
    assert_eq!(last["type"], "RUN_ERROR");
    let detail = last["detail"].as_str().expect("a detail");
    assert!(detail.chars().count() <= agui::ERROR_DETAIL_CAP, "{detail}");
    assert!(detail.contains("[redacted]"), "{detail}");

    let completed = meta(TurnStatus::Completed);
    let body = format!("<think>{reasoning} {system_prompt}</think>Visible answer.");
    let frames = agui::v1_frames(turn_id, &completed, &body, &input);
    assert_eq!(content(&frames), "Visible answer.");
    for frame in &frames {
        let serialized = serde_json::to_string(frame).expect("serialize");
        assert!(!serialized.contains(reasoning), "{serialized}");
        assert!(!serialized.contains(system_prompt), "{serialized}");
        assert!(!serialized.contains(payload), "{serialized}");
    }
}

#[test]
fn control_chars_are_stripped_from_text_and_error() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let body = "a\u{0001}b\nc\td\u{0007}e\u{007f}f\u{0085}g\u{2028}h\u{2029}i";
    let citations = [json!({"title": "t\u{0001}itle"})];
    let input = V1Input {
        conversation_id: "C\u{0007}1",
        citations: &citations,
        ..V1Input::default()
    };
    let completed = meta(TurnStatus::Completed);
    let frames = agui::v1_frames(turn_id, &completed, body, &input);
    let joined = content(&frames);
    assert_eq!(joined, "ab\nc\tdefghi");
    assert!(joined.contains('\n') && joined.contains('\t'));
    let snapshot = snapshot(&frames);
    assert_eq!(snapshot["conversationId"], "C1");
    assert_eq!(snapshot["citations"][0]["title"], "title");

    let mut failed = meta(TurnStatus::Failed);
    failed.error = Some(TurnError {
        kind: "/problems/inference-unavailable".to_owned(),
        status: 503,
        detail: "bad\u{0002}\nline\t\u{007f}\u{0085}\u{2028}\u{2029}end".to_owned(),
    });
    let error_frames = agui::v1_frames(turn_id, &failed, "", &input);
    let detail = error_frames.last().expect("a frame")["detail"]
        .as_str()
        .expect("a detail");
    assert_eq!(detail, "bad\nline\tend");

    for frame in frames.iter().chain(error_frames.iter()) {
        let serialized = serde_json::to_string(frame).expect("serialize");
        serde_json::from_str::<Value>(&serialized).expect("valid JSON");
        for banned in [
            '\u{0001}', '\u{0002}', '\u{0007}', '\u{007f}', '\u{0085}', '\u{2028}', '\u{2029}',
        ] {
            assert!(!serialized.contains(banned), "{banned:?} in {serialized}");
        }
    }
}

#[test]
fn large_body_is_chunked_under_frame_cap() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let body = ["The quick brown fox jumps over the lazy dog."; 200].join("\n");
    let input = V1Input {
        conversation_id: "conv-1",
        ..V1Input::default()
    };
    let frames = agui::v1_frames(turn_id, &meta(TurnStatus::Completed), &body, &input);
    let content_frames: Vec<&Value> = frames
        .iter()
        .filter(|frame| frame["type"] == "TEXT_MESSAGE_CONTENT")
        .collect();
    assert!(content_frames.len() > 1, "a long body must chunk");
    for frame in &content_frames {
        let serialized = serde_json::to_string(frame).expect("serialize");
        assert!(
            serialized.len() <= agui::V1_FRAME_CAP,
            "a content frame is {} bytes, over the {} cap",
            serialized.len(),
            agui::V1_FRAME_CAP
        );
    }
    assert_eq!(content(&frames), body);
}

#[test]
fn serialization_is_deterministic_across_calls() {
    let turn_id = uuid("0197a0c0-7000-7000-8000-0000000000aa");
    let subject_id = uuid("0197a0c0-7000-7000-8000-0000000000bb");
    let surface_id = format!("intake:project_request:{subject_id}");
    let mut meta = meta(TurnStatus::Completed);
    meta.surface = Some(SurfaceRef {
        surface_id: surface_id.clone(),
        kind: "intake".to_owned(),
        subject_kind: "project_request".to_owned(),
        subject_id,
    });
    let input = V1Input {
        conversation_id: "C",
        surface_changed: false,
        ..V1Input::default()
    };
    let first = agui::v1_frames(turn_id, &meta, "Deterministic.", &input);
    let second = agui::v1_frames(turn_id, &meta, "Deterministic.", &input);
    assert_eq!(
        serde_json::to_string(&first).expect("serialize"),
        serde_json::to_string(&second).expect("serialize")
    );
    let cursor = snapshot(&first)["cursor"]
        .as_str()
        .expect("cursor")
        .to_owned();
    assert_eq!(cursor, snapshot(&second)["cursor"].as_str().unwrap_or(""));

    let changed_input = V1Input {
        conversation_id: "C",
        surface_changed: true,
        ..V1Input::default()
    };
    let changed = agui::v1_frames(turn_id, &meta, "Deterministic.", &changed_input);
    let changed_cursor = snapshot(&changed)["cursor"]
        .as_str()
        .expect("cursor")
        .to_owned();
    assert_ne!(cursor, changed_cursor);

    let mut other_meta = meta.clone();
    other_meta.surface = Some(SurfaceRef {
        surface_id: format!("outputs:project:{subject_id}"),
        kind: "outputs".to_owned(),
        subject_kind: "project".to_owned(),
        subject_id,
    });
    let other = agui::v1_frames(turn_id, &other_meta, "Deterministic.", &input);
    let other_cursor = snapshot(&other)["cursor"]
        .as_str()
        .expect("cursor")
        .to_owned();
    assert_ne!(cursor, other_cursor);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn run_agent_input_maps_to_turn() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let conversation = copilot::conversation(&running, "dev:alice").await;
    model.text("Mapped reply.");

    let (status, body) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/turns?agui=1"),
            Some("dev:alice"),
            &[],
            Some(json!({
                "threadId": "thread-1",
                "runId": "r-1",
                "messages": [
                    {"role": "system", "content": "be concise"},
                    {"role": "user", "content": [
                        {"type": "text", "text": "the last "},
                        {"type": "text", "text": "user message"},
                        {"type": "text", "text": "hidden thought", "thought": true}
                    ]}
                ]
            })),
        )
        .await;
    assert_eq!(status, 200, "a RunAgentInput turn: {body}");
    assert_eq!(body[0]["type"], "RUN_STARTED", "{body}");
    assert_eq!(body[0]["threadId"], "thread-1", "{body}");
    assert_eq!(body[0]["runId"], "r-1", "{body}");
    let start = body
        .as_array()
        .expect("an event array")
        .iter()
        .find(|event| event["type"] == "TEXT_MESSAGE_START")
        .expect("a message start");
    assert_eq!(start["messageId"], "msg-r-1", "{body}");
    assert_eq!(content(body.as_array().expect("events")), "Mapped reply.");

    let page = copilot::turns(&running, "dev:alice", conversation).await;
    assert_eq!(page["items"][0]["role"], "user", "{page}");
    assert_eq!(page["items"][0]["body"], "the last user message", "{page}");
    assert_eq!(page["items"][1]["body"], "Mapped reply.", "{page}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn version_selector_chooses_v1_and_legacy_is_default() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let run_input = json!({
        "threadId": "thread-1",
        "runId": "r-1",
        "messages": [{"role": "user", "content": "hello"}],
    });

    // ?agui=1 selects the standard AG-UI 1.0 sequence.
    let selected = copilot::conversation(&running, "dev:alice").await;
    model.text("Selected reply.");
    let (status, selected_body) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{selected}/turns?agui=1"),
            Some("dev:alice"),
            &[],
            Some(run_input.clone()),
        )
        .await;
    assert_eq!(status, 200, "{selected_body}");
    let selected_types = types(selected_body.as_array().expect("an event array"));
    assert_eq!(selected_types[0], "RUN_STARTED");
    assert_eq!(
        *selected_types.last().expect("a terminal event"),
        "RUN_FINISHED"
    );
    assert!(selected_types.contains(&"TEXT_MESSAGE_CONTENT"));
    assert!(
        selected_body
            .as_array()
            .expect("events")
            .iter()
            .any(|event| event["type"] == "TEXT_MESSAGE_START" && event["messageId"] == "msg-r-1"),
        "{selected_body}"
    );

    // Without the v1 selector the same RunAgentInput gets the legacy eight-type golden frames
    // byte for byte.
    let legacy = copilot::conversation(&running, "dev:alice").await;
    model.text("Legacy reply.");
    let (status, legacy_body) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{legacy}/turns"),
            Some("dev:alice"),
            &[],
            Some(run_input),
        )
        .await;
    assert_eq!(status, 200, "{legacy_body}");
    let golden = json!([{"type": "done", "reason": "complete"}]);
    assert_eq!(
        serde_json::to_string(&legacy_body).expect("serialize"),
        serde_json::to_string(&golden).expect("serialize"),
        "the legacy frames stay byte-for-byte the golden frames"
    );

    // The Accept media type also selects v1.
    let accept = copilot::conversation(&running, "dev:alice").await;
    model.text("Accept reply.");
    let (status, accept_body) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{accept}/turns"),
            Some("dev:alice"),
            &[("accept", agui::AGUI_V1_MEDIA_TYPE)],
            Some(json!({"body": "hello"})),
        )
        .await;
    assert_eq!(status, 200, "{accept_body}");
    let accept_types = types(accept_body.as_array().expect("an event array"));
    assert_eq!(accept_types[0], "RUN_STARTED");
    assert_eq!(
        *accept_types.last().expect("a terminal event"),
        "RUN_FINISHED"
    );
}
