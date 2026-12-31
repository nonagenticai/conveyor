//! The embedded migrations must produce the Python service's schema, and `migrate --baseline`
//! must stamp an already-schema'd database without touching it.

use crate::common;

use conveyor_licenses::db;
use sqlx::PgPool;
use uuid::Uuid;

const TABLES: [&str; 10] = [
    "api_client",
    "app",
    "bundle",
    "license",
    "offering",
    "plan",
    "schema_migrations",
    "subject",
    "tenants",
    "token",
];

async fn applied(pool: &sqlx::PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success")
        .fetch_one(pool)
        .await
        .expect("read the migration ledger")
}

/// Whether a given migration version is present in the sqlx ledger.
async fn version_applied(pool: &sqlx::PgPool, version: i64) -> bool {
    sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM _sqlx_migrations WHERE version = $1)")
        .bind(version)
        .fetch_one(pool)
        .await
        .expect("read the migration ledger")
}

/// Apply the baseline without the sqlx ledger, then create the Python ledger at the captured head.
/// This is the shape `migrate --baseline` exists for: an existing database cut over in place.
async fn python_shaped(database: &common::TestDb) {
    let sql = include_str!("../migrations/0001_baseline.sql");
    sqlx::raw_sql(sql)
        .execute(&database.pool)
        .await
        .expect("apply the baseline as the Python service would have");
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            filename TEXT PRIMARY KEY,
            applied_at TIMESTAMPTZ NOT NULL DEFAULT now()
        )",
    )
    .execute(&database.pool)
    .await
    .expect("create the Python ledger");
    sqlx::query("INSERT INTO schema_migrations (filename) VALUES ($1)")
        .bind(db::PYTHON_HEAD)
        .execute(&database.pool)
        .await
        .expect("record the Python head");
}

/// @verify=TSVCCD.2 — the licenses schema lock and migration count include 0007.
#[tokio::test]
async fn migrate_creates_the_python_schema() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name FROM information_schema.tables
          WHERE table_schema = 'public' ORDER BY 1",
    )
    .fetch_all(&database.pool)
    .await
    .expect("read the table list");

    for table in TABLES {
        assert!(
            tables.iter().any(|found| found == table),
            "missing {table}: {tables:?}"
        );
    }
    // 0001 baseline + 0002 data-only backfill + 0003 fr-test unlimited plans + 0004 FR retirement
    // + 0005 plan entitlements and large-model plan + 0006 byo_mode retirement defaults
    // + 0007 byo_mode contract drop + 0008 the 1B standard cap and the unlimited plans
    // + 0009 the paid-only add-on storage and the claude-code grant.
    assert_eq!(applied(&database.pool).await, 9);

    // The schema lock matches the migrated schema's post-0007 shape: no byo_mode column or
    // constraint anywhere, while tenant_app_byo_mode survives with its offering_code.
    let lock = include_str!("../contract/schema.lock.sql");
    assert!(
        !lock.contains("byo_mode character varying")
            && !lock.contains("ck_offering_byo_mode")
            && !lock.contains("ck_tenant_app_byo_mode")
            && !lock.contains("ck_tenants_byo_mode"),
        "the licenses schema lock still carries legacy byo_mode schema"
    );
    assert!(
        lock.contains("CREATE TABLE public.tenant_app_byo_mode")
            && lock.contains("offering_code character varying(64)"),
        "the licenses schema lock must keep the tenant_app_byo_mode table and offering_code"
    );
    let legacy_columns: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns
          WHERE table_schema = 'public' AND column_name = 'byo_mode'",
    )
    .fetch_one(&database.pool)
    .await
    .expect("read the migrated columns");
    assert_eq!(
        legacy_columns, 0,
        "the migrated licenses schema must have no byo_mode column"
    );
}

