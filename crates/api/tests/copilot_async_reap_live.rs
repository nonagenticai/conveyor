// @verify=ASYNC-REAP.2
//! S10 §5.4 — a turn with a live drain job is never re-driven and never interrupted.

#[path = "copilot/mod.rs"]
mod copilot;

use conveyor_domain::TenantId;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reap_leaves_a_live_turn_alone() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let tenant = TenantId::from_uuid(seeded.tenant_id).expect("tenant id");

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn_async(&running, "dev:alice", conversation, "hello").await;
    assert_eq!(status, 202, "{body}");
    let turn_id: uuid::Uuid = body["turn_id"]
        .as_str()
        .expect("turn id")
        .parse()
        .expect("uuid");
    let key = format!("copilot.turn:{turn_id}");

    // The job is live; only the turn's age crosses the bound (a long drain is not a crash).
    sqlx::query(
        "UPDATE conversation_turn SET created_at = now() - interval '10 minutes' WHERE id = $1",
    )
    .bind(turn_id)
    .execute(&pg.super_pool)
    .await
    .expect("backdate the turn");

    let reaped = conveyor_api::copilot::turns::reap(&running.state.pool, tenant, 300)
        .await
        .expect("the reap runs");
    assert_eq!(reaped, 0, "a live drain is not reaped");

    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'copilot.turn.drain'
            AND dedupe_key = $2 AND status IN ('pending', 'running')",
    )
    .bind(seeded.tenant_id)
    .bind(&key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count drain jobs");
    assert_eq!(jobs, 1, "still one drain job");

    let meta = copilot::turn_meta(&pg, turn_id).await;
    assert_eq!(meta["status"], "streaming", "not interrupted: {meta}");
    assert_eq!(meta["queue"]["redriven"], false, "{meta}");
}
