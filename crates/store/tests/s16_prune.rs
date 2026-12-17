#![forbid(unsafe_code)]
//! S16 retention: the ledger prunes at 90 days and an audit at 180 days after its last finding is
//! decided; an audit with an open finding is never pruned.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::annotations::get_annotation_tx;
use conveyor_store::begin_scoped;
use conveyor_store::prune::{
    INFERENCE_CALL_RETENTION_DAYS, PROMPT_AUDIT_RETENTION_DAYS, PRUNE_BATCH, RUN_RETENTION_DAYS,
    inference_call_prune, prompt_audit_prune, run_prune,
};
use conveyor_store::review::list_artifacts_tx;
use uuid::Uuid;

async fn tenant(db: &support::TestDb, slug: &str) -> TenantId {
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $1) RETURNING id")
            .bind(slug)
            .fetch_one(&db.super_pool)
            .await
            .expect("seed tenant");
    TenantId::from_uuid(id).expect("non-nil")
}

#[tokio::test]
async fn the_ledger_prunes_at_ninety_days() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db, "s16-prune-calls").await;
    sqlx::query(
        "INSERT INTO inference_call (tenant_id, caller_kind, model, created_at)
         VALUES ($1, 'other', 'm', now() - interval '100 days'),
                ($1, 'other', 'm', now())",
    )
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("seed calls");

    let deleted = inference_call_prune(
        &db.runtime,
        tenant,
        INFERENCE_CALL_RETENTION_DAYS,
        PRUNE_BATCH,
    )
    .await
    .expect("prune");
    assert_eq!(deleted, 1);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call")
        .fetch_one(&db.super_pool)
        .await
        .expect("count");
    assert_eq!(left, 1, "the recent call survives");
}

#[tokio::test]
async fn an_audit_prunes_only_after_its_last_finding_is_decided() {
    let db = support::TestDb::fresh().await;
    let tenant = tenant(&db, "s16-prune-audits").await;
    let decider = Uuid::now_v7();
    let decided: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, target_model, prompt_ref, status, updated_at)
         VALUES ($1, 'm', 'prompt_audit@1', 'succeeded', now() - interval '200 days')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed decided audit");
    sqlx::query(
        "INSERT INTO prompt_audit_finding
             (tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence, action,
              status, decided_by, decided_at)
         VALUES ($1, $2, 'process_step:x', 'TEXT', '1a', 'why', 'high', 'flag', 'accepted', $3,
                 now() - interval '200 days')",
    )
    .bind(tenant.as_uuid())
    .bind(decided)
    .bind(decider)
    .execute(&db.super_pool)
    .await
    .expect("seed decided finding");

    let open: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt_audit (tenant_id, target_model, prompt_ref, status, updated_at)
         VALUES ($1, 'm', 'prompt_audit@1', 'succeeded', now() - interval '200 days')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed open audit");
    sqlx::query(
        "INSERT INTO prompt_audit_finding
             (tenant_id, audit_id, location, evidence, pattern, why_obsolete, confidence, action)
         VALUES ($1, $2, 'process_step:y', 'TEXT', '1a', 'why', 'low', 'flag')",
    )
    .bind(tenant.as_uuid())
    .bind(open)
    .execute(&db.super_pool)
    .await
    .expect("seed open finding");

    let deleted = prompt_audit_prune(
        &db.runtime,
        tenant,
        PROMPT_AUDIT_RETENTION_DAYS,
        PRUNE_BATCH,
    )
    .await
    .expect("prune");
    assert_eq!(deleted, 1, "only the fully-decided old audit is pruned");
    let audits: i64 = sqlx::query_scalar("SELECT count(*) FROM prompt_audit")
        .fetch_one(&db.super_pool)
        .await
        .expect("count audits");
    let findings: i64 = sqlx::query_scalar("SELECT count(*) FROM prompt_audit_finding")
        .fetch_one(&db.super_pool)
        .await
        .expect("count findings");
    assert_eq!(audits, 1, "the audit with an open finding stays");
    assert_eq!(findings, 1, "the pruned audit's finding went with it");
}

/// Seed a card beside the fixture's first card, reusing its board/list/type.
async fn extra_card(db: &support::TestDb, seeded: &support::Seeded, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position,
                           created_by)
         VALUES ($1, $2, $3, $4, $5, 1025, $6) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.board)
    .bind(seeded.list)
    .bind(seeded.card_type)
    .bind(name)
    .bind(seeded.user)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a second card")
}

