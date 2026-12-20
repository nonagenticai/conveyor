// @verify=ASYNC-ACCEPT.2
//! S10 §5.4 — the default stays synchronous: no `mode` means the request runs the turn and
//! answers with its terminal state, and nothing is queued.

#[path = "copilot/mod.rs"]
mod copilot;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn default_still_returns_the_terminal_turn() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let conversation = copilot::conversation(&running, "dev:alice").await;
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "hello").await;

    assert_eq!(status, 201, "the terminal turn: {body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    assert_eq!(model.hits(), 1, "the synchronous turn ran the model");

    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job
          WHERE tenant_id = $1 AND kind = 'copilot.turn.drain'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count drain jobs");
    assert_eq!(jobs, 0, "the synchronous path queues nothing");
}
