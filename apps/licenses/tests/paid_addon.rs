//! The paid-only add-on: migration 0009, the plan entitlement, the separate `scope: paid_only`
//! billing budget push, and the introspection `addons` array.
//!
//! Migration 0009 is storage only: it grants the add-on to no plan and no licence. A test that
//! needs a granted licence grants it itself with [`grant_paid_addon`].
//!
//! Covered scenarios (issue #4651, T11):
//! - `@verify=ADDON.1` migration 0009 adds the add-on storage, grants nothing, and a replay keeps
//!   an explicit grant as it is.
//! - `@verify=ADDON.2` a plan granted the paid-addon entitlement carries it; dev-unlimited
//!   carries none.
//! - `@verify=ADDON.3` metering pushes the paid-only add-on as a separate budget scope.
//! - `@verify=ADDON.4` introspection exposes the add-on beside `plan.token_budget_monthly`.

use crate::common;

use std::sync::{Arc, Mutex};

use axum::body::Bytes;
use axum::extract::{Path, State as AxumState};
use axum::http::StatusCode;
use axum::routing::{get, post as route_post};
use axum::{Json, Router};
use chrono::{DateTime, Utc};
use conveyor_licenses::auth::{JwtVerifier, UnavailableJwks};
use conveyor_licenses::billing::metering::{MeteringProvisioner, UNLIMITED_TOKEN_BUDGET_CAP};
use conveyor_licenses::commands::reconcile_metering::{Settings, run_with};
use conveyor_licenses::config::Config;
use conveyor_licenses::db;
use conveyor_licenses::db::catalogue_plans;
use conveyor_licenses::router;
use conveyor_licenses::state::AppState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

const MIGRATION_0009: &str = include_str!("../migrations/0009_paid_addon.sql");

const TENANT: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0001);
const APP: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0002);
const PLAN_CLAUDE_CODE: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0011);
const PLAN_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0012);
const PLAN_DEV_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0013);
const SUBJECT_CLAUDE_CODE: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0021);
const SUBJECT_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0022);
const SUBJECT_DEV_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0023);
const LICENCE_CLAUDE_CODE: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0031);
const LICENCE_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0032);
const LICENCE_DEV_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0033);
const PLAN_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0014);
const SUBJECT_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0024);
const SUBJECT_OVERRIDDEN: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0025);
const LICENCE_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0034);
const LICENCE_OVERRIDDEN: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0035);
const TOKEN_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0044);
const TOKEN_OVERRIDDEN: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0045);
const TOKEN_CLAUDE_CODE: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0041);
const TOKEN_STANDARD: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0042);
const TOKEN_DEV_UNLIMITED: Uuid = Uuid::from_u128(0x0000_0000_0000_4651_8000_0000_0000_0043);

const RAW_CLAUDE_CODE: &str = "raw-paid-addon-claude-code";
const RAW_STANDARD: &str = "raw-paid-addon-standard";
const RAW_DEV_UNLIMITED: &str = "raw-paid-addon-dev-unlimited";
const RAW_UNLIMITED: &str = "raw-paid-addon-unlimited";
const RAW_OVERRIDDEN: &str = "raw-paid-addon-overridden";

const PAID_ADDON_ENTITLEMENT: &str = "inference-router:paid-addon";
const PAID_ADDON_CAP: i64 = 1_000_000_000;

fn config() -> Config {
    Config {
        port: 0,
        environment: "test".to_owned(),
        version: "0.0.0".to_owned(),
        trusted_issuers: Vec::new(),
        introspect_require_auth: false,
        service_actor_id: None,
    }
}

fn state(pool: PgPool) -> AppState {
    AppState::new(
        pool,
        config(),
        JwtVerifier::new(Vec::new(), Arc::new(UnavailableJwks)),
    )
}

async fn post_introspect(app: Router, raw: &str) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            axum::http::Request::post("/license/introspect")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(json!({"token": raw}).to_string()))
                .expect("request"),
        )
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 256 * 1024)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn applied(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success")
        .fetch_one(pool)
        .await
        .expect("read the migration ledger")
}

async fn table_exists(pool: &PgPool) -> bool {
    sqlx::query_scalar("SELECT to_regclass('public.license_addon') IS NOT NULL")
        .fetch_one(pool)
        .await
        .expect("check the add-on table")
}

async fn apply_0009(pool: &PgPool) {
    sqlx::raw_sql(MIGRATION_0009)
        .execute(pool)
        .await
        .expect("apply migration 0009");
}

/// Grant the paid add-on to the ONE claude-code licence: the entitlement on its plan and the
/// add-on row on the licence. Migration 0009 grants neither, so a granted case says so itself.
async fn grant_paid_addon(pool: &PgPool) {
    let plans = sqlx::query(
        "UPDATE plan SET entitlements = array_append(entitlements, $2)
          WHERE id = $1 AND NOT ($2 = ANY(entitlements))",
    )
    .bind(PLAN_CLAUDE_CODE)
    .bind(PAID_ADDON_ENTITLEMENT)
    .execute(pool)
    .await
    .expect("grant the plan entitlement");
    assert_eq!(
        plans.rows_affected(),
        1,
        "the plan had no entitlement before"
    );
    sqlx::query(
        "INSERT INTO license_addon (license_id, code, scope, cap_tokens, remaining_tokens, active)
         VALUES ($1, 'paid-addon', 'paid', $2, $2, true)",
    )
    .bind(LICENCE_CLAUDE_CODE)
    .bind(PAID_ADDON_CAP)
    .execute(pool)
    .await
    .expect("grant the licence add-on");
}

