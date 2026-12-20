//! The guarded tenant-erasure route: dry run, execute, idempotent replay and every refusal.
//!
//! Every case runs against a real Postgres 18 created by `common` and the embedded baseline, so the
//! FK order and the quiescence predicate are exercised against the captured schema. The write is
//! irreversible, so each refusal also asserts that nothing was deleted.

#[path = "common/mod.rs"]
mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use chrono::{DateTime, Utc};
use conveyor_licenses::auth::{JwtVerifier, UnavailableJwks, User};
use conveyor_licenses::config::Config;
use conveyor_licenses::db;
use conveyor_licenses::router::tenant_erase::{
    internal_tenant_erase_execute, internal_tenant_erase_plan,
};
use conveyor_licenses::state::AppState;
use serde_json::{Value, json};
use tower::ServiceExt;
use uuid::Uuid;

const TENANT_ARCHIVED: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e01);
const TENANT_LIVE: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e02);

const APP: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e11);
const PLAN: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e12);
const BUNDLE: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e13);

const SUBJECT_ORPHAN: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e21);
const SUBJECT_SHARED: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e22);

const L_REVOKED_A: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e31);
const L_REVOKED_B: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e32);
const L_LIVE_ELSEWHERE: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e33);
const L_ACTIVE_ARCHIVED: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e34);
const TOKEN: Uuid = Uuid::from_u128(0x0000_0000_0000_7000_8000_0000_0000_0e41);

fn at(value: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(value)
        .expect("rfc3339 instant")
        .with_timezone(&Utc)
}

fn state(pool: sqlx::PgPool) -> AppState {
    AppState::new(
        pool,
        Config {
            port: 0,
            environment: "test".to_owned(),
            version: "0.0.0".to_owned(),
            trusted_issuers: Vec::new(),
            introspect_require_auth: false,
            service_actor_id: None,
        },
        JwtVerifier::new(Vec::new(), Arc::new(UnavailableJwks)),
    )
}

fn route(db: &common::TestDb, roles: &[&str]) -> Router {
    let user = User {
        realm_roles: roles.iter().map(|role| (*role).to_owned()).collect(),
        ..User::default()
    };
    Router::new()
        .route(
            "/internal/tenants/{tenant_id}/erase",
            get(internal_tenant_erase_plan).post(internal_tenant_erase_execute),
        )
        .layer(axum::Extension(user))
        .with_state(state(db.pool.clone()))
}

async fn call(app: Router, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))
        .expect("request");
    let response = app.oneshot(request).await.expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 256 * 1024)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn tenant(db: &common::TestDb, id: Uuid, name: &str, archived: bool) {
    sqlx::query(
        "INSERT INTO tenants
             (id, name, kind, created_at, owner_key, byo_mode, archived_at)
         VALUES ($1, $2, 'customer', now(), 'owner-a', 'local_allowed', $3)",
    )
    .bind(id)
    .bind(name)
    .bind(archived.then(|| at("2026-06-01T00:00:00Z")))
    .execute(&db.pool)
    .await
    .expect("tenant");
}

async fn licence(
    db: &common::TestDb,
    id: Uuid,
    subject: Uuid,
    tenant: Uuid,
    status: &str,
    revoked: bool,
) {
    sqlx::query(
        "INSERT INTO license
             (id, subject_id, app_id, plan_id, tenant_id, status, starts_at, created_at, revoked_at)
         VALUES ($1, $2, $3, $4, $5, $6, now(), now(), $7)",
    )
    .bind(id)
    .bind(subject)
    .bind(APP)
    .bind(PLAN)
    .bind(tenant)
    .bind(status)
    .bind(revoked.then(|| at("2026-06-02T00:00:00Z")))
    .execute(&db.pool)
    .await
    .expect("license");
}

