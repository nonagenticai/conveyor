//! The record version, its snapshot and the refresh outbox (#1212).
//!
//! `cargo test -p conveyor-store --test record_snapshot -- --nocapture`.

use crate::common;

use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::Utc;
use conveyor_domain::{ListKind, TenantId};
use conveyor_store as store;
use conveyor_store::begin_scoped;
use conveyor_store::begin_scoped_read_only;
use conveyor_store::record;
use conveyor_store::task::{NewTask, NewTaskList, insert_task_list_tx, insert_task_tx};
use rust_decimal::Decimal;
use serde_json::Value;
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
    record::set_current_snapshot_tx(&mut tx, tenant, id)
        .await
        .expect("current");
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

/// #3009: pending bumps coalesce into one snapshot at the newest version.
#[tokio::test]
async fn two_pending_refreshes_coalesce_into_one_snapshot() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-a").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 2);
    tx.commit().await.expect("commit");

    let calls = AtomicUsize::new(0);
    let generate = |_: TenantId| -> Result<record::Generated, String> {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    };

    let outcome = record::run_once(&db.runtime, tenant, &generate)
        .await
        .expect("run once")
        .expect("the pending refreshes");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "one pass generates once");
    assert_eq!(outcome.version, 2, "the newest refresh is claimed");
    let pending: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE completed_at IS NULL")
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(pending, 0, "the whole backlog settles in one pass");

    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM record_snapshot ORDER BY version")
            .fetch_all(&db.super_pool)
            .await
            .expect("the snapshots");
    assert_eq!(versions, vec![2], "one snapshot at the newest version");
    assert!(
        record::run_once(&db.runtime, tenant, &generate)
            .await
            .expect("run once")
            .is_none(),
        "a drained outbox calls no generator"
    );
}

/// #3009: a failed coalesced pass settles only the claimed row with the error and leaves the
/// older pending rows pending, so no version is marked completed without a snapshot.
#[tokio::test]
async fn a_failed_coalesced_pass_leaves_older_rows_pending() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-error-backlog").await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 2);
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 3);
    tx.commit().await.expect("commit");

    let outcome = record::run_once(&db.runtime, tenant, &|_: TenantId| {
        Err("the generator failed".to_owned())
    })
    .await
    .expect("run once")
    .expect("a pending refresh");
    assert_eq!(outcome.version, 3, "the newest refresh is claimed");
    assert_eq!(outcome.error.as_deref(), Some("the generator failed"));

    let snapshots: i64 = sqlx::query_scalar("SELECT count(*) FROM record_snapshot")
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    assert_eq!(snapshots, 0, "a failed pass writes no snapshot");
    let falsely_ok: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM record_refresh WHERE completed_at IS NOT NULL AND error IS NULL",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("count");
    assert_eq!(
        falsely_ok, 0,
        "no version is settled as superseded without a durable snapshot"
    );
    let pending: Vec<i64> = sqlx::query_scalar(
        "SELECT version FROM record_refresh WHERE completed_at IS NULL ORDER BY version",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("the pending rows");
    assert_eq!(
        pending,
        vec![1, 2],
        "older pending rows stay pending for a later pass"
    );

    // The next successful pass coalesces the remaining backlog into one snapshot.
    let outcome = record::run_once(&db.runtime, tenant, &|_: TenantId| {
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    })
    .await
    .expect("run once")
    .expect("the remaining backlog");
    assert_eq!(outcome.version, 2);
    let pending: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE completed_at IS NULL")
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(pending, 0);
}