/// Two more licences beside [`seeded_through_0008`]: one on an `unlimited` plan (no budget, no
/// quota) and one on the claude-code plan with its own budget and quota overrides.
async fn seed_unlimited_and_overridden(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at,
                           rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly)
         VALUES ($1, $2, 'unlimited', 'Unlimited', now(), 2147483647, 2147483647, NULL, NULL)",
    )
    .bind(PLAN_UNLIMITED)
    .bind(APP)
    .execute(pool)
    .await
    .expect("unlimited plan");
    sqlx::query(
        "INSERT INTO subject (id, keycloak_sub, keycloak_realm, created_at)
         VALUES ($1, '0195f48b-d000-7000-8000-000000004654', 'portal', now()),
                ($2, '0195f48b-d000-7000-8000-000000004655', 'portal', now())",
    )
    .bind(SUBJECT_UNLIMITED)
    .bind(SUBJECT_OVERRIDDEN)
    .execute(pool)
    .await
    .expect("subjects");
    sqlx::query(
        "INSERT INTO license (id, subject_id, app_id, plan_id, status, starts_at, tenant_id,
                              token_budget_override, quota_override)
         VALUES ($1, $2, $5, $6, 'active', now(), $8, NULL, NULL),
                ($3, $4, $5, $7, 'active', now(), $8, 7000000, 1234)",
    )
    .bind(LICENCE_UNLIMITED)
    .bind(SUBJECT_UNLIMITED)
    .bind(LICENCE_OVERRIDDEN)
    .bind(SUBJECT_OVERRIDDEN)
    .bind(APP)
    .bind(PLAN_UNLIMITED)
    .bind(PLAN_CLAUDE_CODE)
    .bind(TENANT)
    .execute(pool)
    .await
    .expect("licences");
    sqlx::query(
        "INSERT INTO token (id, license_id, token_hash, token_type, created_at)
         VALUES ($1, $3, $5, 'api', now()),
                ($2, $4, $6, 'api', now())",
    )
    .bind(TOKEN_UNLIMITED)
    .bind(TOKEN_OVERRIDDEN)
    .bind(LICENCE_UNLIMITED)
    .bind(LICENCE_OVERRIDDEN)
    .bind(db::tokens::hash_token(RAW_UNLIMITED))
    .bind(db::tokens::hash_token(RAW_OVERRIDDEN))
    .execute(pool)
    .await
    .expect("tokens");
}

/// Every column of every plan and every licence, in a stable order.
async fn plans_and_licences(pool: &PgPool) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT row FROM (
             SELECT 1 AS kind, p.id, to_jsonb(p) AS row FROM plan p
             UNION ALL
             SELECT 2 AS kind, l.id, to_jsonb(l) AS row FROM license l
         ) rows ORDER BY kind, id",
    )
    .fetch_all(pool)
    .await
    .expect("every plan and licence")
}

async fn entitled_plans(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM plan WHERE $1 = ANY(entitlements)")
        .bind(PAID_ADDON_ENTITLEMENT)
        .fetch_one(pool)
        .await
        .expect("count the entitled plans")
}

