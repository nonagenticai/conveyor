//! `seed-apps` against a real Postgres built by `common`: a fresh database (schema, no rows)
//! gains the `conveyor` app with its standard plan and issuer, and a re-run writes nothing.

use crate::common;

use conveyor_licenses::commands::seed_apps;
use conveyor_licenses::db;

/// @verify=seed-apps-creates-key
/// @verify=FRRET.1.1
#[tokio::test]
async fn a_fresh_database_gets_the_conveyor_app() {
    let database = common::fresh().await;
    db::migrate(&database.pool)
        .await
        .expect("migrate the fresh schema");

    let summary = seed_apps::seed_pool(&database.pool)
        .await
        .expect("seed the app rows");
    assert_eq!(
        summary.created, 3,
        "the fresh database seeds conveyor, strata-rag and strata-ingest"
    );
    assert_eq!(summary.existing, 0);
    assert_eq!(summary.plans_created, 3);
    assert_eq!(summary.issuers_created, 3);

    // The acceptance: the app list contains the key a mint names.
    let apps = db::catalogue_apps::list_apps(&database.pool)
        .await
        .expect("read the app list");
    let conveyor = apps
        .iter()
        .find(|app| app.key == "conveyor")
        .expect("the app list contains `conveyor`");
    assert_eq!(conveyor.name, "Conveyor");
    assert_eq!(conveyor.audience, "human");
    assert!(!conveyor.revoked);

    let issuers: Vec<String> =
        sqlx::query_scalar("SELECT owner_key FROM app_issuer WHERE app_id = $1 ORDER BY owner_key")
            .bind(conveyor.id)
            .fetch_all(&database.pool)
            .await
            .expect("read the issuers");
    assert_eq!(
        issuers,
        vec!["agent"],
        "agent issues the conveyor app's licences"
    );
    let fr_owner: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant_owner WHERE key = 'fr'")
        .fetch_one(&database.pool)
        .await
        .expect("count the fr owner");
    assert_eq!(fr_owner, 0, "the retired fr owner is not seeded");

    let plan: Option<String> =
        sqlx::query_scalar("SELECT code FROM plan WHERE app_id = $1 AND region_id IS NULL")
            .bind(conveyor.id)
            .fetch_optional(&database.pool)
            .await
            .expect("read the plan");
    assert_eq!(
        plan.as_deref(),
        Some("standard"),
        "bundle-ensure needs a plan"
    );
}

/// @verify=seed-apps-idempotent
/// @verify=FRRET.1.2
#[tokio::test]
async fn a_second_run_writes_nothing_and_keeps_the_same_app() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");
    let first = seed_apps::seed_pool(&database.pool)
        .await
        .expect("first seed");
    assert_eq!(first.created, 3);

    let second = seed_apps::seed_pool(&database.pool)
        .await
        .expect("second seed");
    assert_eq!(second.created, 0);
    assert_eq!(second.existing, 3);
    assert_eq!(second.plans_created, 0);
    assert_eq!(second.issuers_created, 0);

    let apps: i64 = sqlx::query_scalar("SELECT count(*) FROM app WHERE key = 'conveyor'")
        .fetch_one(&database.pool)
        .await
        .expect("count the conveyor rows");
    assert_eq!(apps, 1, "the unique key is not duplicated by a re-run");
    let conveyor_id: uuid::Uuid = sqlx::query_scalar("SELECT id FROM app WHERE key = 'conveyor'")
        .fetch_one(&database.pool)
        .await
        .expect("read the conveyor id");
    let issuers: Vec<String> =
        sqlx::query_scalar("SELECT owner_key FROM app_issuer WHERE app_id = $1 ORDER BY owner_key")
            .bind(conveyor_id)
            .fetch_all(&database.pool)
            .await
            .expect("read the issuers");
    assert_eq!(issuers, vec!["agent"], "a re-run keeps the agent issuer");
}

/// @verify=TSF2.6.1 — the seed declares `strata-rag` and `strata-ingest` beside `conveyor`.
#[tokio::test]
async fn seed_declares_the_strata_apps() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");
    seed_apps::seed_pool(&database.pool)
        .await
        .expect("seed the declared apps");

    for key in ["conveyor", "strata-rag", "strata-ingest"] {
        let app = db::catalogue_apps::get_app_by_key(&database.pool, key)
            .await
            .expect("read the app row")
            .unwrap_or_else(|| panic!("the seed declares {key}"));
        assert!(!app.revoked, "{key} is active");
        let issuers: Vec<String> = sqlx::query_scalar(
            "SELECT owner_key FROM app_issuer WHERE app_id = $1 ORDER BY owner_key",
        )
        .bind(app.id)
        .fetch_all(&database.pool)
        .await
        .expect("read the app issuers");
        assert!(!issuers.is_empty(), "{key} needs an issuer (migration 050)");
        let plan: Option<String> =
            sqlx::query_scalar("SELECT code FROM plan WHERE app_id = $1 AND region_id IS NULL")
                .bind(app.id)
                .fetch_optional(&database.pool)
                .await
                .expect("read the app plan");
        assert_eq!(
            plan.as_deref(),
            Some("standard"),
            "{key} has a standard plan"
        );
    }
}
