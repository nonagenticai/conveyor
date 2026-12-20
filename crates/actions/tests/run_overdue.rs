//! conveyor#2359 P6 — a stalled run is swept and names its outstanding work.
//!
//! `cargo test -p conveyor-actions --test run_overdue`
//!
//! OVERDUE.1 (`names_pending_token`): a `running` card-scoped run whose `run.progress_at` beat is
//! older than twice its agent cap fails `error_class='overdue'`, and the stored message names the
//! node position, the pending `tool_call` id, its resume token and the pending approval.
//!
//! OVERDUE.2 (`waiting_approval_untouched`): a run in `waiting_approval` is never swept.
//!
//! `idempotency_unchanged`: the sweep never deletes resume tokens, approvals or idempotency rows —
//! the orphaned pending rows stay as audit, and only the run row changes.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

/// One card-scoped `running` run with an hour-stale progress beat, plus every pending row the
/// failure must name and must not delete.
struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    run: Uuid,
    tool_call: Uuid,
    token: String,
    approval: Uuid,
    idempotency_key: String,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;
    let token = "resume-overdue-1".to_owned();
    let idempotency_key = format!("overdue-{}", Uuid::now_v7().simple());

    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Overdue') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("overdue-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the card type");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'Board') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the board");
    let list: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the lane");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Overdue work', 0) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board)
    .bind(list)
    .bind(card_type)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the card");

    let run = conveyor_store::run::insert_run_tx(
        &mut tx,
        tenant,
        &conveyor_store::run::NewRun {
            card_id: Some(card),
            project_id: project,
            attempt: 1,
            correlation_id: None,
            process_id: None,
            inputs: json!({}),
            capability_id: None,
            capability_agent_id: None,
            parent_run_id: None,
            step_id: None,
            workflow_step_id: None,
            depth: 0,
            process_version: 1,
            kind: conveyor_store::run::RunKind::Project,
            job_binding_id: None,
            release_hash: None,
        },
    )
    .await
    .expect("insert the run")
    .id;
    sqlx::query(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status)
         VALUES ($1, $2, 1, 1, 'agent.run', 'running')",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .execute(&mut *tx)
    .await
    .expect("insert the run step");

    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'overdue', 1, 'Overdue toolkit', 'overdue', 'none', 'platform', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    let tool: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'slow', '{}'::jsonb, 'read', 30, 'fixtures.noop', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the tool");
    let tool_call: Uuid = sqlx::query_scalar(
        "INSERT INTO tool_call (tenant_id, run_id, tool_id, tool_key, toolkit_key,
                                toolkit_version, input_hash, status, latency_ms, resume_token)
         VALUES ($1, $2, $3, 'overdue.slow', 'overdue', 1, $4, 'pending', 0, $5) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .bind(tool)
    .bind("0".repeat(64))
    .bind(&token)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the pending tool call");
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, run_id, project_id, gate, kind, status)
         VALUES ($1, $2, $3, 'review', 'human', 'pending') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the pending approval");
    sqlx::query(
        "INSERT INTO idempotency_key (tenant_id, scope, key, request_hash, status_code, response,
                                      expires_at)
         VALUES ($1, 'action', $2, 'hash', 200, '{\"ok\": true}'::jsonb, now() + interval '1 day')",
    )
    .bind(tenant.as_uuid())
    .bind(&idempotency_key)
    .execute(&mut *tx)
    .await
    .expect("insert the idempotency row");
    // The beat is an hour old: well past twice the 300 s fallback cap, so the run is overdue.
    sqlx::query(
        "UPDATE run SET status = 'running', progress_at = now() - interval '1 hour'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .execute(&mut *tx)
    .await
    .expect("make the run live and stale");
    tx.commit().await.expect("commit the fixture");

    Fixture {
        pg,
        tenant,
        run,
        tool_call,
        token,
        approval,
        idempotency_key,
    }
}

async fn sweep(pg: &support::Pg, tenant: TenantId) -> Vec<conveyor_store::run::OverdueRun> {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let swept = conveyor_store::run::reap_overdue_runs_tx(&mut tx, tenant)
        .await
        .expect("sweep the overdue runs");
    tx.commit().await.expect("commit the sweep");
    swept
}

