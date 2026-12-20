//! Schedule seeding, cron materialisation and the one-job-under-concurrency property.
//!
//! `cargo test -p conveyor-store --test schedule -- --nocapture`.

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;

use chrono::{DateTime, TimeZone, Utc};
use conveyor_domain::TenantId;
use conveyor_store::actions::{ScheduleRowOut, ScheduleUpsert, schedule_upsert, schedules_list};
use conveyor_store::schedule::{
    self, CATCH_UP_CAP, CATCH_UP_CATCH_UP, CATCH_UP_SKIP_BACKLOG, DEFAULT_SCHEDULES,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0)
        .single()
        .expect("a valid UTC instant")
}

#[allow(clippy::too_many_arguments)]
async fn upsert_schedule(
    pool: &PgPool,
    tenant: TenantId,
    kind: &str,
    name: &str,
    cron: &str,
    next_run_at: DateTime<Utc>,
    catch_up_policy: &str,
    payload: Value,
) -> ScheduleRowOut {
    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .expect("scope");
    let row = schedule_upsert(
        &mut tx,
        tenant,
        &ScheduleUpsert {
            kind,
            name,
            cron,
            enabled: true,
            next_run_at,
            payload: &payload,
            catch_up_policy,
        },
    )
    .await
    .expect("upsert schedule");
    tx.commit().await.expect("commit");
    row
}

async fn list_schedules(pool: &PgPool, tenant: TenantId) -> Vec<ScheduleRowOut> {
    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .expect("scope");
    let rows = schedules_list(&mut tx).await.expect("list schedules");
    tx.commit().await.expect("commit");
    rows
}

async fn tenants(db: &common::TestDb) -> Vec<TenantId> {
    let mut out = Vec::new();
    for (slug, name) in [("sched-a", "Sched A"), ("sched-b", "Sched B")] {
        let id: Uuid =
            sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
                .bind(slug)
                .bind(name)
                .fetch_one(&db.super_pool)
                .await
                .expect("seed a tenant");
        out.push(TenantId::from_uuid(id).expect("non-nil"));
    }
    out
}

async fn schedule_count(pool: &PgPool, tenant: TenantId) -> i64 {
    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .expect("scope");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM schedule")
        .fetch_one(&mut *tx)
        .await
        .expect("count schedules");
    tx.commit().await.expect("commit");
    count
}

async fn make_due(db: &common::TestDb, tenant: TenantId, kind: &str) {
    sqlx::query("UPDATE schedule SET next_run_at = now() - interval '1 second' WHERE tenant_id = $1 AND kind = $2")
        .bind(tenant.as_uuid())
        .bind(kind)
        .execute(&db.super_pool)
        .await
        .expect("make the schedule due");
}

async fn live_jobs(pool: &PgPool, tenant: TenantId, kind: &str) -> i64 {
    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .expect("scope");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE kind = $1 AND status IN ('pending', 'running')",
    )
    .bind(kind)
    .fetch_one(&mut *tx)
    .await
    .expect("count jobs");
    tx.commit().await.expect("commit");
    count
}

