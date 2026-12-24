//! The Platform member and invite routes (conveyor#3583).
//!
//! Runs in the merged `conveyor-api` integration target (`all`), filter `platform_members`.
//!
//! The Platform surface now also manages a tenant's users: list the members, change a
//! member's role, remove a member, list invites, invite an email for any role and revoke a
//! pending invite. The routes take the same `PlatformOperator` as the tenant routes
//! (conveyor#3571) and share the store guards the `members.*` and `invites.*` actions
//! enforce (last-human-admin, version guard).

use crate::support;

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, post, put};
use axum::{Json, Router};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;
use uuid::Uuid;

const PORTAL_USER_HEADER: &str = "x-forwarded-user-authorization";

fn config(pg: &support::Pg, door_configured: bool, stub: Option<&str>) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let base = stub.map(str::to_owned);
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_ADMIN_DOOR_ISSUER" if door_configured => {
            Some("https://auth.example/realms/secure-apps".into())
        }
        "CONVEYOR_ADMIN_DOOR_AZP" if door_configured => Some("portal-bff-provisioner".into()),
        "CONVEYOR_ADMIN_DOOR_ROLE" if door_configured => Some("provision-caller".into()),
        "CONVEYOR_ADMIN_USER_ISSUER" if door_configured => {
            Some("https://auth.example/realms/portal".into())
        }
        "CONVEYOR_ADMIN_USER_ROLES" if door_configured => Some("platform-admin,super_admin".into()),
        "KEYCLOAK_ADMIN_URL" => base.clone(),
        "KEYCLOAK_ADMIN_REALM" => Some("conveyor".into()),
        "KEYCLOAK_ADMIN_CLIENT_ID" => Some("conveyor-backend".into()),
        "KEYCLOAK_ADMIN_CLIENT_SECRET" => Some("admin-secret".into()),
        "SERVICE_TOKEN_URL" => base.as_ref().map(|url| format!("{url}/token")),
        "SERVICE_CLIENT_ID" => Some("conveyor-backend".into()),
        "SERVICE_CLIENT_SECRET" => Some("test-secret".into()),
        _ => None,
    })
    .expect("test config")
}

/// A Keycloak admin stub: token, find-by-email, create, execute-actions-email.
struct KcStub {
    users: Mutex<HashMap<String, Uuid>>,
}

async fn kc_token() -> Json<Value> {
    Json(json!({"access_token": "svc-token", "expires_in": 3600, "token_type": "Bearer"}))
}

async fn kc_find(
    State(stub): State<Arc<KcStub>>,
    Query(query): Query<HashMap<String, String>>,
) -> Json<Value> {
    let email = query.get("email").cloned().unwrap_or_default();
    let found = stub
        .users
        .lock()
        .expect("stub lock")
        .get(&email.to_ascii_lowercase())
        .copied();
    match found {
        None => Json(json!([])),
        Some(id) => Json(json!([{"id": id.to_string(), "username": email, "email": email}])),
    }
}

async fn kc_create(State(stub): State<Arc<KcStub>>, body: Json<Value>) -> StatusCode {
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_ascii_lowercase();
    stub.users
        .lock()
        .expect("stub lock")
        .entry(email)
        .or_insert_with(Uuid::now_v7);
    StatusCode::CREATED
}

async fn kc_email(Path(_id): Path<String>) -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn start_kc_stub() -> String {
    let stub = Arc::new(KcStub {
        users: Mutex::new(HashMap::new()),
    });
    let app = Router::new()
        // The admin client mints its token from the realm's token endpoint derived
        // from KEYCLOAK_ADMIN_URL (`/realms/<realm>/protocol/openid-connect/token`).
        .route(
            "/realms/conveyor/protocol/openid-connect/token",
            post(kc_token),
        )
        .route("/admin/realms/conveyor/users", get(kc_find))
        .route("/admin/realms/conveyor/users", post(kc_create))
        .route(
            "/admin/realms/conveyor/users/{id}/execute-actions-email",
            put(kc_email),
        )
        .with_state(stub);
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub server");
    });
    format!("http://{addr}")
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

