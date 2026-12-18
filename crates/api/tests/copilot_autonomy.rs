//! S4.2 / G3: the copilot turn loop honours the conversation scope's autonomy ceiling.
//!
//! Under `assist` or `approval` a side-effecting tool call (`effect` above `read`, excluding the
//! model calls) becomes a proposal through the existing approval path: the turn ends `proposed`,
//! the approval row is `kind = 'copilot.action'` with `gate = <action>`, and the write does not
//! run. With no ceiling set anywhere the turn runs as before and the write executes directly.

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
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            Some(json!({
                "title": "Autonomy ceiling",
                "subject_kind": "project",
                "subject_id": project_id,
            })),
        )
        .await;
    assert_eq!(status, 201, "create conversation: {body}");
    Uuid::parse_str(body["id"].as_str().expect("id")).expect("uuid")
}

/// Count the projects with `name` in the tenant (superuser read, for the same reason as
/// `copilot::invocations` — every table is under FORCE RLS).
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