#[tokio::test]
async fn defaults_are_seeded_once_per_tenant_and_are_idempotent() {
    let db = common::TestDb::fresh().await;
    let tenants = tenants(&db).await;
    let pool = &db.runtime;

    let inserted = schedule::seed_defaults(pool).await.expect("seed defaults");
    // `seed_defaults` seats every ACTIVE tenant; the kata tenant from 0113 is one of them, so
    // the expectation is the active set, never just the tenants this fixture created.
    let active = conveyor_store::tenants::active_ids(pool)
        .await
        .expect("the active tenants");
    println!(
        "seed_defaults inserted {inserted} rows for {} active tenants (fixture: {})",
        active.len(),
        tenants.len()
    );
    assert_eq!(inserted, active.len() * DEFAULT_SCHEDULES.len());
    for tenant in &tenants {
        assert_eq!(
            schedule_count(pool, *tenant).await,
            DEFAULT_SCHEDULES.len() as i64
        );
    }

    let again = schedule::seed_defaults(pool).await.expect("seed again");
    assert_eq!(again, 0, "a second run inserts nothing");

    // `seed_defaults` stamps `next_run_at` from its OWN clock and `Cron::next_after` starts at
    // the next whole minute. A fresh `Utc::now()` here is LATER than that clock: when seeding
    // lands in the last moments of a minute, this call has already crossed the seeded
    // `* * * * *` boundary and the rows are legitimately due. That straddle is the flake seen
    // on the #604 merge. Derive the boundary from the seeded rows instead, so the scenario is
    // about schedule semantics rather than about where the wall clock sits inside a minute.
    let earliest: DateTime<Utc> =
        sqlx::query_scalar("SELECT min(next_run_at) FROM schedule WHERE tenant_id = $1")
            .bind(tenants[0].as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("earliest seeded schedule");

    let created = schedule::materialise(pool, tenants[0], earliest - chrono::Duration::seconds(1))
        .await
        .expect("materialise");
    assert!(
        created.is_empty(),
        "no schedule is due before its earliest next_run_at {earliest}"
    );

    // The other half of the same boundary: exactly the rows stamped at or before it are due.
    let due_at_boundary: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM schedule WHERE tenant_id = $1 AND enabled AND next_run_at <= $2",
    )
    .bind(tenants[0].as_uuid())
    .bind(earliest)
    .fetch_one(&db.super_pool)
    .await
    .expect("count schedules due at the boundary");
    assert!(
        due_at_boundary > 0,
        "the earliest row is due at its own boundary"
    );
    let created = schedule::materialise(pool, tenants[0], earliest)
        .await
        .expect("materialise at the boundary");
    assert_eq!(
        created.len() as i64,
        due_at_boundary,
        "exactly the schedules due at {earliest} materialise"
    );
}

#[tokio::test]
async fn a_due_schedule_materialises_one_job_and_advances() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    schedule::seed_defaults(pool).await.expect("seed");

    // `seed_defaults` stamps each row at its next cron boundary from its OWN clock. When
    // seeding lands in the last moments of a minute, a `Utc::now()` sampled a moment later has
    // already crossed that boundary and every row stamped at it is legitimately due — the
    // straddle flake the sibling test above documents. Park the seeded rows in the future so
    // only the one row this test makes due can materialise.
    sqlx::query("UPDATE schedule SET next_run_at = now() + interval '1 hour' WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("park the seeded schedules in the future");

    make_due(&db, tenant, "licence.sync").await;
    let now = Utc::now();
    let created = schedule::materialise(pool, tenant, now)
        .await
        .expect("materialise");
    println!("materialised {} job(s): {created:?}", created.len());
    assert_eq!(created.len(), 1);
    assert_eq!(live_jobs(pool, tenant, "licence.sync").await, 1);

    // The next tick is in the future: the same `now` creates nothing and the second call
    // with the SAME instant is a no-op even if the clock does not move.
    let created_again = schedule::materialise(pool, tenant, now)
        .await
        .expect("materialise again");
    assert!(created_again.is_empty());
    assert_eq!(live_jobs(pool, tenant, "licence.sync").await, 1);

    let (last_run_at, next_run_at): (Option<chrono::DateTime<Utc>>, chrono::DateTime<Utc>) =
        sqlx::query_as("SELECT last_run_at, next_run_at FROM schedule WHERE tenant_id = $1 AND kind = 'licence.sync'")
            .bind(tenant.as_uuid())
            .fetch_one(&db.super_pool)
            .await
            .expect("schedule row");
    assert!(last_run_at.is_some());
    assert!(next_run_at > now, "next_run_at advanced: {next_run_at}");
}

#[tokio::test]
async fn two_concurrent_materialisers_create_exactly_one_job() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    schedule::seed_defaults(pool).await.expect("seed");
    // Park every other seeded schedule in the future: `seed_defaults` stamps each row at its
    // next cron boundary from its own clock, so a run crossing a minute boundary otherwise
    // materialises those rows too and the assertion counts them (the straddle flake the sibling
    // test above documents).
    sqlx::query("UPDATE schedule SET next_run_at = now() + interval '1 hour' WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("park the seeded schedules in the future");
    make_due(&db, tenant, "event.prune").await;

    let now = Utc::now();
    let (left, right) = tokio::join!(
        schedule::materialise(pool, tenant, now),
        schedule::materialise(pool, tenant, now)
    );
    let left = left.expect("left materialiser");
    let right = right.expect("right materialiser");
    println!(
        "concurrent materialise: left={} right={}",
        left.len(),
        right.len()
    );
    assert_eq!(
        left.len() + right.len(),
        1,
        "the advisory lock serialises the two runs; exactly one creates the job"
    );
    assert_eq!(live_jobs(pool, tenant, "event.prune").await, 1);
}

