//! The portal-admin service door on the signup-approval routes (conveyor#3656).
//!
//! `cargo test -p conveyor-api --test all signup_portal_admin` (the merged test binary).
//!
//! The signup-approval routes serve two operators: the conveyor super-admin session (the
//! `/platform` web screen, unchanged) and the portal-admin service door (the portal console's
//! signups queue: allowlisted secure-apps service token in `Authorization` plus the human
//! operator's portal-realm JWT in `X-Forwarded-User-Authorization`). These tests pin the door
//! boundary — the forwarded-user header selects the door, the door fails closed while
//! unconfigured, bad tokens are refused before any read or write, and the session path is
//! untouched.

use crate::support;

use conveyor_api::routes::signup::SignupOperator;
use conveyor_store::signup;
use serde_json::json;
use uuid::Uuid;

const PORTAL_USER_HEADER: &str = "x-forwarded-user-authorization";

fn config(pg: &support::Pg, door_configured: bool) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "CONVEYOR_SIGNUP_ENABLED" => Some("1".into()),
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

async fn signup_status(pg: &support::Pg, id: Uuid) -> String {
    signup::load(&pg.owner, id)
        .await
        .expect("load the signup row")
        .expect("the signup row exists")
        .status
        .as_str()
        .to_owned()
}

/// @verify=SIGNUP.ADMIN.1 — a signup-approval request carrying the forwarded-user header is
/// judged by the portal-admin door, and invalid or missing door tokens are refused 401 before
/// any signup is read or decided.
#[tokio::test]
async fn portal_door_header_without_valid_tokens_is_refused() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let row = pending_signup(&pg, "door@acme.example", "Door Owner").await;
    let running = support::Running::start_with_config(config(&pg, true)).await;

    // Forwarded-user header + garbage service token: refused before any JWKS fetch.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals",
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
            "/api/signup-approvals",
            None,
            &[(PORTAL_USER_HEADER, "Bearer also-not-a-jwt")],
            None,
        )
        .await;
    assert_eq!(
        status, 401,
        "a missing service token must be refused: {body}"
    );

    // A decision on the door path with invalid tokens decides nothing.
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/approve", row.id),
            Some("not-a-jwt"),
            &[(PORTAL_USER_HEADER, "Bearer also-not-a-jwt")],
            Some(json!({"tenantName": "Acme"})),
        )
        .await;
    assert_eq!(
        status, 401,
        "a door decision with invalid tokens must be refused: {body}"
    );
    assert_eq!(
        signup_status(&pg, row.id).await,
        "pending",
        "a refused door decision must leave the signup pending"
    );
}

/// @verify=SIGNUP.ADMIN.2 — with the portal-admin door unconfigured, a request carrying the
/// forwarded-user header answers 503 `admin_surface_unconfigured` and decides nothing.
#[tokio::test]
async fn unconfigured_door_fails_closed_without_deciding_a_signup() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    make_super_admin(&pg, "alice").await;
    let row = pending_signup(&pg, "closed@acme.example", "Closed Door").await;
    let running = support::Running::start_with_config(config(&pg, false)).await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals",
            Some("service-token"),
            &[(PORTAL_USER_HEADER, "Bearer portal-user-token")],
            None,
        )
        .await;
    assert_eq!(status, 503, "an unconfigured door must fail closed: {body}");
    assert_eq!(body["type"], "admin_surface_unconfigured", "{body}");

    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/signup-approvals/{}/reject", row.id),
            Some("service-token"),
            &[(PORTAL_USER_HEADER, "Bearer portal-user-token")],
            None,
        )
        .await;
    assert_eq!(status, 503, "an unconfigured door must fail closed: {body}");
    assert_eq!(body["type"], "admin_surface_unconfigured", "{body}");
    assert_eq!(
        signup_status(&pg, row.id).await,
        "pending",
        "a closed door must decide nothing"
    );
}

/// @verify=SIGNUP.ADMIN.3 — without the forwarded-user header the signup-approval routes keep
/// the super-admin session rule: the super-admin is admitted and a tenant member is refused 403.
#[tokio::test]
async fn super_admin_session_path_is_unchanged() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    support::seed(&pg, "dev-a", "bob", "Bob").await;
    make_super_admin(&pg, "alice").await;
    let row = pending_signup(&pg, "session@acme.example", "Session Owner").await;
    let running = support::Running::start_with_config(config(&pg, true)).await;

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals",
            Some("dev:alice"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "the super-admin session is admitted: {body}");
    assert!(
        body["items"]
            .as_array()
            .is_some_and(|items| items.iter().any(|item| item["id"] == row.id.to_string())),
        "the pending signup is listed: {body}"
    );

    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/signup-approvals",
            Some("dev:bob"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 403, "a tenant member is refused: {body}");
}

/// @verify=SIGNUP.ADMIN.4 — the portal door's decision actor carries the hashed portal
/// operator reference with no conveyor `app_user.id`, while a super-admin session keeps its
/// user id and `super_admin` prefix.
#[test]
fn portal_door_actor_records_the_actor_ref_without_a_user_id() {
    let portal = SignupOperator::Portal {
        actor_ref: "portal-actor-ref-hash".to_owned(),
    };
    let actor = portal.actor();
    assert_eq!(actor.decided_by, None, "the portal door has no app_user id");
    assert_eq!(actor.decided_via, "onboarding");
    assert_eq!(actor.decider_actor, "portal_admin:portal-actor-ref-hash");

    let id = Uuid::now_v7();
    let session = SignupOperator::Session { actor: id };
    let actor = session.actor();
    assert_eq!(actor.decided_by.as_deref(), Some(id.to_string().as_str()));
    assert_eq!(actor.decided_via, "onboarding");
    assert_eq!(actor.decider_actor, format!("super_admin:{id}"));
}
