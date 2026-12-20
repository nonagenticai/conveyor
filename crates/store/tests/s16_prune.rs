#![forbid(unsafe_code)]
//! S16 retention: the ledger prunes at 90 days and an audit at 180 days after its last finding is
//! decided; an audit with an open finding is never pruned.

#[path = "support/mod.rs"]
mod support;

use chrono::Utc;
use conveyor_domain::TenantId;
use conveyor_store::annotations::get_annotation_tx;
use conveyor_store::begin_scoped;
use conveyor_store::prune::{
    INFERENCE_CALL_RETENTION_DAYS, PROMPT_AUDIT_RETENTION_DAYS, PRUNE_BATCH, RUN_RETENTION_DAYS,
    inference_call_prune, prompt_audit_prune, run_prune,
};
use conveyor_store::review::{due_reminders_tx, list_artifacts_tx, list_open_tx, request_tx};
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

/// Seed a recent terminal child run (younger than the retention window) under `parent_run_id`.
async fn seed_recent_child(
    db: &support::TestDb,
    tenant: Uuid,
    project: Uuid,
    card: Uuid,
    parent_run_id: Uuid,
    step_id: Option<Uuid>,
    workflow_step_id: Option<Uuid>,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, parent_run_id, step_id,
                          workflow_step_id, status, started_at, finished_at, created_at,
                          updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, 'succeeded',
                 now() - interval '30 minutes', now() - interval '29 minutes',
                 now() - interval '30 minutes', now() - interval '29 minutes')
         RETURNING id",
    )
    .bind(tenant)
    .bind(project)
    .bind(card)
    .bind(parent_run_id)
    .bind(step_id)
    .bind(workflow_step_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a recent terminal child")
}