/// @verify=REFRESH.1 — a backlog of 2,060 pending bumps coalesces into one snapshot at the
/// newest version (#3009).
#[tokio::test]
async fn backlog_coalesces_to_one_snapshot() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-backlog").await;

    // The measured live backlog: 2,060 pending record_refresh rows, versions 1..=2060.
    const BACKLOG: i64 = 2060;
    sqlx::query("INSERT INTO record_state (tenant_id, version) VALUES ($1, $2)")
        .bind(tenant.as_uuid())
        .bind(BACKLOG)
        .execute(&db.super_pool)
        .await
        .expect("seed the record state");
    sqlx::query(
        "INSERT INTO record_refresh (tenant_id, version) \
         SELECT $1, g FROM generate_series(1::bigint, $2::bigint) AS g",
    )
    .bind(tenant.as_uuid())
    .bind(BACKLOG)
    .execute(&db.super_pool)
    .await
    .expect("seed the pending backlog");

    let calls = AtomicUsize::new(0);
    let outcome = record::run_once(&db.runtime, tenant, &|_: TenantId| {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(record::Generated {
            json: "{\"artefacts\":[]}".to_owned(),
            source_sha: "sha-2060".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    })
    .await
    .expect("run once")
    .expect("a pending refresh");

    assert_eq!(
        calls.load(Ordering::SeqCst),
        1,
        "the generator runs once for the whole backlog"
    );
    assert_eq!(
        outcome.version, BACKLOG,
        "the snapshot is at the newest version"
    );

    let versions: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM record_snapshot ORDER BY version")
            .fetch_all(&db.super_pool)
            .await
            .expect("the snapshots");
    assert_eq!(
        versions,
        vec![BACKLOG],
        "one snapshot at the newest version"
    );

    let pending: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE completed_at IS NULL")
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(pending, 0, "zero pending rows remain for the tenant");

    let failed: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE error IS NOT NULL")
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(failed, 0, "superseded rows settle without an error");
}

/// @verify=REFRESH.2 — a version bumped while the snapshot is generating stays pending for the
/// next pass (#3009).
#[tokio::test]
async fn newer_bump_stays_pending() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-newer").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 2);
    tx.commit().await.expect("commit");

    let runtime_url = db.runtime_url.clone();
    let tenant_uuid = tenant.as_uuid();
    let bumped = AtomicUsize::new(0);
    let calls = AtomicUsize::new(0);
    let outcome = record::run_once(&db.runtime, tenant, &|_: TenantId| {
        calls.fetch_add(1, Ordering::SeqCst);
        // The mutation commits while the claimed v2 snapshot is generating. The generator is
        // synchronous, so the bump runs on its own thread with its own runtime and connection.
        if bumped.swap(1, Ordering::SeqCst) == 0 {
            let url = runtime_url.clone();
            std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("the bump runtime");
                runtime.block_on(async move {
                    let pool = sqlx::PgPool::connect(&url)
                        .await
                        .expect("connect the bump pool");
                    let tenant = TenantId::from_uuid(tenant_uuid).expect("non-nil tenant");
                    let mut tx = begin_scoped(&pool, tenant).await.expect("scope the bump");
                    assert_eq!(
                        record::bump_tx(&mut tx, tenant)
                            .await
                            .expect("the newer bump"),
                        3
                    );
                    tx.commit().await.expect("commit the bump");
                });
            })
            .join()
            .unwrap_or_else(|_| panic!("the bump thread panicked"));
        }
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    })
    .await
    .expect("run once")
    .expect("a pending refresh");

    assert_eq!(
        outcome.version, 2,
        "the claimed version was the newest at claim time"
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let pending: Vec<i64> = sqlx::query_scalar(
        "SELECT version FROM record_refresh WHERE completed_at IS NULL ORDER BY version",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("the pending rows");
    assert_eq!(pending, vec![3], "the newer bump stays pending");

    // The next pass claims the newer bump and writes the snapshot at v3.
    let next = record::run_once(&db.runtime, tenant, &|_: TenantId| {
        calls.fetch_add(1, Ordering::SeqCst);
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    })
    .await
    .expect("run once")
    .expect("the newer bump");
    assert_eq!(next.version, 3);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let remaining: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_refresh WHERE completed_at IS NULL")
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(remaining, 0);
    let snapshots: Vec<i64> =
        sqlx::query_scalar("SELECT version FROM record_snapshot ORDER BY version")
            .fetch_all(&db.super_pool)
            .await
            .expect("the snapshots");
    assert_eq!(snapshots, vec![2, 3]);
}

#[tokio::test]
async fn the_snapshot_table_retains_the_latest_two_versions() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-a").await;

    let generate = |_: TenantId| -> Result<record::Generated, String> {
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha".to_owned(),
            generated_at: Utc::now(),
            pages: Vec::new(),
        })
    };
    // One bump per pass: a coalesced backlog would write only the newest snapshot (#3009).
    for _ in 0..3 {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        record::bump_tx(&mut tx, tenant).await.expect("bump");
        tx.commit().await.expect("commit");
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

/// @verify=rs-bump-not-blocked — the snapshot transaction leaves the tenant version row free.
///
/// The regression for 2026-12-05: `run_once` held `record_state` across the page inserts, so a
/// concurrent `bump_tx` waited the full 30 s action timeout during a publish burst. This fixture
/// keeps the hard case: the pointer lags a publish (it names v1 while v1 and v2 are stored), so
/// the pre-fix retention DELETE inside the snapshot transaction prunes the pointed v1 and the
/// foreign key's `ON DELETE SET NULL` writes `record_state` — the lock. Post-fix the retention
/// runs in the short completion transaction, and the bump on a second connection (carrying a
/// short statement_timeout, so a lock wait fails the test) is free.
#[tokio::test]
async fn a_bump_completes_while_a_snapshot_transaction_is_open() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-lock").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    tx.commit().await.expect("commit");

    // Publish v1 and point at it, then publish v2 without moving the pointer: the lagged state.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let v1 = record::insert_snapshot_tx(&mut tx, tenant, 1, None, Utc::now(), "{}")
        .await
        .expect("snapshot v1");
    record::set_current_snapshot_tx(&mut tx, tenant, v1)
        .await
        .expect("pointer v1");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::insert_snapshot_tx(&mut tx, tenant, 2, None, Utc::now(), "{}")
        .await
        .expect("snapshot v2");
    tx.commit().await.expect("commit");

    // The worker's open snapshot transaction: v3 and a page, uncommitted.
    let mut snapshot = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let v3 = record::insert_snapshot_tx(&mut snapshot, tenant, 3, Some("sha-3"), Utc::now(), "{}")
        .await
        .expect("snapshot v3");
    record::record_page::insert_pages_tx(
        &mut snapshot,
        tenant,
        3,
        &[record::record_page::NewPage {
            path: "docs/standards/a.html".to_owned(),
            bytes: b"page".to_vec(),
        }],
    )
    .await
    .expect("pages");

    let mut bump = begin_scoped(&db.runtime, tenant).await.expect("scope");
    sqlx::query("SET LOCAL statement_timeout = '2s'")
        .execute(&mut *bump)
        .await
        .expect("timeout");
    let version = record::bump_tx(&mut bump, tenant)
        .await
        .expect("a bump must not block on the snapshot transaction");
    assert_eq!(version, 2);
    bump.commit().await.expect("commit");

    snapshot.commit().await.expect("commit the snapshot");

    // The completion transaction: prune the pointed stale v1, then point at v3.
    let mut pointer = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::prune_snapshots_tx(&mut pointer, tenant)
        .await
        .expect("prune");
    record::set_current_snapshot_tx(&mut pointer, tenant, v3)
        .await
        .expect("pointer");
    pointer.commit().await.expect("commit");
    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(state.current_snapshot_id, Some(v3));
}

