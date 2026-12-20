// @verify=ASYNC-DRAIN.2
//! S10 §5.4 / S10-D4 — a second delivery of a finished turn is a no-op: no model call and no
//! second event.

#[path = "copilot/mod.rs"]
mod copilot;

use conveyor_domain::TenantId;
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_second_drain_is_a_no_op() {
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
    let payload = json!({ "turn_id": turn_id, "conversation_id": conversation });

    conveyor_api::copilot::turns::drain(
        &running.state.pool,
        &running.state.config.app_key,
        tenant,
        &payload,
    )
    .await
    .expect("the first drain runs");
    let hits_after_first = model.hits();

    conveyor_api::copilot::turns::drain(
        &running.state.pool,
        &running.state.config.app_key,
        tenant,
        &payload,
    )
    .await
    .expect("a second drain is not an error");

    assert_eq!(model.hits(), hits_after_first, "no second model call");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'conversation_turn.created' AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(turn_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count events");
    assert_eq!(events, 1, "one terminal event");
}