#[tokio::test]
async fn a_pending_job_from_the_previous_tick_suppresses_the_next_job() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    schedule::seed_defaults(pool).await.expect("seed");
    // Wall-clock independence: park every seeded schedule except `job.prune` one day out.
    // The 5-minute-boundary case is reproduced deliberately below, never waited for.
    sqlx::query(
        "UPDATE schedule SET next_run_at = now() + interval '1 day'
          WHERE tenant_id = $1 AND kind <> 'job.prune'",
    )
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("park the other seeded schedules");

    make_due(&db, tenant, "job.prune").await;
    assert_eq!(
        schedule::materialise(pool, tenant, Utc::now())
            .await
            .expect("first tick")
            .len(),
        1
    );
    // Force the schedule due again without completing the job.
    make_due(&db, tenant, "job.prune").await;
    // The case that used to turn this suite red one minute in five: another seeded schedule
    // (`licence.sync`, `*/5 * * * *`) is due on the same tick. It must still create its job;
    // only `job.prune` is suppressed.
    make_due(&db, tenant, "licence.sync").await;
    let second = schedule::materialise(pool, tenant, Utc::now() + chrono::Duration::minutes(1))
        .await
        .expect("second tick");
    // The created set is NOT necessarily empty: at a 5-minute boundary the seeded
    // `licence.sync` (`*/5 * * * *`) is due too. The property under test is narrower — the
    // SAME schedule (`job.prune`) did not produce a second job while its first is live.
    let second_kinds: Vec<String> = if second.is_empty() {
        Vec::new()
    } else {
        sqlx::query_scalar("SELECT kind FROM job WHERE id = ANY($1) ORDER BY kind")
            .bind(second.as_slice())
            .fetch_all(&db.super_pool)
            .await
            .expect("read the jobs the second tick created")
    };
    println!("second tick created {second:?} {second_kinds:?} (job.prune deduped by the live job)");
    assert!(
        second_kinds.iter().any(|kind| kind == "licence.sync"),
        "the boundary simulation must materialise the other due schedule: {second_kinds:?}"
    );
    assert!(
        second_kinds.iter().all(|kind| kind != "job.prune"),
        "the same schedule must not create a second job: {second_kinds:?}"
    );
    assert_eq!(live_jobs(pool, tenant, "job.prune").await, 1);
}

/// @verify=TS10.1 — a tenant provisioned through the platform store path owns every default schedule.
#[tokio::test]
async fn provisioned_tenant_has_default_schedules() {
    let db = common::TestDb::fresh().await;
    let pool = &db.runtime;
    let tenant = TenantId::from_uuid(Uuid::now_v7()).expect("non-nil tenant id");

    let mut tx = conveyor_store::begin_scoped(pool, tenant)
        .await
        .expect("scope");
    let (actor, _) = conveyor_store::platform::ensure_human(
        &mut tx,
        "provisioned@example.test",
        "Provisioned Admin",
    )
    .await
    .expect("the admin person row");
    tx.commit().await.expect("commit");

    conveyor_store::platform::create(
        pool,
        conveyor_store::platform::NewTenant {
            tenant,
            slug: "provisioned-defaults",
            name: "Provisioned Defaults",
            email: "provisioned@example.test",
            display_name: "Provisioned Admin",
            actor: Some(actor),
            request_id: Some("test"),
        },
    )
    .await
    .expect("provision the tenant");

    let rows = list_schedules(pool, tenant).await;
    assert_eq!(
        rows.len(),
        DEFAULT_SCHEDULES.len(),
        "a provisioned tenant owns exactly its default schedules: {rows:?}"
    );
    for (kind, cron) in DEFAULT_SCHEDULES {
        let row = rows
            .iter()
            .find(|row| row.kind == kind && row.name == kind)
            .unwrap_or_else(|| {
                panic!("default schedule {kind} is installed for the tenant: {rows:?}")
            });
        assert_eq!(
            row.cron, cron,
            "default schedule {kind} keeps its default cron"
        );
        assert!(row.enabled, "default schedule {kind} is armed");
    }
}