/// @verify=rs-pointer-after-commit — the pointer moves only on its own commit.
#[tokio::test]
async fn a_pointer_moves_only_on_its_own_commit() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-pointer").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::bump_tx(&mut tx, tenant).await.expect("bump");
    let first = record::insert_snapshot_tx(&mut tx, tenant, 1, None, Utc::now(), "{}")
        .await
        .expect("snapshot 1");
    record::set_current_snapshot_tx(&mut tx, tenant, first)
        .await
        .expect("pointer 1");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let second = record::insert_snapshot_tx(&mut tx, tenant, 2, None, Utc::now(), "{}")
        .await
        .expect("snapshot 2");
    tx.commit().await.expect("commit");

    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(
        state.current_snapshot_id,
        Some(first),
        "the insert alone did not move the pointer"
    );

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::set_current_snapshot_tx(&mut tx, tenant, second)
        .await
        .expect("pointer 2");
    tx.commit().await.expect("commit");
    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(
        state.current_snapshot_id,
        Some(second),
        "the committed pointer moved"
    );
}

/// @verify=rs-run-once — run_once publishes the snapshot and pages, then advances the pointer.
#[tokio::test]
async fn a_run_once_publishes_then_points() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-once").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    assert_eq!(record::bump_tx(&mut tx, tenant).await.expect("bump"), 1);
    tx.commit().await.expect("commit");

    let outcome = record::run_once(&db.runtime, tenant, &|_: TenantId| {
        Ok(record::Generated {
            json: "{}".to_owned(),
            source_sha: "sha-1".to_owned(),
            generated_at: Utc::now(),
            pages: vec![record::record_page::NewPage {
                path: "docs/standards/a.html".to_owned(),
                bytes: b"page".to_vec(),
            }],
        })
    })
    .await
    .expect("run once")
    .expect("a pending refresh");

    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(
        state.current_snapshot_id, outcome.snapshot_id,
        "the pointer follows the committed snapshot"
    );
    let page =
        record::record_page::page_at_latest_snapshot(&db.runtime, tenant, "docs/standards/a.html")
            .await
            .expect("page")
            .expect("the page landed with its snapshot (#1567)");
    assert_eq!(page.version, outcome.version);
}

