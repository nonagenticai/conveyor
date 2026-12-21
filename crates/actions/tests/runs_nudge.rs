//! conveyor#1259 P3.1–P3.3 — stop and the pause-inject-resume nudge
//! (`docs/design/GEMBA-WALK-PRESENCE.md` §3–§4).
//!
//! Stop is the existing `runs.cancel`; the new part is the executor observing it at a step or
//! tool boundary. A nudge is one `run_nudge` row, refused `409 run_not_live` on a finished run;
//! the executor reads the status and the pending nudges together at the top of its loop,
//! injects each message as a steering user turn, marks it `injected`, and only then takes the
//! next call. The stubbed inference router blocks its first call so a nudge and a cancel are
//! both issued **while a call is in flight** — the proof that neither interrupts it.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn fixture() -> (support::Pg, support::kata::Anchor, support::Running) {
    let pg = support::Pg::fresh().await;
    let anchor = support::kata::anchor(&pg).await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    (pg, anchor, running)
}

async fn board_and_lane(running: &support::Running) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("Nudge {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (_, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    let board_id = text(&output(&view)["boards"][0], "id");
    let (_, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, board_id: &str, lane_id: &str) -> String {
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": board_id,
                "list_id": lane_id,
                "name": format!("Nudge card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    text(output(&card), "id")
}

async fn create_run(
    running: &support::Running,
    card_id: &str,
    anchor: &support::kata::Anchor,
) -> String {
    let (status, body) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({
                "card_id": card_id,
                "job_binding_id": anchor.binding_id,
                "release_hash": anchor.release_hash,
                // A model-calling run needs its declared spend ceiling (§7.5, D45).
                "inputs": {"limits": {"cost_budget_usd": 5.0}},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "runs.create: {body}");
    text(output(&body), "id")
}

async fn start_run(running: &support::Running, run_id: &str) {
    let (status, started) = running
        .invoke(
            "runs.start",
            "dev:alice",
            json!({"id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.start: {started}");
    assert_eq!(output(&started)["status"], "running");
}

/// Lease the run's driving job exactly as a worker's claim would: `working` is the lease.
async fn claim_run_job(pg: &support::Pg, tenant: conveyor_domain::TenantId, run_id: &str) {
    let want = format!("run:{run_id}");
    for _ in 0..10 {
        let job = conveyor_store::jobs::claim_with(&pg.runtime, tenant, 60, Some(&["run.execute"]))
            .await
            .expect("claim a run.execute job");
        let Some(job) = job else {
            panic!("no run.execute job to claim for {want}");
        };
        if job.dedupe_key == want {
            return;
        }
    }
    panic!("never claimed {want}");
}

async fn read_presence(running: &support::Running) -> Value {
    let (status, body) = running
        .invoke("presence.list", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "presence.list: {body}");
    output(&body).clone()
}

async fn nudge(running: &support::Running, run_id: &str, message: &str) -> (u16, Value) {
    running
        .invoke(
            "runs.nudge",
            "dev:alice",
            json!({"run_id": run_id, "message": message}),
            None,
            None,
            None,
        )
        .await
}

/// The steering message every nudge test sends.
const NUDGE: &str = "steer left: keep the change to the list action";

/// The explicit `agent.run` step input an unbound caller drives (CONTRACT §17).
fn agent_input() -> Value {
    json!({
        "model": "test-model",
        "messages": [
            {"role": "system", "content": "you are a test"},
            {"role": "user", "content": "go"}
        ],
        "tools": [{
            "type": "function",
            "function": {"name": "workflows.list", "parameters": {"type": "object"}}
        }],
        "max_turns": 4
    })
}

fn run_step_task(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    run_id: Uuid,
) -> tokio::task::JoinHandle<
    Result<conveyor_actions::workflow::agent::AgentRunOut, conveyor_actions::invoke::ActionError>,
> {
    let pool = pg.runtime.clone();
    let input = agent_input();
    tokio::spawn(async move {
        conveyor_actions::workflow::agent::run_step(
            &pool, tenant, run_id, None, None, "conveyor", None, 0, &input,
        )
        .await
    })
}

/// Serialises the tests that bind the process-global `CONVEYOR_EXTERNAL_INFERENCE_URL`.
static STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A stub inference router whose first call announces itself and waits for release.
///
/// `first_is_tool_call` chooses what the released first call answers: a tool call (so the loop
/// has a boundary after it, which is where a nudge is applied) or a final text (so a cancel
/// issued during the call is observed at the next boundary before any further call).
#[derive(Clone)]
struct Stub {
    calls: Arc<AtomicUsize>,
    bodies: Arc<Mutex<Vec<Value>>>,
    first_started: Arc<tokio::sync::Notify>,
    release_first: Arc<tokio::sync::Notify>,
    first_is_tool_call: bool,
}

impl Stub {
    fn new(first_is_tool_call: bool) -> Stub {
        Stub {
            calls: Arc::new(AtomicUsize::new(0)),
            bodies: Arc::new(Mutex::new(Vec::new())),
            first_started: Arc::new(tokio::sync::Notify::new()),
            release_first: Arc::new(tokio::sync::Notify::new()),
            first_is_tool_call,
        }
    }

    async fn serve(&self) -> String {
        let state = self.clone();
        let app = axum::Router::new().route(
            "/api/chat/completions",
            axum::routing::post(move |axum::Json(body): axum::Json<Value>| {
                let state = state.clone();
                async move {
                    let call = state.calls.fetch_add(1, Ordering::SeqCst);
                    state
                        .bodies
                        .lock()
                        .expect("stub bodies")
                        .push(body);
                    if call == 0 {
                        state.first_started.notify_one();
                        state.release_first.notified().await;
                        if state.first_is_tool_call {
                            return axum::Json(json!({
                                "id": "chatcmpl-1",
                                "choices": [{
                                    "index": 0,
                                    "message": {
                                        "role": "assistant",
                                        "content": null,
                                        "tool_calls": [{
                                            "id": "call-1",
                                            "type": "function",
                                            "function": {"name": "workflows.list", "arguments": "{}"}
                                        }]
                                    },
                                    "finish_reason": "tool_calls"
                                }],
                                "usage": {"total_tokens": 5}
                            }));
                        }
                        return axum::Json(json!({
                            "id": "chatcmpl-1",
                            "choices": [{
                                "index": 0,
                                "message": {"role": "assistant", "content": "answered before the stop"},
                                "finish_reason": "stop"
                            }],
                            "usage": {"total_tokens": 5}
                        }));
                    }
                    axum::Json(json!({
                        "id": "chatcmpl-2",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "steered and done"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"total_tokens": 7}
                    }))
                }
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the stub router");
        let base = format!("http://{}", listener.local_addr().expect("addr"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        base
    }
}

fn messages(value: &Value) -> String {
    value["messages"].to_string()
}

/// P3.1 — stop cancels the run and the presence read reports it finished.
#[tokio::test]
async fn stop_cancels_the_run_and_presence_reports_it_finished() {
    let (pg, anchor, running) = fixture().await;
    let (board_id, lane_id) = board_and_lane(&running).await;
    let card = create_card(&running, &board_id, &lane_id).await;
    let run = create_run(&running, &card, &anchor).await;
    claim_run_job(&pg, anchor.seeded.tenant, &run).await;
    start_run(&running, &run).await;

    let before = read_presence(&running).await;
    let item = before["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(|item| item["run_id"] == run.as_str())
        .unwrap_or_else(|| panic!("the running run is listed: {before}"));
    assert_eq!(item["status"], "running", "{item}");
    assert_eq!(
        item["working"], true,
        "the driving lease makes the run working: {item}"
    );

    let (status, cancelled) = running
        .invoke(
            "runs.cancel",
            "dev:alice",
            json!({"id": run, "reason": "player stop"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.cancel: {cancelled}");
    assert_eq!(output(&cancelled)["status"], "cancelled");

    // Presence lists live runs only: a cancelled run is finished, so it leaves the read.
    let after = read_presence(&running).await;
    assert!(
        after["items"]
            .as_array()
            .expect("items")
            .iter()
            .all(|item| item["run_id"] != run.as_str()),
        "a cancelled run is finished, not live: {after}"
    );

    // ...and the stream pointer carries the finish, with the lease no longer making it work.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, anchor.seeded.tenant)
        .await
        .expect("scope the event read");
    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND topic = $2 AND type = 'presence.changed'
            AND aggregate_id = $3
          ORDER BY seq DESC LIMIT 1",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(format!("presence:{}", anchor.seeded.tenant_id))
    .bind(Uuid::parse_str(&run).expect("run uuid"))
    .fetch_one(&mut *tx)
    .await
    .expect("the presence pointer");
    tx.commit().await.expect("commit the event read");
    assert_eq!(payload["status"], "cancelled", "{payload}");
    assert_eq!(payload["working"], false, "{payload}");

    running.shutdown().await;
}

/// P3.2 — a nudge pauses the loop at the next boundary, injects the message and resumes.
#[tokio::test]
async fn a_nudge_pauses_at_the_boundary_injects_and_resumes() {
    let _stubs = STUBS.lock().await;
    let (pg, anchor, running) = fixture().await;
    let stub = Stub::new(true);
    let base = stub.serve().await;
    support::register_service_endpoint(&pg, anchor.seeded.tenant, "llm_medium", &base, None).await;

    let (board_id, lane_id) = board_and_lane(&running).await;
    let card = create_card(&running, &board_id, &lane_id).await;
    let run = create_run(&running, &card, &anchor).await;
    start_run(&running, &run).await;
    let run_uuid = Uuid::parse_str(&run).expect("run uuid");
    let task = run_step_task(&pg, anchor.seeded.tenant, run_uuid);

    // The first model call is in flight; the nudge lands inside it and must not interrupt it.
    tokio::time::timeout(Duration::from_secs(30), stub.first_started.notified())
        .await
        .expect("the first model call started");
    let (status, body) = nudge(&running, &run, NUDGE).await;
    assert_eq!(status, 200, "runs.nudge: {body}");
    let accepted = output(&body);
    assert_eq!(accepted["status"], "pending", "{accepted}");
    assert_eq!(accepted["message"], NUDGE, "{accepted}");
    let nudge_id = Uuid::parse_str(&text(accepted, "id")).expect("nudge uuid");

    stub.release_first.notify_one();
    let out = tokio::time::timeout(Duration::from_secs(30), task)
        .await
        .expect("the executor resumes and finishes")
        .expect("the task joins")
        .expect("run_step");
    assert_eq!(
        out.output, "steered and done",
        "the model acted on the nudge"
    );
    assert_eq!(out.turns, 2, "the pause resumes into a second turn");

    let bodies = stub.bodies.lock().expect("stub bodies").clone();
    assert_eq!(
        bodies.len(),
        2,
        "one call before the nudge, one after: {bodies:?}"
    );
    assert!(
        !messages(&bodies[0]).contains(NUDGE),
        "the in-flight call cannot see a nudge that has not landed: {}",
        messages(&bodies[0])
    );
    let resumed = &bodies[1];
    let steering = resumed["messages"]
        .as_array()
        .expect("messages")
        .iter()
        .find(|message| {
            message["role"] == "user"
                && message["content"]
                    .as_str()
                    .is_some_and(|content| content.contains(NUDGE))
        })
        .unwrap_or_else(|| panic!("the resumed call carries the steering turn: {resumed}"));
    assert_eq!(steering["role"], "user", "{steering}");

    // The row moved pending -> injected with its instant, in the same transaction as the apply.
    let mut tx = conveyor_store::begin_scoped(&pg.runtime, anchor.seeded.tenant)
        .await
        .expect("scope the nudge read");
    let (state, has_instant): (String, bool) = sqlx::query_as(
        "SELECT status, injected_at IS NOT NULL
           FROM run_nudge WHERE tenant_id = $1 AND id = $2",
    )
    .bind(anchor.seeded.tenant_id)
    .bind(nudge_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the nudge row");
    tx.commit().await.expect("commit the nudge read");
    assert_eq!(state, "injected");
    assert!(has_instant, "an injected nudge records its instant");

    running.shutdown().await;
}

/// P3.3 — a nudge to a finished run is refused with its state named, and writes no row.
#[tokio::test]
async fn a_nudge_to_a_finished_run_is_refused_with_its_state_named() {
    let (pg, anchor, running) = fixture().await;
    let (board_id, lane_id) = board_and_lane(&running).await;
    let card = create_card(&running, &board_id, &lane_id).await;
    let run = create_run(&running, &card, &anchor).await;
    start_run(&running, &run).await;

    let (status, finished) = running
        .invoke(
            "runs.finish",
            "dev:alice",
            json!({"id": run, "outcome": "succeeded"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.finish: {finished}");
    assert_eq!(output(&finished)["status"], "succeeded");

    let (status, refusal) = nudge(&running, &run, NUDGE).await;
    assert_eq!(status, 409, "a finished run is refused: {refusal}");
    assert_eq!(refusal["type"], "run_not_live", "{refusal}");
    let detail = refusal["detail"]
        .as_str()
        .unwrap_or_else(|| panic!("detail: {refusal}"));
    assert!(
        detail.contains("succeeded"),
        "the refusal names the state: {detail}"
    );
    assert!(detail.contains(&run), "the refusal names the run: {detail}");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, anchor.seeded.tenant)
        .await
        .expect("scope the count");
    let written: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run_nudge WHERE tenant_id = $1 AND run_id = $2")
            .bind(anchor.seeded.tenant_id)
            .bind(Uuid::parse_str(&run).expect("run uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("count the nudges");
    tx.commit().await.expect("commit the count");
    assert_eq!(written, 0, "a refused nudge writes no row");

    running.shutdown().await;
}

/// The message bound from design §4: 2,000 characters, one message per call.
#[tokio::test]
async fn a_nudge_message_is_bounded_to_two_thousand_characters() {
    let (_pg, anchor, running) = fixture().await;
    let (board_id, lane_id) = board_and_lane(&running).await;
    let card = create_card(&running, &board_id, &lane_id).await;
    let run = create_run(&running, &card, &anchor).await;
    start_run(&running, &run).await;

    let too_long = "x".repeat(2_001);
    let (status, refusal) = nudge(&running, &run, &too_long).await;
    assert_eq!(status, 422, "2,001 characters is refused: {refusal}");
    assert_eq!(refusal["errors"][0]["field"], "message", "{refusal}");
    assert_eq!(refusal["errors"][0]["code"], "invalid_value", "{refusal}");

    let at_bound = "y".repeat(2_000);
    let (status, accepted) = nudge(&running, &run, &at_bound).await;
    assert_eq!(status, 200, "2,000 characters is accepted: {accepted}");
    assert_eq!(output(&accepted)["message"], at_bound);

    running.shutdown().await;
}

/// P3.1 (executor half) — a cancel issued during an in-flight call stops the loop at the next
/// boundary: the call finishes, no further call is made, and the step reports `run_not_live`.
#[tokio::test]
async fn a_stop_is_observed_at_the_boundary_before_the_next_call() {
    let _stubs = STUBS.lock().await;
    let (pg, anchor, running) = fixture().await;
    let stub = Stub::new(false);
    let base = stub.serve().await;
    support::register_service_endpoint(&pg, anchor.seeded.tenant, "llm_medium", &base, None).await;

    let (board_id, lane_id) = board_and_lane(&running).await;
    let card = create_card(&running, &board_id, &lane_id).await;
    let run = create_run(&running, &card, &anchor).await;
    start_run(&running, &run).await;
    let run_uuid = Uuid::parse_str(&run).expect("run uuid");
    let task = run_step_task(&pg, anchor.seeded.tenant, run_uuid);

    tokio::time::timeout(Duration::from_secs(30), stub.first_started.notified())
        .await
        .expect("the first model call started");
    // Stop while the call is in flight: the call is allowed to finish, the next one never starts.
    let (status, cancelled) = running
        .invoke(
            "runs.cancel",
            "dev:alice",
            json!({"id": run, "reason": "player stop"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.cancel: {cancelled}");
    stub.release_first.notify_one();

    let error = tokio::time::timeout(Duration::from_secs(30), task)
        .await
        .expect("the executor stops at the boundary")
        .expect("the task joins")
        .expect_err("the executor must not report a finished step on a cancelled run");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "run_not_live");
    assert!(
        error.detail.contains("cancelled"),
        "the stop names the state: {}",
        error.detail
    );
    assert_eq!(
        stub.calls.load(Ordering::SeqCst),
        1,
        "no model call follows the stop"
    );

    running.shutdown().await;
}
