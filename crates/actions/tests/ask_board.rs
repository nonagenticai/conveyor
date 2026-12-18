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

mod support;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::begin_scoped;
use conveyor_store::copilot::{
    NewConversation, NewTurn, append_answer_turn_tx, append_turn_tx, insert_conversation_tx,
    record_ask_link_tx,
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
        if let Ok(response) = client.get(format!("{base}/health")).send().await {
            if response.status().is_success() {
                return base;
            }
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
    support::set_env("CONVEYOR_EXTERNAL_INFERENCE_URL", &router);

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
    let duplicate = {
        let mut tx = begin_scoped(&fx.pg.runtime, fx.tenant)
            .await
            .expect("scope the duplicate write");
        let turn = append_answer_turn_tx(
            &mut tx,
            fx.tenant,
            conversation_id,
            card_id,
            run_id,
            "a second answer",
        )
        .await
        .expect("the duplicate append is not an error");
        tx.commit().await.expect("commit the duplicate write");
        turn
    };
    assert!(duplicate.is_none(), "the run id keys the answer turn");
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
    support::set_env("CONVEYOR_EXTERNAL_INFERENCE_URL", &router);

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
    let expected = format!(
        "The agent could not answer: {}: {}",
        error_class.as_deref().unwrap_or(""),
        error_message.as_deref().unwrap_or("")
    );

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