/// @verify=rs-pointer-monotonic — a late completion of an older version cannot rewind the pointer.
///
/// Two publishers' completion transactions interleave: B's (v3) lands first and points at v3,
/// then A's (v2, whose snapshot committed earlier) runs its prune+pointer step. Retention keeps
/// v2 as the second-newest, so v2 still exists; pre-fix `set_current_snapshot_tx` rewound
/// `current_snapshot_id` from v3 to v2. The pointer must only ever advance.
#[tokio::test]
async fn a_late_completion_cannot_rewind_the_pointer() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-rewind").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::bump_tx(&mut tx, tenant).await.expect("bump");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let v2 = record::insert_snapshot_tx(&mut tx, tenant, 2, None, Utc::now(), "{}")
        .await
        .expect("snapshot v2");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let v3 = record::insert_snapshot_tx(&mut tx, tenant, 3, None, Utc::now(), "{}")
        .await
        .expect("snapshot v3");
    tx.commit().await.expect("commit");

    // B's completion lands first: prune (v2 and v3 survive), then point at v3.
    let mut pointer = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::prune_snapshots_tx(&mut pointer, tenant)
        .await
        .expect("prune");
    record::set_current_snapshot_tx(&mut pointer, tenant, v3)
        .await
        .expect("pointer v3");
    pointer.commit().await.expect("commit");
    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(state.current_snapshot_id, Some(v3));

    // A's completion for the older v2 lands after B's: the pointer must not go backwards.
    let mut pointer = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::prune_snapshots_tx(&mut pointer, tenant)
        .await
        .expect("prune");
    record::set_current_snapshot_tx(&mut pointer, tenant, v2)
        .await
        .expect("pointer v2");
    pointer.commit().await.expect("commit");

    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(
        state.current_snapshot_id,
        Some(v3),
        "a late completion must not rewind the pointer"
    );
    let newest = record::latest_snapshot(&db.runtime, tenant)
        .await
        .expect("snapshot read")
        .expect("the newest snapshot exists");
    assert_eq!(newest.id, v3, "the route still serves the newest snapshot");
}

