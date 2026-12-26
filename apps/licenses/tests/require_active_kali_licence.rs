//! `require-active-kali-licence` against a real Postgres built by `common`: an active kali
//! licence for subject `svc-kali-mcp` passes, a missing, revoked or expired one refuses with
//! exit 1 and writes nothing, and a missing DATABASE_URL refuses with exit 2.

use crate::common;

use std::process::Command;

use conveyor_licenses::commands::require_active_kali_licence::{self, REFUSAL_MESSAGE, SUBJECT};
use conveyor_licenses::commands::{ensure_kali_app, provision_service_token};
use conveyor_licenses::db;
use conveyor_licenses::db::tenants_crud::{EnsureTenant, ensure_tenant};
use sqlx::PgPool;
use uuid::Uuid;

async fn seeded() -> common::TestDb {
    let db = common::fresh().await;
    db::migrate(&db.pool).await.expect("migrate");
    sqlx::query(
        "INSERT INTO tenant_owner (key, display_name) VALUES ('platform', 'platform') \
         ON CONFLICT (key) DO NOTHING",
    )
    .execute(&db.pool)
    .await
    .expect("tenant_owner");
    let outcome = ensure_kali_app::run(&db.pool).await;
    assert_eq!(outcome.code, 0, "stderr={}", outcome.stderr);
    db
}

async fn ensure_service_tenant(pool: &PgPool) -> Uuid {
    ensure_tenant(
        pool,
        &EnsureTenant {
            id: provision_service_token::default_tenant_id(SUBJECT),
            name: "svc-kali-mcp",
            keycloak_realm: None,
            kind: Some("service"),
            cost_centre: None,
            budget_currency: None,
            owner_key: "platform",
        },
    )
    .await
    .expect("ensure service tenant")
    .id
}

async fn insert_subject(pool: &PgPool) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO subject (keycloak_sub, keycloak_realm) VALUES ($1, 'service') RETURNING id",
    )
    .bind(SUBJECT)
    .fetch_one(pool)
    .await
    .expect("insert subject")
}

async fn app_and_plan(pool: &PgPool) -> (Uuid, Uuid) {
    let app: Uuid = sqlx::query_scalar("SELECT id FROM app WHERE key = 'kali'")
        .fetch_one(pool)
        .await
        .expect("kali app");
    let plan: Uuid = sqlx::query_scalar(
        "SELECT id FROM plan WHERE app_id = $1 AND code = 'kali-mcp' AND region_id IS NULL",
    )
    .bind(app)
    .fetch_one(pool)
    .await
    .expect("kali-mcp plan");
    (app, plan)
}

async fn insert_licence(pool: &PgPool, tenant_id: Uuid, status: &str, expired: bool) -> Uuid {
    let subject = insert_subject(pool).await;
    let (app, plan) = app_and_plan(pool).await;
    let expires = if expired {
        "now() - interval '1 hour'"
    } else {
        "NULL"
    };
    let sql = format!(
        "INSERT INTO license (tenant_id, app_id, plan_id, subject_id, status, starts_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, now(), {expires}) RETURNING id"
    );
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .bind(app)
        .bind(plan)
        .bind(subject)
        .bind(status)
        .fetch_one(pool)
        .await
        .expect("insert licence")
}

async fn licence_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM license")
        .fetch_one(pool)
        .await
        .expect("count licences")
}

async fn token_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM token")
        .fetch_one(pool)
        .await
        .expect("count tokens")
}

fn expected_refusal() -> String {
    format!("{REFUSAL_MESSAGE}\n")
}

/// @verify=RAK-1.1
#[tokio::test]
async fn active_licence_passes_with_its_id() {
    let db = seeded().await;
    let tenant = ensure_service_tenant(&db.pool).await;
    let licence = insert_licence(&db.pool, tenant, "active", false).await;

    let outcome = require_active_kali_licence::run(&db.pool).await;
    assert_eq!(outcome.code, 0, "stderr={}", outcome.stderr);
    assert_eq!(outcome.stderr, "");
    assert_eq!(
        outcome.stdout,
        format!("active kali licence present ({licence}); proceeding with idempotent check\n")
    );
}

