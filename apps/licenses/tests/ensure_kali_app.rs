//! `ensure-kali-app` against a real Postgres built by `common`: the `kali` app and its
//! `kali-mcp` plan are created insert-if-absent on the post-0007 schema, a re-run writes nothing,
//! and a missing DATABASE_URL refuses with exit 2.

use crate::common;

use std::process::Command;

use conveyor_licenses::commands::ensure_kali_app;
use conveyor_licenses::db;
use sqlx::PgPool;
use uuid::Uuid;

/// `(id, name, description, audience)`.
type AppQueryRow = (Uuid, String, Option<String>, String);
/// `(id, name, description, rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly, region_id)`.
type PlanQueryRow = (
    Uuid,
    String,
    Option<String>,
    i32,
    i32,
    Option<i32>,
    Option<i32>,
    Option<Uuid>,
);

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
    db
}

async fn app_row(pool: &PgPool) -> Option<AppQueryRow> {
    sqlx::query_as("SELECT id, name, description, audience FROM app WHERE key = 'kali'")
        .fetch_optional(pool)
        .await
        .expect("read app")
}

async fn plan_row(pool: &PgPool, app_id: Uuid) -> Option<PlanQueryRow> {
    sqlx::query_as(
        "SELECT id, name, description, rate_limit_rpm, rate_limit_burst,
                quota_monthly, token_budget_monthly, region_id
           FROM plan WHERE app_id = $1 AND code = 'kali-mcp' AND region_id IS NULL",
    )
    .bind(app_id)
    .fetch_optional(pool)
    .await
    .expect("read plan")
}

async fn plan_count(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM plan WHERE code = 'kali-mcp'")
        .fetch_one(pool)
        .await
        .expect("count plans")
}

/// @verify=EKA-1.1
#[tokio::test]
async fn fresh_ensure_creates_app_and_plan() {
    let db = seeded().await;
    let outcome = ensure_kali_app::run(&db.pool).await;
    assert_eq!(outcome.code, 0, "stderr={}", outcome.stderr);

    let (app_id, name, description, audience) = app_row(&db.pool).await.expect("kali app exists");
    assert_eq!(name, ensure_kali_app::APP_NAME);
    assert_eq!(
        description.as_deref(),
        Some(ensure_kali_app::APP_DESCRIPTION)
    );
    assert_eq!(audience, "automation");
    let issuers: Vec<String> =
        sqlx::query_scalar("SELECT owner_key FROM app_issuer WHERE app_id = $1 ORDER BY owner_key")
            .bind(app_id)
            .fetch_all(&db.pool)
            .await
            .expect("read issuers");
    assert_eq!(issuers, vec!["platform".to_owned()]);

    let (plan_id, plan_name, plan_description, rpm, burst, quota, token_budget, region) =
        plan_row(&db.pool, app_id)
            .await
            .expect("kali-mcp plan exists");
    assert_eq!(plan_name, ensure_kali_app::PLAN_NAME);
    assert_eq!(
        plan_description.as_deref(),
        Some(ensure_kali_app::PLAN_DESCRIPTION)
    );
    assert_eq!(rpm, 120);
    assert_eq!(burst, 10);
    assert_eq!(quota, None, "NULL quota_monthly means unlimited");
    assert_eq!(
        token_budget, None,
        "NULL token_budget_monthly means unlimited"
    );
    assert_eq!(region, None, "default region plan");

    assert!(
        outcome
            .stdout
            .contains(&format!("created app 'kali' ({app_id})")),
        "stdout={}",
        outcome.stdout
    );
    assert!(
        outcome
            .stdout
            .contains(&format!("created plan kali/kali-mcp ({plan_id})")),
        "stdout={}",
        outcome.stdout
    );
}

/// @verify=EKA-1.2
#[tokio::test]
async fn rerun_reports_existing_and_keeps_ids() {
    let db = seeded().await;
    let first = ensure_kali_app::run(&db.pool).await;
    assert_eq!(first.code, 0, "stderr={}", first.stderr);
    let (app_id, ..) = app_row(&db.pool).await.expect("kali app exists");
    let (plan_id, ..) = plan_row(&db.pool, app_id).await.expect("plan exists");

    let second = ensure_kali_app::run(&db.pool).await;
    assert_eq!(second.code, 0, "stderr={}", second.stderr);
    assert!(
        second.stdout.contains(&format!(
            "app 'kali' already exists ({app_id}); nothing to do"
        )),
        "stdout={}",
        second.stdout
    );
    assert!(
        second.stdout.contains(&format!(
            "plan kali/kali-mcp already exists ({plan_id}); nothing to do"
        )),
        "stdout={}",
        second.stdout
    );

    let app_count: i64 = sqlx::query_scalar("SELECT count(*) FROM app WHERE key = 'kali'")
        .fetch_one(&db.pool)
        .await
        .expect("count apps");
    assert_eq!(app_count, 1);
    assert_eq!(plan_count(&db.pool).await, 1);
    let (again_app, ..) = app_row(&db.pool).await.expect("kali app exists");
    assert_eq!(again_app, app_id);
}

/// @verify=EKA-1.3
#[tokio::test]
async fn existing_app_missing_plan_creates_only_the_plan() {
    let db = seeded().await;
    let app_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app (key, name, description, audience) \
         VALUES ('kali', 'Kali MCP', 'pre-existing', 'automation') RETURNING id",
    )
    .fetch_one(&db.pool)
    .await
    .expect("insert app");

    let outcome = ensure_kali_app::run(&db.pool).await;
    assert_eq!(outcome.code, 0, "stderr={}", outcome.stderr);
    assert!(
        outcome.stdout.contains(&format!(
            "app 'kali' already exists ({app_id}); nothing to do"
        )),
        "stdout={}",
        outcome.stdout
    );
    let (plan_id, ..) = plan_row(&db.pool, app_id).await.expect("plan exists");
    assert!(
        outcome
            .stdout
            .contains(&format!("created plan kali/kali-mcp ({plan_id})")),
        "stdout={}",
        outcome.stdout
    );
    assert_eq!(plan_count(&db.pool).await, 1);
}

/// @verify=EKA-1.4
#[tokio::test]
async fn missing_database_url_refuses_with_exit_two() {
    for env_url in [None, Some("   ")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"));
        command.env_clear().args(["ensure-kali-app"]);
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
        assert!(
            String::from_utf8_lossy(&output.stdout).trim().is_empty(),
            "no row lines are printed on refusal"
        );
    }

    let db = seeded().await;
    let app_after = app_row(&db.pool).await;
    assert!(app_after.is_none(), "no app row is created by a refusal");
}

/// @verify=EKA-1.5
#[tokio::test]
async fn binary_exposes_ensure_kali_app_subcommand() {
    let help = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .args(["ensure-kali-app", "--help"])
        .output()
        .expect("run the binary");
    assert_eq!(help.status.code(), Some(0));
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(
        help_text.contains("ensure-kali-app"),
        "help does not name the subcommand: {help_text}"
    );

    let db = seeded().await;
    let output = Command::new(env!("CARGO_BIN_EXE_conveyor-licenses"))
        .env_clear()
        .env("DATABASE_URL", &db.url)
        .args(["ensure-kali-app"])
        .output()
        .expect("run the binary");
    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("created app 'kali'"), "stdout={stdout}");
    assert!(
        stdout.contains("created plan kali/kali-mcp"),
        "stdout={stdout}"
    );
}