/// One tenant, one app, three plans (claude-code / standard / dev-unlimited) each with its own
/// active licence and api token, at schema version 0008 (before the paid add-on migration).
async fn seeded_through_0008() -> common::TestDb {
    let database = common::fresh().await;
    let pool = &database.pool;
    db::MIGRATOR
        .run_to(8, pool)
        .await
        .expect("migrate through 0008");

    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ('owner-a', 'Owner A')")
        .execute(pool)
        .await
        .expect("tenant_owner");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key)
         VALUES ($1, 'tenant-a', now(), 'owner-a')",
    )
    .bind(TENANT)
    .execute(pool)
    .await
    .expect("tenant");
    sqlx::query(
        "INSERT INTO app (id, key, name, created_at)
         VALUES ($1, 'claude-code', 'Claude Code', now())",
    )
    .bind(APP)
    .execute(pool)
    .await
    .expect("app");

    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, description, created_at,
                           rate_limit_rpm, rate_limit_burst, quota_monthly,
                           token_budget_monthly, entitlements)
         VALUES ($1, $2, 'claude-code', 'Claude Code',
                 'Paid-model calls draw from the paid-only add-on.',
                 now(), 600, 60, 1000000, 50000000,
                 ARRAY['inference-router:large']::text[])",
    )
    .bind(PLAN_CLAUDE_CODE)
    .bind(APP)
    .execute(pool)
    .await
    .expect("claude-code plan");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at,
                           rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly)
         VALUES ($1, $2, 'standard', 'Standard', now(), 600, 60, 1000000, 50000000)",
    )
    .bind(PLAN_STANDARD)
    .bind(APP)
    .execute(pool)
    .await
    .expect("standard plan");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at,
                           rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly)
         VALUES ($1, $2, 'dev-unlimited', 'Dev unlimited', now(),
                 2147483647, 2147483647, 2147483647, 2147483647)",
    )
    .bind(PLAN_DEV_UNLIMITED)
    .bind(APP)
    .execute(pool)
    .await
    .expect("dev-unlimited plan");

    sqlx::query(
        "INSERT INTO subject (id, keycloak_sub, keycloak_realm, created_at)
         VALUES ($1, '0195f48b-d000-7000-8000-000000004651', 'portal', now()),
                ($2, '0195f48b-d000-7000-8000-000000004652', 'portal', now()),
                ($3, '0195f48b-d000-7000-8000-000000004653', 'portal', now())",
    )
    .bind(SUBJECT_CLAUDE_CODE)
    .bind(SUBJECT_STANDARD)
    .bind(SUBJECT_DEV_UNLIMITED)
    .execute(pool)
    .await
    .expect("subjects");

    sqlx::query(
        "INSERT INTO license (id, subject_id, app_id, plan_id, status, starts_at, tenant_id, metadata)
         VALUES ($1, $2, $3, $4, 'active', now(), $5, '{\"tier\":\"ops\"}'::jsonb)",
    )
    .bind(LICENCE_CLAUDE_CODE)
    .bind(SUBJECT_CLAUDE_CODE)
    .bind(APP)
    .bind(PLAN_CLAUDE_CODE)
    .bind(TENANT)
    .execute(pool)
    .await
    .expect("claude-code licence");
    sqlx::query(
        "INSERT INTO license (id, subject_id, app_id, plan_id, status, starts_at, tenant_id)
         VALUES ($1, $2, $3, $4, 'active', now(), $5)",
    )
    .bind(LICENCE_STANDARD)
    .bind(SUBJECT_STANDARD)
    .bind(APP)
    .bind(PLAN_STANDARD)
    .bind(TENANT)
    .execute(pool)
    .await
    .expect("standard licence");
    sqlx::query(
        "INSERT INTO license (id, subject_id, app_id, plan_id, status, starts_at, tenant_id)
         VALUES ($1, $2, $3, $4, 'active', now(), $5)",
    )
    .bind(LICENCE_DEV_UNLIMITED)
    .bind(SUBJECT_DEV_UNLIMITED)
    .bind(APP)
    .bind(PLAN_DEV_UNLIMITED)
    .bind(TENANT)
    .execute(pool)
    .await
    .expect("dev-unlimited licence");

    sqlx::query(
        "INSERT INTO token (id, license_id, token_hash, token_type, created_at)
         VALUES ($1, $4, $7, 'api', now()),
                ($2, $5, $8, 'api', now()),
                ($3, $6, $9, 'api', now())",
    )
    .bind(TOKEN_CLAUDE_CODE)
    .bind(TOKEN_STANDARD)
    .bind(TOKEN_DEV_UNLIMITED)
    .bind(LICENCE_CLAUDE_CODE)
    .bind(LICENCE_STANDARD)
    .bind(LICENCE_DEV_UNLIMITED)
    .bind(db::tokens::hash_token(RAW_CLAUDE_CODE))
    .bind(db::tokens::hash_token(RAW_STANDARD))
    .bind(db::tokens::hash_token(RAW_DEV_UNLIMITED))
    .execute(pool)
    .await
    .expect("tokens");

    database
}

