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
