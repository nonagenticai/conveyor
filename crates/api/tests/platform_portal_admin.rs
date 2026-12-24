//! The portal-admin service door on the Platform tenant routes (conveyor#3571).
//!
//! `cargo test -p conveyor-api --test all platform_portal_admin` (the merged test binary).
//!
//! The Platform routes serve two operators: the conveyor super-admin session (the `/platform`
//! web screen, unchanged) and the portal-admin service door (the portal console's conveyor
//! tenants page: allowlisted secure-apps service token in `Authorization` plus the human
//! operator's portal-realm JWT in `X-Forwarded-User-Authorization`). These tests pin the door
//! boundary — the forwarded-user header selects the door, the door fails closed while
//! unconfigured, bad tokens are refused before any read or write, and the session path is
//! untouched — plus the service-actor recovery invite the portal door writes.

use crate::support;

use conveyor_domain::TenantId;
use serde_json::json;

const PORTAL_USER_HEADER: &str = "x-forwarded-user-authorization";

fn config(pg: &support::Pg, door_configured: bool) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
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

async fn tenant_count(pg: &support::Pg) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM tenant")
        .fetch_one(&pg.owner)
        .await
        .expect("count tenants")
}

/// @verify=PLAT.ADMIN.1 — a Platform request carrying the forwarded-user header is judged by
/// the portal-admin door, and invalid or missing door tokens are refused 401 before any read
/// or write.
#[tokio::test]
async fn portal_door_header_without_valid_tokens_is_refused() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(config(&pg, true)).await;
    let tenants_before = tenant_count(&pg).await;

    // Forwarded-user header + garbage service token: refused before any JWKS fetch.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/platform/tenants",
            Some("not-a-jwt"),
            &[(PORTAL_USER_HEADER, "Bearer also-not-a-jwt")],
            None,
        )
        .await;
    assert_eq!(status, 401, "invalid door tokens must be refused: {body}");

    // Forwarded-user header with NO service token: refused the same way.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/platform/tenants",
            None,
            &[(PORTAL_USER_HEADER, "Bearer also-not-a-jwt")],
            None,
        )
        .await;
    assert_eq!(
        status, 401,
        "a missing service token must be refused: {body}"
    );

    // A write on the door path with invalid tokens creates nothing.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/platform/tenants",
            Some("not-a-jwt"),
            &[(PORTAL_USER_HEADER, "Bearer also-not-a-jwt")],
            Some(json!({
                "name": "Acme",
                "slug": "acme",
                "admin_email": "owner@acme.example",
                "admin_name": "Acme Owner"
            })),
        )
        .await;
    assert_eq!(
        status, 401,
        "a door write with invalid tokens must be refused: {body}"
    );
    assert_eq!(
        tenant_count(&pg).await,
        tenants_before,
        "a refused door write must create no tenant row"
    );
}

/// @verify=PLAT.ADMIN.2 — with the portal-admin door unconfigured, a request carrying the
/// forwarded-user header answers 503 `admin_surface_unconfigured` and creates nothing.
#[tokio::test]
async fn unconfigured_door_fails_closed_without_creating_a_tenant() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(config(&pg, false)).await;
    let tenants_before = tenant_count(&pg).await;

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            "/api/platform/tenants",
            Some("service-token"),
            &[(PORTAL_USER_HEADER, "Bearer portal-user-token")],
            Some(json!({
                "name": "Acme",
                "slug": "acme",
                "admin_email": "owner@acme.example",
                "admin_name": "Acme Owner"
            })),
        )
        .await;
    assert_eq!(status, 503, "an unconfigured door must fail closed: {body}");
    assert_eq!(body["type"], "admin_surface_unconfigured", "{body}");
    assert_eq!(
        tenant_count(&pg).await,
        tenants_before,
        "a closed door must create no tenant row"
    );
}

/// @verify=PLAT.ADMIN.3 — without the forwarded-user header the Platform routes keep the
/// super-admin session rule: the super-admin is admitted and a tenant member is refused 403.
#[tokio::test]
async fn super_admin_session_path_is_unchanged() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-a", "bob", "Bob").await;
    make_super_admin(&pg, "alice").await;
    let running = support::Running::start_with_config(config(&pg, true)).await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/platform/tenants",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "the super-admin session is admitted: {body}");
    assert!(
        body.as_array()
            .is_some_and(|rows| rows.iter().any(|tenant| tenant["slug"] == "dev-a")),
        "the seeded tenant is listed: {body}"
    );

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/platform/tenants",
            Some("dev:bob"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 403, "a tenant member is refused: {body}");
}

/// @verify=PLAT.ADMIN.4 — a recovery invite written with no acting conveyor `app_user`
/// (the portal-door shape) leaves `invited_by` empty and records the service actor with the
/// hashed portal operator reference; a conveyor-user invite keeps the user actor.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invite_without_an_app_user_records_the_service_actor() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = TenantId::from_uuid(seeded.tenant_id).expect("tenant");

    let invite_id = conveyor_store::platform::invite_admin(
        &pg.owner,
        tenant,
        "portal-invite@acme.example",
        None,
        Some("req-portal-invite"),
        Some("portal-actor-ref-hash"),
    )
    .await
    .expect("portal-door invite");

    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope");
    let (status, role, invited_by): (String, String, Option<uuid::Uuid>) =
        sqlx::query_as("SELECT status, role, invited_by FROM invite WHERE id = $1")
            .bind(invite_id)
            .fetch_one(&mut *tx)
            .await
            .expect("invite row");
    tx.commit().await.expect("commit");
    assert_eq!(status, "pending");
    assert_eq!(role, "admin");
    assert_eq!(invited_by, None, "no conveyor app_user invited");

    let (actor_kind, actor_id, details): (String, Option<uuid::Uuid>, serde_json::Value) =
        sqlx::query_as(
            "SELECT actor_kind, actor_id, details FROM audit_event
              WHERE action = 'platform.admin_invited' AND resource_id = $1",
        )
        .bind(invite_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("audit row");
    assert_eq!(actor_kind, "service");
    assert_eq!(actor_id, None);
    assert_eq!(details["role"], "admin");
    assert_eq!(details["actor_ref"], "portal-actor-ref-hash");

    // A conveyor super-admin invite keeps the user actor and carries no actor_ref.
    let user_invite = conveyor_store::platform::invite_admin(
        &pg.owner,
        tenant,
        "user-invite@acme.example",
        Some(seeded.user_id),
        Some("req-user-invite"),
        None,
    )
    .await
    .expect("user invite");
    let (actor_kind, actor_id, details): (String, Option<uuid::Uuid>, serde_json::Value) =
        sqlx::query_as(
            "SELECT actor_kind, actor_id, details FROM audit_event
              WHERE action = 'platform.admin_invited' AND resource_id = $1",
        )
        .bind(user_invite)
        .fetch_one(&pg.super_pool)
        .await
        .expect("audit row");
    assert_eq!(actor_kind, "user");
    assert_eq!(actor_id, Some(seeded.user_id));
    assert!(details.get("actor_ref").is_none(), "{details}");
}
