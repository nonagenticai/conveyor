//! S4.2 / G3: the copilot turn loop honours the conversation scope's autonomy ceiling.
//!
//! Under `assist` or `approval` a side-effecting tool call (`effect` above `read`, excluding the
//! model calls and `authority.halt_set`) becomes a proposal through the existing approval path:
//! the turn ends `proposed`, the approval row is `kind = 'copilot.action'` with
//! `gate = <action>`, and the write does not run. `off` refuses the write at the invoke gate
//! (reads stay open); `automatic` and no ceiling set anywhere run the write directly.
//!
//! **Assist vs Approval (contract).** The turn loop treats both as "propose": it never decides
//! whether an approved proposal may execute. That check is the invoke gate's: `assist` accepts any
//! approved approval naming the action, while `approval` additionally requires it to meet the
//! tenant policy's quorum floor (`approval_below_policy`). See `autonomy_enforcement.rs`.
//!
//! `authority.halt_set` is exempt from the ceiling (like the halt gate itself): the invoke gate
//! never refuses it for autonomy, and the turn loop never turns it into a proposal for ceiling
//! reasons — it remains a destructive action, so its own destructive proposal path still opens
//! a gate for a person.
//!
//! Fail-closed: an unresolvable conversation seat or a failed autonomy scope read refuses the
//! turn (never reads as "no ceiling set").

#[path = "copilot/mod.rs"]
mod copilot;

use conveyor_store::autonomy::AutonomyCeiling;
use serde_json::{Value, json};
use uuid::Uuid;

/// The dev-authenticator bearer for `alice`, an admin in the seeded `dev-a` tenant.
const TOKEN: &str = "dev:alice";

/// Insert the project a conversation is anchored to, and return its id.
async fn subject_project(pg: &copilot::support::Pg, tenant_id: Uuid, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("AUT-{}", Uuid::now_v7().simple()))
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the subject project")
}

/// Set `project.autonomy_ceiling` on the subject project.
async fn set_project_ceiling(
    pg: &copilot::support::Pg,
    tenant_id: Uuid,
    project_id: Uuid,
    ceiling: &str,
) {
    sqlx::query("UPDATE project SET autonomy_ceiling = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(project_id)
        .bind(ceiling)
        .execute(&pg.super_pool)
        .await
        .expect("set the project ceiling");
}

/// Create a conversation anchored to `project_id` and return its id.
async fn conversation_on_project(running: &copilot::support::Running, project_id: Uuid) -> Uuid {
    conversation_on_subject(running, "project", project_id).await
}

/// Create a conversation anchored to `(subject_kind, subject_id)` and return its id.
async fn conversation_on_subject(
    running: &copilot::support::Running,
    subject_kind: &str,
    subject_id: Uuid,
) -> Uuid {
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            Some(json!({
                "title": "Autonomy ceiling",
                "subject_kind": subject_kind,
                "subject_id": subject_id,
            })),
        )
        .await;
    assert_eq!(status, 201, "create conversation: {body}");
    Uuid::parse_str(body["id"].as_str().expect("id")).expect("uuid")
}