/// @verify=rs-pruned-pointer-ok — a completion whose snapshot retention pruned still succeeds.
///
/// A publish is durable once its snapshot and pages commit; the pointer step runs afterwards in
/// its own transaction (#1616). If two newer snapshots have superseded it, retention prunes the
/// target, and the pre-fix pointer UPDATE hit `record_state_snapshot_fk` — reporting a committed
/// publish as an error. The losing pointer step must be a successful no-op with the newer
/// pointer intact.
#[tokio::test]
async fn a_completion_whose_snapshot_was_pruned_still_succeeds() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-pruned").await;

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::bump_tx(&mut tx, tenant).await.expect("bump");
    let v1 = record::insert_snapshot_tx(&mut tx, tenant, 1, None, Utc::now(), "{}")
        .await
        .expect("snapshot v1");
    record::insert_snapshot_tx(&mut tx, tenant, 2, None, Utc::now(), "{}")
        .await
        .expect("snapshot v2");
    let v3 = record::insert_snapshot_tx(&mut tx, tenant, 3, None, Utc::now(), "{}")
        .await
        .expect("snapshot v3");
    record::insert_snapshot_tx(&mut tx, tenant, 4, None, Utc::now(), "{}")
        .await
        .expect("snapshot v4");
    tx.commit().await.expect("commit");

    // A newer completion points at v3.
    let mut pointer = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::set_current_snapshot_tx(&mut pointer, tenant, v3)
        .await
        .expect("pointer v3");
    pointer.commit().await.expect("commit");

    // The late completion for v1: retention keeps v4 and v3, so the prune removes v1's
    // snapshot; pointing at it must return success, not the foreign key's refusal.
    let mut pointer = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let pruned = record::prune_snapshots_tx(&mut pointer, tenant)
        .await
        .expect("prune");
    assert_eq!(pruned, 2, "v1 and v2 are outside the newest two");
    record::set_current_snapshot_tx(&mut pointer, tenant, v1)
        .await
        .expect("a pruned snapshot is a no-op, not an error after the publish committed");
    pointer.commit().await.expect("commit");

    let state = record::state(&db.runtime, tenant)
        .await
        .expect("state")
        .expect("the state row exists");
    assert_eq!(
        state.current_snapshot_id,
        Some(v3),
        "the newer pointer survives the lost race"
    );
}

/// The card a projection carries, by id.
fn projected_card(cards: &[Value], id: Uuid) -> &Value {
    let want = id.to_string();
    cards
        .iter()
        .find(|card| card.get("id").and_then(Value::as_str) == Some(want.as_str()))
        .expect("the card is projected into the work dataset")
}

/// One card on the fixture board.
async fn a_card(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    list: Uuid,
    card_type: Uuid,
    author: Uuid,
    name: &str,
    position: i64,
) -> Uuid {
    store::card::insert_card_tx(
        conn,
        tenant,
        &store::card::NewCard {
            list_id: list,
            card_type_id: card_type,
            name: name.to_owned(),
            description: String::new(),
            position: Decimal::new(position, 0),
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: Some(author),
            job_binding_id: None,
            feature_id: None,
            meta: serde_json::json!({}),
        },
    )
    .await
    .expect("insert the card")
    .id
}

