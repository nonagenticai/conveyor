//! `licence.sync` against a local HTTP stub, and the fail-closed verdict.
//!
//! `cargo test -p conveyor-auth --test licence -- --nocapture`. The stub is a real axum
//! server on an ephemeral port: the client's transport, status handling and body parsing are
//! exercised over HTTP, not through a mocked trait.

use axum::Router;
use axum::extract::{Form, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use chrono::{DateTime, Utc};
use conveyor_auth::licence::{LicenceRefusal, LicenceSyncClient, SyncError, Verdict, evaluate};
use conveyor_auth::oauth::ClientCredentials;
use conveyor_domain::TenantId;
use conveyor_store::licence::LicenceRow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

/// Start a stub that answers `/licenses/active` with one fixed status + body.
async fn stub(status: StatusCode, body: &'static str) -> String {
    let app = Router::new().route(
        "/licenses/active",
        get(move || async move { (status, body) }),
    );
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub server");
    });
    format!("http://{addr}")
}

fn tenant() -> TenantId {
    TenantId::new()
}

#[tokio::test]
async fn a_200_active_licence_is_synced_with_its_expiry() {
    let base = stub(
        StatusCode::OK,
        r#"{"active":true,"status":"active","expires_at":"2099-01-01T00:00:00Z","tenant_id":"x"}"#,
    )
    .await;
    let client = LicenceSyncClient::new(&base).expect("client");
    let outcome = client.fetch(tenant(), "conveyor").await.expect("fetch");
    println!("200 active -> {outcome:?}");
    assert_eq!(outcome.status, "active");
    assert_eq!(
        outcome.expires_at,
        Some(
            DateTime::parse_from_rfc3339("2099-01-01T00:00:00Z")
                .unwrap()
                .with_timezone(&Utc)
        )
    );
    assert_eq!(outcome.raw["active"], true);

    // The synced row is what the request path reads; an active, unexpired, fresh row allows.
    let row = conveyor_store::licence::LicenceRow {
        tenant_id: tenant().as_uuid(),
        app_key: "conveyor".into(),
        status: outcome.status,
        expires_at: outcome.expires_at,
        checked_at: Utc::now(),
        raw: outcome.raw,
    };
    assert_eq!(evaluate(Some(&row), Utc::now()), Verdict::Allowed);
}

#[tokio::test]
async fn a_404_is_unknown_and_never_active() {
    let base = stub(
        StatusCode::NOT_FOUND,
        r#"{"detail":{"error":"no_active_license"}}"#,
    )
    .await;
    let client = LicenceSyncClient::new(&base).expect("client");
    let outcome = client.fetch(tenant(), "conveyor").await.expect("fetch");
    println!("404 -> {outcome:?}");
    assert_eq!(outcome.status, "unknown");
    assert!(outcome.expires_at.is_none());
}

#[tokio::test]
async fn a_409_conflict_is_entitled_like_frs_gate() {
    let base = stub(StatusCode::CONFLICT, r#"{"detail":"multiple"}"#).await;
    let client = LicenceSyncClient::new(&base).expect("client");
    let outcome = client.fetch(tenant(), "conveyor").await.expect("fetch");
    println!("409 -> {outcome:?}");
    assert_eq!(outcome.status, "active");
}

#[tokio::test]
async fn an_upstream_error_is_a_retryable_failure_not_a_licence() {
    let base = stub(StatusCode::INTERNAL_SERVER_ERROR, "boom").await;
    let client = LicenceSyncClient::new(&base).expect("client");
    let error = client
        .fetch(tenant(), "conveyor")
        .await
        .expect_err("a 500 is not an entitlement");
    println!("500 -> {error}");
    assert!(matches!(error, SyncError::Status { status: 500, .. }));
}

#[tokio::test]
async fn an_unparsable_body_or_expiry_fails_closed() {
    let not_json = stub(StatusCode::OK, "not json at all").await;
    let client = LicenceSyncClient::new(&not_json).expect("client");
    assert!(matches!(
        client.fetch(tenant(), "conveyor").await,
        Err(SyncError::Body { .. })
    ));

    let bad_expiry = stub(
        StatusCode::OK,
        r#"{"active":true,"status":"active","expires_at":"next tuesday"}"#,
    )
    .await;
    let client = LicenceSyncClient::new(&bad_expiry).expect("client");
    assert!(
        matches!(
            client.fetch(tenant(), "conveyor").await,
            Err(SyncError::Body { .. })
        ),
        "an unparsable expiry must not be dropped into 'never expires'"
    );
}

#[tokio::test]
async fn an_inactive_200_body_is_unknown() {
    let base = stub(
        StatusCode::OK,
        r#"{"active":false,"status":"active","expires_at":null}"#,
    )
    .await;
    let client = LicenceSyncClient::new(&base).expect("client");
    let outcome = client.fetch(tenant(), "conveyor").await.expect("fetch");
    assert_eq!(
        outcome.status, "unknown",
        "`active: false` wins over a contradictory status string"
    );
}

/// #776: the mint presents the minter's own client id, not the backend's.
///
/// The licences mint route owner-scopes: a request made as `conveyor-backend` is refused however
/// many roles it holds. The stub records the token request's form body, so this fails if the
/// credential ever falls back to the process-wide one.
#[derive(Clone, Default)]
struct Recorded(Arc<Mutex<Option<HashMap<String, String>>>>);

fn json(body: &'static str) -> ([(axum::http::HeaderName, &'static str); 1], &'static str) {
    (
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        body,
    )
}

