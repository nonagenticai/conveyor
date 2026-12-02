//! The record version, its snapshot and the refresh outbox (#1212).
//!
//! `cargo test -p conveyor-store --test record_snapshot -- --nocapture`.

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;

use chrono::Utc;
use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::record;
use uuid::Uuid;

async fn a_tenant(db: &common::TestDb, slug: &str) -> TenantId {
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
            .bind(slug)
            .bind(format!("Record {slug}"))
            .fetch_one(&db.super_pool)
            .await
            .expect("seed a tenant");
    TenantId::from_uuid(id).expect("non-nil")
}

#[tokio::test]
async fn a_bump_versions_the_record_and_leaves_one_durable_refresh() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-a").await;

    // A rolled-back mutation takes its version and its outbox row with it.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump 1"), 1);
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump 2"), 2);
    tx.rollback().await.expect("rollback");
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM record_refresh")
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    assert_eq!(pending, 0, "a rolled-back mutation leaves no refresh");

    // A committed mutation persists the version and one outbox row per bump.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump 1"), 1);
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump 2"), 2);
    tx.commit().await.expect("commit");

    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(state.version, 2);
    let pending: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE completed_at IS NULL")
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(pending, 2);

    // The worker writes a snapshot at the version; the route reads the newest one.
    let body = "{\"artefacts\":[]}";
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let id = record::insert_snapshot_tx(&mut tx, tenant, 2, Some("sha-2"), Utc::now(), body)
        .await
        .expect("snapshot");
    tx.commit().await.expect("commit");

    let snapshot = record::latest_snapshot(&db.runtime, tenant)
        .await
        .expect("snapshot read")
        .expect("the snapshot exists");
    assert_eq!(snapshot.id, id);
    assert_eq!(snapshot.version, 2);
    assert_eq!(snapshot.json, body);
    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(state.current_snapshot_id, Some(id));
}

#[tokio::test]
async fn the_snapshot_is_tenant_isolated() {
    let db = common::TestDb::fresh().await;
    let a = a_tenant(&db, "record-a").await;
    let b = a_tenant(&db, "record-b").await;

    let mut tx = begin_scoped(&db.runtime, a).await.expect("scope");
    record::bump_tx(&mut tx, a).await.expect("bump");
    record::insert_snapshot_tx(&mut tx, a, 1, None, Utc::now(), "{}")
        .await
        .expect("snapshot");
    tx.commit().await.expect("commit");

    assert!(
        record::latest_snapshot(&db.runtime, b)
            .await
            .expect("read")
            .is_none(),
        "another tenant's snapshot must be invisible"
    );
}