/// @verify=TSVCCD.1 — 0007 drops every legacy byo_mode column and ck_*_byo_mode constraint from
/// offering, tenant_app_byo_mode and tenants while their remaining rows survive.
#[tokio::test]
async fn byo_mode_columns_are_dropped() {
    const TENANT: Uuid = Uuid::from_u128(0x0000_0000_0000_3334_8000_0000_0000_0001);
    const APP: Uuid = Uuid::from_u128(0x0000_0000_0000_3334_8000_0000_0000_0002);
    const OFFERING: Uuid = Uuid::from_u128(0x0000_0000_0000_3334_8000_0000_0000_0003);

    let database = common::fresh().await;
    db::MIGRATOR
        .run_to(6, &database.pool)
        .await
        .expect("migrate through 0006");

    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ('owner-a', 'Owner A')")
        .execute(&database.pool)
        .await
        .expect("tenant_owner");
    sqlx::query("INSERT INTO app (id, key, name, created_at) VALUES ($1, 'alpha', 'Alpha', now())")
        .bind(APP)
        .execute(&database.pool)
        .await
        .expect("app");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key)
         VALUES ($1, 'tenant-a', now(), 'owner-a')",
    )
    .bind(TENANT)
    .execute(&database.pool)
    .await
    .expect("tenants row");
    sqlx::query(
        "INSERT INTO offering (id, app_id, code, name, created_at, updated_at)
         VALUES ($1, $2, 'free', 'Free', now(), now())",
    )
    .bind(OFFERING)
    .bind(APP)
    .execute(&database.pool)
    .await
    .expect("offering row");
    sqlx::query(
        "INSERT INTO tenant_app_byo_mode
             (tenant_id, app_id, created_at, updated_at, offering_code)
         VALUES ($1, $2, now(), now(), 'free')",
    )
    .bind(TENANT)
    .bind(APP)
    .execute(&database.pool)
    .await
    .expect("tenant_app_byo_mode row");

    db::migrate(&database.pool)
        .await
        .expect("apply the 0007 contract-drop migration");
    assert_eq!(applied(&database.pool).await, 9);

    for table in ["offering", "tenant_app_byo_mode", "tenants"] {
        let columns: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM information_schema.columns
              WHERE table_schema = 'public' AND table_name = $1 AND column_name = 'byo_mode'",
        )
        .bind(table)
        .fetch_one(&database.pool)
        .await
        .expect("read the table's columns");
        assert_eq!(columns, 0, "{table}.byo_mode must be dropped");

        let constraints: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM pg_constraint
              WHERE contype = 'c' AND conrelid = $1::regclass
                AND conname LIKE '%byo_mode%'",
        )
        .bind(format!("public.{table}"))
        .fetch_one(&database.pool)
        .await
        .expect("read the table's check constraints");
        assert_eq!(
            constraints, 0,
            "{table} must have no ck_*_byo_mode constraint"
        );
    }

    // The rows survive the column drop, including the posture row's offering_code.
    let tenant_name: String = sqlx::query_scalar("SELECT name FROM tenants WHERE id = $1")
        .bind(TENANT)
        .fetch_one(&database.pool)
        .await
        .expect("read the surviving tenant row");
    assert_eq!(tenant_name, "tenant-a");

    let offering_rows: i64 = sqlx::query_scalar("SELECT count(*) FROM offering WHERE id = $1")
        .bind(OFFERING)
        .fetch_one(&database.pool)
        .await
        .expect("read the surviving offering row");
    assert_eq!(offering_rows, 1);

    let posture: Option<String> = sqlx::query_scalar(
        "SELECT offering_code FROM tenant_app_byo_mode WHERE tenant_id = $1 AND app_id = $2",
    )
    .bind(TENANT)
    .bind(APP)
    .fetch_optional(&database.pool)
    .await
    .expect("read the surviving posture row");
    assert_eq!(
        posture.as_deref(),
        Some("free"),
        "the tenant_app_byo_mode row and its offering_code survive"
    );
}

#[tokio::test]
async fn migrate_is_idempotent() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("first migrate");
    db::migrate(&database.pool).await.expect("second migrate");
    assert_eq!(applied(&database.pool).await, 9);
}

/// @verify=BASELINEADOPT.1 — `baseline` adopts the Python schema by stamping only the baseline
/// migration; later migrations stay pending for a plain `migrate`.
#[tokio::test]
async fn baseline_stamps_a_python_shaped_database_without_ddl() {
    let database = common::fresh().await;
    python_shaped(&database).await;

    let stamped = db::baseline(&database.pool).await.expect("baseline");
    // `baseline` stamps only `0001`; the data-only `0002` stays pending.
    assert_eq!(stamped, 1);
    assert_eq!(applied(&database.pool).await, 1);
    assert!(
        !version_applied(&database.pool, 2).await,
        "0002 must stay pending until a plain migrate"
    );
    // A run after the stamp is a no-op: the ledger already carries the baseline.
    let stamped_again = db::baseline(&database.pool).await.expect("second baseline");
    assert_eq!(stamped_again, 0);
}

#[tokio::test]
async fn baseline_refuses_a_database_with_no_python_ledger() {
    let database = common::fresh().await;
    let error = db::baseline(&database.pool)
        .await
        .expect_err("an empty database has no Python ledger");
    assert!(
        matches!(error, db::BaselineError::NoPythonLedger),
        "{error}"
    );
}

#[tokio::test]
async fn baseline_refuses_a_different_python_head() {
    let database = common::fresh().await;
    python_shaped(&database).await;
    sqlx::query("INSERT INTO schema_migrations (filename) VALUES ('999_not_the_head.sql')")
        .execute(&database.pool)
        .await
        .expect("record a different head");

    let error = db::baseline(&database.pool)
        .await
        .expect_err("a different head must be refused");
    assert!(
        matches!(error, db::BaselineError::NotAtHead { .. }),
        "{error}"
    );
}

#[tokio::test]
async fn baseline_refuses_a_partial_schema() {
    let database = common::fresh().await;
    python_shaped(&database).await;
    sqlx::query("DROP TABLE token CASCADE")
        .execute(&database.pool)
        .await
        .expect("remove a core table");

    let error = db::baseline(&database.pool)
        .await
        .expect_err("a partial schema must be refused");
    assert!(
        matches!(error, db::BaselineError::MissingTable(ref table) if table == "token"),
        "{error}"
    );
}

