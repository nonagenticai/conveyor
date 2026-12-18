//! The run context manifest's `call_index` is serialized per run.
//!
//! `record_call_tx` computes `MAX(call_index) + 1` before inserting, so without a lock two
//! concurrent compiled calls in one run both read the same next index and one collides on
//! `run_context_call_index_unique` (23505, surfaced as a 500). The transaction-scoped advisory
//! lock in `record_call_tx` must make every concurrent call succeed with a distinct dense index.
//!
//! `cargo test -p conveyor-store --test context_manifest_race -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::context_manifest::{NewContextCall, get_for_run_tx, record_call_tx};
use serde_json::json;
use tokio::sync::Barrier;
use tokio::task::JoinSet;

const SHA: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn call() -> NewContextCall<'static> {
    NewContextCall {
        run_step_id: None,
        action: "agent.run",
        prompt_ref: "agent@1",
        prompt_version: "1",
        prompt_sha256: SHA,
        model_ref: Some("router/medium"),
        eligible_sources: json!([]),
        eligible_memory: json!([]),
        entries: json!([]),
        policy: json!({}),
        budget: json!({}),
        reconstructable: true,
        missing: Vec::new(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_calls_in_one_run_get_distinct_dense_call_indices() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "manifest-race").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    const RACERS: usize = 16;
    let barrier = Arc::new(Barrier::new(RACERS));
    let mut racers = JoinSet::new();
    for _ in 0..RACERS {
        let pool = db.runtime.clone();
        let barrier = Arc::clone(&barrier);
        let run_id = seeded.run;
        racers.spawn(async move {
            // Wait for all racers BEFORE taking a pooled connection: the pool's default
            // max_connections (10) is smaller than RACERS (16), so holding a connection at the
            // barrier would deadlock the pool. Waking first lets all 16 contend for the
            // transaction-scoped advisory lock inside `record_call_tx`.
            barrier.wait().await;
            let mut tx = begin_scoped(&pool, tenant)
                .await
                .expect("scope the manifest write");
            let call = call();
            let id = record_call_tx(&mut tx, tenant, run_id, &call)
                .await
                .expect("a concurrent call must not collide on the call index");
            tx.commit().await.expect("commit the manifest write");
            id
        });
    }
    let mut ids = Vec::with_capacity(RACERS);
    while let Some(joined) = racers.join_next().await {
        ids.push(joined.expect("a racer must not panic"));
    }
    let unique: std::collections::BTreeSet<_> = ids.iter().copied().collect();
    assert_eq!(
        unique.len(),
        RACERS,
        "every concurrent call records its own row"
    );

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let manifest = get_for_run_tx(&mut tx, tenant, seeded.run)
        .await
        .expect("read the manifest")
        .expect("the manifest exists");
    tx.commit().await.expect("commit read");
    let indices: Vec<i32> = manifest.calls.iter().map(|call| call.call_index).collect();
    assert_eq!(
        indices,
        (1..=i32::try_from(RACERS).expect("fits")).collect::<Vec<_>>(),
        "call indices are dense and ordered: {indices:?}"
    );
}
