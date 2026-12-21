//! conveyor#2359 P9 — a long tool call reports bounded progress.
//!
//! `cargo test -p conveyor-actions --test tool_progress`
//!
//! @verify=PROGRESS.1 — `progress_is_capped_and_ordered`: a destination streams 25 progress
//! frames and then keeps the connection open; the call exceeds its tool timeout, the broker
//! answers the unchanged 202/resume body, and at most 20 ordered `tool.progress` events are on
//! the run's topic.
//!
//! `progress_frames_do_not_alter_the_completion`: the same frames interleaved with a normal SSE
//! completion leave the assembled document exactly as a frame-less stream would.
//!
//! `tasks_meta_surfaces_progress`: the events are on the run's topic, so the existing MCP
//! `_meta.events` and the `tools.progress` read both surface them.

use crate::support;

use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Response;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use tokio_stream::{Stream, StreamExt};
use uuid::Uuid;

/// Serialises every test that binds the process-global `CONVEYOR_EXTERNAL_INFERENCE_URL`.
static ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The SSE body a test's destination answers, and whether it holds the connection open after it.
#[derive(Clone)]
struct StubState {
    hits: Arc<AtomicUsize>,
    frames: Arc<Vec<String>>,
    hang: bool,
}

async fn answer(State(state): State<StubState>) -> Response {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let chunks: Vec<Result<bytes::Bytes, std::io::Error>> = state
        .frames
        .iter()
        .map(|frame| Ok(bytes::Bytes::from(frame.clone())))
        .collect();
    type Chunks = Pin<Box<dyn Stream<Item = Result<bytes::Bytes, std::io::Error>> + Send>>;
    let stream: Chunks = if state.hang {
        // After the frames, keep the connection open so the broker's tool timeout is what ends
        // the call. The sender is held by a sleeper that outlives the test's call.
        let (tx, rx) = tokio::sync::mpsc::channel(1);
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(30)).await;
            drop(tx);
        });
        Box::pin(tokio_stream::iter(chunks).chain(tokio_stream::wrappers::ReceiverStream::new(rx)))
    } else {
        Box::pin(tokio_stream::iter(chunks))
    };
    Response::builder()
        .status(StatusCode::OK)
        .header("content-type", "text/event-stream")
        .body(Body::from_stream(stream))
        .expect("an SSE response")
}

struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
    task: tokio::task::JoinHandle<()>,
}

impl Stub {
    async fn start(frames: Vec<String>, hang: bool) -> Stub {
        let state = StubState {
            hits: Arc::new(AtomicUsize::new(0)),
            frames: Arc::new(frames),
            hang,
        };
        let hits = state.hits.clone();
        let app = axum::Router::new()
            .route("/api/chat/completions", axum::routing::post(answer))
            .with_state(state);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the model stub");
        let addr = listener.local_addr().expect("stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
            task,
        }
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

impl Drop for Stub {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// A project and a running run, the binding's first-class target.
async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("PROGRESS-{}", Uuid::now_v7().simple()))
    .bind("Long-call progress")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the run");
    run_id
}

/// One published model tool whose handler is the streaming `inference.chat`, and a run binding.
async fn seed_model_tool(
    pg: &support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    timeout_secs: i32,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'model', 1, 'model toolkit', 'inference', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    let tool_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'chat', $3, 'write', $4, 'inference.chat', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(json!({"type": "object", "additionalProperties": true}))
    .bind(timeout_secs)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
         VALUES ($1, $2, $3, 'write', true)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(toolkit_id)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the tool fixture");
    tool_id
}

fn call_document(run_id: Uuid) -> Value {
    json!({
        "run_id": run_id,
        "tool": "model.chat",
        "input": {
            "model": "stub",
            "messages": [{"role": "user", "content": "hi"}]
        }
    })
}

/// A progress frame as the destination would stream it.
fn progress_frame(step: usize) -> String {
    format!("data: {{\"progress\": {{\"step\": {step}}}}}\n\n")
}

/// The completion chunks a normal (frame-bearing) answer carries.
fn completion_frames() -> Vec<String> {
    vec![
        "data: {\"id\":\"chatcmpl-p9\",\"object\":\"chat.completion.chunk\",\
         \"created\":1,\"model\":\"stub\",\"choices\":[{\"index\":0,\
         \"delta\":{\"role\":\"assistant\",\"content\":\"hello\"}}]}\n\n"
            .to_owned(),
        "data: {\"id\":\"chatcmpl-p9\",\"choices\":[{\"index\":0,\
         \"delta\":{},\"finish_reason\":\"stop\"}]}\n\n"
            .to_owned(),
        "data: [DONE]\n\n".to_owned(),
    ]
}

/// `(type, payload)` of every event on a run's topic, oldest first.
async fn run_events(pg: &support::Pg, tenant: TenantId, run_id: Uuid) -> Vec<(String, Value)> {
    sqlx::query_as(
        "SELECT type, payload FROM event
          WHERE tenant_id = $1 AND topic = $2
          ORDER BY seq",
    )
    .bind(tenant.as_uuid())
    .bind(format!("run:{run_id}"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the run's events")
}

// @verify=PROGRESS.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn progress_is_capped_and_ordered() {
    let _guard = ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // 25 frames, far beyond the cap; the destination then holds the stream open.
    let frames: Vec<String> = (0..25).map(progress_frame).collect();
    let stub = Stub::start(frames, true).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None).await;

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_model_tool(&pg, seeded.tenant, run_id, 1).await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            call_document(run_id),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 202, "the call exceeds its timeout: {body}");
    assert!(
        body.get("resume_token").and_then(Value::as_str).is_some(),
        "the 202 body still carries its resume_token: {body}"
    );
    assert!(stub.hits() >= 1, "the destination was called: {body}");