async fn seeded(active_elsewhere: bool) -> common::TestDb {
    let db = common::fresh().await;
    db::migrate(&db.pool).await.expect("migrate");

    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ('owner-a', 'Owner A')")
        .execute(&db.pool)
        .await
        .expect("tenant_owner");
    sqlx::query(
        "INSERT INTO app (id, key, name, created_at, audience, revoked)
         VALUES ($1, 'erase-app', 'Erase App', now(), 'platform', false)",
    )
    .bind(APP)
    .execute(&db.pool)
    .await
    .expect("app");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at, rate_limit_rpm, rate_limit_burst)
         VALUES ($1, $2, 'basic', 'Basic', now(), 60, 10)",
    )
    .bind(PLAN)
    .bind(APP)
    .execute(&db.pool)
    .await
    .expect("plan");
    sqlx::query(
        "INSERT INTO bundle (id, key, name, created_at) VALUES ($1, 'erase-b', 'erase-b', now())",
    )
    .bind(BUNDLE)
    .execute(&db.pool)
    .await
    .expect("bundle");

    tenant(&db, TENANT_ARCHIVED, "erase-me", true).await;
    tenant(&db, TENANT_LIVE, "keep-me", false).await;

    for (id, sub, tenant_id) in [
        (SUBJECT_ORPHAN, "sub-orphan", Some(TENANT_ARCHIVED)),
        (SUBJECT_SHARED, "sub-shared", Some(TENANT_ARCHIVED)),
    ] {
        sqlx::query(
            "INSERT INTO subject (id, keycloak_sub, keycloak_realm, created_at, tenant_id)
             VALUES ($1, $2, 'portal', now(), $3)",
        )
        .bind(id)
        .bind(sub)
        .bind(tenant_id)
        .execute(&db.pool)
        .await
        .expect("subject");
    }

    licence(
        &db,
        L_REVOKED_A,
        SUBJECT_ORPHAN,
        TENANT_ARCHIVED,
        "revoked",
        true,
    )
    .await;
    licence(
        &db,
        L_REVOKED_B,
        SUBJECT_SHARED,
        TENANT_ARCHIVED,
        "revoked",
        true,
    )
    .await;
    // The shared subject keeps a live licence in another tenant, so the erase must NOT remove it.
    licence(
        &db,
        L_LIVE_ELSEWHERE,
        SUBJECT_SHARED,
        TENANT_LIVE,
        "active",
        false,
    )
    .await;

    sqlx::query(
        "INSERT INTO token (id, license_id, token_hash, token_type, created_at)
         VALUES ($1, $2, 'hash', 'api', now())",
    )
    .bind(TOKEN)
    .bind(L_REVOKED_A)
    .execute(&db.pool)
    .await
    .expect("token");

    sqlx::query(
        "INSERT INTO tenant_bundle (tenant_id, bundle_id, created_at) VALUES ($1, $2, now())",
    )
    .bind(TENANT_ARCHIVED)
    .bind(BUNDLE)
    .execute(&db.pool)
    .await
    .expect("tenant_bundle");
    sqlx::query(
        "INSERT INTO tenant_app_grant (tenant_id, grantee_owner_key, granted_by, created_at)
         VALUES ($1, 'owner-a', 'test', now())",
    )
    .bind(TENANT_ARCHIVED)
    .execute(&db.pool)
    .await
    .expect("tenant_app_grant");
    sqlx::query(
        "INSERT INTO tenant_app_byo_mode (tenant_id, app_id, byo_mode, created_at, updated_at)
         VALUES ($1, $2, 'platform_only', now(), now())",
    )
    .bind(TENANT_ARCHIVED)
    .bind(APP)
    .execute(&db.pool)
    .await
    .expect("tenant_app_byo_mode");

    if active_elsewhere {
        // Same tenant, one live licence: the quiescence guard must refuse.
        licence(
            &db,
            L_ACTIVE_ARCHIVED,
            SUBJECT_ORPHAN,
            TENANT_ARCHIVED,
            "active",
            false,
        )
        .await;
    }
    db
}