async fn plan_state(
    pool: &PgPool,
    id: Uuid,
) -> (
    String,
    Option<i32>,
    Option<i32>,
    i32,
    i32,
    bool,
    Vec<String>,
) {
    sqlx::query_as(
        "SELECT code, token_budget_monthly, quota_monthly, rate_limit_rpm, rate_limit_burst,
                revoked, entitlements
           FROM plan WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .expect("plan state")
}

type LicenceState = (
    Uuid,
    String,
    Option<i32>,
    Option<i32>,
    Option<Value>,
    Option<DateTime<Utc>>,
    DateTime<Utc>,
);

async fn licence_state(pool: &PgPool, id: Uuid) -> LicenceState {
    sqlx::query_as(
        "SELECT plan_id, status, token_budget_override, quota_override, metadata,
                metering_verified_at, updated_at
           FROM license WHERE id = $1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .expect("licence state")
}

async fn addon_rows(pool: &PgPool, license_id: Uuid) -> Vec<(String, String, i64, i64, bool)> {
    sqlx::query_as(
        "SELECT code, scope, cap_tokens, remaining_tokens, active
           FROM license_addon WHERE license_id = $1 ORDER BY code",
    )
    .bind(license_id)
    .fetch_all(pool)
    .await
    .expect("addon rows")
}

type AddonTableRow = (
    Uuid,
    Uuid,
    String,
    String,
    i64,
    i64,
    bool,
    DateTime<Utc>,
    DateTime<Utc>,
);

async fn addon_table_rows(pool: &PgPool) -> Vec<AddonTableRow> {
    sqlx::query_as(
        "SELECT id, license_id, code, scope, cap_tokens, remaining_tokens, active,
                created_at, updated_at
           FROM license_addon
          ORDER BY license_id, code",
    )
    .fetch_all(pool)
    .await
    .expect("all addon rows")
}

/// @verify=ADDON.1 — migration 0009 adds the paid add-on storage additively, grants it to no plan
/// and no licence, changes no existing plan/licence/budget value, and is idempotent: a replay
/// keeps an explicit 1,000,000,000 tokens/month grant on the claude-code licence as it is and
/// never adds one to standard or dev-unlimited.
#[tokio::test]
async fn migration_0009_adds_the_paid_addon_and_never_to_dev_unlimited() {
    let database = seeded_through_0008().await;
    let pool = &database.pool;

    assert_eq!(applied(pool).await, 8, "0001..0008 are applied");
    assert!(
        !table_exists(pool).await,
        "the paid add-on storage is absent before 0009"
    );

    let claude_plan_before = plan_state(pool, PLAN_CLAUDE_CODE).await;
    let standard_plan_before = plan_state(pool, PLAN_STANDARD).await;
    let dev_plan_before = plan_state(pool, PLAN_DEV_UNLIMITED).await;
    let claude_licence_before = licence_state(pool, LICENCE_CLAUDE_CODE).await;
    let standard_licence_before = licence_state(pool, LICENCE_STANDARD).await;
    let dev_licence_before = licence_state(pool, LICENCE_DEV_UNLIMITED).await;

    apply_0009(pool).await;

    assert!(table_exists(pool).await, "0009 adds the storage table");
    assert_eq!(
        applied(pool).await,
        8,
        "the raw migration re-run does not touch the ledger"
    );

    // The migration alone changes no plan and grants no add-on.
    assert_eq!(
        plan_state(pool, PLAN_CLAUDE_CODE).await,
        claude_plan_before,
        "the migration leaves the claude-code plan untouched"
    );
    assert!(
        addon_table_rows(pool).await.is_empty(),
        "the migration grants no add-on"
    );

    // An explicit grant: standard and dev-unlimited stay untouched; claude-code keeps every limit
    // and only gains the paid-addon entitlement appended to its existing entitlements.
    grant_paid_addon(pool).await;
    assert_eq!(
        claude_plan_before,
        (
            "claude-code".to_owned(),
            Some(50_000_000),
            Some(1_000_000),
            600,
            60,
            false,
            vec!["inference-router:large".to_owned()],
        )
    );
    assert_eq!(
        plan_state(pool, PLAN_CLAUDE_CODE).await,
        (
            "claude-code".to_owned(),
            Some(50_000_000),
            Some(1_000_000),
            600,
            60,
            false,
            vec![
                "inference-router:large".to_owned(),
                PAID_ADDON_ENTITLEMENT.to_owned(),
            ],
        ),
        "the claude-code plan keeps its limits and gains the paid-addon entitlement"
    );
    assert_eq!(
        plan_state(pool, PLAN_STANDARD).await,
        standard_plan_before,
        "the standard plan is untouched"
    );
    assert_eq!(
        plan_state(pool, PLAN_DEV_UNLIMITED).await,
        dev_plan_before,
        "the dev-unlimited plan is untouched"
    );

    // No existing licence column changes (including overrides and budgets).
    assert_eq!(
        licence_state(pool, LICENCE_CLAUDE_CODE).await,
        claude_licence_before
    );
    assert_eq!(
        licence_state(pool, LICENCE_STANDARD).await,
        standard_licence_before
    );
    assert_eq!(
        licence_state(pool, LICENCE_DEV_UNLIMITED).await,
        dev_licence_before
    );

    // Only the claude-code licence carries the paid-only add-on at 1,000,000,000 tokens/month.
    assert_eq!(
        addon_rows(pool, LICENCE_CLAUDE_CODE).await,
        vec![(
            "paid-addon".to_owned(),
            "paid".to_owned(),
            PAID_ADDON_CAP,
            PAID_ADDON_CAP,
            true,
        )]
    );
    assert!(
        addon_rows(pool, LICENCE_STANDARD).await.is_empty(),
        "the standard licence carries no paid add-on"
    );
    assert!(
        addon_rows(pool, LICENCE_DEV_UNLIMITED).await.is_empty(),
        "the dev-unlimited licence carries no paid add-on"
    );

    // Second run changes nothing.
    let plans_after_first = (
        plan_state(pool, PLAN_CLAUDE_CODE).await,
        plan_state(pool, PLAN_STANDARD).await,
        plan_state(pool, PLAN_DEV_UNLIMITED).await,
    );
    let licences_after_first = (
        licence_state(pool, LICENCE_CLAUDE_CODE).await,
        licence_state(pool, LICENCE_STANDARD).await,
        licence_state(pool, LICENCE_DEV_UNLIMITED).await,
    );
    let addons_after_first = addon_table_rows(pool).await;
    assert_eq!(addons_after_first.len(), 1, "one add-on row in total");

    apply_0009(pool).await;

    assert_eq!(
        (
            plan_state(pool, PLAN_CLAUDE_CODE).await,
            plan_state(pool, PLAN_STANDARD).await,
            plan_state(pool, PLAN_DEV_UNLIMITED).await,
        ),
        plans_after_first,
        "the second run changes no plan"
    );
    assert_eq!(
        (
            licence_state(pool, LICENCE_CLAUDE_CODE).await,
            licence_state(pool, LICENCE_STANDARD).await,
            licence_state(pool, LICENCE_DEV_UNLIMITED).await,
        ),
        licences_after_first,
        "the second run changes no licence"
    );
    assert_eq!(
        addon_table_rows(pool).await,
        addons_after_first,
        "the second run changes nothing"
    );
    assert_eq!(addon_rows(pool, LICENCE_CLAUDE_CODE).await.len(), 1);
}

/// @verify=ADDON.2 — the granted claude-code plan carries the paid-addon entitlement, dev-unlimited
/// and its licences carry none, and a licence without the entitlement shows no paid add-on.
#[tokio::test]
async fn the_claude_code_plan_carries_the_paid_addon_entitlement() {
    let database = seeded_through_0008().await;
    let pool = &database.pool;
    apply_0009(pool).await;
    grant_paid_addon(pool).await;

    let plans = catalogue_plans::list_plans(pool, Some(APP), None)
        .await
        .expect("list plans");
    let claude = plans
        .iter()
        .find(|plan| plan.code == "claude-code")
        .expect("claude-code plan");
    assert!(
        claude
            .entitlements
            .contains(&PAID_ADDON_ENTITLEMENT.to_owned()),
        "the claude-code plan carries the paid-addon entitlement: {:?}",
        claude.entitlements
    );
    let dev = plans
        .iter()
        .find(|plan| plan.code == "dev-unlimited")
        .expect("dev-unlimited plan");
    assert!(
        !dev.entitlements
            .iter()
            .any(|entitlement| entitlement.contains("paid-addon")),
        "dev-unlimited carries no paid-addon entitlement: {:?}",
        dev.entitlements
    );
    let standard = plans
        .iter()
        .find(|plan| plan.code == "standard")
        .expect("standard plan");
    assert!(
        !standard
            .entitlements
            .iter()
            .any(|entitlement| entitlement.contains("paid-addon")),
        "standard carries no paid-addon entitlement: {:?}",
        standard.entitlements
    );

    let app = router::router(state(pool.clone()));

    // The claude-code licence introspects with the paid add-on.
    let (status, body) = post_introspect(app.clone(), RAW_CLAUDE_CODE).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "claude-code");
    assert!(
        body["plan"]["entitlements"]
            .as_array()
            .expect("plan entitlements")
            .iter()
            .any(|value| value == PAID_ADDON_ENTITLEMENT),
        "{body}"
    );
    assert_eq!(
        body["addons"].as_array().expect("addons array").len(),
        1,
        "{body}"
    );
    assert_eq!(body["addons"][0]["code"], "paid-addon");

    // The dev-unlimited licence carries no entitlement and no add-on.
    let (status, body) = post_introspect(app.clone(), RAW_DEV_UNLIMITED).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "dev-unlimited");
    assert!(
        !body["plan"]["entitlements"]
            .as_array()
            .expect("plan entitlements")
            .iter()
            .any(|value| value
                .as_str()
                .is_some_and(|text| text.contains("paid-addon"))),
        "{body}"
    );
    assert_eq!(body["addons"], json!([]), "{body}");

    // A licence without the entitlement shows no paid add-on.
    let (status, body) = post_introspect(app, RAW_STANDARD).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "standard");
    assert_eq!(body["addons"], json!([]), "{body}");

    assert!(addon_rows(pool, LICENCE_DEV_UNLIMITED).await.is_empty());
    assert!(addon_rows(pool, LICENCE_STANDARD).await.is_empty());
}

