//! The Platform surface against a REAL server, a REAL database and a stub upstream.
//!
//! `cargo test -p conveyor-api --test platform_provisioning`.
//!
//! The stub is one axum server playing the three services the wizard talks to (Keycloak
//! admin, provisioning, billing) and the secure-apps token endpoint. What is proven here is
//! the conveyor's own contract — auth, ordering, the local rows, and the refusal paths — not
//! the upstreams' behaviour, which their own suites own.
//!
//! Three promises, each a way this could be wrong in production:
//! 1. a tenant admin is refused; a super-admin is admitted;
//! 2. create writes the tenant with PROVISIONING's id, the invited person and the admin
//!    membership, and a provisioning failure writes nothing;
//! 3. billing is readable by the tenant's own admin and refused to a member.

use crate::support;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use conveyor_store::signup;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use uuid::Uuid;

struct Stub {
    tenant_id: Uuid,
    users: Mutex<HashMap<String, Uuid>>,
    provision_fail: bool,
    minted: Mutex<bool>,
}

async fn token() -> Json<Value> {
    Json(json!({"access_token": "svc-token", "expires_in": 3600, "token_type": "Bearer"}))
}

async fn provision(State(stub): State<Arc<Stub>>, body: Json<Value>) -> (StatusCode, Json<Value>) {
    if stub.provision_fail {
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"detail": "upstream exploded"})),
        );
    }
    let licence_token = {
        let mut minted = stub.minted.lock().expect("stub lock");
        if *minted {
            None
        } else {
            *minted = true;
            Some("raw-licence-once".to_owned())
        }
    };
    let keycloak_user_id = body
        .get("keycloak_user_id")
        .and_then(Value::as_str)
        .unwrap_or_default();
    (
        StatusCode::CREATED,
        Json(json!({
            "idempotency_key": body.get("idempotency_key").cloned().unwrap_or(Value::Null),
            "status": "success",
            "tenant_id": stub.tenant_id,
            "keycloak_user_id": keycloak_user_id,
            "already_existed": true,
            "temporary_password": null,
            "licenses": [{"app_key": "conveyor", "license_id": "lic-1", "token": licence_token}],
            "warnings": [],
            "partial_failures": [],
            "replayed": false
        })),
    )
}

async fn find_user(
    State(stub): State<Arc<Stub>>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    let email = query.get("email").cloned().unwrap_or_default();
    let created = stub.users.lock().expect("stub lock").get(&email).copied();
    match created {
        None => Json(json!([])),
        Some(id) => Json(json!([{"id": id.to_string(), "username": email, "email": email}])),
    }
}

async fn create_user(State(stub): State<Arc<Stub>>, body: Json<Value>) -> StatusCode {
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    stub.users
        .lock()
        .expect("stub lock")
        .entry(email)
        .or_insert_with(Uuid::now_v7);
    StatusCode::CREATED
}

async fn email(_id: Path<String>) -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn active_licence() -> Json<Value> {
    Json(json!({"active": true, "status": "active", "expires_at": null}))
}

async fn billing(Path(_id): Path<String>) -> Json<Value> {
    Json(
        json!({"data": {"licenses": [{"app_key": "conveyor", "costs": {"billed_cost_usd": "1.20"}}]}, "meta": {}}),
    )
}

async fn costs(Path(_id): Path<String>) -> Json<Value> {
    Json(json!({"data": {"by_project": [], "total_cost_usd": "1.20"}, "meta": {}}))
}

async fn actors(Path(_id): Path<String>) -> Json<Value> {
    Json(json!({"data": {"by_actor": [], "total_cost_usd": "1.20"}, "meta": {}}))
}

