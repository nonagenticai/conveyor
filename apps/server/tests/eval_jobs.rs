//! S19 Part B step 10 — `eval.run.tick` finalises, `eval.reap` abandons.
//!
//! ⛔ **N×R jobs finalise nothing.** No single case knows it was the last one, so without the
//! tick a run stays `running` forever after its final result lands. The tick answers that from
//! two derived counts, never from a stored counter a lost driver could leave stale.
//!
//! The reaper's key is `last_polled_at`, **never case silence** — a run whose cases are quiet is
//! a run whose cases are slow (the S17 lesson). Both are proved here by backdating one run and
//! leaving another live, in the same tenant, in the same pass.

use crate::common;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use conveyor_server::worker;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::json;
use uuid::Uuid;

use crate::fx;

fn config() -> conveyor_server::Config {
    conveyor_server::Config::from_lookup(|_| None).expect("a default config")
}

async fn run_kind(db: &common::TestDb, tenant: TenantId, kind: &str) {
    worker::run_kind(&db.runtime, &config(), None, tenant, kind, &json!({}))
        .await
        .unwrap_or_else(|error| panic!("{kind}: {error:?}"));
}

/// One `eval.case.run` job for `(case, rep)`, exactly as `eval_runs.start` writes it.
async fn enqueue_case_job(db: &common::TestDb, fixture: &fx::Fixture, case: Uuid) {
    enqueue_run_case_job(db, fixture.tenant, fixture.run_id, case).await;
}

async fn enqueue_run_case_job(db: &common::TestDb, tenant: TenantId, run: Uuid, case: Uuid) {
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let dedupe = format!("{run}:{case}:0");
    let payload = json!({"run_id": run, "case_id": case, "rep": 0});
    store::jobs::enqueue_tx(&mut tx, tenant, "eval.case.run", &dedupe, payload, None, 5)
        .await
        .expect("enqueue the case job");
    tx.commit().await.expect("commit");
}

struct RunRow {
    status: String,
    last_polled_at: Option<DateTime<Utc>>,
    finished_at: Option<DateTime<Utc>>,
}

async fn read_run(db: &common::TestDb, tenant: TenantId, run_id: Uuid) -> RunRow {
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let row: (String, Option<DateTime<Utc>>, Option<DateTime<Utc>>) = sqlx::query_as(
        "SELECT status, last_polled_at, finished_at FROM eval_run WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the run");
    tx.commit().await.expect("commit");
    RunRow {
        status: row.0,
        last_polled_at: row.1,
        finished_at: row.2,
    }
}

#[tokio::test]
async fn the_tick_heartbeats_while_work_outstanding_and_finalises_when_it_is_not() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one", "classify: two"]).await;
    for case in &fixture.cases {
        enqueue_case_job(&db, &fixture, *case).await;
    }

    // ── pass 1: two jobs outstanding, nothing measured ──
    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let first = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(
        first.status, "queued",
        "a run with outstanding jobs is not finalised"
    );
    assert!(
        first.last_polled_at.is_some(),
        "⛔ the heartbeat is the tick's job: without it the reaper would abandon a live run"
    );
    assert!(first.finished_at.is_none());

    // ── the cases run, and their jobs complete ──
    for case in &fixture.cases {
        conveyor_server::eval_runner::run_case(
            &db.runtime,
            "conveyor",
            fixture.tenant,
            fixture.run_id,
            *case,
            0,
        )
        .await
        .expect("the driver ran the case");
    }
    loop {
        let Some(job) = store::jobs::claim(&db.runtime, fixture.tenant, 60)
            .await
            .expect("claim a job")
        else {
            break;
        };
        store::jobs::finish_succeeded(
            &db.runtime,
            fixture.tenant,
            job.id,
            job.lease_token.expect("a claimed job holds a lease token"),
        )
        .await
        .expect("finish the job");
    }
    assert_eq!(fx::results(&db, &fixture).await.len(), 2);

    // ── pass 2: nothing outstanding, every slot filled ──
    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let done = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(done.status, "complete", "the tick is what finalises a run");
    assert!(
        done.finished_at.is_some(),
        "a complete run records when it finished"
    );
}