// ---------------------------------------------------------------------------------------------
// Billing stub for ADDON.3: records every call, serves the budget list, quota check and pushes.
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
struct Call {
    method: &'static str,
    path: &'static str,
    body: Option<Value>,
}

#[derive(Clone)]
struct Stub {
    calls: Arc<Mutex<Vec<Call>>>,
    /// The exact bytes of every `POST /api/budget` body.
    raw_budgets: Arc<Mutex<Vec<String>>>,
    budget_rows: Arc<Mutex<Vec<Value>>>,
    quota_monthly: Arc<Mutex<Value>>,
}

impl Stub {
    fn new(budget_rows: Vec<Value>, quota_monthly: Value) -> Self {
        Self {
            calls: Arc::new(Mutex::new(Vec::new())),
            raw_budgets: Arc::new(Mutex::new(Vec::new())),
            budget_rows: Arc::new(Mutex::new(budget_rows)),
            quota_monthly: Arc::new(Mutex::new(quota_monthly)),
        }
    }

    fn calls(&self) -> Vec<Call> {
        self.calls.lock().expect("stub lock").clone()
    }

    fn sorted_raw_budgets(&self) -> Vec<String> {
        let mut raw = self.raw_budgets.lock().expect("stub lock").clone();
        raw.sort();
        raw
    }
}

fn record(stub: &Stub, method: &'static str, path: &'static str, body: Option<Value>) {
    stub.calls
        .lock()
        .expect("stub lock")
        .push(Call { method, path, body });
}