/// Add a human member to a tenant with the given role; returns the new `app_user.id`.
async fn add_member(
    pg: &support::Pg,
    tenant: TenantId,
    login: &str,
    name: &str,
    role: &str,
) -> Uuid {
    let subject = format!("dev:{login}");
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name) VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(name)
    .fetch_one(&pg.owner)
    .await
    .expect("insert user");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scoped tx");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, $3)")
        .bind(tenant.as_uuid())
        .bind(user_id)
        .bind(role)
        .execute(&mut *tx)
        .await
        .expect("insert membership");
    tx.commit().await.expect("commit");
    user_id
}

/// @verify=PLAT.MEMBER.1 — a platform operator lists a tenant's members with role and
/// version, and a request carrying the forwarded-user header with an invalid service token
/// is refused 401 before any read.
#[tokio::test]
async fn list_members_returns_roles_and_versions() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "solo", "alice", "Alice").await;
    let tenant = TenantId::from_uuid(seeded.tenant_id).expect("tenant");
    let bob = add_member(&pg, tenant, "bob", "Bob", "member").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(config(&pg, true, None)).await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/platform/tenants/{}/members", seeded.tenant_id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "the super-admin lists members: {body}");
    let rows = body.as_array().expect("member array");
    assert_eq!(rows.len(), 2, "alice and bob are both members: {body}");
    let alice = rows
        .iter()
        .find(|row| row["user_id"] == seeded.user_id.to_string())
        .expect("alice is listed");
    assert_eq!(alice["role"], "admin");
    assert_eq!(alice["user_status"], "active");
    assert!(alice["version"].as_i64().is_some_and(|v| v >= 1), "{body}");
    let bob_row = rows
        .iter()
        .find(|row| row["user_id"] == bob.to_string())
        .expect("bob is listed");
    assert_eq!(bob_row["role"], "member");
    assert_eq!(bob_row["email"], "bob@dev.invalid");

    // Forwarded-user header with an invalid service token: refused before any read.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("/api/platform/tenants/{}/members", seeded.tenant_id),
            Some("not-a-jwt"),
            &[(PORTAL_USER_HEADER, "Bearer also-not-a-jwt")],
            None,
        )
        .await;
    assert_eq!(status, 401, "invalid door tokens are refused: {body}");
}

/// @verify=PLAT.MEMBER.2 — a role change is guarded by the last-human-admin rule and the
/// expected membership version.
#[tokio::test]
async fn set_role_guards_the_last_admin_and_stale_version() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "solo", "alice", "Alice").await;
    let tenant = TenantId::from_uuid(seeded.tenant_id).expect("tenant");
    let bob = add_member(&pg, tenant, "bob", "Bob", "member").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(config(&pg, true, None)).await;
    let base = format!("/api/platform/tenants/{}", seeded.tenant_id);

    // Demoting the only admin is refused 409 last_admin and changes nothing.
    let (status, body) = running
        .http(
            reqwest::Method::PATCH,
            &format!("{base}/members/{}", seeded.user_id),
            Some("dev:alice"),
            &[],
            Some(json!({"role": "member"})),
        )
        .await;
    assert_eq!(status, 409, "the last admin cannot be demoted: {body}");
    assert_eq!(body["type"], "last_admin", "{body}");

    // A stale expected version is refused 412.
    let (status, body) = running
        .http(
            reqwest::Method::PATCH,
            &format!("{base}/members/{bob}"),
            Some("dev:alice"),
            &[],
            Some(json!({"role": "viewer", "version": 99})),
        )
        .await;
    assert_eq!(status, 412, "a stale version is refused: {body}");
    assert_eq!(body["type"], "precondition-failed", "{body}");

    // The current version succeeds and the role is changed.
    let (status, body) = running
        .http(
            reqwest::Method::PATCH,
            &format!("{base}/members/{bob}"),
            Some("dev:alice"),
            &[],
            Some(json!({"role": "viewer", "version": 1})),
        )
        .await;
    assert_eq!(status, 200, "the role change succeeds: {body}");
    assert_eq!(body["role"], "viewer");
    assert_eq!(body["version"], 2);

    // An unknown role is refused 422 before any write.
    let (status, body) = running
        .http(
            reqwest::Method::PATCH,
            &format!("{base}/members/{bob}"),
            Some("dev:alice"),
            &[],
            Some(json!({"role": "superuser"})),
        )
        .await;
    assert_eq!(status, 422, "an unknown role is refused: {body}");
}