/// Insert a bare project_request row and return its id.
async fn insert_project_request(pg: &copilot::support::Pg, tenant_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_request (tenant_id, external_ref, external_origin, payload)
         VALUES ($1, $2, 'test', $3)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(format!("AUT-REQ-{}", Uuid::now_v7().simple()))
    .bind(json!({"title": "Autonomy scope subject"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the subject project_request")
}

/// Count the projects with this name in the tenant (the write-effect assertion).
async fn projects_named(pg: &copilot::support::Pg, tenant_id: Uuid, name: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1 AND name = $2")
        .bind(tenant_id)
        .bind(name)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the projects")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_write_tool_call_under_the_assist_ceiling_becomes_a_proposal() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = subject_project(&pg, seeded.tenant_id, "Assist ceiling subject").await;
    set_project_ceiling(&pg, seeded.tenant_id, project_id, "assist").await;
    let conversation = conversation_on_project(&running, project_id).await;

    // (3) The effective ceiling resolves from the conversation's project subject.
    let ceiling = conveyor_actions::invoke::effective_ceiling_for_conversation(
        &running.state.pool,
        seeded.tenant,
        conversation,
    )
    .await
    .expect("read the conversation's effective ceiling");
    assert_eq!(
        ceiling,
        Some(AutonomyCeiling::Assist),
        "the project's assist ceiling must resolve through the conversation"
    );

    // `projects.create` is `effect = write`, `confirm = none`, no proposal hint: without a ceiling
    // it runs directly through the generic copilot surface.
    model.tool_call(
        "projects_create",
        json!({"title": "Ceiling must make this a proposal"}),
    );
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "create a project").await;
    assert_eq!(status, 201, "{body}");

    let turn = &body["turn"];
    assert_eq!(turn["meta"]["status"], "proposed", "{body}");
    assert_eq!(turn["meta"]["model"]["action"], "completions.create");
    let approval_id = Uuid::parse_str(body["proposal_id"].as_str().expect("a proposal id"))
        .expect("the proposal id is a uuid");

    // (1) The write did not run directly.
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "projects.create").await,
        0,
        "a ceiling proposal must not invoke the write action"
    );
    assert_eq!(
        projects_named(&pg, seeded.tenant_id, "Ceiling must make this a proposal").await,
        0,
        "the proposed write must not have happened"
    );

    // The proposal is the existing approval path: `kind = 'copilot.action'`, `gate` = the action.
    let (kind, gate, approval_status, meta): (String, String, String, Value) =
        sqlx::query_as("SELECT kind, gate, status, meta FROM approval WHERE id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the proposal row exists");
    assert_eq!(kind, "copilot.action");
    assert_eq!(gate, "projects.create");
    assert_eq!(approval_status, "pending");
    assert_eq!(meta["action"], "projects.create");
    assert_eq!(meta["effect"], "write");
    assert_eq!(meta["conversation_id"], conversation.to_string());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_write_tool_call_with_no_ceiling_runs_directly_as_before() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // The same scenario as the ceiling test, but the project's ceiling stays unset (NULL).
    let project_id = subject_project(&pg, seeded.tenant_id, "Unset ceiling subject").await;
    let conversation = conversation_on_project(&running, project_id).await;

    let ceiling = conveyor_actions::invoke::effective_ceiling_for_conversation(
        &running.state.pool,
        seeded.tenant,
        conversation,
    )
    .await
    .expect("read the conversation's effective ceiling");
    assert_eq!(ceiling, None, "no ceiling set anywhere is the unset state");

    // (2) Round 1: the model asks for the write. Round 2: it answers after the tool ran.
    model.tool_call("projects_create", json!({"title": "Created directly"}));
    model.text("Created the project.");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "create a project").await;
    assert_eq!(status, 201, "{body}");

    let turn = &body["turn"];
    assert_eq!(turn["meta"]["status"], "completed", "{body}");
    assert_eq!(turn["body"], "Created the project.");
    assert!(
        body["proposal_id"].is_null(),
        "an unset ceiling raises no proposal: {body}"
    );
    let calls = turn["meta"]["tool_calls"].as_array().expect("tool_calls");
    assert_eq!(calls.len(), 1, "{body}");
    assert_eq!(calls[0]["action"], "projects.create");
    assert_eq!(calls[0]["outcome"], "ok");
    assert!(
        calls[0]["invocation_id"].is_string(),
        "the write is a real invocation: {body}"
    );

    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "projects.create").await,
        1,
        "the write runs directly with no ceiling set"
    );
    assert_eq!(
        projects_named(&pg, seeded.tenant_id, "Created directly").await,
        1,
        "the write actually happened"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_off_ceiling_refuses_the_write_in_the_turn_loop_and_leaves_reads_open() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = subject_project(&pg, seeded.tenant_id, "Off ceiling subject").await;
    set_project_ceiling(&pg, seeded.tenant_id, project_id, "off").await;
    let conversation = conversation_on_project(&running, project_id).await;

    let ceiling = conveyor_actions::invoke::effective_ceiling_for_conversation(
        &running.state.pool,
        seeded.tenant,
        conversation,
    )
    .await
    .expect("read the conversation's effective ceiling");
    assert_eq!(ceiling, Some(AutonomyCeiling::Off));

    // Round 1 asks for the write (refused at the invoke gate, not proposed); round 2 reads a
    // project (allowed); round 3 answers.
    model.tool_call("projects_create", json!({"title": "Off must refuse this"}));
    model.tool_call("capabilities_list", json!({}));
    model.text("The ceiling is off; I can only read.");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "create a project").await;
    assert_eq!(status, 201, "{body}");
    let turn = &body["turn"];
    assert_eq!(turn["meta"]["status"], "completed", "{body}");
    assert!(
        body["proposal_id"].is_null(),
        "off raises no proposal: {body}"
    );
    let calls = turn["meta"]["tool_calls"].as_array().expect("tool_calls");
    assert_eq!(calls.len(), 2, "{body}");
    assert_eq!(calls[0]["action"], "projects.create", "{body}");
    assert_eq!(
        calls[0]["outcome"], "error:autonomy_ceiling",
        "off refuses the write at the invoke gate: {body}"
    );
    assert!(
        calls[0]["invocation_id"].is_null(),
        "a refused write leaves no invocation: {body}"
    );
    assert_eq!(calls[1]["action"], "capabilities.list", "{body}");
    assert_eq!(
        calls[1]["outcome"], "ok",
        "reads stay open under off: {body}"
    );

    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "projects.create").await,
        0,
        "the refused write never ran"
    );
    assert_eq!(
        projects_named(&pg, seeded.tenant_id, "Off must refuse this").await,
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_approval_ceiling_turns_a_write_into_a_proposal_like_assist() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = subject_project(&pg, seeded.tenant_id, "Approval ceiling subject").await;
    set_project_ceiling(&pg, seeded.tenant_id, project_id, "approval").await;
    let conversation = conversation_on_project(&running, project_id).await;

    let ceiling = conveyor_actions::invoke::effective_ceiling_for_conversation(
        &running.state.pool,
        seeded.tenant,
        conversation,
    )
    .await
    .expect("read the conversation's effective ceiling");
    assert_eq!(ceiling, Some(AutonomyCeiling::Approval));

    model.tool_call(
        "projects_create",
        json!({"title": "Approval ceiling must propose this"}),
    );
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "create a project").await;
    assert_eq!(status, 201, "{body}");
    let turn = &body["turn"];
    assert_eq!(turn["meta"]["status"], "proposed", "{body}");
    let approval_id = Uuid::parse_str(body["proposal_id"].as_str().expect("a proposal id"))
        .expect("the proposal id is a uuid");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "projects.create").await,
        0,
        "a proposal under approval must not run the write"
    );
    assert_eq!(
        projects_named(&pg, seeded.tenant_id, "Approval ceiling must propose this").await,
        0
    );
    let (kind, gate, approval_status): (String, String, String) =
        sqlx::query_as("SELECT kind, gate, status FROM approval WHERE id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the proposal row exists");
    assert_eq!(kind, "copilot.action");
    assert_eq!(gate, "projects.create");
    assert_eq!(approval_status, "pending");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_automatic_ceiling_runs_the_write_directly() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    copilot::catalogue(&pg).await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = subject_project(&pg, seeded.tenant_id, "Automatic ceiling subject").await;
    set_project_ceiling(&pg, seeded.tenant_id, project_id, "automatic").await;
    let conversation = conversation_on_project(&running, project_id).await;

    let ceiling = conveyor_actions::invoke::effective_ceiling_for_conversation(
        &running.state.pool,
        seeded.tenant,
        conversation,
    )
    .await
    .expect("read the conversation's effective ceiling");
    assert_eq!(ceiling, Some(AutonomyCeiling::Automatic));

    model.tool_call("projects_create", json!({"title": "Automatic created"}));
    model.text("Created under automatic.");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "create a project").await;
    assert_eq!(status, 201, "{body}");
    let turn = &body["turn"];
    assert_eq!(turn["meta"]["status"], "completed", "{body}");
    assert!(
        body["proposal_id"].is_null(),
        "automatic raises no proposal: {body}"
    );
    let calls = turn["meta"]["tool_calls"].as_array().expect("tool_calls");
    assert_eq!(calls.len(), 1, "{body}");
    assert_eq!(calls[0]["action"], "projects.create", "{body}");
    assert_eq!(calls[0]["outcome"], "ok", "{body}");
    assert!(
        calls[0]["invocation_id"].is_string(),
        "automatic runs a real invocation: {body}"
    );
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "projects.create").await,
        1
    );
    assert_eq!(
        projects_named(&pg, seeded.tenant_id, "Automatic created").await,
        1
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn halt_set_is_a_destructive_proposal_not_a_ceiling_refusal_at_every_level() {
    // `authority.halt_set` is exempt from the autonomy ceiling (`autonomy_exempt_action`), so a
    // ceiling never refuses it with `autonomy_ceiling`. It is still a destructive action, so the
    // turn loop's destructive proposal path raises the gate for a person rather than running it;
    // its exemption is proven at the invoke gate (autonomy_enforcement.rs) where an approved
    // waiver lets it execute under every ceiling.
    for level in ["off", "assist", "approval", "automatic"] {
        let pg = copilot::support::Pg::fresh().await;
        let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
        let model = copilot::Model::start().await;
        let running = copilot::boot(&pg, &model).await;

        let project_id = subject_project(&pg, seeded.tenant_id, "Halt exemption subject").await;
        set_project_ceiling(&pg, seeded.tenant_id, project_id, level).await;
        let conversation = conversation_on_project(&running, project_id).await;

        model.tool_call(
            "authority_halt_set",
            json!({"halted": true, "reason": "ceiling drill"}),
        );
        let (status, body) = copilot::turn(&running, TOKEN, conversation, "halt the tenant").await;
        assert_eq!(status, 201, "{level}: {body}");
        let turn = &body["turn"];
        assert_eq!(turn["meta"]["status"], "proposed", "{level}: {body}");
        assert!(
            body["proposal_id"].is_string(),
            "{level}: halt_set opens its destructive proposal: {body}"
        );
        let gate: String = sqlx::query_scalar(
            "SELECT gate FROM approval WHERE kind = 'copilot.action' AND gate = 'authority.halt_set'",
        )
        .fetch_one(&pg.super_pool)
        .await
        .expect("the halt proposal exists");
        assert_eq!(gate, "authority.halt_set", "{level}");
        assert_eq!(
            copilot::invocations(&pg, seeded.tenant_id, "authority.halt_set").await,
            0,
            "{level}: an unapproved halt proposal never runs"
        );
    }
}

#[test]
fn autonomy_exemption_covers_model_calls_and_halt_set_only() {
    assert!(conveyor_actions::invoke::autonomy_exempt_action(
        "completions.create"
    ));
    assert!(conveyor_actions::invoke::autonomy_exempt_action(
        "inference.chat"
    ));
    assert!(conveyor_actions::invoke::autonomy_exempt_action(
        "authority.halt_set"
    ));
    assert!(!conveyor_actions::invoke::autonomy_exempt_action(
        "projects.create"
    ));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_turn_fails_closed_when_the_autonomy_scope_read_fails() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id = insert_project_request(&pg, seeded.tenant_id).await;
    let conversation = conversation_on_subject(&running, "project_request", request_id).await;

    // A scope-read database failure must fail the turn closed (never read as "no ceiling set").
    sqlx::query("ALTER TABLE project_request RENAME TO project_request_scope_hidden")
        .execute(&pg.super_pool)
        .await
        .expect("hide the subject table");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "create a project").await;
    assert_eq!(status, 500, "{body}");
    assert_eq!(body["type"], "internal_error", "{body}");
    assert_eq!(
        model.hits(),
        0,
        "the turn fails before any model call: {body}"
    );
    let page = copilot::turns(&running, TOKEN, conversation).await;
    let assistant = page["items"]
        .as_array()
        .expect("items")
        .iter()
        .rev()
        .find(|turn| turn.get("role").and_then(Value::as_str) == Some("assistant"))
        .expect("the failed assistant turn is recorded");
    assert_eq!(assistant["meta"]["status"], "failed", "{assistant}");
    assert_eq!(
        assistant["meta"]["error"]["type"], "/problems/internal_error",
        "{assistant}"
    );
    sqlx::query("ALTER TABLE project_request_scope_hidden RENAME TO project_request")
        .execute(&pg.super_pool)
        .await
        .expect("restore the subject table");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unresolvable_conversation_seat_fails_closed_in_the_autonomy_scope() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // A position with no binding and no job cannot resolve as a seat. The conversation row
    // carries it directly (the route would refuse it, but a stale row can arise when a seat is
    // unbound after the conversation exists).
    let position_id: Uuid = sqlx::query_scalar(
        "INSERT INTO position (tenant_id, chain, scope_kind, title)
         VALUES ($1, 'change', 'tenant', 'Unresolved seat')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the unresolvable position");
    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, title, position_id)
         VALUES ($1, $2, 'Seat scope fail', $3)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .bind(position_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the seat conversation");

    // `72e3c8af1c`: an unresolvable seat is refused, never read as "no seat scope, no ceiling".
    let error = conveyor_actions::invoke::effective_ceiling_for_conversation(
        &running.state.pool,
        seeded.tenant,
        conversation,
    )
    .await
    .expect_err("an unresolvable seat fails closed");
    assert_eq!(error.status, 403, "{error:?}");
    assert_eq!(error.code, "seat_unresolved", "{error:?}");

    let (status, body) = copilot::turn(&running, TOKEN, conversation, "create a project").await;
    assert_ne!(
        status, 201,
        "an unresolvable seat never answers a turn: {body}"
    );
    assert_eq!(
        model.hits(),
        0,
        "the turn fails before any model call: {body}"
    );
}