/// `(parent_run_id, step_id, workflow_step_id)` of a surviving child run.
async fn run_links(db: &support::TestDb, id: Uuid) -> (Option<Uuid>, Option<Uuid>, Option<Uuid>) {
    sqlx::query_as("SELECT parent_run_id, step_id, workflow_step_id FROM run WHERE id = $1")
        .bind(id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the surviving child")
}

// @verify=memdef.3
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
    let annotation_author = Uuid::now_v7();
    let annotation_timecode_ms = 42_000i64;
    let annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation
             (tenant_id, run_id, run_step_id, author_id, body, timecode_ms)
         VALUES ($1, $2, $3, $4, 'keep this annotation', $5) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(old)
    .bind(step)
    .bind(annotation_author)
    .bind(annotation_timecode_ms)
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
    assert_eq!(item.body.as_deref(), Some("keep this annotation"));
    assert_eq!(item.author_id, Some(annotation_author));
    assert_eq!(item.timecode_ms, Some(annotation_timecode_ms));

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

    // A surviving child whose `workflow_step_id` names a step owned by a run in the batch:
    // the explicit pre-delete detach (crates/store/src/prune.rs:482-518) must clear both link
    // columns before the parent's `run_step` rows cascade, while the child itself survives.
    let pruned_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(old_ids[0])
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a step on the first old run");
    let workflow_child: Uuid = sqlx::query_scalar(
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
    .bind(old_ids[0])
    .bind(pruned_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a surviving workflow child of an old run");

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

    let (child_parent, child_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT parent_run_id, workflow_step_id FROM run WHERE id = $1")
            .bind(workflow_child)
            .fetch_one(&db.super_pool)
            .await
            .expect("read the surviving workflow child");
    assert_eq!(
        (child_parent, child_step),
        (None, None),
        "the surviving child is detached from its pruned parent and step"
    );
    let step_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run_step WHERE id = $1")
        .bind(pruned_step)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the pruned step");
    assert_eq!(step_left, 0, "the pruned run's step cascades");
}

/// Switching an old terminal parent's live child into a root (by detaching it) would collide
/// with `uq_run_live` whenever the card already has another live root. The prune skips any run
/// with a live descendant instead of aborting; runs with only terminal children still prune and
/// detach their children.
#[tokio::test]
async fn run_prune_skips_a_parent_with_a_live_descendant_and_never_violates_uq_run_live() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-run-live-child").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    // `seeded.run` is the card's live root (queued); a detached live child would be a second
    // live root on the same card and violate uq_run_live.
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title) VALUES ($1, 'prune', 'Prune') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process");
    let process_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process step");

    // An old terminal root with a LIVE child: skipped.
    let old_parent = seed_old_run(&db, &seeded, "succeeded").await;
    let live_child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, parent_run_id, step_id, status, depth)
         VALUES ($1, $2, $3, $4, $5, 'queued', 1) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(old_parent)
    .bind(process_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a live child under the old parent");

    // An old terminal root with only a TERMINAL child: still pruned, child detached. The child
    // is recent so it is not itself an eligible old root (the candidate query picks terminal
    // runs older than the retention window); it survives as a detached child.
    let old_parent_terminal_child = seed_old_run(&db, &seeded, "failed").await;
    let terminal_child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, parent_run_id, step_id, status, depth,
                          started_at, finished_at, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, 'succeeded', 1,
                 now() - interval '30 minutes', now() - interval '29 minutes',
                 now() - interval '30 minutes', now() - interval '29 minutes')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(old_parent_terminal_child)
    .bind(process_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a terminal child under another old parent");

    // A plain old terminal run: pruned too.
    let old_leaf = seed_old_run(&db, &seeded, "succeeded").await;

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, PRUNE_BATCH)
        .await
        .expect("run.prune must skip the live-descendant parent, not violate uq_run_live");
    assert_eq!(
        deleted, 2,
        "the two eligible old runs are pruned; the live-descendant parent is skipped"
    );

    let parent_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(old_parent)
        .fetch_one(&db.super_pool)
        .await
        .expect("count skipped parent");
    assert_eq!(
        parent_left, 1,
        "an old terminal parent with a live child is kept"
    );
    let (child_status, child_parent): (String, Option<Uuid>) =
        sqlx::query_as("SELECT status, parent_run_id FROM run WHERE id = $1")
            .bind(live_child)
            .fetch_one(&db.super_pool)
            .await
            .expect("read live child");
    assert_eq!(child_status, "queued");
    assert_eq!(
        child_parent,
        Some(old_parent),
        "the live child stays attached to its parent"
    );
    let root_status: String = sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
        .bind(seeded.run)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the card's live root");
    assert_eq!(
        root_status, "queued",
        "the card's existing live root is untouched"
    );

    let terminal_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(terminal_child)
        .fetch_one(&db.super_pool)
        .await
        .expect("count terminal child");
    assert_eq!(terminal_left, 1, "a terminal child survives the prune");
    let (terminal_parent, terminal_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT parent_run_id, workflow_step_id FROM run WHERE id = $1")
            .bind(terminal_child)
            .fetch_one(&db.super_pool)
            .await
            .expect("read terminal child");
    assert_eq!(
        (terminal_parent, terminal_step),
        (None, None),
        "the terminal child is detached from the pruned parent"
    );

    let leaf_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(old_leaf)
        .fetch_one(&db.super_pool)
        .await
        .expect("count old leaf");
    assert_eq!(leaf_left, 0, "the old leaf run is pruned");
}

/// A corrupt `parent_run_id` cycle (two old terminal runs naming each other as parent) must
/// terminate: `run.prune` returns Ok. A live child reachable through the cycle makes both cycle
/// nodes ineligible (the recursive CTE must see the live descendant through the cycle), so
/// nothing in the cycle is deleted and the live child keeps its parent link.
#[tokio::test]
async fn run_prune_terminates_on_a_parent_cycle() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-run-cycle").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, 'prune-cycle', 'Prune cycle') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process");
    let process_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process step");

    // Both runs start as old terminal roots, then each is made the other's child. Each carries
    // the process step its `parent_run_id` requires (`run_parent_step_check`).
    let a = seed_old_run(&db, &seeded, "succeeded").await;
    let b = seed_old_run(&db, &seeded, "failed").await;
    sqlx::query("UPDATE run SET parent_run_id = $3, step_id = $4 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(a)
        .bind(b)
        .bind(process_step)
        .execute(&db.super_pool)
        .await
        .expect("a's parent is b");
    sqlx::query("UPDATE run SET parent_run_id = $3, step_id = $4 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(b)
        .bind(a)
        .bind(process_step)
        .execute(&db.super_pool)
        .await
        .expect("b's parent is a");

    // A live child under `b` is reachable from both cycle nodes through the recursive CTE.
    // `a` is already the attempt-1 child of `b` on `process_step` (`uq_run_child_attempt`
    // keys on (tenant_id, parent_run_id, step_id, attempt)); the new live child is attempt 2.
    let live_child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, parent_run_id, step_id, status, depth,
                          attempt)
         VALUES ($1, $2, $3, $4, $5, 'queued', 1, 2) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(b)
    .bind(process_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a live child under one cycle node");

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, PRUNE_BATCH)
        .await
        .expect("run.prune must terminate on a parent cycle");
    assert_eq!(
        deleted, 0,
        "the cycle is skipped because it has a live descendant"
    );

    let ids = vec![a, b, live_child];
    let left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND id = ANY($2)")
            .bind(seeded.tenant)
            .bind(&ids)
            .fetch_one(&db.super_pool)
            .await
            .expect("count cycle runs and live child");
    assert_eq!(left, 3, "the cycle runs and the live child all survive");
    let child_parent: Option<Uuid> =
        sqlx::query_scalar("SELECT parent_run_id FROM run WHERE id = $1")
            .bind(live_child)
            .fetch_one(&db.super_pool)
            .await
            .expect("read live child parent");
    assert_eq!(
        child_parent,
        Some(b),
        "the live child keeps its parent link"
    );
}

