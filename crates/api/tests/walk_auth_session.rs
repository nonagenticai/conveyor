//! Session lifecycle routes for the auth-session unit (conveyor#4430).
//!
//! Runs in the merged `conveyor-api` integration target (`all`), filter `walk_auth_session`.
//!
//! @verify=DEV.LOGOUT.1 — `POST /__dev/logout` clears `conveyor_dev` with `Max-Age=0` and
//!   answers 303 to `/` only when dev auth is enabled in a development environment; the same
//!   path answers 404 in production (and whenever dev auth is off).
//! Zero-membership identity — an authenticated human principal with zero memberships gets 200 from
//!   `/api/me` (`memberships: []`, `active_tenant: null`, `is_super_admin` from
//!   `platform_admin`), while tenant-scoped routes stay 401.
//! The same zero-membership identity the game reads from `/api/me` (the browser scenario tags WALK.SUPER.1 in the walk e2e spec).

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

fn config(pg: &support::Pg, app_env: &str, dev_auth: &str) -> conveyor_api::Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    let app_env = app_env.to_owned();
    let dev_auth = dev_auth.to_owned();
    conveyor_api::Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some(dev_auth.clone()),
        "APP_ENV" => Some(app_env.clone()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        // Only read when dev auth is off: the verifier needs an issuer to build.
        "CONVEYOR_OIDC_ISSUER" => Some("https://auth.example/realms/conveyor".into()),
        "CONVEYOR_OIDC_CLIENT_ID" => Some("conveyor-console".into()),
        _ => None,
    })
    .expect("test config")
}

/// A human principal with an `app_user` row and no membership, optionally a platform admin.
async fn zero_membership_human(pg: &support::Pg, login: &str, display: &str, super_admin: bool) {
    let subject = format!("dev:{login}");
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name) VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(display)
    .fetch_one(&pg.owner)
    .await
    .expect("insert user");
    if super_admin {
        sqlx::query(
            "INSERT INTO platform_admin (user_id) VALUES ($1)
             ON CONFLICT (user_id) DO NOTHING",
        )
        .bind(user_id)
        .execute(&pg.owner)
        .await
        .expect("grant platform_admin");
    }
}

/// One raw POST that does not follow redirects, so the 303 and its headers are observable.
async fn post_no_redirect(url: &str) -> reqwest::Response {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("no-redirect client");
    client
        .post(url)
        .header("cookie", "conveyor_dev=alice")
        .send()
        .await
        .expect("logout request")
}

#[tokio::test]
async fn dev_logout_clears_the_cookie_only_in_a_development_env() {
    let pg = support::Pg::fresh().await;

    // Development + dev auth: 303 to / with the cookie expired.
    let running = support::Running::start_with_config(config(&pg, "development", "1")).await;
    let response = post_no_redirect(&format!("{}/__dev/logout", running.base())).await;
    assert_eq!(response.status().as_u16(), 303, "dev logout redirects");
    let location = response
        .headers()
        .get("location")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    assert_eq!(location.as_deref(), Some("/"), "location is the app root");
    let cookie = response
        .headers()
        .get("set-cookie")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_owned();
    assert!(
        cookie.starts_with("conveyor_dev="),
        "cookie cleared: {cookie}"
    );
    assert!(cookie.contains("Max-Age=0"), "cookie expired: {cookie}");
    assert!(
        cookie.contains("Path=/"),
        "cookie path matches login: {cookie}"
    );

    // Production (APP_ENV=production) with dev_auth still set: the route is 404.
    let production = support::Running::start_with_config(config(&pg, "production", "1")).await;
    let response = post_no_redirect(&format!("{}/__dev/logout", production.base())).await;
    assert_eq!(
        response.status().as_u16(),
        404,
        "production answers the same 404 as an unknown route"
    );

    // A non-allowlisted environment spelling is production too (fail closed).
    let staging = support::Running::start_with_config(config(&pg, "staging", "1")).await;
    let response = post_no_redirect(&format!("{}/__dev/logout", staging.base())).await;
    assert_eq!(
        response.status().as_u16(),
        404,
        "staging is not a development environment"
    );

    // Development with dev auth off: 404.
    let off = support::Running::start_with_config(config(&pg, "development", "0")).await;
    let response = post_no_redirect(&format!("{}/__dev/logout", off.base())).await;
    assert_eq!(
        response.status().as_u16(),
        404,
        "dev auth off disables the route"
    );
}

#[tokio::test]
async fn zero_membership_platform_admin_me_is_200_and_tenant_routes_stay_401() {
    let pg = support::Pg::fresh().await;
    zero_membership_human(&pg, "zero", "Zero Super", true).await;
    zero_membership_human(&pg, "nobody", "No Workspace", false).await;
    let running = support::Running::start_with_config(config(&pg, "development", "1")).await;

    // The platform admin: 200, empty memberships, no active tenant, is_super_admin true.
    let (status, body) = running
        .http(reqwest::Method::GET, "/api/me", Some("dev:zero"), &[], None)
        .await;
    assert_eq!(status, 200, "/api/me for a zero-membership human: {body}");
    assert_eq!(body["memberships"], json!([]), "no memberships: {body}");
    assert!(
        body["active_tenant"].is_null(),
        "no active tenant without a membership: {body}"
    );
    assert_eq!(
        body["is_super_admin"],
        json!(true),
        "platform_admin flag: {body}"
    );
    assert_eq!(body["principal"]["subject"], json!("dev:zero"));

    // Any authenticated human with zero memberships gets the same honest 200 (not super admin).
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/me",
            Some("dev:nobody"),
            &[],
            None,
        )
        .await;
    assert_eq!(status, 200, "/api/me for a zero-membership human: {body}");
    assert_eq!(body["memberships"], json!([]));
    assert_eq!(body["is_super_admin"], json!(false));

    // Tenant-scoped routes keep refusing the same credential with 401.
    let (status, body) = running
        .http(
            reqwest::Method::GET,
            "/api/actions",
            Some("dev:zero"),
            &[],
            None,
        )
        .await;
    assert_eq!(
        status, 401,
        "manifest stays 401 without a membership: {body}"
    );

    let actions: (u16, Value) = running
        .http(
            reqwest::Method::POST,
            "/api/actions/decisions.list/invocations",
            Some("dev:zero"),
            &[],
            Some(json!({ "input": {} })),
        )
        .await;
    assert_eq!(
        actions.0, 401,
        "an action invocation stays 401 without a membership: {}",
        actions.1
    );

    // A request with no credential of any kind is still 401.
    let (status, _) = running
        .http(reqwest::Method::GET, "/api/me", None, &[], None)
        .await;
    assert_eq!(status, 401, "/api/me without a credential stays 401");
}