/// Start the stub; `provision_fail` makes `/api/provision` answer 500.
async fn start_stub(provision_fail: bool) -> (String, Uuid) {
    let tenant_id = Uuid::now_v7();
    let stub = Arc::new(Stub {
        tenant_id,
        users: Mutex::new(HashMap::new()),
        provision_fail,
        minted: Mutex::new(false),
    });
    let app = Router::new()
        .route("/token", post(token))
        .route(
            "/realms/conveyor/protocol/openid-connect/token",
            post(token),
        )
        .route("/api/provision", post(provision))
        .route("/admin/realms/conveyor/users", get(find_user))
        .route("/admin/realms/conveyor/users", post(create_user))
        .route(
            "/admin/realms/conveyor/users/{id}/execute-actions-email",
            put(email),
        )
        .route("/licenses/active", get(active_licence))
        .route("/api/billing/tenant/{id}", get(billing))
        .route("/api/costs/tenant/{id}", get(costs))
        .route("/api/costs/tenant/{id}/actors", get(actors))
        .with_state(stub);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub server");
    });
    (format!("http://{addr}"), tenant_id)
}

fn config_with_services(pg: &support::Pg, stub: &str) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let base = stub.to_owned();
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "CONVEYOR_SIGNUP_ENABLED" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "LICENCES_BASE_URL" => Some(base.clone()),
        "SERVICE_TOKEN_URL" => Some(format!("{base}/token")),
        "SERVICE_CLIENT_ID" => Some("conveyor-backend".into()),
        "SERVICE_CLIENT_SECRET" => Some("test-secret".into()),
        "PROVISIONING_BASE_URL" => Some(base.clone()),
        "BILLING_BASE_URL" => Some(base.clone()),
        "KEYCLOAK_ADMIN_URL" => Some(base.clone()),
        "KEYCLOAK_ADMIN_REALM" => Some("conveyor".into()),
        "KEYCLOAK_ADMIN_CLIENT_ID" => Some("conveyor-backend".into()),
        "KEYCLOAK_ADMIN_CLIENT_SECRET" => Some("admin-secret".into()),
        _ => None,
    })
    .expect("test config")
}

async fn make_super_admin(pg: &support::Pg, login: &str) {
    let subject = format!("dev:{login}");
    sqlx::query(
        "INSERT INTO platform_admin (user_id)
         SELECT id FROM app_user WHERE oidc_subject = $1
         ON CONFLICT (user_id) DO NOTHING",
    )
    .bind(subject)
    .execute(&pg.owner)
    .await
    .expect("grant platform_admin");
}

async fn pending_signup(pg: &support::Pg, email: &str, name: &str) -> signup::SignupRow {
    signup::insert_pending(
        &pg.owner,
        signup::NewSignup {
            email,
            name,
            company: None,
            message: None,
            locale: None,
            source: "web",
            intake_client: Some("fr-signup-intake"),
        },
    )
    .await
    .expect("insert the pending signup")
    .expect("a new pending signup row")
}

