//! S7.2 — the asynchronous board question (W2): `POST /api/copilot/conversations/{id}/ask`.
//!
//! A question from the rail creates a card on the conversation subject's project board (or the
//! given lane/board), assigns it to the seat's active conversational binding through the
//! `cards.assign` handoff, starts the bound run, appends the user turn, and — when the bound
//! `internal_agent` run completes — appends the assistant answer turn with meta
//! `{card_id, run_id}` and emits a `conversation:{id}` outbox event. The write-back is keyed on
//! the run id; re-asking creates a fresh card and run; zero `message` / `message_thread` rows
//! are written. Refusals: 404 foreign/absent conversation, 403 `seat_unresolved`, 422
//! `invalid_body`.
//!
//! `cargo test -p conveyor-api --test copilot_ask`.

#[path = "copilot/mod.rs"]
mod copilot;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use conveyor_store::positions::{NewPosition, position_create_tx};
use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

/// The dev-authenticator bearer for `alice` in the seeded `dev-a` tenant.
const TOKEN: &str = "dev:alice";

struct Seeded {
    pg: copilot::support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    user_id: Uuid,
}

/// A fresh tenant with the full catalogue (including the `meeting_action` card type).
async fn seeded() -> Seeded {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    conveyor_actions::board::matrix::clear_cache();
    Seeded {
        pg,
        tenant: seeded.tenant,
        tenant_id: seeded.tenant_id,
        user_id: seeded.user_id,
    }
}

/// A conversational seat, a delivery project its board, and the board's intake lane.
struct Fixture {
    seat: Uuid,
    binding_id: Uuid,
    project_id: Uuid,
    board_id: Uuid,
    intake_list_id: Uuid,
}

async fn fixture(s: &Seeded, running: &copilot::support::Running) -> Fixture {
    let suffix = Uuid::now_v7().simple().to_string()[..8].to_owned();
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, 'Ask board agents', 'active') RETURNING id",
    )
    .bind(s.tenant_id)
    .bind(format!("ask_{suffix}"))
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("capability");
    let allowed_actions: Vec<String> = vec![];
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'agent-model', 'agent@1', $4, $5, 8, 120)
         RETURNING id",
    )
    .bind(s.tenant_id)
    .bind(capability)
    .bind(format!("ask_{suffix}"))
    .bind(json!({"role": "Answer the questions asked in the conversation"}))
    .bind(allowed_actions)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("capability agent");

    let mut tx = conveyor_store::begin_scoped(&s.pg.runtime, s.tenant)
        .await
        .expect("scope the fixture");
    let industry = industry_create_tx(
        &mut tx,
        s.tenant,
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
        s.tenant,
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
        s.tenant,
        &NewJob {
            job_key: "conversation_seat".to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Conversation seat".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "executor_kind": "internal_agent",
                "job_key": "conversation_seat",
                "title": "Conversation seat",
                "charter": "Answer the questions asked in the conversation.",
                "authority": "answer the question in the conversation",
                "model_ref": "release-model",
                "prompt_recipe": "agent@1",
                "grants": [],
                "limits": {"max_iterations": 8, "timeout_secs": 120}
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
    let release = job_release_publish_tx(&mut tx, s.tenant, job.id)
        .await
        .expect("release");
    let binding = job_binding_create_tx(
        &mut tx,
        s.tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: Some(capability),
            meta: json!({
                "authority": "*",
                "limits": {"cost_budget_usd": 100}
            }),
            status: BindingStatus::Active,
        },
        &Registry::builtin(),
    )
    .await
    .expect("conversational binding");
    let seat = position_create_tx(
        &mut tx,
        s.tenant,
        &NewPosition {
            chain: "change".to_owned(),
            scope_kind: "tenant".to_owned(),
            department_id: None,
            portfolio_id: None,
            value_stream_id: None,
            programme_id: None,
            tranche_id: None,
            project_id: None,
            team_id: None,
            work_package_id: None,
            capability_id: None,
            job_id: Some(job.id),
            parent_position_id: None,
            holder_user_id: Some(s.user_id),
            binding_id: Some(binding.id),
            title: "Programme manager".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("create position")
    .id;
    tx.commit().await.expect("commit fixture");

    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Ask board {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create the ask board's project: {created}");
    let project_id: Uuid = created["output"]["id"]
        .as_str()
        .expect("project id")
        .parse()
        .expect("project uuid");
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
    let board_id: Uuid = view["output"]["boards"][0]["id"]
        .as_str()
        .expect("board id")
        .parse()
        .expect("board uuid");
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
    let lane = board["output"]["lists"]
        .as_array()
        .expect("the board's lanes")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .expect("an intake lane");
    let intake_list_id: Uuid = lane["list"]["id"]
        .as_str()
        .expect("intake lane id")
        .parse()
        .expect("lane uuid");

    Fixture {
        seat,
        binding_id: binding.id,
        project_id,
        board_id,
        intake_list_id,
    }
}

async fn create_conversation(
    running: &copilot::support::Running,
    token: &str,
    body: Value,
) -> (u16, Value) {
    running
        .http(
            Method::POST,
            "/api/copilot/conversations",
            Some(token),
            &[],
            Some(body),
        )
        .await
}

async fn ask(
    running: &copilot::support::Running,
    token: &str,
    conversation: Uuid,
    body: Value,
) -> (u16, Value) {
    running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/ask"),
            Some(token),
            &[],
            Some(body),
        )
        .await
}

async fn conversation_turns(
    running: &copilot::support::Running,
    token: &str,
    conversation: Uuid,
) -> Vec<Value> {
    let (status, body) = running
        .http(
            Method::GET,
            &format!("/api/copilot/conversations/{conversation}/turns"),
            Some(token),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "list turns: {body}");
    body["items"].as_array().cloned().unwrap_or_default()
}

/// Every `conversation_turn` row for one conversation, as `(seq, role, body, meta)`.
async fn stored_turns(s: &Seeded, conversation: Uuid) -> Vec<(i32, String, String, Value)> {
    sqlx::query_as(
        "SELECT seq, role, body, meta FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2
          ORDER BY seq",
    )
    .bind(s.tenant_id)
    .bind(conversation)
    .fetch_all(&s.pg.super_pool)
    .await
    .expect("read the stored turns")
}

async fn conversation_events(s: &Seeded, conversation: Uuid) -> Vec<(String, Uuid, Value)> {
    sqlx::query_as(
        "SELECT type, aggregate_id, payload FROM event
          WHERE tenant_id = $1 AND topic = $2
          ORDER BY seq",
    )
    .bind(s.tenant_id)
    .bind(format!("conversation:{conversation}"))
    .fetch_all(&s.pg.super_pool)
    .await
    .expect("read the conversation events")
}

/// Queue one complete chat-completions answer for the stub provider.
fn model_answer(model: &copilot::Model, text: &str) {
    model.push(json!({
        "id": "chatcmpl-ask-board",
        "model": "stub-model",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": text},
            "finish_reason": "stop"
        }],
        "usage": {"prompt_tokens": 5, "completion_tokens": 5, "total_tokens": 10}
    }));
}