#[tokio::test]
async fn a_run_whose_slots_exhausted_their_attempts_finalises_partial() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one", "classify: two"]).await;
    for case in &fixture.cases {
        enqueue_case_job(&db, &fixture, *case).await;
    }

    // One case lands.
    conveyor_server::eval_runner::run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect("the driver ran the first case");

    // Both jobs leave the outstanding set: one succeeded, one died permanently.
    let mut finished_one = false;
    loop {
        let Some(job) = store::jobs::claim(&db.runtime, fixture.tenant, 60)
            .await
            .expect("claim a job")
        else {
            break;
        };
        let token = job.lease_token.expect("a claimed job holds a lease token");
        if !finished_one {
            finished_one = true;
            store::jobs::finish_succeeded(&db.runtime, fixture.tenant, job.id, token)
                .await
                .expect("finish the job");
        } else {
            // `retry_after` zero with the attempt count already at its ceiling is the dead path.
            store::jobs::fail(
                &db.runtime,
                fixture.tenant,
                job.id,
                token,
                "the subject refused this case five times",
                std::time::Duration::ZERO,
            )
            .await
            .expect("fail the job");
        }
    }

    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let run = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(
        run.status, "partial",
        "the work is over and a slot is empty: `partial` says exactly that, and the attempt \
         errors stay readable"
    );
    assert_ne!(run.status, "complete", "a missing slot is never a pass");
    assert_ne!(run.status, "void", "something WAS measured");
}

