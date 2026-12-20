//! The `0004_retire_fr` data migration: the retired FR app catalogue and owner leave no rows,
//! live clients and tenants move to the surviving `platform` owner and surviving apps stay.

#[path = "common/mod.rs"]
mod common;

use conveyor_licenses::db;
use sqlx::PgPool;
use uuid::Uuid;

/// The migration text, applied after fixtures — the same bytes `db::migrate` embeds.
const MIGRATION: &str = include_str!("../migrations/0004_retire_fr.sql");

const FR_OWNER_TENANT: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0001);
const PLATFORM_TENANT: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0002);
const FR_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0011);
const FR_FRONTEND_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0012);
const CONVEYOR_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0013);
const FR_PLAN: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0021);
const FR_FRONTEND_PLAN: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0022);
const CONVEYOR_PLAN: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0023);
const SUBJECT: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0031);
const FR_LICENSE: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0041);
const FR_FRONTEND_LICENSE: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0042);
const CONVEYOR_LICENSE: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0043);
const FR_TOKEN: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0051);
const BUNDLE: Uuid = Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0061);

/// A database in the pre-retirement shape: FR apps, plans, licences, token, bundle membership,
/// `fr` owner references across every RESTRICT FK, live and dead FR api_clients, and tenants
/// owned by `fr` beside a surviving platform tenant and the conveyor app.
async fn seeded() -> common::TestDb {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    sqlx::query(
        "INSERT INTO tenant_owner (key, display_name)
         VALUES ('fr', 'FR'), ('agent', 'Agent'), ('platform', 'Platform')",
    )
    .execute(&database.pool)
    .await
    .expect("tenant owners");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key)
         VALUES ($1, 'ahtapol', now(), 'fr'), ($2, 'seedproof', now(), 'platform')",
    )
    .bind(FR_OWNER_TENANT)
    .bind(PLATFORM_TENANT)
    .execute(&database.pool)
    .await
    .expect("tenants");
    sqlx::query(
        "INSERT INTO subject (id, keycloak_sub, keycloak_realm, created_at, tenant_id)
         VALUES ($1, 'sub-2973', 'fr', now(), $2)",
    )
    .bind(SUBJECT)
    .bind(FR_OWNER_TENANT)
    .execute(&database.pool)
    .await
    .expect("subject");
    sqlx::query(
        "INSERT INTO app (id, key, name, created_at)
         VALUES ($1, 'fr', 'FR', now()), ($2, 'fr-frontend', 'FR Frontend', now()),
                ($3, 'conveyor', 'Conveyor', now())",
    )
    .bind(FR_APP)
    .bind(FR_FRONTEND_APP)
    .bind(CONVEYOR_APP)
    .execute(&database.pool)
    .await
    .expect("apps");
    sqlx::query(
        "INSERT INTO app_issuer (app_id, owner_key)
         VALUES ($1, 'fr'), ($2, 'fr'), ($3, 'agent'), ($3, 'fr')",
    )
    .bind(FR_APP)
    .bind(FR_FRONTEND_APP)
    .bind(CONVEYOR_APP)
    .execute(&database.pool)
    .await
    .expect("app issuers");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at)
         VALUES ($1, $2, 'standard', 'Standard', now()),
                ($3, $4, 'standard', 'Standard', now()),
                ($5, $6, 'standard', 'Standard', now())",
    )
    .bind(FR_PLAN)
    .bind(FR_APP)
    .bind(FR_FRONTEND_PLAN)
    .bind(FR_FRONTEND_APP)
    .bind(CONVEYOR_PLAN)
    .bind(CONVEYOR_APP)
    .execute(&database.pool)
    .await
    .expect("plans");
    sqlx::query(
        "INSERT INTO license (id, subject_id, app_id, plan_id, status, tenant_id)
         VALUES ($1, $4, $5, $6, 'active', $7),
                ($2, $4, $8, $9, 'active', $7),
                ($3, $4, $10, $11, 'active', $7)",
    )
    .bind(FR_LICENSE)
    .bind(FR_FRONTEND_LICENSE)
    .bind(CONVEYOR_LICENSE)
    .bind(SUBJECT)
    .bind(FR_APP)
    .bind(FR_PLAN)
    .bind(FR_OWNER_TENANT)
    .bind(FR_FRONTEND_APP)
    .bind(FR_FRONTEND_PLAN)
    .bind(CONVEYOR_APP)
    .bind(CONVEYOR_PLAN)
    .execute(&database.pool)
    .await
    .expect("licences");
    sqlx::query(
        "INSERT INTO token (id, license_id, token_hash, token_type)
         VALUES ($1, $2, 'hash-2973-a', 'api'), ($3, $4, 'hash-2973-b', 'api')",
    )
    .bind(FR_TOKEN)
    .bind(FR_LICENSE)
    .bind(Uuid::from_u128(0x0000_0000_0000_2973_8000_0000_0000_0052))
    .bind(FR_FRONTEND_LICENSE)
    .execute(&database.pool)
    .await
    .expect("tokens");
    sqlx::query(
        "INSERT INTO bundle (id, key, name, created_at)
         VALUES ($1, 'non-agentic-ai', 'Non-Agentic AI', now())",
    )
    .bind(BUNDLE)
    .execute(&database.pool)
    .await
    .expect("bundle");
    sqlx::query(
        "INSERT INTO bundle_app (bundle_id, app_id, created_at)
         VALUES ($1, $2, now()), ($1, $3, now())",
    )
    .bind(BUNDLE)
    .bind(FR_APP)
    .bind(FR_FRONTEND_APP)
    .execute(&database.pool)
    .await
    .expect("bundle apps");
    sqlx::query(
        "INSERT INTO bundle_caller (bundle_id, owner_key, app_id)
         VALUES ($1, 'fr', $2)",
    )
    .bind(BUNDLE)
    .bind(FR_APP)
    .execute(&database.pool)
    .await
    .expect("bundle caller");
    sqlx::query("INSERT INTO bundle_ensurer (bundle_id, owner_key) VALUES ($1, 'fr')")
        .bind(BUNDLE)
        .execute(&database.pool)
        .await
        .expect("bundle ensurer");
    sqlx::query(
        "INSERT INTO tenant_app_grant (tenant_id, grantee_owner_key, granted_by)
         VALUES ($1, 'fr', 'migration-050')",
    )
    .bind(FR_OWNER_TENANT)
    .execute(&database.pool)
    .await
    .expect("tenant app grant");
    sqlx::query(
        "INSERT INTO tenant_dependency_grant (tenant_id, owner_key, app_id, granted_by)
         VALUES ($1, 'fr', $2, 'migration-050')",
    )
    .bind(FR_OWNER_TENANT)
    .bind(CONVEYOR_APP)
    .execute(&database.pool)
    .await
    .expect("tenant dependency grant");
    sqlx::query(
        "INSERT INTO app_requires (app_id, required_app_id, caller_owner_key)
         VALUES ($1, $2, 'fr')",
    )
    .bind(CONVEYOR_APP)
    .bind(FR_APP)
    .execute(&database.pool)
    .await
    .expect("app requires");
    sqlx::query(
        "INSERT INTO realm_owner (realm, owner_key, created_at) VALUES ('fr', 'fr', now())",
    )
    .execute(&database.pool)
    .await
    .expect("realm owner");
    sqlx::query(
        "INSERT INTO api_client (realm, client_id, owner_key)
         VALUES ('secure-apps', 'conveyor-backend', 'fr'),
                ('portal', 'provisioning-backend', 'fr'),
                ('secure-apps', 'provisioning-backend', 'fr'),
                ('secure-apps', 'provisioning-bundle-minter', 'fr'),
                ('portal', 'fr-backend', 'fr'),
                ('secure-apps', 'fr-backend', 'fr'),
                ('secure-apps', 'fr-bundle-minter', 'fr')",
    )
    .execute(&database.pool)
    .await
    .expect("api clients");

    database
}