/// Cap the tenant's `turn` kind at one and pre-charge exactly one event, so the tenant is AT the
/// cap (the same fixture `copilot_quota.rs` uses).
async fn put_at_turn_cap(pg: &copilot::support::Pg, tenant: Uuid) {
    let tenant_id = TenantId::from_uuid(tenant).expect("non-nil tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant_id)
        .await
        .expect("scope the cap fixture");
    sqlx::query(
        "UPDATE app_licence SET raw = $3, checked_at = now()
          WHERE tenant_id = $1 AND app_key = $2",
    )
    .bind(tenant)
    .bind("conveyor")
    .bind(json!({"active": true, "status": "active", "usage_caps": {"turn": 1}}))
    .execute(&mut *tx)
    .await
    .expect("declare the turn cap");
    sqlx::query(
        "INSERT INTO usage_event (tenant_id, kind, subject, quantity)
         VALUES ($1, 'turn', 'seed', 1)",
    )
    .bind(tenant)
    .execute(&mut *tx)
    .await
    .expect("seed the metered turn");
    tx.commit().await.expect("commit the cap fixture");
}

/// Create a second delivery project and return its default board id (for lane-mismatch tests).
async fn create_project_board(running: &copilot::support::Running, token: &str) -> (Uuid, Uuid) {
    let (status, created) = running
        .invoke(
            "projects.create",
            token,
            json!({
                "title": format!("Other board {}", Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "create another project: {created}");
    let project_id: Uuid = created["output"]["id"]
        .as_str()
        .expect("project id")
        .parse()
        .expect("project uuid");
    let (status, view) = running
        .invoke(
            "projects.get",
            token,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "read the other project: {view}");
    let board_id: Uuid = view["output"]["boards"][0]["id"]
        .as_str()
        .expect("board id")
        .parse()
        .expect("board uuid");
    (project_id, board_id)
}

async fn card_count(s: &Seeded, live: Option<bool>) -> i64 {
    let sql = match live {
        Some(true) => "SELECT count(*) FROM card WHERE tenant_id = $1 AND archived_at IS NULL",
        Some(false) => "SELECT count(*) FROM card WHERE tenant_id = $1 AND archived_at IS NOT NULL",
        None => "SELECT count(*) FROM card WHERE tenant_id = $1",
    };
    sqlx::query_scalar(sql)
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count cards")
}

async fn question_artifact_count(s: &Seeded) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM architecture_artifact
          WHERE tenant_id = $1 AND meta->>'role' = 'board_question'",
    )
    .bind(s.tenant_id)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("count board question artefacts")
}

async fn run_count(s: &Seeded) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count runs")
}

async fn message_rows(s: &Seeded) -> (i64, i64) {
    let messages: i64 = sqlx::query_scalar("SELECT count(*) FROM message WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count message rows");
    let threads: i64 =
        sqlx::query_scalar("SELECT count(*) FROM message_thread WHERE tenant_id = $1")
            .bind(s.tenant_id)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("count message_thread rows");
    (messages, threads)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ask_creates_a_question_card_and_the_bound_run_answers_the_conversation() {
    let s = seeded().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&s.pg, &model).await;
    let fx = fixture(&s, &running).await;

    // A seat conversation anchored to the project: the board is derived from the subject's board.
    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Release check-in",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the seat conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");

    // ── the ask queues the card and the bound run ───────────────────────────────────────────
    let (status, queued) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "  What is blocking the release?  "}),
    )
    .await;
    assert_eq!(status, 202, "ask: {queued}");
    assert_eq!(queued["conversation_id"], json!(conversation.to_string()));
    assert_eq!(queued["status"], "queued");
    let card_id: Uuid = queued["card_id"]
        .as_str()
        .expect("card id")
        .parse()
        .expect("card uuid");
    let run_id: Uuid = queued["run_id"]
        .as_str()
        .expect("run id")
        .parse()
        .expect("run uuid");

    let turns = conversation_turns(&running, TOKEN, conversation).await;
    assert_eq!(turns.len(), 1, "the user turn: {turns:?}");
    assert_eq!(turns[0]["role"], "user");
    assert_eq!(turns[0]["body"], "What is blocking the release?");
    assert_eq!(
        turns[0]["meta"],
        json!({"ask_run_id": run_id.to_string()}),
        "the user turn is keyed on the ask run id"
    );

    // The card sits on the subject project's intake lane, assigned to the seat's active binding.
    let card: (Uuid, Uuid, Option<Uuid>, Value, String, String) = sqlx::query_as(
        "SELECT list_id, board_id, job_binding_id, meta, description, name
           FROM card WHERE tenant_id = $1 AND id = $2",
    )
    .bind(s.tenant_id)
    .bind(card_id)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("read the question card");
    assert_eq!(
        card.0, fx.intake_list_id,
        "derived from the subject project's board"
    );
    assert_eq!(card.1, fx.board_id);
    assert_eq!(
        card.2,
        Some(fx.binding_id),
        "assigned to the seat's job binding"
    );
    assert_eq!(card.4, "What is blocking the release?");
    assert!(card.5.starts_with("Question:"), "card name: {}", card.5);
    let handoff = &card.3["handoff"];
    let acceptance = handoff["acceptance"].as_array().expect("acceptance");
    assert!(
        acceptance
            .iter()
            .any(|line| line.as_str() == Some("Answer the question in the conversation")),
        "acceptance names the conversation answer: {handoff}"
    );
    let artifact_id: Uuid = handoff["artifact_ids"][0]
        .as_str()
        .expect("handoff artefact id")
        .parse()
        .expect("artefact uuid");
    assert_eq!(card.3["conversation_id"], json!(conversation.to_string()));
    assert_eq!(
        card.3["ask"]["run_id"],
        json!(run_id.to_string()),
        "the card meta records the run link"
    );

    // The question artefact carries the conversation link.
    let artifact: (Value, String, String) = sqlx::query_as(
        "SELECT meta, title, scope FROM architecture_artifact
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(s.tenant_id)
    .bind(artifact_id)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("read the question artefact");
    assert_eq!(artifact.0["role"], "board_question");
    assert_eq!(
        artifact.0["conversation_id"],
        json!(conversation.to_string())
    );
    assert_eq!(artifact.2, format!("conversation:{conversation}"));
    assert!(artifact.1.starts_with("Board question:"), "{}", artifact.1);

    // The bound run is queued with the seat's binding and the card's project.
    let run: (String, Option<Uuid>, Option<Uuid>, Uuid) = sqlx::query_as(
        "SELECT status, card_id, job_binding_id, project_id FROM run
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(s.tenant_id)
    .bind(run_id)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("read the bound run");
    assert_eq!(run.0, "queued");
    assert_eq!(run.1, Some(card_id));
    assert_eq!(run.2, Some(fx.binding_id));
    assert_eq!(run.3, fx.project_id);
    let execute_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'run.execute'
            AND payload->>'run_id' = $2 AND status = 'pending'",
    )
    .bind(s.tenant_id)
    .bind(run_id.to_string())
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("count run.execute jobs");
    assert_eq!(execute_jobs, 1, "the handoff enqueued the run.execute job");

    // The conversation meta records the run→card link.
    let conversation_meta: Value =
        sqlx::query_scalar("SELECT meta FROM conversation WHERE tenant_id = $1 AND id = $2")
            .bind(s.tenant_id)
            .bind(conversation)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("read the conversation meta");
    assert_eq!(
        conversation_meta.pointer(&format!("/asks/{run_id}/card_id")),
        Some(&json!(card_id.to_string()))
    );

    // The ask emitted a conversation:{id} event for the user turn.
    let queued_events = conversation_events(&s, conversation).await;
    assert_eq!(queued_events.len(), 1, "{queued_events:?}");
    assert_eq!(queued_events[0].0, "conversation_turn.created");
    assert_eq!(queued_events[0].2["card_id"], json!(card_id));

    // ── the bound run completes: the answer lands in the conversation ───────────────────────
    model_answer(&model, "The release is waiting on the security review.");
    conveyor_actions::executor::execute_run(&s.pg.runtime, s.tenant, "conveyor", run_id)
        .await
        .expect("run.execute");
    let run_status: String =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(s.tenant_id)
            .bind(run_id)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("read the run status");
    assert_eq!(run_status, "succeeded");

    let turns = conversation_turns(&running, TOKEN, conversation).await;
    assert_eq!(turns.len(), 2, "user + answer: {turns:?}");
    assert_eq!(turns[1]["role"], "assistant");
    assert_eq!(
        turns[1]["body"],
        "The release is waiting on the security review."
    );
    assert_eq!(
        turns[1]["meta"],
        json!({"card_id": card_id.to_string(), "run_id": run_id.to_string()}),
        "the answer turn names its card and run"
    );
    let answer_events = conversation_events(&s, conversation).await;
    assert_eq!(answer_events.len(), 2, "{answer_events:?}");
    let answer_turn_id: Uuid = turns[1]["id"]
        .as_str()
        .expect("turn id")
        .parse()
        .expect("uuid");
    let answer_event = &answer_events[1];
    assert_eq!(answer_event.0, "conversation_turn.created");
    assert_eq!(answer_event.1, answer_turn_id);
    assert_eq!(answer_event.2["conversation_id"], json!(conversation));
    assert_eq!(answer_event.2["card_id"], json!(card_id));
    assert_eq!(answer_event.2["run_id"], json!(run_id));

    // Completion is idempotent: a replayed run.execute writes nothing.
    conveyor_actions::executor::execute_run(&s.pg.runtime, s.tenant, "conveyor", run_id)
        .await
        .expect("a second run.execute is a no-op");
    assert_eq!(stored_turns(&s, conversation).await.len(), 2);
    assert_eq!(conversation_events(&s, conversation).await.len(), 2);

    // ── a re-ask creates a fresh card and run, and its answer also lands once ────────────────
    model_answer(&model, "The second answer.");
    let (status, again) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "And what about the next release?"}),
    )
    .await;
    assert_eq!(status, 202, "re-ask: {again}");
    assert_eq!(again["conversation_id"], json!(conversation.to_string()));
    assert_eq!(again["status"], "queued");
    let second_card: Uuid = again["card_id"].as_str().unwrap().parse().unwrap();
    let second_run: Uuid = again["run_id"].as_str().unwrap().parse().unwrap();
    assert_ne!(second_card, card_id, "a re-ask is a fresh card");
    assert_ne!(second_run, run_id, "a re-ask is a fresh run");
    conveyor_actions::executor::execute_run(&s.pg.runtime, s.tenant, "conveyor", second_run)
        .await
        .expect("run.execute the re-ask");

    let turns = stored_turns(&s, conversation).await;
    assert_eq!(turns.len(), 4, "user, answer, user, answer: {turns:?}");
    assert_eq!(turns[2].1, "user");
    assert_eq!(turns[2].2, "And what about the next release?");
    assert_eq!(turns[3].1, "assistant");
    assert_eq!(turns[3].2, "The second answer.");
    assert_eq!(
        turns[3].3,
        json!({
            "card_id": second_card.to_string(),
            "run_id": second_run.to_string(),
        })
    );
    assert_eq!(
        conversation_events(&s, conversation).await.len(),
        4,
        "two user events + two answer events"
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.create").await,
        2
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.assign").await,
        2
    );

    // Board async: zero message/message_thread rows for the whole flow (D92/D93).
    assert_eq!(
        message_rows(&s).await,
        (0, 0),
        "a board question writes no message or message_thread row"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_seat_less_conversation_is_refused_until_a_position_overrides_it() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;

    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Unseated conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the unseated conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");

    let before_cards: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count cards before");
    let (status, refused) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "Who owns the risk register?"}),
    )
    .await;
    assert_eq!(status, 403, "seat-less ask: {refused}");
    assert_eq!(refused["type"], "seat_unresolved", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("no conversational seat")),
        "{refused}"
    );
    // A position override that names no position is a genuine seat-resolution refusal: 403
    // `seat_unresolved`, still before any card or run write.
    let (status, unknown_seat) = ask(
        &running,
        TOKEN,
        conversation,
        json!({
            "body": "Who owns the risk register?",
            "position_id": Uuid::now_v7(),
        }),
    )
    .await;
    assert_eq!(status, 403, "unknown seat override: {unknown_seat}");
    assert_eq!(unknown_seat["type"], "seat_unresolved", "{unknown_seat}");
    assert!(
        stored_turns(&s, conversation).await.is_empty(),
        "a refused ask appends no turn"
    );
    let after_cards: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count cards after");
    assert_eq!(after_cards, before_cards, "a refused ask creates no card");
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count runs");
    assert_eq!(runs, 0, "a refused ask starts no run");
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.create").await,
        0
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.assign").await,
        0
    );

    // The request's `position_id` is the override for a seat-less conversation.
    let (status, queued) = ask(
        &running,
        TOKEN,
        conversation,
        json!({
            "body": "Who owns the risk register?",
            "position_id": fx.seat,
            "list_id": fx.intake_list_id,
        }),
    )
    .await;
    assert_eq!(status, 202, "override ask: {queued}");
    assert_eq!(queued["status"], "queued");
    let card_id: Uuid = queued["card_id"].as_str().unwrap().parse().unwrap();
    let run_id: Uuid = queued["run_id"].as_str().unwrap().parse().unwrap();
    let card_row: (Uuid, Option<Uuid>) =
        sqlx::query_as("SELECT list_id, job_binding_id FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(s.tenant_id)
            .bind(card_id)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("read the override card");
    assert_eq!(card_row.0, fx.intake_list_id, "the given lane was used");
    assert_eq!(card_row.1, Some(fx.binding_id));
    let run_row: (String, Option<Uuid>) =
        sqlx::query_as("SELECT status, job_binding_id FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(s.tenant_id)
            .bind(run_id)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("read the override run");
    assert_eq!(run_row.0, "queued");
    assert_eq!(run_row.1, Some(fx.binding_id));
    let turns = stored_turns(&s, conversation).await;
    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].1, "user");
    assert_eq!(turns[0].2, "Who owns the risk register?");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_users_conversation_is_404_and_a_blank_body_is_422() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;

    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Alice's conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the seat conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");
    copilot::member(&s.pg, s.tenant_id, "dave", "member").await;

    // Another user's conversation is the same 404 as an absent one.
    let (status, foreign) = ask(
        &running,
        "dev:dave",
        conversation,
        json!({"body": "What is blocking the release?"}),
    )
    .await;
    assert_eq!(status, 404, "another user's conversation: {foreign}");
    let absent = Uuid::now_v7();
    let (status, missing) = ask(
        &running,
        TOKEN,
        absent,
        json!({"body": "What is blocking the release?"}),
    )
    .await;
    assert_eq!(status, 404, "an absent conversation: {missing}");

    // A blank body is refused 422 invalid_body before any write.
    for blank in ["", "   \n\t  "] {
        let (status, refused) = ask(&running, TOKEN, conversation, json!({"body": blank})).await;
        assert_eq!(status, 422, "blank body {blank:?}: {refused}");
        assert_eq!(refused["type"], "invalid_body", "{refused}");
    }

    // A caller who owns the conversation still meets the action's own scope refusal: a viewer
    // cannot write a card or start a run, and the action error propagates as RFC 9457.
    let (status, dave_created) = create_conversation(
        &running,
        "dev:dave",
        json!({
            "title": "Dave's conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create dave's conversation: {dave_created}");
    let dave_conversation: Uuid = dave_created["id"]
        .as_str()
        .expect("id")
        .parse()
        .expect("uuid");
    let (status, refused) = ask(
        &running,
        "dev:dave",
        dave_conversation,
        json!({"body": "Who owns the risk register?"}),
    )
    .await;
    assert_eq!(status, 403, "a viewer's ask: {refused}");
    assert_eq!(refused["type"], "action-forbidden", "{refused}");
    assert!(
        stored_turns(&s, dave_conversation).await.is_empty(),
        "a refused ask appends no turn"
    );

    // Nothing was appended, created or started by any refusal.
    assert!(
        stored_turns(&s, conversation).await.is_empty(),
        "no turn was appended"
    );
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count runs");
    assert_eq!(runs, 0, "no run was started");
    let assignment_events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1 AND topic = $2")
            .bind(s.tenant_id)
            .bind(format!("conversation:{conversation}"))
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("count conversation events");
    assert_eq!(assignment_events, 0, "no conversation event was emitted");
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.create").await,
        0
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.assign").await,
        0
    );
    assert_eq!(message_rows(&s).await, (0, 0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ask_at_the_turn_cap_is_refused_429_before_any_write() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;

    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Capped conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the seat conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");

    put_at_turn_cap(&s.pg, s.tenant_id).await;
    let before_cards: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count cards before");
    let before_usage: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = 'turn'",
    )
    .bind(s.tenant_id)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("count turn usage before");

    // The tenant-wide `turn` cap is checked before the user turn append and before any card or
    // run write, exactly like the turns route (`429 usage_quota_exceeded`).
    let (status, refused) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "Will this ask exceed the tenant turn cap?"}),
    )
    .await;
    assert_eq!(status, 429, "over-cap ask: {refused}");
    assert_eq!(refused["type"], "usage_quota_exceeded", "{refused}");

    assert!(
        stored_turns(&s, conversation).await.is_empty(),
        "a refused ask appends no user turn"
    );
    let after_cards: i64 = sqlx::query_scalar("SELECT count(*) FROM card WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count cards after");
    assert_eq!(after_cards, before_cards, "a refused ask creates no card");
    let runs: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1")
        .bind(s.tenant_id)
        .fetch_one(&s.pg.super_pool)
        .await
        .expect("count runs");
    assert_eq!(runs, 0, "a refused ask starts no run");
    assert!(
        conversation_events(&s, conversation).await.is_empty(),
        "a refused ask emits no conversation event"
    );
    let after_usage: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = 'turn'",
    )
    .bind(s.tenant_id)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("count turn usage after");
    assert_eq!(after_usage, before_usage, "a refused ask is not charged");
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.create").await,
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_member_ask_is_refused_403_with_no_card_run_or_turn_written() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;
    copilot::member(&s.pg, s.tenant_id, "mallory", "member").await;

    let (status, created) = create_conversation(
        &running,
        "dev:mallory",
        json!({
            "title": "Member conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the member conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");

    let cards_before = card_count(&s, None).await;
    let artifacts_before = question_artifact_count(&s).await;
    let (status, refused) = ask(
        &running,
        "dev:mallory",
        conversation,
        json!({"body": "Who owns the risk register?"}),
    )
    .await;
    assert_eq!(status, 403, "a member ask: {refused}");
    assert_eq!(refused["type"], "action-forbidden", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("cards") || detail.contains("forbidden")),
        "the refusal names the missing authority: {refused}"
    );

    // No orphan writes before the refusal: no card, artefact, run, turn, link or event.
    assert_eq!(card_count(&s, None).await, cards_before, "no card written");
    assert_eq!(
        question_artifact_count(&s).await,
        artifacts_before,
        "no artefact written"
    );
    assert_eq!(run_count(&s).await, 0, "no run written");
    assert!(
        stored_turns(&s, conversation).await.is_empty(),
        "no turn written"
    );
    assert!(
        conversation_events(&s, conversation).await.is_empty(),
        "no conversation event"
    );
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM conversation WHERE tenant_id = $1 AND id = $2")
            .bind(s.tenant_id)
            .bind(conversation)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("read the conversation meta");
    assert!(
        meta.get("asks").is_none(),
        "no ask link was recorded: {meta}"
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.create").await,
        0
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.assign").await,
        0
    );
    assert_eq!(message_rows(&s).await, (0, 0));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_archived_conversation_is_409_before_the_turn_cap_and_writes_nothing() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;

    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Archived conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the seat conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");
    sqlx::query("UPDATE conversation SET status = 'archived' WHERE tenant_id = $1 AND id = $2")
        .bind(s.tenant_id)
        .bind(conversation)
        .execute(&s.pg.super_pool)
        .await
        .expect("archive the conversation");

    // Even at the turn cap the archived refusal wins over the quota 429, and an unknown
    // conversation is 404, not 429: both refusals precede the cap check.
    put_at_turn_cap(&s.pg, s.tenant_id).await;
    let cards_before = card_count(&s, None).await;
    let (status, refused) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "What is blocking the release?"}),
    )
    .await;
    assert_eq!(status, 409, "archived conversation at the cap: {refused}");
    assert_eq!(refused["type"], "conflict", "{refused}");
    assert!(
        refused["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("archived")),
        "the refusal names the archive: {refused}"
    );

    let missing = Uuid::now_v7();
    let (status, unknown) = ask(
        &running,
        TOKEN,
        missing,
        json!({"body": "What is blocking the release?"}),
    )
    .await;
    assert_eq!(status, 404, "unknown conversation at the cap: {unknown}");

    assert!(stored_turns(&s, conversation).await.is_empty());
    assert!(conversation_events(&s, conversation).await.is_empty());
    assert_eq!(card_count(&s, None).await, cards_before, "no card written");
    assert_eq!(run_count(&s).await, 0, "no run started");
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.create").await,
        0
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.assign").await,
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lane_refusals_are_422_and_a_retry_after_them_appends_one_user_turn() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;

    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Lane refusal conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the seat conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");
    let archive_lane: Uuid = sqlx::query_scalar(
        "SELECT id FROM list
          WHERE tenant_id = $1 AND board_id = $2 AND kind = 'archive'
          ORDER BY position, id LIMIT 1",
    )
    .bind(s.tenant_id)
    .bind(fx.board_id)
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("the board's archive lane");
    let (_other_project, other_board) = create_project_board(&running, TOKEN).await;

    let cards_before = card_count(&s, None).await;
    let refusals = [
        (
            "unknown lane",
            json!({"body": "What is blocking the release?", "list_id": Uuid::now_v7()}),
        ),
        (
            "archive lane",
            json!({"body": "What is blocking the release?", "list_id": archive_lane}),
        ),
        (
            "lane/board mismatch",
            json!({
                "body": "What is blocking the release?",
                "list_id": fx.intake_list_id,
                "board_id": other_board,
            }),
        ),
        (
            "unknown board",
            json!({"body": "What is blocking the release?", "board_id": Uuid::now_v7()}),
        ),
    ];
    for (label, body) in refusals {
        let (status, refused) = ask(&running, TOKEN, conversation, body).await;
        assert_eq!(status, 422, "{label}: {refused}");
        assert_eq!(refused["type"], "lane_unresolved", "{label}: {refused}");
    }

    assert!(
        stored_turns(&s, conversation).await.is_empty(),
        "lane refusals append no user turn"
    );
    assert!(
        conversation_events(&s, conversation).await.is_empty(),
        "lane refusals emit no conversation event"
    );
    assert_eq!(card_count(&s, None).await, cards_before, "no card written");
    assert_eq!(run_count(&s).await, 0, "no run started");
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.create").await,
        0
    );
    assert_eq!(
        copilot::invocations(&s.pg, s.tenant_id, "cards.assign").await,
        0
    );

    // A valid retry after the refusals appends exactly one user turn and one event.
    let (status, queued) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "What is blocking the release?"}),
    )
    .await;
    assert_eq!(status, 202, "retry after lane refusals: {queued}");
    let turns = stored_turns(&s, conversation).await;
    assert_eq!(turns.len(), 1, "exactly one user turn: {turns:?}");
    assert_eq!(turns[0].1, "user");
    assert_eq!(turns[0].2, "What is blocking the release?");
    let events = conversation_events(&s, conversation).await;
    assert_eq!(events.len(), 1, "one conversation event: {events:?}");
    assert_eq!(events[0].0, "conversation_turn.created");
    assert_eq!(events[0].2["card_id"], queued["card_id"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_assign_refusal_cleans_up_and_a_retry_appends_exactly_one_user_turn() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;

    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Assign refusal conversation",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the seat conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");

    // The tenant andon cord makes `cards.assign` refuse after the card and artefact exist.
    let (status, engaged) = running
        .invoke(
            "andon.engage",
            TOKEN,
            json!({"reason": "ask assign refusal test"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "engage the andon cord: {engaged}");

    let cards_before = card_count(&s, None).await;
    let live_before = card_count(&s, Some(true)).await;
    let archived_before = card_count(&s, Some(false)).await;
    let artifacts_before = question_artifact_count(&s).await;
    let runs_before = run_count(&s).await;

    let (status, refused) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "What is blocking the release?"}),
    )
    .await;
    assert_eq!(status, 409, "assign refusal: {refused}");
    assert_eq!(refused["type"], "andon-engaged", "{refused}");

    // No user turn, event or link was written, no run started; the orphan card is archived and
    // the orphan artefact deleted (best-effort cleanup), so nothing live remains on the board.
    assert!(
        stored_turns(&s, conversation).await.is_empty(),
        "an assign refusal leaves no user turn"
    );
    assert!(
        conversation_events(&s, conversation).await.is_empty(),
        "an assign refusal emits no conversation event"
    );
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM conversation WHERE tenant_id = $1 AND id = $2")
            .bind(s.tenant_id)
            .bind(conversation)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("read the conversation meta");
    assert!(
        meta.get("asks").is_none(),
        "an assign refusal records no ask link: {meta}"
    );
    assert_eq!(run_count(&s).await, runs_before, "no run started");
    assert_eq!(
        card_count(&s, Some(true)).await,
        live_before,
        "the orphan card is not left live on the board"
    );
    assert_eq!(
        card_count(&s, Some(false)).await,
        archived_before + 1,
        "the orphan card is archived"
    );
    assert_eq!(
        card_count(&s, None).await,
        cards_before + 1,
        "the card row remains archived, not deleted"
    );
    assert_eq!(
        question_artifact_count(&s).await,
        artifacts_before,
        "the orphan question artefact is deleted"
    );

    // Release the cord and retry: exactly one user turn and one event for the ask.
    let (status, released) = running
        .invoke("andon.release", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "release the andon cord: {released}");
    let (status, queued) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "What is blocking the release?"}),
    )
    .await;
    assert_eq!(status, 202, "retry after assign refusal: {queued}");
    let turns = stored_turns(&s, conversation).await;
    assert_eq!(
        turns.len(),
        1,
        "a retry after refusal appends exactly one user turn: {turns:?}"
    );
    assert_eq!(turns[0].1, "user");
    assert_eq!(turns[0].2, "What is blocking the release?");
    let events = conversation_events(&s, conversation).await;
    assert_eq!(events.len(), 1, "one conversation event: {events:?}");
    assert_eq!(events[0].0, "conversation_turn.created");
    assert_eq!(events[0].2["card_id"], queued["card_id"]);
    let card_id = queued["card_id"].as_str().expect("card id");
    let run_id = queued["run_id"].as_str().expect("run id");
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM conversation WHERE tenant_id = $1 AND id = $2")
            .bind(s.tenant_id)
            .bind(conversation)
            .fetch_one(&s.pg.super_pool)
            .await
            .expect("read the conversation meta");
    assert_eq!(
        meta.pointer(&format!("/asks/{run_id}/card_id")),
        Some(&json!(card_id)),
        "the successful retry records the ask link: {meta}"
    );
    assert_eq!(run_count(&s).await, runs_before + 1, "one run started");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_ask_user_turn_is_appended_at_most_once_per_run() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;
    let fx = fixture(&s, &running).await;
    let (status, created) = create_conversation(
        &running,
        TOKEN,
        json!({
            "title": "Idempotent finalize",
            "subject_kind": "project",
            "subject_id": fx.project_id,
            "position_id": fx.seat,
        }),
    )
    .await;
    assert_eq!(status, 201, "create the conversation: {created}");
    let conversation: Uuid = created["id"].as_str().expect("id").parse().expect("uuid");
    let run_id = Uuid::now_v7();

    // The final transaction may be retried after an ambiguous commit error; the same run id
    // must not append the user turn twice.
    let mut tx = conveyor_store::begin_scoped(&s.pg.runtime, s.tenant)
        .await
        .expect("scope the finalize");
    let first = conveyor_store::copilot::append_ask_user_turn_tx(
        &mut tx,
        s.tenant,
        conversation,
        run_id,
        "What is blocking the release?",
    )
    .await
    .expect("the first finalize");
    let second = conveyor_store::copilot::append_ask_user_turn_tx(
        &mut tx,
        s.tenant,
        conversation,
        run_id,
        "What is blocking the release?",
    )
    .await
    .expect("the retried finalize is idempotent");
    tx.commit().await.expect("commit the finalize");
    assert!(first.is_some(), "the first call appends the user turn");
    assert!(second.is_none(), "the retried call appends nothing");

    let turns = stored_turns(&s, conversation).await;
    assert_eq!(turns.len(), 1, "exactly one user turn: {turns:?}");
    assert_eq!(turns[0].1, "user");
    assert_eq!(turns[0].2, "What is blocking the release?");
    assert_eq!(
        turns[0].3,
        json!({"ask_run_id": run_id.to_string()}),
        "the user turn is keyed on the ask run id"
    );

    // The ask route records the same key on the user turn it writes.
    let (status, queued) = ask(
        &running,
        TOKEN,
        conversation,
        json!({"body": "And what about the next release?"}),
    )
    .await;
    assert_eq!(status, 202, "ask: {queued}");
    let ask_run: Uuid = queued["run_id"].as_str().unwrap().parse().unwrap();
    let turns = stored_turns(&s, conversation).await;
    assert_eq!(turns.len(), 2, "{turns:?}");
    assert_eq!(
        turns[1].3,
        json!({"ask_run_id": ask_run.to_string()}),
        "the route's user turn carries the ask run id key"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_finished_run_with_no_step_body_answers_with_the_fixed_fallback() {
    let s = seeded().await;
    let running = copilot::support::Running::start(&s.pg).await;

    // A project, a conversation and a running run linked by the ask link a board question
    // records. No `run_step` exists, so the run finishes with no recorded step output body.
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, $2, 'Fallback project') RETURNING id",
    )
    .bind(s.tenant_id)
    .bind(format!("FALLBACK-{}", Uuid::now_v7().simple()))
    .fetch_one(&s.pg.super_pool)
    .await
    .expect("project");
    let card_id = Uuid::now_v7();
    let mut tx = conveyor_store::begin_scoped(&s.pg.runtime, s.tenant)
        .await
        .expect("scope the fallback fixture");
    let conversation = conveyor_store::copilot::insert_conversation_tx(
        &mut tx,
        s.tenant,
        &conveyor_store::copilot::NewConversation {
            user_id: Some(s.user_id),
            project_id: Some(project_id),
            subject_kind: None,
            subject_id: None,
            position_id: None,
            title: "Fallback answer".to_owned(),
        },
    )
    .await
    .expect("conversation")
    .id;
    let run = conveyor_store::run::insert_run_tx(
        &mut tx,
        s.tenant,
        &conveyor_store::run::NewRun::new(project_id, None),
    )
    .await
    .expect("run");
    conveyor_store::run::transition_run_tx(
        &mut tx,
        s.tenant,
        run.id,
        conveyor_domain::RunStatus::Running,
    )
    .await
    .expect("start the run");
    conveyor_store::copilot::record_ask_link_tx(
        &mut tx,
        s.tenant,
        conversation,
        card_id,
        run.id,
        Uuid::now_v7(),
    )
    .await
    .expect("record the ask link");
    tx.commit().await.expect("commit the fallback fixture");

    // CD-6.2: `runs.finish` succeeds with no step output body and answers with the fixed text.
    let (status, finished) = running
        .invoke(
            "runs.finish",
            TOKEN,
            json!({"id": run.id.to_string(), "outcome": "succeeded"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "runs.finish: {finished}");

    let turns = stored_turns(&s, conversation).await;
    assert_eq!(turns.len(), 1, "the fallback answer turn: {turns:?}");
    assert_eq!(turns[0].1, "assistant");
    assert_eq!(
        turns[0].2,
        "The agent finished the run without a recorded answer."
    );
    assert_eq!(
        turns[0].3,
        json!({"card_id": card_id.to_string(), "run_id": run.id.to_string()}),
        "the fallback answer names its card and run"
    );
    let events = conversation_events(&s, conversation).await;
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!(events[0].0, "conversation_turn.created");
}
