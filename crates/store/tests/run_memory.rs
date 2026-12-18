//! S21 step 6 — a terminal root run records its work-package memory (issue #599).
//!
//! SPEC_V2 §6.6.4 ("memory is written at handoff") and §7.6 (hot rows are the record; the digest
//! is derived). `memory.consolidate` was already enqueued on every terminal transition, but no
//! row existed for it to consolidate. This suite proves the row is written with the terminal
//! status — in the same transaction — and that only a card-scoped ROOT run writes one.
//!
//! `cargo test -p conveyor-store --test run_memory`.

#[path = "support/mod.rs"]
mod support;

use chrono::Utc;
use conveyor_domain::memory::digest;
use conveyor_domain::{RunStatus, TenantId};
use conveyor_store as store;
use conveyor_store::begin_scoped;
use uuid::Uuid;

fn tenant(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("non-nil")
}

/// The card's memory rows, read as the superuser (the positive control that bypasses RLS).
async fn rows(
    db: &support::TestDb,
    seed: &support::Seeded,
    card: Uuid,
) -> Vec<(String, String, Option<Uuid>, String)> {
    sqlx::query_as(
        "SELECT kind, source, run_id, body FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 ORDER BY created_at, id",
    )
    .bind(seed.tenant)
    .bind(card)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the card's memory rows")
}

#[tokio::test]
async fn a_succeeded_root_run_records_one_attempt() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-ok").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Running)
        .await
        .expect("queued -> running");
    let run = store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Succeeded)
        .await
        .expect("running -> succeeded");
    tx.commit().await.expect("commit");

    let written = rows(&db, &seed, seed.card).await;
    assert_eq!(written.len(), 1, "one attempt row: {written:?}");
    let (kind, source, run_id, body) = &written[0];
    assert_eq!(kind, "attempt");
    assert_eq!(source, "system");
    assert_eq!(*run_id, Some(seed.run));
    assert!(
        body.contains("succeeded"),
        "the body names the outcome: {body}"
    );
    assert!(
        body.contains(&run.id.to_string()),
        "the body names the run: {body}"
    );
}

#[tokio::test]
async fn a_rolled_back_finish_leaves_neither() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-rollback").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Running)
        .await
        .expect("queued -> running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Succeeded)
        .await
        .expect("running -> succeeded");
    // The status and the attempt row are one transaction: neither survives a rollback.
    tx.rollback().await.expect("rollback");

    let status: String = sqlx::query_scalar("SELECT status FROM run WHERE id = $1")
        .bind(seed.run)
        .fetch_one(&db.super_pool)
        .await
        .expect("the run's status");
    assert_eq!(status, "queued", "the terminal status rolled back");
    assert!(
        rows(&db, &seed, seed.card).await.is_empty(),
        "and so did the attempt row"
    );
}

#[tokio::test]
async fn a_failed_run_records_its_class() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-fail").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let failed = store::run::fail_run_tx(
        &mut tx,
        tenant(&seed),
        seed.run,
        Some("capability_not_ready"),
        Some("the release pins no prompt"),
    )
    .await
    .expect("fail the run")
    .expect("the run was live");
    tx.commit().await.expect("commit");

    let written = rows(&db, &seed, seed.card).await;
    assert_eq!(written.len(), 1, "one attempt row: {written:?}");
    let (kind, source, run_id, body) = &written[0];
    assert_eq!(kind, "attempt");
    assert_eq!(source, "system");
    assert_eq!(*run_id, Some(failed.id));
    assert!(body.contains("failed"), "{body}");
    assert!(body.contains("capability_not_ready"), "{body}");
}

#[tokio::test]
async fn a_cancelled_run_records_one_attempt() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-cancel").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Cancelled)
        .await
        .expect("queued -> cancelled");
    tx.commit().await.expect("commit");

    let written = rows(&db, &seed, seed.card).await;
    assert_eq!(
        written.len(),
        1,
        "a cancelled attempt is still an attempt: {written:?}"
    );
    assert_eq!(written[0].0, "attempt");
    assert!(written[0].3.contains("cancelled"), "{}", written[0].3);
}

