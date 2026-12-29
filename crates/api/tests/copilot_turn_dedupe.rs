//! #3765 — copilot turn idempotency: a retried turn carrying the same client turn key replays
//! the accepted turn instead of creating a second row or charging a second usage event.
//!
//! Each scenario carries its literal `@verify` id.

use crate::copilot;

use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

async fn post_turn(
    running: &copilot::support::Running,
    conversation: Uuid,
    body: Value,
) -> (u16, Value) {
    running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/turns"),
            Some(TOKEN),
            &[],
            Some(body),
        )
        .await
}

async fn post_turn_async(
    running: &copilot::support::Running,
    conversation: Uuid,
    body: Value,
) -> (u16, Value) {
    running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/turns?mode=async"),
            Some(TOKEN),
            &[],
            Some(body),
        )
        .await
}

async fn turn_rows(pg: &copilot::support::Pg, conversation: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM conversation_turn WHERE conversation_id = $1")
        .bind(conversation)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count turns")
}

async fn turn_events(pg: &copilot::support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = 'turn'")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count turn usage events")
}

async fn client_key_rows(pg: &copilot::support::Pg, conversation: Uuid, key: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM conversation_turn WHERE conversation_id = $1 AND client_turn_id = $2",
    )
    .bind(conversation)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count client-key rows")
}

async fn set_turn_cap(pg: &copilot::support::Pg, tenant: Uuid, cap: i64) {
    let tenant_id = conveyor_store::TenantId::from_uuid(tenant).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant_id)
        .await
        .expect("scope the cap fixture");
    sqlx::query(
        "UPDATE app_licence SET raw = $3, checked_at = now()
          WHERE tenant_id = $1 AND app_key = $2",
    )
    .bind(tenant)
    .bind("conveyor")
    .bind(json!({"active": true, "status": "active", "usage_caps": {"turn": cap}}))
    .execute(&mut *tx)
    .await
    .expect("declare the turn cap");
    tx.commit().await.expect("commit the cap fixture");
}

async fn drain_jobs(pg: &copilot::support::Pg, turn_id: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE kind = 'copilot.turn.drain' AND dedupe_key = $1",
    )
    .bind(format!("copilot.turn:{turn_id}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count drain jobs")
}

async fn dedupe_event_payloads(pg: &copilot::support::Pg) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT payload::text FROM event WHERE type = 'conversation_turn.dedupe_recorded'",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("read dedupe-hit events")
}

/// @verify=TURN-DEDUPE.1.1 — a retried turn with the same key returns the existing turn and one turn row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retried_turn_with_same_key_returns_existing_turn() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("the answer");
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-1"}),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let turn_id = first["turn"]["id"].as_str().expect("turn id").to_owned();
    let rows = turn_rows(&pg, conversation).await;
    let events = turn_events(&pg, seeded.tenant_id).await;

    let (status, second) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-1"}),
    )
    .await;
    assert_eq!(status, 201, "a replay returns the stored turn: {second}");
    assert_eq!(second["turn"]["id"].as_str(), Some(turn_id.as_str()));
    assert_eq!(model.hits(), 1, "the model is called once");
    assert_eq!(turn_rows(&pg, conversation).await, rows);
    assert_eq!(turn_events(&pg, seeded.tenant_id).await, events);
}

/// @verify=TURN-DEDUPE.1.2 — a duplicate at the quota cap is deduped before the quota check.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retried_turn_at_quota_cap_is_deduped_before_quota() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("first answer");
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-2"}),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let events = turn_events(&pg, seeded.tenant_id).await;
    // Put the tenant at its turn cap with no headroom.
    set_turn_cap(&pg, seeded.tenant_id, events).await;

    let (status, second) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-2"}),
    )
    .await;
    assert_eq!(
        status, 201,
        "the retry replays before the quota check: {second}"
    );
    assert_eq!(model.hits(), 1);
    assert_eq!(
        turn_events(&pg, seeded.tenant_id).await,
        events,
        "no new usage_event is written"
    );
}