#[tokio::test]
async fn the_reaper_abandons_the_unpolled_run_and_leaves_the_live_one_alone() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one"]).await;

    // A second run on the same instrument, so both are in flight for the same tenant and the
    // same pass: the only difference between them is when they were last polled.
    let environment = json!({});
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let stale_run = store::eval::insert_run_tx(
        &mut tx,
        fixture.tenant,
        &store::eval::NewRun {
            eval_id: fixture.eval_id,
            version_id: fixture.version_id,
            variant: "v1",
            round: 0,
            mode: "full",
            reps: 1,
            case_count: 1,
            environment: &environment,
            cost_ceiling_cents: None,
        },
    )
    .await
    .expect("insert the second run")
    .id;
    sqlx::query(
        "UPDATE eval_run SET last_polled_at = now() - interval '10 minutes'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(stale_run)
    .execute(&mut *tx)
    .await
    .expect("backdate the abandoned run");
    // The live one was polled recently; it must survive the same pass.
    sqlx::query("UPDATE eval_run SET last_polled_at = now() WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(fixture.run_id)
        .execute(&mut *tx)
        .await
        .expect("refresh the live run");
    tx.commit().await.expect("commit");
    fail_polls_of(&db, stale_run).await;

    run_kind(&db, fixture.tenant, "eval.reap").await;

    let abandoned = read_run(&db, fixture.tenant, stale_run).await;
    assert_eq!(
        abandoned.status, "void",
        "ten minutes without a poll, and it cannot be polled now: the run is abandoned"
    );
    let live = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(
        live.status, "queued",
        "⛔ the reaper keys on `last_polled_at`, never on case silence: a run its own cases have \
         not touched yet is still running"
    );
}

/// A finished run that is started again runs until the next tick. A reaper pass that comes first
/// must leave it, and its result, alone.
// @verify=T11-RQ09.14
#[tokio::test]
async fn the_reaper_leaves_a_resumed_complete_run_and_its_result() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one"]).await;
    conveyor_server::eval_runner::run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect("the driver ran the case");
    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let done = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(done.status, "complete");

    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    sqlx::query(
        "UPDATE eval_run SET last_polled_at = now() - interval '1 hour',
                             created_at = now() - interval '1 hour'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .execute(&mut *tx)
    .await
    .expect("finish the run an hour ago");
    // What `eval_runs.start` does with a used label.
    store::eval::transition_run_tx(
        &mut tx,
        fixture.tenant,
        fixture.run_id,
        conveyor_domain::eval::RunStatus::Running,
    )
    .await
    .expect("resume the run");
    tx.commit().await.expect("commit");

    run_kind(&db, fixture.tenant, "eval.reap").await;
    let resumed = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(resumed.status, "running", "the reaper left the resumed run");
    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let done = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(done.status, "complete", "the tick finished it again");
    assert_eq!(fx::results(&db, &fixture).await.len(), 1);
}

/// A queued run of one case on the fixture's instrument.
async fn insert_later_run(db: &common::TestDb, fixture: &fx::Fixture, variant: &str) -> Uuid {
    let environment = json!({});
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let run = store::eval::insert_run_tx(
        &mut tx,
        fixture.tenant,
        &store::eval::NewRun {
            eval_id: fixture.eval_id,
            version_id: fixture.version_id,
            variant,
            round: 0,
            mode: "full",
            reps: 1,
            case_count: 1,
            environment: &environment,
            cost_ceiling_cents: None,
        },
    )
    .await
    .expect("insert the later run")
    .id;
    tx.commit().await.expect("commit");
    run
}

async fn run_case(db: &common::TestDb, tenant: TenantId, run: Uuid, case: Uuid) {
    conveyor_server::eval_runner::run_case(&db.runtime, "conveyor", tenant, run, case, 0)
        .await
        .expect("the driver ran the case");
}

/// The fixture's two-case run, `partial` with one result: its other case has no job left.
async fn partial_run(db: &common::TestDb) -> fx::Fixture {
    let _ = fx::stub_base();
    let fixture = fx::fixture(db, &["classify: one", "classify: two"]).await;
    run_case(db, fixture.tenant, fixture.run_id, fixture.cases[0]).await;
    run_kind(db, fixture.tenant, "eval.run.tick").await;
    let run = read_run(db, fixture.tenant, fixture.run_id).await;
    assert_eq!(run.status, "partial");
    fixture
}

/// The tenant's runs were last polled six minutes ago.
async fn backdate_runs(db: &common::TestDb, tenant: TenantId) {
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    sqlx::query(
        "UPDATE eval_run SET last_polled_at = now() - interval '6 minutes',
                             created_at = created_at - interval '6 minutes'
          WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("backdate the runs");
    tx.commit().await.expect("commit");
}

/// A `partial` run that nothing can advance stays as it is, and a later run of the same tenant
/// is still finalised.
// @verify=T11-RQ09.17
#[tokio::test]
async fn a_partial_run_does_not_stop_the_tick_for_a_later_run() {
    let db = common::TestDb::fresh().await;
    let fixture = partial_run(&db).await;
    let later = insert_later_run(&db, &fixture, "v1").await;
    run_case(&db, fixture.tenant, later, fixture.cases[0]).await;

    let ticked = worker::run_kind(
        &db.runtime,
        &config(),
        None,
        fixture.tenant,
        "eval.run.tick",
        &json!({}),
    )
    .await;

    let done = read_run(&db, fixture.tenant, later).await;
    assert_eq!(
        done.status, "complete",
        "the later run is finalised; the tick said {ticked:?}"
    );
    ticked.expect("a partial run is not an error");
    let partial = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(partial.status, "partial");
}

/// A later run that still has work keeps its heartbeat behind a `partial` run, so the reaper
/// leaves it alone.
// @verify=T11-RQ09.18
#[tokio::test]
async fn a_healthy_run_behind_a_partial_run_is_polled_and_not_reaped() {
    let db = common::TestDb::fresh().await;
    let fixture = partial_run(&db).await;
    let later = insert_later_run(&db, &fixture, "v1").await;
    enqueue_run_case_job(&db, fixture.tenant, later, fixture.cases[0]).await;
    backdate_runs(&db, fixture.tenant).await;

    let ticked = worker::run_kind(
        &db.runtime,
        &config(),
        None,
        fixture.tenant,
        "eval.run.tick",
        &json!({}),
    )
    .await;
    run_kind(&db, fixture.tenant, "eval.reap").await;

    let healthy = read_run(&db, fixture.tenant, later).await;
    assert_eq!(
        healthy.status, "queued",
        "a run with a waiting job is not abandoned; the tick said {ticked:?}"
    );
    ticked.expect("a partial run is not an error");
}

/// The reaper never voids a `partial` run: its work is over and its results are kept. When the
/// missing result lands after all, the tick completes the run.
// @verify=T11-RQ09.19
#[tokio::test]
async fn the_reaper_leaves_a_partial_run_and_a_late_result_completes_it() {
    let db = common::TestDb::fresh().await;
    let fixture = partial_run(&db).await;
    backdate_runs(&db, fixture.tenant).await;

    run_kind(&db, fixture.tenant, "eval.reap").await;
    let kept = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(kept.status, "partial", "the reaper left the finished run");
    assert_eq!(fx::results(&db, &fixture).await.len(), 1);

    run_case(&db, fixture.tenant, fixture.run_id, fixture.cases[1]).await;
    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let done = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(done.status, "complete", "every slot is filled now");
}

/// A run that cannot be written fails the job, but only after the tenant's other runs were
/// handled.
// @verify=T11-RQ09.20
#[tokio::test]
async fn one_runs_error_is_reported_and_does_not_block_the_others() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one"]).await;
    run_case(&db, fixture.tenant, fixture.run_id, fixture.cases[0]).await;
    let later = insert_later_run(&db, &fixture, "v1").await;
    run_case(&db, fixture.tenant, later, fixture.cases[0]).await;
    common::install_raising_trigger(
        &db.owner,
        "eval_run_injected_failure",
        "eval_run",
        "UPDATE",
        Some(&format!("NEW.id = '{}'", fixture.run_id)),
        "injected run failure",
    )
    .await;

    let ticked = worker::run_kind(
        &db.runtime,
        &config(),
        None,
        fixture.tenant,
        "eval.run.tick",
        &json!({}),
    )
    .await;

    let done = read_run(&db, fixture.tenant, later).await;
    assert_eq!(done.status, "complete", "the later run is finalised");
    let error = ticked.expect_err("the failing run is reported");
    assert!(
        error.message.contains("injected run failure"),
        "{}",
        error.message
    );
    let blocked = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(blocked.status, "queued", "the failing run was rolled back");
}

/// The worker cannot poll or finalise `run`; voiding it is still possible.
async fn fail_polls_of(db: &common::TestDb, run: Uuid) {
    common::install_raising_trigger(
        &db.owner,
        "eval_run_injected_poll_failure",
        "eval_run",
        "UPDATE",
        Some(&format!(
            "NEW.id = '{run}' AND NEW.status <> 'void' AND current_user = 'conveyor_runtime'"
        )),
        "injected poll failure",
    )
    .await;
}

/// After a worker outage every run is stale, and the reaper can run before the tick. It leaves
/// the runs that can go on.
// @verify=T11-RQ09.23
#[tokio::test]
async fn the_reaper_leaves_healthy_runs_when_it_runs_first_after_an_outage() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one"]).await;
    enqueue_case_job(&db, &fixture, fixture.cases[0]).await;
    let finished = insert_later_run(&db, &fixture, "v1").await;
    run_case(&db, fixture.tenant, finished, fixture.cases[0]).await;
    backdate_runs(&db, fixture.tenant).await;

    run_kind(&db, fixture.tenant, "eval.reap").await;
    let waiting = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(waiting.status, "queued", "its job is still waiting");

    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let finished = read_run(&db, fixture.tenant, finished).await;
    assert_eq!(finished.status, "complete", "its result is kept");
    let waiting = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(waiting.status, "queued");
}

