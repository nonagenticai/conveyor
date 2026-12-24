//! conveyor#1725 P6 (M5T) — the per-tenant service endpoint registry.
//!
//! `cargo test -p conveyor-store --test tenant_service_endpoint`
//!
//! The None contract (`None` means "fall through to the environment, then `unconfigured`"), the
//! list/set/delete round trip, tenant isolation under FORCE RLS, the schema's URL/key checks, and
//! the 0157 copy + 0158 contract, 0232 canonical copy and 0267 alias drop over a database
//! holding the legacy inference row.

use crate::support;

use conveyor_domain::TenantId;
use conveyor_store::begin_scoped;
use conveyor_store::tenant_service_endpoint::{
    delete_destination, destination, list, set_destination, settings,
};

fn tenant_of(seed: &support::Seeded) -> TenantId {
    TenantId::from_uuid(seed.tenant).expect("a seeded tenant id is non-nil")
}

/// @verify=P6.1 — an absent row is `None`, and set/list/delete round-trip.
#[tokio::test]
async fn destination_list_set_and_delete_follow_the_none_contract() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "service-endpoint").await;
    let tenant = tenant_of(&seed);

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the initial reads");
    assert_eq!(
        destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("read an absent destination"),
        None,
        "an unregistered service is None, never an invented default"
    );
    assert!(
        list(&mut tx, tenant)
            .await
            .expect("list an empty registry")
            .is_empty(),
        "no rows yet"
    );
    assert!(
        !delete_destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("delete an absent row"),
        "deleting a row that does not exist reports false"
    );

    let written = set_destination(
        &mut tx,
        tenant,
        "llm_medium",
        "https://llm.example/v1",
        None,
        seed.user,
    )
    .await
    .expect("register llm_medium");
    assert_eq!(written.service, "llm_medium");
    assert_eq!(written.destination_url, "https://llm.example/v1");
    assert_eq!(written.updated_by, Some(seed.user));
    assert_eq!(
        destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("read the registered destination")
            .as_deref(),
        Some("https://llm.example/v1")
    );

    set_destination(
        &mut tx,
        tenant,
        "tts",
        "https://tts.example/",
        None,
        seed.user,
    )
    .await
    .expect("register tts");
    let rows = list(&mut tx, tenant).await.expect("list the registry");
    assert_eq!(
        rows.iter()
            .map(|row| row.service.as_str())
            .collect::<Vec<_>>(),
        vec!["llm_medium", "tts"],
        "list is ordered by service key"
    );

    let replaced = set_destination(
        &mut tx,
        tenant,
        "llm_medium",
        "https://llm.example/v2",
        None,
        seed.user,
    )
    .await
    .expect("replace the llm_medium destination");
    assert_eq!(replaced.destination_url, "https://llm.example/v2");
    assert_eq!(
        list(&mut tx, tenant)
            .await
            .expect("list after replace")
            .len(),
        2,
        "one row per (tenant, service), not a second row"
    );

    assert!(
        delete_destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("delete the llm_medium row")
    );
    assert_eq!(
        destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("read the deleted destination"),
        None
    );
    assert!(
        !delete_destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("delete the deleted row"),
        "the second delete reports false"
    );
    tx.commit().await.expect("commit the round trip");
}