/// @verify=SC4.1 — two `workflow.start` schedules under one tenant keep separate identities.
#[tokio::test]
async fn two_workflow_schedules_coexist() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    let next = at(2026, 12, 14, 12, 0);
    upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "workflow-a",
        "0 * * * *",
        next,
        CATCH_UP_CATCH_UP,
        json!({"workflow_key": "workflow-a", "project_id": Uuid::now_v7().to_string()}),
    )
    .await;
    upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "workflow-b",
        "0 * * * *",
        next,
        CATCH_UP_CATCH_UP,
        json!({"workflow_key": "workflow-b", "project_id": Uuid::now_v7().to_string()}),
    )
    .await;

    let rows = list_schedules(pool, tenant).await;
    assert_eq!(rows.len(), 2, "both workflow schedules survive: {rows:?}");
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, vec!["workflow-a", "workflow-b"]);
    assert!(rows.iter().all(|row| row.kind == "workflow.start"));
}

/// @verify=SC4.2 — re-upserting the same `(kind, name)` updates the row and bumps its version.
#[tokio::test]
async fn upsert_same_name_updates() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    let first = upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "alpha",
        "0 * * * *",
        at(2026, 12, 14, 12, 0),
        CATCH_UP_CATCH_UP,
        json!({"workflow_key": "alpha"}),
    )
    .await;
    assert_eq!(first.version, 1);

    let second = upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "alpha",
        "*/5 * * * *",
        at(2026, 12, 14, 12, 5),
        CATCH_UP_CATCH_UP,
        json!({"workflow_key": "alpha"}),
    )
    .await;
    assert_eq!(second.id, first.id, "the same schedule row is updated");
    assert_eq!(second.cron, "*/5 * * * *");
    assert_eq!(second.version, 2, "the version is incremented on update");

    let rows = list_schedules(pool, tenant).await;
    assert_eq!(rows.len(), 1, "one row exists for the same key");
    assert_eq!(rows[0].name, "alpha");
    assert_eq!(rows[0].cron, "*/5 * * * *");
    assert_eq!(rows[0].version, 2);
}

/// @verify=SC4.3 — the 0182 migration backfills `name = kind` under FORCE RLS and the row runs.
#[tokio::test]
async fn migration_backfills_schedule_name() {
    const MIGRATION: &str = include_str!("../../../migrations/0182_schedule_identity.sql");
    let db = common::TestDb::fresh_at(180).await;
    let tenants = tenants(&db).await;
    let now = at(2026, 12, 14, 12, 0);

    let mut ids = Vec::new();
    for tenant in &tenants {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO schedule (tenant_id, kind, cron, timezone, enabled, next_run_at)
             VALUES ($1, 'event.prune', '0 * * * *', 'UTC', true, $2)
             RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(at(2026, 12, 14, 11, 0))
        .fetch_one(&db.super_pool)
        .await
        .expect("pre-migration event.prune schedule");
        ids.push(id);
    }

    sqlx::raw_sql(MIGRATION)
        .execute(&db.owner)
        .await
        .expect("apply the 0182 migration as the schema owner");

    for (tenant, id) in tenants.iter().zip(&ids) {
        let (name, policy): (String, String) =
            sqlx::query_as("SELECT name, catch_up_policy FROM schedule WHERE id = $1")
                .bind(id)
                .fetch_one(&db.super_pool)
                .await
                .expect("backfilled schedule row");
        assert_eq!(name, "event.prune", "name is backfilled to kind");
        assert_eq!(
            policy, CATCH_UP_SKIP_BACKLOG,
            "maintenance keeps skip-backlog"
        );

        let created = schedule::materialise(&db.runtime, *tenant, now)
            .await
            .expect("materialise after the migration");
        assert_eq!(
            created.len(),
            1,
            "the backfilled maintenance schedule still fires once"
        );
    }
}