#[tokio::test]
async fn a_cancel_path_records_one_attempt() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-cancel-path").await;

    // The cancel action (`approvals.decide`, an expiry, a workflow cancel) writes its own
    // status, outside `transition_run_tx`; the attempt row is still owed.
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let cancelled = store::run::cancel_run_tx(&mut tx, tenant(&seed), seed.run, "approval_expired")
        .await
        .expect("cancel the run")
        .expect("the run was live");
    tx.commit().await.expect("commit");

    let written = rows(&db, &seed, seed.card).await;
    assert_eq!(written.len(), 1, "one attempt row: {written:?}");
    let (kind, source, run_id, body) = &written[0];
    assert_eq!(kind, "attempt");
    assert_eq!(source, "system");
    assert_eq!(*run_id, Some(cancelled.id));
    assert!(body.contains("cancelled"), "{body}");
    assert!(body.contains("approval_expired"), "{body}");
}

#[tokio::test]
async fn a_reaped_run_records_one_attempt() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-reap").await;

    // The driving job died; the sweep fails the queued run with one bulk statement. The attempt
    // row (and the card's consolidation job) must commit in that same transaction.
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, status, attempts, max_attempts, last_error)
         VALUES ($1, 'run.execute', 'run:' || $2::text, 'dead', 5, 5, 'boom')",
    )
    .bind(seed.tenant)
    .bind(seed.run)
    .execute(&db.super_pool)
    .await
    .expect("a dead run.execute job");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let reaped = store::run::reap_dead_runs_tx(&mut tx, tenant(&seed))
        .await
        .expect("the reap sweep");
    tx.commit().await.expect("commit");
    assert_eq!(reaped.len(), 1, "the one run: {reaped:?}");
    assert_eq!(reaped[0].0, seed.run);

    let written = rows(&db, &seed, seed.card).await;
    assert_eq!(written.len(), 1, "one attempt row: {written:?}");
    let (kind, source, run_id, body) = &written[0];
    assert_eq!(kind, "attempt");
    assert_eq!(source, "system");
    assert_eq!(*run_id, Some(seed.run));
    assert!(body.contains("failed"), "{body}");
    assert!(body.contains("crashed"), "{body}");
}

#[tokio::test]
async fn only_root_card_runs_record_memory() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-scope").await;

    // A CHILD under the card's root: same card, parent + step. Its outcome is part of the
    // parent's attempt, so it writes no row of its own.
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title) VALUES ($1, 'coach', 'Coach') RETURNING id",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("process");
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("step");
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, parent_run_id, step_id, depth)
         VALUES ($1, $2, $3, 'queued', $4, $5, 1) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .bind(seed.project)
    .bind(seed.run)
    .bind(step)
    .fetch_one(&db.super_pool)
    .await
    .expect("a child under the card's root");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), child, RunStatus::Running)
        .await
        .expect("child queued -> running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), child, RunStatus::Succeeded)
        .await
        .expect("child running -> succeeded");
    tx.commit().await.expect("commit");
    assert!(
        rows(&db, &seed, seed.card).await.is_empty(),
        "a child run writes no row of its own"
    );
    let child_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count consolidation jobs after a child run");
    assert_eq!(
        child_jobs, 0,
        "a child run enqueues no consolidation job of its own"
    );

    // A card-less (project-scoped) run has no work package.
    let project_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'queued') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("a project-scoped run");
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), project_run, RunStatus::Running)
        .await
        .expect("project run queued -> running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), project_run, RunStatus::Succeeded)
        .await
        .expect("project run running -> succeeded");
    tx.commit().await.expect("commit");
    assert!(
        rows(&db, &seed, seed.card).await.is_empty(),
        "a card-less run has no work package"
    );
    let jobs_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count consolidation jobs after a card-less run");
    assert_eq!(
        jobs_after, 0,
        "a card-less run enqueues no consolidation job"
    );
}