/// @verify=TURN-DEDUPE.2.1 — the same key with a different body is refused 409 and writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn same_key_different_body_is_refused() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("answer");
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn(
        &running,
        conversation,
        json!({"body": "show me the board", "client_turn_id": "c-3"}),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let rows = turn_rows(&pg, conversation).await;
    let events = turn_events(&pg, seeded.tenant_id).await;

    let (status, body) = post_turn(
        &running,
        conversation,
        json!({"body": "archive the project", "client_turn_id": "c-3"}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "idempotency_key_conflict", "{body}");
    assert_eq!(turn_rows(&pg, conversation).await, rows);
    assert_eq!(turn_events(&pg, seeded.tenant_id).await, events);
}

/// @verify=TURN-DEDUPE.2.2 — the same key in another conversation is a separate turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn same_key_in_another_conversation_is_a_separate_turn() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("answer a");
    model.text("answer b");
    let conversation_a = copilot::conversation(&running, TOKEN).await;
    let conversation_b = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn(
        &running,
        conversation_a,
        json!({"body": "hello", "client_turn_id": "c-4"}),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let (status, second) = post_turn(
        &running,
        conversation_b,
        json!({"body": "hello", "client_turn_id": "c-4"}),
    )
    .await;
    assert_eq!(status, 201, "{second}");
    assert_ne!(second["turn"]["id"], first["turn"]["id"]);
    assert_eq!(model.hits(), 2);
}

/// @verify=TURN-DEDUPE.4.1 — a completed turn retried with the same key returns the stored terminal turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retried_completed_turn_returns_stored_terminal_turn() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("stored reply");
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-5"}),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let turn_id = first["turn"]["id"].as_str().expect("turn id").to_owned();

    let (status, second) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-5"}),
    )
    .await;
    assert_eq!(status, 201, "{second}");
    assert_eq!(second["turn"]["id"].as_str(), Some(turn_id.as_str()));
    assert_eq!(second["turn"]["meta"]["status"], "completed", "{second}");
    assert_eq!(second["turn"]["body"], "stored reply", "{second}");
    assert_eq!(model.hits(), 1, "no model call on the replay");
    assert_eq!(turn_rows(&pg, conversation).await, 2);
    assert_eq!(turn_events(&pg, seeded.tenant_id).await, 2);
}

/// @verify=TURN-DEDUPE.4.2 — an in-flight turn retried in async mode returns the existing turn and no second drain event.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retried_in_flight_turn_returns_existing_turn_without_second_drain() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn_async(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-6"}),
    )
    .await;
    assert_eq!(status, 202, "{first}");
    let turn_id = first["turn_id"].as_str().expect("turn id").to_owned();

    let (status, second) = post_turn_async(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-6"}),
    )
    .await;
    assert_eq!(status, 202, "{second}");
    assert_eq!(second["turn_id"].as_str(), Some(turn_id.as_str()));
    assert_eq!(drain_jobs(&pg, &turn_id).await, 1, "one drain event only");
}

/// @verify=TURN-DEDUPE.5.1 — an async retry returns the existing turn and writes no second drain event.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn async_retry_does_not_enqueue_second_drain_event() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn_async(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-7"}),
    )
    .await;
    assert_eq!(status, 202, "{first}");
    let turn_id = first["turn_id"].as_str().expect("turn id").to_owned();
    let (status, second) = post_turn_async(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-7"}),
    )
    .await;
    assert_eq!(status, 202, "{second}");
    assert_eq!(second["turn_id"].as_str(), Some(turn_id.as_str()));
    assert_eq!(drain_jobs(&pg, &turn_id).await, 1);
    assert_eq!(turn_rows(&pg, conversation).await, 2);
}

async fn insert_project_request(pg: &copilot::support::Pg, tenant: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_request
             (tenant_id, external_ref, external_origin, payload, objective, size_estimate,
              complexity, autonomy, outputs, stage)
         VALUES ($1, $2, 'test', '{}'::jsonb, 'Dedupe surface request', 'm', 'moderate',
                 'approval', $3, 'clarifying')
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("REQ-{}", Uuid::now_v7().simple()))
    .bind(json!([{"title": "Business case", "note": "one page"}]))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project_request")
}

async fn conversation_with_subject(
    running: &copilot::support::Running,
    subject_kind: &str,
    subject_id: Uuid,
) -> Uuid {
    let (status, body) = running
        .http(
            Method::POST,
            "/api/copilot/conversations",
            Some(TOKEN),
            &[],
            Some(json!({ "subject_kind": subject_kind, "subject_id": subject_id })),
        )
        .await;
    assert_eq!(status, 201, "create conversation: {body}");
    Uuid::parse_str(body["id"].as_str().expect("id")).expect("uuid")
}