/// @verify=SC4.4 — a catch-up workflow schedule materialises each missed occurrence.
#[tokio::test]
async fn missed_workflow_occurrences_materialise() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    let now = at(2026, 12, 14, 12, 0);
    upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "workflow-a",
        "0 * * * *",
        at(2026, 12, 14, 10, 0),
        CATCH_UP_CATCH_UP,
        json!({"workflow_key": "workflow-a"}),
    )
    .await;
    sqlx::query(
        "UPDATE schedule SET last_run_at = $1
          WHERE tenant_id = $2 AND kind = 'workflow.start' AND name = 'workflow-a'",
    )
    .bind(at(2026, 12, 14, 9, 0))
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("last_run_at three intervals ago");

    let created = schedule::materialise(pool, tenant, now)
        .await
        .expect("materialise");
    assert_eq!(
        created.len(),
        3,
        "one job per missed occurrence: {created:?}"
    );
    assert_eq!(live_jobs(pool, tenant, "workflow.start").await, 3);

    let keys: Vec<String> = sqlx::query_scalar(
        "SELECT dedupe_key FROM job
          WHERE tenant_id = $1 AND kind = 'workflow.start'
          ORDER BY dedupe_key",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&db.super_pool)
    .await
    .expect("job dedupe keys");
    let unique: std::collections::BTreeSet<&String> = keys.iter().collect();
    assert_eq!(
        unique.len(),
        3,
        "each occurrence has its own dedupe key: {keys:?}"
    );

    let (last_run_at, next_run_at): (Option<DateTime<Utc>>, DateTime<Utc>) = sqlx::query_as(
        "SELECT last_run_at, next_run_at FROM schedule
          WHERE tenant_id = $1 AND kind = 'workflow.start' AND name = 'workflow-a'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("schedule row");
    assert_eq!(last_run_at, Some(now));
    assert_eq!(
        next_run_at,
        at(2026, 12, 14, 13, 0),
        "advanced past the last materialised occurrence"
    );
}

/// @verify=SC4.5 — a skip-backlog maintenance schedule still fires once after downtime.
#[tokio::test]
async fn maintenance_keeps_skip_backlog() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    let now = at(2026, 12, 14, 12, 0);
    upsert_schedule(
        pool,
        tenant,
        "event.prune",
        "event.prune",
        "0 * * * *",
        at(2026, 12, 14, 10, 0),
        CATCH_UP_SKIP_BACKLOG,
        json!({}),
    )
    .await;
    sqlx::query(
        "UPDATE schedule SET last_run_at = $1
          WHERE tenant_id = $2 AND kind = 'event.prune' AND name = 'event.prune'",
    )
    .bind(at(2026, 12, 14, 9, 0))
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("last_run_at three intervals ago");

    let created = schedule::materialise(pool, tenant, now)
        .await
        .expect("materialise");
    assert_eq!(
        created.len(),
        1,
        "skip-backlog fires exactly once after downtime"
    );
    assert_eq!(live_jobs(pool, tenant, "event.prune").await, 1);
    let next_run_at: DateTime<Utc> = sqlx::query_scalar(
        "SELECT next_run_at FROM schedule
          WHERE tenant_id = $1 AND kind = 'event.prune' AND name = 'event.prune'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("next_run_at");
    assert_eq!(
        next_run_at,
        at(2026, 12, 14, 13, 0),
        "next_run_at is computed from now, skipping the backlog"
    );
}

/// Catch-up materialises at most the cap in one tick and keeps the cursor on the rest.
#[tokio::test]
async fn catch_up_is_bounded_by_the_cap() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    let now = at(2026, 12, 14, 12, 0);
    upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "capped",
        "* * * * *",
        at(2026, 12, 14, 9, 30),
        CATCH_UP_CATCH_UP,
        json!({}),
    )
    .await;

    let created = schedule::materialise(pool, tenant, now)
        .await
        .expect("materialise");
    assert_eq!(
        created.len(),
        CATCH_UP_CAP,
        "at most {CATCH_UP_CAP} missed occurrences per tick"
    );
    assert_eq!(
        live_jobs(pool, tenant, "workflow.start").await,
        CATCH_UP_CAP as i64
    );
    let next_run_at: DateTime<Utc> = sqlx::query_scalar(
        "SELECT next_run_at FROM schedule
          WHERE tenant_id = $1 AND kind = 'workflow.start' AND name = 'capped'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("next_run_at");
    assert_eq!(
        next_run_at,
        at(2026, 12, 14, 11, 10),
        "the cursor sits on the first occurrence the cap left for the next tick"
    );
}