/// A run whose case job was lost has no work left. The reaper that meets it first ends it as
/// `partial` and does not void it: its results are kept and the missing case can still be run.
// @verify=T11-RQ09.31
#[tokio::test]
async fn the_reaper_ends_a_run_whose_case_job_was_lost_as_partial() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one", "classify: two"]).await;
    let half_done = fixture.run_id;
    run_case(&db, fixture.tenant, half_done, fixture.cases[0]).await;
    let untouched = insert_later_run(&db, &fixture, "v1").await;
    backdate_runs(&db, fixture.tenant).await;

    run_kind(&db, fixture.tenant, "eval.reap").await;
    for run in [half_done, untouched] {
        let ended = read_run(&db, fixture.tenant, run).await;
        assert_eq!(ended.status, "partial", "nothing is left to wait for");
    }

    run_case(&db, fixture.tenant, half_done, fixture.cases[1]).await;
    run_kind(&db, fixture.tenant, "eval.run.tick").await;
    let done = read_run(&db, fixture.tenant, half_done).await;
    assert_eq!(done.status, "complete", "the first result was kept");
}

/// A heartbeat that commits after the reaper selected the run wins, also when the reaper's own
/// poll fails.
// @verify=T11-RQ09.24
#[tokio::test]
async fn a_heartbeat_after_the_reapers_selection_keeps_the_run() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one"]).await;
    enqueue_case_job(&db, &fixture, fixture.cases[0]).await;
    backdate_runs(&db, fixture.tenant).await;
    fail_polls_of(&db, fixture.run_id).await;

    let mut heartbeat = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    assert!(
        store::eval::touch_polled_tx(&mut heartbeat, fixture.tenant, fixture.run_id, Utc::now())
            .await
            .expect("the heartbeat")
    );
    let reaper = tokio::spawn({
        let (pool, tenant) = (db.runtime.clone(), fixture.tenant);
        async move { conveyor_server::eval_worker::reap(&pool, tenant).await }
    });
    let mut reaper_waits = false;
    for _ in 0..200 {
        reaper_waits = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                             WHERE datname = current_database() AND wait_event_type = 'Lock')",
        )
        .fetch_one(&db.super_pool)
        .await
        .expect("read the lock waits");
        if reaper_waits {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(reaper_waits, "the reaper selected the run and waits for it");
    heartbeat.commit().await.expect("commit the heartbeat");
    reaper.await.expect("the reaper ran").expect("reap");

    let run = read_run(&db, fixture.tenant, fixture.run_id).await;
    assert_eq!(run.status, "queued", "the heartbeat came in time");
}
