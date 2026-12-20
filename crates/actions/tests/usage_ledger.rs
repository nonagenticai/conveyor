//! The usage ledger (conveyor#2443 P1).
//!
//! @verify=USAGE-LEDGER.1 — a tool call and a turn each write exactly one `usage_event` row, in the
//! caller's transaction, and a replay adds no second row.
//! @verify=USAGE-LEDGER.2 — the drain sends each un-drained event to the billing shim exactly once,
//! never re-sends a drained row, and never recounts a model unit from `inference_call`.
// @verify=MAIN-RED.6 the actions test targets compile under clippy -D warnings

#[path = "support/mod.rs"]
mod support;

use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::Value;

const INPUT_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

const USAGE_URL: &str = "CONVEYOR_EXTERNAL_BILLING_SHIM_URL";

async fn seed_tenant(pg: &support::Pg, slug: &str) -> support::Seeded {
    support::seed(pg, slug, "alice", "Alice").await
}

async fn insert_tool(conn: &mut sqlx::PgConnection, tenant: TenantId) -> uuid::Uuid {
    let toolkit: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status)
         VALUES ($1, 'echo', 1, 'Echo toolkit', 'echo', 'platform', 'published') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await
    .expect("insert the toolkit");
    sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'ping', '{}'::jsonb, 'read', 30, 'echo.ping', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit)
    .fetch_one(&mut *conn)
    .await
    .expect("insert the tool")
}

async fn insert_conversation(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    user: uuid::Uuid,
) -> uuid::Uuid {
    sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, title)
         VALUES ($1, $2, 'usage') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(user)
    .fetch_one(&mut *conn)
    .await
    .expect("insert the conversation")
}

fn tool_call(tool: uuid::Uuid) -> store::tool::NewToolCall<'static> {
    store::tool::NewToolCall {
        run_id: None,
        run_step_id: None,
        card_id: None,
        tool_id: tool,
        binding_id: None,
        tool_key: "echo.ping",
        toolkit_key: "echo",
        toolkit_version: 1,
        input_hash: INPUT_HASH,
        status: "ok",
        http_status: Some(200),
        latency_ms: 1,
        request_bytes: None,
        response_bytes: None,
        cost: None,
        error_class: None,
        error_message: None,
        resume_token: None,
        input: None,
    }
}

async fn ledger(pg: &support::Pg, tenant: TenantId) -> Vec<(String, String, i32)> {
    // `usage_event` is FORCE RLS; a read must run in a tenant-scoped transaction.
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scoped ledger read");
    let rows = sqlx::query_as(
        "SELECT kind, subject, quantity FROM usage_event WHERE tenant_id = $1 ORDER BY kind",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *tx)
    .await
    .expect("read the usage ledger");
    tx.rollback().await.expect("close the ledger read");
    rows
}

#[tokio::test]
async fn a_tool_call_and_a_turn_write_one_usage_event_each() {
    let db = support::Pg::fresh().await;
    let seeded = seed_tenant(&db, "usage-ledger-one").await;

    // Each caller commits its own scoped transaction.
    let mut tx = store::begin_scoped(&db.owner, seeded.tenant)
        .await
        .expect("scoped caller tx");
    let tool = insert_tool(&mut tx, seeded.tenant).await;
    let conversation = insert_conversation(&mut tx, seeded.tenant, seeded.user_id).await;

    let call_id = store::tool::insert_call(&mut tx, seeded.tenant, &tool_call(tool))
        .await
        .expect("the tool call commits with its usage event");
    let turn = store::copilot::append_turn_tx(
        &mut tx,
        seeded.tenant,
        &store::copilot::NewTurn {
            conversation_id: conversation,
            role: "user".to_owned(),
            body: "hello".to_owned(),
            meta: serde_json::json!({}),
            trace_id: None,
        },
    )
    .await
    .expect("the turn commits with its usage event");
    tx.commit().await.expect("commit the metered units");

    // Exactly one row per unit, naming the tenant, kind, subject and quantity.
    let rows = ledger(&db, seeded.tenant).await;
    assert_eq!(rows.len(), 2, "one event per metered unit: {rows:?}");
    assert_eq!(rows[0], ("tool_call".to_owned(), call_id.to_string(), 1));
    assert_eq!(rows[1], ("turn".to_owned(), turn.id.to_string(), 1));

    // A rolled-back caller leaves no usage_event row.
    let mut tx = store::begin_scoped(&db.owner, seeded.tenant)
        .await
        .expect("scoped rolled-back tx");
    store::tool::insert_call(&mut tx, seeded.tenant, &tool_call(tool))
        .await
        .expect("the row is written before the rollback");
    tx.rollback().await.expect("roll the caller back");
    assert_eq!(
        ledger(&db, seeded.tenant).await.len(),
        2,
        "a rollback leaves no usage event"
    );

    // A replay of the same unit adds no second row.
    let mut tx = store::begin_scoped(&db.owner, seeded.tenant)
        .await
        .expect("scoped replay tx");
    let inserted = store::usage::record_usage_tx(
        &mut tx,
        seeded.tenant,
        store::usage::TOOL_CALL,
        &call_id.to_string(),
        1,
    )
    .await
    .expect("the replay is refused by the unique key");
    assert!(!inserted, "the replay inserts nothing");
    tx.commit().await.expect("commit the no-op replay");
    assert_eq!(
        ledger(&db, seeded.tenant).await.len(),
        2,
        "a replay adds no second row"
    );
}