async fn seed_old_run(
    db: &support::TestDb,
    seeded: &support::Seeded,
    status: &'static str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, status, started_at, finished_at,
                          created_at, updated_at)
         VALUES ($1, $2, $3, $4,
                 now() - interval '181 days', now() - interval '181 days',
                 now() - interval '181 days', now() - interval '181 days')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(status)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed an old terminal run")
}

#[tokio::test]
async fn run_prune_detaches_children_and_evidence_of_an_old_run() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-run-fk").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let coach_card = extra_card(&db, &seeded, "Coach card").await;

    let old = seed_old_run(&db, &seeded, "succeeded").await;
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a run step");
    let memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'a fact from the pruned run')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed work_package_memory");
    let decision: Uuid = sqlx::query_scalar(
        "INSERT INTO decision (tenant_id, kind, rung, actor_kind, run_id, run_step_id)
         VALUES ($1, 'run.prune.test', 'rule', 'system', $2, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(old)
    .bind(step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a decision");
    let annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body)
         VALUES ($1, $2, $3, $4, 'keep this annotation') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(old)
    .bind(step)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a run annotation");
    let interruption: Uuid = sqlx::query_scalar(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, signature,
              window_ends_at)
         VALUES ($1, $2, $3, $4, 'sig-s16-run-prune', now() + interval '1 day') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(coach_card)
    .bind(seeded.card)
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a coach interruption");
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, parent_run_id, workflow_step_id,
                          status, started_at, finished_at, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, 'succeeded',
                 now() - interval '30 minutes', now() - interval '29 minutes',
                 now() - interval '30 minutes', now() - interval '29 minutes')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(old)
    .bind(step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a surviving child run");

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, PRUNE_BATCH)
        .await
        .expect("run.prune must not fail on the NO ACTION FKs");
    assert_eq!(deleted, 1, "the old terminal run is pruned");

    let run_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(old)
        .fetch_one(&db.super_pool)
        .await
        .expect("count run");
    assert_eq!(run_left, 0);
    let step_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run_step WHERE id = $1")
        .bind(step)
        .fetch_one(&db.super_pool)
        .await
        .expect("count step");
    assert_eq!(step_left, 0, "run_step cascades with its run");

    let memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read work_package_memory");
    assert!(
        memory_run.is_none(),
        "memory survives with its run link detached"
    );

    let (dec_run, dec_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM decision WHERE id = $1")
            .bind(decision)
            .fetch_one(&db.super_pool)
            .await
            .expect("read decision");
    assert_eq!((dec_run, dec_step), (None, None));

    let (ann_run, ann_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM run_annotation WHERE id = $1")
            .bind(annotation)
            .fetch_one(&db.super_pool)
            .await
            .expect("read run_annotation");
    assert_eq!((ann_run, ann_step), (None, None));

    // A detached annotation still decodes through the store (both run links are Option) with its
    // body intact, and remains visible in the cross-project review queue.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let detached = get_annotation_tx(&mut tx, tenant, annotation)
        .await
        .expect("a detached annotation decodes")
        .expect("the annotation survives the prune");
    assert_eq!(detached.run_id, None);
    assert_eq!(detached.run_step_id, None);
    assert_eq!(detached.body, "keep this annotation");
    let artefacts = list_artifacts_tx(&mut tx, tenant, None, None)
        .await
        .expect("the review queue reads");
    tx.commit().await.expect("commit");
    let item = artefacts
        .iter()
        .find(|item| item.kind == "annotation" && item.item_id == Some(annotation))
        .unwrap_or_else(|| panic!("the detached annotation is still reviewable: {artefacts:?}"));
    assert_eq!(item.project_id, None);
    assert_eq!(item.run_id, None);
    assert_eq!(item.stage_id, None);
    assert_eq!(item.title, "Detached annotation");

    let (failed_run, trigger_kind): (Option<Uuid>, String) =
        sqlx::query_as("SELECT failed_run_id, trigger_kind FROM coach_interruption WHERE id = $1")
            .bind(interruption)
            .fetch_one(&db.super_pool)
            .await
            .expect("read coach_interruption");
    assert!(failed_run.is_none());
    assert_eq!(trigger_kind, "failed_run");

    let (child_parent, child_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT parent_run_id, workflow_step_id FROM run WHERE id = $1")
            .bind(child)
            .fetch_one(&db.super_pool)
            .await
            .expect("read child run");
    assert_eq!(
        (child_parent, child_step),
        (None, None),
        "the surviving child is detached with both columns cleared"
    );
}

#[tokio::test]
async fn run_prune_batches_and_skips_a_pending_gate_with_its_evidence() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-run-batch").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    // A second tenant's old run must never be touched by A's prune.
    let other = support::seed_tenant(&db.super_pool, "s16-prune-run-other").await;
    let other_old = seed_old_run(&db, &other, "succeeded").await;

    let mut old_ids = Vec::new();
    for _ in 0..3 {
        let id = seed_old_run(&db, &seeded, "succeeded").await;
        sqlx::query(
            "INSERT INTO work_package_memory
                 (tenant_id, project_id, card_id, run_id, kind, source, body)
             VALUES ($1, $2, $3, $4, 'fact', 'agent', 'memory from a batched run')",
        )
        .bind(seeded.tenant)
        .bind(seeded.project)
        .bind(seeded.card)
        .bind(id)
        .execute(&db.super_pool)
        .await
        .expect("seed work_package_memory");
        old_ids.push(id);
    }

    let pending_run = seed_old_run(&db, &seeded, "failed").await;
    sqlx::query(
        "INSERT INTO approval (tenant_id, run_id, gate, kind, status)
         VALUES ($1, $2, 'review', 'single', 'pending')",
    )
    .bind(seeded.tenant)
    .bind(pending_run)
    .execute(&db.super_pool)
    .await
    .expect("seed a pending approval");
    let pending_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'failed') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(pending_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's step");
    let pending_memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'memory of the gated run')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(pending_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's memory");
    let pending_decision: Uuid = sqlx::query_scalar(
        "INSERT INTO decision (tenant_id, kind, rung, actor_kind, run_id, run_step_id)
         VALUES ($1, 'run.prune.pending', 'rule', 'system', $2, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(pending_run)
    .bind(pending_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's decision");
    let pending_annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body)
         VALUES ($1, $2, $3, $4, 'annotation on the gated run') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(pending_run)
    .bind(pending_step)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's annotation");
    let pending_interruption: Uuid = sqlx::query_scalar(
        "INSERT INTO coach_interruption
             (tenant_id, coach_card_id, interrupted_card_id, failed_run_id, signature,
              window_ends_at)
         VALUES ($1, $2, $3, $4, 'sig-s16-run-pending', now() + interval '1 day')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.card)
    .bind(seeded.card)
    .bind(pending_run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pending run's interruption");

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, 1)
        .await
        .expect("run.prune one run per batch");
    assert_eq!(deleted, 3, "the three old runs are deleted across batches");

    for id in &old_ids {
        let left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
            .bind(id)
            .fetch_one(&db.super_pool)
            .await
            .expect("count run");
        assert_eq!(left, 0, "every old run is deleted");
    }
    let pending_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(pending_run)
        .fetch_one(&db.super_pool)
        .await
        .expect("count pending run");
    assert_eq!(pending_left, 1, "the run with a pending gate is skipped");
    let step_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run_step WHERE id = $1")
        .bind(pending_step)
        .fetch_one(&db.super_pool)
        .await
        .expect("count pending step");
    assert_eq!(step_left, 1);
    let memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(pending_memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated memory");
    assert_eq!(memory_run, Some(pending_run));
    let (dec_run, dec_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM decision WHERE id = $1")
            .bind(pending_decision)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated decision");
    assert_eq!((dec_run, dec_step), (Some(pending_run), Some(pending_step)));
    let (ann_run, ann_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM run_annotation WHERE id = $1")
            .bind(pending_annotation)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated annotation");
    assert_eq!((ann_run, ann_step), (Some(pending_run), Some(pending_step)));
    let failed_run: Option<Uuid> =
        sqlx::query_scalar("SELECT failed_run_id FROM coach_interruption WHERE id = $1")
            .bind(pending_interruption)
            .fetch_one(&db.super_pool)
            .await
            .expect("read gated interruption");
    assert_eq!(failed_run, Some(pending_run));
    let other_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(other_old)
        .fetch_one(&db.super_pool)
        .await
        .expect("count other tenant's run");
    assert_eq!(other_left, 1, "another tenant's old run is untouched");
}