/// @verify=PLAT.MEMBER.3 — removing a member is guarded by the last-human-admin rule.
#[tokio::test]
async fn remove_member_guards_the_last_admin() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "solo", "alice", "Alice").await;
    let tenant = TenantId::from_uuid(seeded.tenant_id).expect("tenant");
    let bob = add_member(&pg, tenant, "bob", "Bob", "member").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(config(&pg, true, None)).await;
    let base = format!("/api/platform/tenants/{}", seeded.tenant_id);

    let (status, body) = running
        .http(
            reqwest::Method::DELETE,
            &format!("{base}/members/{}", seeded.user_id),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 409, "the last admin cannot be removed: {body}");
    assert_eq!(body["type"], "last_admin", "{body}");

    let (status, body) = running
        .http(
            reqwest::Method::DELETE,
            &format!("{base}/members/{bob}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 204, "bob is removed: {body}");

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("{base}/members"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body.as_array().expect("member array");
    assert_eq!(rows.len(), 1, "only alice remains: {body}");
    assert_eq!(rows[0]["user_id"], seeded.user_id.to_string());

    let (status, body) = running
        .http(
            reqwest::Method::DELETE,
            &format!("{base}/members/{bob}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 404, "a second remove is refused: {body}");
}

/// @verify=PLAT.INVITE.1 — an operator creates, lists and revokes an invite for a role.
#[tokio::test]
async fn invites_list_create_and_revoke_by_role() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "solo", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let stub = start_kc_stub().await;
    let running = support::Running::start_with_config(config(&pg, true, Some(&stub))).await;
    let base = format!("/api/platform/tenants/{}", seeded.tenant_id);

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("{base}/invites"),
            Some("dev:alice"),
            &[],
            Some(json!({"email": "viewer@acme.example", "role": "member"})),
        )
        .await;
    assert_eq!(status, 201, "the invite is created: {body}");
    assert_eq!(body["email"], "viewer@acme.example");
    assert_eq!(body["role"], "member");
    assert_eq!(body["email_sent"], true, "{body}");
    let invite_id = body["invite_id"].as_str().expect("invite id").to_owned();

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("{base}/invites"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body.as_array().expect("invite array");
    assert_eq!(rows.len(), 1, "{body}");
    assert_eq!(rows[0]["id"], invite_id);
    assert_eq!(rows[0]["status"], "pending");
    assert_eq!(rows[0]["role"], "member");

    let (status, body) = running
        .http(
            reqwest::Method::DELETE,
            &format!("{base}/invites/{invite_id}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 204, "the invite is revoked: {body}");

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            &format!("{base}/invites"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rows = body.as_array().expect("invite array");
    assert_eq!(rows[0]["status"], "revoked", "{body}");

    let (status, body) = running
        .http(
            reqwest::Method::DELETE,
            &format!("{base}/invites/{invite_id}"),
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 404, "a second revoke answers 404: {body}");

    // An unknown role is refused 422.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("{base}/invites"),
            Some("dev:alice"),
            &[],
            Some(json!({"email": "viewer@acme.example", "role": "owner"})),
        )
        .await;
    assert_eq!(status, 422, "an unknown role is refused: {body}");
}