async fn run_row(f: &Fixture) -> (String, Option<String>, Option<String>) {
    let mut tx = begin_scoped(&f.pg.owner, f.tenant).await.expect("scope");
    let row = sqlx::query_as(
        "SELECT status, error_class, error_message FROM run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.run)
    .fetch_one(&mut *tx)
    .await
    .expect("read the run");
    tx.commit().await.expect("commit the read");
    row
}

// @verify=OVERDUE.1
#[tokio::test]
async fn names_pending_token() {
    let f = fixture().await;
    let swept = sweep(&f.pg, f.tenant).await;
    assert_eq!(swept.len(), 1, "one stalled run is swept");
    assert_eq!(swept[0].run_id, f.run);

    let (status, error_class, error_message) = run_row(&f).await;
    assert_eq!(status, "failed");
    assert_eq!(error_class.as_deref(), Some("overdue"));
    let message = error_message.expect("the failure names the outstanding work");
    assert!(
        message.contains("run_step_position=1"),
        "the message names the node position: {message}"
    );
    assert!(
        message.contains(&f.tool_call.to_string()),
        "the message names the pending tool_call id: {message}"
    );
    assert!(
        message.contains(&f.token),
        "the message names the resume token: {message}"
    );
    assert!(
        message.contains(&f.approval.to_string()),
        "the message names the pending approval: {message}"
    );

    // The pending rows survive as audit; the sweep deletes nothing.
    let mut tx = begin_scoped(&f.pg.owner, f.tenant).await.expect("scope");
    let pending_calls: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND id = $2 AND status = 'pending'",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.tool_call)
    .fetch_one(&mut *tx)
    .await
    .expect("count the pending call");
    let pending_approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND id = $2 AND status = 'pending'",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.approval)
    .fetch_one(&mut *tx)
    .await
    .expect("count the pending approval");
    tx.commit().await.expect("commit the reads");
    assert_eq!(pending_calls, 1);
    assert_eq!(pending_approvals, 1);
}

// @verify=OVERDUE.2
#[tokio::test]
async fn waiting_approval_untouched() {
    let f = fixture().await;
    let mut tx = begin_scoped(&f.pg.owner, f.tenant).await.expect("scope");
    sqlx::query("UPDATE run SET status = 'waiting_approval' WHERE tenant_id = $1 AND id = $2")
        .bind(f.tenant.as_uuid())
        .bind(f.run)
        .execute(&mut *tx)
        .await
        .expect("park the run on its approval");
    tx.commit().await.expect("commit the park");

    let swept = sweep(&f.pg, f.tenant).await;
    assert!(swept.is_empty(), "a run waiting on a person is not swept");
    let (status, error_class, error_message) = run_row(&f).await;
    assert_eq!(status, "waiting_approval");
    assert_eq!(error_class, None);
    assert_eq!(error_message, None);
}

#[tokio::test]
async fn idempotency_unchanged() {
    let f = fixture().await;
    let swept = sweep(&f.pg, f.tenant).await;
    assert_eq!(swept.len(), 1);

    let mut tx = begin_scoped(&f.pg.owner, f.tenant).await.expect("scope");
    let (response, status_code): (serde_json::Value, Option<i32>) = sqlx::query_as(
        "SELECT response, status_code FROM idempotency_key
          WHERE tenant_id = $1 AND scope = 'action' AND key = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(&f.idempotency_key)
    .fetch_one(&mut *tx)
    .await
    .expect("the idempotency row is still there");
    // The pending work is untouched too: only the run row changed.
    let token: Option<String> =
        sqlx::query_scalar("SELECT resume_token FROM tool_call WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.tool_call)
            .fetch_one(&mut *tx)
            .await
            .expect("the pending call is still there");
    let approval_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(f.approval)
            .fetch_one(&mut *tx)
            .await
            .expect("the approval is still there");
    tx.commit().await.expect("commit the reads");
    assert_eq!(response, json!({"ok": true}));
    assert_eq!(status_code, Some(200));
    assert_eq!(token.as_deref(), Some(f.token.as_str()));
    assert_eq!(approval_status, "pending");
}
