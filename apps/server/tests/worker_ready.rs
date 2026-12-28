//! The worker-child readiness handshake (`common::wait_worker_ready`) — conveyor#4320.
//!
//! A test that spawns `conveyor worker` used to start its functional timeout at process spawn:
//! the child builds the whole action registry, connects and ticks once, and on a loaded gate
//! host that outlasted the 10–15 s budgets (measured 2026-12-27 on `mini1`: four gate runs
//! failed on `conveyor-server::integration` timing tests). These tests prove the handshake
//! itself: a spawned child is observed ready through the `worker_heartbeat` row its poll loop
//! writes at the top of every tick, and the wait fails loudly when no child ticks.

use crate::common;

use std::time::Duration;

/// @verify=WREADY.1 — a spawned worker child is ready once its heartbeat advances past the
/// pre-spawn mark.
#[tokio::test(flavor = "multi_thread")]
async fn a_spawned_worker_child_is_ready_when_its_heartbeat_advances() {
    let db = common::TestDb::fresh().await;
    let mark = common::worker_heartbeat_mark(&db.super_pool).await;
    assert!(
        mark.is_none(),
        "a fresh database has no worker heartbeat: {mark:?}"
    );
    let _worker = common::WorkerChild::spawn(env!("CARGO_BIN_EXE_conveyor"), &db).await;
    let after = common::worker_heartbeat_mark(&db.super_pool).await;
    assert!(
        after.is_some() && after > mark,
        "the spawned worker child wrote its heartbeat: {after:?} vs mark {mark:?}"
    );
    // A second wait with the same mark returns at once: the heartbeat is already newer.
    common::wait_worker_ready_within(&db.super_pool, mark, Duration::from_millis(100))
        .await
        .expect("an advanced heartbeat satisfies the wait");
}

/// @verify=WREADY.2 — the readiness wait fails loudly when no worker child ticks.
#[tokio::test(flavor = "multi_thread")]
async fn the_readiness_wait_fails_when_no_worker_child_ticks() {
    let db = common::TestDb::fresh().await;
    let error = common::wait_worker_ready_within(&db.super_pool, None, Duration::from_millis(300))
        .await
        .expect_err("no worker child means no heartbeat");
    assert!(
        error.contains("worker heartbeat") && error.contains("300ms"),
        "the error names the heartbeat and the bound: {error}"
    );
}