// @verify=T11-CON05.1
#[tokio::test]
async fn super_admin_only_and_the_create_sequence_writes_the_local_rows() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-a", "bob", "Bob").await;
    // `support::seed` makes every login an admin; demote bob so dev-a has one admin.
    let tenant_a = conveyor_domain::TenantId::from_uuid(seeded.tenant_id).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant_a)
        .await
        .expect("scope");
    sqlx::query(
        "UPDATE membership SET role = 'member'
          WHERE user_id = (SELECT id FROM app_user WHERE oidc_subject = 'dev:bob')",
    )
    .execute(&mut *tx)
    .await
    .expect("demote bob");
    tx.commit().await.expect("commit");
    make_super_admin(&pg, "alice").await;

    let (stub, provisioning_tenant_id) = start_stub(false).await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;

    // A tenant admin (not a super-admin) is refused.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/platform/tenants",
            Some("dev:bob"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 403, "a non-super-admin must be refused: {body}");

    // The super-admin sees the seeded tenant.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/platform/tenants",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    // The platform list is every tenant: the fixture's dev-a and the kata tenant that
    // 0113_kata_tenant.sql seeds. Find dev-a by slug rather than by position.
    let listed = body.as_array().expect("array");
    assert_eq!(
        listed.len(),
        2,
        "dev-a and the migration's kata tenant are both platform tenants: {body}"
    );
    let dev_a = listed
        .iter()
        .find(|tenant| tenant["slug"] == "dev-a")
        .expect("dev-a is listed");
    // The shared fixture seeds `dev:reviewer` (an owner) and `dev:reviewer2` (the §6.5 second
    // approver, an admin) alongside alice's admin, so the platform row counts three
    // administration-capable members.
    assert_eq!(dev_a["admins"], 3);
    assert!(
        listed.iter().any(|tenant| tenant["slug"] == "kata"),
        "the migration's kata tenant is listed: {body}"
    );

    // Create: the local id is PROVISIONING's, not one we minted.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/platform/tenants",
            Some("dev:alice"),
            &[],
            Some(json!({
                "name": "Acme",
                "slug": "acme",
                "admin_email": "owner@acme.example",
                "admin_name": "Acme Owner"
            })),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        body["provisioning"]["tenant_id"],
        provisioning_tenant_id.to_string()
    );
    assert_eq!(body["tenant"]["id"], provisioning_tenant_id.to_string());
    assert_eq!(body["tenant"]["licence"]["status"], "active");
    assert_eq!(body["email_sent"], true);

    // The rows exist and the membership is admin.
    let tenant = conveyor_domain::TenantId::from_uuid(provisioning_tenant_id).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    let (members, admins): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE role = 'admin') FROM membership WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count");
    tx.commit().await.expect("commit");
    assert_eq!((members, admins), (1, 1));

    let email: String =
        sqlx::query_scalar("SELECT email FROM app_user WHERE lower(email) = 'owner@acme.example'")
            .fetch_one(&pg.owner)
            .await
            .expect("app_user");
    assert_eq!(email, "owner@acme.example");

    // The same slug again is a conflict before any external call.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/platform/tenants",
            Some("dev:alice"),
            &[],
            Some(json!({"name": "Acme 2", "slug": "acme", "admin_email": "x@y.example"})),
        )
        .await;
    assert_eq!(status, 409, "{body}");

    // The recovery invite writes a pending admin invite.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/platform/tenants/{}/invite-admin", seeded.tenant_id),
            Some("dev:alice"),
            &[],
            Some(json!({"email": "new-admin@acme.example", "name": "New Admin"})),
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let mut tx = conveyor_store::begin_scoped(
        &pg.owner,
        conveyor_domain::TenantId::from_uuid(seeded.tenant_id).expect("id"),
    )
    .await
    .expect("scope");
    let (role, status_text): (String, String) = sqlx::query_as(
        "SELECT role, status FROM invite WHERE tenant_id = $1 AND lower(email) = 'new-admin@acme.example'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *tx)
    .await
    .expect("invite");
    tx.commit().await.expect("commit");
    assert_eq!((role.as_str(), status_text.as_str()), ("admin", "pending"));
}

// @verify=T11-CON05.2
#[tokio::test]
async fn a_provisioning_failure_writes_no_tenant_row() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;

    let (stub, _tenant) = start_stub(true).await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/platform/tenants",
            Some("dev:alice"),
            &[],
            Some(json!({"name": "Broken", "slug": "broken", "admin_email": "b@broken.example"})),
        )
        .await;
    assert_eq!(status, 502, "{body}");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant WHERE slug = 'broken'")
        .fetch_one(&pg.owner)
        .await
        .expect("count");
    assert_eq!(count, 0, "a failed provision must leave no local row");
}

#[tokio::test]
async fn billing_is_readable_by_the_tenant_admin_and_refused_to_a_member() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-a", "bob", "Bob").await;
    // `support::seed` makes every login an admin; demote bob so the role check is the subject.
    let tenant = conveyor_domain::TenantId::from_uuid(seeded.tenant_id).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    sqlx::query(
        "UPDATE membership SET role = 'member'
          WHERE user_id = (SELECT id FROM app_user WHERE oidc_subject = 'dev:bob')",
    )
    .execute(&mut *tx)
    .await
    .expect("demote bob");
    tx.commit().await.expect("commit");

    let (stub, _tenant) = start_stub(false).await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;

    // The seeded admin is an ADMIN of dev-a (support::seed grants admin to the first login).
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/tenants/{}/billing", seeded.tenant_id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["billing"]["available"], true);
    assert_eq!(body["costs"]["available"], true);
    assert_eq!(body["actors"]["available"], true);

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/tenants/{}/billing", seeded.tenant_id),
            Some("dev:bob"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 403, "a member must not read spend: {body}");
}

