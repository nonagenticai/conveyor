//! #2654 P5 — `run.reap` closes a run whose `workflow.node` or `run.resume` driving job died.
//!
//! A worker killed with `SIGKILL` cannot write anything. Its job is reclaimed by the lease and,
//! once its attempts are spent, dead-lettered — but the run it was driving must not stay
//! `running` forever holding its card's `uq_run_live` slot. `run.reap` already failed a run whose
//! `run.execute` or `process.step` job died; these tests prove the two missing drivers: the
//! workflow tick (`workflow.node`) and the approved executor gate's apply worker (`run.resume`).

#[path = "common/mod.rs"]
mod common;

use conveyor_api::Config;
use conveyor_domain::TenantId;
use conveyor_server::worker;
use serde_json::json;
use uuid::Uuid;

fn config() -> Config {
    Config::from_lookup(|_| None).expect("a default config")
}

/// One card-scoped `running` run, its card and the tenant everything belongs to.
struct RunFixture {
    tenant: TenantId,
    card: Uuid,
    run: Uuid,
}

/// Seed a tenant, project, board, card and one `running` run, with the run's driving job row
/// supplied by the caller.
async fn seed_run(db: &common::TestDb, slug: &str, kind: &str) -> RunFixture {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("seed a tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'p', 'Project') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name) VALUES ($1, $2, 'Board') RETURNING id",
    )
    .bind(tenant_id)
    .bind(project)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a board");
    let lane: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 1, 'active') RETURNING id",
    )
    .bind(tenant_id)
    .bind(board)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a list");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label)
         VALUES ($1, 'feature', 'Feature') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a card type");
    let card: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position)
         VALUES ($1, $2, $3, $4, 'Card', 1) RETURNING id",
    )
    .bind(tenant_id)
    .bind(board)
    .bind(lane)
    .bind(card_type)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a card");
    let workflow: Uuid = sqlx::query_scalar(
        "INSERT INTO workflow (tenant_id, key, title)
         VALUES ($1, 'p5.flow', 'P5 flow') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a workflow");
    let workflow_id = (kind == "workflow").then_some(workflow);
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, attempt, kind, workflow_id)
         VALUES ($1, $2, $3, 'running', 1, $4, $5) RETURNING id",
    )
    .bind(tenant_id)
    .bind(card)
    .bind(project)
    .bind(kind)
    .bind(workflow_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a running run");
    RunFixture { tenant, card, run }
}

/// Assert the run was failed with the named cause, the dead-job `run.failed` outbox event and
/// `err.card` trigger were written, and a second live run on the card is now accepted.
async fn assert_reaped(db: &common::TestDb, fixture: &RunFixture, cause: &str) {
    let (status, error_class, error_message): (String, Option<String>, Option<String>) =
        sqlx::query_as("SELECT status, error_class, error_message FROM run WHERE id = $1")
            .bind(fixture.run)
            .fetch_one(&db.super_pool)
            .await
            .expect("the run row");
    assert_eq!(status, "failed");
    assert_eq!(error_class.as_deref(), Some("crashed"));
    assert!(
        error_message
            .as_deref()
            .is_some_and(|message| message.contains(cause)),
        "the failure names the dead driving job: {error_message:?}"
    );

    let failed: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT type, payload->>'error_class'
           FROM event WHERE tenant_id = $1 AND topic = $2 ORDER BY seq",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("run:{}", fixture.run))
    .fetch_all(&db.super_pool)
    .await
    .expect("the run's outbox events");
    assert_eq!(
        failed,
        vec![("run.failed".to_owned(), Some("crashed".to_owned()))],
        "the same run.failed event the run.execute dead-job reap emits"
    );

    let err_card: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'err.card' AND dedupe_key = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("err.card:{}", fixture.run))
    .fetch_one(&db.super_pool)
    .await
    .expect("count the err.card trigger");
    assert_eq!(err_card, 1, "the failed run enqueues its err.card trigger");

    // The card's live-run slot is free: before the reap this INSERT would be refused by
    // `uq_run_live`.
    sqlx::query(
        "INSERT INTO run (tenant_id, card_id, project_id, status, attempt)
         SELECT tenant_id, card_id, project_id, 'running', attempt + 1
           FROM run WHERE id = $1",
    )
    .bind(fixture.run)
    .execute(&db.super_pool)
    .await
    .expect("the card can start another run");
    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run
          WHERE tenant_id = $1 AND card_id = $2
            AND status IN ('queued', 'running', 'waiting_approval')",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("count the card's live runs");
    assert_eq!(live, 1, "the failed run no longer holds the slot");
}

/// @verify=UF5.1 — a running workflow run whose driving `workflow.node` job is dead is failed
/// by `run.reap` with the named cause and no longer holds its live-run slot.
#[tokio::test(flavor = "multi_thread")]
async fn dead_workflow_node_job_fails_run_on_reap() {
    let db = common::TestDb::fresh().await;
    let fixture = seed_run(&db, "uf5-1", "workflow").await;
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, payload, attempts, max_attempts)
         VALUES ($1, 'workflow.node', $2, 'dead', $3, 5, 5)",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("{}:tick:0", fixture.run))
    .bind(json!({ "run_id": fixture.run }))
    .execute(&db.super_pool)
    .await
    .expect("seed the dead workflow.node tick");

    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        fixture.tenant,
        "run.reap",
        &json!({}),
    )
    .await
    .expect("the reap sweep runs");

    assert_reaped(&db, &fixture, "workflow.node job died").await;
}

/// @verify=UF5.2 — a running run waiting on a dead `run.resume` job with no live driving job
/// is failed by `run.reap` with the named cause and no longer holds its live-run slot.
#[tokio::test(flavor = "multi_thread")]
async fn dead_run_resume_job_fails_waiting_run_on_reap() {
    let db = common::TestDb::fresh().await;
    let fixture = seed_run(&db, "uf5-2", "project").await;
    let approval = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, payload, attempts, max_attempts)
         VALUES ($1, 'run.resume', $2, 'dead', $3, 5, 5)",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(format!("run.resume:{}:{}", fixture.run, approval))
    .bind(json!({
        "run_id": fixture.run,
        "approval_id": approval,
        "decision_id": Uuid::now_v7(),
    }))
    .execute(&db.super_pool)
    .await
    .expect("seed the dead run.resume job");

    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        fixture.tenant,
        "run.reap",
        &json!({}),
    )
    .await
    .expect("the reap sweep runs");

    assert_reaped(&db, &fixture, "run.resume job died").await;
}
