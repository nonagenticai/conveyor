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
    ContextAnchor, ContextManifestError, NewContextCall, get_for_anchor_tx, get_for_run_tx,
    record_anchor_call_tx, record_call_tx,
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

fn eval_call<'a>(
    case_id: Uuid,
    prompt_ref: &'a str,
    prompt_version: &'a str,
    prompt_sha256: &'a str,
) -> NewContextCall<'a> {
    NewContextCall {
        run_step_id: None,
        action: "eval.prompt_subject",
        prompt_ref,
        prompt_version,
        prompt_sha256,
        model_ref: Some("router/medium"),
        eligible_sources: json!([]),
        eligible_memory: json!([]),
        entries: json!([]),
        policy: json!({}),
        budget: json!({}),
        reconstructable: true,
        missing: Vec::new(),
        eval_case_id: Some(case_id),
        eval_rep: Some(0),
        eval_attempt: Some(1),
    }
}

/// One eval run plus one case in its version, both in `tenant`.
async fn seed_eval_run_and_case(pool: &PgPool, tenant: Uuid, slug: &str) -> (Uuid, Uuid) {
    let eval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
         VALUES ($1, $2, 'completions', 'completions.create') RETURNING id",
    )
    .bind(tenant)
    .bind(format!("manifest race eval {slug}"))
    .fetch_one(pool)
    .await
    .expect("insert eval");
    let version_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_version (tenant_id, eval_id, version, digest)
         VALUES ($1, $2, 1, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(eval_id)
    .bind(format!("race-digest-{slug}"))
    .fetch_one(pool)
    .await
    .expect("insert eval version");
    let eval_run: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_run (tenant_id, eval_id, version_id, variant)
         VALUES ($1, $2, $3, 'baseline') RETURNING id",
    )
    .bind(tenant)
    .bind(eval_id)
    .bind(version_id)
    .fetch_one(pool)
    .await
    .expect("insert eval run");
    let case_id: Uuid = sqlx::query_scalar(
        "INSERT INTO eval_case (tenant_id, version_id, ordinal, input)
         VALUES ($1, $2, 0, '{}') RETURNING id",
    )
    .bind(tenant)
    .bind(version_id)
    .fetch_one(pool)
    .await
    .expect("insert eval case");
    (eval_run, case_id)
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

    let (eval_run, case_id) =
        seed_eval_run_and_case(&db.super_pool, seeded.tenant, "anchors").await;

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
    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
    let eval = eval_call(case_id, "agent@1", "1", SHA);
    record_anchor_call_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run), &eval)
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

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn redelivered_eval_slot_returns_the_existing_call_and_inserts_no_second_row() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "eval-slot-redelivery").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let (eval_run, case_id) =
        seed_eval_run_and_case(&db.super_pool, seeded.tenant, "redelivery").await;
    let sha = "a".repeat(64);
    let call = eval_call(case_id, "prompt_audit@1", "1", &sha);

    let first = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let id = record_anchor_call_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run), &call)
            .await
            .expect("first delivery records the slot");
        tx.commit().await.expect("commit");
        id
    };
    let second = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let id = record_anchor_call_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run), &call)
            .await
            .expect("a re-delivered slot with the same prompt identity is idempotent");
        tx.commit().await.expect("commit");
        id
    };
    assert_eq!(
        second, first,
        "re-delivery returns the existing call row id"
    );

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let manifest = get_for_anchor_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run))
        .await
        .expect("read the manifest")
        .expect("the manifest exists");
    tx.commit().await.expect("commit read");
    assert_eq!(
        manifest.calls.len(),
        1,
        "re-delivery inserts no second call row"
    );
    let recorded = &manifest.calls[0];
    assert_eq!(recorded.id, first);
    assert_eq!(recorded.eval_case_id, Some(case_id));
    assert_eq!(recorded.eval_rep, Some(0));
    assert_eq!(recorded.eval_attempt, Some(1));
    assert_eq!(recorded.prompt_sha256, sha);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrent_same_eval_slot_recording_records_one_call_and_returns_it_to_every_racer() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "eval-slot-concurrent").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let (eval_run, case_id) =
        seed_eval_run_and_case(&db.super_pool, seeded.tenant, "concurrent").await;
    let sha = "b".repeat(64);

    const RACERS: usize = 8;
    let barrier = Arc::new(Barrier::new(RACERS));
    let mut racers = JoinSet::new();
    for _ in 0..RACERS {
        let pool = db.runtime.clone();
        let barrier = Arc::clone(&barrier);
        let sha = sha.clone();
        racers.spawn(async move {
            let call = eval_call(case_id, "prompt_audit@1", "1", &sha);
            barrier.wait().await;
            let mut tx = begin_scoped(&pool, tenant)
                .await
                .expect("scope the manifest write");
            let id =
                record_anchor_call_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run), &call)
                    .await
                    .expect("a concurrent same-slot delivery must be idempotent, not a 23505");
            tx.commit().await.expect("commit the manifest write");
            id
        });
    }
    let mut ids = Vec::with_capacity(RACERS);
    while let Some(joined) = racers.join_next().await {
        ids.push(joined.expect("a racer must not panic"));
    }
    let first = ids[0];
    assert!(
        ids.iter().all(|id| *id == first),
        "every racer sees the one recorded call row: {ids:?}"
    );

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let manifest = get_for_anchor_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run))
        .await
        .expect("read the manifest")
        .expect("the manifest exists");
    tx.commit().await.expect("commit read");
    assert_eq!(manifest.calls.len(), 1, "the race records exactly one call");
    assert_eq!(manifest.calls[0].id, first);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn conflicting_prompt_identity_for_a_recorded_eval_slot_is_a_typed_conflict() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "eval-slot-conflict").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let (eval_run, case_id) =
        seed_eval_run_and_case(&db.super_pool, seeded.tenant, "conflict").await;
    let sha_a = "c".repeat(64);
    let sha_b = "d".repeat(64);

    let first = {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let call = eval_call(case_id, "prompt_audit@1", "1", &sha_a);
        let id = record_anchor_call_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run), &call)
            .await
            .expect("record the slot");
        tx.commit().await.expect("commit");
        id
    };

    // A different recipe pin at the same slot is a typed conflict.
    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let call = eval_call(case_id, "copilot_system@1", "1", &sha_a);
        match record_anchor_call_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run), &call).await
        {
            Err(ContextManifestError::EvalSlotConflict {
                manifest_id,
                eval_case_id,
                eval_rep,
                eval_attempt,
                existing_prompt_ref,
                incoming_prompt_ref,
                existing_prompt_sha256,
                incoming_prompt_sha256,
                ..
            }) => {
                assert_ne!(manifest_id, Uuid::nil());
                assert_eq!(eval_case_id, case_id);
                assert_eq!(eval_rep, 0);
                assert_eq!(eval_attempt, 1);
                assert_eq!(existing_prompt_ref, "prompt_audit@1");
                assert_eq!(incoming_prompt_ref, "copilot_system@1");
                assert_eq!(existing_prompt_sha256, sha_a);
                assert_eq!(incoming_prompt_sha256, sha_a);
            }
            other => panic!("expected EvalSlotConflict for a different prompt_ref, got {other:?}"),
        }
        tx.rollback().await.expect("roll back");
    }

    // A different compiled prompt hash at the same slot is also a typed conflict.
    {
        let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope");
        let call = eval_call(case_id, "prompt_audit@1", "1", &sha_b);
        match record_anchor_call_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run), &call).await
        {
            Err(ContextManifestError::EvalSlotConflict {
                existing_prompt_sha256,
                incoming_prompt_sha256,
                ..
            }) => {
                assert_eq!(existing_prompt_sha256, sha_a);
                assert_eq!(incoming_prompt_sha256, sha_b);
            }
            other => {
                panic!("expected EvalSlotConflict for a different prompt_sha256, got {other:?}")
            }
        }
        tx.rollback().await.expect("roll back");
    }

    let mut tx = begin_scoped(&db.runtime, tenant).await.expect("scope read");
    let manifest = get_for_anchor_tx(&mut tx, tenant, ContextAnchor::EvalRun(eval_run))
        .await
        .expect("read the manifest")
        .expect("the manifest exists");
    tx.commit().await.expect("commit read");
    assert_eq!(
        manifest.calls.len(),
        1,
        "a conflict never inserts a second call"
    );
    assert_eq!(manifest.calls[0].id, first);
    assert_eq!(manifest.calls[0].prompt_ref, "prompt_audit@1");
    assert_eq!(manifest.calls[0].prompt_sha256, sha_a);
}
// @verify=PMF.2