/// @verify=TR.1
#[tokio::test]
async fn provisioned_tenant_has_process_catalogue_and_is_schedulable() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;

    let (stub, provisioning_tenant_id) = start_stub(false).await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/platform/tenants",
            Some("dev:alice"),
            &[],
            Some(json!({
                "name": "Provisioned Catalogue",
                "slug": "prov-cat",
                "admin_email": "owner@prov-cat.example",
                "admin_name": "Prov Owner"
            })),
        )
        .await;
    assert_eq!(status, 201, "create provisions the tenant: {body}");
    let tenant = conveyor_domain::TenantId::from_uuid(provisioning_tenant_id).expect("tenant");

    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    let published_processes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count published processes");
    let active_prompts: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM prompt WHERE tenant_id = $1 AND status = 'active'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count active prompts");
    tx.commit().await.expect("commit");
    assert!(
        published_processes > 0,
        "the provisioned tenant owns published processes"
    );
    assert!(
        active_prompts > 0,
        "the provisioned tenant owns active prompts"
    );
    let missing = conveyor_store::schedule::missing_default_schedules(&pg.owner, tenant)
        .await
        .expect("read default schedules");
    assert!(
        missing.is_empty(),
        "the provisioned tenant owns its default schedules: {missing:?}"
    );

    // The tenant readiness read reports it schedulable with no gaps.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/platform/tenants/{provisioning_tenant_id}/readiness"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["schedulable"], true,
        "the provisioned tenant is schedulable: {body}"
    );
    assert_eq!(body["gaps"], json!([]), "no gaps: {body}");

    // A retry converges the catalogue without duplicating it.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/platform/tenants/{provisioning_tenant_id}/retry"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "retry converges: {body}");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    let published_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM process WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count published processes after retry");
    tx.commit().await.expect("commit");
    assert_eq!(
        published_after, published_processes,
        "a retry duplicates no process"
    );
}

/// @verify=PRV.P3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn removal_revokes_outstanding_tokens() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    make_super_admin(&pg, "alice").await;
    let (stub, stub_tenant) = start_stub(false).await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;
    let row = pending_signup(&pg, "remove@acme.example", "Remove Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Removal Workspace"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["approval"]["tenant_id"], stub_tenant.to_string());

    let tenant = conveyor_domain::TenantId::from_uuid(stub_tenant).expect("tenant");
    let user_id: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE lower(email) = 'remove@acme.example'")
            .fetch_one(&pg.owner)
            .await
            .expect("the first user exists");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    let secrets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count the licence secret");
    let members: i64 = sqlx::query_scalar("SELECT count(*) FROM membership WHERE tenant_id = $1")
        .bind(stub_tenant)
        .fetch_one(&mut *tx)
        .await
        .expect("count memberships");
    tx.commit().await.expect("commit");
    assert_eq!(
        secrets, 1,
        "an outstanding one-time licence token is sealed"
    );
    assert_eq!(members, 1, "the first user's membership exists");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal", row.id),
            Some("dev:bob"),
            &[],
            Some(json!({})),
        )
        .await;
    assert_eq!(status, 403, "a non-super-admin must be refused: {body}");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"reason": "customer asked for removal"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["approval"]["status"], "removed");
    let removal = &body["approval"]["removal"];
    assert_eq!(removal["state"], "removed");
    assert_eq!(removal["outcome"], "removed");
    assert_eq!(removal["approved_via"], "onboarding");
    assert!(removal["approved_by"].as_str().is_some());
    assert_eq!(removal["reason"], "customer asked for removal");
    for step in ["membership", "tenant", "user", "tokens"] {
        assert_eq!(
            removal["steps"][step]["status"], "ok",
            "step {step}: {body}"
        );
    }
    assert_eq!(
        removal["steps"]["tokens"]["detail"]["secret_name"],
        "licence.token"
    );
    assert_eq!(removal["steps"]["tokens"]["detail"]["deleted"], json!(1));
    assert_eq!(
        removal["steps"]["membership"]["detail"]["deleted"],
        json!(1)
    );
    assert_eq!(removal["steps"]["tenant"]["detail"]["deleted"], json!(true));
    assert_eq!(removal["steps"]["user"]["detail"]["deleted"], json!(true));

    let tenants: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant WHERE id = $1")
        .bind(stub_tenant)
        .fetch_one(&pg.owner)
        .await
        .expect("count tenants after removal");
    assert_eq!(tenants, 0, "the tenant row is removed");
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM app_user WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pg.owner)
        .await
        .expect("count users after removal");
    assert_eq!(users, 0, "the first user is removed");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope after");
    let secrets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count licence secrets after removal");
    let members: i64 = sqlx::query_scalar("SELECT count(*) FROM membership WHERE tenant_id = $1")
        .bind(stub_tenant)
        .fetch_one(&mut *tx)
        .await
        .expect("count memberships after removal");
    tx.commit().await.expect("commit after");
    assert_eq!(secrets, 0, "every outstanding licence token is revoked");
    assert_eq!(members, 0, "the membership is removed");

    let stored = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the signup request row and its evidence survive");
    assert_eq!(stored.status, "removed");
    let stored_removal = stored.removal.expect("removal evidence");
    assert_eq!(stored_removal["state"], "removed");
    assert_eq!(stored_removal["reason"], "customer asked for removal");
    assert_eq!(stored_removal["execution"]["scope"], "local");
}

