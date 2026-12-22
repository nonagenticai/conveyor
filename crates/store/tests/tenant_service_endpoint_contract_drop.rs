//! conveyor#3334 — the post-rollout BYO tenant-service contract drop (migration 0239).
//!
//! 0232_tenant_service_endpoint_v2.sql copied the legacy `inference` / `llm` rows to the
//! canonical `llm_medium` key and `laya` to `decision_model`, together with their sealed
//! credentials, and kept the legacy alias rows and secret names for rollback safety during the
//! rolling deploy. Once the switched code is live on every pod, 0239 removes the legacy alias
//! rows (`inference`, `llm`, `laya`) and the legacy secret names (`inference.token`,
//! `llm.token`, `laya.token`), preserving the canonical rows and their canonical secrets.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::tenant_service_endpoint::{destination, list};
use uuid::Uuid;

fn tenant_of(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("a seeded tenant id is non-nil")
}

async fn insert_endpoint(db: &support::TestDb, tenant: Uuid, service: &str, url: &str) {
    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, $2, $3)",
    )
    .bind(tenant)
    .bind(service)
    .bind(url)
    .execute(&db.super_pool)
    .await
    .expect("seed a tenant service endpoint row");
}

async fn insert_secret(db: &support::TestDb, tenant: Uuid, name: &str) {
    sqlx::query(
        "INSERT INTO secret (tenant_id, name, ciphertext, key_id)
         VALUES ($1, $2, $3, 'test-key')",
    )
    .bind(tenant)
    .bind(name)
    .bind(b"sealed-credential".to_vec())
    .execute(&db.super_pool)
    .await
    .expect("seed a tenant secret row");
}

/// @verify=TSVCCD.3 — 0239 drops the legacy alias rows and secret names while the canonical
/// `llm_medium` / `decision_model` rows and their canonical secrets remain.
#[tokio::test]
async fn legacy_alias_rows_and_secrets_are_dropped() {
    // The schema the switched #3233 code is live against: through 0238, before the contract drop.
    let db = support::TestDb::fresh_at(238).await;
    let seed = support::seed_tenant(&db.super_pool, "service-endpoint-contract-drop").await;

    for (service, url) in [
        ("llm_medium", "https://canonical-llm.example/v1"),
        ("decision_model", "https://canonical-decision.example/v1"),
        ("inference", "https://legacy-inference.example/v1"),
        ("llm", "https://legacy-llm.example/v1"),
        ("laya", "https://legacy-laya.example/v1"),
    ] {
        insert_endpoint(&db, seed.tenant, service, url).await;
    }
    for name in [
        "llm_medium.token",
        "decision_model.token",
        "inference.token",
        "llm.token",
        "laya.token",
        "tts.token",
    ] {
        insert_secret(&db, seed.tenant, name).await;
    }

    conveyor_store::migrate(&db.owner)
        .await
        .expect("apply 0239 over the legacy alias rows and secrets");

    let services: Vec<String> = sqlx::query_scalar(
        "SELECT service FROM tenant_service_endpoint WHERE tenant_id = $1 ORDER BY service",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the surviving service rows");
    assert_eq!(
        services,
        vec!["decision_model", "llm_medium"],
        "the legacy alias rows are gone and the canonical rows remain"
    );

    let secrets: Vec<String> =
        sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
            .bind(seed.tenant)
            .fetch_all(&db.super_pool)
            .await
            .expect("read the surviving secret rows");
    assert_eq!(
        secrets,
        vec!["decision_model.token", "llm_medium.token", "tts.token"],
        "the legacy secret names are gone and the canonical and unrelated secrets remain"
    );

    // 0239 lifts NO FORCE only for the cleanup transaction and restores FORCE RLS on both
    // tables before it ends.
    let force_rls: Vec<(String, bool)> = sqlx::query_as(
        "SELECT relname, relforcerowsecurity FROM pg_class
          WHERE relname IN ('tenant_service_endpoint', 'secret') ORDER BY relname",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("read the row-security flags");
    assert_eq!(
        force_rls,
        vec![
            ("secret".to_owned(), true),
            ("tenant_service_endpoint".to_owned(), true),
        ],
        "0239 restores FORCE ROW LEVEL SECURITY on tenant_service_endpoint and secret"
    );

    // The canonical rows are readable under the runtime role's tenant scope.
    let tenant = tenant_of(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the canonical reads");
    assert_eq!(
        destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("read llm_medium")
            .as_deref(),
        Some("https://canonical-llm.example/v1")
    );
    assert_eq!(
        destination(&mut tx, tenant, "decision_model")
            .await
            .expect("read decision_model")
            .as_deref(),
        Some("https://canonical-decision.example/v1")
    );
    tx.rollback().await.expect("roll back the reads");
}

/// @verify=TSVCCD.4 — canonical `llm_medium` rows keep their tenant isolation under RLS after
/// the contract-drop cleanup.
#[tokio::test]
async fn canonical_service_rows_are_preserved() {
    let db = support::TestDb::fresh_at(238).await;
    let first = support::seed_tenant(&db.super_pool, "service-endpoint-drop-a").await;
    let second = support::seed_tenant(&db.super_pool, "service-endpoint-drop-b").await;

    insert_endpoint(&db, first.tenant, "llm_medium", "https://first.example/v1").await;
    insert_endpoint(
        &db,
        second.tenant,
        "llm_medium",
        "https://second.example/v1",
    )
    .await;
    // Legacy aliases beside each canonical row are dropped by the contract step.
    insert_endpoint(
        &db,
        first.tenant,
        "inference",
        "https://legacy-a.example/v1",
    )
    .await;
    insert_endpoint(&db, second.tenant, "llm", "https://legacy-b.example/v1").await;

    conveyor_store::migrate(&db.owner)
        .await
        .expect("apply 0239");

    for (seed, expected) in [
        (&first, "https://first.example/v1"),
        (&second, "https://second.example/v1"),
    ] {
        let tenant = tenant_of(seed);
        let mut tx = begin_scoped(&db.runtime, tenant)
            .await
            .expect("scope the tenant's registry read");
        let rows = list(&mut tx, tenant)
            .await
            .expect("list the tenant's registry");
        assert_eq!(
            rows.iter()
                .map(|row| (row.service.as_str(), row.destination_url.as_str()))
                .collect::<Vec<_>>(),
            vec![("llm_medium", expected)],
            "each tenant sees only its own canonical row after the cleanup"
        );
        tx.rollback().await.expect("roll back the read");
    }
}
