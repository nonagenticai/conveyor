// @verify=ASYNC-ACCEPT.1
//! S10 §5.4 — a turn accepted with `?mode=async` is recorded and queued, and the request returns
//! before the model runs.
//!
//! Its own binary for the reason `tests/copilot/mod.rs` gives: `CONVEYOR_EXTERNAL_INFERENCE_URL` is
//! process-global, so one process runs one async-turn scenario.

#[path = "copilot/mod.rs"]
mod copilot;

use conveyor_domain::TenantId;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn async_accepts_before_the_model_answers() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let tenant = TenantId::from_uuid(seeded.tenant_id).expect("tenant id");

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn_async(&running, "dev:alice", conversation, "hello").await;

    assert_eq!(status, 202, "an async turn is accepted: {body}");
    assert_eq!(body["conversation"], conversation.to_string(), "{body}");
    assert_eq!(body["status"], "streaming", "{body}");
    let turn_id: uuid::Uuid = body["turn_id"]
        .as_str()
        .expect("turn id")
        .parse()
        .expect("uuid");

    // Acceptance is not execution: the model has not been called.
    assert_eq!(model.hits(), 0, "the request must return before the model");

    // Exactly one drain job, pending.
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'copilot.turn.drain'
            AND dedupe_key = $2 AND status IN ('pending', 'running')",
    )
    .bind(seeded.tenant_id)
    .bind(format!("copilot.turn:{turn_id}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count drain jobs");
    assert_eq!(jobs, 1, "one pending drain job");

    // The turn is streaming and carries the actor it will run as.
    let meta = copilot::turn_meta(&pg, turn_id).await;
    assert_eq!(meta["status"], "streaming", "{meta}");
    assert_eq!(meta["queue"]["actor_kind"], "human", "{meta}");
    assert_eq!(meta["queue"]["role"], "admin", "{meta}");
    assert_eq!(meta["queue"]["redriven"], false, "{meta}");

    // Nothing reached the router.
    assert_eq!(
        copilot::invocations(&pg, tenant.as_uuid(), "completions.create").await,
        0
    );
}
