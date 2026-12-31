//! Plan entitlements: migration 0005, the `large-model` plan registration, the plan API,
//! and the entitlement array exposed on `/license/introspect` and `/licenses/active`.

use crate::common;

use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get as route_get;
use conveyor_licenses::auth::{JwtVerifier, UnavailableJwks, User};
use conveyor_licenses::config::Config;
use conveyor_licenses::db;
use conveyor_licenses::router;
use conveyor_licenses::router::catalogue_apps::list_app_plans;
use conveyor_licenses::router::catalogue_plans::{create_plan, get_plan, list_plans, update_plan};
use conveyor_licenses::state::AppState;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;
use uuid::Uuid;

/// The migration text, applied after fixtures — the same bytes `db::migrate` embeds.
const MIGRATION: &str = include_str!("../migrations/0005_plan_entitlements.sql");

const OWNER: &str = "owner-a";

const INF_APP: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_0001);
const STANDARD_PLAN: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_0002);

fn config() -> Config {
    Config {
        port: 0,
        environment: "test".to_owned(),
        version: "0.0.0".to_owned(),
        trusted_issuers: Vec::new(),
        introspect_require_auth: false,
        service_actor_id: None,
    }
}

fn state(pool: PgPool) -> AppState {
    AppState::new(
        pool,
        config(),
        JwtVerifier::new(Vec::new(), Arc::new(UnavailableJwks)),
    )
}

fn admin() -> User {
    User {
        sub: "admin".to_owned(),
        realm_roles: vec!["license-admin".to_owned()],
        owner_key: Some(OWNER.to_owned()),
        ..User::default()
    }
}

async fn applied(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations WHERE success")
        .fetch_one(pool)
        .await
        .expect("read the migration ledger")
}

async fn assert_entitlements_column(pool: &PgPool) {
    let column: Option<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT data_type, is_nullable, column_default
           FROM information_schema.columns
          WHERE table_schema = 'public'
            AND table_name = 'plan'
            AND column_name = 'entitlements'",
    )
    .fetch_optional(pool)
    .await
    .expect("read the plan.entitlements column");
    let (data_type, is_nullable, default) = column.expect("plan.entitlements exists");
    assert_eq!(data_type, "ARRAY");
    assert_eq!(is_nullable, "NO");
    assert!(
        default
            .as_deref()
            .is_some_and(|value| value.contains("'{}'")),
        "default must be the empty text array: {default:?}"
    );
}

async fn insert_inference_router(pool: &PgPool) {
    sqlx::query("INSERT INTO app (id, key, name, created_at) VALUES ($1, 'inference-router', 'Inference Router', now())")
        .bind(INF_APP)
        .execute(pool)
        .await
        .expect("app");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, description, created_at,
                           rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly)
         VALUES ($1, $2, 'standard', 'Standard',
                 'Default per-tenant plan for Inference Router.', now(),
                 600, 60, 1000000, 50000000)",
    )
    .bind(STANDARD_PLAN)
    .bind(INF_APP)
    .execute(pool)
    .await
    .expect("standard plan");
}