/// @verify=RAK-1.2
#[tokio::test]
async fn missing_licence_refuses_without_writing() {
    // No app, no subject, no licence at all.
    let db = seeded().await;
    sqlx::query("DELETE FROM plan")
        .execute(&db.pool)
        .await
        .expect("clear plans");
    sqlx::query("DELETE FROM app")
        .execute(&db.pool)
        .await
        .expect("clear apps");
    let outcome = require_active_kali_licence::run(&db.pool).await;
    assert_eq!(outcome.code, 1);
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, expected_refusal());
    let apps: i64 = sqlx::query_scalar("SELECT count(*) FROM app")
        .fetch_one(&db.pool)
        .await
        .expect("count apps");
    let subjects: i64 = sqlx::query_scalar("SELECT count(*) FROM subject")
        .fetch_one(&db.pool)
        .await
        .expect("count subjects");
    assert_eq!(apps, 0);
    assert_eq!(subjects, 0);
    assert_eq!(licence_count(&db.pool).await, 0);
    assert_eq!(token_count(&db.pool).await, 0);

    // App and subject present, no licence.
    let db = seeded().await;
    let _tenant = ensure_service_tenant(&db.pool).await;
    let _subject = insert_subject(&db.pool).await;
    let outcome = require_active_kali_licence::run(&db.pool).await;
    assert_eq!(outcome.code, 1);
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, expected_refusal());
    assert_eq!(licence_count(&db.pool).await, 0);
    assert_eq!(token_count(&db.pool).await, 0);
}

/// @verify=RAK-1.3
#[tokio::test]
async fn expired_and_revoked_licences_are_refused() {
    // Expired-but-still-active row: the reference's find_active_license expires it and refuses.
    let db = seeded().await;
    let tenant = ensure_service_tenant(&db.pool).await;
    let expired = insert_licence(&db.pool, tenant, "active", true).await;
    let outcome = require_active_kali_licence::run(&db.pool).await;
    assert_eq!(outcome.code, 1);
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, expected_refusal());
    let status: String = sqlx::query_scalar("SELECT status FROM license WHERE id = $1")
        .bind(expired)
        .fetch_one(&db.pool)
        .await
        .expect("read status");
    assert_eq!(
        status, "expired",
        "the stale active row is expired, as the reference find_active_license does"
    );
    assert_eq!(licence_count(&db.pool).await, 1, "no new licence minted");
    assert_eq!(token_count(&db.pool).await, 0, "no token minted");

    // Revoked row is never active.
    let db = seeded().await;
    let tenant = ensure_service_tenant(&db.pool).await;
    let revoked = insert_licence(&db.pool, tenant, "revoked", false).await;
    let outcome = require_active_kali_licence::run(&db.pool).await;
    assert_eq!(outcome.code, 1);
    assert_eq!(outcome.stdout, "");
    assert_eq!(outcome.stderr, expected_refusal());
    let status: String = sqlx::query_scalar("SELECT status FROM license WHERE id = $1")
        .bind(revoked)
        .fetch_one(&db.pool)
        .await
        .expect("read status");
    assert_eq!(status, "revoked");
    assert_eq!(licence_count(&db.pool).await, 1);
    assert_eq!(token_count(&db.pool).await, 0);
}

/// @verify=RAK-1.4
#[tokio::test]
async fn missing_database_url_refuses_with_exit_two() {
    for env_url in [None, Some("   ")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"));
        command.env_clear().args(["require-active-kali-licence"]);
        if let Some(url) = env_url {
            command.env("DATABASE_URL", url);
        }
        let output = command.output().expect("run the binary");
        assert_eq!(output.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("ERROR: DATABASE_URL is required"),
            "stderr={stderr}"
        );
    }
}

/// @verify=RAK-1.5
#[tokio::test]
async fn binary_exposes_require_active_kali_licence_subcommand() {
    let help = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .args(["require-active-kali-licence", "--help"])
        .output()
        .expect("run the binary");
    assert_eq!(help.status.code(), Some(0));
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("require-active-kali-licence"),
        "help does not name the subcommand: {help_text}"
    );

    let db = seeded().await;
    let tenant = ensure_service_tenant(&db.pool).await;
    let licence = insert_licence(&db.pool, tenant, "active", false).await;
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .env("DATABASE_URL", &db.url)
        .args(["require-active-kali-licence"])
        .output()
        .expect("run the binary");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains(&format!(
            "active kali licence present ({licence}); proceeding with idempotent check"
        )),
        "stdout={stdout}"
    );
}