async fn budget_push(AxumState(stub): AxumState<Stub>, raw: Bytes) -> StatusCode {
    let Ok(body) = serde_json::from_slice::<Value>(&raw) else {
        return StatusCode::UNPROCESSABLE_ENTITY;
    };
    stub.raw_budgets
        .lock()
        .expect("stub lock")
        .push(String::from_utf8(raw.to_vec()).expect("a JSON body is UTF-8"));
    record(&stub, "POST", "/api/budget", Some(body));
    StatusCode::OK
}

async fn quota_push(AxumState(stub): AxumState<Stub>, Json(body): Json<Value>) -> StatusCode {
    record(&stub, "POST", "/api/quota/config", Some(body));
    StatusCode::CREATED
}

async fn budget_list(AxumState(stub): AxumState<Stub>, Path(_tenant): Path<String>) -> Json<Value> {
    record(&stub, "GET", "/api/budget/list", None);
    let rows = stub.budget_rows.lock().expect("stub lock").clone();
    Json(json!({"data": rows}))
}

async fn quota_check(AxumState(stub): AxumState<Stub>) -> Json<Value> {
    record(&stub, "GET", "/api/quota/check", None);
    let quota = stub.quota_monthly.lock().expect("stub lock").clone();
    Json(json!({"data": {"quota_monthly": quota}}))
}

async fn start_stub(stub: Stub) -> String {
    let app = Router::new()
        .route("/api/budget", route_post(budget_push))
        .route("/api/quota/config", route_post(quota_push))
        .route("/api/budget/list/{tenant}", get(budget_list))
        .route("/api/quota/check", get(quota_check))
        .with_state(stub);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    format!("http://{address}")
}

fn metering_for(base: &str) -> MeteringProvisioner {
    MeteringProvisioner::new(base, None).expect("metering provisioner")
}

fn license_of(call: &Call) -> Option<&str> {
    call.body
        .as_ref()
        .and_then(|body| body["license_id"].as_str())
}

/// The row billing holds for a covered licence: an ACTIVE monthly `license_sync` shared budget
/// (no paid-only scope).
fn covered_budget(license_id: Uuid, tokens: i64) -> Value {
    json!({
        "id": Uuid::from_u128(license_id.as_u128() + 0x2000).to_string(),
        "license_id": license_id.to_string(),
        "source": "license_sync",
        "active": true,
        "period": "monthly",
        "budget_tokens": tokens,
    })
}

