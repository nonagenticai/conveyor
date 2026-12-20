//! The `0003_fr_test_user_unlimited` data migration.
//!
//! Owner instruction 2026-12-11: every live `fr-test-user` licence is dev-only and must stop
//! being metered like a paying customer's. The migration creates one global `dev-unlimited` plan
//! per app that has such a licence and repoints it, clearing the overrides and the expiry.
//!
//! The migration is embedded and normally applied by `migrate`; these tests apply the same bytes
//! after the fixtures exist, which is the only way to observe a data migration on a fresh schema.

#[path = "common/mod.rs"]
mod common;

use conveyor_licenses::db;
use sqlx::PgPool;
use uuid::Uuid;

/// The migration text, applied after fixtures — the same bytes `db::migrate` embeds.
const MIGRATION: &str = include_str!("../migrations/0003_fr_test_user_unlimited.sql");

/// The shared browser-test tenant.
const FR_TEST: Uuid = Uuid::from_u128(0x0195_f48b_d000_7000_8000_0000_0000_0099);
/// A paying tenant that must be untouched.
const CUSTOMER: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0001);

const ALPHA_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0011);
const BETA_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0012);
const GAMMA_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0013);

const ALPHA_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0021);
const GAMMA_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0022);

const L_ALPHA: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0031);
const L_BETA: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0032);
/// Same tenant, but SOFT-deleted: excluded from every present-tense answer.
const L_DELETED: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0033);
/// A paying tenant's licence on the SAME shared plan.
const L_CUSTOMER: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0034);

const SUBJECT: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0041);

async fn apply(pool: &PgPool) {
    sqlx::raw_sql(MIGRATION)
        .execute(pool)
        .await
        .expect("apply the fr-test-unlimited migration");
}

/// Three apps, two shared `standard` plans, one fr-test licence per app (one of them soft-deleted)
/// and one customer licence on the same shared plan as fr-test's alpha licence.
async fn seeded() -> common::TestDb {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ('fr', 'FR')")
        .execute(&database.pool)
        .await
        .expect("tenant_owner");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key, kind)
         VALUES ($1, 'fr-test-user', now(), 'fr', 'test'), ($2, 'customer', now(), 'fr', 'customer')",
    )
    .bind(FR_TEST)
    .bind(CUSTOMER)
    .execute(&database.pool)
    .await
    .expect("tenants");
    sqlx::query(
        "INSERT INTO app (id, key, name, created_at)
         VALUES ($1, 'alpha', 'Alpha', now()), ($2, 'beta', 'Beta', now()),
                ($3, 'gamma', 'Gamma', now())",
    )
    .bind(ALPHA_APP)
    .bind(BETA_APP)
    .bind(GAMMA_APP)
    .execute(&database.pool)
    .await
    .expect("apps");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at,
                           rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly)
         VALUES ($1, $2, 'standard', 'Standard', now(), 600, 10, 1000000, 50000000),
                ($3, $4, 'standard', 'Standard', now(), 60, 10, 1000000, 10000000)",
    )
    .bind(ALPHA_STANDARD)
    .bind(ALPHA_APP)
    .bind(GAMMA_STANDARD)
    .bind(GAMMA_APP)
    .execute(&database.pool)
    .await
    .expect("plans");
    sqlx::query(
        "INSERT INTO subject (id, keycloak_sub, keycloak_realm, created_at)
         VALUES ($1, 'fr-test-user', 'secure-apps', now())",
    )
    .bind(SUBJECT)
    .execute(&database.pool)
    .await
    .expect("subject");
    sqlx::query(
        "INSERT INTO license (id, subject_id, app_id, plan_id, status, tenant_id,
                              token_budget_override, quota_override, expires_at, deleted_at)
         VALUES ($1, $5, $6, $7, 'active', $10, 30000000, 900000, now() + interval '90 days', NULL),
                ($2, $5, $8, $7, 'active', $10, NULL, NULL, NULL, NULL),
                ($3, $5, $9, $11, 'active', $10, 1000, 10, NULL, now()),
                ($4, $5, $6, $7, 'active', $12, 25000000, 500000, NULL, NULL)",
    )
    .bind(L_ALPHA)
    .bind(L_BETA)
    .bind(L_DELETED)
    .bind(L_CUSTOMER)
    .bind(SUBJECT)
    .bind(ALPHA_APP)
    .bind(ALPHA_STANDARD)
    .bind(BETA_APP)
    .bind(GAMMA_APP)
    .bind(FR_TEST)
    .bind(GAMMA_STANDARD)
    .bind(CUSTOMER)
    .execute(&database.pool)
    .await
    .expect("licenses");

    database
}

async fn dev_plan_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM plan WHERE code = 'dev-unlimited'")
        .fetch_one(pool)
        .await
        .expect("count dev plans")
}

async fn plan_id_for(pool: &PgPool, app: Uuid) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM plan WHERE app_id = $1 AND code = 'dev-unlimited' AND region_id IS NULL",
    )
    .bind(app)
    .fetch_one(pool)
    .await
    .expect("dev plan exists")
}

