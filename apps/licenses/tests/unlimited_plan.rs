//! The `0008_standard_1b_and_unlimited_plan` data migration and the plan-listing order it needs.
//!
//! The migration is embedded and normally applied by `migrate`; these tests apply the same bytes
//! after the fixtures exist, which is the only way to observe a data migration on a fresh schema.

use crate::common;

use conveyor_licenses::db::{self, catalogue_apps, catalogue_plans};
use sqlx::PgPool;
use uuid::Uuid;

const MIGRATION: &str = include_str!("../migrations/0008_standard_1b_and_unlimited_plan.sql");

const TENANT: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0001);
/// `standard` at 50M beside another plan at 50M.
const ALPHA: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0011);
/// `standard` at a value somebody chose.
const BETA: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0012);
/// No `standard` plan at all.
const GAMMA: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0013);

const ALPHA_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0021);
const ALPHA_LARGE: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0022);
const BETA_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0023);
const GAMMA_ONLY: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0024);

/// On the raised plan / on the raised plan with its own override / on the plan left alone.
const L_RAISED: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0031);
const L_OVERRIDE: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0032);
const L_LARGE: Uuid = Uuid::from_u128(0x0000_0000_0000_4603_8000_0000_0000_0033);

/// `(app_id, token budget, quota, rpm, burst, number of entitlements)`.
type PlanLimits = (Uuid, Option<i32>, Option<i32>, i32, i32, i32);

async fn apply(pool: &PgPool) {
    sqlx::raw_sql(MIGRATION)
        .execute(pool)
        .await
        .expect("apply migration 0008");
}

async fn seeded() -> common::TestDb {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");
    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ('owner-a', 'Owner A')")
        .execute(&database.pool)
        .await
        .expect("tenant_owner");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key)
         VALUES ($1, 'tenant-a', now(), 'owner-a')",
    )
    .bind(TENANT)
    .execute(&database.pool)
    .await
    .expect("tenant");
    for (id, key) in [(ALPHA, "alpha"), (BETA, "beta"), (GAMMA, "gamma")] {
        sqlx::query("INSERT INTO app (id, key, name, created_at) VALUES ($1, $2, $2, now())")
            .bind(id)
            .bind(key)
            .execute(&database.pool)
            .await
            .expect("app");
    }
    // `large` is OLDER than alpha's `standard`, so creation order alone would list it first.
    for (id, app, code, budget, age) in [
        (ALPHA_LARGE, ALPHA, "large", 50_000_000, 2),
        (ALPHA_STANDARD, ALPHA, "standard", 50_000_000, 1),
        (BETA_STANDARD, BETA, "standard", 7_000_000, 1),
        (GAMMA_ONLY, GAMMA, "basic", 50_000_000, 1),
    ] {
        sqlx::query(
            "INSERT INTO plan (id, app_id, code, name, token_budget_monthly, quota_monthly,
                               created_at)
             VALUES ($1, $2, $3, $3, $4, 1000000, now() - make_interval(days => $5))",
        )
        .bind(id)
        .bind(app)
        .bind(code)
        .bind(budget)
        .bind(age)
        .execute(&database.pool)
        .await
        .expect("plan");
    }
    for (id, plan, budget_override) in [
        (L_RAISED, ALPHA_STANDARD, None),
        (L_OVERRIDE, ALPHA_STANDARD, Some(5_i32)),
        (L_LARGE, ALPHA_LARGE, None),
    ] {
        // One active licence per (tenant, app, subject), so each licence has its own subject.
        let subject = Uuid::from_u128(id.as_u128() + 0x1000);
        sqlx::query(
            "INSERT INTO subject (id, keycloak_sub, keycloak_realm, created_at)
             VALUES ($1, $1::text, 'portal', now())",
        )
        .bind(subject)
        .execute(&database.pool)
        .await
        .expect("subject");
        sqlx::query(
            "INSERT INTO license (id, subject_id, app_id, plan_id, status, starts_at, tenant_id,
                                  token_budget_override, metering_verified_at)
             VALUES ($1, $2, $3, $4, 'active', now(), $5, $6, now())",
        )
        .bind(id)
        .bind(subject)
        .bind(ALPHA)
        .bind(plan)
        .bind(TENANT)
        .bind(budget_override)
        .execute(&database.pool)
        .await
        .expect("license");
    }
    database
}

async fn budget_of(pool: &PgPool, plan: Uuid) -> Option<i32> {
    sqlx::query_scalar("SELECT token_budget_monthly FROM plan WHERE id = $1")
        .bind(plan)
        .fetch_one(pool)
        .await
        .expect("plan budget")
}

async fn licence_state(pool: &PgPool, licence: Uuid) -> (Uuid, bool) {
    sqlx::query_as("SELECT plan_id, metering_verified_at IS NOT NULL FROM license WHERE id = $1")
        .bind(licence)
        .fetch_one(pool)
        .await
        .expect("licence")
}

/// @verify=UNLIM.6 — only an untouched `standard` moves, `unlimited` grants nothing, no licence moves.
#[tokio::test]
async fn migration_0008_raises_standard_and_adds_unlimited() {
    let database = seeded().await;
    let pool = &database.pool;
    apply(pool).await;
    apply(pool).await;

    assert_eq!(budget_of(pool, ALPHA_STANDARD).await, Some(1_000_000_000));
    assert_eq!(budget_of(pool, ALPHA_LARGE).await, Some(50_000_000));
    assert_eq!(budget_of(pool, BETA_STANDARD).await, Some(7_000_000));
    assert_eq!(budget_of(pool, GAMMA_ONLY).await, Some(50_000_000));

    let unlimited: Vec<PlanLimits> = sqlx::query_as(
        "SELECT app_id, token_budget_monthly, quota_monthly, rate_limit_rpm, rate_limit_burst,
                cardinality(entitlements)
           FROM plan WHERE code = 'unlimited' ORDER BY app_id",
    )
    .fetch_all(pool)
    .await
    .expect("unlimited plans");
    assert_eq!(
        unlimited,
        vec![
            (ALPHA, None, None, i32::MAX, i32::MAX, 0),
            (BETA, None, None, i32::MAX, i32::MAX, 0)
        ],
        "one per app with a standard plan, no limits, no entitlements"
    );

    // Re-measured by the sweep only where the effective cap changed.
    assert_eq!(licence_state(pool, L_RAISED).await, (ALPHA_STANDARD, false));
    assert_eq!(
        licence_state(pool, L_OVERRIDE).await,
        (ALPHA_STANDARD, true)
    );
    assert_eq!(licence_state(pool, L_LARGE).await, (ALPHA_LARGE, true));
}

/// @verify=UNLIM.8 — a caller that takes the first plan keeps getting `standard`.
#[tokio::test]
async fn standard_is_listed_first_after_an_update() {
    let database = seeded().await;
    let pool = &database.pool;
    apply(pool).await;

    let by_app: Vec<String> = catalogue_apps::list_plans(pool, ALPHA, false)
        .await
        .expect("app plans")
        .into_iter()
        .map(|plan| plan.code)
        .collect();
    assert_eq!(by_app, ["standard", "large", "unlimited"]);

    let by_filter: Vec<String> = catalogue_plans::list_plans(pool, Some(ALPHA), None)
        .await
        .expect("plans")
        .into_iter()
        .map(|plan| plan.code)
        .collect();
    assert_eq!(by_filter, by_app);
}