/// @verify=UF1.1 — a leap-day schedule materialises its due occurrence and advances past it.
#[tokio::test]
async fn leap_day_schedule_materialises_due_occurrence() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    let due = at(2028, 2, 29, 0, 0);
    upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "leap-day",
        "0 0 29 2 *",
        due,
        CATCH_UP_CATCH_UP,
        json!({"workflow_key": "leap-day"}),
    )
    .await;

    let now = at(2028, 2, 29, 0, 1);
    let created = schedule::materialise(pool, tenant, now)
        .await
        .expect("materialise");
    assert_eq!(
        created.len(),
        1,
        "the due occurrence materialises once: {created:?}"
    );
    assert_eq!(live_jobs(pool, tenant, "workflow.start").await, 1);

    let (last_run_at, next_run_at): (Option<DateTime<Utc>>, DateTime<Utc>) = sqlx::query_as(
        "SELECT last_run_at, next_run_at FROM schedule
          WHERE tenant_id = $1 AND kind = 'workflow.start' AND name = 'leap-day'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("schedule row");
    assert_eq!(last_run_at, Some(now));
    assert_eq!(
        next_run_at,
        at(2032, 2, 29, 0, 0),
        "next_run_at advances to the next real leap-day occurrence instead of staying due"
    );
    assert!(next_run_at > now);
}

/// @verify=UF1.2 — a pre-0182 pending bare-key job does not duplicate the catch-up occurrence.
#[tokio::test]
async fn upgrade_pending_bare_key_job_does_not_duplicate() {
    let db = common::TestDb::fresh().await;
    let tenant = tenants(&db).await[0];
    let pool = &db.runtime;
    let due = at(2026, 12, 14, 12, 0);
    let row = upsert_schedule(
        pool,
        tenant,
        "workflow.start",
        "legacy-key",
        "0 * * * *",
        due,
        CATCH_UP_CATCH_UP,
        json!({"workflow_key": "legacy-key"}),
    )
    .await;

    // Pre-0182 materialisation keyed the live job on the bare schedule id.
    sqlx::query(
        "INSERT INTO job (tenant_id, kind, dedupe_key, payload)
         VALUES ($1, 'workflow.start', $2, $3)",
    )
    .bind(tenant.as_uuid())
    .bind(row.id.to_string())
    .bind(json!({"workflow_key": "legacy-key"}))
    .execute(&db.super_pool)
    .await
    .expect("pre-upgrade pending job");

    let now = at(2026, 12, 14, 12, 1);
    let created = schedule::materialise(pool, tenant, now)
        .await
        .expect("materialise");
    assert!(
        created.is_empty(),
        "the legacy pending job is the occurrence's single job: {created:?}"
    );
    assert_eq!(
        live_jobs(pool, tenant, "workflow.start").await,
        1,
        "exactly one live workflow.start job exists for the occurrence"
    );
    let keys: Vec<String> = sqlx::query_scalar(
        "SELECT dedupe_key FROM job WHERE tenant_id = $1 AND kind = 'workflow.start'",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&db.super_pool)
    .await
    .expect("job dedupe keys");
    assert_eq!(
        keys,
        vec![format!("{}:{}", row.id, due.timestamp())],
        "the legacy bare-key job is adopted under the occurrence key"
    );
    let next_run_at: DateTime<Utc> = sqlx::query_scalar(
        "SELECT next_run_at FROM schedule
          WHERE tenant_id = $1 AND kind = 'workflow.start' AND name = 'legacy-key'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("next_run_at");
    assert_eq!(
        next_run_at,
        at(2026, 12, 14, 13, 0),
        "the schedule advances past the due occurrence"
    );
}