async fn count(db: &common::TestDb, table: &str, tenant: Uuid) -> i64 {
    // `tenants` is keyed by id; every other table the erase touches carries tenant_id.
    let column = if table == "tenants" {
        "id"
    } else {
        "tenant_id"
    };
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM {table} WHERE {column} = $1"
    )))
    .bind(tenant)
    .fetch_one(&db.pool)
    .await
    .expect("count")
}

/// `token` has no tenant_id of its own: it belongs to a licence.
async fn token_count(db: &common::TestDb, tenant: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM token t JOIN license l ON l.id = t.license_id \
         WHERE l.tenant_id = $1",
    )
    .bind(tenant)
    .fetch_one(&db.pool)
    .await
    .expect("token count")
}

// ---------------------------------------------------------------- LIC-ERASE.1

#[tokio::test]
async fn the_dry_run_names_the_radius_and_the_plan_hash() {
    let db = seeded(false).await;
    let (status, body) = call(
        route(&db, &["tenant-erasure"]),
        "GET",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["exists"], true);
    assert_eq!(body["name"], "erase-me");
    assert_eq!(body["archived"], true);
    assert_eq!(body["licences"], 2, "{body}");
    assert_eq!(body["active_licences"], 0, "{body}");
    assert_eq!(body["tokens"], 1, "{body}");
    assert_eq!(body["subjects"], 2, "{body}");
    assert_eq!(body["grants"], 1, "{body}");
    assert_eq!(body["bundles"], 1, "{body}");
    assert_eq!(body["byo_modes"], 1, "{body}");
    let hash = body["plan_hash"].as_str().expect("plan_hash");
    assert_eq!(hash.len(), 64, "sha256 hex: {hash}");
    assert!(hash.chars().all(|c| c.is_ascii_hexdigit()), "{hash}");
}

// ---------------------------------------------------------------- LIC-ERASE.2