/// @verify=PLANENT.MIG.1
#[tokio::test]
async fn migration_adds_entitlements_and_registers_large_model() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");
    insert_inference_router(&database.pool).await;

    sqlx::raw_sql(MIGRATION)
        .execute(&database.pool)
        .await
        .expect("apply 0005 against the existing inference-router app");
    assert_entitlements_column(&database.pool).await;

    // Existing plans keep their limits and read an empty entitlements array.
    let standard: (i32, i32, Option<i32>, Option<i32>, Vec<String>) = sqlx::query_as(
        "SELECT rate_limit_rpm, rate_limit_burst, quota_monthly, token_budget_monthly, entitlements
           FROM plan WHERE id = $1",
    )
    .bind(STANDARD_PLAN)
    .fetch_one(&database.pool)
    .await
    .expect("read standard plan");
    assert_eq!(
        standard,
        (
            600,
            60,
            Some(1_000_000),
            Some(50_000_000),
            Vec::<String>::new()
        ),
        "the standard plan is untouched and existing plans return []"
    );

    // The large-model plan is registered with the standard limits and its entitlement.
    #[derive(Debug, sqlx::FromRow)]
    struct LargeModelPlan {
        name: String,
        description: Option<String>,
        region_id: Option<Uuid>,
        duration_days: Option<i32>,
        rate_limit_rpm: i32,
        rate_limit_burst: i32,
        quota_monthly: Option<i32>,
        token_budget_monthly: Option<i32>,
        revoked: bool,
        entitlements: Vec<String>,
    }
    let large: LargeModelPlan = sqlx::query_as(
        "SELECT name, description, region_id, duration_days, rate_limit_rpm, rate_limit_burst,
                quota_monthly, token_budget_monthly, revoked, entitlements
           FROM plan
          WHERE app_id = $1 AND code = 'large-model'",
    )
    .bind(INF_APP)
    .fetch_one(&database.pool)
    .await
    .expect("read large-model plan");
    assert_eq!(large.name, "Inference Router — Large Model Access");
    assert!(
        large.description.as_deref().is_some_and(
            |description| description.contains("large") && description.contains("deepseek")
        ),
        "description explains the large (deepseek) entitlement: {:?}",
        large.description
    );
    assert_eq!(large.region_id, None, "global plan");
    assert_eq!(large.duration_days, None, "perpetual plan");
    assert_eq!(large.rate_limit_rpm, 600);
    assert_eq!(large.rate_limit_burst, 60);
    assert_eq!(large.quota_monthly, Some(1_000_000));
    assert_eq!(large.token_budget_monthly, Some(50_000_000));
    assert!(!large.revoked, "not revoked");
    assert_eq!(
        large.entitlements,
        vec!["inference-router:large".to_owned()]
    );

    let licences: i64 = sqlx::query_scalar("SELECT count(*) FROM license")
        .fetch_one(&database.pool)
        .await
        .expect("count licences");
    let tokens: i64 = sqlx::query_scalar("SELECT count(*) FROM token")
        .fetch_one(&database.pool)
        .await
        .expect("count tokens");
    assert_eq!(licences, 0, "no licence is created");
    assert_eq!(tokens, 0, "no token is created");

    // Re-running the migration statements is a no-op.
    sqlx::raw_sql(MIGRATION)
        .execute(&database.pool)
        .await
        .expect("re-apply 0005");
    let large_plans: i64 =
        sqlx::query_scalar("SELECT count(*) FROM plan WHERE app_id = $1 AND code = 'large-model'")
            .bind(INF_APP)
            .fetch_one(&database.pool)
            .await
            .expect("count large-model plans");
    assert_eq!(large_plans, 1, "the plan is not duplicated");
}

/// @verify=PLANENT.MIG.2
#[tokio::test]
async fn migration_is_safe_on_a_fresh_database() {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");
    // 0001 baseline through 0009 the paid-only add-on storage and the claude-code grant.
    assert_eq!(applied(&database.pool).await, 9);
    assert_entitlements_column(&database.pool).await;

    let large_model: i64 =
        sqlx::query_scalar("SELECT count(*) FROM plan WHERE code = 'large-model'")
            .fetch_one(&database.pool)
            .await
            .expect("count large-model plans");
    assert_eq!(
        large_model, 0,
        "without the inference-router app no large-model plan is inserted"
    );
}

async fn send(app: Router, method: &str, path: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder().method(method).uri(path);
    let request = match body {
        Some(body) => request
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request"),
        None => request.body(Body::empty()).expect("request"),
    };
    let response = app.oneshot(request).await.expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 512 * 1024)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

fn plan_route(pool: PgPool) -> Router {
    Router::new()
        .route("/plans", route_get(list_plans).post(create_plan))
        .route("/plans/{plan_id}", route_get(get_plan).patch(update_plan))
        .route("/apps/{app_id}/plans", route_get(list_app_plans))
        .layer(axum::Extension(admin()))
        .with_state(state(pool))
}

async fn plan_db() -> common::TestDb {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");
    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ($1, 'Owner A')")
        .bind(OWNER)
        .execute(&database.pool)
        .await
        .expect("tenant_owner");
    sqlx::query("INSERT INTO app (id, key, name, created_at) VALUES ($1, 'alpha', 'Alpha', now())")
        .bind(INF_APP)
        .execute(&database.pool)
        .await
        .expect("app");
    sqlx::query("INSERT INTO app_issuer (app_id, owner_key) VALUES ($1, $2)")
        .bind(INF_APP)
        .bind(OWNER)
        .execute(&database.pool)
        .await
        .expect("app_issuer");
    database
}