async fn count(pool: &PgPool, query: &'static str) -> i64 {
    sqlx::query_scalar(query)
        .fetch_one(pool)
        .await
        .expect("count query")
}

async fn apply(pool: &PgPool) {
    sqlx::raw_sql(MIGRATION)
        .execute(pool)
        .await
        .expect("apply the FR retirement migration");
}

/// @verify=FRRET.2.1
#[tokio::test]
async fn retirement_deletes_fr_catalogue_and_owner_references() {
    let database = seeded().await;
    apply(&database.pool).await;

    assert_eq!(
        count(
            &database.pool,
            "SELECT count(*) FROM app WHERE key IN ('fr', 'fr-frontend')"
        )
        .await,
        0,
        "the FR app rows are gone"
    );
    assert_eq!(
        count(
            &database.pool,
            "SELECT count(*) FROM license l JOIN app a ON a.id = l.app_id
              WHERE a.key IN ('fr', 'fr-frontend')"
        )
        .await,
        0,
        "FR licences are gone"
    );
    let fr_tokens: i64 =
        sqlx::query_scalar("SELECT count(*) FROM token WHERE license_id IN ($1, $2)")
            .bind(FR_LICENSE)
            .bind(FR_FRONTEND_LICENSE)
            .fetch_one(&database.pool)
            .await
            .expect("count FR tokens");
    assert_eq!(fr_tokens, 0, "FR tokens are gone");
    assert_eq!(
        count(
            &database.pool,
            "SELECT count(*) FROM plan p JOIN app a ON a.id = p.app_id
              WHERE a.key IN ('fr', 'fr-frontend')"
        )
        .await,
        0,
        "FR plans are gone"
    );
    assert_eq!(
        count(
            &database.pool,
            "SELECT count(*) FROM bundle_app ba JOIN app a ON a.id = ba.app_id
              WHERE a.key IN ('fr', 'fr-frontend')"
        )
        .await,
        0,
        "FR bundle memberships are gone"
    );
    assert_eq!(
        count(
            &database.pool,
            "SELECT count(*) FROM tenant_owner WHERE key = 'fr'"
        )
        .await,
        0,
        "the fr owner row is gone"
    );
    for query in [
        "SELECT count(*) FROM app_issuer WHERE owner_key = 'fr'",
        "SELECT count(*) FROM tenant_app_grant WHERE grantee_owner_key = 'fr'",
        "SELECT count(*) FROM tenant_dependency_grant WHERE owner_key = 'fr'",
        "SELECT count(*) FROM bundle_caller WHERE owner_key = 'fr'",
        "SELECT count(*) FROM bundle_ensurer WHERE owner_key = 'fr'",
        "SELECT count(*) FROM app_requires WHERE caller_owner_key = 'fr'",
        "SELECT count(*) FROM realm_owner WHERE owner_key = 'fr'",
        "SELECT count(*) FROM tenants WHERE owner_key = 'fr'",
        "SELECT count(*) FROM api_client WHERE owner_key = 'fr'",
    ] {
        assert_eq!(count(&database.pool, query).await, 0, "{query}");
    }
}