/// @verify=PRV.P3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn removal_retry_is_idempotent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    make_super_admin(&pg, "alice").await;
    let (stub, stub_tenant) = start_stub(false).await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;
    let row = pending_signup(&pg, "retry-remove@acme.example", "Retry Remove Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"tenantName": "Retry Removal Workspace"})),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["approval"]["tenant_id"], stub_tenant.to_string());

    let user_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM app_user WHERE lower(email) = 'retry-remove@acme.example'",
    )
    .fetch_one(&pg.owner)
    .await
    .expect("the first user");
    // A foreign-key reference from another tenant makes the USER deletion fail. The removal
    // order deletes the membership and the tenant first, so this failure lands AFTER the
    // tenant row is gone — the exact state PRV.P3.2 names.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope blocker");
    sqlx::query(
        "INSERT INTO invite (tenant_id, email, role, status, invited_by)
         VALUES ($1, 'blocker@example.test', 'member', 'pending', $2)",
    )
    .bind(seeded.tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert the blocking invite");
    tx.commit().await.expect("commit blocker");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal", row.id),
            Some("dev:alice"),
            &[],
            Some(json!({"reason": "retry test"})),
        )
        .await;
    assert_eq!(status, 500, "removal fails at the user step: {body}");
    assert_eq!(body["type"], "removal_failed");

    let tenants: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant WHERE id = $1")
        .bind(stub_tenant)
        .fetch_one(&pg.owner)
        .await
        .expect("count tenants");
    assert_eq!(tenants, 0, "the tenant row was deleted before the failure");
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM app_user WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pg.owner)
        .await
        .expect("count users");
    assert_eq!(users, 1, "the failed user step leaves the user in place");
    let stored = signup::load(&pg.owner, row.id)
        .await
        .expect("load")
        .expect("the removal record");
    assert_eq!(stored.status, "removed");
    let failed = stored.removal.clone().expect("failed removal record");
    assert_eq!(failed["state"], "failed");
    assert_eq!(failed["failed_step"], "user");
    assert_eq!(failed["steps"]["membership"]["status"], "ok");
    assert_eq!(failed["steps"]["tenant"]["status"], "ok");
    assert_eq!(failed["steps"]["user"]["status"], "failed");
    assert!(
        failed["steps"].get("tokens").is_none(),
        "the tokens step did not run yet: {failed}"
    );

    // Clear the blocker so the retry converges.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope unblock");
    sqlx::query(
        "DELETE FROM invite WHERE tenant_id = $1 AND lower(email) = 'blocker@example.test'",
    )
    .bind(seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect("delete the blocking invite");
    tx.commit().await.expect("commit unblock");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:bob"),
            &[],
            None,
        )
        .await;
    assert_eq!(
        status, 403,
        "a non-super-admin must be refused on removal-retry: {body}"
    );

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "retry converges: {body}");
    assert_eq!(body["approval"]["status"], "removed");
    let converged = body["approval"]["removal"].clone();
    assert_eq!(converged["state"], "removed");
    assert_eq!(converged["outcome"], "removed");
    // The completed steps were skipped, not re-run: their first-attempt deletion counts stay.
    assert_eq!(
        converged["steps"]["membership"]["detail"]["deleted"],
        json!(1)
    );
    assert_eq!(
        converged["steps"]["membership"]["at"],
        failed["steps"]["membership"]["at"]
    );
    assert_eq!(
        converged["steps"]["tenant"]["detail"]["deleted"],
        json!(true)
    );
    assert_eq!(
        converged["steps"]["tenant"]["at"],
        failed["steps"]["tenant"]["at"]
    );
    // The remaining steps ran once and converged.
    assert_eq!(converged["steps"]["user"]["status"], "ok");
    assert_eq!(converged["steps"]["user"]["detail"]["deleted"], json!(true));
    assert_eq!(converged["steps"]["tokens"]["status"], "ok");
    assert_eq!(converged["steps"]["tokens"]["detail"]["deleted"], json!(1));

    let tenants: i64 = sqlx::query_scalar("SELECT count(*) FROM tenant WHERE id = $1")
        .bind(stub_tenant)
        .fetch_one(&pg.owner)
        .await
        .expect("count tenants after retry");
    assert_eq!(tenants, 0);
    let users: i64 = sqlx::query_scalar("SELECT count(*) FROM app_user WHERE id = $1")
        .bind(user_id)
        .fetch_one(&pg.owner)
        .await
        .expect("count users after retry");
    assert_eq!(users, 0, "the first user is removed by the retry");
    let tenant = conveyor_domain::TenantId::from_uuid(stub_tenant).expect("tenant");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope after retry");
    let secrets: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM secret WHERE tenant_id = $1 AND name = 'licence.token'",
    )
    .bind(stub_tenant)
    .fetch_one(&mut *tx)
    .await
    .expect("count secrets after retry");
    let members: i64 = sqlx::query_scalar("SELECT count(*) FROM membership WHERE tenant_id = $1")
        .bind(stub_tenant)
        .fetch_one(&mut *tx)
        .await
        .expect("count memberships after retry");
    tx.commit().await.expect("commit after retry");
    assert_eq!(secrets, 0, "the retry revokes the outstanding token");
    assert_eq!(members, 0);

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/removal-retry", row.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "a further retry is a no-op: {body}");
    assert_eq!(
        body["approval"]["removal"], converged,
        "a further retry returns the same removed outcome"
    );
}

