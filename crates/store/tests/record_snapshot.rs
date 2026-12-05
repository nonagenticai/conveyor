//! The record version, its snapshot and the refresh outbox (#1212).
//!
//! `cargo test -p conveyor-store --test record_snapshot -- --nocapture`.

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;

use std::sync::atomic::{AtomicUsize, Ordering};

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

/// A generator that must never run: the outbox has no refresh for it to settle.
fn must_not_generate(_: TenantId) -> Result<record::Generated, String> {
    panic!("the generator ran with no pending refresh")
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
async fn run_once_writes_the_snapshot_and_completes_the_outbox() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-a").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    tx.commit().await.expect("commit");

    let calls = AtomicUsize::new(0);
    let outcome = record::run_once(&db.runtime, tenant, &|called_for: TenantId| {
        assert_eq!(
            called_for, tenant,
            "the generator runs for the claimed tenant"
        );
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(record::Generated {
            json: "{\"artefacts\":[]}".to_owned(),
            source_sha: "sha-1".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    })
    .await
    .expect("run once")
    .expect("a pending refresh");

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(outcome.version, 1);
    assert!(outcome.error.is_none());

    let snapshot = record::latest_snapshot(&db.runtime, tenant)
        .await
        .expect("snapshot read")
        .expect("the worker wrote the snapshot");
    assert_eq!(outcome.snapshot_id, Some(snapshot.id));
    assert_eq!(snapshot.version, 1);
    assert_eq!(snapshot.source_sha.as_deref(), Some("sha-1"));
    assert_eq!(snapshot.json, "{\"artefacts\":[]}");
    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(state.current_snapshot_id, Some(snapshot.id));

    let completed: Option<Option<String>> = sqlx::query_scalar(
        "SELECT error FROM record_refresh WHERE id = $1 AND completed_at IS NOT NULL",
    )
    .bind(outcome.refresh_id)
    .fetch_optional(&db.super_pool)
    .await
    .expect("the outbox row");
    assert_eq!(
        completed,
        Some(None),
        "the outbox row completed without an error"
    );

    let none = record::run_once(&db.runtime, tenant, &must_not_generate)
        .await
        .expect("run once");
    assert!(none.is_none());
}

#[tokio::test]
async fn a_generator_error_completes_the_outbox_and_writes_no_snapshot() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-a").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    tx.commit().await.expect("commit");

    let outcome = record::run_once(&db.runtime, tenant, &|_: TenantId| -> Result<
        record::Generated,
        String,
    > {
        Err("the generator failed".to_owned())
    })
    .await
    .expect("run once")
    .expect("a pending refresh");

    assert_eq!(outcome.version, 1);
    assert!(
        outcome.snapshot_id.is_none(),
        "a failed generation writes no snapshot"
    );
    assert_eq!(outcome.error.as_deref(), Some("the generator failed"));

    let snapshots: i64 = sqlx::query_scalar("SELECT count(*) FROM record_snapshot")
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    assert_eq!(snapshots, 0);
    let completed: Option<Option<String>> = sqlx::query_scalar(
        "SELECT error FROM record_refresh WHERE id = $1 AND completed_at IS NOT NULL",
    )
    .bind(outcome.refresh_id)
    .fetch_optional(&db.super_pool)
    .await
    .expect("the outbox row");
    assert_eq!(completed, Some(Some("the generator failed".to_owned())));

    // A completed failure is not retried, so the outbox cannot spin on it.
    let none = record::run_once(&db.runtime, tenant, &must_not_generate)
        .await
        .expect("run once");
    assert!(none.is_none());
}

#[tokio::test]
async fn two_pending_refreshes_are_processed_one_per_call() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-a").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 2);
    tx.commit().await.expect("commit");

    let generate = |_: TenantId| -> Result<record::Generated, String> {
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    };

    let first = record::run_once(&db.runtime, tenant, &generate)
        .await
        .expect("run once")
        .expect("the first pending refresh");
    assert_eq!(first.version, 1, "the oldest refresh is claimed first");
    let pending: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE completed_at IS NULL")
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(pending, 1, "one call settles exactly one refresh");

    let second = record::run_once(&db.runtime, tenant, &generate)
        .await
        .expect("run once")
        .expect("the second pending refresh");
    assert_eq!(second.version, 2);

    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM record_snapshot ORDER BY version")
            .fetch_all(&db.super_pool)
            .await
            .expect("the snapshots");
    assert_eq!(versions, vec![1, 2]);
    assert!(
        record::run_once(&db.runtime, tenant, &generate)
            .await
            .expect("run once")
            .is_none(),
        "a drained outbox calls no generator"
    );
}

#[tokio::test]
async fn the_snapshot_table_retains_the_latest_two_versions() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-a").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    for _ in 0..3 {
        record::bump_tx(&mut tx, tenant).await.expect("bump");
    }
    tx.commit().await.expect("commit");

    let generate = |_: TenantId| -> Result<record::Generated, String> {
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    };
    for _ in 0..3 {
        record::run_once(&db.runtime, tenant, &generate)
            .await
            .expect("run once")
            .expect("a pending refresh");
    }

    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM record_snapshot ORDER BY version")
            .fetch_all(&db.super_pool)
            .await
            .expect("the snapshots");
    assert_eq!(
        versions,
        vec![2, 3],
        "the previous version stays as the witness; older bodies are pruned"
    );
    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    let newest = record::latest_snapshot(&db.runtime, tenant)
        .await
        .expect("snapshot read")
        .expect("the newest snapshot exists");
    assert_eq!(state.current_snapshot_id, Some(newest.id));
    assert_eq!(newest.version, 3);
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