#[tokio::test]
async fn the_execute_destroys_every_row_and_replays_idempotently() {
    let db = seeded(false).await;
    let (_, plan) = call(
        route(&db, &["tenant-erasure"]),
        "GET",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        None,
    )
    .await;
    let body = json!({
        "confirm_name": "erase-me",
        "plan_hash": plan["plan_hash"].clone(),
    });
    let (status, erased) = call(
        route(&db, &["tenant-erasure"]),
        "POST",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{erased}");
    assert_eq!(erased["already_erased"], false);
    assert_eq!(erased["erased"]["licences"], 2, "{erased}");
    assert_eq!(erased["erased"]["tokens"], 1, "{erased}");
    assert_eq!(erased["erased"]["grants"], 1, "{erased}");
    assert_eq!(erased["erased"]["bundles"], 1, "{erased}");
    assert_eq!(erased["erased"]["byo_modes"], 1, "{erased}");
    // The orphan subject goes; the shared one survives on its other tenant's licence.
    assert_eq!(erased["erased"]["subjects"], 1, "{erased}");

    for table in [
        "tenants",
        "license",
        "tenant_bundle",
        "tenant_app_grant",
        "tenant_app_byo_mode",
    ] {
        assert_eq!(count(&db, table, TENANT_ARCHIVED).await, 0, "{table}");
    }
    assert_eq!(token_count(&db, TENANT_ARCHIVED).await, 0, "token");
    let subjects: i64 = sqlx::query_scalar("SELECT count(*) FROM subject WHERE id = ANY($1)")
        .bind(vec![SUBJECT_ORPHAN, SUBJECT_SHARED])
        .fetch_one(&db.pool)
        .await
        .expect("subjects");
    assert_eq!(subjects, 1, "only the shared subject survives");
    let shared_tenant: Option<Uuid> =
        sqlx::query_scalar("SELECT tenant_id FROM subject WHERE id = $1")
            .bind(SUBJECT_SHARED)
            .fetch_one(&db.pool)
            .await
            .expect("shared subject");
    assert_eq!(
        shared_tenant, None,
        "the shared subject must not keep pointing at the erased tenant"
    );
    let shared_survives: i64 = sqlx::query_scalar("SELECT count(*) FROM license WHERE id = $1")
        .bind(L_LIVE_ELSEWHERE)
        .fetch_one(&db.pool)
        .await
        .expect("shared licence");
    assert_eq!(
        shared_survives, 1,
        "the sibling tenant's licence is untouched"
    );
    assert_eq!(count(&db, "tenants", TENANT_LIVE).await, 1);

    // A retry with the same body is a success, not a 404.
    let (status, replay) = call(
        route(&db, &["tenant-erasure"]),
        "POST",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{replay}");
    assert_eq!(replay["already_erased"], true);
    assert_eq!(replay["erased"], Value::Null);
}

// ---------------------------------------------------------------- LIC-ERASE.3

#[tokio::test]
async fn a_caller_without_the_dedicated_role_is_refused() {
    let db = seeded(false).await;
    for roles in [
        vec!["service-internal"],
        vec!["license-admin"],
        vec!["license-manager"],
        vec![],
    ] {
        let (status, body) = call(
            route(&db, &roles),
            "GET",
            &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{roles:?}: {body}");
    }
    assert_eq!(count(&db, "license", TENANT_ARCHIVED).await, 2);
}

#[tokio::test]
async fn a_live_tenant_is_refused_before_anything_is_deleted() {
    let db = seeded(false).await;
    let (_, plan) = call(
        route(&db, &["tenant-erasure"]),
        "GET",
        &format!("/internal/tenants/{TENANT_LIVE}/erase"),
        None,
    )
    .await;
    let (status, body) = call(
        route(&db, &["tenant-erasure"]),
        "POST",
        &format!("/internal/tenants/{TENANT_LIVE}/erase"),
        Some(json!({"confirm_name": "keep-me", "plan_hash": plan["plan_hash"]})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["detail"]["error"], "tenant_not_archived", "{body}");
    assert_eq!(count(&db, "license", TENANT_LIVE).await, 1);
    assert_eq!(count(&db, "tenants", TENANT_LIVE).await, 1);
}

#[tokio::test]
async fn an_active_licence_makes_the_tenant_non_quiescent() {
    let db = seeded(true).await;
    let (_, plan) = call(
        route(&db, &["tenant-erasure"]),
        "GET",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        None,
    )
    .await;
    assert_eq!(plan["active_licences"], 1, "{plan}");
    let (status, body) = call(
        route(&db, &["tenant-erasure"]),
        "POST",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        Some(json!({"confirm_name": "erase-me", "plan_hash": plan["plan_hash"]})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["detail"]["error"], "tenant_not_quiescent", "{body}");
    assert_eq!(count(&db, "license", TENANT_ARCHIVED).await, 3);
}

#[tokio::test]
async fn a_wrong_name_or_a_stale_plan_hash_is_refused() {
    let db = seeded(false).await;
    let (_, plan) = call(
        route(&db, &["tenant-erasure"]),
        "GET",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        None,
    )
    .await;

    let (status, body) = call(
        route(&db, &["tenant-erasure"]),
        "POST",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        Some(json!({"confirm_name": "not-the-name", "plan_hash": plan["plan_hash"]})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["detail"]["error"], "confirm_name_mismatch", "{body}");

    let (status, body) = call(
        route(&db, &["tenant-erasure"]),
        "POST",
        &format!("/internal/tenants/{TENANT_ARCHIVED}/erase"),
        Some(json!({"confirm_name": "erase-me", "plan_hash": "0".repeat(64)})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["detail"]["error"], "plan_changed", "{body}");

    assert_eq!(count(&db, "license", TENANT_ARCHIVED).await, 2);
    assert_eq!(count(&db, "tenants", TENANT_ARCHIVED).await, 1);
}
