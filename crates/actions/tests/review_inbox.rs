//! conveyor#1821 — the needs-review queue, end to end through the action registry (W2V gap U3).
//!
//! `cargo test -p conveyor-actions --test review_inbox`
//!
//! - review-inbox-1: a request creates one open item naming the requester and the queue time.
//! - review-inbox-2: a duplicate request keeps one item; an unknown run is a typed not-found.
//! - review-inbox-3: the queue lists this tenant's requested runs with their identity and age.
//! - review-inbox-4: another tenant's items never appear.
//! - review-inbox-5: dismissal records the actor, time and reason and leaves the queue.
//! - review-inbox-6: an unknown or already-dismissed item is a typed refusal; the queue is unchanged.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(action: &str, input: Value, actor_kind: &str, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: actor_kind.to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// A live run in the tenant — the row `review.request` resolves and the queue names.
async fn seed_run(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Review inbox') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("REV-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit");
    run_id
}

async fn invoke_action(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(action, input, "user", seeded.user_id),
    )
    .await
}

async fn inbox_runs(pg: &support::Pg, seeded: &support::Seeded) -> Vec<String> {
    let inbox = invoke_action(pg, seeded, "review.inbox", json!({}))
        .await
        .expect("the queue reads");
    assert_eq!(inbox.status, 200, "{}", inbox.body);
    inbox.body["output"]["items"]
        .as_array()
        .expect("items[]")
        .iter()
        .map(|item| {
            assert!(
                item["created_at"].is_string(),
                "the queue names each item's age: {item}"
            );
            item["run_id"].as_str().expect("run_id").to_owned()
        })
        .collect()
}

/// @verify=review-inbox-1 — a request creates one open item naming the requester and queue time.
// @verify=M5A-ST-4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn request_creates_one_open_item() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let run = seed_run(&pg, &seeded).await;

    let created = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": run }))
        .await
        .expect("the request succeeds");
    assert_eq!(created.status, 200, "{}", created.body);
    assert_eq!(created.body["output"]["run_id"], run.to_string());
    assert_eq!(created.body["output"]["state"], "open");
    assert_eq!(
        created.body["output"]["requested_by"],
        seeded.user_id.to_string(),
        "the item names the requester"
    );
    assert!(
        created.body["output"]["created_at"].is_string(),
        "the item names the queue time: {}",
        created.body
    );

    assert_eq!(
        inbox_runs(&pg, &seeded).await,
        vec![run.to_string()],
        "exactly one open item exists for the run"
    );
}

/// @verify=review-inbox-2 — a duplicate request keeps one item; an unknown run is not-found.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn duplicate_request_keeps_one_item() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let run = seed_run(&pg, &seeded).await;

    let first = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": run }))
        .await
        .expect("the first request succeeds");
    assert_eq!(first.status, 200, "{}", first.body);

    let second = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": run }))
        .await
        .expect("a repeated request succeeds");
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(
        second.body["output"]["id"], first.body["output"]["id"],
        "the repeated request returns the one open item"
    );

    let queue = inbox_runs(&pg, &seeded).await;
    assert_eq!(
        queue,
        vec![run.to_string()],
        "the queue still holds one item"
    );

    let missing = invoke_action(
        &pg,
        &seeded,
        "review.request",
        json!({ "run_id": Uuid::now_v7() }),
    )
    .await
    .expect_err("an unknown run is refused");
    assert_eq!(missing.status, 404, "{missing:?}");
    assert_eq!(missing.code, "not_found");
}

/// @verify=review-inbox-3 — the queue lists this tenant's two requested runs, not a third.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn queue_lists_tenant_items() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let a = seed_run(&pg, &seeded).await;
    let b = seed_run(&pg, &seeded).await;
    let _never_requested = seed_run(&pg, &seeded).await;

    for run in [a, b] {
        let created = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": run }))
            .await
            .expect("the request succeeds");
        assert_eq!(created.status, 200, "{}", created.body);
    }

    let mut queue = inbox_runs(&pg, &seeded).await;
    queue.sort();
    let mut expected = vec![a.to_string(), b.to_string()];
    expected.sort();
    assert_eq!(queue, expected, "exactly the two requested runs are listed");
}

