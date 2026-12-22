//! S16 W7 — a call's prompt identity is the COMPILED text's hash, never the request's.
//!
//! The compiler hashes the rendered system text; invocation used to hash the whole messages
//! array and write that into `inference_call.prompt_sha256`. These assertions pin the two
//! identities apart and prove the recipe is the tenant's row (an edit changes the hash), which
//! is what makes the copilot and the audit agree on one identity.

use crate::support;

use serde_json::json;

#[tokio::test]
async fn the_compiled_hash_is_the_prompt_identity_not_the_full_request() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let compiled =
        conveyor_actions::prompt::compile_for_audit(&pg.runtime, seeded.tenant, "copilot_system@1")
            .await
            .expect("the seeded copilot recipe compiles");
    assert_eq!(compiled.key, "copilot_system");
    assert_eq!(compiled.version, "1");
    assert_eq!(compiled.sha256.len(), 64, "a SHA-256, not a body");

    // The request the copilot sends is a different artifact. Its hash must never be written as
    // the prompt identity; that is the defect W7 names.
    let request = json!({
        "model": "alias-model",
        "messages": [{"role": "system", "content": compiled.text}],
    });
    assert_ne!(
        compiled.sha256,
        conveyor_domain::inference::prompt_sha256(&request),
        "the full-request hash is a different identity from the compiled prompt's"
    );

    // The recipe is the tenant's row, not a built-in constant: an edit changes the compiled text
    // and its hash, which is the identity the ledger must carry.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope");
    let updated = sqlx::query(
        "UPDATE prompt_section s
            SET template = $1
           FROM prompt p
          WHERE p.id = s.prompt_id AND p.key = 'copilot_system' AND p.version = 1",
    )
    .bind("TENANT EDITED: a different instruction")
    .execute(&mut *tx)
    .await
    .expect("edit the tenant's recipe");
    assert_eq!(updated.rows_affected(), 1);
    tx.commit().await.expect("commit");

    let edited =
        conveyor_actions::prompt::compile_for_audit(&pg.runtime, seeded.tenant, "copilot_system@1")
            .await
            .expect("the edited recipe compiles");
    assert!(edited.text.contains("TENANT EDITED"), "{}", edited.text);
    assert_ne!(
        edited.sha256, compiled.sha256,
        "the identity follows the tenant's recipe"
    );
}