/// @verify=PLANENT.API.1
#[tokio::test]
async fn plan_api_reads_and_writes_entitlements() {
    let database = plan_db().await;

    // Create with entitlements.
    let (status, created) = send(
        plan_route(database.pool.clone()),
        "POST",
        "/plans",
        Some(json!({
            "app_id": INF_APP.to_string(),
            "code": "entitled",
            "name": "Entitled",
            "entitlements": ["inference-router:large", "beta:feature"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(
        created["entitlements"],
        json!(["inference-router:large", "beta:feature"])
    );
    let plan_id = created["id"].as_str().expect("plan id").to_owned();
    let path = format!("/plans/{plan_id}");

    // Single read, list read, and the app's plan list all carry the array.
    let (status, body) = send(plan_route(database.pool.clone()), "GET", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["entitlements"],
        json!(["inference-router:large", "beta:feature"])
    );

    let (status, body) = send(
        plan_route(database.pool.clone()),
        "GET",
        &format!("/plans?app_id={INF_APP}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let listed = body
        .as_array()
        .expect("array")
        .iter()
        .find(|row| row["id"] == plan_id.as_str())
        .expect("created plan in list");
    assert_eq!(
        listed["entitlements"],
        json!(["inference-router:large", "beta:feature"])
    );

    let (status, body) = send(
        plan_route(database.pool.clone()),
        "GET",
        &format!("/apps/{INF_APP}/plans"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let app_plan = body
        .as_array()
        .expect("array")
        .iter()
        .find(|row| row["id"] == plan_id.as_str())
        .expect("created plan in app plan list");
    assert_eq!(
        app_plan["entitlements"],
        json!(["inference-router:large", "beta:feature"])
    );

    // Omitting entitlements on create yields [].
    let (status, body) = send(
        plan_route(database.pool.clone()),
        "POST",
        "/plans",
        Some(json!({
            "app_id": INF_APP.to_string(),
            "code": "plain",
            "name": "Plain"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["entitlements"], json!([]));

    // PATCH replaces the array, and [] clears it.
    let (status, body) = send(
        plan_route(database.pool.clone()),
        "PATCH",
        &path,
        Some(json!({"entitlements": ["gamma"]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["entitlements"], json!(["gamma"]));

    let (status, body) = send(plan_route(database.pool.clone()), "GET", &path, None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["entitlements"], json!(["gamma"]));

    let (status, body) = send(
        plan_route(database.pool.clone()),
        "PATCH",
        &path,
        Some(json!({"entitlements": []})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["entitlements"], json!([]));

    // A non-array or non-string element is FastAPI's 422.
    for payload in [
        json!({"app_id": INF_APP.to_string(), "code": "bad", "name": "Bad", "entitlements": "x"}),
        json!({"app_id": INF_APP.to_string(), "code": "bad2", "name": "Bad", "entitlements": [1]}),
    ] {
        let (status, body) = send(
            plan_route(database.pool.clone()),
            "POST",
            "/plans",
            Some(payload),
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
    let (status, body) = send(
        plan_route(database.pool.clone()),
        "PATCH",
        &path,
        Some(json!({"entitlements": null})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}

const TENANT_A: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1001);
const TENANT_B: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1002);
const APP: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1101);
const PLAN_BASIC: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1201);
const PLAN_LARGE: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1202);
const SUBJECT_A: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1301);
const SUBJECT_B: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1302);
const LICENCE_A: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1401);
const LICENCE_B: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1402);
const TOKEN_A: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1501);
const TOKEN_B: Uuid = Uuid::from_u128(0x0000_0000_0000_2993_8000_0000_0000_1502);

const RAW_A: &str = "raw-plan-entitlements-a";
const RAW_B: &str = "raw-plan-entitlements-b";

/// Two tenants on the same `inference-router` app: A on the standard plan (no entitlements),
/// B on the large-model plan (`inference-router:large`).
async fn entitlement_db() -> common::TestDb {
    let database = common::fresh().await;
    db::migrate(&database.pool).await.expect("migrate");

    sqlx::query("INSERT INTO tenant_owner (key, display_name) VALUES ($1, 'Owner A')")
        .bind(OWNER)
        .execute(&database.pool)
        .await
        .expect("tenant_owner");
    sqlx::query(
        "INSERT INTO tenants (id, name, created_at, owner_key)
         VALUES ($1, 'tenant-a', now(), $2),
                ($3, 'tenant-b', now(), $2)",
    )
    .bind(TENANT_A)
    .bind(OWNER)
    .bind(TENANT_B)
    .execute(&database.pool)
    .await
    .expect("tenants");
    sqlx::query(
        "INSERT INTO app (id, key, name, created_at)
         VALUES ($1, 'inference-router', 'Inference Router', now())",
    )
    .bind(APP)
    .execute(&database.pool)
    .await
    .expect("app");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at)
         VALUES ($1, $2, 'standard', 'Standard', now())",
    )
    .bind(PLAN_BASIC)
    .bind(APP)
    .execute(&database.pool)
    .await
    .expect("standard plan");
    sqlx::query(
        "INSERT INTO plan (id, app_id, code, name, created_at, entitlements)
         VALUES ($1, $2, 'large-model', 'Inference Router — Large Model Access', now(),
                 ARRAY['inference-router:large']::text[])",
    )
    .bind(PLAN_LARGE)
    .bind(APP)
    .execute(&database.pool)
    .await
    .expect("large-model plan");
    sqlx::query(
        "INSERT INTO subject (id, keycloak_sub, keycloak_realm, created_at)
         VALUES ($1, '0195f48b-d000-7000-8000-000000002993', 'portal', now()),
                ($2, '0195f48b-d000-7000-8000-000000002994', 'portal', now())",
    )
    .bind(SUBJECT_A)
    .bind(SUBJECT_B)
    .execute(&database.pool)
    .await
    .expect("subjects");
    sqlx::query(
        "INSERT INTO license (id, subject_id, app_id, plan_id, status, starts_at, tenant_id)
         VALUES ($1, $3, $5, $6, 'active', now(), $7),
                ($2, $4, $5, $8, 'active', now(), $9)",
    )
    .bind(LICENCE_A)
    .bind(LICENCE_B)
    .bind(SUBJECT_A)
    .bind(SUBJECT_B)
    .bind(APP)
    .bind(PLAN_BASIC)
    .bind(TENANT_A)
    .bind(PLAN_LARGE)
    .bind(TENANT_B)
    .execute(&database.pool)
    .await
    .expect("licences");
    sqlx::query(
        "INSERT INTO token (id, license_id, token_hash, token_type, created_at)
         VALUES ($1, $2, $3, 'api', now()), ($4, $5, $6, 'api', now())",
    )
    .bind(TOKEN_A)
    .bind(LICENCE_A)
    .bind(db::tokens::hash_token(RAW_A))
    .bind(TOKEN_B)
    .bind(LICENCE_B)
    .bind(db::tokens::hash_token(RAW_B))
    .execute(&database.pool)
    .await
    .expect("tokens");

    database
}

async fn post_introspect(app: Router, raw: &str) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            Request::post("/license/introspect")
                .header("content-type", "application/json")
                .body(Body::from(json!({"token": raw}).to_string()))
                .expect("request"),
        )
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 256 * 1024)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// @verify=PLANENT.INTROSPECT.1
#[tokio::test]
async fn introspect_reports_plan_entitlements() {
    let database = entitlement_db().await;
    let app = router::router(state(database.pool.clone()));

    let (status, body) = post_introspect(app.clone(), RAW_A).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "standard");
    assert_eq!(body["plan"]["entitlements"], json!([]));

    let (status, body) = post_introspect(app, RAW_B).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "large-model");
    assert_eq!(
        body["plan"]["entitlements"],
        json!(["inference-router:large"])
    );
}

async fn get_active(app: Router, tenant: Uuid, raw: &str) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            Request::get(format!(
                "/licenses/active?tenant_id={tenant}&app_key=inference-router"
            ))
            .header("authorization", format!("Bearer {raw}"))
            .body(Body::empty())
            .expect("request"),
        )
        .await
        .expect("router answers");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 256 * 1024)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// @verify=PLANENT.ACTIVE.1
#[tokio::test]
async fn active_reports_plan_entitlements() {
    let database = entitlement_db().await;
    let app = router::router(state(database.pool.clone()));

    let (status, body) = get_active(app.clone(), TENANT_A, RAW_A).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "standard");
    assert_eq!(body["plan"]["entitlements"], json!([]));

    let (status, body) = get_active(app, TENANT_B, RAW_B).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["active"], true);
    assert_eq!(body["plan"]["code"], "large-model");
    assert_eq!(
        body["plan"]["entitlements"],
        json!(["inference-router:large"])
    );
}