/// @verify=review-inbox-4 — another tenant's items never appear.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn queue_is_tenant_scoped() {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let run_a = seed_run(&pg, &a).await;
    let run_b = seed_run(&pg, &b).await;

    for (seeded, run) in [(&a, run_a), (&b, run_b)] {
        let created = invoke_action(&pg, seeded, "review.request", json!({ "run_id": run }))
            .await
            .expect("the request succeeds");
        assert_eq!(created.status, 200, "{}", created.body);
    }

    assert_eq!(
        inbox_runs(&pg, &a).await,
        vec![run_a.to_string()],
        "tenant A sees only its own item"
    );
    assert_eq!(
        inbox_runs(&pg, &b).await,
        vec![run_b.to_string()],
        "tenant B sees only its own item"
    );
}

/// @verify=review-inbox-5 — dismissal records the actor, time and reason and leaves the queue.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dismiss_records_actor_and_reason() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let run = seed_run(&pg, &seeded).await;

    let created = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": run }))
        .await
        .expect("the request succeeds");
    let item = created.body["output"]["id"]
        .as_str()
        .expect("item id")
        .to_owned();

    let dismissed = invoke_action(
        &pg,
        &seeded,
        "review.dismiss",
        json!({ "item_id": item, "reason": "the cut is not ready" }),
    )
    .await
    .expect("the dismissal succeeds");
    assert_eq!(dismissed.status, 200, "{}", dismissed.body);
    assert_eq!(dismissed.body["output"]["state"], "dismissed");
    assert_eq!(
        dismissed.body["output"]["dismiss_reason"],
        "the cut is not ready"
    );
    assert_eq!(
        dismissed.body["output"]["dismissed_by"],
        seeded.user_id.to_string(),
        "the record names the actor"
    );
    assert!(
        dismissed.body["output"]["dismissed_at"].is_string(),
        "the record names the instant: {}",
        dismissed.body
    );

    assert!(
        inbox_runs(&pg, &seeded).await.is_empty(),
        "a dismissed item leaves the open queue"
    );
}

/// @verify=review-inbox-6 — an unknown or already-dismissed item is refused; the queue is unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dismiss_unknown_item_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let missing = invoke_action(
        &pg,
        &seeded,
        "review.dismiss",
        json!({ "item_id": Uuid::now_v7(), "reason": "no such item" }),
    )
    .await
    .expect_err("an unknown item is refused");
    assert_eq!(missing.status, 404, "{missing:?}");
    assert_eq!(missing.code, "not_found");

    let run = seed_run(&pg, &seeded).await;
    let created = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": run }))
        .await
        .expect("the request succeeds");
    let item = created.body["output"]["id"]
        .as_str()
        .expect("item id")
        .to_owned();

    invoke_action(
        &pg,
        &seeded,
        "review.dismiss",
        json!({ "item_id": item, "reason": "dismissed once" }),
    )
    .await
    .expect("the first dismissal succeeds");

    let again = invoke_action(
        &pg,
        &seeded,
        "review.dismiss",
        json!({ "item_id": item, "reason": "dismissed twice" }),
    )
    .await
    .expect_err("an already-dismissed item is refused");
    assert_eq!(again.status, 412, "{again:?}");
    assert_eq!(again.code, "already_dismissed");
    assert!(
        inbox_runs(&pg, &seeded).await.is_empty(),
        "the already-dismissed item is not open, so the queue is unchanged"
    );

    // An empty reason is the schema's refusal, before the store is consulted.
    let blank = invoke_action(
        &pg,
        &seeded,
        "review.dismiss",
        json!({ "item_id": Uuid::now_v7(), "reason": "   " }),
    )
    .await
    .expect_err("a blank reason is refused");
    assert_eq!(blank.status, 422, "{blank:?}");
}

