//! The DB-registered `conveyor-test` tenant fixture (conveyor#2970/#3459).
//!
//! @verify=SEEDCLEAN.3.1 — the fixture registers ordinary rows for `conveyor-test` (tenant,
//! principal/membership, licence, service endpoints, catalogue vocabulary, prompt, capability,
//! agent, SOP, published process and its step), every registered agent names a served model
//! alias, every process step resolves, and a second registration creates no new rows.
//! @verify=PLANDEL.3.1 — the test tenant carries the full runtime catalogue as DB rows.
//! @verify=PLANDEL.3.3 — full test-tenant queries resolve every step and registration is idempotent.

use crate::support;

use std::path::PathBuf;

use conveyor_store::test_tenant::{TestTenantError, register_test_tenant, served_aliases};
use uuid::Uuid;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/conveyor-test.json")
}

/// The deterministic test-only tenant id declared by the fixture itself.
fn fixture_tenant_id() -> Uuid {
    let document: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(fixture_path()).expect("read the test-tenant fixture"),
    )
    .expect("parse the test-tenant fixture");
    Uuid::parse_str(
        document["tenant"]["id"]
            .as_str()
            .expect("the fixture declares tenant.id"),
    )
    .expect("tenant.id is a UUID")
}

/// The fixture's tenant-scoped tables, without the tenant root or global app_user.
const FIXTURE_TENANT_TABLES: [&str; 12] = [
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
];

/// Row counts across every table this fixture can write, including the global tables.
async fn total_table_counts(pool: &sqlx::PgPool) -> Vec<(String, i64)> {
    let mut out = Vec::new();
    for table in [
        "tenant",
        "app_user",
        "portfolio",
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
        let sql = format!("SELECT count(*) FROM {table}");
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .fetch_one(pool)
            .await
            .unwrap_or_else(|error| panic!("count {table}: {error}"));
        out.push((table.to_owned(), count));
    }
    out
}