/// @verify=tasks-projection-order @verify=tasks-projection-empty @verify=task-projection-test —
/// the snapshot projects each card's checklists.
///
/// P1.1: a card's task list and its tasks are projected in position order with their done state.
/// P1.2: a card with no task rows carries an empty list, never an invented task.
/// P4.1: this is the store-boundary test the issue's Definition of Done names; it runs against
/// the real query shape (task_list/task rows in a migrated database), never a hand-built fixture.
#[tokio::test]
async fn task_projection() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-tasks").await;
    // The cards are described by the public pack: a human member authors them.
    let author: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('Task planner') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the author");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(tenant.as_uuid())
        .bind(author)
        .execute(&db.super_pool)
        .await
        .expect("insert the author's membership");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let project = store::project::insert_project_tx(
        &mut tx,
        tenant,
        &store::project::NewProject::new("TASKS", "Tasks project"),
    )
    .await
    .expect("insert the project");
    let board = store::board::insert_board_tx(
        &mut tx,
        tenant,
        &store::board::NewBoard::new(project.id, "Tasks board"),
    )
    .await
    .expect("insert the board");
    let list = store::list::insert_list_tx(
        &mut tx,
        tenant,
        &store::list::NewList::new(board.id, "Active", Decimal::ZERO, ListKind::Active),
    )
    .await
    .expect("insert the lane");
    // A listed type, so the public pack describes the cards they are authored on.
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'development_chore', 'Chore')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("upsert the card type");
    let with_tasks = a_card(&mut tx, tenant, list.id, card_type, author, "With tasks", 0).await;
    let bare = a_card(&mut tx, tenant, list.id, card_type, author, "Bare card", 1).await;

    let checklist = insert_task_list_tx(
        &mut tx,
        tenant,
        &NewTaskList {
            card_id: with_tasks,
            name: "Checklist".to_owned(),
            position: Decimal::ZERO,
        },
    )
    .await
    .expect("insert the checklist");
    let first = insert_task_tx(
        &mut tx,
        tenant,
        &NewTask {
            task_list_id: checklist.id,
            name: "First".to_owned(),
            position: Decimal::new(1, 0),
            owner_position_id: None,
            status: "todo".to_owned(),
            blocker: None,
        },
    )
    .await
    .expect("insert the first task");
    insert_task_tx(
        &mut tx,
        tenant,
        &NewTask {
            task_list_id: checklist.id,
            name: "Second".to_owned(),
            position: Decimal::new(2, 0),
            owner_position_id: None,
            status: "todo".to_owned(),
            blocker: None,
        },
    )
    .await
    .expect("insert the second task");
    sqlx::query("UPDATE task SET done = true WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(first.id)
        .execute(&mut *tx)
        .await
        .expect("mark the first task done");
    tx.commit().await.expect("commit the fixture");

    let mut tx = begin_scoped_read_only(&db.runtime, tenant)
        .await
        .expect("scoped read-only tx");
    let data = store::snapshot::snapshot_tx(&mut tx, tenant)
        .await
        .expect("the snapshot");
    tx.rollback().await.expect("roll back the read");

    let cards = data
        .work
        .get("cards")
        .and_then(Value::as_array)
        .expect("the work dataset carries cards");
    let lists = projected_card(cards, with_tasks)
        .get("task_lists")
        .and_then(Value::as_array)
        .expect("the card carries its task lists");
    assert_eq!(lists.len(), 1, "one checklist");
    let tasks = lists[0]
        .get("tasks")
        .and_then(Value::as_array)
        .expect("the checklist carries its tasks");
    let names: Vec<&str> = tasks
        .iter()
        .filter_map(|task| task.get("name").and_then(Value::as_str))
        .collect();
    assert_eq!(names, vec!["First", "Second"], "tasks in position order");
    let done: Vec<bool> = tasks
        .iter()
        .filter_map(|task| task.get("done").and_then(Value::as_bool))
        .collect();
    assert_eq!(done, vec![true, false], "the done state travels");

    let bare_lists = projected_card(cards, bare)
        .get("task_lists")
        .and_then(Value::as_array)
        .expect("a card with no tasks still carries the key");
    assert!(
        bare_lists.is_empty(),
        "a card with no task rows carries an empty list, never an invented task"
    );
}

