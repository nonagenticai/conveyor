//! #2443 P2 — a turn posted at the tenant's `turn` cap is refused `429 usage_quota_exceeded`
//! BEFORE `conversation_turn` append writes the turn row and its `usage_event`.
//!
//! @verify=QUOTA.3 — the turn route checks the `turn` cap before the append, so a refused turn
//! writes zero `conversation_turn` rows and zero `usage_event` rows on both the sync path and the
//! `?mode=async` acceptance, and reaches no model.
//!
//! The rows are read as the superuser: `pg.owner` is under FORCE RLS, so an unscoped owner read
//! returns zero and would make the "no row" assertion vacuous.

#[path = "copilot/mod.rs"]
mod copilot;

use serde_json::json;
use uuid::Uuid;

/// Cap the tenant's `turn` kind at one and pre-charge exactly one event, so the tenant is AT the
/// cap. The shared fixture already inserted the active `conveyor` entitlement row.
async fn put_at_turn_cap(pg: &copilot::support::Pg, tenant: Uuid) {
    let tenant_id = conveyor_store::TenantId::from_uuid(tenant).expect("non-nil tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant_id)
        .await
        .expect("scope the cap fixture");
    sqlx::query(
        "UPDATE app_licence SET raw = $3, checked_at = now()
          WHERE tenant_id = $1 AND app_key = $2",
    )
    .bind(tenant)
    .bind("conveyor")
    .bind(json!({"active": true, "status": "active", "usage_caps": {"turn": 1}}))
    .execute(&mut *tx)
    .await
    .expect("declare the turn cap");
    sqlx::query(
        "INSERT INTO usage_event (tenant_id, kind, subject, quantity)
         VALUES ($1, 'turn', 'seed', 1)",
    )
    .bind(tenant)
    .execute(&mut *tx)
    .await
    .expect("seed the metered turn");
    tx.commit().await.expect("commit the cap fixture");
}

/// The conversation's turn rows, read as the superuser.
async fn turn_rows(pg: &copilot::support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM conversation_turn WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count conversation_turn rows")
}

/// The tenant's `turn` usage events, read as the superuser.
async fn turn_events(pg: &copilot::support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = 'turn'")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count usage_event rows")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_turn_at_the_cap_is_refused_429_with_no_rows() {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let conversation = copilot::conversation(&running, "dev:alice").await;

    put_at_turn_cap(&pg, seeded.tenant_id).await;
    assert_eq!(
        turn_events(&pg, seeded.tenant_id).await,
        1,
        "the fixture pre-charged one turn: the tenant is at the cap"
    );
    assert_eq!(
        turn_rows(&pg, seeded.tenant_id).await,
        0,
        "no conversation_turn row exists before the request"
    );

    // The sync path: the cap is checked BEFORE the append, so the turn is refused without a row,
    // a charge, or a model call.
    let (status, body) = copilot::turn(&running, "dev:alice", conversation, "hello").await;
    assert_eq!(status, 429, "{body}");
    assert_eq!(body["type"], "usage_quota_exceeded", "{body}");
    assert_eq!(
        turn_rows(&pg, seeded.tenant_id).await,
        0,
        "a refused sync turn writes no conversation_turn row"
    );
    assert_eq!(
        turn_events(&pg, seeded.tenant_id).await,
        1,
        "a refused sync turn writes no usage_event"
    );
    assert_eq!(model.hits(), 0, "no model call reached the router");

    // The `?mode=async` acceptance: the same pre-append check refuses before the queue row.
    let (status, body) =
        copilot::turn_async(&running, "dev:alice", conversation, "hello again").await;
    assert_eq!(status, 429, "{body}");
    assert_eq!(body["type"], "usage_quota_exceeded", "{body}");
    assert_eq!(
        turn_rows(&pg, seeded.tenant_id).await,
        0,
        "a refused async turn writes no conversation_turn row"
    );
    assert_eq!(
        turn_events(&pg, seeded.tenant_id).await,
        1,
        "a refused async turn writes no usage_event"
    );
    assert_eq!(model.hits(), 0, "no model call reached the router");
}