/// @verify=ADDON.3 — provisioning and reconciling push the paid add-on as its own paid-only
/// budget row at 1,000,000,000 tokens/month, beside an unchanged shared licence budget; a
/// licence with no paid add-on pushes no paid-only row.
#[tokio::test]
async fn the_paid_addon_pushes_a_separate_paid_only_budget_scope() {
    let database = seeded_through_0008().await;
    let pool = &database.pool;
    apply_0009(pool).await;
    grant_paid_addon(pool).await;

    let claude_id = LICENCE_CLAUDE_CODE.to_string();
    let standard_id = LICENCE_STANDARD.to_string();

    // --- provision ---
    let stub = Stub::new(Vec::new(), Value::Null);
    let base = start_stub(stub.clone()).await;
    let provisioner = metering_for(&base);

    provisioner
        .provision(
            pool,
            LICENCE_CLAUDE_CODE,
            TENANT,
            PLAN_CLAUDE_CODE,
            Some(APP),
        )
        .await
        .expect("claude-code licence provisioned");
    provisioner
        .provision(pool, LICENCE_STANDARD, TENANT, PLAN_STANDARD, Some(APP))
        .await
        .expect("standard licence provisioned");

    let calls = stub.calls();
    let budget_posts: Vec<&Call> = calls
        .iter()
        .filter(|call| call.method == "POST" && call.path == "/api/budget")
        .collect();

    let claude_posts: Vec<&Call> = budget_posts
        .iter()
        .copied()
        .filter(|call| license_of(call) == Some(claude_id.as_str()))
        .collect();
    assert_eq!(
        claude_posts.len(),
        2,
        "shared + paid-only: {budget_posts:?}"
    );

    let shared = claude_posts
        .iter()
        .find(|call| call.body.as_ref().expect("body").get("scope").is_none())
        .expect("a shared licence budget row");
    assert_eq!(
        shared.body,
        Some(json!({
            "tenant_id": TENANT.to_string(),
            "license_id": claude_id.clone(),
            "budget_tokens": 50_000_000,
            "period": "monthly",
            "source": "license_sync",
        })),
        "the shared licence budget row is unchanged"
    );

    let paid_only = claude_posts
        .iter()
        .find(|call| {
            call.body
                .as_ref()
                .expect("body")
                .get("scope")
                .and_then(Value::as_str)
                == Some("paid_only")
        })
        .expect("a paid-only add-on budget row");
    assert_eq!(
        paid_only.body,
        Some(json!({
            "tenant_id": TENANT.to_string(),
            "license_id": claude_id.clone(),
            "budget_tokens": PAID_ADDON_CAP,
            "period": "monthly",
            "source": "license_sync",
            "scope": "paid_only",
        })),
        "the paid-only row carries the 1,000,000,000 tokens/month add-on cap"
    );

    let standard_posts: Vec<&Call> = budget_posts
        .iter()
        .copied()
        .filter(|call| license_of(call) == Some(standard_id.as_str()))
        .collect();
    assert_eq!(
        standard_posts.len(),
        1,
        "a licence with no paid add-on pushes only its shared budget: {budget_posts:?}"
    );
    assert!(
        standard_posts
            .iter()
            .all(|call| call.body.as_ref().expect("body").get("scope").is_none()),
        "a licence with no paid add-on pushes no paid-only row"
    );

    // --- reconcile ---
    sqlx::query("UPDATE license SET metering_verified_at = NULL, updated_at = now()")
        .execute(pool)
        .await
        .expect("clear the verification stamps");

    let reconcile_stub = Stub::new(
        vec![
            covered_budget(LICENCE_CLAUDE_CODE, 50_000_000),
            covered_budget(LICENCE_STANDARD, 50_000_000),
        ],
        json!(1_000_000),
    );
    let reconcile_base = start_stub(reconcile_stub.clone()).await;
    let outcome = run_with(
        Some(database.url.clone()),
        Settings {
            limit: 500,
            revalidate: false,
            force_plan_quota: false,
            dry_run: false,
            license_id: None,
            actor: "test-paid-addon".to_owned(),
        },
        Some(metering_for(&reconcile_base)),
    )
    .await;
    assert_eq!(outcome.code, 0, "reconcile outcome: {}", outcome.payload);

    let reconcile_calls = reconcile_stub.calls();
    let reconcile_posts: Vec<&Call> = reconcile_calls
        .iter()
        .filter(|call| call.method == "POST" && call.path == "/api/budget")
        .collect();

    let reconcile_paid_only: Vec<&Call> = reconcile_posts
        .iter()
        .copied()
        .filter(|call| {
            call.body
                .as_ref()
                .expect("body")
                .get("scope")
                .and_then(Value::as_str)
                == Some("paid_only")
        })
        .collect();
    assert_eq!(
        reconcile_paid_only.len(),
        1,
        "exactly one paid-only row pushed by reconcile: {reconcile_posts:?}"
    );
    let pushed = reconcile_paid_only[0];
    assert_eq!(license_of(pushed), Some(claude_id.as_str()));
    assert_eq!(
        pushed.body,
        Some(json!({
            "tenant_id": TENANT.to_string(),
            "license_id": claude_id.clone(),
            "budget_tokens": PAID_ADDON_CAP,
            "period": "monthly",
            "source": "license_sync",
            "scope": "paid_only",
        }))
    );
    assert!(
        reconcile_posts.iter().all(|call| {
            license_of(call) != Some(claude_id.as_str())
                || call.body.as_ref().expect("body").get("scope").is_some()
        }),
        "the covered shared licence budget row is not re-pushed: {reconcile_posts:?}"
    );
    assert!(
        reconcile_posts
            .iter()
            .all(|call| license_of(call) != Some(standard_id.as_str())),
        "the licence without the add-on pushes no paid-only or shared row: {reconcile_posts:?}"
    );
}

/// @verify=ADDON.4 — POST /license/introspect returns the paid add-on in `addons` with scope,
/// cap, remaining and active state while `plan.token_budget_monthly` keeps the local shared
/// budget; a licence without the add-on returns an empty `addons` array.
#[tokio::test]
async fn introspection_exposes_the_paid_addon_and_the_local_budget_separately() {
    let database = seeded_through_0008().await;
    let pool = &database.pool;
    apply_0009(pool).await;
    grant_paid_addon(pool).await;

    sqlx::query(
        "UPDATE license_addon
            SET remaining_tokens = 600000000, updated_at = now()
          WHERE license_id = $1 AND code = 'paid-addon'",
    )
    .bind(LICENCE_CLAUDE_CODE)
    .execute(pool)
    .await
    .expect("seed the paid add-on's remaining tokens");

    let app = router::router(state(pool.clone()));

    let (status, body) = post_introspect(app.clone(), RAW_CLAUDE_CODE).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "claude-code");
    assert_eq!(
        body["plan"]["token_budget_monthly"],
        json!(50_000_000),
        "plan.token_budget_monthly still reports the local shared budget"
    );
    let addons = body["addons"].as_array().expect("addons array");
    assert_eq!(addons.len(), 1, "{body}");
    assert_eq!(addons[0]["code"], "paid-addon");
    assert_eq!(addons[0]["name"], "paid-addon");
    assert_eq!(addons[0]["scope"], "paid");
    assert_eq!(addons[0]["cap_tokens"], json!(PAID_ADDON_CAP));
    assert_eq!(addons[0]["remaining_tokens"], json!(600_000_000_i64));
    assert_eq!(addons[0]["active"], true);

    let (status, body) = post_introspect(app, RAW_STANDARD).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "standard");
    assert_eq!(
        body["plan"]["token_budget_monthly"],
        json!(50_000_000),
        "the local shared budget stays on plan"
    );
    assert_eq!(
        body["addons"],
        json!([]),
        "a licence without the add-on returns []"
    );
}