const HOLDER: Uuid = Uuid::from_u128(0x0000_0000_0000_1873_8000_0000_0000_0001);
const AGENT_BUNDLE: Uuid = Uuid::from_u128(0x0000_0000_0000_1873_8000_0000_0000_0003);
const CONVEYOR_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_1873_8000_0000_0000_0005);
const AGENT_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_1873_8000_0000_0000_0006);
const STANDARD_PLAN: Uuid = Uuid::from_u128(0x0000_0000_0000_1873_8000_0000_0000_0007);

/// A tenant holding the `agent` bundle, with the conveyor app and its global `standard` plan —
/// the fixtures `tests/backfill_agent_bundle.rs` uses, inserted into the Python-shaped schema.
async fn seed_agent_bundle_holder(pool: &PgPool) {
    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ('fr', 'FR')")
        .execute(pool)
        .await
        .expect("tenant_owner");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key)
         VALUES ($1, 'holder', now(), 'fr')",
    )
    .bind(HOLDER)
    .execute(pool)
    .await
    .expect("tenants");
    sqlx::query(
        "INSERT INTO app (id, key, name, created_at)
         VALUES ($1, 'conveyor', 'Conveyor', now()), ($2, 'agent', 'Agent', now())",
    )
    .bind(CONVEYOR_APP)
    .bind(AGENT_APP)
    .execute(pool)
    .await
    .expect("apps");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at)
         VALUES ($1, $2, 'standard', 'Standard', now())",
    )
    .bind(STANDARD_PLAN)
    .bind(CONVEYOR_APP)
    .execute(pool)
    .await
    .expect("plan");
    sqlx::query(
        "INSERT INTO bundle (id, key, name, created_at)
         VALUES ($1, 'agent', 'Agent', now())",
    )
    .bind(AGENT_BUNDLE)
    .execute(pool)
    .await
    .expect("bundle");
    sqlx::query(
        "INSERT INTO bundle_app (bundle_id, app_id, created_at)
         VALUES ($1, $2, now())",
    )
    .bind(AGENT_BUNDLE)
    .bind(AGENT_APP)
    .execute(pool)
    .await
    .expect("bundle_app");
    sqlx::query(
        "INSERT INTO tenant_bundle (tenant_id, bundle_id, created_at)
         VALUES ($1, $2, now())",
    )
    .bind(HOLDER)
    .bind(AGENT_BUNDLE)
    .execute(pool)
    .await
    .expect("tenant_bundle");
}

/// One row of the conveyor dependency licence `0002` is expected to write.
#[derive(Debug, sqlx::FromRow)]
struct BackfilledLicence {
    status: String,
    is_dependency: bool,
    bundle_id: Option<Uuid>,
    keycloak_sub: String,
    keycloak_realm: String,
    plan_code: String,
    app_key: String,
}

async fn holder_conveyor_licences(pool: &PgPool) -> Vec<BackfilledLicence> {
    sqlx::query_as(
        "SELECT l.status, l.is_dependency, l.bundle_id,
                s.keycloak_sub, s.keycloak_realm,
                p.code AS plan_code, a.key AS app_key
           FROM license l
           JOIN subject s ON s.id = l.subject_id
           JOIN app a ON a.id = l.app_id
           JOIN plan p ON p.id = l.plan_id
          WHERE l.tenant_id = $1",
    )
    .bind(HOLDER)
    .fetch_all(pool)
    .await
    .expect("read the holder's licences")
}

/// @verify=BASELINEADOPT.2 — a `baseline`-adopted Python database leaves `0002` pending, so a
/// plain `migrate` runs the backfill and gives the `agent`-bundle tenant its conveyor licence.
#[tokio::test]
async fn migrate_after_baseline_applies_the_backfill() {
    let database = common::fresh().await;
    python_shaped(&database).await;
    seed_agent_bundle_holder(&database.pool).await;

    let stamped = db::baseline(&database.pool).await.expect("baseline");
    assert_eq!(stamped, 1, "baseline stamps only 0001, not the backfill");
    assert_eq!(applied(&database.pool).await, 1);

    db::migrate(&database.pool)
        .await
        .expect("migrate after baseline");
    assert_eq!(
        applied(&database.pool).await,
        9,
        "0002 to 0009 are now applied"
    );

    let licences = holder_conveyor_licences(&database.pool).await;
    assert_eq!(
        licences.len(),
        1,
        "the backfill wrote one dependency licence"
    );
    let licence = &licences[0];
    assert_eq!(licence.status, "active");
    assert!(licence.is_dependency, "a dependency licence");
    assert_eq!(licence.bundle_id, None, "dependencies are unbundled");
    assert_eq!(licence.app_key, "conveyor");
    assert_eq!(licence.plan_code, "standard");
    assert_eq!(licence.keycloak_sub, format!("svc:{HOLDER}:conveyor"));
    assert_eq!(licence.keycloak_realm, "service");

    // A second migrate changes nothing.
    db::migrate(&database.pool).await.expect("second migrate");
    assert_eq!(applied(&database.pool).await, 9);
    assert_eq!(
        holder_conveyor_licences(&database.pool).await.len(),
        1,
        "the backfill is idempotent"
    );
}