/// A pure parent cycle (two old terminal runs naming each other as parent, no live
/// descendant) terminates, both nodes are selected, and both are pruned.
#[tokio::test]
async fn run_prune_prunes_a_pure_parent_cycle_and_terminates() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-run-pure-cycle").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");

    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, 'prune-pure-cycle', 'Prune pure cycle') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process");
    let process_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process step");

    let a = seed_old_run(&db, &seeded, "succeeded").await;
    let b = seed_old_run(&db, &seeded, "failed").await;
    sqlx::query("UPDATE run SET parent_run_id = $3, step_id = $4 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(a)
        .bind(b)
        .bind(process_step)
        .execute(&db.super_pool)
        .await
        .expect("a's parent is b");
    sqlx::query("UPDATE run SET parent_run_id = $3, step_id = $4 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant)
        .bind(b)
        .bind(a)
        .bind(process_step)
        .execute(&db.super_pool)
        .await
        .expect("b's parent is a");

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, PRUNE_BATCH)
        .await
        .expect("run.prune must terminate on a pure parent cycle");
    assert_eq!(
        deleted, 2,
        "both cycle nodes are old terminal runs and prune"
    );

    let ids = vec![a, b];
    let left: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND id = ANY($2)")
            .bind(seeded.tenant)
            .bind(&ids)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the pure cycle runs");
    assert_eq!(left, 0, "both cycle runs are deleted");
}