type Seen = Arc<Mutex<Vec<Value>>>;

async fn record_usage(State(seen): State<Seen>, Json(body): Json<Value>) -> axum::http::StatusCode {
    seen.lock().expect("stub lock").push(body);
    axum::http::StatusCode::OK
}

async fn start_stub() -> (Seen, String) {
    let seen: Seen = Arc::new(Mutex::new(Vec::new()));
    let app = Router::new()
        .route("/api/usage/rollup", post(record_usage))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the billing-shim stub");
    let addr = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (seen, format!("http://{addr}"))
}

#[tokio::test]
async fn a_drain_sends_each_event_once_and_never_recounts_inference_call() {
    let db = support::Pg::fresh().await;
    let seeded = seed_tenant(&db, "usage-ledger-two").await;
    let (seen, base) = start_stub().await;
    support::set_env(USAGE_URL, &base);

    // Two un-drained events, one already-drained event, and one model unit in inference_call.
    let mut tx = store::begin_scoped(&db.owner, seeded.tenant)
        .await
        .expect("scoped setup tx");
    for (kind, subject) in [("tool_call", "tool-1"), ("turn", "turn-1")] {
        assert!(
            store::usage::record_usage_tx(&mut tx, seeded.tenant, kind, subject, 1)
                .await
                .expect("record an un-drained event"),
            "the fixture event is new"
        );
    }
    sqlx::query(
        "INSERT INTO usage_event (tenant_id, kind, subject, quantity, drained_at)
         VALUES ($1, 'turn', 'already-drained', 1, now())",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("insert a drained event");
    sqlx::query(
        "INSERT INTO inference_call (tenant_id, caller_kind, model)
         VALUES ($1, 'other', 'test-model')",
    )
    .bind(seeded.tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("insert a model unit");
    tx.commit().await.expect("commit the fixtures");

    // First run: the two un-drained rows, once each.
    let first = conveyor_actions::usage::drain(&db.runtime, seeded.tenant)
        .await
        .expect("first drain");
    assert_eq!(first, 2, "the already-drained row is not re-sent");
    assert_eq!(
        seen.lock().expect("stub lock").len(),
        2,
        "one POST per un-drained event"
    );

    // Second run: nothing left to send, and no drained row is re-sent.
    let second = conveyor_actions::usage::drain(&db.runtime, seeded.tenant)
        .await
        .expect("second drain");
    assert_eq!(second, 0, "a drained row is never sent twice");
    let bodies = seen.lock().expect("stub lock").clone();
    assert_eq!(bodies.len(), 2, "the second run posts nothing");

    let subjects: Vec<&str> = bodies
        .iter()
        .filter_map(|body| body.get("subject").and_then(Value::as_str))
        .collect();
    assert_eq!(subjects.len(), 2);
    assert!(subjects.contains(&"tool-1"));
    assert!(subjects.contains(&"turn-1"));
    assert!(
        !subjects.contains(&"already-drained"),
        "a drained row is not sent"
    );
    // The model unit is never re-sent as a usage event.
    assert!(
        !bodies
            .iter()
            .any(|body| body.get("model").and_then(Value::as_str) == Some("test-model")),
        "inference_call is never recounted by the drain"
    );
}