/// `CONVEYOR_EXTERNAL_INFERENCE_URL` is process-global: the stub-backed tests below serialize.
static STUBS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A router stub answering `completions.create` with a small token usage block.
async fn stub_router() -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(|| async {
            axum::Json(json!({
                "id": "chatcmpl-identity",
                "model": "served-model",
                "choices": [{
                    "index": 0,
                    "message": {"role": "assistant", "content": "ok"},
                    "finish_reason": "stop"
                }],
                "usage": {
                    "prompt_tokens": 3,
                    "completion_tokens": 1,
                    "total_tokens": 4,
                    "cache_creation_input_tokens": 0,
                    "cache_read_input_tokens": 0
                }
            }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// A project with its template board and that board's active lane, and a card in it.
async fn board_lane_card(running: &support::Running) -> String {
    let (status, created) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": format!("Prompt identity {}", uuid::Uuid::now_v7().simple()), "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = created["output"]["id"]
        .as_str()
        .expect("project id")
        .to_owned();
    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = view["output"]["boards"][0]["id"]
        .as_str()
        .expect("board id")
        .to_owned();
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lane_id = board["output"]["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"))["list"]["id"]
        .as_str()
        .expect("lane id")
        .to_owned();
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({"board_id": board_id, "list_id": lane_id,
                   "name": "Prompt identity card", "card_type_code": "feature"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    card["output"]["id"].as_str().expect("card id").to_owned()
}

/// One ledger row's prompt identity and role for `run_id`.
async fn call_identity(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    run_id: uuid::Uuid,
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    sqlx::query_as(
        "SELECT prompt_ref, prompt_version, prompt_sha256, call_role, correlation_id, trace_id
           FROM inference_call
          WHERE tenant_id = $1 AND run_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the writer's inference_call row")
}

/// A workflow node that dispatches `completions.create` compiles no recipe: the ledger records
/// `call_role = 'attempt'` and no synthetic `workflow:<key>` label in the prompt identity columns.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=PROMPT-U3
async fn a_workflow_node_records_attempt_role_without_a_synthetic_prompt_ref() {
    let _guard = STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed (projects.create needs the board template)");
    let running = support::Running::start(&pg).await;
    let base = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;

    let (status, body) = running
        .invoke(
            "workflows.create",
            "dev:alice",
            json!({
                "key": "prompt-identity-node",
                "title": "Prompt identity node",
                "definition": {
                    "schema": 1,
                    "nodes": [{
                        "id": "call",
                        "kind": "action",
                        "action": "completions.create",
                        "input_template": {
                            "model": "alias-model",
                            "messages": [{"role": "user", "content": "hello"}]
                        }
                    }],
                    "edges": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let workflow_id = body["output"]["workflow_id"]
        .as_str()
        .expect("workflow id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "workflows.publish",
            "dev:alice",
            json!({"workflow_id": workflow_id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Prompt identity node"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let project_id = body["output"]["id"]
        .as_str()
        .expect("project id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "workflow_runs.start",
            "dev:alice",
            json!({
                "workflow_id": workflow_id,
                "project_id": project_id,
                "inputs": {"limits": {"cost_budget_usd": 5.0}}
            }),
            None,
            None,
            Some("rid-prompt-identity-node"),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id =
        uuid::Uuid::parse_str(body["output"]["id"].as_str().expect("run id")).expect("run uuid");
    for tick in 1..=2 {
        conveyor_actions::workflow::node::execute_node(&pg.runtime, seeded.tenant, "dev", run_id)
            .await
            .unwrap_or_else(|failure| panic!("tick {tick}: {}", failure.message));
    }

    let (prompt_ref, version, sha, role, correlation, trace) =
        call_identity(&pg, seeded.tenant, run_id).await;
    assert_eq!(
        prompt_ref, None,
        "the synthetic workflow label is not a prompt pin"
    );
    assert_eq!(version, None);
    assert_eq!(sha, None, "no recipe was compiled");
    assert_eq!(role.as_deref(), Some("attempt"));
    assert!(
        correlation.is_some(),
        "correlation_id still names the attempt"
    );
    assert!(trace.is_some(), "trace_id still names the run");
}

/// A process step that dispatches `completions.create` compiles no recipe: the ledger records
/// `call_role = 'attempt'` and no synthetic `process:<key>` label in the prompt identity columns.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_process_step_records_attempt_role_without_a_synthetic_prompt_ref() {
    let _guard = STUBS.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    let base = stub_router().await;
    support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &base, None).await;

    let card = board_lane_card(&running).await;
    let sop = support::publish_sop(&running, "prompt-identity-step").await;
    let (status, body) = running
        .invoke(
            "processes.create",
            "dev:alice",
            json!({
                "key": "prompt-identity-step",
                "title": "Prompt identity step",
                "steps": [{
                    "action": "completions.create",
                    "procedure_id": sop,
                    "input_template": {
                        "model": "alias-model",
                        "messages": [{"role": "user", "content": "hello"}]
                    }
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let process_id = body["output"]["id"]
        .as_str()
        .expect("process id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "processes.publish",
            "dev:alice",
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "process_runs.start",
            "dev:alice",
            json!({
                "card_id": card,
                "process_key": "prompt-identity-step",
                "inputs": {"limits": {"cost_budget_usd": 5.0}}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let run_id =
        uuid::Uuid::parse_str(body["output"]["id"].as_str().expect("run id")).expect("run uuid");

    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_id,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("the step failed: {}", failure.message));

    let (prompt_ref, version, sha, role, correlation, trace) =
        call_identity(&pg, seeded.tenant, run_id).await;
    assert_eq!(
        prompt_ref, None,
        "the synthetic process label is not a prompt pin"
    );
    assert_eq!(version, None);
    assert_eq!(sha, None, "no recipe was compiled");
    assert_eq!(role.as_deref(), Some("attempt"));
    assert!(
        correlation.is_some(),
        "correlation_id still names the attempt"
    );
    assert!(trace.is_some(), "trace_id still names the run");
}