/// @verify=TURN-DEDUPE.5.2 — a surface submit retry carries the key and returns the same turn.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn surface_submit_retry_reuses_turn() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let request_id = insert_project_request(&pg, seeded.tenant_id).await;
    let conversation = conversation_with_subject(&running, "project_request", request_id).await;

    model.tool_call(
        "surfaces_show",
        json!({"kind": "definition", "subject_kind": "project_request", "subject_id": request_id}),
    );
    model.text("Here is the surface.");
    let (status, body) = copilot::turn(&running, TOKEN, conversation, "show it").await;
    assert_eq!(status, 201, "{body}");
    let surface_id = format!("definition:project_request:{request_id}");

    model.text("thanks for the feedback");
    let action = json!({
        "surface_id": surface_id,
        "name": "feedback",
        "source_component_id": "feedback-send",
        "context": {"feedback": "looks good"},
        "client_turn_id": "c-8",
        "timestamp": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    });
    let (status, first) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/surface/actions"),
            Some(TOKEN),
            &[],
            Some(action.clone()),
        )
        .await;
    assert_eq!(status, 200, "{first}");
    let turn_id = first["turn"]["id"].as_str().expect("turn id").to_owned();
    let hits = model.hits();

    let (status, second) = running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/surface/actions"),
            Some(TOKEN),
            &[],
            Some(action),
        )
        .await;
    assert_eq!(status, 200, "{second}");
    assert_eq!(second["turn"]["id"].as_str(), Some(turn_id.as_str()));
    assert_eq!(model.hits(), hits, "the replay runs no second model call");
}

/// @verify=TURN-DEDUPE.6.2 — an invalid key and a changed body are refused without writing anything.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_key_and_changed_body_refusals_write_nothing() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("answer");
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-10"}),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let rows = turn_rows(&pg, conversation).await;
    let events = turn_events(&pg, seeded.tenant_id).await;

    let (status, body) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": ""}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "client_turn_id_invalid", "{body}");

    let long_key = "x".repeat(256);
    let (status, body) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": long_key}),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "client_turn_id_invalid", "{body}");

    let (status, body) = post_turn(
        &running,
        conversation,
        json!({"body": "a different body", "client_turn_id": "c-10"}),
    )
    .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "idempotency_key_conflict", "{body}");
    assert_eq!(turn_rows(&pg, conversation).await, rows);
    assert_eq!(turn_events(&pg, seeded.tenant_id).await, events);
}

/// @verify=TURN-DEDUPE.6.3 — a quota refusal on the first attempt leaves the key free.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quota_refusal_leaves_key_free() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("admitted later");
    let conversation = copilot::conversation(&running, TOKEN).await;

    let tenant_id = conveyor_store::TenantId::from_uuid(seeded.tenant_id).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant_id)
        .await
        .expect("scope the cap fixture");
    sqlx::query(
        "UPDATE app_licence SET raw = $3, checked_at = now()
          WHERE tenant_id = $1 AND app_key = $2",
    )
    .bind(seeded.tenant_id)
    .bind("conveyor")
    .bind(json!({"active": true, "status": "active", "usage_caps": {"turn": 1}}))
    .execute(&mut *tx)
    .await
    .expect("declare the turn cap");
    sqlx::query(
        "INSERT INTO usage_event (tenant_id, kind, subject, quantity)
         VALUES ($1, 'turn', 'seed', 1)",
    )
    .bind(seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("seed the metered turn");
    tx.commit().await.expect("commit the cap fixture");

    let (status, body) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-11"}),
    )
    .await;
    assert_eq!(status, 429, "{body}");
    assert_eq!(client_key_rows(&pg, conversation, "c-11").await, 0);
    assert_eq!(turn_rows(&pg, conversation).await, 0);

    set_turn_cap(&pg, seeded.tenant_id, 10).await;
    let (status, body) = post_turn(
        &running,
        conversation,
        json!({"body": "hello", "client_turn_id": "c-11"}),
    )
    .await;
    assert_eq!(status, 201, "the key stayed free: {body}");
    assert_eq!(client_key_rows(&pg, conversation, "c-11").await, 1);
}

/// @verify=TURN-DEDUPE.7.1 — a dedupe hit records an audit row without the body.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dedupe_hit_is_recorded_without_body() {
    let pg = copilot::support::Pg::fresh().await;
    let _seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    model.text("the reply");
    let conversation = copilot::conversation(&running, TOKEN).await;

    let (status, first) = post_turn(
        &running,
        conversation,
        json!({"body": "secret-body-text", "client_turn_id": "c-12"}),
    )
    .await;
    assert_eq!(status, 201, "{first}");
    let (status, second) = post_turn(
        &running,
        conversation,
        json!({"body": "secret-body-text", "client_turn_id": "c-12"}),
    )
    .await;
    assert_eq!(status, 201, "{second}");

    let payloads = dedupe_event_payloads(&pg).await;
    assert_eq!(payloads.len(), 1, "one dedupe-hit event: {payloads:?}");
    let payload = &payloads[0];
    assert!(payload.contains("c-12"), "names the key: {payload}");
    assert!(
        payload.contains(&conversation.to_string()),
        "names the conversation: {payload}"
    );
    assert!(
        !payload.contains("secret-body-text"),
        "no request body: {payload}"
    );
    assert!(!payload.contains("the reply"), "no reply body: {payload}");
}
