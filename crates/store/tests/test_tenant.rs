//! The DB-registered `conveyor-test` tenant fixture (conveyor#2970).
//!
//! @verify=SEEDCLEAN.3.1 — the fixture registers ordinary rows for `conveyor-test` (tenant,
//! principal/membership, licence, service endpoints, catalogue vocabulary, prompt, capability,
//! agent, SOP, published process and its step), every registered agent names a served model
//! alias, every process step resolves, and a second registration creates no new rows.

#[path = "support/mod.rs"]
mod support;

use std::path::PathBuf;

use conveyor_store::test_tenant::{register_test_tenant, served_aliases};
use uuid::Uuid;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/conveyor-test.json")
}

/// The row count across every table the fixture writes, for one tenant.
async fn row_counts(pool: &sqlx::PgPool, tenant_id: Uuid) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    for table in [
        "membership",
        "app_licence",
        "tenant_service_endpoint",
        "capability",
        "capability_agent",
        "catalogue_entry",
        "card_type",
        "prompt",
        "prompt_section",
        "procedure",
        "process",
        "process_step",
    ] {
        let sql = format!("SELECT count(*) FROM {table} WHERE tenant_id = $1");
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(tenant_id)
            .fetch_one(pool)
            .await
            .unwrap_or_else(|error| panic!("count {table}: {error}"));
        out.push((table.to_owned(), count));
    }
    out
}

#[tokio::test]
/// @verify=SEEDCLEAN.3.1
async fn the_test_tenant_fixture_registers_ordinary_db_rows_idempotently() {
    let db = support::TestDb::fresh().await;
    let path = fixture_path();

    let first = register_test_tenant(&db.owner, &path)
        .await
        .expect("the first registration succeeds");
    assert!(
        first.created > 0,
        "the first registration inserts rows: {first:?}"
    );

    let slug: String = sqlx::query_scalar("SELECT slug FROM tenant WHERE id = $1")
        .bind(first.tenant_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("the tenant row");
    assert_eq!(slug, "conveyor-test");

    let membership: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM membership m
           JOIN app_user u ON u.id = m.user_id
          WHERE m.tenant_id = $1 AND u.oidc_subject = 'dev:test' AND m.role = 'admin'",
    )
    .bind(first.tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("membership");
    assert_eq!(membership, 1, "the principal is a tenant admin");

    let licence: (String, String) =
        sqlx::query_as("SELECT app_key, status FROM app_licence WHERE tenant_id = $1")
            .bind(first.tenant_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("licence");
    assert_eq!(licence, ("conveyor".to_owned(), "active".to_owned()));

    let served = served_aliases().expect("the served alias policy parses");
    let endpoints: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT service, settings->>'model' FROM tenant_service_endpoint
          WHERE tenant_id = $1 ORDER BY service",
    )
    .bind(first.tenant_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("service endpoints");
    assert_eq!(
        endpoints
            .iter()
            .map(|(service, _)| service.as_str())
            .collect::<Vec<_>>(),
        vec!["inference", "laya"],
        "both provider endpoints are ordinary rows"
    );
    for (service, model) in &endpoints {
        if let Some(model) = model.as_deref() {
            assert!(
                served.iter().any(|alias| alias == model),
                "{service} endpoint model {model:?} is a served alias"
            );
        }
    }
    let inference_model = endpoints
        .iter()
        .find(|(service, _)| service == "inference")
        .and_then(|(_, model)| model.as_deref())
        .expect("the inference endpoint names a model ref");
    assert!(served.iter().any(|alias| alias == inference_model));
    assert_eq!(
        endpoints
            .iter()
            .find(|(service, _)| service == "laya")
            .and_then(|(_, model)| model.clone()),
        None,
        "the laya service vocabulary admits no model setting"
    );

    let agents: Vec<(String, String, String)> =
        sqlx::query_as("SELECT key, model_ref, status FROM capability_agent WHERE tenant_id = $1")
            .bind(first.tenant_id)
            .fetch_all(&db.super_pool)
            .await
            .expect("agents");
    assert!(!agents.is_empty(), "the fixture registers an agent");
    for (key, model, status) in &agents {
        assert_eq!(status, "active", "agent {key} is active");
        assert!(
            served.iter().any(|alias| alias == model),
            "agent {key} names served model {model:?}"
        );
    }

    let prompt: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM prompt
          WHERE tenant_id = $1 AND key = 'agent' AND version = 1 AND status = 'active'",
    )
    .bind(first.tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("prompt");
    assert_eq!(prompt, 1, "the agent prompt pin resolves");

    let process: (String, i64) = sqlx::query_as(
        "SELECT p.status, count(s.id)
           FROM process p
           JOIN process_step s ON s.process_id = p.id AND s.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND p.key = 'conveyor_test.READY'
          GROUP BY p.status",
    )
    .bind(first.tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("process with step");
    assert_eq!(process, ("published".to_owned(), 1));

    let unresolved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process_step s
          WHERE s.tenant_id = $1
            AND s.kind = 'agent'
            AND (
                s.process_agent_id IS NULL
                OR s.capability_id IS NULL
                OR s.procedure_id IS NULL
                OR NOT EXISTS (
                    SELECT 1 FROM capability_agent a
                     WHERE a.id = s.process_agent_id AND a.tenant_id = s.tenant_id
                       AND a.status = 'active')
                OR NOT EXISTS (
                    SELECT 1 FROM procedure pr
                     WHERE pr.id = s.procedure_id AND pr.tenant_id = s.tenant_id
                       AND pr.status = 'published')
            )",
    )
    .bind(first.tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("unresolved steps");
    assert_eq!(unresolved, 0, "every agent step resolves its rows");

    let before = row_counts(&db.super_pool, first.tenant_id).await;
    let second = register_test_tenant(&db.owner, &path)
        .await
        .expect("the second registration succeeds");
    assert_eq!(
        second.created, 0,
        "the second registration creates no new rows: {second:?}"
    );
    assert_eq!(second.tenant_id, first.tenant_id, "the tenant id is stable");
    let after = row_counts(&db.super_pool, first.tenant_id).await;
    assert_eq!(
        before, after,
        "the second registration changes no row count"
    );
}