/// Whether any row in a fixture table belongs to a tenant other than `tenant_id`.
async fn rows_outside_tenant(pool: &sqlx::PgPool, tenant_id: Uuid, table: &str) -> i64 {
    let sql = format!("SELECT count(*) FROM {table} WHERE tenant_id <> $1");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .fetch_one(pool)
        .await
        .unwrap_or_else(|error| panic!("count outside {table}: {error}"))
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
    type EndpointRow = (String, Option<String>, Option<String>, Option<String>);
    let endpoints: Vec<EndpointRow> = sqlx::query_as(
        "SELECT service, provider, api_format, model FROM tenant_service_endpoint
          WHERE tenant_id = $1 ORDER BY service",
    )
    .bind(first.tenant_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("service endpoints");
    assert_eq!(
        endpoints
            .iter()
            .map(|(service, ..)| service.as_str())
            .collect::<Vec<_>>(),
        vec![
            "asr",
            "decision_model",
            "image_gen",
            "llm_large",
            "llm_medium",
            "llm_small",
            "ocr",
            "tts",
            "vlm",
        ],
        "the nine canonical BYO provider endpoints are ordinary rows"
    );
    assert!(
        !endpoints.iter().any(|(service, ..)| service == "video_gen"),
        "video_gen stays blank/unregistered"
    );
    for (service, _, _, model) in &endpoints {
        if matches!(
            service.as_str(),
            "llm_small" | "llm_medium" | "llm_large" | "vlm" | "ocr" | "image_gen" | "asr" | "tts"
        ) {
            let model = model
                .as_deref()
                .unwrap_or_else(|| panic!("{service} endpoint names a model"));
            assert!(
                served.iter().any(|alias| alias == model),
                "{service} endpoint model {model:?} is a served alias"
            );
        }
    }
    let medium = endpoints
        .iter()
        .find(|(service, ..)| service == "llm_medium")
        .expect("the llm_medium endpoint is registered");
    assert_eq!(medium.1.as_deref(), Some("inference_router"));
    assert_eq!(medium.2.as_deref(), Some("inference_router"));
    let medium_model = medium
        .3
        .as_deref()
        .expect("the llm_medium endpoint names a model ref");
    assert!(
        served.iter().any(|alias| alias == medium_model),
        "the llm_medium endpoint model {medium_model:?} is a served alias"
    );
    let decision = endpoints
        .iter()
        .find(|(service, ..)| service == "decision_model")
        .expect("the decision_model endpoint is registered");
    assert_eq!(decision.1.as_deref(), Some("systemone"));
    assert_eq!(decision.2.as_deref(), Some("systemone_jev"));
    assert_eq!(
        decision.3.as_deref(),
        Some("jev-latest"),
        "the decision_model endpoint names the System-1 default model"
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

#[tokio::test]
/// @verify=TESTTENANT.1
async fn first_apply_creates_fixture_tenant_with_declared_id() {
    let db = support::TestDb::fresh().await;
    let path = fixture_path();
    let declared_id = fixture_tenant_id();

    let first = register_test_tenant(&db.owner, &path)
        .await
        .expect("the first registration succeeds");
    assert_eq!(
        first.tenant_id, declared_id,
        "the fixture tenant is created under the id declared in fixtures/conveyor-test.json"
    );
    assert!(
        first.created > 0,
        "the first registration inserts rows: {first:?}"
    );

    let (id, slug, name): (Uuid, String, String) =
        sqlx::query_as("SELECT id, slug, name FROM tenant WHERE slug = $1")
            .bind("conveyor-test")
            .fetch_one(&db.super_pool)
            .await
            .expect("the fixture tenant row");
    assert_eq!(id, declared_id);
    assert_eq!(slug, "conveyor-test");
    assert_eq!(name, "Conveyor Test");

    let same_slug: i64 =
        sqlx::query_scalar("SELECT count(*) FROM tenant WHERE slug = 'conveyor-test'")
            .fetch_one(&db.super_pool)
            .await
            .expect("tenant count");
    assert_eq!(
        same_slug, 1,
        "the first apply creates exactly one conveyor-test tenant"
    );

    let counts = row_counts(&db.super_pool, declared_id).await;
    for (table, count) in &counts {
        assert!(
            *count > 0,
            "the fixture writes {table} rows for the declared tenant: {counts:?}"
        );
    }
}

#[tokio::test]
/// @verify=TESTTENANT.2
async fn second_apply_is_idempotent_for_same_test_tenant() {
    let db = support::TestDb::fresh().await;
    let path = fixture_path();

    let first = register_test_tenant(&db.owner, &path)
        .await
        .expect("the first registration succeeds");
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

    let tenants: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant WHERE slug = $1")
        .bind("conveyor-test")
        .fetch_one(&db.super_pool)
        .await
        .expect("tenant count");
    assert_eq!(tenants, 1, "the second apply creates no second tenant");
}

#[tokio::test]
/// @verify=TESTTENANT.3
async fn slug_collision_with_different_tenant_is_refused_without_mutation() {
    let db = support::TestDb::fresh().await;
    let path = fixture_path();
    let declared_id = fixture_tenant_id();
    let existing_id = Uuid::now_v7();
    assert_ne!(existing_id, declared_id);

    sqlx::query("INSERT INTO tenant (id, slug, name) VALUES ($1, $2, $3)")
        .bind(existing_id)
        .bind("conveyor-test")
        .bind("Real Existing Tenant")
        .execute(&db.super_pool)
        .await
        .expect("the colliding tenant exists");
    let before = total_table_counts(&db.super_pool).await;

    let error = register_test_tenant(&db.owner, &path)
        .await
        .expect_err("a slug owned by a different tenant id is refused");
    match error {
        TestTenantError::SlugCollision {
            slug,
            existing_id: got_existing,
            expected_id: got_expected,
        } => {
            assert_eq!(slug, "conveyor-test");
            assert_eq!(got_existing, existing_id);
            assert_eq!(got_expected, declared_id);
        }
        other => panic!("expected TestTenantError::SlugCollision, got {other:?}"),
    }

    let after = total_table_counts(&db.super_pool).await;
    assert_eq!(before, after, "a refused collision mutates no row");

    let (slug, name): (String, String) =
        sqlx::query_as("SELECT slug, name FROM tenant WHERE id = $1")
            .bind(existing_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("the existing tenant remains");
    assert_eq!(slug, "conveyor-test");
    assert_eq!(name, "Real Existing Tenant");

    let principal_users: i64 =
        sqlx::query_scalar("SELECT count(*) FROM app_user WHERE oidc_subject = 'dev:test'")
            .fetch_one(&db.super_pool)
            .await
            .expect("principal lookup");
    assert_eq!(
        principal_users, 0,
        "the refusal happens before the fixture principal is inserted"
    );
    let existing_rows = row_counts(&db.super_pool, existing_id).await;
    for (table, count) in &existing_rows {
        assert_eq!(
            *count, 0,
            "no fixture {table} row attaches to the existing tenant"
        );
    }
}

#[tokio::test]
async fn tenant_id_collision_with_different_slug_is_refused_without_mutation() {
    let db = support::TestDb::fresh().await;
    let path = fixture_path();
    let declared_id = fixture_tenant_id();

    sqlx::query("INSERT INTO tenant (id, slug, name) VALUES ($1, $2, $3)")
        .bind(declared_id)
        .bind("pre-existing-slug")
        .bind("Other Tenant Using Fixture Id")
        .execute(&db.super_pool)
        .await
        .expect("a tenant owns the fixture id under another slug");
    let before = total_table_counts(&db.super_pool).await;

    let error = register_test_tenant(&db.owner, &path)
        .await
        .expect_err("a fixture id owned by another slug is refused");
    match error {
        TestTenantError::TenantIdCollision {
            expected_id,
            expected_slug,
            existing_slug,
        } => {
            assert_eq!(expected_id, declared_id);
            assert_eq!(expected_slug, "conveyor-test");
            assert_eq!(existing_slug, "pre-existing-slug");
        }
        other => panic!("expected TestTenantError::TenantIdCollision, got {other:?}"),
    }

    let after = total_table_counts(&db.super_pool).await;
    assert_eq!(before, after, "a refused id collision mutates no row");
    let slug: String = sqlx::query_scalar("SELECT slug FROM tenant WHERE id = $1")
        .bind(declared_id)
        .fetch_one(&db.super_pool)
        .await
        .expect("the existing tenant remains");
    assert_eq!(slug, "pre-existing-slug");
}

#[tokio::test]
/// @verify=TESTTENANT.4
async fn fixture_rows_and_membership_are_scoped_to_the_test_tenant() {
    let db = support::TestDb::fresh().await;
    let path = fixture_path();
    let declared_id = fixture_tenant_id();
    let other_id = Uuid::now_v7();

    sqlx::query("INSERT INTO tenant (id, slug, name) VALUES ($1, $2, $3)")
        .bind(other_id)
        .bind("other-real")
        .bind("Other Real Tenant")
        .execute(&db.super_pool)
        .await
        .expect("the other tenant exists");

    let registered = register_test_tenant(&db.owner, &path)
        .await
        .expect("the registration succeeds");
    assert_eq!(registered.tenant_id, declared_id);

    for table in FIXTURE_TENANT_TABLES {
        assert_eq!(
            rows_outside_tenant(&db.super_pool, declared_id, table).await,
            0,
            "every {table} row belongs to the fixture tenant"
        );
    }
    let other_rows = row_counts(&db.super_pool, other_id).await;
    for (table, count) in &other_rows {
        assert_eq!(*count, 0, "the other tenant owns no fixture {table} row");
    }

    let memberships: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT m.tenant_id, m.role
           FROM membership m
           JOIN app_user u ON u.id = m.user_id
          WHERE u.oidc_subject = 'dev:test'",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("principal memberships");
    assert_eq!(
        memberships,
        vec![(declared_id, "admin".to_owned())],
        "the principal's membership exists only in the fixture tenant"
    );
}

/// @verify=PLANDEL.3.1 — registering the test tenant installs the full runtime catalogue as
/// ordinary database rows: 82 card-type process families (328 type processes), named processes,
/// workflows, maps, agents, SOPs, capabilities and catalogue entries.
#[tokio::test(flavor = "multi_thread")]
async fn test_tenant_carries_the_full_runtime_catalogue_as_db_rows() {
    let db = support::TestDb::fresh().await;
    let registered = register_test_tenant(&db.owner, &fixture_path())
        .await
        .expect("the conveyor-test fixture registers");
    let tenant = registered.tenant_id;
    let catalogue = conveyor_store::process_seed::catalogue().expect("the runtime catalogue");

    assert_eq!(
        catalogue.types.len(),
        82,
        "82 card-type files in the runtime catalogue (the 73 inherited plus content_publication and the 8 research families)"
    );
    let expected_type_processes: usize = catalogue
        .types
        .iter()
        .map(|file| file.processes.len())
        .sum();
    assert_eq!(expected_type_processes, 328, "82 × 4 type processes");

    let type_processes: i64 = sqlx::query_scalar(
        "SELECT count(*)
           FROM process p
           JOIN card_type c ON c.id = p.card_type_id AND c.tenant_id = p.tenant_id
          WHERE p.tenant_id = $1 AND p.status = 'published'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("test-tenant card-type processes");
    assert_eq!(
        type_processes as usize, expected_type_processes,
        "every runtime type process is a published test-tenant row"
    );

    let card_types: i64 = sqlx::query_scalar("SELECT count(*) FROM card_type WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&db.super_pool)
        .await
        .expect("test-tenant card types");
    assert!(
        card_types >= catalogue.types.len() as i64,
        "the test tenant carries at least the catalogue's card types: {card_types}"
    );

    let capabilities: i64 =
        sqlx::query_scalar("SELECT count(*) FROM capability WHERE tenant_id = $1")
            .bind(tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("test-tenant capabilities");
    assert!(
        capabilities >= 17,
        "the test tenant carries the seeded capability vocabulary: {capabilities}"
    );

    let entries: Vec<String> = sqlx::query_scalar(
        "SELECT kind || ':' || code FROM catalogue_entry
          WHERE tenant_id = $1 AND kind IN ('project_type', 'gate') ORDER BY kind, code",
    )
    .bind(tenant)
    .fetch_all(&db.super_pool)
    .await
    .expect("test-tenant catalogue entries");
    assert!(
        entries.iter().any(|entry| entry == "project_type:delivery"),
        "the seeded project types are rows: {entries:?}"
    );
    assert!(entries.iter().any(|entry| entry == "gate:human_approval"));
    assert!(entries.iter().any(|entry| entry == "gate:bpmn_gateway"));

    let expected_agents: usize = catalogue
        .types
        .iter()
        .map(|file| file.agents.len())
        .sum::<usize>()
        + catalogue
            .named
            .as_ref()
            .map(|named| named.agents.len())
            .unwrap_or(0);
    let agents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM capability_agent WHERE tenant_id = $1 AND status = 'active'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("test-tenant agents");
    assert!(
        agents as usize >= expected_agents,
        "the test tenant carries the catalogue agents ({expected_agents}) plus its fixture agent: {agents}"
    );
    for key in [
        "conveyor_test_agent",
        "development_bug_fix",
        "cap.kanban_coach.handle_error.v2",
    ] {
        let present: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM capability_agent WHERE tenant_id = $1 AND key = $2",
        )
        .bind(tenant)
        .bind(key)
        .fetch_one(&db.super_pool)
        .await
        .expect("agent presence");
        assert_eq!(present, 1, "the test tenant carries agent {key}");
    }

    let expected_sops: usize = catalogue
        .types
        .iter()
        .map(|file| file.sops.len())
        .sum::<usize>()
        + catalogue
            .named
            .as_ref()
            .map(|named| named.sops.len())
            .unwrap_or(0);
    let published_sops: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM procedure WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("test-tenant published SOPs");
    assert!(
        published_sops as usize >= expected_sops,
        "the test tenant carries the catalogue SOPs ({expected_sops}) plus content-procedure SOPs: {published_sops}"
    );

    let workflows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM workflow WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("test-tenant workflows");
    assert_eq!(
        workflows as usize,
        catalogue.workflows.len(),
        "every runtime workflow is published for the test tenant"
    );
    let maps: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process_map WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("test-tenant maps");
    assert_eq!(
        maps as usize,
        catalogue.maps.len(),
        "every runtime process map is published for the test tenant"
    );

    for key in [
        "ask_fr",
        "kata.open",
        "cap.kanban_coach.handle_error.v2",
        "blog_article.article",
        "conveyor_test.READY",
    ] {
        let published: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM process
              WHERE tenant_id = $1 AND key = $2 AND status = 'published'",
        )
        .bind(tenant)
        .bind(key)
        .fetch_one(&db.super_pool)
        .await
        .expect("named process presence");
        assert_eq!(published, 1, "the test tenant publishes {key}");
    }
}

/// `@verify=PLANDEL.3.3` — the full test tenant's query invariants hold over its real rows and
/// a second registration creates no new rows.
#[tokio::test(flavor = "multi_thread")]
async fn full_test_tenant_queries_resolve_every_step_and_stay_idempotent() {
    let db = support::TestDb::fresh().await;
    let path = fixture_path();
    let first = register_test_tenant(&db.owner, &path)
        .await
        .expect("the first registration succeeds");
    let tenant = first.tenant_id;
    let served = served_aliases().expect("served aliases");

    let orphan_published: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process p
          WHERE p.tenant_id = $1 AND p.status = 'published'
            AND NOT EXISTS (
                SELECT 1 FROM process_step s
                 WHERE s.process_id = p.id AND s.tenant_id = p.tenant_id)",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("orphan published processes");
    assert_eq!(orphan_published, 0, "every published process has steps");

    let unresolved_steps: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process_step s
          WHERE s.tenant_id = $1 AND s.kind = 'agent'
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
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("unresolved agent steps");
    assert_eq!(unresolved_steps, 0, "every agent step resolves its rows");

    let unsupported_processes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process p
          WHERE p.tenant_id = $1 AND p.status = 'published'
            AND NOT EXISTS (
                SELECT 1 FROM process_step s
                  JOIN procedure pr ON pr.id = s.procedure_id
                 WHERE s.process_id = p.id AND s.tenant_id = p.tenant_id
                   AND pr.tenant_id = p.tenant_id AND pr.status = 'published')",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("published processes without a published SOP");
    assert_eq!(
        unsupported_processes, 0,
        "every published process binds a published SOP"
    );

    let unserved_agents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM capability_agent a
          WHERE a.tenant_id = $1
            AND NOT EXISTS (
                SELECT 1 FROM unnest($2::text[]) alias WHERE alias = a.model_ref)",
    )
    .bind(tenant)
    .bind(&served)
    .fetch_one(&db.super_pool)
    .await
    .expect("unserved agents");
    assert_eq!(unserved_agents, 0, "every agent names a served model alias");

    let dangling_card_types: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process p
          WHERE p.tenant_id = $1 AND p.card_type_id IS NOT NULL
            AND NOT EXISTS (
                SELECT 1 FROM card_type c
                 WHERE c.id = p.card_type_id AND c.tenant_id = p.tenant_id)",
    )
    .bind(tenant)
    .fetch_one(&db.super_pool)
    .await
    .expect("dangling card type processes");
    assert_eq!(dangling_card_types, 0, "every process card type resolves");

    let before = row_counts(&db.super_pool, tenant).await;
    let workflow_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workflow WHERE tenant_id = $1")
            .bind(tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("workflow count");
    let map_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM process_map WHERE tenant_id = $1")
            .bind(tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("map count");

    let second = register_test_tenant(&db.owner, &path)
        .await
        .expect("the second registration succeeds");
    assert_eq!(
        second.created, 0,
        "the second registration creates no rows: {second:?}"
    );
    assert_eq!(second.tenant_id, tenant, "the tenant id is stable");
    assert_eq!(
        before,
        row_counts(&db.super_pool, tenant).await,
        "the second registration changes no fixture-table row count"
    );
    let workflow_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workflow WHERE tenant_id = $1")
            .bind(tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("workflow count after");
    let map_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM process_map WHERE tenant_id = $1")
            .bind(tenant)
            .fetch_one(&db.super_pool)
            .await
            .expect("map count after");
    assert_eq!(
        workflow_before, workflow_after,
        "no new workflow on re-registration"
    );
    assert_eq!(map_before, map_after, "no new map on re-registration");
}