/// Pruning one tenant's old run detaches only that run's evidence: a live run's fresh
/// annotation and another tenant's old evidence stay attached.
#[tokio::test]
async fn run_prune_leaves_evidence_on_live_run_and_other_tenant_attached() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-run-live-evidence").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let other = support::seed_tenant(&db.super_pool, "s16-prune-run-other-evidence").await;

    let a_old = seed_old_run(&db, &seeded, "succeeded").await;
    let a_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(a_old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the old run's step");
    let a_memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'old evidence from tenant A')
         RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(seeded.card)
    .bind(a_old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the old run's memory");
    let a_decision: Uuid = sqlx::query_scalar(
        "INSERT INTO decision (tenant_id, kind, rung, actor_kind, run_id, run_step_id)
         VALUES ($1, 'run.prune.live_evidence', 'rule', 'system', $2, $3) RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(a_old)
    .bind(a_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the old run's decision");
    let a_annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body)
         VALUES ($1, $2, $3, $4, 'annotation on the old run') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(a_old)
    .bind(a_step)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the old run's annotation");

    // Fresh evidence on the tenant's live root run: it must stay attached.
    let live_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'running') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.run)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the live run's step");
    let live_annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body)
         VALUES ($1, $2, $3, $4, 'fresh annotation on the live run') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.run)
    .bind(live_step)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a fresh annotation on the live run");

    // Another tenant's old run and its evidence: untouched by tenant A's prune.
    let b_old = seed_old_run(&db, &other, "failed").await;
    let b_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'failed') RETURNING id",
    )
    .bind(other.tenant)
    .bind(b_old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant B's step");
    let b_memory: Uuid = sqlx::query_scalar(
        "INSERT INTO work_package_memory
             (tenant_id, project_id, card_id, run_id, kind, source, body)
         VALUES ($1, $2, $3, $4, 'fact', 'agent', 'old evidence from tenant B')
         RETURNING id",
    )
    .bind(other.tenant)
    .bind(other.project)
    .bind(other.card)
    .bind(b_old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant B's memory");
    let b_decision: Uuid = sqlx::query_scalar(
        "INSERT INTO decision (tenant_id, kind, rung, actor_kind, run_id, run_step_id)
         VALUES ($1, 'run.prune.other_tenant', 'rule', 'system', $2, $3) RETURNING id",
    )
    .bind(other.tenant)
    .bind(b_old)
    .bind(b_step)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant B's decision");
    let b_annotation: Uuid = sqlx::query_scalar(
        "INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body)
         VALUES ($1, $2, $3, $4, 'annotation on tenant B old run') RETURNING id",
    )
    .bind(other.tenant)
    .bind(b_old)
    .bind(b_step)
    .bind(Uuid::now_v7())
    .fetch_one(&db.super_pool)
    .await
    .expect("seed tenant B's annotation");

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, PRUNE_BATCH)
        .await
        .expect("run.prune");
    assert_eq!(deleted, 1, "only tenant A's old run is pruned");

    let a_old_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(a_old)
        .fetch_one(&db.super_pool)
        .await
        .expect("count tenant A's old run");
    assert_eq!(a_old_left, 0, "tenant A's old run is pruned");

    let a_memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(a_memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read tenant A's detached memory");
    assert_eq!(a_memory_run, None, "tenant A's old memory detaches");
    let (a_dec_run, a_dec_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM decision WHERE id = $1")
            .bind(a_decision)
            .fetch_one(&db.super_pool)
            .await
            .expect("read tenant A's detached decision");
    assert_eq!((a_dec_run, a_dec_step), (None, None));
    let (a_ann_run, a_ann_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM run_annotation WHERE id = $1")
            .bind(a_annotation)
            .fetch_one(&db.super_pool)
            .await
            .expect("read tenant A's detached annotation");
    assert_eq!((a_ann_run, a_ann_step), (None, None));

    let live_evidence: (Uuid, Uuid) = sqlx::query_as(
        "SELECT r.id, s.id
           FROM run_annotation a
           JOIN run r ON r.tenant_id = a.tenant_id AND r.id = a.run_id
           JOIN run_step s ON s.tenant_id = a.tenant_id AND s.id = a.run_step_id
          WHERE a.id = $1",
    )
    .bind(live_annotation)
    .fetch_one(&db.super_pool)
    .await
    .expect("the live annotation stays attached to the live run and step");
    assert_eq!(live_evidence, (seeded.run, live_step));

    let b_run_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run WHERE id = $1")
        .bind(b_old)
        .fetch_one(&db.super_pool)
        .await
        .expect("count tenant B's old run");
    assert_eq!(b_run_left, 1, "tenant B's old run is untouched");
    let b_memory_run: Option<Uuid> =
        sqlx::query_scalar("SELECT run_id FROM work_package_memory WHERE id = $1")
            .bind(b_memory)
            .fetch_one(&db.super_pool)
            .await
            .expect("read tenant B's memory");
    assert_eq!(
        b_memory_run,
        Some(b_old),
        "tenant B's memory stays attached to its old run"
    );
    let (b_dec_run, b_dec_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM decision WHERE id = $1")
            .bind(b_decision)
            .fetch_one(&db.super_pool)
            .await
            .expect("read tenant B's decision");
    assert_eq!((b_dec_run, b_dec_step), (Some(b_old), Some(b_step)));
    let (b_ann_run, b_ann_step): (Option<Uuid>, Option<Uuid>) =
        sqlx::query_as("SELECT run_id, run_step_id FROM run_annotation WHERE id = $1")
            .bind(b_annotation)
            .fetch_one(&db.super_pool)
            .await
            .expect("read tenant B's annotation");
    assert_eq!((b_ann_run, b_ann_step), (Some(b_old), Some(b_step)));
}

/// The surviving-child detach clears only links that name a pruned run. A link to a live run
/// survives; a workflow child whose only step link is pruned is detached from its parent too
/// because `run_parent_step_check` requires a child to name exactly one step kind.
#[tokio::test]
async fn run_prune_narrows_the_surviving_child_detach() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-run-narrow-detach").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let live_card = extra_card(&db, &seeded, "Live parent card").await;

    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title)
         VALUES ($1, 'prune-narrow', 'Prune narrow') RETURNING id",
    )
    .bind(seeded.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process");
    let process_step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed process step");

    // The old terminal run that will be pruned, and its own step.
    let old = seed_old_run(&db, &seeded, "succeeded").await;
    let old_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the pruned run's step");

    // A surviving live root run and its own step.
    let live: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, card_id, status)
         VALUES ($1, $2, $3, 'running') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(seeded.project)
    .bind(live_card)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed a live run");
    let live_step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status)
         VALUES ($1, $2, 1, 'agent.run', 'running') RETURNING id",
    )
    .bind(seeded.tenant)
    .bind(live)
    .fetch_one(&db.super_pool)
    .await
    .expect("seed the live run's step");

    // X: parent is the live run, workflow step belongs to the pruned run. The constraint forces
    // the parent link to clear too (a parented child must name exactly one step kind).
    let child_x = seed_recent_child(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.card,
        live,
        None,
        Some(old_step),
    )
    .await;
    // Y: parent is the pruned run, workflow step belongs to the live run. The live step link
    // survives.
    let child_y = seed_recent_child(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.card,
        old,
        None,
        Some(live_step),
    )
    .await;
    // Z: both links belong to the pruned run.
    let child_z = seed_recent_child(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.card,
        old,
        None,
        Some(old_step),
    )
    .await;
    // W: a process child of the pruned run keeps its unrelated `step_id`.
    let child_w = seed_recent_child(
        &db,
        seeded.tenant,
        seeded.project,
        seeded.card,
        old,
        Some(process_step),
        None,
    )
    .await;

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, PRUNE_BATCH)
        .await
        .expect("run.prune must satisfy run_parent_step_check on every detach branch");
    assert_eq!(deleted, 1, "the one old run is pruned");

    assert_eq!(
        run_links(&db, child_x).await,
        (None, None, None),
        "a workflow child whose only step link is pruned detaches from its parent too"
    );
    assert_eq!(
        run_links(&db, child_y).await,
        (None, None, Some(live_step)),
        "the parent link to the pruned run clears; the live workflow step link survives"
    );
    assert_eq!(
        run_links(&db, child_z).await,
        (None, None, None),
        "both links to the pruned run clear"
    );
    assert_eq!(
        run_links(&db, child_w).await,
        (None, Some(process_step), None),
        "a process child clears its parent link and keeps its process step"
    );

    let live_state: (String, i64) = sqlx::query_as(
        "SELECT r.status, (SELECT count(*) FROM run_step s WHERE s.run_id = r.id)
           FROM run r WHERE r.id = $1",
    )
    .bind(live)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the surviving live run");
    assert_eq!(live_state, ("running".to_owned(), 1));
    let old_step_left: i64 = sqlx::query_scalar("SELECT count(*) FROM run_step WHERE id = $1")
        .bind(old_step)
        .fetch_one(&db.super_pool)
        .await
        .expect("count the pruned run's step");
    assert_eq!(old_step_left, 0, "the pruned run's step cascades");
}