/// A failed child run writes no memory row, no execution lesson and enqueues no consolidation
/// job (CONTRACT §24: a child is part of the parent's attempt). The failed ROOT run does record
/// the attempt row and lesson and enqueue its consolidation job.
#[tokio::test]
async fn a_failed_child_run_enqueues_no_consolidation_job_but_a_failed_root_does() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-failed-child-job").await;

    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title) VALUES ($1, 'coach-failed', 'Coach') RETURNING id",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("process");
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, kind)
         VALUES ($1, $2, 1, 'call') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(process)
    .fetch_one(&db.super_pool)
    .await
    .expect("step");
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, parent_run_id, step_id, depth)
         VALUES ($1, $2, $3, 'queued', $4, $5, 1) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .bind(seed.project)
    .bind(seed.run)
    .bind(step)
    .fetch_one(&db.super_pool)
    .await
    .expect("a child under the card's root");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let failed_child = store::run::fail_run_tx(
        &mut tx,
        tenant(&seed),
        child,
        Some("child_failed"),
        Some("child boom"),
    )
    .await
    .expect("fail the child")
    .expect("the child was live");
    assert_eq!(failed_child.id, child);
    tx.commit().await.expect("commit");

    let child_jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count consolidation jobs after a failed child");
    assert_eq!(
        child_jobs, 0,
        "a failed child run enqueues no consolidation job"
    );
    let child_memory: i64 =
        sqlx::query_scalar("SELECT count(*) FROM work_package_memory WHERE tenant_id = $1")
            .bind(seed.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count memory rows after a failed child");
    assert_eq!(child_memory, 0, "a failed child run writes no memory row");
    let child_lessons: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson WHERE tenant_id = $1 AND source = 'execution'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count lessons after a failed child");
    assert_eq!(
        child_lessons, 0,
        "a failed child run records no execution lesson of its own"
    );

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let failed_root = store::run::fail_run_tx(
        &mut tx,
        tenant(&seed),
        seed.run,
        Some("capability_not_ready"),
        Some("the release pins no prompt"),
    )
    .await
    .expect("fail the root")
    .expect("the root was live");
    assert_eq!(failed_root.id, seed.run);
    tx.commit().await.expect("commit");

    let jobs: Vec<(String, serde_json::Value)> = sqlx::query_as(
        "SELECT dedupe_key, payload FROM job
          WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("consolidation jobs after a failed root");
    assert_eq!(
        jobs.len(),
        1,
        "a failed root run enqueues one job: {jobs:?}"
    );
    assert_eq!(
        jobs[0].0,
        format!("memory.consolidate:{}:{}", seed.card, seed.run),
        "the job is keyed by the card and the triggering root run"
    );
    assert_eq!(jobs[0].1["run_id"], serde_json::json!(seed.run));
    let root_memory: Vec<(String, Option<Uuid>)> =
        sqlx::query_as("SELECT kind, run_id FROM work_package_memory WHERE tenant_id = $1")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("memory rows after a failed root");
    assert_eq!(root_memory.len(), 1, "one attempt row: {root_memory:?}");
    assert_eq!(root_memory[0].0, "attempt");
    assert_eq!(root_memory[0].1, Some(seed.run));
    let root_lessons: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson WHERE tenant_id = $1 AND source = 'execution'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count lessons after a failed root");
    assert_eq!(
        root_lessons, 1,
        "the failed root records one execution lesson"
    );
}

/// MEM-4 across two terminal runs: the second consolidation digests the first run's attempt row
/// too (cumulative), and its digest row supersedes the first digest.
#[tokio::test]
async fn two_runs_consolidate_cumulatively_and_supersede_the_old_digest() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-cumulative").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Running)
        .await
        .expect("queued -> running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Succeeded)
        .await
        .expect("running -> succeeded");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let first_rows =
        store::memory::active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
            .await
            .expect("first active rows");
    assert_eq!(first_rows.len(), 1);
    let first_digest = digest(seed.card, &first_rows).expect("first digest");
    let first_digest_id =
        store::memory::write_digest_tx(&mut tx, tenant(&seed), seed.card, &first_digest)
            .await
            .expect("write first digest");
    tx.commit().await.expect("commit");

    // A second root run on the same card finishes; its attempt row joins the active set.
    let second_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("second run");
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), second_run, RunStatus::Running)
        .await
        .expect("second queued -> running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), second_run, RunStatus::Succeeded)
        .await
        .expect("second running -> succeeded");
    tx.commit().await.expect("commit");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let second_rows =
        store::memory::active_for_consolidation_tx(&mut tx, tenant(&seed), seed.card, Utc::now())
            .await
            .expect("second active rows");
    assert_eq!(
        second_rows.len(),
        2,
        "the first run's already-stamped row is retained in the cumulative digest"
    );
    let second_digest = digest(seed.card, &second_rows).expect("second digest");
    assert!(
        second_digest.body.contains(&seed.run.to_string()),
        "{}",
        second_digest.body
    );
    assert!(
        second_digest.body.contains(&second_run.to_string()),
        "{}",
        second_digest.body
    );
    let second_digest_id =
        store::memory::write_digest_tx(&mut tx, tenant(&seed), seed.card, &second_digest)
            .await
            .expect("write second digest");
    tx.commit().await.expect("commit");

    let digests: Vec<(Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT id, supersedes_id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'digest'",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_all(&db.super_pool)
    .await
    .expect("digest rows");
    assert_eq!(digests.len(), 2);
    let first_row = digests
        .iter()
        .find(|row| row.0 == first_digest_id)
        .expect("the first digest row");
    let second_row = digests
        .iter()
        .find(|row| row.0 == second_digest_id)
        .expect("the second digest row");
    assert_eq!(
        first_row.1, None,
        "the first digest supersedes no earlier digest"
    );
    assert_eq!(
        second_row.1,
        Some(first_digest_id),
        "the newest digest supersedes the old digest"
    );
}

/// MEM-8: a failed ROOT run records a `proposed` execution lesson carrying the run provenance;
/// a succeeded or cancelled run records none.
#[tokio::test]
async fn a_failed_root_run_records_a_proposed_execution_lesson() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-lesson").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let failed = store::run::fail_run_tx(
        &mut tx,
        tenant(&seed),
        seed.run,
        Some("capability_not_ready"),
        Some("the release pins no prompt"),
    )
    .await
    .expect("fail the run")
    .expect("the run was live");
    assert_eq!(failed.id, seed.run);
    tx.commit().await.expect("commit");

    let lessons: Vec<(String, String, String, serde_json::Value)> = sqlx::query_as(
        "SELECT source, state, statement, meta FROM lesson
          WHERE tenant_id = $1 AND source = 'execution' ORDER BY created_at, id",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("execution lessons");
    assert_eq!(lessons.len(), 1, "one execution lesson per failed root run");
    let (source, state, statement, meta) = &lessons[0];
    assert_eq!(source, "execution");
    assert_eq!(state, "proposed", "an execution lesson is never promoted");
    assert!(statement.contains(&seed.run.to_string()), "{statement}");
    assert!(statement.contains("capability_not_ready"), "{statement}");
    assert_eq!(meta["trigger"], "failed_run");
    assert_eq!(meta["run_id"], serde_json::json!(seed.run));
    assert_eq!(meta["card_id"], serde_json::json!(seed.card));
    assert_eq!(meta["error_class"], "capability_not_ready");

    // A succeeded run records the attempt row but no failure lesson.
    let ok_db = support::TestDb::fresh().await;
    let ok_seed = support::seed_tenant(&ok_db.super_pool, "run-mem-lesson-ok").await;
    let mut tx = begin_scoped(&ok_db.runtime, tenant(&ok_seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&ok_seed), ok_seed.run, RunStatus::Running)
        .await
        .expect("running");
    store::run::transition_run_tx(&mut tx, tenant(&ok_seed), ok_seed.run, RunStatus::Succeeded)
        .await
        .expect("succeeded");
    tx.commit().await.expect("commit");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson WHERE tenant_id = $1 AND source = 'execution'",
    )
    .bind(ok_seed.tenant)
    .fetch_one(&ok_db.super_pool)
    .await
    .expect("count lessons");
    assert_eq!(count, 0, "a succeeded run teaches no failure lesson");
}