    let events = run_events(&pg, seeded.tenant, run_id).await;
    assert_eq!(
        events.len(),
        20,
        "at most 20 progress events, and all 25 frames were counted: {events:?}"
    );
    for (index, (event_type, payload)) in events.iter().enumerate() {
        assert_eq!(event_type, "tool.progress", "event {index}: {payload}");
        assert_eq!(
            payload["sequence"].as_u64(),
            Some(index as u64),
            "events are ordered by arrival: {events:?}"
        );
        assert_eq!(
            payload["progress"]["step"].as_u64(),
            Some(index as u64),
            "the first 20 frames, in order: {events:?}"
        );
    }

    // The typed read surfaces the same events.
    let (status, read) = running
        .invoke(
            "tools.progress",
            "dev:alice",
            json!({"run_id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "tools.progress: {read}");
    let output = read.get("output").unwrap_or(&read);
    assert_eq!(
        output["events"].as_array().map(Vec::len),
        Some(20),
        "tools.progress returns the bounded set: {read}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn progress_frames_do_not_alter_the_completion() {
    let _guard = ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // Progress frames interleaved with a normal answer: the fold must ignore them.
    let mut frames = Vec::new();
    for (index, completion) in completion_frames().into_iter().enumerate() {
        if index < 2 {
            frames.push(progress_frame(index));
        }
        frames.push(completion);
    }
    let stub = Stub::start(frames, false).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None).await;

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_model_tool(&pg, seeded.tenant, run_id, 30).await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            call_document(run_id),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the streamed answer completed: {body}");
    // A successful internal action wraps its document under `output`; the broker's 202 does not.
    let answer = body.get("output").unwrap_or(&body);
    assert_eq!(
        answer["choices"][0]["message"]["content"], "hello",
        "the assembled completion is unchanged: {body}"
    );
    assert_eq!(
        answer["choices"][0]["finish_reason"], "stop",
        "the fold kept the terminal reason: {body}"
    );
    assert_eq!(
        answer["choices"].as_array().map(Vec::len),
        Some(1),
        "a progress frame never becomes a choice: {body}"
    );

    // The frames are still reported on the run's topic, beside the unchanged answer.
    let events = run_events(&pg, seeded.tenant, run_id).await;
    assert_eq!(events.len(), 2, "{events:?}");
    assert!(events.iter().all(|(kind, _)| kind == "tool.progress"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tasks_meta_surfaces_progress() {
    let _guard = ENV.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // Two progress frames beside a normal answer: a frame-only stream assembles to a failed call,
    // so the fixture carries the completion the frames sit beside.
    let mut frames: Vec<String> = (0..2).map(progress_frame).collect();
    frames.extend(completion_frames());
    let stub = Stub::start(frames, false).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &stub.base, None).await;

    let run_id = seed_run(&pg, seeded.tenant).await;
    seed_model_tool(&pg, seeded.tenant, run_id, 30).await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            call_document(run_id),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the progress-bearing call: {body}");

    let mut mcp = support::Mcp::connect_with_capabilities(
        &running,
        "dev:alice",
        json!({"extensions": {"io.modelcontextprotocol/tasks": {}}}),
    )
    .await;
    let envelope = mcp
        .raw("tasks/get", json!({"taskId": run_id.to_string()}))
        .await;
    let view = envelope
        .get("result")
        .cloned()
        .unwrap_or_else(|| panic!("tasks/get failed: {envelope}"));
    let events = view["_meta"]["ai.nonagentic/conveyor"]["events"]
        .as_array()
        .unwrap_or_else(|| panic!("tasks/get carries the run's events: {view}"));
    assert!(
        events.iter().any(|event| event["type"] == "tool.progress"),
        "the MCP task meta surfaces the progress: {view}"
    );
}