/// Migration 0009 grants nothing: on a database holding claude-code, standard, dev-unlimited,
/// unlimited and overridden licences no licence has an add-on, no plan has the entitlement, every
/// plan and licence column is what it was, and a replay changes nothing.
#[tokio::test]
async fn migration_0009_grants_the_paid_addon_to_no_plan_and_no_licence() {
    let database = seeded_through_0008().await;
    let pool = &database.pool;
    seed_unlimited_and_overridden(pool).await;

    let before = plans_and_licences(pool).await;
    assert_eq!(before.len(), 9, "four plans and five licences");

    for run in ["first run", "replay"] {
        apply_0009(pool).await;
        assert!(table_exists(pool).await, "{run}: the storage exists");
        assert_eq!(
            addon_table_rows(pool).await,
            Vec::new(),
            "{run}: no licence has an add-on"
        );
        assert_eq!(
            entitled_plans(pool).await,
            0,
            "{run}: no plan has the entitlement"
        );
        assert_eq!(
            plans_and_licences(pool).await,
            before,
            "{run}: no plan or licence column changes"
        );
    }
}

/// With no add-on, provisioning and reconcile push only the shared licence budget, byte for byte
/// the five-field body, for every kind of licence, and neither creates an add-on.
#[tokio::test]
async fn without_an_addon_only_the_unchanged_shared_budget_is_pushed() {
    let database = seeded_through_0008().await;
    let pool = &database.pool;
    seed_unlimited_and_overridden(pool).await;
    apply_0009(pool).await;

    let licences = [
        (LICENCE_CLAUDE_CODE, PLAN_CLAUDE_CODE, 50_000_000),
        (LICENCE_STANDARD, PLAN_STANDARD, 50_000_000),
        (LICENCE_DEV_UNLIMITED, PLAN_DEV_UNLIMITED, 2_147_483_647),
        (
            LICENCE_UNLIMITED,
            PLAN_UNLIMITED,
            UNLIMITED_TOKEN_BUDGET_CAP,
        ),
        (LICENCE_OVERRIDDEN, PLAN_CLAUDE_CODE, 7_000_000),
    ];
    let mut expected: Vec<String> = licences
        .iter()
        .map(|(licence, _, budget)| {
            json!({
                "tenant_id": TENANT.to_string(),
                "license_id": licence.to_string(),
                "budget_tokens": budget,
                "period": "monthly",
                "source": "license_sync",
            })
            .to_string()
        })
        .collect();
    expected.sort();

    let stub = Stub::new(Vec::new(), Value::Null);
    let provisioner = metering_for(&start_stub(stub.clone()).await);
    for (licence, plan, _) in licences {
        provisioner
            .provision(pool, licence, TENANT, plan, Some(APP))
            .await
            .expect("licence provisioned");
    }
    assert_eq!(stub.sorted_raw_budgets(), expected, "provision");

    sqlx::query("UPDATE license SET metering_verified_at = NULL, updated_at = now()")
        .execute(pool)
        .await
        .expect("clear the verification stamps");
    let reconcile_stub = Stub::new(Vec::new(), Value::Null);
    let outcome = run_with(
        Some(database.url.clone()),
        Settings {
            limit: 500,
            revalidate: false,
            force_plan_quota: false,
            dry_run: false,
            license_id: None,
            actor: "test-paid-addon".to_owned(),
        },
        Some(metering_for(&start_stub(reconcile_stub.clone()).await)),
    )
    .await;
    assert_eq!(outcome.code, 0, "reconcile outcome: {}", outcome.payload);
    assert_eq!(reconcile_stub.sorted_raw_budgets(), expected, "reconcile");

    assert_eq!(
        addon_table_rows(pool).await,
        Vec::new(),
        "neither path creates an add-on"
    );
    assert_eq!(entitled_plans(pool).await, 0);
}

/// Introspection answers an empty `addons` for every licence after the migration, and a grant to
/// one licence shows on that licence only, not on another licence of the same plan.
#[tokio::test]
async fn introspection_shows_no_addon_until_one_licence_is_granted_it() {
    let database = seeded_through_0008().await;
    let pool = &database.pool;
    seed_unlimited_and_overridden(pool).await;
    apply_0009(pool).await;
    let app = router::router(state(pool.clone()));

    for raw in [
        RAW_CLAUDE_CODE,
        RAW_STANDARD,
        RAW_DEV_UNLIMITED,
        RAW_UNLIMITED,
        RAW_OVERRIDDEN,
    ] {
        let (status, body) = post_introspect(app.clone(), raw).await;
        assert_eq!(status, StatusCode::OK, "{raw}: {body}");
        assert_eq!(body["active"], true, "{raw}: {body}");
        assert_eq!(body["addons"], json!([]), "{raw}: {body}");
    }

    grant_paid_addon(pool).await;

    let (_, granted) = post_introspect(app.clone(), RAW_CLAUDE_CODE).await;
    assert_eq!(granted["addons"][0]["code"], "paid-addon", "{granted}");
    let (_, same_plan) = post_introspect(app, RAW_OVERRIDDEN).await;
    assert_eq!(same_plan["plan"]["code"], "claude-code", "{same_plan}");
    assert_eq!(same_plan["addons"], json!([]), "{same_plan}");
}