/// A failed card-less root run still records its execution lesson, but writes no
/// `work_package_memory` row and enqueues no `memory.consolidate` job.
#[tokio::test]
async fn a_failed_cardless_root_run_records_only_its_execution_lesson() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-lesson-cardless").await;
    let project_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'queued') RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("a project-scoped run");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    let failed = store::run::fail_run_tx(
        &mut tx,
        tenant(&seed),
        project_run,
        Some("capability_not_ready"),
        Some("the release pins no prompt"),
    )
    .await
    .expect("fail the card-less run")
    .expect("the run was live");
    assert_eq!(failed.id, project_run);
    tx.commit().await.expect("commit");

    let lessons: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, source, state FROM lesson
          WHERE tenant_id = $1 AND source = 'execution'",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("execution lessons");
    assert_eq!(
        lessons.len(),
        1,
        "one execution lesson for the failed card-less root run"
    );
    assert_eq!(lessons[0].1, "execution");
    assert_eq!(lessons[0].2, "proposed");

    let memory_rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM work_package_memory WHERE tenant_id = $1")
            .bind(seed.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count memory rows");
    assert_eq!(memory_rows, 0, "a card-less run has no work package memory");
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count consolidation jobs");
    assert_eq!(jobs, 0, "a card-less run enqueues no consolidation job");
}

