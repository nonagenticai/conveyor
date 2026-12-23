// @verify=ASK-BOARD.1
//! S7.2 — the asynchronous board question's answer write-back (D92/D93, SPEC_V2 §6.9).
//!
//! When a bound `internal_agent` run finishes, its answer returns to the conversation the board
//! question was asked from: an assistant `conversation_turn` carrying the answer text with meta
//! `{card_id, run_id}` and a `conversation:{id}` outbox event, committed in the run-finish
//! transaction. The write-back is keyed on the run id (a retried or duplicated completion writes
//! at most one answer turn), an unlinked run writes nothing, and the flow writes zero
//! `message` / `message_thread` rows.
//!
//! `cargo test -p conveyor-actions --test ask_board`.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::begin_scoped;
use conveyor_store::copilot::{
    NewConversation, NewTurn, append_turn_tx, insert_conversation_tx, record_ask_link_tx,
};
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use serde_json::{Value, json};
use uuid::Uuid;

/// Serialises the one test that binds the process-global inference stub URL.
static STUB_ENV: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .parse()
        .expect("uuid")
}

/// One tenant, a conversational `internal_agent` binding, one project board and its intake lane.
struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    user_id: Uuid,
    binding_id: Uuid,
    project_id: Uuid,
    board_id: Uuid,
    list_id: Uuid,
    running: support::Running,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;

    let suffix = Uuid::now_v7().simple().to_string()[..8].to_owned();
    let (capability_id, agent_id) = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the ask agent");
        let capability_id: Uuid = sqlx::query_scalar(
            "INSERT INTO capability (tenant_id, code, label, status)
             VALUES ($1, $2, 'Ask board agents', 'active') RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(format!("ask_{suffix}"))
        .fetch_one(&mut *tx)
        .await
        .expect("capability");
        let agent_id: Uuid = sqlx::query_scalar(
            "INSERT INTO capability_agent
                 (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
                  allowed_actions, max_iterations, timeout_secs)
             VALUES ($1, $2, $3, 'tool_agent', 'active', 'router/ask', 'agent@1', '{}', 3, 60)
             RETURNING id",
        )
        .bind(seeded.tenant.as_uuid())
        .bind(capability_id)
        .bind(format!("ask_{suffix}"))
        .fetch_one(&mut *tx)
        .await
        .expect("capability agent");
        tx.commit().await.expect("commit the ask agent");
        (capability_id, agent_id)
    };

    let binding_id = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope the ask binding");
        let industry = industry_create_tx(
            &mut tx,
            seeded.tenant,
            &NewIndustry {
                key: format!("ask-{suffix}"),
                name: "Ask board industry".to_owned(),
                meta: json!({}),
            },
        )
        .await
        .expect("industry");
        let department = department_create(
            &mut tx,
            seeded.tenant,
            &NewDepartment {
                name: "ask-board",
                parent_id: None,
                industry_id: Some(industry.id),
                ordinal: Some(1),
                is_primary: true,
            },
        )
        .await
        .expect("department");
        let job = job_create_tx(
            &mut tx,
            seeded.tenant,
            &NewJob {
                job_key: "conversation_seat".to_owned(),
                industry_id: industry.id,
                family: "delivery".to_owned(),
                title: "Conversation seat".to_owned(),
                status: "active".to_owned(),
                definition: json!({
                    "executor_kind": "internal_agent",
                    "prompt_recipe": "agent@1",
                    "model_ref": "router/ask",
                    "title": "Conversation seat",
                    "charter": "Answer the questions asked in the conversation.",
                    "authority": "answer the question",
                    "limits": {"cost_budget_usd": 100}
                }),
                meta: json!({}),
                departments: vec![PlacementIn {
                    department_id: department.id,
                    ordinal: 1,
                    is_primary: true,
                }],
            },
        )
        .await
        .expect("job");
        let release = job_release_publish_tx(&mut tx, seeded.tenant, job.id)
            .await
            .expect("release");
        let binding = job_binding_create_tx(
            &mut tx,
            seeded.tenant,
            &NewBinding {
                job_id: job.id,
                release_id: release.id,
                executor_kind: ExecutorKind::internal_agent(),
                process_id: None,
                capability_agent_id: Some(agent_id),
                capability_id: Some(capability_id),
                meta: json!({
                    "authority": "*",
                    "limits": {"cost_budget_usd": 100}
                }),
                status: BindingStatus::Active,
            },
            &Registry::builtin(),
        )
        .await
        .expect("binding");
        tx.commit().await.expect("commit the ask binding");
        binding.id
    };

    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Ask board {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the ask board's project: {created}");
    let project_id = uuid_of(output(&created), "id");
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
    assert_eq!(status, 200, "read the project: {view}");
    let board_id = uuid_of(&output(&view)["boards"][0], "id");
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
    assert_eq!(status, 200, "read the board: {board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .expect("an intake lane");
    let list_id = uuid_of(&lane["list"], "id");

    Fixture {
        pg,
        tenant: seeded.tenant,
        tenant_id: seeded.tenant_id,
        user_id: seeded.user_id,
        binding_id,
        project_id,
        board_id,
        list_id,
        running,
    }
}

/// A stub inference router answering one short assistant message.
async fn stub_router() -> String {
    let app = axum::Router::new()
        .route(
            "/api/chat/completions",
            axum::routing::post(|| async {
                axum::Json(json!({
                    "id": "chatcmpl-ask-board",
                    "choices": [{
                        "index": 0,
                        "message": {"role": "assistant", "content": "The answer is 42."},
                        "finish_reason": "stop"
                    }],
                    "usage": {"total_tokens": 7}
                }))
            }),
        )
        .route("/health", axum::routing::get(|| async { "ok" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the router stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let client = reqwest::Client::new();
    for _ in 0..200 {
        if let Ok(response) = client.get(format!("{base}/health")).send().await
            && response.status().is_success()
        {
            return base;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("the router stub did not answer /health");
}

/// A stub inference router that refuses every completion with a 401 (a terminal 4xx failure).
async fn refusing_router() -> String {
    let app = axum::Router::new().route(
        "/api/chat/completions",
        axum::routing::post(|| async {
            (
                axum::http::StatusCode::UNAUTHORIZED,
                axum::Json(json!({
                    "error": {
                        "message": "the stub refused the model call",
                        "type": "invalid_request_error"
                    }
                })),
            )
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the refusing router stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

async fn insert_artifact(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, 'a', 'psa', 'catalog', $2)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("Ask board artefact {}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("artefact");
    tx.commit().await.expect("commit");
    id
}

async fn create_card(fx: &Fixture, meta: Value) -> (Uuid, i64) {
    let (status, body) = fx
        .running
        .invoke(
            "cards.create",
            TOKEN,
            json!({
                "board_id": fx.board_id,
                "list_id": fx.list_id,
                "name": format!("Question {}", Uuid::now_v7().simple()),
                "description": "What is the answer?",
                "card_type_code": "meeting_action",
                "meta": meta,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the question card: {body}");
    (
        uuid_of(output(&body), "id"),
        output(&body)["version"].as_i64().expect("card version"),
    )
}

async fn assign(fx: &Fixture, card_id: Uuid, card_version: i64, artifact_id: Uuid) -> Uuid {
    let etag = format!("\"{card_version}\"");
    let (status, body) = fx
        .running
        .invoke(
            "cards.assign",
            TOKEN,
            json!({
                "card_id": card_id,
                "job_binding_id": fx.binding_id,
                "note": "What is the answer?",
                "acceptance": ["Answer the question in the conversation"],
                "artifact_ids": [artifact_id],
            }),
            Some(&etag),
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "hand the card off: {body}");
    uuid_of(&output(&body)["run"], "id")
}

async fn run_status(fx: &Fixture, run_id: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant_id)
        .bind(run_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("read the run status")
}

async fn turns(fx: &Fixture, conversation_id: Uuid) -> Vec<(i32, String, String, Value)> {
    sqlx::query_as(
        "SELECT seq, role, body, meta FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2
          ORDER BY seq",
    )
    .bind(fx.tenant_id)
    .bind(conversation_id)
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("read the conversation turns")
}

async fn events(fx: &Fixture, conversation_id: Uuid) -> Vec<(String, Uuid, Value)> {
    sqlx::query_as(
        "SELECT type, aggregate_id, payload FROM event
          WHERE tenant_id = $1 AND topic = $2
          ORDER BY seq",
    )
    .bind(fx.tenant_id)
    .bind(format!("conversation:{conversation_id}"))
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("read the conversation events")
}

async fn message_rows(fx: &Fixture) -> (i64, i64) {
    let messages: i64 = sqlx::query_scalar("SELECT count(*) FROM message WHERE tenant_id = $1")
        .bind(fx.tenant_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count message rows");
    let threads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM message_thread WHERE tenant_id = $1")
            .bind(fx.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count message_thread rows");
    (messages, threads)
}

/// An asking conversation with one user turn, without an event (the write-back tests count the
/// assistant events the finish transaction emits).
async fn asking_conversation(fx: &Fixture) -> Uuid {
    let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope conversation insert");
    let row = insert_conversation_tx(
        &mut tx,
        fx.tenant,
        &NewConversation {
            user_id: Some(fx.user_id),
            project_id: Some(fx.project_id),
            subject_kind: None,
            subject_id: None,
            position_id: None,
            title: "Ask board".to_owned(),
        },
    )
    .await
    .expect("insert conversation");
    append_turn_tx(
        &mut tx,
        fx.tenant,
        &NewTurn {
            conversation_id: row.id,
            role: "user".to_owned(),
            body: "What is the answer?".to_owned(),
            meta: json!({}),
            trace_id: None,
        },
    )
    .await
    .expect("append the user turn");
    tx.commit().await.expect("commit conversation");
    row.id
}

/// Record the conversation↔card/run link for an ask.
async fn link_ask(fx: &Fixture, conversation_id: Uuid, card_id: Uuid, run_id: Uuid) {
    let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope the link write");
    record_ask_link_tx(
        &mut tx,
        fx.tenant,
        conversation_id,
        card_id,
        run_id,
        Uuid::now_v7(),
    )
    .await
    .expect("record the ask link");
    tx.commit().await.expect("commit the link");
}

/// A laya stub answering a fixed confidence score for the `decision` question.
async fn stub_laya(score: f64) -> String {
    let app = axum::Router::new().route(
        "/v1/systemone",
        axum::routing::post(move || async move {
            axum::Json(json!({
                "answers": {"decision": {"score": score, "reason": "the stub's verdict"}}
            }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the laya stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    base
}

/// Seal the tenant's `decision_model.token` so the gate's classify call reaches the stub.
async fn seal_laya_token(fx: &Fixture) {
    let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
        .await
        .expect("scope the laya token");
    conveyor_store::secret::create_secret_tx(
        &mut tx,
        fx.tenant,
        "decision_model.token",
        b"test-laya-token",
        "tenant",
    )
    .await
    .expect("seal the laya token");
    tx.commit().await.expect("commit the laya token");
}

/// Install a `gate.precheck` policy that hands every draft to a person.
async fn seed_handover_policy(fx: &Fixture) {
    sqlx::query("INSERT INTO laya_inference_config (tenant_id, model_ref) VALUES ($1, 'system-1')")
        .bind(fx.tenant_id)
        .execute(&fx.pg.super_pool)
        .await
        .expect("laya config");
    sqlx::query(
        "INSERT INTO decision_policy (tenant_id, kind, threshold, fail_policy, action, meta)
         VALUES ($1, 'gate.precheck', 0.5, 'closed', 'handover', $2)",
    )
    .bind(fx.tenant_id)
    .bind(json!({"criteria": ["the draft satisfies the request"]}))
    .execute(&fx.pg.super_pool)
    .await
    .expect("handover policy");
}

/// A parked escalation ask: a linked ask-bound run that handed its draft to an executor gate.
/// The caller must hold [`STUB_ENV`], set the inference/laya stubs and seed the handover policy.
async fn park_ask_run(fx: &Fixture) -> (Uuid, Uuid, Uuid, Uuid) {
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;
    let conversation_id = asking_conversation(fx).await;
    let (card_id, card_version) = create_card(fx, json!({})).await;
    let run_id = assign(fx, card_id, card_version, artifact_id).await;
    link_ask(fx, conversation_id, card_id, run_id).await;
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("run.execute parks the handover");
    let approval_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM approval WHERE tenant_id = $1 AND kind = 'executor' AND run_id = $2",
    )
    .bind(fx.tenant_id)
    .bind(run_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the executor approval");
    (conversation_id, card_id, run_id, approval_id)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_completed_bound_run_writes_its_answer_back_once() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;

    // The asking conversation: a user turn, then the conversation↔card/run link.
    let conversation_id = {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope conversation insert");
        let row = insert_conversation_tx(
            &mut tx,
            fx.tenant,
            &NewConversation {
                user_id: Some(fx.user_id),
                project_id: Some(fx.project_id),
                subject_kind: None,
                subject_id: None,
                position_id: None,
                title: "Ask board".to_owned(),
            },
        )
        .await
        .expect("insert conversation");
        append_turn_tx(
            &mut tx,
            fx.tenant,
            &NewTurn {
                conversation_id: row.id,
                role: "user".to_owned(),
                body: "What is the answer?".to_owned(),
                meta: json!({}),
                trace_id: None,
            },
        )
        .await
        .expect("append the user turn");
        tx.commit().await.expect("commit conversation");
        row.id
    };

    // The linked question card and its bound run.
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    let position_id = Uuid::now_v7();
    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the link write");
        record_ask_link_tx(
            &mut tx,
            fx.tenant,
            conversation_id,
            card_id,
            run_id,
            position_id,
        )
        .await
        .expect("record the ask link");
        tx.commit().await.expect("commit the link");
    }

    // An ordinary run on a card with no conversation link must write nothing.
    let (plain_card_id, plain_version) = create_card(&fx, json!({})).await;
    let plain_run_id = assign(&fx, plain_card_id, plain_version, artifact_id).await;

    // A run whose card carries only the creation-time conversation link (the fallback path
    // when a completion races the route's link write).
    let (fallback_card_id, fallback_version) =
        create_card(&fx, json!({"conversation_id": conversation_id})).await;
    let fallback_run_id = assign(&fx, fallback_card_id, fallback_version, artifact_id).await;

    let _guard = STUB_ENV.lock().await;
    let router = stub_router().await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "llm_medium", &router, None).await;

    // ── the linked run completes: one assistant answer turn + one outbox event ──────────────
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("run.execute");
    assert_eq!(run_status(&fx, run_id).await, "succeeded");
    let after_first = turns(&fx, conversation_id).await;
    assert_eq!(after_first.len(), 2, "user + answer: {after_first:?}");
    assert_eq!(after_first[1].0, 2);
    assert_eq!(after_first[1].1, "assistant");
    assert_eq!(after_first[1].2, "The answer is 42.");
    assert_eq!(
        after_first[1].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the answer turn names its card and run"
    );
    let recorded = events(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 1, "one event: {recorded:?}");
    assert_eq!(recorded[0].0, "conversation_turn.created");
    assert_eq!(recorded[0].2["conversation_id"], json!(conversation_id));
    assert_eq!(recorded[0].2["card_id"], json!(card_id));
    assert_eq!(recorded[0].2["run_id"], json!(run_id));

    // ── idempotent: a retried completion writes no second answer or event ──────────────────
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("a second run.execute is a no-op");
    assert_eq!(
        turns(&fx, conversation_id).await.len(),
        2,
        "still one answer"
    );
    assert_eq!(
        events(&fx, conversation_id).await.len(),
        1,
        "still one event"
    );

    // ── the fallback link answers from the card meta ──────────────────────────────────────
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", fallback_run_id)
        .await
        .expect("run.execute the fallback run");
    assert_eq!(run_status(&fx, fallback_run_id).await, "succeeded");
    let after_fallback = turns(&fx, conversation_id).await;
    assert_eq!(after_fallback.len(), 3, "{after_fallback:?}");
    assert_eq!(after_fallback[2].1, "assistant");
    assert_eq!(
        after_fallback[2].3,
        json!({
            "card_id": fallback_card_id.to_string(),
            "run_id": fallback_run_id.to_string(),
        })
    );
    assert_eq!(events(&fx, conversation_id).await.len(), 2, "two events");

    // ── an unlinked run writes nothing to the conversation ────────────────────────────────
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", plain_run_id)
        .await
        .expect("run.execute the unlinked run");
    assert_eq!(run_status(&fx, plain_run_id).await, "succeeded");
    assert_eq!(
        turns(&fx, conversation_id).await.len(),
        3,
        "an unlinked run writes no turn"
    );
    assert_eq!(
        events(&fx, conversation_id).await.len(),
        2,
        "an unlinked run writes no event"
    );

    // ── board async: zero message/message_thread rows (D92/D93) ───────────────────────────
    assert_eq!(
        message_rows(&fx).await,
        (0, 0),
        "a board question writes no message or message_thread row"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_bound_run_writes_its_failure_back_to_the_asking_conversation() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;

    // The asking conversation: a user turn, then the conversation↔card/run link.
    let conversation_id = {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope conversation insert");
        let row = insert_conversation_tx(
            &mut tx,
            fx.tenant,
            &NewConversation {
                user_id: Some(fx.user_id),
                project_id: Some(fx.project_id),
                subject_kind: None,
                subject_id: None,
                position_id: None,
                title: "Ask board failure".to_owned(),
            },
        )
        .await
        .expect("insert conversation");
        append_turn_tx(
            &mut tx,
            fx.tenant,
            &NewTurn {
                conversation_id: row.id,
                role: "user".to_owned(),
                body: "What is the answer?".to_owned(),
                meta: json!({}),
                trace_id: None,
            },
        )
        .await
        .expect("append the user turn");
        tx.commit().await.expect("commit conversation");
        row.id
    };
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the link write");
        record_ask_link_tx(
            &mut tx,
            fx.tenant,
            conversation_id,
            card_id,
            run_id,
            Uuid::now_v7(),
        )
        .await
        .expect("record the ask link");
        tx.commit().await.expect("commit the link");
    }

    let _guard = STUB_ENV.lock().await;
    let router = refusing_router().await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "llm_medium", &router, None).await;

    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("run.execute records the failure itself");
    assert_eq!(run_status(&fx, run_id).await, "failed");
    let (error_class, error_message): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT error_class, error_message FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(run_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the failed run");
    assert_eq!(
        error_class.as_deref(),
        Some("internal_agent.failed"),
        "a terminal model refusal records the internal_agent failure class"
    );
    let detail = error_message.expect("the failed run records its detail");
    assert!(!detail.is_empty(), "the failed run records a detail");
    let expected = format!("The agent could not answer: internal_agent.failed: {detail}");

    // The failure lands in the conversation as one assistant turn plus its outbox event, in the
    // run-finish transaction, so the question never hangs silently.
    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 2, "user + failure answer: {recorded:?}");
    assert_eq!(recorded[1].0, 2);
    assert_eq!(recorded[1].1, "assistant");
    assert_eq!(recorded[1].2, expected);
    assert_eq!(
        recorded[1].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure turn names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 1, "one event: {recorded_events:?}");
    assert_eq!(recorded_events[0].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[0].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[0].2["run_id"], json!(run_id));

    // Idempotent: a replayed completion writes no second failure turn or event.
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("a second run.execute is a no-op");
    assert_eq!(turns(&fx, conversation_id).await.len(), 2);
    assert_eq!(events(&fx, conversation_id).await.len(), 1);

    assert_eq!(
        message_rows(&fx).await,
        (0, 0),
        "a failed board question writes no message or message_thread row"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_pre_dispatch_failure_writes_its_failure_back_to_the_asking_conversation() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;
    let conversation_id = asking_conversation(&fx).await;
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    link_ask(&fx, conversation_id, card_id, run_id).await;

    // Retire the binding before dispatch: `run.execute` refuses with `job_binding_stale` before
    // any model call, and the shared finish helper must still answer the asking conversation.
    sqlx::query("UPDATE job_binding SET status = 'retired' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant_id)
        .bind(fx.binding_id)
        .execute(&fx.pg.super_pool)
        .await
        .expect("retire the binding");

    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("run.execute records the pre-dispatch refusal itself");
    assert_eq!(run_status(&fx, run_id).await, "failed");
    let (error_class, error_message): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT error_class, error_message FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(run_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the failed run");
    assert_eq!(error_class.as_deref(), Some("job_binding_stale"));
    let detail = error_message.unwrap_or_default();
    assert!(!detail.is_empty(), "the failed run records its detail");

    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 2, "user + failure answer: {recorded:?}");
    assert_eq!(recorded[1].1, "assistant");
    assert_eq!(
        recorded[1].2,
        format!("The agent could not answer: job_binding_stale: {detail}")
    );
    assert_eq!(
        recorded[1].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure turn names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 1, "{recorded_events:?}");
    assert_eq!(recorded_events[0].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[0].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[0].2["run_id"], json!(run_id));

    // Replaying the completion writes no second failure turn or event.
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("a second run.execute is a no-op");
    assert_eq!(turns(&fx, conversation_id).await.len(), 2);
    assert_eq!(events(&fx, conversation_id).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_malformed_ask_link_is_a_no_op_on_finish() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;
    let conversation_id = asking_conversation(&fx).await;
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    // A stored link whose card id does not parse: the write-back must treat it as absent.
    sqlx::query(
        "UPDATE conversation
            SET meta = jsonb_set(
                coalesce(meta, '{}'::jsonb),
                '{asks}',
                jsonb_build_object(
                    $3::text,
                    jsonb_build_object('card_id', 'not-a-uuid', 'position_id', $4::text)),
                true)
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(conversation_id)
    .bind(run_id.to_string())
    .bind(Uuid::now_v7().to_string())
    .execute(&fx.pg.super_pool)
    .await
    .expect("write a malformed ask link");
    sqlx::query("UPDATE job_binding SET status = 'retired' WHERE tenant_id = $1 AND id = $2")
        .bind(fx.tenant_id)
        .bind(fx.binding_id)
        .execute(&fx.pg.super_pool)
        .await
        .expect("retire the binding");

    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("a malformed link must not fail the finish transaction");
    assert_eq!(run_status(&fx, run_id).await, "failed");
    assert_eq!(
        turns(&fx, conversation_id).await.len(),
        1,
        "only the original user turn exists"
    );
    assert!(
        events(&fx, conversation_id).await.is_empty(),
        "a malformed link emits no conversation event"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_parked_run_writes_one_notice_and_the_resumed_answer_lands_after_approval() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;
    let conversation_id = asking_conversation(&fx).await;
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    link_ask(&fx, conversation_id, card_id, run_id).await;

    let _guard = STUB_ENV.lock().await;
    let router = stub_router().await;
    let laya = stub_laya(0.1).await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&fx).await;
    seed_handover_policy(&fx).await;

    // ── the gate hands the draft over: the run parks and one notice turn names the approval ──
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("run.execute parks the handover");
    assert_eq!(run_status(&fx, run_id).await, "waiting_approval");
    let approval_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM approval WHERE tenant_id = $1 AND kind = 'executor' AND run_id = $2",
    )
    .bind(fx.tenant_id)
    .bind(run_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the executor approval");
    let parked = turns(&fx, conversation_id).await;
    assert_eq!(parked.len(), 2, "user + notice: {parked:?}");
    assert_eq!(parked[1].1, "assistant");
    assert!(
        parked[1].2.contains(&approval_id.to_string()),
        "the notice names the approval: {}",
        parked[1].2
    );
    assert_ne!(
        parked[1].2, "The answer is 42.",
        "the final answer is not written while the run waits for a decision"
    );
    assert_eq!(
        parked[1].3,
        json!({
            "card_id": card_id.to_string(),
            "run_id": run_id.to_string(),
            "approval_id": approval_id.to_string(),
        }),
        "the notice meta names the card, run and approval"
    );
    let parked_events = events(&fx, conversation_id).await;
    assert_eq!(parked_events.len(), 1, "{parked_events:?}");
    assert_eq!(parked_events[0].0, "conversation_turn.created");
    assert_eq!(
        parked_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(parked_events[0].2["card_id"], json!(card_id));
    assert_eq!(parked_events[0].2["run_id"], json!(run_id));

    // A parked run is not re-executed: no second notice turn.
    conveyor_actions::executor::execute_run(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("a parked run is not re-executed");
    assert_eq!(turns(&fx, conversation_id).await.len(), 2);
    assert_eq!(events(&fx, conversation_id).await.len(), 1);

    // ── approving the gate settles the run and enqueues run.resume ───────────────────────────
    let (status, approved) = fx
        .running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id.to_string(), "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approve the executor gate: {approved}");
    assert_eq!(run_status(&fx, run_id).await, "running");
    let decision_id_raw: String = sqlx::query_scalar(
        "SELECT payload->>'decision_id' FROM job
          WHERE tenant_id = $1 AND kind = 'run.resume'
            AND payload->>'run_id' = $2
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(fx.tenant_id)
    .bind(run_id.to_string())
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the run.resume job");
    let decision_id: Uuid = decision_id_raw.parse().expect("decision uuid");

    // ── the resume applies the approved draft, finishes the run and writes the answer ────────
    conveyor_actions::executor::resume_run(
        &fx.pg.runtime,
        fx.tenant,
        "conveyor",
        run_id,
        approval_id,
        decision_id,
    )
    .await
    .expect("the resume applies the draft");
    assert_eq!(run_status(&fx, run_id).await, "succeeded");
    let settled = turns(&fx, conversation_id).await;
    assert_eq!(settled.len(), 3, "user + notice + answer: {settled:?}");
    assert_eq!(settled[2].1, "assistant");
    assert_eq!(settled[2].2, "The answer is 42.");
    assert_eq!(
        settled[2].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the answer turn names its card and run"
    );
    let settled_events = events(&fx, conversation_id).await;
    assert_eq!(settled_events.len(), 2, "{settled_events:?}");
    assert_eq!(settled_events[1].0, "conversation_turn.created");
    assert_eq!(
        settled_events[1].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(settled_events[1].2["card_id"], json!(card_id));
    assert_eq!(settled_events[1].2["run_id"], json!(run_id));

    // A reclaimed resume is a no-op: no second answer turn or event.
    conveyor_actions::executor::resume_run(
        &fx.pg.runtime,
        fx.tenant,
        "conveyor",
        run_id,
        approval_id,
        decision_id,
    )
    .await
    .expect("a reclaimed resume is a no-op");
    assert_eq!(turns(&fx, conversation_id).await.len(), 3);
    assert_eq!(events(&fx, conversation_id).await.len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_rejected_escalation_writes_one_failure_answer_to_the_asking_conversation() {
    let fx = fixture().await;
    let _guard = STUB_ENV.lock().await;
    let router = stub_router().await;
    let laya = stub_laya(0.1).await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&fx).await;
    seed_handover_policy(&fx).await;
    let (conversation_id, card_id, run_id, approval_id) = park_ask_run(&fx).await;
    assert_eq!(run_status(&fx, run_id).await, "waiting_approval");
    assert_eq!(turns(&fx, conversation_id).await.len(), 2, "user + notice");
    assert_eq!(events(&fx, conversation_id).await.len(), 1);

    // Reject the escalation: the run is cancelled and the asking conversation gets exactly one
    // terminal failure answer (the notice stays; the failure answer does not duplicate it).
    let (status, rejected) = fx
        .running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({
                "approval_id": approval_id.to_string(),
                "decision": "reject",
                "note": "not this draft",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "reject the executor gate: {rejected}");
    assert_eq!(run_status(&fx, run_id).await, "cancelled");
    let approval_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(approval_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the rejected approval");
    assert_eq!(approval_status, "rejected");

    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(
        recorded.len(),
        3,
        "user + notice + failure answer: {recorded:?}"
    );
    assert_eq!(recorded[2].1, "assistant");
    assert_eq!(
        recorded[2].2,
        format!(
            "The agent could not answer: approval.rejected: approval {approval_id} was rejected"
        )
    );
    assert_eq!(
        recorded[2].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure answer names its card and run (not the approval)"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 2, "{recorded_events:?}");
    assert_eq!(recorded_events[1].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[1].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[1].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[1].2["run_id"], json!(run_id));

    // A repeated decision is refused and writes no second failure turn or event.
    let (status, again) = fx
        .running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id.to_string(), "decision": "reject"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "a decided gate cannot be decided again: {again}"
    );
    assert_eq!(turns(&fx, conversation_id).await.len(), 3);
    assert_eq!(events(&fx, conversation_id).await.len(), 2);
    assert_eq!(
        message_rows(&fx).await,
        (0, 0),
        "a rejected board question writes no message or message_thread row"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cancelled_escalation_voids_its_gate_and_writes_one_failure_answer() {
    let fx = fixture().await;
    let _guard = STUB_ENV.lock().await;
    let router = stub_router().await;
    let laya = stub_laya(0.1).await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "llm_medium", &router, None).await;
    support::register_service_endpoint(&fx.pg, fx.tenant, "decision_model", &laya, None).await;
    seal_laya_token(&fx).await;
    seed_handover_policy(&fx).await;
    let (conversation_id, card_id, run_id, approval_id) = park_ask_run(&fx).await;
    assert_eq!(run_status(&fx, run_id).await, "waiting_approval");

    // `runs.cancel` withdraws the pending gate and cancels the run; the void path must also
    // answer the asking conversation once.
    let (status, cancelled) = fx
        .running
        .invoke(
            "runs.cancel",
            TOKEN,
            json!({"id": run_id, "reason": "the asker cancelled the question"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "cancel the parked run: {cancelled}");
    assert_eq!(run_status(&fx, run_id).await, "cancelled");
    let approval_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(fx.tenant_id)
            .bind(approval_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the voided approval");
    assert_eq!(approval_status, "voided");

    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(
        recorded.len(),
        3,
        "user + notice + failure answer: {recorded:?}"
    );
    assert_eq!(recorded[2].1, "assistant");
    assert_eq!(
        recorded[2].2,
        "The agent could not answer: run.cancelled: the asker cancelled the question"
    );
    assert_eq!(
        recorded[2].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure answer names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 2, "{recorded_events:?}");
    assert_eq!(recorded_events[1].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[1].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[1].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[1].2["run_id"], json!(run_id));

    // A second cancel is refused and writes no duplicate answer turn or event.
    let (status, again) = fx
        .running
        .invoke(
            "runs.cancel",
            TOKEN,
            json!({"id": run_id, "reason": "again"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "a cancelled run cannot be cancelled again: {again}"
    );
    assert_eq!(turns(&fx, conversation_id).await.len(), 3);
    assert_eq!(events(&fx, conversation_id).await.len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn workflow_runs_cancel_writes_one_failure_answer_to_the_asking_conversation() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;
    let conversation_id = asking_conversation(&fx).await;
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    link_ask(&fx, conversation_id, card_id, run_id).await;

    let (status, cancelled) = fx
        .running
        .invoke(
            "workflow_runs.cancel",
            TOKEN,
            json!({"run_id": run_id, "reason": "operator cancelled"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "cancel the workflow run: {cancelled}");
    assert_eq!(output(&cancelled)["status"], "cancelled");
    assert_eq!(run_status(&fx, run_id).await, "cancelled");

    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 2, "user + failure answer: {recorded:?}");
    assert_eq!(recorded[1].1, "assistant");
    assert_eq!(
        recorded[1].2,
        "The agent could not answer: run.cancelled: operator cancelled"
    );
    assert_eq!(
        recorded[1].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure answer names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 1, "{recorded_events:?}");
    assert_eq!(recorded_events[0].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[0].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[0].2["run_id"], json!(run_id));

    // A second cancel is refused and writes no duplicate answer or event.
    let (status, again) = fx
        .running
        .invoke(
            "workflow_runs.cancel",
            TOKEN,
            json!({"run_id": run_id, "reason": "again"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "a cancelled run cannot be cancelled again: {again}"
    );
    assert_eq!(turns(&fx, conversation_id).await.len(), 2);
    assert_eq!(events(&fx, conversation_id).await.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn runs_finish_writes_the_terminal_answer_to_the_asking_conversation() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;
    let conversation_id = asking_conversation(&fx).await;

    // ── failed: the error class and message become the failure answer ──────────────────────
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    link_ask(&fx, conversation_id, card_id, run_id).await;
    let (status, started) = fx
        .running
        .invoke("runs.start", TOKEN, json!({"id": run_id}), None, None, None)
        .await;
    assert_eq!(status, 200, "start the ask run: {started}");
    let (status, finished) = fx
        .running
        .invoke(
            "runs.finish",
            TOKEN,
            json!({
                "id": run_id,
                "outcome": "failed",
                "error_class": "internal_agent.failed",
                "error_message": "the model stopped",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "finish the ask run failed: {finished}");
    assert_eq!(output(&finished)["status"], "failed");
    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 2, "user + failure answer: {recorded:?}");
    assert_eq!(recorded[1].1, "assistant");
    assert_eq!(
        recorded[1].2,
        "The agent could not answer: internal_agent.failed: the model stopped"
    );
    assert_eq!(
        recorded[1].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure answer names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 1, "{recorded_events:?}");
    assert_eq!(recorded_events[0].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[0].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[0].2["run_id"], json!(run_id));

    // ── succeeded: the last succeeded step's body becomes the answer ────────────────────────
    let (success_card, success_version) = create_card(&fx, json!({})).await;
    let success_run = assign(&fx, success_card, success_version, artifact_id).await;
    link_ask(&fx, conversation_id, success_card, success_run).await;
    let (status, started) = fx
        .running
        .invoke(
            "runs.start",
            TOKEN,
            json!({"id": success_run}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "start the success run: {started}");
    sqlx::query(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, output)
         VALUES ($1, $2, 1, 1, 'agent.run', 'succeeded', $3)",
    )
    .bind(fx.tenant_id)
    .bind(success_run)
    .bind(json!({"body": "The run finished with an answer."}))
    .execute(&fx.pg.super_pool)
    .await
    .expect("insert the succeeded step");
    let (status, succeeded) = fx
        .running
        .invoke(
            "runs.finish",
            TOKEN,
            json!({"id": success_run, "outcome": "succeeded"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "finish the ask run succeeded: {succeeded}");
    assert_eq!(output(&succeeded)["status"], "succeeded");
    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(
        recorded.len(),
        3,
        "user + failure answer + success answer: {recorded:?}"
    );
    assert_eq!(recorded[2].1, "assistant");
    assert_eq!(recorded[2].2, "The run finished with an answer.");
    assert_eq!(
        recorded[2].3,
        json!({
            "card_id": success_card.to_string(),
            "run_id": success_run.to_string(),
        }),
        "the success answer names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 2, "{recorded_events:?}");
    assert_eq!(recorded_events[1].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[1].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[1].2["card_id"], json!(success_card));
    assert_eq!(recorded_events[1].2["run_id"], json!(success_run));
}

/// CD-6.1: a failed workflow node writes the failure answer turn and event in the finish
/// transaction, and a replay writes no duplicate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_workflow_node_writes_the_failure_answer_and_event_once() {
    let fx = fixture().await;
    let conversation_id = asking_conversation(&fx).await;
    let (card_id, _card_version) = create_card(&fx, json!({})).await;
    let suffix = Uuid::now_v7().simple().to_string()[..8].to_owned();

    // A one-node workflow whose action refuses: `cards.get` on an id that does not exist.
    let (status, created) = fx
        .running
        .invoke(
            "workflows.create",
            TOKEN,
            json!({
                "key": format!("ask-fail-{suffix}"),
                "title": "Ask workflow failure",
                "definition": {
                    "schema": 1,
                    "nodes": [{
                        "id": "read",
                        "kind": "action",
                        "action": "cards.get",
                        "input_template": {"id": "{{run.inputs.missing}}"}
                    }],
                    "edges": []
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the workflow: {created}");
    let workflow_id = uuid_of(output(&created), "workflow_id");
    let (status, published) = fx
        .running
        .invoke(
            "workflows.publish",
            TOKEN,
            json!({"workflow_id": workflow_id}),
            Some("1"),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "publish the workflow: {published}");

    let missing = Uuid::now_v7().to_string();
    let (status, started) = fx
        .running
        .invoke(
            "workflow_runs.start",
            TOKEN,
            json!({
                "workflow_id": workflow_id,
                "project_id": fx.project_id,
                "card_id": card_id,
                "inputs": {"missing": missing}
            }),
            None,
            None,
            Some("rid-ask-workflow-fail"),
        )
        .await;
    assert_eq!(status, 201, "start the workflow run: {started}");
    let run_id = uuid_of(output(&started), "id");
    link_ask(&fx, conversation_id, card_id, run_id).await;

    conveyor_actions::workflow::node::execute_node(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .unwrap_or_else(|failure| panic!("the node tick executes: {}", failure.message));
    assert_eq!(run_status(&fx, run_id).await, "failed");
    let (error_class, error_message): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT error_class, error_message FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(run_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the failed workflow run");
    assert_eq!(error_class.as_deref(), Some("workflow_failed"));
    assert_eq!(error_message.as_deref(), Some("a workflow node failed"));

    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 2, "user + failure answer: {recorded:?}");
    assert_eq!(recorded[1].0, 2);
    assert_eq!(recorded[1].1, "assistant");
    assert_eq!(
        recorded[1].2,
        "The agent could not answer: workflow_failed: a workflow node failed"
    );
    assert_eq!(
        recorded[1].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure turn names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 1, "one event: {recorded_events:?}");
    assert_eq!(recorded_events[0].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[0].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[0].2["run_id"], json!(run_id));

    // Idempotent: a replayed tick and a repeated write-back write no second answer or event.
    conveyor_actions::workflow::node::execute_node(&fx.pg.runtime, fx.tenant, "conveyor", run_id)
        .await
        .expect("a tick on a failed run is a no-op");
    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the replayed write-back");
        conveyor_actions::executor::write_back_ask_failure_tx(
            &mut tx,
            fx.tenant,
            run_id,
            "workflow_failed",
            "a workflow node failed",
        )
        .await
        .expect("the replayed write-back is a no-op");
        tx.commit().await.expect("commit the replayed write-back");
    }
    assert_eq!(turns(&fx, conversation_id).await.len(), 2);
    assert_eq!(events(&fx, conversation_id).await.len(), 1);
}

/// CD-6.1: a failed process step writes the failure answer turn and event in the chain
/// transaction, and a replay writes no duplicate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_process_step_writes_the_failure_answer_and_event_once() {
    let fx = fixture().await;
    let conversation_id = asking_conversation(&fx).await;
    let (card_id, _card_version) = create_card(&fx, json!({})).await;
    let suffix = Uuid::now_v7().simple().to_string()[..8].to_owned();
    let sop = support::publish_sop(&fx.running, &format!("ask-step-sop-{suffix}")).await;
    let process_key = format!("ask-step-{suffix}");

    // A one-step process whose action refuses: `cards.get` on an id that does not exist.
    let (status, created) = fx
        .running
        .invoke(
            "processes.create",
            TOKEN,
            json!({
                "key": process_key,
                "title": "Ask step failure",
                "steps": [{
                    "action": "cards.get",
                    "input_template": {"id": "{{run.inputs.missing}}"},
                    "procedure_id": sop
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the process: {created}");
    let process_id = uuid_of(output(&created), "id");
    let (status, published) = fx
        .running
        .invoke(
            "processes.publish",
            TOKEN,
            json!({"process_id": process_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "publish the process: {published}");

    let missing = Uuid::now_v7().to_string();
    let (status, started) = fx
        .running
        .invoke(
            "process_runs.start",
            TOKEN,
            json!({
                "card_id": card_id,
                "process_key": process_key,
                "inputs": {"missing": missing}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "start the process run: {started}");
    let run_id = uuid_of(output(&started), "id");
    link_ask(&fx, conversation_id, card_id, run_id).await;

    conveyor_actions::process::step::execute_step(
        &fx.pg.runtime,
        fx.tenant,
        "conveyor",
        run_id,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("the step executes: {}", failure.message));
    assert_eq!(run_status(&fx, run_id).await, "failed");
    let (error_class, error_message): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT error_class, error_message FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.tenant_id)
    .bind(run_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("read the failed process run");
    assert_eq!(error_class.as_deref(), Some("process_step_failed"));
    let detail = error_message.expect("the failed run records its detail");
    assert!(!detail.is_empty(), "the failed run records a detail");
    let expected = format!("The agent could not answer: process_step_failed: {detail}");

    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 2, "user + failure answer: {recorded:?}");
    assert_eq!(recorded[1].0, 2);
    assert_eq!(recorded[1].1, "assistant");
    assert_eq!(recorded[1].2, expected);
    assert_eq!(
        recorded[1].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the failure turn names its card and run"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 1, "one event: {recorded_events:?}");
    assert_eq!(recorded_events[0].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[0].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[0].2["run_id"], json!(run_id));

    // Idempotent: replaying the step and re-running the write-back write no second turn/event.
    conveyor_actions::process::step::execute_step(
        &fx.pg.runtime,
        fx.tenant,
        "conveyor",
        run_id,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("the replayed step is a no-op: {}", failure.message));
    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the replayed write-back");
        conveyor_actions::executor::write_back_ask_failure_tx(
            &mut tx,
            fx.tenant,
            run_id,
            "process_step_failed",
            &detail,
        )
        .await
        .expect("the replayed write-back is a no-op");
        tx.commit().await.expect("commit the replayed write-back");
    }
    assert_eq!(turns(&fx, conversation_id).await.len(), 2);
    assert_eq!(events(&fx, conversation_id).await.len(), 1);
    assert_eq!(
        message_rows(&fx).await,
        (0, 0),
        "a failed board question writes no message or message_thread row"
    );
}

/// CD-5.4: a notice without an approval id carries `{card_id, run_id, notice: true}` in the
/// database, is written once, and stays distinct from the terminal answer under the same run id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_notice_without_an_approval_id_carries_the_notice_marker_once() {
    let fx = fixture().await;
    let artifact_id = insert_artifact(&fx.pg, fx.tenant).await;
    let conversation_id = asking_conversation(&fx).await;
    let (card_id, card_version) = create_card(&fx, json!({})).await;
    let run_id = assign(&fx, card_id, card_version, artifact_id).await;
    link_ask(&fx, conversation_id, card_id, run_id).await;

    let notice = "The agent needs a decision before it can answer.";
    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the notice write");
        conveyor_actions::executor::write_back_ask_notice_tx(
            &mut tx, fx.tenant, run_id, None, notice,
        )
        .await
        .expect("write the notice without an approval id");
        tx.commit().await.expect("commit the notice");
    }

    let recorded = turns(&fx, conversation_id).await;
    assert_eq!(recorded.len(), 2, "user + notice: {recorded:?}");
    assert_eq!(recorded[1].0, 2);
    assert_eq!(recorded[1].1, "assistant");
    assert_eq!(recorded[1].2, notice);
    assert_eq!(
        recorded[1].3,
        json!({
            "card_id": card_id.to_string(),
            "run_id": run_id.to_string(),
            "notice": true,
        }),
        "a notice without an approval id carries the notice marker"
    );
    let recorded_events = events(&fx, conversation_id).await;
    assert_eq!(recorded_events.len(), 1, "{recorded_events:?}");
    assert_eq!(recorded_events[0].0, "conversation_turn.created");
    assert_eq!(
        recorded_events[0].2["conversation_id"],
        json!(conversation_id)
    );
    assert_eq!(recorded_events[0].2["card_id"], json!(card_id));
    assert_eq!(recorded_events[0].2["run_id"], json!(run_id));

    // Idempotent: a replayed notice write adds no second turn or event.
    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the notice replay");
        conveyor_actions::executor::write_back_ask_notice_tx(
            &mut tx, fx.tenant, run_id, None, notice,
        )
        .await
        .expect("a replayed notice is a no-op");
        tx.commit().await.expect("commit the notice replay");
    }
    assert_eq!(turns(&fx, conversation_id).await.len(), 2);
    assert_eq!(events(&fx, conversation_id).await.len(), 1);

    // The marker keeps the notice distinct from the terminal failure answer under the same run
    // id: the failure answer still lands later and carries no notice marker.
    {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the failure answer");
        conveyor_actions::executor::write_back_ask_failure_tx(
            &mut tx,
            fx.tenant,
            run_id,
            "workflow_failed",
            "a workflow node failed",
        )
        .await
        .expect("write the failure answer after the notice");
        tx.commit().await.expect("commit the failure answer");
    }
    let settled = turns(&fx, conversation_id).await;
    assert_eq!(
        settled.len(),
        3,
        "user + notice + failure answer: {settled:?}"
    );
    assert_eq!(
        settled[2].2,
        "The agent could not answer: workflow_failed: a workflow node failed"
    );
    assert_eq!(
        settled[2].3,
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the terminal failure answer carries no notice marker"
    );
    assert_eq!(events(&fx, conversation_id).await.len(), 2);
}
