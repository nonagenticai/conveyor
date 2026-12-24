//! A project-start run's first `agent.run` step passes the run spend-budget gate with the
//! validated ceiling `start_project_tx` supplies (#2925).
//!
//! One test per binary: `CONVEYOR_EXTERNAL_INFERENCE_URL` is process-global, so a second test
//! in this binary would inherit this one's stub URL.
//!
//! `cargo test -p conveyor-actions --test project_start_budget`.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const START_CARD_TYPE: &str = "project_start_request_analysis";
const START_PROCESS_KEY: &str = "project_start_request_analysis.READY";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

/// A stub router that answers every model call with one text turn.
async fn stub_router() -> (String, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let state = calls.clone();
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(move |axum::Json(_body): axum::Json<Value>| {
            let state = state.clone();
            async move {
                state.fetch_add(1, Ordering::SeqCst);
                axum::Json(json!({
                    "id": "chatcmpl-start-budget",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "analysis complete"},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 7}
                }))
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

/// One active capability and its one active `process_agent` executor bound to the start process.
async fn seed_start_executor(pg: &support::Pg, seeded: &support::Seeded) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (capability_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.start.budget', 'Start budget', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let (agent_id,): (Uuid,) = sqlx::query_as(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, process_key, status, model_ref, prompt_ref,
              params, allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'agent', 'process_agent', $3, 'active',
                 'test-model', 'agent@1', '{}'::jsonb, ARRAY['workflows.list'], 4, 60)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(START_PROCESS_KEY)
    .fetch_one(&mut *tx)
    .await
    .expect("insert executor");
    tx.commit().await.expect("commit");
    (agent_id, capability_id)
}

/// @verify=PSB.5 — the start process's first `agent.run` step passes `enforce_run_budget` with
/// the ceiling `start_project_tx` puts on the run inputs, and succeeds against a stub model.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn project_start_agent_step_passes_the_spend_budget_gate() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache_for(seeded.tenant);
    let running = support::Running::start(&pg).await;
    let (base, calls) = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;

    // The project is created before the start process exists, so its start is pending.
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Start budget agent {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");

    let sop = support::publish_sop(
        &running,
        &format!("start-budget-sop-{}", Uuid::now_v7().simple()),
    )
    .await;
    let (agent_id, capability_id) = seed_start_executor(&pg, &seeded).await;
    let (status, created_process) = running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": START_PROCESS_KEY,
                "title": "Project start request analysis",
                "card_type_code": START_CARD_TYPE,
                "steps": [{
                    "kind": "agent",
                    "action": "agent.run",
                    "process_agent_id": agent_id.to_string(),
                    "procedure_id": sop,
                    "input_template": {
                        "model": "test-model",
                        "messages": [{"role": "user", "content": "go"}],
                        "max_turns": 4
                    }
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created_process}");
    let process_id = text(output(&created_process), "id");

    let mut bind = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope bind");
    sqlx::query("UPDATE process SET capability_id = $1 WHERE id = $2")
        .bind(capability_id)
        .bind(Uuid::parse_str(&process_id).expect("process id"))
        .execute(&mut *bind)
        .await
        .expect("bind capability");
    bind.commit().await.expect("commit bind");

    let (status, published) = running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{published}");

    let (status, executed) = running
        .invoke(
            "projects.execute",
            TOKEN,
            json!({"project_id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{executed}");
    let run_id = text(output(&executed), "id");
    let run_uuid = Uuid::parse_str(&run_id).expect("run id");

    let inputs: Value =
        sqlx::query_scalar("SELECT inputs FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(run_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the start run inputs");
    assert_eq!(
        inputs["limits"]["cost_budget_usd"].as_f64(),
        Some(conveyor_actions::board::projects::DEFAULT_PROJECT_START_COST_BUDGET_USD),
        "the start run declares its spend ceiling: {inputs}"
    );

    let step = conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
        1,
        1,
    )
    .await;
    if let Err(failure) = step {
        panic!("the start agent step failed: {}", failure.message);
    }

    let (status, action, error): (String, String, Option<String>) = sqlx::query_as(
        "SELECT status, action, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = 1 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(run_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the start step row");
    assert_eq!(status, "succeeded", "step error: {error:?}");
    assert_eq!(action, "agent.run");
    assert!(error.is_none(), "the step records no refusal: {error:?}");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "one stub model call");

    let invocations: Vec<(String, String)> = sqlx::query_as(
        "SELECT action, outcome FROM action_invocation
          WHERE tenant_id = $1 AND trace_id = $2 ORDER BY created_at, action",
    )
    .bind(seeded.tenant_id)
    .bind(format!("run:{run_id}"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("the run invocations");
    assert!(
        invocations
            .iter()
            .any(|(action, outcome)| action == "inference.chat" && outcome == "ok"),
        "the start run bought its model call through the budget gate: {invocations:?}"
    );
    running.shutdown().await;
}