/// MEM-7: the terminal attempt row records the run's bound capability.
#[tokio::test]
async fn the_terminal_attempt_row_carries_the_runs_bound_capability() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-capability").await;
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.run_memory', 'Run memory', 'active') RETURNING id",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("capability");
    sqlx::query("UPDATE run SET capability_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seed.tenant)
        .bind(seed.run)
        .bind(capability)
        .execute(&db.super_pool)
        .await
        .expect("bind the capability to the run");

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Running)
        .await
        .expect("running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Succeeded)
        .await
        .expect("succeeded");
    tx.commit().await.expect("commit");

    let recorded: Option<Uuid> = sqlx::query_scalar(
        "SELECT capability_id FROM work_package_memory
          WHERE tenant_id = $1 AND card_id = $2 AND kind = 'attempt'",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .fetch_one(&db.super_pool)
    .await
    .expect("attempt row");
    assert_eq!(
        recorded,
        Some(capability),
        "the attempt row records the run's resolved capability"
    );
}

/// MEM-5: the consolidation job is keyed by card + trigger run and carries the consolidation
/// identity so a retry reuses the same `source_run`; two runs make two distinct jobs.
#[tokio::test]
async fn each_terminal_run_enqueues_a_distinct_identified_consolidation_job() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-jobs").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Running)
        .await
        .expect("running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Succeeded)
        .await
        .expect("succeeded");
    tx.commit().await.expect("commit");

    let second_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seed.tenant)
    .bind(seed.card)
    .bind(seed.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("second run");
    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), second_run, RunStatus::Running)
        .await
        .expect("second running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), second_run, RunStatus::Succeeded)
        .await
        .expect("second succeeded");
    tx.commit().await.expect("commit");

    let jobs: Vec<(String, serde_json::Value, i32)> = sqlx::query_as(
        "SELECT dedupe_key, payload, max_attempts FROM job
          WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("consolidation jobs");
    assert_eq!(
        jobs.len(),
        2,
        "a second trigger is not swallowed by the first job"
    );
    // Look jobs up by trigger run rather than trusting created_at ordering across transactions.
    for run in [seed.run, second_run] {
        let (key, payload, max_attempts) = jobs
            .iter()
            .find(|job| job.1["run_id"] == serde_json::json!(run))
            .unwrap_or_else(|| panic!("no consolidation job for run {run}: {jobs:?}"));
        assert_eq!(
            key,
            &format!("memory.consolidate:{}:{run}", seed.card),
            "the job key names the card and trigger run"
        );
        assert_eq!(*max_attempts, 5, "the job retries transient failures");
        assert_eq!(payload["card_id"], serde_json::json!(seed.card));
        assert_eq!(payload["run_id"], serde_json::json!(run));
        assert_eq!(payload["trigger_id"], serde_json::json!(run));
        let consolidation = Uuid::parse_str(
            payload["consolidation_id"]
                .as_str()
                .expect("consolidation_id in the payload"),
        )
        .expect("uuid");
        let expected_run = conveyor_domain::memory::digest_source_run(consolidation);
        assert_eq!(
            payload["source_run"].as_str(),
            Some(expected_run.as_str()),
            "source_run derives from the payload's consolidation_id"
        );
    }
}

/// A cancelled root run records its attempt row and enqueues one consolidation job but
/// teaches no execution lesson.
#[tokio::test]
async fn a_cancelled_root_run_records_no_execution_lesson() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "run-mem-cancel-lesson").await;

    let mut tx = begin_scoped(&db.runtime, tenant(&seed))
        .await
        .expect("scope");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Running)
        .await
        .expect("queued -> running");
    store::run::transition_run_tx(&mut tx, tenant(&seed), seed.run, RunStatus::Cancelled)
        .await
        .expect("running -> cancelled");
    tx.commit().await.expect("commit");

    let written = rows(&db, &seed, seed.card).await;
    assert_eq!(written.len(), 1, "one attempt row: {written:?}");
    assert_eq!(written[0].0, "attempt");
    let lessons: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson WHERE tenant_id = $1 AND source = 'execution'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count execution lessons");
    assert_eq!(lessons, 0, "a cancelled run teaches no failure lesson");
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(seed.tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("count consolidation jobs");
    assert_eq!(
        jobs, 1,
        "a cancelled root run enqueues one consolidation job"
    );
}