/// @verify=P6.2 — the registry is tenant-isolated under FORCE RLS.
#[tokio::test]
async fn the_registry_is_tenant_isolated_under_force_rls() {
    let db = support::TestDb::fresh().await;
    let first = support::seed_tenant(&db.super_pool, "service-endpoint-a").await;
    let second = support::seed_tenant(&db.super_pool, "service-endpoint-b").await;
    let first_tenant = tenant_of(&first);
    let second_tenant = tenant_of(&second);

    let mut tx = begin_scoped(&db.runtime, first_tenant)
        .await
        .expect("scope the first tenant's write");
    set_destination(
        &mut tx,
        first_tenant,
        "llm_medium",
        "https://first.example/v1",
        None,
        first.user,
    )
    .await
    .expect("register the first tenant's destination");
    tx.commit().await.expect("commit the first tenant's row");

    let mut tx = begin_scoped(&db.runtime, second_tenant)
        .await
        .expect("scope the second tenant's reads");
    assert_eq!(
        destination(&mut tx, second_tenant, "llm_medium")
            .await
            .expect("read the second tenant's destination"),
        None,
        "the second tenant has no row of its own"
    );
    assert!(
        list(&mut tx, second_tenant)
            .await
            .expect("list the second tenant's registry")
            .is_empty()
    );
    assert_eq!(
        destination(&mut tx, first_tenant, "llm_medium")
            .await
            .expect("name the first tenant under the second's scope"),
        None,
        "naming another tenant does not cross the policy"
    );
    tx.rollback().await.expect("roll back the reads");

    let mut tx = begin_scoped(&db.runtime, second_tenant)
        .await
        .expect("scope the forged write");
    let forged = set_destination(
        &mut tx,
        first_tenant,
        "llm_medium",
        "https://forged.example/v1",
        None,
        second.user,
    )
    .await;
    assert!(
        forged.is_err(),
        "WITH CHECK refuses a row written into another tenant"
    );
    tx.rollback().await.expect("roll back the forged write");

    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tenant_service_endpoint WHERE tenant_id = $1")
            .bind(first.tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("count the first tenant's rows");
    assert_eq!(count, 1, "the forged write left no row behind");
}

/// @verify=P6.3 — a write refuses a plaintext destination, and the key check refuses `LLM`.
///
/// The https rule is the store's guard, not the table's check: `0162` widens the check to admit
/// `http` for a row the record already holds (#1991), so the write path carries the rule.
#[tokio::test]
async fn the_schema_checks_reject_an_http_url_and_a_non_key_service() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "service-endpoint-check").await;
    let tenant = tenant_of(&seed);

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the http write");
    let http = set_destination(
        &mut tx,
        tenant,
        "llm_medium",
        "http://plaintext.example/v1",
        None,
        seed.user,
    )
    .await;
    assert!(
        http.is_err(),
        "the registry is https-only; a tenant destination cannot be plaintext"
    );
    tx.rollback().await.expect("roll back the http write");

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the bad-key write");
    let upper = set_destination(
        &mut tx,
        tenant,
        "LLM",
        "https://llm.example/v1",
        None,
        seed.user,
    )
    .await;
    assert!(
        upper.is_err(),
        "service keys are lowercase snake_case; llm is normalised before the store"
    );
    tx.rollback().await.expect("roll back the bad-key write");
}

/// @verify=mig157.1 — the table carries the legacy plain-http destination the record holds.
/// @verify=bug0157.2 — `0162` widens the check after `0157`, which stays https-only as published.
///
/// This is the row the record's copy carries: `0157` inserts `tenant_inference_endpoint` verbatim
/// and its shape check is https-only, so `0163_tenant_service_endpoint_http_carry.sql` widens it
/// afterwards for a destination the record already holds (#1991). The widening could not be an
/// edit to `0157` — that file's checksum is in the live ledger and an edited applied migration
/// stopped every later image from starting (#2070). The shape rule still refuses a destination
/// with no scheme at all.
#[tokio::test]
async fn the_registry_accepts_the_legacy_plain_http_destination() {
    let db = support::TestDb::fresh().await;
    let seed = support::seed_tenant(&db.super_pool, "service-endpoint-legacy").await;

    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'llm_medium', 'http://inference-router.inference-router.svc.cluster.local:8150')",
    )
    .bind(seed.tenant)
    .execute(&db.super_pool)
    .await
    .expect("the migration's copy of the live legacy row lands under canonical llm_medium and must be accepted");

    let unschemed = sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'tts', 'inference-router:8150')",
    )
    .bind(seed.tenant)
    .execute(&db.super_pool)
    .await;
    assert!(
        unschemed.is_err(),
        "a destination without a scheme is not a destination"
    );
}

