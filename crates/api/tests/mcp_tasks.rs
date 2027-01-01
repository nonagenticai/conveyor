//! S06c — the MCP tasks extension (`io.modelcontextprotocol/tasks`) over the conveyor's `/mcp`.
//!
//! The task IS a run: `projects.execute` starts (or re-attaches to) the project's published
//! start process on its start card, the task id is that start-card run's id, and
//! `tasks/get|update|cancel` read and mutate the same rows the HTTP surface does. This file proves the S06c §7 property table over the real transport:
//! the extension is advertised; a call starts a task; a pending approval surfaces as an
//! `inputRequest`; an answer decides it (idempotently); a blank-reason rejection stays open;
//! terminal runs map to `completed` / `cancelled`; and every ownership failure is one `-32602`
//! with no oracle (including a cross-tenant id).
//!
//! Claim boundary: the conveyor's side only. A client that does NOT declare the extension is
//! refused by rmcp itself (`-32021`), and a server restart mid-wait is a durability property
//! of Postgres, not of an in-memory manager — there is none here.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::type_question::{Subject, lock_project_tx, open_tx};
use serde_json::{Value, json};
use uuid::Uuid;

/// The extension identifier (SEP-2663).
const TASKS_EXTENSION: &str = "io.modelcontextprotocol/tasks";

/// What a task-capable client declares at `initialize`.
fn declaring_capabilities() -> Value {
    json!({ "extensions": { TASKS_EXTENSION: {} } })
}

async fn task_get(mcp: &mut support::Mcp, task_id: &str) -> Value {
    let envelope = mcp.raw("tasks/get", json!({"taskId": task_id})).await;
    envelope
        .get("result")
        .cloned()
        .unwrap_or_else(|| panic!("tasks/get {task_id} failed: {envelope}"))
}

async fn rpc_error(mcp: &mut support::Mcp, method: &str, params: Value) -> i64 {
    let envelope = mcp.raw(method, params).await;
    envelope
        .get("error")
        .and_then(|error| error.get("code"))
        .and_then(Value::as_i64)
        .unwrap_or_else(|| panic!("expected a JSON-RPC error, got {envelope}"))
}

async fn scoped_scalar(
    pg: &support::Pg,
    tenant: TenantId,
    sql: &'static str,
    id: &str,
) -> Option<String> {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    sqlx::query_scalar(sql)
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .expect("scoped read")
}

async fn approval_status(pg: &support::Pg, tenant: TenantId, id: &str) -> String {
    scoped_scalar(
        pg,
        tenant,
        "SELECT status FROM approval WHERE id = $1::uuid",
        id,
    )
    .await
    .expect("the approval exists")
}

/// The one decision a gate carries: `(decision, note, decided_by_kind, via)`.
async fn decision_row(
    pg: &support::Pg,
    tenant: TenantId,
    approval: &str,
) -> Option<(String, String, String, Value)> {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scoped tx");
    sqlx::query_as(
        "SELECT decision, note, decided_by_kind, via
           FROM approval_decision WHERE approval_id = $1::uuid",
    )
    .bind(approval)
    .fetch_optional(&mut *tx)
    .await
    .expect("the decision row")
}