async fn token(
    State(seen): State<Recorded>,
    Form(form): Form<Vec<(String, String)>>,
) -> ([(axum::http::HeaderName, &'static str); 1], &'static str) {
    *seen.0.lock().expect("record the token request") = Some(form.into_iter().collect());
    json(r#"{"access_token":"minter-bearer","expires_in":3600,"token_type":"Bearer"}"#)
}

async fn bundle() -> ([(axum::http::HeaderName, &'static str); 1], &'static str) {
    json(
        r#"{"token":"bundle-token","expires_at":"2026-12-01T00:00:00Z","license_id":"lic-minter"}"#,
    )
}

#[tokio::test]
async fn the_mint_uses_the_minter_client() {
    let seen = Recorded::default();
    let app = Router::new()
        .route("/token", post(token))
        .route("/internal/tenants/{tenant}/bundle-token", post(bundle))
        .with_state(seen.clone());
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let base = format!("http://{}", listener.local_addr().expect("stub addr"));
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("stub server");
    });

    let creds = ClientCredentials::new(
        &format!("{base}/token"),
        "conveyor-bundle-minter",
        "minter-secret",
    )
    .expect("the minter credential");
    let client = LicenceSyncClient::with_credentials(&base, creds).expect("client");

    let minted = client
        .mint_bundle_token(tenant(), "lean4-prover", 60)
        .await
        .expect("mint");
    assert_eq!(minted.token, "bundle-token");
    assert_eq!(minted.license_id.as_deref(), Some("lic-minter"));

    let got = seen
        .0
        .lock()
        .expect("read the record")
        .clone()
        .expect("the stub recorded the token request");
    assert_eq!(
        got.get("client_id").map(String::as_str),
        Some("conveyor-bundle-minter"),
        "the mint must authenticate as the minter, never as conveyor-backend"
    );
    assert_eq!(
        got.get("grant_type").map(String::as_str),
        Some("client_credentials")
    );
}

#[test]
fn a_malformed_base_url_is_refused_at_construction() {
    assert!(matches!(
        LicenceSyncClient::new("licences.example.com:8080"),
        Err(SyncError::BaseUrl(_))
    ));
    assert!(LicenceSyncClient::new("http://licences.example.com:8080/").is_ok());
}

/// A row shaped like the ones `licence.sync` writes, with the age and expiry relative to now.
fn row(status: &str, checked_age_secs: i64, expires_in_secs: Option<i64>) -> LicenceRow {
    let now = Utc::now();
    LicenceRow {
        tenant_id: tenant().as_uuid(),
        app_key: "conveyor".into(),
        status: status.into(),
        expires_at: expires_in_secs.map(|secs| now + chrono::Duration::seconds(secs)),
        checked_at: now - chrono::Duration::seconds(checked_age_secs),
        raw: serde_json::json!({}),
    }
}

// @verify=LICROUTE.1 — the stale refusal names the resync job, its schedule and the runbook.
#[test]
fn stale_refusal_names_the_resync_route() {
    let detail = LicenceRefusal::Stale {
        checked_age_secs: 9656,
    }
    .detail();
    println!("stale -> {detail}");
    for needle in [
        "licence.sync",
        "5 minutes",
        "licence-resync",
        "9656",
        "3600",
    ] {
        assert!(
            detail.contains(needle),
            "the stale refusal must name {needle:?}: {detail}"
        );
    }
}

// @verify=LICROUTE.3 — the resync wording is confined to the stale arm: every other refusal
// keeps its own text and `evaluate` still refuses each.
#[test]
fn other_refusals_are_unchanged() {
    let now = Utc::now();
    let cases: [(Option<LicenceRow>, LicenceRefusal); 5] = [
        (None, LicenceRefusal::Absent),
        (Some(row("active", 0, Some(-1))), LicenceRefusal::Expired),
        (Some(row("expired", 0, None)), LicenceRefusal::Expired),
        (Some(row("revoked", 0, None)), LicenceRefusal::Revoked),
        (
            Some(row("bogus", 0, None)),
            LicenceRefusal::Unknown("bogus".into()),
        ),
    ];
    for (row, expected) in cases {
        let verdict = evaluate(row.as_ref(), now);
        assert_eq!(verdict, Verdict::Refused(expected));
        let Verdict::Refused(reason) = verdict else {
            unreachable!("the assertion above holds only for a refusal");
        };
        assert!(
            !reason.detail().contains("licence.sync"),
            "{reason:?}'s detail must not name the resync job: {}",
            reason.detail()
        );
    }
}

/// A stub for the mint: answers `/licenses/{id}/tokens` and records the `X-Tenant-Id` it saw.
async fn mint_stub(seen: Arc<Mutex<Option<String>>>) -> String {
    let app = Router::new().route(
        "/licenses/{license_id}/tokens",
        post(move |headers: axum::http::HeaderMap| {
            let seen = seen.clone();
            async move {
                *seen.lock().expect("stub lock") = headers
                    .get("x-tenant-id")
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned);
                (
                    StatusCode::CREATED,
                    r#"{"token":"opaque-abc","expires_at":"2099-01-01T00:00:00Z","license_id":"lic-1"}"#,
                )
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the mint stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("mint stub server");
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn active_license_id_reads_the_id_and_an_inactive_body_answers_none() {
    let base = stub(
        StatusCode::OK,
        r#"{"active":true,"license_id":"lic-1","tenant_id":"x"}"#,
    )
    .await;
    let client = LicenceSyncClient::new(&base).expect("client");
    assert_eq!(
        client
            .active_license_id(tenant(), "conveyor")
            .await
            .expect("active")
            .as_deref(),
        Some("lic-1")
    );

    let base = stub(StatusCode::OK, r#"{"active":false,"license_id":"lic-1"}"#).await;
    let client = LicenceSyncClient::new(&base).expect("client");
    assert_eq!(
        client
            .active_license_id(tenant(), "conveyor")
            .await
            .expect("inactive"),
        None
    );

    let base = stub(StatusCode::NOT_FOUND, r#"{"detail":"no_active_license"}"#).await;
    let client = LicenceSyncClient::new(&base).expect("client");
    assert_eq!(
        client
            .active_license_id(tenant(), "conveyor")
            .await
            .expect("404"),
        None
    );
}

#[tokio::test]
async fn active_license_id_sends_the_tenant_header() {
    let seen = Arc::new(Mutex::new(None));
    let app = Router::new().route(
        "/licenses/active",
        get({
            let seen = seen.clone();
            move |headers: axum::http::HeaderMap| {
                let seen = seen.clone();
                async move {
                    *seen.lock().expect("stub lock") = headers
                        .get("x-tenant-id")
                        .and_then(|value| value.to_str().ok())
                        .map(str::to_owned);
                    (StatusCode::OK, r#"{"active":true,"license_id":"lic-1"}"#)
                }
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the active stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("active stub server");
    });
    let client = LicenceSyncClient::new(&format!("http://{addr}")).expect("client");
    let t = tenant();
    assert_eq!(
        client
            .active_license_id(t, "conveyor")
            .await
            .expect("active")
            .as_deref(),
        Some("lic-1")
    );
    let expected = t.to_string();
    assert_eq!(
        seen.lock().expect("lock").as_deref(),
        Some(expected.as_str())
    );
}

#[tokio::test]
async fn create_license_token_sends_the_tenant_and_parses_the_mint() {
    let seen = Arc::new(Mutex::new(None));
    let base = mint_stub(seen.clone()).await;
    let client = LicenceSyncClient::new(&base).expect("client");
    let t = tenant();
    let minted = client
        .create_license_token(t, "lic-1", 1)
        .await
        .expect("mint");
    assert_eq!(minted.token, "opaque-abc");
    assert_eq!(minted.expires_at, "2099-01-01T00:00:00Z");
    assert_eq!(minted.license_id.as_deref(), Some("lic-1"));
    let expected = t.to_string();
    assert_eq!(
        seen.lock().expect("lock").as_deref(),
        Some(expected.as_str())
    );
}