/// Pruning an old terminal run dismisses its open `review_item` rows in the same transaction.
/// `review_item.run_id` has no FK and the queue read INNER JOINs `run`, so an untouched open row
/// would silently vanish from `review.list_artifacts` while `review.list_open` and the reminder
/// pass still returned it. A live run's open item and another tenant's open item survive intact.
#[tokio::test]
async fn run_prune_dismisses_open_review_items_of_pruned_runs() {
    let db = support::TestDb::fresh().await;
    let seeded = support::seed_tenant(&db.super_pool, "s16-prune-review-items").await;
    let tenant = TenantId::from_uuid(seeded.tenant).expect("non-nil");
    let other = support::seed_tenant(&db.super_pool, "s16-prune-review-other").await;
    let other_tenant = TenantId::from_uuid(other.tenant).expect("non-nil");

    let old = seed_old_run(&db, &seeded, "succeeded").await;
    let other_old = seed_old_run(&db, &other, "succeeded").await;

    let old_item = {
        let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
        let item = request_tx(&mut tx, tenant, old, "reviewer-a")
            .await
            .expect("request review of the old run");
        tx.commit().await.expect("commit");
        item
    };
    let live_item = {
        let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
        let item = request_tx(&mut tx, tenant, seeded.run, "reviewer-a")
            .await
            .expect("request review of the live run");
        tx.commit().await.expect("commit");
        item
    };
    let other_item = {
        let mut tx = begin_scoped(&db.owner, other_tenant).await.expect("scope");
        let item = request_tx(&mut tx, other_tenant, other_old, "reviewer-b")
            .await
            .expect("request review of tenant B's old run");
        tx.commit().await.expect("commit");
        item
    };

    // Backdate the old run's item so the 24-hour reminder pass would pick it up if it stayed open.
    sqlx::query("UPDATE review_item SET created_at = now() - interval '2 days' WHERE id = $1")
        .bind(old_item.id)
        .execute(&db.super_pool)
        .await
        .expect("backdate the old review item");

    // Preconditions: before the prune the old item is open, listed in the queue and due a
    // reminder, and the review queue shows it as a run-review artefact.
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let open_before = list_open_tx(&mut tx, tenant)
        .await
        .expect("list open before prune");
    assert!(
        open_before.iter().any(|item| item.id == old_item.id),
        "the old item starts open"
    );
    let due_before = due_reminders_tx(&mut tx, Utc::now())
        .await
        .expect("due reminders before prune");
    assert!(
        due_before.iter().any(|item| item.id == old_item.id),
        "the backdated old item is due a reminder before the prune"
    );
    let artefacts_before = list_artifacts_tx(&mut tx, tenant, None, None)
        .await
        .expect("list artefacts before prune");
    tx.commit().await.expect("commit");
    assert!(
        artefacts_before
            .iter()
            .any(|a| a.kind == "run-review" && a.item_id == Some(old_item.id)),
        "the old run-review item is in the queue before the prune"
    );

    let deleted = run_prune(&db.runtime, tenant, RUN_RETENTION_DAYS, PRUNE_BATCH)
        .await
        .expect("run.prune must dismiss review items rather than fail");
    assert_eq!(deleted, 1, "only tenant A's old run is pruned");

    // (a) The pruned run's item is dismissed with reason, actor and instant satisfying
    // `review_item_dismiss`.
    let (state, reason, by, stamped, same_updated): (
        String,
        Option<String>,
        Option<String>,
        bool,
        bool,
    ) = sqlx::query_as(
        "SELECT state, dismiss_reason, dismissed_by,
                dismissed_at IS NOT NULL, updated_at = dismissed_at
           FROM review_item WHERE id = $1",
    )
    .bind(old_item.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the dismissed item");
    assert_eq!(state, "dismissed");
    assert_eq!(reason.as_deref(), Some("pruned"));
    assert_eq!(by.as_deref(), Some("run.prune"));
    assert!(stamped, "dismissed_at is stamped");
    assert!(same_updated, "updated_at is stamped with the dismissal");

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    // (b) The open queue no longer returns it; the live run's item is still open.
    let open_after = list_open_tx(&mut tx, tenant)
        .await
        .expect("list open after prune");
    assert!(
        open_after.iter().all(|item| item.id != old_item.id),
        "the dismissed item leaves list_open"
    );
    assert!(
        open_after.iter().any(|item| item.id == live_item.id),
        "the live run's open item stays in list_open"
    );
    // (c) The reminder pass no longer returns it.
    let due_after = due_reminders_tx(&mut tx, Utc::now())
        .await
        .expect("due reminders after prune");
    assert!(
        due_after.iter().all(|item| item.id != old_item.id),
        "the dismissed item is never reminded"
    );
    // (d) The cross-project queue has no run-review row for it; the live one still appears.
    let artefacts_after = list_artifacts_tx(&mut tx, tenant, None, None)
        .await
        .expect("list artefacts after prune");
    tx.commit().await.expect("commit");
    assert!(
        artefacts_after
            .iter()
            .all(|a| !(a.kind == "run-review" && a.item_id == Some(old_item.id))),
        "the pruned run's queue item is gone from list_artifacts"
    );
    assert!(
        artefacts_after
            .iter()
            .any(|a| a.kind == "run-review" && a.item_id == Some(live_item.id)),
        "the live run's review item remains in list_artifacts"
    );

    // (e) The live run's open item is untouched.
    let (live_state, live_reason, live_by, live_dismissed): (
        String,
        Option<String>,
        Option<String>,
        bool,
    ) = sqlx::query_as(
        "SELECT state, dismiss_reason, dismissed_by, dismissed_at IS NOT NULL
           FROM review_item WHERE id = $1",
    )
    .bind(live_item.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the live item");
    assert_eq!(
        (live_state.as_str(), live_reason, live_by, live_dismissed),
        ("open", None, None, false),
        "the live run's open review item is untouched"
    );

    // Another tenant's old run and its open item stay untouched.
    let (other_state, other_run_left): (String, i64) = sqlx::query_as(
        "SELECT ri.state, (SELECT count(*) FROM run r WHERE r.id = ri.run_id)
           FROM review_item ri WHERE ri.id = $1",
    )
    .bind(other_item.id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read tenant B's item");
    assert_eq!(
        (other_state.as_str(), other_run_left),
        ("open", 1),
        "another tenant's old run and its open item are untouched"
    );
}