async fn request_approval(running: &support::Running, token: &str, project_id: &str) -> String {
    let (status, body) = running
        .invoke(
            "approvals.request",
            token,
            json!({
                "project_id": project_id,
                "gate": "human_approval",
                "kind": "human_approval",
                "description": "Ship it?",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"]["id"]
        .as_str()
        .expect("an approval id")
        .to_owned()
}

#[tokio::test]
async fn mcp_tasks_lifecycle_is_the_run_lifecycle() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    // `projects.create` builds the board from the catalogue.
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    // #2609: `projects.execute` dispatches the tenant's published start process.
    support::publish_start_process(&running, "dev:alice").await;
    support::publish_start_process(&running, "dev:bob").await;

    let (status, project) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "S06c tasks", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = project["output"]["id"]
        .as_str()
        .expect("a project id")
        .to_owned();

    // ── a. the extension is advertised ────────────────────────────────────────────────────
    let mut mcp =
        support::Mcp::connect_with_capabilities(&running, "dev:alice", declaring_capabilities())
            .await;
    assert!(
        mcp.initialize["result"]["capabilities"]["extensions"]
            .get(TASKS_EXTENSION)
            .is_some(),
        "initialize must advertise the tasks extension: {}",
        mcp.initialize
    );

    // ── b. start: the task id is the run id ───────────────────────────────────────────────
    let task = mcp
        .call("projects_execute", json!({"project_id": project_id}), None)
        .await;
    assert_eq!(task["resultType"], "task", "{task}");
    let task_id = task["taskId"].as_str().expect("a task id").to_owned();
    assert_eq!(task["status"], "working", "{task}");
    let (status, http_run) = running
        .invoke(
            "projects.execute",
            "dev:alice",
            json!({"project_id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{http_run}");
    assert_eq!(
        http_run["output"]["id"], task_id,
        "HTTP and the task start must name the same run"
    );

    // ── c. wait: a pending approval is an inputRequest keyed by its id ────────────────────
    let approval = request_approval(&running, support::REVIEWER, &project_id).await;
    let view = task_get(&mut mcp, &task_id).await;
    assert_eq!(view["status"], "input_required", "{view}");
    assert!(
        view["inputRequests"].get(&approval).is_some(),
        "the pending gate must be keyed by its approval id: {view}"
    );
    assert_eq!(
        view["_meta"]["ai.nonagentic/conveyor"]["run_id"], task_id,
        "{view}"
    );

    // ── d/f. answer, and the same answer again is a replay ────────────────────────────────
    let answer = json!({
        "taskId": task_id,
        "inputResponses": {
            approval.clone(): {"action": "accept", "content": {"decision": "approved", "reason": "looks right"}}
        }
    });
    let ack = mcp.raw("tasks/update", answer.clone()).await;
    assert!(ack.get("result").is_some(), "{ack}");
    assert_eq!(
        approval_status(&pg, seeded.tenant, &approval).await,
        "approved"
    );
    let replay = mcp.raw("tasks/update", answer).await;
    assert!(replay.get("result").is_some(), "{replay}");
    let decisions = scoped_scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*)::text FROM approval_decision WHERE approval_id = $1::uuid",
        &approval,
    )
    .await
    .expect("a decision count");
    assert_eq!(decisions, "1", "a repeated answer writes one decision");
    assert_eq!(task_get(&mut mcp, &task_id).await["status"], "working");

    // ── e/j. terminal mapping, and durability across a new session ───────────────────────
    // No worker runs in this test: execute the start process's one step, which succeeds the
    // process run and maps the task to completed.
    let run_uuid = Uuid::parse_str(&task_id).expect("the task id is the run id");
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        run_uuid,
        1,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step failed: {}", failure.message));
    let terminal = task_get(&mut mcp, &task_id).await;
    assert_eq!(terminal["status"], "completed", "{terminal}");
    assert_eq!(terminal["result"]["isError"], false, "{terminal}");
    assert_eq!(
        terminal["result"]["structuredContent"]["run_id"], task_id,
        "{terminal}"
    );
    let mut second =
        support::Mcp::connect_with_capabilities(&running, "dev:alice", declaring_capabilities())
            .await;
    assert_eq!(
        task_get(&mut second, &task_id).await["status"],
        "completed",
        "a new session reads the same durable state"
    );

    // ── g/h. a blank-reason rejection stays open; cancel voids the project's gates ───────
    let cancelled_task = mcp
        .call("projects_execute", json!({"project_id": project_id}), None)
        .await["taskId"]
        .as_str()
        .expect("a second task id")
        .to_owned();
    assert_ne!(
        cancelled_task, task_id,
        "a finished run is not the live one"
    );
    let gate = request_approval(&running, support::REVIEWER, &project_id).await;
    let blank = mcp
        .raw(
            "tasks/update",
            json!({
                "taskId": cancelled_task,
                "inputResponses": {
                    gate.clone(): {"action": "accept", "content": {"decision": "rejected", "reason": "   "}}
                }
            }),
        )
        .await;
    assert!(blank.get("result").is_some(), "{blank}");
    assert_eq!(
        approval_status(&pg, seeded.tenant, &gate).await,
        "pending",
        "a rejection without a reason leaves the gate open"
    );
    let cancel = mcp
        .raw("tasks/cancel", json!({"taskId": cancelled_task}))
        .await;
    assert!(cancel.get("result").is_some(), "{cancel}");
    assert_eq!(
        task_get(&mut mcp, &cancelled_task).await["status"],
        "cancelled"
    );
    assert_eq!(
        approval_status(&pg, seeded.tenant, &gate).await,
        "voided",
        "tasks/cancel voids the project's pending gates"
    );

    // ── i. one code for every ownership failure — no oracle ──────────────────────────────
    assert_eq!(
        rpc_error(
            &mut mcp,
            "tasks/get",
            json!({"taskId": Uuid::now_v7().to_string()})
        )
        .await,
        -32602,
        "an unknown task id"
    );
    assert_eq!(
        rpc_error(&mut mcp, "tasks/get", json!({"taskId": "not-a-uuid"})).await,
        -32602,
        "a non-uuid id must not be a different code"
    );
    let (status, other_project) = running
        .invoke(
            "projects.create",
            "dev:bob",
            json!({"title": "S06c other tenant", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{other_project}");
    let other_project_id = other_project["output"]["id"]
        .as_str()
        .expect("a dev-b project id");
    let (status, other_run) = running
        .invoke(
            "projects.execute",
            "dev:bob",
            json!({"project_id": other_project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{other_run}");
    let other_task = other_run["output"]["id"].as_str().expect("a dev-b run id");
    assert_eq!(
        rpc_error(&mut mcp, "tasks/get", json!({"taskId": other_task})).await,
        -32602,
        "a cross-tenant task id is the same -32602"
    );

    // ── the extension gate: a client that did not declare it is refused by rmcp ──────────
    let mut plain = support::Mcp::connect(&running, "dev:alice").await;
    assert_eq!(
        rpc_error(&mut plain, "tasks/get", json!({"taskId": task_id})).await,
        -32021,
        "a non-declaring client gets MISSING_REQUIRED_CLIENT_CAPABILITY"
    );
}

/// conveyor#4714 — `tasks/cancel` withdraws the open question about the project's type like every
/// other withdrawal: it waits for the project's row, announces the withdrawal, and the project
/// stops pointing at a question that is gone.
#[tokio::test]
async fn mcp_tasks_cancel_withdraws_the_type_question_and_says_so() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    support::publish_start_process(&running, "dev:alice").await;
    let (status, project) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "Cancelled while it waits", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = project["output"]["id"].as_str().expect("a project id");
    let project_uuid = Uuid::parse_str(project_id).expect("a project uuid");
    let mut mcp =
        support::Mcp::connect_with_capabilities(&running, "dev:alice", declaring_capabilities())
            .await;
    let task = mcp
        .call("projects_execute", json!({"project_id": project_id}), None)
        .await["taskId"]
        .as_str()
        .expect("a task id")
        .to_owned();
    let gate = request_approval(&running, support::REVIEWER, project_id).await;

    // A project with a live run and an open question about its type.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query(
        "UPDATE project
            SET project_type_code = NULL,
                meta = meta || jsonb_build_object('start_state', 'pending',
                    'start_reason', 'project_type_required',
                    'start_detail', 'Answer the question under Approvals.',
                    'start_asked', true)
          WHERE id = $1",
    )
    .bind(project_uuid)
    .execute(&mut *tx)
    .await
    .expect("the project waits for its type");
    let question = open_tx(
        &mut tx,
        seeded.tenant,
        Subject::Project(project_uuid),
        None,
        "What is it?",
        &json!({}),
        &json!([]),
    )
    .await
    .expect("open the question")
    .to_string();
    tx.commit().await.expect("commit the question");

    // Someone else holds the project's row: the question stays open until they are done.
    let mut holder = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    lock_project_tx(&mut holder, seeded.tenant, project_uuid)
        .await
        .expect("hold the project");
    let (cancel, ()) = tokio::join!(mcp.raw("tasks/cancel", json!({"taskId": task})), async {
        let mut waits = false;
        for _ in 0..200 {
            waits = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                                 WHERE datname = current_database() AND wait_event_type = 'Lock')",
            )
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the waiting statements");
            if waits || approval_status(&pg, seeded.tenant, &question).await != "pending" {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(waits, "the withdrawal did not wait for the project's row");
        assert_eq!(
            approval_status(&pg, seeded.tenant, &question).await,
            "pending"
        );
        holder.commit().await.expect("let the project go");
    });
    assert!(cancel.get("result").is_some(), "{cancel}");

    for approval in [&gate, &question] {
        assert_eq!(
            approval_status(&pg, seeded.tenant, approval).await,
            "voided"
        );
        let announced = scoped_scalar(
            &pg,
            seeded.tenant,
            "SELECT count(*)::text FROM event
              WHERE topic = 'approval:' || $1 AND type = 'approval.voided'",
            approval,
        )
        .await;
        assert_eq!(announced.as_deref(), Some("1"), "one event for {approval}");
    }
    let says = scoped_scalar(
        &pg,
        seeded.tenant,
        "SELECT meta->>'start_detail' FROM project WHERE id = $1::uuid",
        project_id,
    )
    .await
    .expect("the project says what it needs");
    assert!(
        says.starts_with("This project has no type yet."),
        "the project still points at a question that is gone: {says}"
    );
    // Who cancels has withdrawn the start, so a type that is filled in later starts nothing.
    let asked = scoped_scalar(
        &pg,
        seeded.tenant,
        "SELECT (meta ? 'start_asked')::text FROM project WHERE id = $1::uuid",
        project_id,
    )
    .await;
    assert_eq!(asked.as_deref(), Some("false"), "{says}");
    assert!(!says.contains("by itself"), "{says}");
}

/// WP17a — a free-text approval answered over MCP under a published delegation.
///
/// A `requires_answer` gate is an elicitation whose schema demands `answer`; accepting it
/// with the answer IS the approval, and the answer becomes the decision's note. The agent
/// platform's `_meta.delegation_ref` makes the engine record the answer as a `rule` decision
/// under the published owner document. A malformed ref is ignored (the caller's own kind
/// stands, never invented), and a repeated answer is the existing replay/409 sink, not a
/// second decision.
#[tokio::test]
async fn mcp_tasks_answers_a_question_under_a_delegation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    // #2609: `projects.execute` dispatches the tenant's published start process.
    support::publish_start_process(&running, "dev:alice").await;

    let (status, project) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "WP17a answerable question", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = project["output"]["id"]
        .as_str()
        .expect("a project id")
        .to_owned();

    let mut mcp =
        support::Mcp::connect_with_capabilities(&running, "dev:alice", declaring_capabilities())
            .await;
    let task = mcp
        .call("projects_execute", json!({"project_id": project_id}), None)
        .await;
    let task_id = task["taskId"].as_str().expect("a task id").to_owned();

    // The owner's published decision the answer is delegated under.
    let delegation = support::delegation_ref(&running, "dev:alice").await;

    // A run-scoped free-text question, requested by the distinct reviewer.
    let (status, gate) = running
        .invoke(
            "approvals.request",
            support::REVIEWER,
            json!({
                "run_id": task_id,
                "project_id": project_id,
                "gate": "agent_question",
                "kind": "question",
                "description": "Which release channel should the agent use?",
                "requires_answer": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{gate}");
    let approval = gate["output"]["id"]
        .as_str()
        .expect("a question gate id")
        .to_owned();

    // ── a. a requires_answer gate is an elicitation that demands the answer ──────────────
    let view = task_get(&mut mcp, &task_id).await;
    assert_eq!(view["status"], "input_required", "{view}");
    let request = view["inputRequests"]
        .get(&approval)
        .unwrap_or_else(|| panic!("the question must be an inputRequest: {view}"));
    assert_eq!(
        request["method"], "elicitation/create",
        "a question is an elicitation: {request}"
    );
    let params = &request["params"];
    let message = params["message"].as_str().expect("a message");
    assert!(
        message.contains("Which release channel"),
        "the message carries the question: {message}"
    );
    assert!(
        message.contains("an answer is required"),
        "the message says an answer is required: {message}"
    );
    let conveyor = &params["_meta"]["ai.nonagentic/conveyor"];
    assert_eq!(conveyor["requires_answer"], true, "{params}");
    assert_eq!(
        conveyor["description"], "Which release channel should the agent use?",
        "{params}"
    );
    let schema = &params["requestedSchema"];
    assert_eq!(
        schema["properties"]["answer"]["type"], "string",
        "the schema carries the answer field: {params}"
    );
    assert!(
        schema["required"]
            .as_array()
            .is_some_and(|required| required.contains(&json!("answer"))),
        "the answer is required: {params}"
    );

    // An empty answer is the writer's 422, surfaced with the reason; the gate stays open.
    let refused = mcp
        .raw(
            "tasks/update",
            json!({
                "taskId": task_id,
                "inputResponses": {
                    approval.clone(): {"action": "accept", "content": {"answer": "   "}}
                }
            }),
        )
        .await;
    let error = refused
        .get("error")
        .unwrap_or_else(|| panic!("an empty answer must be refused: {refused}"));
    assert_eq!(error["code"], -32602, "{refused}");
    assert!(
        error["message"]
            .as_str()
            .unwrap_or_default()
            .contains("requires an answer"),
        "the writer's refusal reaches the client: {refused}"
    );
    assert_eq!(
        approval_status(&pg, seeded.tenant, &approval).await,
        "pending",
        "a refused answer leaves the gate open"
    );

    // ── b/c. the answer + _meta.delegation_ref is one rule decision; a repeat replays ────
    let answer = json!({
        "taskId": task_id,
        "inputResponses": {
            approval.clone(): {
                "action": "accept",
                "content": {"answer": "Use the canary channel"}
            }
        },
        "_meta": {"delegation_ref": delegation.clone()},
    });
    let ack = mcp.raw("tasks/update", answer.clone()).await;
    assert!(ack.get("result").is_some(), "{ack}");
    assert_eq!(
        approval_status(&pg, seeded.tenant, &approval).await,
        "approved"
    );
    let (decision, note, kind, via) = decision_row(&pg, seeded.tenant, &approval)
        .await
        .expect("the delegated decision");
    assert_eq!(decision, "approve", "an answer is the approval");
    assert_eq!(note, "Use the canary channel", "the answer is the note");
    assert_eq!(
        kind, "rule",
        "a delegated answer is a rule, never the caller"
    );
    assert_eq!(via["delegation_ref"], json!(delegation), "{via}");

    let replay = mcp.raw("tasks/update", answer).await;
    assert!(
        replay.get("result").is_some(),
        "a second update walks the existing 409/replay sink: {replay}"
    );
    let count = scoped_scalar(
        &pg,
        seeded.tenant,
        "SELECT count(*)::text FROM approval_decision WHERE approval_id = $1::uuid",
        &approval,
    )
    .await
    .expect("a decision count");
    assert_eq!(count, "1", "a repeated answer writes one decision");

    // ── d. an answer-only update works on a gate that does not require one ───────────────
    let plain = request_approval(&running, support::REVIEWER, &project_id).await;
    let ack = mcp
        .raw(
            "tasks/update",
            json!({
                "taskId": task_id,
                "inputResponses": {
                    plain.clone(): {"action": "accept", "content": {"answer": "Ship it"}}
                },
                // A malformed ref is ignored: the caller's own kind stands, never invented.
                "_meta": {"delegation_ref": "not-a-uuid"},
            }),
        )
        .await;
    assert!(ack.get("result").is_some(), "{ack}");
    assert_eq!(
        approval_status(&pg, seeded.tenant, &plain).await,
        "approved"
    );
    let (decision, note, kind, _) = decision_row(&pg, seeded.tenant, &plain)
        .await
        .expect("the plain decision");
    assert_eq!(decision, "approve");
    assert_eq!(note, "Ship it", "answer-only is the note on a plain gate");
    assert_eq!(
        kind, "human",
        "a malformed delegation is ignored, never invented"
    );
}

/// #2609 — the project's start-card run is a task; an ordinary card-scoped run stays unknown.
#[tokio::test]
async fn only_the_start_card_run_is_a_project_task() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    support::publish_start_process(&running, "dev:alice").await;

    let (status, project) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "S06c start-card task", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = project["output"]["id"]
        .as_str()
        .expect("a project id")
        .to_owned();

    let (status, view) = running
        .invoke(
            "projects.get",
            "dev:alice",
            json!({"id": &project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = view["output"]["boards"][0]["id"]
        .as_str()
        .expect("a board id")
        .to_owned();
    let (status, board) = running
        .invoke(
            "boards.get",
            "dev:alice",
            json!({"id": &board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let active_id = board["output"]["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .map(|row| {
            row["list"]["id"]
                .as_str()
                .expect("active lane id")
                .to_owned()
        })
        .expect("an active lane");
    let (status, card) = running
        .invoke(
            "cards.create",
            "dev:alice",
            json!({
                "board_id": &board_id,
                "list_id": &active_id,
                "name": "Not a task",
                "card_type_code": "feature",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    let card_id = card["output"]["id"].as_str().expect("a card id").to_owned();
    let (status, card_run) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"card_id": &card_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card_run}");
    let card_run_id = card_run["output"]["id"]
        .as_str()
        .expect("a card run id")
        .to_owned();

    let mut mcp =
        support::Mcp::connect_with_capabilities(&running, "dev:alice", declaring_capabilities())
            .await;
    let task = mcp
        .call("projects_execute", json!({"project_id": &project_id}), None)
        .await;
    let task_id = task["taskId"].as_str().expect("a task id").to_owned();
    let view = task_get(&mut mcp, &task_id).await;
    assert_eq!(view["status"], "working", "{view}");
    assert_eq!(
        view["_meta"]["ai.nonagentic/conveyor"]["run_id"], task_id,
        "the start-card run is the task: {view}"
    );

    // A card-scoped gate on the task's card is surfaced through the same task: the lookup is
    // not limited to project-scoped approvals.
    let start_card: Uuid =
        sqlx::query_scalar("SELECT card_id FROM run WHERE id = $1::uuid AND card_id IS NOT NULL")
            .bind(&task_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the task run's card");
    let (status, card_gate) = running
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "card_id": start_card.to_string(),
                "gate": "human_approval",
                "kind": "human_approval",
                "description": "Close this card?",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{card_gate}");
    let card_gate_id = card_gate["output"]["id"]
        .as_str()
        .expect("the card gate id")
        .to_owned();
    let view = task_get(&mut mcp, &task_id).await;
    assert_eq!(view["status"], "input_required", "{view}");
    assert!(
        view["inputRequests"].get(&card_gate_id).is_some(),
        "the card-scoped gate is surfaced by tasks/get: {view}"
    );

    assert_eq!(
        rpc_error(&mut mcp, "tasks/get", json!({"taskId": card_run_id})).await,
        -32602,
        "an ordinary card-scoped run is not a project task"
    );
    running.shutdown().await;
}

/// @verify=UF2.3 — a non-start run on a start-type card is not a project task.
#[tokio::test]
async fn start_card_non_start_run_is_not_a_project_task() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;

    // No start process is published: the project is born with a pending start, its start card
    // in intake, and no run on that card.
    let (status, project) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({"title": "S06c non-start run on start card", "project_type_code": "delivery"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = project["output"]["id"]
        .as_str()
        .expect("a project id")
        .to_owned();
    let start_card = project["output"]["meta"]["start_card_id"]
        .as_str()
        .expect("the start card id")
        .to_owned();

    // A card-scoped run created directly on the start card is not the start-process run.
    let (status, card_run) = running
        .invoke(
            "runs.create",
            "dev:alice",
            json!({"card_id": &start_card}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card_run}");
    let card_run_id = card_run["output"]["id"]
        .as_str()
        .expect("a card run id")
        .to_owned();

    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let (run_card, run_project, process_id): (Option<Uuid>, Uuid, Option<Uuid>) =
        sqlx::query_as("SELECT card_id, project_id, process_id FROM run WHERE id = $1::uuid")
            .bind(&card_run_id)
            .fetch_one(&mut *tx)
            .await
            .expect("the card run row");
    assert_eq!(
        run_card,
        Some(Uuid::parse_str(&start_card).expect("start card id")),
        "the run is scoped to the project's start card"
    );
    assert_eq!(
        run_project,
        Uuid::parse_str(&project_id).expect("project id"),
        "the run is scoped to the project"
    );
    assert_eq!(process_id, None, "the run is not the start-process run");

    let mut mcp =
        support::Mcp::connect_with_capabilities(&running, "dev:alice", declaring_capabilities())
            .await;
    assert_eq!(
        rpc_error(&mut mcp, "tasks/get", json!({"taskId": card_run_id})).await,
        -32602,
        "a non-start run on a start-type card is not a project task"
    );
    running.shutdown().await;
}