/// @verify=P6.4 — 0157 copies the inference row; 0158 removes the view and the retired table;
/// 0232 copies the legacy row to canonical `llm_medium`, and 0267 drops the legacy alias.
#[tokio::test]
async fn the_migration_copies_the_inference_row_and_contracts_the_old_table() {
    // The prior release's schema: the single-purpose table exists and 0157 has not run.
    let db = support::TestDb::fresh_at(143).await;
    let seed = support::seed_tenant(&db.super_pool, "service-endpoint-migrate").await;

    sqlx::query(
        "INSERT INTO tenant_inference_endpoint (tenant_id, destination_url, updated_by)
         VALUES ($1, $2, $3)",
    )
    .bind(seed.tenant)
    .bind("https://legacy.example/v1")
    .bind(seed.user)
    .execute(&db.super_pool)
    .await
    .expect("seed the prior release's inference destination");

    // Stop at the pre-contract-drop schema: 0157 copies the row to `inference`, 0158 removes
    // the view/retired table, and 0232 copies it to canonical `llm_medium` while keeping the
    // legacy alias for rollback.
    conveyor_store::MIGRATOR
        .run_to(238, &db.owner)
        .await
        .expect("apply the migrations through 0238");
    let before_drop: Vec<(String, String)> = sqlx::query_as(
        "SELECT service, destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 ORDER BY service",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the pre-0267 registry rows");
    assert_eq!(
        before_drop,
        vec![
            (
                "inference".to_owned(),
                "https://legacy.example/v1".to_owned()
            ),
            (
                "llm_medium".to_owned(),
                "https://legacy.example/v1".to_owned()
            ),
        ],
        "0232 copies the legacy inference row to canonical llm_medium"
    );

    // Apply the contract drop: 0267 removes the legacy alias and keeps the canonical row.
    conveyor_store::migrate(&db.owner)
        .await
        .expect("apply the pending contract-drop migration");

    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT service, destination_url FROM tenant_service_endpoint
          WHERE tenant_id = $1 ORDER BY service",
    )
    .bind(seed.tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the post-drop registry rows");
    assert_eq!(
        rows,
        vec![(
            "llm_medium".to_owned(),
            "https://legacy.example/v1".to_owned()
        )],
        "0267 drops the legacy inference alias and keeps the canonical llm_medium row"
    );

    for gone in [
        "tenant_inference_endpoint",
        "tenant_inference_endpoint_retired",
    ] {
        let relation: Option<String> = sqlx::query_scalar("SELECT to_regclass($1)::text")
            .bind(format!("public.{gone}"))
            .fetch_one(&db.super_pool)
            .await
            .expect("resolve the contracted relation");
        assert_eq!(
            relation, None,
            "0158 removes {gone}; the registry is the only destination store"
        );
    }

    // The surviving canonical row is the one the runtime role reads in its tenant scope; the
    // dropped legacy alias is absent.
    let tenant = tenant_of(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the copied-row read");
    assert_eq!(
        destination(&mut tx, tenant, "llm_medium")
            .await
            .expect("read the migrated canonical destination")
            .as_deref(),
        Some("https://legacy.example/v1")
    );
    assert_eq!(
        destination(&mut tx, tenant, "inference")
            .await
            .expect("read the dropped legacy destination"),
        None,
        "the legacy inference alias is gone after 0267"
    );
    tx.rollback().await.expect("roll back the read");
}

/// @verify=CONN.4 — 0160 is additive: every existing row is carried with null settings, the
/// 0157 URL-shape CHECK still refuses plaintext, FORCE RLS still isolates, and a new row may
/// carry settings.
#[tokio::test]
async fn the_settings_migration_is_additive_and_preserves_the_record() {
    // The prior release's schema: 0157 is applied and 0160 is not.
    let db = support::TestDb::fresh_at(159).await;
    let seed = support::seed_tenant(&db.super_pool, "service-endpoint-settings").await;

    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, updated_by)
         VALUES ($1, 'tts', 'https://tts.example/v1', $2)",
    )
    .bind(seed.tenant)
    .bind(seed.user)
    .execute(&db.super_pool)
    .await
    .expect("seed the pre-0160 destination");

    conveyor_store::migrate(&db.owner)
        .await
        .expect("apply 0160 over the existing row");

    let tenant = tenant_of(&seed);
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the migrated read");
    assert_eq!(
        destination(&mut tx, tenant, "tts")
            .await
            .expect("read the carried destination")
            .as_deref(),
        Some("https://tts.example/v1"),
        "the existing destination is carried unchanged"
    );
    assert_eq!(
        settings(&mut tx, tenant, "tts")
            .await
            .expect("read the carried settings"),
        None,
        "every pre-0160 row is carried with null settings"
    );
    tx.rollback().await.expect("roll back the read");

    // The URL-shape CHECK is unchanged: plaintext is still refused.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the http write");
    let http = set_destination(
        &mut tx,
        tenant,
        "tts",
        "http://plaintext.example/v1",
        None,
        seed.user,
    )
    .await;
    assert!(http.is_err(), "the 0157 https-only check still applies");
    tx.rollback().await.expect("roll back the http write");

    // FORCE RLS is unchanged: a second tenant cannot see the row by name.
    let other = support::seed_tenant(&db.super_pool, "service-endpoint-settings-b").await;
    let other_tenant = tenant_of(&other);
    let mut tx = begin_scoped(&db.runtime, other_tenant)
        .await
        .expect("scope the second tenant's read");
    assert_eq!(
        destination(&mut tx, other_tenant, "tts")
            .await
            .expect("read under the second tenant"),
        None,
        "the row-level security policy is unchanged"
    );
    tx.rollback().await.expect("roll back the isolation read");

    // And the new column carries a closed settings object through the store.
    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the settings write");
    let written = set_destination(
        &mut tx,
        tenant,
        "tts",
        "https://tts.example/v2",
        Some(&serde_json::json!({"voice": "alloy", "model": "tts-1"})),
        seed.user,
    )
    .await
    .expect("write settings with the destination");
    assert_eq!(
        written.settings,
        Some(serde_json::json!({"voice": "alloy", "model": "tts-1"}))
    );
    tx.commit().await.expect("commit the settings write");

    let mut tx = begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the settings read");
    assert_eq!(
        settings(&mut tx, tenant, "tts")
            .await
            .expect("read settings"),
        Some(serde_json::json!({"voice": "alloy", "model": "tts-1"}))
    );
    tx.rollback().await.expect("roll back the settings read");
}
