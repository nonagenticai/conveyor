//! The `0002_backfill_agent_bundle_conveyor_licence` data migration.
//!
//! `@verify=BUNDLEMINT.1` — a tenant holding the `agent` bundle gains the one tenant-level
//! conveyor dependency licence the bundle-token mint resolves (the same licence `ensure` would
//! have written): subject `svc:<tenant>:conveyor` in realm `service`, the app's global `standard`
//! plan, `is_dependency = true`, `bundle_id = NULL`, `status = 'active'`.
//!
//! The migration is embedded and is normally applied by `migrate`; these tests run the same SQL
//! after the fixtures exist, which is the only way to observe a data migration on a fresh schema.

mod common;

use conveyor_licenses::db;
use sqlx::PgPool;
use uuid::Uuid;

/// The migration text, applied after fixtures — the same bytes `db::migrate` embeds.
const BACKFILL: &str =
    include_str!("../migrations/0002_backfill_agent_bundle_conveyor_licence.sql");

const HOLDER: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0001);
const WITHOUT_BUNDLE: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0002);
const AGENT_BUNDLE: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0003);
const OTHER_BUNDLE: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0004);
const CONVEYOR_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0005);
const AGENT_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0006);
const STANDARD_PLAN: Uuid = Uuid::from_u128(0x0000_0000_0000_1851_8000_0000_0000_0007);

async fn apply_backfill(pool: &PgPool) {
    sqlx::raw_sql(BACKFILL)
        .execute(pool)
        .await
        .expect("apply the backfill migration");
}

/// Two tenants: `HOLDER` holds the `agent` bundle; `WITHOUT_BUNDLE` holds an unrelated bundle.
/// The conveyor app and its global `standard` plan exist, as `seed-apps` declares them.
async fn seeded() -> common::TestDb {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ('fr', 'FR')")
        .execute(&database.pool)
        .await
        .expect("tenant_owner");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key)
         VALUES ($1, 'holder', now(), 'fr'), ($2, 'without-bundle', now(), 'fr')",
    )
    .bind(HOLDER)
    .bind(WITHOUT_BUNDLE)
    .execute(&database.pool)
    .await
    .expect("tenants");
    sqlx::query(
        "INSERT INTO app (id, key, name, created_at)
         VALUES ($1, 'conveyor', 'Conveyor', now()), ($2, 'agent', 'Agent', now())",
    )
    .bind(CONVEYOR_APP)
    .bind(AGENT_APP)
    .execute(&database.pool)
    .await
    .expect("apps");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at)
         VALUES ($1, $2, 'standard', 'Standard', now())",
    )
    .bind(STANDARD_PLAN)
    .bind(CONVEYOR_APP)
    .execute(&database.pool)
    .await
    .expect("plan");
    sqlx::query(
        "INSERT INTO bundle (id, key, name, created_at)
         VALUES ($1, 'agent', 'Agent', now()), ($2, 'other', 'Other', now())",
    )
    .bind(AGENT_BUNDLE)
    .bind(OTHER_BUNDLE)
    .execute(&database.pool)
    .await
    .expect("bundles");
    sqlx::query(
        "INSERT INTO bundle_app (bundle_id, app_id, created_at)
         VALUES ($1, $2, now())",
    )
    .bind(AGENT_BUNDLE)
    .bind(AGENT_APP)
    .execute(&database.pool)
    .await
    .expect("bundle_app");
    sqlx::query(
        "INSERT INTO tenant_bundle (tenant_id, bundle_id, created_at)
         VALUES ($1, $2, now()), ($3, $4, now())",
    )
    .bind(HOLDER)
    .bind(AGENT_BUNDLE)
    .bind(WITHOUT_BUNDLE)
    .bind(OTHER_BUNDLE)
    .execute(&database.pool)
    .await
    .expect("tenant_bundle");

    database
}

/// One row of the licence the backfill is expected to write.
#[derive(Debug, sqlx::FromRow)]
struct BackfilledLicence {
    status: String,
    is_dependency: bool,
    bundle_id: Option<Uuid>,
    keycloak_sub: String,
    keycloak_realm: String,
    subject_tenant_id: Option<Uuid>,
    plan_code: String,
    app_key: String,
}

async fn holder_licences(pool: &PgPool) -> Vec<BackfilledLicence> {
    sqlx::query_as(
        "SELECT l.status, l.is_dependency, l.bundle_id,
                s.keycloak_sub, s.keycloak_realm, s.tenant_id AS subject_tenant_id,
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

async fn licence_count(pool: &PgPool, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM license WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(pool)
        .await
        .expect("count licences")
}

async fn subject_count(pool: &PgPool, subject: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM subject WHERE keycloak_sub = $1")
        .bind(subject)
        .fetch_one(pool)
        .await
        .expect("count subjects")
}

fn svc(tenant: Uuid) -> String {
    format!("svc:{tenant}:conveyor")
}

/// @verify=BUNDLEMINT.1
#[tokio::test]
async fn an_agent_bundle_tenant_gets_the_active_conveyor_dependency_licence() {
    let database = seeded().await;
    apply_backfill(&database.pool).await;

    let licences = holder_licences(&database.pool).await;
    assert_eq!(licences.len(), 1, "one tenant-level conveyor licence");

    let licence = &licences[0];
    assert_eq!(licence.status, "active");
    assert!(licence.is_dependency, "a dependency licence");
    assert_eq!(licence.bundle_id, None, "dependencies are unbundled");
    assert_eq!(licence.app_key, "conveyor");
    assert_eq!(licence.plan_code, "standard");
    assert_eq!(licence.keycloak_sub, svc(HOLDER));
    assert_eq!(licence.keycloak_realm, "service");
    assert_eq!(
        licence.subject_tenant_id,
        Some(HOLDER),
        "the subject is attributed to the holder, as the ensure writer attributes it"
    );

    // The subject the licence hangs off is the deterministic service subject.
    assert_eq!(subject_count(&database.pool, &svc(HOLDER)).await, 1);
}

/// @verify=BUNDLEMINT.1
#[tokio::test]
async fn a_second_run_changes_nothing() {
    let database = seeded().await;

    apply_backfill(&database.pool).await;
    let first = holder_licences(&database.pool).await;
    assert_eq!(first.len(), 1);

    apply_backfill(&database.pool).await;
    let second = holder_licences(&database.pool).await;
    assert_eq!(second.len(), 1, "the guarded insert did not duplicate");
    assert_eq!(
        second[0].keycloak_sub, first[0].keycloak_sub,
        "the same licence, not a second one"
    );
    assert_eq!(licence_count(&database.pool, HOLDER).await, 1);
    assert_eq!(subject_count(&database.pool, &svc(HOLDER)).await, 1);
}

/// @verify=BUNDLEMINT.1
#[tokio::test]
async fn a_tenant_without_the_agent_bundle_is_untouched() {
    let database = seeded().await;
    apply_backfill(&database.pool).await;

    assert_eq!(
        licence_count(&database.pool, WITHOUT_BUNDLE).await,
        0,
        "a tenant holding another bundle gets no conveyor licence"
    );
    assert_eq!(
        subject_count(&database.pool, &svc(WITHOUT_BUNDLE)).await,
        0,
        "and no service subject is created for it"
    );
}