/// @verify=FRTEST-UNL-FRESH — a database with no fr-test licence is untouched.
#[tokio::test]
async fn a_fresh_database_gains_no_dev_plan() {
    let database = common::fresh().await;
    db::migrate(&database.pool)
        .await
        .expect("migrate on an empty database");

    assert_eq!(dev_plan_count(&database.pool).await, 0);
    let applied: bool =
        sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM _sqlx_migrations WHERE version = 3)")
            .fetch_one(&database.pool)
            .await
            .expect("read the migration ledger");
    assert!(applied, "migration 0003 is not in the ledger");
}

/// @verify=FRTEST-UNL-PLAN — each app with a live fr-test licence gets one dev plan.
#[tokio::test]
async fn each_app_with_a_live_licence_gets_one_unlimited_plan() {
    let database = seeded().await;
    apply(&database.pool).await;

    // Exactly the two apps with a LIVE fr-test licence; gamma's licence is soft-deleted.
    assert_eq!(dev_plan_count(&database.pool).await, 2);

    let limits: (i32, i32, i32, i32, i64) = sqlx::query_as(
        "SELECT rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly,
                count(*) OVER ()
           FROM plan WHERE code = 'dev-unlimited' LIMIT 1",
    )
    .fetch_one(&database.pool)
    .await
    .expect("read dev plan limits");
    assert_eq!(limits, (2147483647, 2147483647, 2147483647, 2147483647, 2));

    let perpetual: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM plan
          WHERE code = 'dev-unlimited' AND duration_days IS NULL AND region_id IS NULL
            AND revoked = false",
    )
    .fetch_one(&database.pool)
    .await
    .expect("dev plans are global, perpetual and not revoked");
    assert_eq!(perpetual, 2);
}

/// @verify=FRTEST-UNL-REPOINT — the licences are repointed and their overrides cleared.
#[tokio::test]
async fn the_live_licences_are_repointed_and_unmetered() {
    let database = seeded().await;
    apply(&database.pool).await;

    let alpha = plan_id_for(&database.pool, ALPHA_APP).await;
    let beta = plan_id_for(&database.pool, BETA_APP).await;

    for (licence, plan) in [(L_ALPHA, alpha), (L_BETA, beta)] {
        let row: (Uuid, Option<i32>, Option<i32>, bool) = sqlx::query_as(
            "SELECT plan_id, token_budget_override, quota_override, expires_at IS NOT NULL
               FROM license WHERE id = $1",
        )
        .bind(licence)
        .fetch_one(&database.pool)
        .await
        .expect("read the licence");
        assert_eq!(row.0, plan, "licence {licence} was not repointed");
        assert_eq!(row.1, None, "token_budget_override left on {licence}");
        assert_eq!(row.2, None, "quota_override left on {licence}");
        assert!(!row.3, "expires_at left on {licence}");
    }
}

/// @verify=FRTEST-UNL-ISOLATION — nothing outside fr-test-user changes.
#[tokio::test]
async fn nothing_outside_fr_test_changes() {
    let database = seeded().await;
    apply(&database.pool).await;

    // The shared plan the customer is on is byte-identical to the fixture.
    let standard: (i32, i32, i32, i32) = sqlx::query_as(
        "SELECT rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly
           FROM plan WHERE id = $1",
    )
    .bind(ALPHA_STANDARD)
    .fetch_one(&database.pool)
    .await
    .expect("customer plan");
    assert_eq!(standard, (600, 10, 1000000, 50000000));

    // The customer's licence keeps its plan and both overrides.
    let customer: (Uuid, Option<i32>, Option<i32>) = sqlx::query_as(
        "SELECT plan_id, token_budget_override, quota_override FROM license WHERE id = $1",
    )
    .bind(L_CUSTOMER)
    .fetch_one(&database.pool)
    .await
    .expect("customer licence");
    assert_eq!(customer, (ALPHA_STANDARD, Some(25000000), Some(500000)));

    // The soft-deleted fr-test licence is not resurrected and gamma gets no plan.
    let deleted: (Uuid, Option<i32>, Option<i32>) = sqlx::query_as(
        "SELECT plan_id, token_budget_override, quota_override FROM license WHERE id = $1",
    )
    .bind(L_DELETED)
    .fetch_one(&database.pool)
    .await
    .expect("deleted licence");
    assert_eq!(deleted, (GAMMA_STANDARD, Some(1000), Some(10)));
}

/// @verify=FRTEST-UNL-IDEMPOTENT — re-running the statements is a no-op.
#[tokio::test]
async fn a_second_run_writes_nothing_new() {
    let database = seeded().await;
    apply(&database.pool).await;
    let first = dev_plan_count(&database.pool).await;
    let first_plans: Vec<(Uuid, Uuid)> =
        sqlx::query_as("SELECT id, app_id FROM plan WHERE code = 'dev-unlimited' ORDER BY app_id")
            .fetch_all(&database.pool)
            .await
            .expect("plans after the first run");

    apply(&database.pool).await;

    assert_eq!(dev_plan_count(&database.pool).await, first);
    let second_plans: Vec<(Uuid, Uuid)> =
        sqlx::query_as("SELECT id, app_id FROM plan WHERE code = 'dev-unlimited' ORDER BY app_id")
            .fetch_all(&database.pool)
            .await
            .expect("plans after the second run");
    assert_eq!(first_plans, second_plans);
}