/// @verify=DB.LAT.1 — one set-based statement inserts a version's pages and keeps the
/// on-conflict (tenant, version, path) semantics of the previous row-per-page loop.
#[tokio::test]
async fn pages_of_one_version_are_written_set_based_with_on_conflict_semantics() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-pages-set").await;
    let pages: Vec<record::record_page::NewPage> = (0..300)
        .map(|index| record::record_page::NewPage {
            path: format!("docs/standards/page-{index:03}.html"),
            bytes: format!("<!doctype html><title>page {index}</title>").into_bytes(),
        })
        .collect();

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let inserted = record::record_page::insert_pages_tx(&mut tx, tenant, 11, &pages)
        .await
        .expect("set-based insert");
    tx.commit().await.expect("commit");
    assert_eq!(inserted, 300, "every page of the version is inserted");

    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM record_page WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    assert_eq!(stored, 300);

    // Re-running the same version changes no row and inserts nothing (ON CONFLICT DO NOTHING).
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let rewritten = record::record_page::insert_pages_tx(&mut tx, tenant, 11, &pages)
        .await
        .expect("idempotent re-run");
    tx.commit().await.expect("commit");
    assert_eq!(
        rewritten, 0,
        "an existing (tenant, version, path) row is left untouched"
    );

    // A mixed set inserts only the new path.
    let mut next = pages.clone();
    next.push(record::record_page::NewPage {
        path: "docs/standards/page-new.html".to_owned(),
        bytes: b"new".to_vec(),
    });
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mixed = record::record_page::insert_pages_tx(&mut tx, tenant, 11, &next)
        .await
        .expect("mixed insert");
    tx.commit().await.expect("commit");
    assert_eq!(mixed, 1, "only the new path inserts; conflicts are ignored");
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM record_page WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    assert_eq!(total, 301);
}

/// @verify=DB.LAT.2 — pruning a snapshot version also deletes its record_page rows, while the
/// retained newest two versions keep theirs.
#[tokio::test]
async fn prune_removes_pages_of_pruned_versions_and_keeps_retained() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db, "record-prune-pages").await;
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record::bump_tx(&mut tx, tenant).await.expect("bump");
    for version in 1..=4_i64 {
        record::insert_snapshot_tx(&mut tx, tenant, version, None, Utc::now(), "{}")
            .await
            .expect("snapshot");
        record::record_page::insert_pages_tx(
            &mut tx,
            tenant,
            version,
            &[
                record::record_page::NewPage {
                    path: format!("docs/standards/v{version}.html"),
                    bytes: format!("version {version}").into_bytes(),
                },
                record::record_page::NewPage {
                    path: "docs/standards/shared.html".to_owned(),
                    bytes: format!("shared {version}").into_bytes(),
                },
            ],
        )
        .await
        .expect("pages");
    }
    // A pre-existing historical page whose snapshot was already pruned stays untouched: this
    // unit bounds future pruning, it never bulk-deletes the existing history (#4504).
    record::record_page::insert_pages_tx(
        &mut tx,
        tenant,
        99,
        &[record::record_page::NewPage {
            path: "docs/standards/historical.html".to_owned(),
            bytes: b"historical".to_vec(),
        }],
    )
    .await
    .expect("historical page");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let pruned = record::prune_snapshots_tx(&mut tx, tenant)
        .await
        .expect("prune");
    tx.commit().await.expect("commit");
    assert_eq!(pruned, 2, "v1 and v2 are outside the newest two");

    let retained: Vec<i64> = sqlx::query_scalar(
        "SELECT DISTINCT version FROM record_page WHERE tenant_id = $1 ORDER BY version",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&db.super_pool)
    .await
    .expect("page versions");
    assert_eq!(
        retained,
        vec![3, 4, 99],
        "the retained versions keep pages and the pre-existing historical page is untouched"
    );
    let pruned_pages: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM record_page WHERE tenant_id = $1 AND version <= 2",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("count");
    assert_eq!(
        pruned_pages, 0,
        "pages of pruned versions are deleted with their snapshots"
    );
    let kept: i64 =
        sqlx::query_scalar("SELECT count(*) FROM record_page WHERE tenant_id = $1 AND version = 4")
            .bind(tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("count");
    assert_eq!(kept, 2, "the newest version keeps all its pages");
    let served = record::record_page::page_at_latest_snapshot(
        &db.runtime,
        tenant,
        "docs/standards/shared.html",
    )
    .await
    .expect("read")
    .expect("the retained newest page is readable");
    assert_eq!(served.version, 4);
    assert_eq!(served.content, b"shared 4");
}