/// @verify=review-inbox-7 — an item older than 24 hours is reminded once; a second pass adds none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reminder_after_24h_once() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let run = seed_run(&pg, &seeded).await;

    let created = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": run }))
        .await
        .expect("the request succeeds");
    let item = Uuid::parse_str(created.body["output"]["id"].as_str().expect("item id"))
        .expect("item uuid");

    // Queue it more than 24 hours ago.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query("UPDATE review_item SET created_at = now() - interval '25 hours' WHERE id = $1")
        .bind(item)
        .execute(&mut *tx)
        .await
        .expect("backdate the queue time");
    tx.commit().await.expect("commit");

    let first = invoke_action(&pg, &seeded, "review.remind", json!({}))
        .await
        .expect("the reminder pass runs");
    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(
        first.body["output"]["reminded"], 1,
        "the due item is reminded: {}",
        first.body
    );

    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event WHERE type = 'review.reminder' AND aggregate_id = $1",
    )
    .bind(item)
    .fetch_one(&mut *tx)
    .await
    .expect("count the reminder events");
    let stamp: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT reminded_at FROM review_item WHERE id = $1")
            .bind(item)
            .fetch_one(&mut *tx)
            .await
            .expect("read the stamp");
    tx.commit().await.expect("commit");
    assert_eq!(events, 1, "one reminder is emitted naming the item");
    assert!(stamp.is_some(), "the item is stamped as reminded");

    let second = invoke_action(&pg, &seeded, "review.remind", json!({}))
        .await
        .expect("a second pass runs");
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(
        second.body["output"]["reminded"], 0,
        "the stamped item is not due again: {}",
        second.body
    );

    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event WHERE type = 'review.reminder' AND aggregate_id = $1",
    )
    .bind(item)
    .fetch_one(&mut *tx)
    .await
    .expect("count the reminder events again");
    tx.commit().await.expect("commit");
    assert_eq!(events, 1, "a second pass emits no duplicate reminder");
}

/// @verify=review-inbox-8 — young and dismissed items are never reminded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_reminder_young_or_dismissed() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let young = seed_run(&pg, &seeded).await;
    let young_item = invoke_action(&pg, &seeded, "review.request", json!({ "run_id": young }))
        .await
        .expect("the young request succeeds");
    let young_item = Uuid::parse_str(young_item.body["output"]["id"].as_str().expect("item id"))
        .expect("item uuid");

    let dismissed_run = seed_run(&pg, &seeded).await;
    let dismissed = invoke_action(
        &pg,
        &seeded,
        "review.request",
        json!({ "run_id": dismissed_run }),
    )
    .await
    .expect("the dismissed request succeeds");
    let dismissed_item = Uuid::parse_str(dismissed.body["output"]["id"].as_str().expect("item id"))
        .expect("item uuid");

    // One 23 hours old; one queued 25 hours ago and dismissed since.
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    sqlx::query("UPDATE review_item SET created_at = now() - interval '23 hours' WHERE id = $1")
        .bind(young_item)
        .execute(&mut *tx)
        .await
        .expect("backdate the young item");
    sqlx::query("UPDATE review_item SET created_at = now() - interval '25 hours' WHERE id = $1")
        .bind(dismissed_item)
        .execute(&mut *tx)
        .await
        .expect("backdate the dismissed item");
    tx.commit().await.expect("commit");

    invoke_action(
        &pg,
        &seeded,
        "review.dismiss",
        json!({ "item_id": dismissed_item, "reason": "resolved before the reminder" }),
    )
    .await
    .expect("the dismissal succeeds");

    let pass = invoke_action(&pg, &seeded, "review.remind", json!({}))
        .await
        .expect("the reminder pass runs");
    assert_eq!(pass.status, 200, "{}", pass.body);
    assert_eq!(
        pass.body["output"]["reminded"], 0,
        "neither the young nor the dismissed item is reminded: {}",
        pass.body
    );

    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let events: i64 =
        sqlx::query_scalar("SELECT count(*) FROM event WHERE type = 'review.reminder'")
            .fetch_one(&mut *tx)
            .await
            .expect("count the reminder events");
    tx.commit().await.expect("commit");
    assert_eq!(events, 0, "no reminder is emitted for either item");
}