/// @verify=PRV.P3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stuck_request_resolves_with_outcome() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-b", "bob", "Bob").await;
    make_super_admin(&pg, "alice").await;
    let (stub, _tenant) = start_stub(false).await;
    let running = support::Running::start_with_config(config_with_services(&pg, &stub)).await;

    let stuck = pending_signup(&pg, "stuck@acme.example", "Stuck Owner").await;
    let stuck_steps = json!({
        "identity": {"status": "ok", "at": "2026-12-01T00:00:00Z"},
        "provision": {"status": "failed", "at": "2026-12-01T00:00:00Z", "code": "upstream_failed"},
        "email": {"status": "pending", "at": "2026-12-01T00:00:00Z"}
    });
    sqlx::query(
        "UPDATE signup_approvals
            SET status = 'approved',
                decided_at = now(),
                decided_by = (SELECT id::text FROM app_user WHERE oidc_subject = 'dev:alice'),
                decided_via = 'onboarding',
                decider_actor = 'super_admin:alice',
                steps = $2,
                steps_attempts = $3
          WHERE id = $1",
    )
    .bind(stuck.id)
    .bind(&stuck_steps)
    .bind(signup::PROVISIONING_RETRY_BUDGET)
    .execute(&pg.owner)
    .await
    .expect("mark the approved request stuck");

    let early = pending_signup(&pg, "early@acme.example", "Early Owner").await;
    sqlx::query(
        "UPDATE signup_approvals
            SET status = 'approved',
                decided_at = now(),
                decided_by = (SELECT id::text FROM app_user WHERE oidc_subject = 'dev:alice'),
                decided_via = 'onboarding',
                decider_actor = 'super_admin:alice',
                steps = $2,
                steps_attempts = $3
          WHERE id = $1",
    )
    .bind(early.id)
    .bind(&stuck_steps)
    .bind(signup::PROVISIONING_RETRY_BUDGET - 1)
    .execute(&pg.owner)
    .await
    .expect("mark the early request approved");
    let pending_row = pending_signup(&pg, "pending-resolve@acme.example", "Pending Owner").await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals?status=needs_attention",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = body["items"].as_array().expect("items");
    assert!(
        items.iter().any(|item| item["id"] == stuck.id.to_string()),
        "the stuck request is in the operator queue: {body}"
    );

    let resolve_body = json!({
        "outcome": "abandoned",
        "reason": "provisioning failed after the retry budget",
        "evidence": ["ticket:2440", "run:provision-123"]
    });
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", stuck.id),
            Some("dev:bob"),
            &[],
            Some(resolve_body.clone()),
        )
        .await;
    assert_eq!(status, 403, "a non-super-admin must be refused: {body}");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", early.id),
            Some("dev:alice"),
            &[],
            Some(resolve_body.clone()),
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "retry_budget_not_exhausted");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/retry", stuck.id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(
        status, 409,
        "a request past its retry budget refuses another retry: {body}"
    );
    assert_eq!(body["type"], "retry_budget_exhausted");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", stuck.id),
            Some("dev:alice"),
            &[],
            Some(json!({
                "outcome": "removed",
                "reason": "resolve must not claim a removal it did not do",
                "evidence": ["ticket:2440"]
            })),
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_request_body");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", pending_row.id),
            Some("dev:alice"),
            &[],
            Some(resolve_body.clone()),
        )
        .await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["type"], "approval_not_approved");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/resolve", stuck.id),
            Some("dev:alice"),
            &[],
            Some(resolve_body),
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["approval"]["status"], "removed");
    let resolution = &body["approval"]["removal"];
    assert_eq!(resolution["state"], "resolved");
    assert_eq!(resolution["kind"], "resolve");
    assert_eq!(resolution["outcome"], "abandoned");
    assert_eq!(
        resolution["reason"],
        "provisioning failed after the retry budget"
    );
    assert_eq!(
        resolution["evidence"],
        json!(["ticket:2440", "run:provision-123"])
    );
    assert_eq!(
        resolution["retry_budget"],
        json!(signup::PROVISIONING_RETRY_BUDGET)
    );
    assert_eq!(
        resolution["attempts"],
        json!(signup::PROVISIONING_RETRY_BUDGET)
    );
    assert!(resolution["resolved_by"].as_str().is_some());
    assert!(resolution["resolved_at"].as_str().is_some());
    assert_eq!(resolution["pending_steps"][0]["step"], "provision");

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals?status=needs_attention",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = body["items"].as_array().expect("items");
    assert!(
        !items.iter().any(|item| item["id"] == stuck.id.to_string()),
        "the resolved request left the pending queue: {body}"
    );

    let stored = signup::load(&pg.owner, stuck.id)
        .await
        .expect("load")
        .expect("the resolved request row survives");
    assert_eq!(stored.status, "removed");
    let stored_resolution = stored.removal.expect("resolution evidence");
    assert_eq!(stored_resolution["state"], "resolved");
    assert_eq!(stored_resolution["outcome"], "abandoned");
}
