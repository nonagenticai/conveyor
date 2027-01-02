//! #1859 AGENTDECIDE.2 — a process step run by its capability agent decides a gate, and the
//! decision records `decided_by_kind='agent'`, never `service`.
//!
//! The agent's own `app_user` (kind `agent`, minted by the store's `ensure_agent_principal_tx`)
//! is the principal `agent_actor` resolves and `agent.run` records on every model and tool call.
//! This test drives the loop through a stub router whose first turn calls `approvals.decide` on a
//! gate the tenant's policy declares agent-decidable, then asserts the written decision.
//!
//! One test per binary: `CONVEYOR_EXTERNAL_INFERENCE_URL` is process-global.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const PROCESS_KEY: &str = "dev-agent-decides";
const AGENT_KEY: &str = "agent";
/// The tenant declares this gate agent-decidable; the policy row below is the authorisation.
const GATE: &str = "baseline";

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// A project with its template board and that board's `active` lane.
async fn board_and_lane(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({"title": format!("Agent decides {}", Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    (project_id, board_id, text(&lane["list"], "id"))
}

async fn create_card(running: &support::Running, board: &str, lane: &str) -> String {
    let (status, created) = running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": board,
                "list_id": lane,
                "name": format!("Card {}", Uuid::now_v7().simple()),
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    text(output(&created), "id")
}

/// One active capability and its one active executor, whose only tool is `approvals.decide`.
///
/// The executor's own `app_user` is minted by the store path the catalogue seeder uses, so
/// `agent.run` resolves it as the actor (kind `agent`) rather than falling back to the tenant's
/// service actor. That fallback is exactly the `service` attribution this test must not see.
async fn seed_executor(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.agent.decides', 'Agent decides', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, process_key, status, model_ref, prompt_ref,
              params, allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, $3, 'process_agent', $4, 'active',
                 'test-model', 'agent@1', '{}'::jsonb, ARRAY['approvals.decide'], 4, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(AGENT_KEY)
    .bind(PROCESS_KEY)
    .fetch_one(&mut *tx)
    .await
    .expect("insert executor");
    tx.commit().await.expect("commit");
    // Mint the agent's own principal through the store's one mint, not a raw INSERT.
    let mut conn = pg.owner.acquire().await.expect("owner connection");
    conveyor_store::identity::ensure_agent_principal_tx(&mut conn, seeded.tenant, AGENT_KEY)
        .await
        .expect("mint the agent principal");
    (agent_id, capability_id)
}

async fn bind_capability(
    pg: &support::Pg,
    seeded: &support::Seeded,
    process: &str,
    capability: Uuid,
) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    sqlx::query("UPDATE process SET capability_id = $1 WHERE id = $2")
        .bind(capability)
        .bind(Uuid::parse_str(process).expect("process id"))
        .execute(&mut *tx)
        .await
        .expect("bind capability");
    tx.commit().await.expect("commit");
}

/// A one-step process whose step is an `agent` step bound to `agent_id`.
async fn created_process(running: &support::Running, sop: &str, agent_id: &str) -> String {
    let (status, body) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": PROCESS_KEY,
                "title": "Process dev-agent-decides",
                "steps": [{
                    "kind": "agent",
                    "action": "agent.run",
                    "process_agent_id": agent_id,
                    "procedure_id": sop,
                    "input_template": {
                        "model": "test-model",
                        "messages": [{"role": "user", "content": "decide the gate"}],
                        "max_turns": 4
                    }
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

async fn publish_process(running: &support::Running, process: &str) {
    let (status, published) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");
}

async fn start(running: &support::Running, card: &str) -> String {
    let (status, body) = running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({
                "card_id": card,
                "process_key": PROCESS_KEY,
                "inputs": {"limits": {"cost_budget_usd": 5.0}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "id")
}

/// Pose a question gate and declare it agent-decidable.
async fn request_agent_decidable_gate(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
    project_id: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "approvals.request",
            TOKEN,
            json!({
                "project_id": project_id,
                "gate": GATE,
                "kind": "question",
                "description": "May the agent approve this baseline?",
                "proposed_answer": "yes",
                "allowed_decisions": ["approve", "reject"],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let approval_id = text(output(&body), "id");
    // The gate judges the project's baseline, and the record names who took it.
    sqlx::query(
        "INSERT INTO project_baseline (tenant_id, project_id, kind, snapshot, taken_by)
         VALUES ($1, $2::uuid, 'scope', '{}'::jsonb, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("record the baseline");
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the gate-policy write");
    sqlx::query(
        "INSERT INTO approval_policy
             (tenant_id, action, approval, self_approval, approver_kind, conditions, updated_by)
         VALUES ($1, $2, 'required', 'forbidden', 'agent',
                 '{\"agent_role\": \"quality\"}'::jsonb, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(GATE)
    .bind(seeded.user_id)
    .execute(&mut *tx)
    .await
    .expect("declare the gate agent-decidable");
    tx.commit().await.expect("commit the gate policy");
    approval_id
}

/// A stub router whose first turn calls `approvals.decide` and whose second answers with text.
async fn stub_router(approval_id: &str) -> (String, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let state = calls.clone();
    let approval = approval_id.to_owned();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(_body): axum::Json<Value>| {
            let state = state.clone();
            let approval = approval.clone();
            async move {
                let n = state.fetch_add(1, Ordering::SeqCst);
                if n == 0 {
                    let arguments = json!({
                        "approval_id": approval,
                        "decision": "approve",
                        "note": "the capability agent approves",
                    })
                    .to_string();
                    axum::Json(json!({
                        "id": "chatcmpl-1",
                        "choices": [{
                            "index": 0,
                            "message": {
                                "role": "assistant",
                                "content": null,
                                "tool_calls": [{
                                    "id": "call-1",
                                    "type": "function",
                                    "function": {"name": "approvals.decide", "arguments": arguments}
                                }]
                            },
                            "finish_reason": "tool_calls"
                        }],
                        "usage": {"total_tokens": 5}
                    }))
                } else {
                    axum::Json(json!({
                        "id": "chatcmpl-2",
                        "choices": [{
                            "index": 0,
                            "message": {"role": "assistant", "content": "the gate is decided"},
                            "finish_reason": "stop"
                        }],
                        "usage": {"total_tokens": 7}
                    }))
                }
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, calls)
}

async fn execute(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
    attempt: i32,
) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        attempt,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position}/{attempt} failed: {}", failure.message));
}

/// @verify=AGENTDECIDE.2 — a process step run by its seeded capability agent decides a gate and
/// the written decision records `decided_by_kind='agent'`, never `service`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_capability_agent_decides_a_gate_as_an_agent() {
    let (pg, running, seeded) = fixture().await;
    let (project_id, board, lane) = board_and_lane(&running).await;
    let card = create_card(&running, &board, &lane).await;
    let sop = support::publish_sop(&running, PROCESS_KEY).await;
    let (agent, capability) = seed_executor(&pg, &seeded).await;
    let process = created_process(&running, &sop, &agent.to_string()).await;
    bind_capability(&pg, &seeded, &process, capability).await;
    publish_process(&running, &process).await;
    let approval_id = request_agent_decidable_gate(&pg, &running, &seeded, &project_id).await;
    let (base, calls) = stub_router(&approval_id).await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;
    let run = start(&running, &card).await;

    execute(&pg, &seeded, &run, 1, 1).await;

    let (status, out, error): (String, Value, Option<String>) = sqlx::query_as(
        "SELECT status, output, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("step row");
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(out["tool_calls"][0]["name"], "approvals.decide");
    assert_eq!(out["tool_calls"][0]["is_error"], false, "{out}");
    assert_eq!(calls.load(Ordering::SeqCst), 2, "two model calls");

    // The decision the agent's tool call wrote. Its kind is derived from the actor the loop
    // resolved; the whole point of #1859 is that this is `agent`, never `service`.
    let decided_by_kind: String = {
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scoped tx");
        let kind = sqlx::query_scalar(
            "SELECT decided_by_kind FROM approval_decision
              WHERE tenant_id = $1 AND approval_id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&approval_id).expect("approval id"))
        .fetch_one(&mut *tx)
        .await
        .expect("the decision row");
        tx.commit().await.expect("commit");
        kind
    };
    assert_eq!(
        decided_by_kind, "agent",
        "a capability agent's decision records the agent kind"
    );
}
