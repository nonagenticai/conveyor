//! The context manifest's `call_index` is serialized per anchor.
//!
//! `record_call_tx`/`record_anchor_call_tx` compute `MAX(call_index) + 1` before inserting, so
//! without a lock two concurrent compiled calls on one anchor both read the same next index and
//! one collides on `run_context_call_index_unique` (23505, surfaced as a 500). The
//! transaction-scoped advisory lock must make every concurrent call succeed with a distinct
//! dense index, for the run anchor (the unchanged wrapper) and for every non-run anchor.
//!
//! `cargo test -p conveyor-store --test context_manifest_race -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::context_manifest::{
    ContextAnchor, NewContextCall, get_for_anchor_tx, get_for_run_tx, record_anchor_call_tx,
    record_call_tx,
};
use serde_json::json;
use sqlx::PgPool;
use tokio::sync::Barrier;
use tokio::task::JoinSet;
use uuid::Uuid;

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
        eval_case_id: None,
        eval_rep: None,
        eval_attempt: None,
    }
}

async fn race(pool: PgPool, tenant: TenantId, anchor: ContextAnchor) -> Vec<Uuid> {
    const RACERS: usize = 16;
    let barrier = Arc::new(Barrier::new(RACERS));
    let mut racers = JoinSet::new();
    for _ in 0..RACERS {
        let pool = pool.clone();
        let barrier = Arc::clone(&barrier);
        racers.spawn(async move {
            // Wait for all racers BEFORE taking a pooled connection: the pool's default
            // max_connections (10) is smaller than RACERS (16), so holding a connection at the
            // barrier would deadlock the pool. Waking first lets all 16 contend for the
            // transaction-scoped advisory lock inside the recorder.
            barrier.wait().await;
            let mut tx = begin_scoped(&pool, tenant)
                .await
                .expect("scope the manifest write");
            let call = call();
            let id = record_anchor_call_tx(&mut tx, tenant, anchor, &call)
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
    ids
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_calls_in_one_run_get_distinct_dense_call_indices() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "manifest-race").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    let ids = race(db.runtime.clone(), tenant, ContextAnchor::Run(seeded.run)).await;
    let unique: std::collections::BTreeSet<_> = ids.iter().copied().collect();
    assert_eq!(
        unique.len(),
        ids.len(),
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
        (1..=i32::try_from(ids.len()).expect("fits")).collect::<Vec<_>>(),
        "call indices are dense and ordered: {indices:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_calls_on_every_non_run_anchor_get_distinct_dense_call_indices() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "manifest-anchor-race").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    let conversation: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, project_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.user)
    .bind(seeded.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert conversation");
    let turn: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation_turn (tenant_id, conversation_id, seq, role, body)
         VALUES ($1, $2, 1, 'assistant', '') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(conversation)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert conversation turn");

    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, 'anchor race eval', 'completions', 'completions.create') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version (tenant_id, eval_id, version, digest)
         VALUES ($1, $2, 1, 'race-digest') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(eval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert eval version");
    let eval_run: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_run (tenant_id, eval_id, version_id, variant)
         VALUES ($1, $2, $3, 'baseline') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(eval_id)
    .bind(version_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert eval run");

    let audit: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, scope, target_model, prompt_ref, status)
         VALUES ($1, '{}'::jsonb, 'race-model', 'prompt_audit@1', 'queued') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert prompt audit");

    for anchor in [
        ContextAnchor::ConversationTurn(turn),
        ContextAnchor::EvalRun(eval_run),
        ContextAnchor::PromptAudit(audit),
    ] {
        let ids = race(db.runtime.clone(), tenant, anchor).await;
        let unique: std::collections::BTreeSet<_> = ids.iter().copied().collect();
        assert_eq!(
            unique.len(),
            ids.len(),
            "{anchor:?}: every concurrent call records its own row"
        );
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
        let manifest = get_for_anchor_tx(&mut tx, tenant, anchor)
            .await
            .expect("read the manifest")
            .expect("the manifest exists");
        tx.commit().await.expect("commit read");
        assert_eq!(manifest.anchor, anchor);
        assert_eq!(manifest.anchor_kind(), anchor.kind());
        assert_eq!(manifest.anchor_id(), anchor.id());
        let indices: Vec<i32> = manifest.calls.iter().map(|call| call.call_index).collect();
        assert_eq!(
            indices,
            (1..=i32::try_from(ids.len()).expect("fits")).collect::<Vec<_>>(),
            "{anchor:?}: call indices are dense and ordered: {indices:?}"
        );
    }

    // One eval prompt subject call carries its slot attribution and reads it back.
    let case_id = Uuid::now_v7();
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let mut eval_call = call();
    eval_call.action = "eval.prompt_subject";
    eval_call.eval_case_id = Some(case_id);
    eval_call.eval_rep = Some(0);
    eval_call.eval_attempt = Some(1);
    record_anchor_call_tx(
        &mut tx,
        tenant,
        ContextAnchor::EvalRun(eval_run),
        &eval_call,
    )
    .await
    .expect("record the eval slot call");
    tx.commit().await.expect("commit");
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let manifest = get_for_anchor_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run))
        .await
        .expect("read the manifest")
        .expect("the manifest exists");
    tx.commit().await.expect("commit read");
    let slot = manifest
        .calls
        .iter()
        .find(|call| call.action == "eval.prompt_subject")
        .expect("the eval call");
    assert_eq!(slot.eval_case_id, Some(case_id));
    assert_eq!(slot.eval_rep, Some(0));
    assert_eq!(slot.eval_attempt, Some(1));

    // The unchanged wrapper still records against a run anchor.
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    record_call_tx(&mut tx, tenant, seeded.run, &call())
        .await
        .expect("the wrapper delegates the run anchor");
    tx.commit().await.expect("commit");
}