/// @verify=FRRET.2.2
#[tokio::test]
async fn retirement_rehomes_surviving_rows_and_is_idempotent() {
    let database = seeded().await;
    apply(&database.pool).await;
    apply(&database.pool).await;

    // The surviving conveyor app keeps its agent issuer, plan and licence.
    let issuers: Vec<String> =
        sqlx::query_scalar("SELECT owner_key FROM app_issuer WHERE app_id = $1 ORDER BY owner_key")
            .bind(CONVEYOR_APP)
            .fetch_all(&database.pool)
            .await
            .expect("read conveyor issuers");
    assert_eq!(issuers, vec!["agent"]);
    let surviving: i64 = sqlx::query_scalar("SELECT count(*) FROM license WHERE id = $1")
        .bind(CONVEYOR_LICENSE)
        .fetch_one(&database.pool)
        .await
        .expect("count conveyor licences");
    assert_eq!(surviving, 1, "the conveyor licence survives");

    // The four live service clients now belong to platform; the dead FR clients are gone.
    let clients: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT realm, client_id, owner_key FROM api_client ORDER BY realm, client_id",
    )
    .fetch_all(&database.pool)
    .await
    .expect("read api clients");
    assert_eq!(
        clients,
        vec![
            (
                "portal".to_owned(),
                "provisioning-backend".to_owned(),
                "platform".to_owned()
            ),
            (
                "secure-apps".to_owned(),
                "conveyor-backend".to_owned(),
                "platform".to_owned()
            ),
            (
                "secure-apps".to_owned(),
                "provisioning-backend".to_owned(),
                "platform".to_owned()
            ),
            (
                "secure-apps".to_owned(),
                "provisioning-bundle-minter".to_owned(),
                "platform".to_owned()
            ),
        ]
    );

    let tenant_owner: String = sqlx::query_scalar("SELECT owner_key FROM tenants WHERE id = $1")
        .bind(FR_OWNER_TENANT)
        .fetch_one(&database.pool)
        .await
        .expect("read the rehomed tenant");
    assert_eq!(tenant_owner, "platform");
    let platform_tenant: String = sqlx::query_scalar("SELECT owner_key FROM tenants WHERE id = $1")
        .bind(PLATFORM_TENANT)
        .fetch_one(&database.pool)
        .await
        .expect("read the platform tenant");
    assert_eq!(platform_tenant, "platform");
}
