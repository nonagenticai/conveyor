//! #3356 P3 — payload-hash outbox idempotency and the run abandon guard.
//!
//! - MECH.3.1: an identical outbox retry dedupes onto the existing row (same id and seq, one
//!   row, one key) while a changed payload hashes to a different key and inserts a new row.
//! - MECH.3.2: a run abandoned from `running` is terminal and refuses later transitions with
//!   [`RunStoreError::RunAbandoned`] (served `409 run_abandoned`).
//!
//! `cargo test -p conveyor-store --test outbox_idempotency -- --test-threads=1`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::{RunStatus, TenantId};
use conveyor_store::begin_scoped;
use conveyor_store::outbox::{NewEvent, append};
use conveyor_store::run::{
    RunStoreError, abandon_run_tx, cancel_run_tx, fail_run_tx, get_run_tx, transition_run_tx,
};
use serde_json::json;
use uuid::Uuid;

fn tenant(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("non-nil")
}

/// @verify=MECH.3.1
#[tokio::test]
async fn payload_hash_dedupes_and_changed_payload_is_new() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "outbox-idem").await;
    let tenant = tenant(&seed);

    let aggregate_id = Uuid::now_v7();
    let scope = |payload: serde_json::Value| NewEvent {
        topic: format!("run:{aggregate_id}"),
        event_type: "run.started".to_owned(),
        aggregate_type: "run".to_owned(),
        aggregate_id,
        payload,
        correlation_id: None,
        causation_id: None,
    };

    // First write: one row, one key, one doorbell.
    let event = scope(json!({"run_id": aggregate_id, "attempt": 1}));
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let first = append(&mut tx, tenant, &event).await.expect("first append");
    tx.commit().await.expect("commit first");

    // Identical retry in a new transaction: returns the existing row, no second insert.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let retry = append(&mut tx, tenant, &event).await.expect("retry append");
    tx.commit().await.expect("commit retry");

    assert_eq!(
        retry.id, first.id,
        "the retry returns the existing row's id"
    );
    assert_eq!(retry.seq, first.seq, "the retry returns the existing seq");
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1")
        .bind(seed.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count events");
    assert_eq!(rows, 1, "an identical retry inserts no second row");

    // Changed payload: a different key and a new row.
    let changed = scope(json!({"run_id": aggregate_id, "attempt": 2}));
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let second = append(&mut tx, tenant, &changed)
        .await
        .expect("changed append");
    tx.commit().await.expect("commit changed");

    assert_ne!(second.id, first.id, "a changed payload inserts a new row");
    assert!(
        second.seq > first.seq,
        "the new row takes the next seq: {} > {}",
        second.seq,
        first.seq
    );
    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM event WHERE tenant_id = $1")
        .bind(seed.tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("count events");
    assert_eq!(rows, 2, "the changed payload is a second row");

    let keys: Vec<(Uuid, Option<String>)> =
        sqlx::query_as("SELECT id, idempotency_key FROM event WHERE tenant_id = $1 ORDER BY seq")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("read idempotency keys");
    assert_eq!(keys.len(), 2);
    let first_key = keys[0].1.clone().expect("the first row carries a key");
    let second_key = keys[1].1.clone().expect("the second row carries a key");
    assert_ne!(
        first_key, second_key,
        "a changed payload hashes to a different key"
    );
}

/// @verify=MECH.3.2
#[tokio::test]
async fn abandoned_run_refuses_later_transitions() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-abandon").await;
    let tenant = tenant(&seed);

    // The seeded run starts queued; move it to running.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let running = transition_run_tx(&mut tx, tenant, seed.run, RunStatus::Running)
        .await
        .expect("queued -> running");
    tx.commit().await.expect("commit running");
    assert_eq!(running.status, RunStatus::Running);

    // Abandon it: terminal, with finished_at stamped.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let abandoned = abandon_run_tx(&mut tx, tenant, seed.run)
        .await
        .expect("running -> abandoned");
    tx.commit().await.expect("commit abandoned");
    assert_eq!(abandoned.status, RunStatus::Abandoned);
    assert!(abandoned.status.is_terminal(), "abandoned is terminal");
    assert!(
        abandoned.finished_at.is_some(),
        "abandoning stamps finished_at"
    );

    // Every later transition is refused with run_abandoned.
    for to in RunStatus::ALL {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let refused = transition_run_tx(&mut tx, tenant, seed.run, to).await;
        tx.rollback().await.expect("roll back the refusal");
        assert!(
            matches!(refused, Err(RunStoreError::RunAbandoned)),
            "an abandoned run must refuse {to}, got {refused:?}"
        );
    }

    // The other transition writers refuse it the same way, not with a silent zero-row write.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let failed = fail_run_tx(&mut tx, tenant, seed.run, Some("late"), Some("late")).await;
    tx.rollback().await.expect("roll back fail refusal");
    assert!(
        matches!(failed, Err(RunStoreError::RunAbandoned)),
        "fail_run_tx refuses an abandoned run, got {failed:?}"
    );

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let cancelled = cancel_run_tx(&mut tx, tenant, seed.run, "late").await;
    tx.rollback().await.expect("roll back cancel refusal");
    assert!(
        matches!(cancelled, Err(RunStoreError::RunAbandoned)),
        "cancel_run_tx refuses an abandoned run, got {cancelled:?}"
    );

    // The stored row is still abandoned.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let stored = get_run_tx(&mut tx, tenant, seed.run)
        .await
        .expect("read run")
        .expect("run exists");
    tx.commit().await.expect("commit read");
    assert_eq!(stored.status, RunStatus::Abandoned);
}
