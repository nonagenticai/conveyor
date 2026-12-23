//! #1768 — the scheduled refresh of sealed minted upstream tokens.
//!
//! The licences mint caps a token at 60 minutes (`apps/licenses`' route accepts `ttl_minutes`
//! 1..=60), so the engine must re-mint the tokens it already holds; these tests prove the
//! routine rotates only the minted rows, the refusal leaves them unchanged, and the worker's
//! dispatch arm runs the routine through the config-built bundle-minter client.
//!
//! The KEK is the harness's test key; the stub licences service is a literal-loopback HTTP
//! server, which `is_secure_service_url` accepts for the OAuth token URL.
//!
//! The live scenario (`@verify=token-refresh-live`) is the deployment-gated drill recorded on
//! the issue: the deployed worker's `upstream_token.refresh` tick re-mints the already-expired
//! lean4 token and the live call then answers 200. The dispatch test below runs the same arm
//! the tick reaches, so the tag binds to the file that proves the mechanism.

use crate::common;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use conveyor_auth::LicenceSyncClient;
use conveyor_domain::TenantId;
use conveyor_server::admin::upstream_tokens::{MintClients, refresh_minted_tokens};
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

/// The test KEK the sealer and every secret in this file share (the harness pattern).
const TEST_KEK: &str = "Y29udmV5b3ItdGVzdC1rZWstMzJieXRlcy1sb25nISE=";

fn set_kek() {
    // SAFETY: set before the first `sealer()` call in this binary; the keystore caches it once.
    unsafe {
        std::env::set_var("CONVEYOR_SECRET_KEK", TEST_KEK);
    }
}

#[derive(Default)]
struct StubState {
    /// Every URI the stub was asked for, so a test can prove which apps were minted.
    calls: Mutex<Vec<String>>,
    /// When set, the mint route answers 403 and nothing is rotated.
    refuse: bool,
}

async fn answer(State(state): State<Arc<StubState>>, uri: Uri) -> Response {
    state
        .calls
        .lock()
        .expect("the stub's call log")
        .push(uri.to_string());
    if uri.path().ends_with("/token") {
        return axum::Json(json!({"access_token": "stub-access", "expires_in": 3600}))
            .into_response();
    }
    if uri.path().contains("/bundle-token") {
        if state.refuse {
            return (
                StatusCode::FORBIDDEN,
                axum::Json(json!({"detail": "no active licence"})),
            )
                .into_response();
        }
        return axum::Json(json!({
            "token": "fresh-token",
            "expires_at": "2030-01-01T00:00:00Z",
            "license_id": "lic-2"
        }))
        .into_response();
    }
    if uri.path().ends_with("/licenses/active") {
        return axum::Json(json!({
            "active": true,
            "status": "active",
            "license_id": "lic-conveyor",
            "expires_at": "2030-01-01T00:00:00Z"
        }))
        .into_response();
    }
    if uri.path().contains("/licenses/") && uri.path().ends_with("/tokens") {
        if state.refuse {
            return (
                StatusCode::FORBIDDEN,
                axum::Json(json!({"detail": "mint refused"})),
            )
                .into_response();
        }
        return axum::Json(json!({
            "token_id": "tok-2",
            "license_id": "lic-conveyor",
            "token": "fresh-licence-token",
            "token_type": "api",
            "created_at": "2026-12-15T00:00:00Z",
            "expires_at": "2030-01-01T00:00:00Z",
            "long_lived_owner": null
        }))
        .into_response();
    }
    (StatusCode::NOT_FOUND, axum::Json(json!({}))).into_response()
}

struct Stub {
    base: String,
    state: Arc<StubState>,
}

impl Stub {
    async fn start(refuse: bool) -> Stub {
        let state = Arc::new(StubState {
            calls: Mutex::new(Vec::new()),
            refuse,
        });
        let app = Router::new().fallback(answer).with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the licences stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            state,
        }
    }

    fn calls(&self) -> Vec<String> {
        self.state
            .calls
            .lock()
            .expect("the stub's call log")
            .clone()
    }
}

async fn a_tenant(db: &common::TestDb) -> TenantId {
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
            .bind(format!("refresh-{}", Uuid::now_v7().simple()))
            .bind("Refresh test")
            .fetch_one(&db.super_pool)
            .await
            .expect("seed a tenant");
    TenantId::from_uuid(id).expect("non-nil")
}

async fn seed_secret(db: &common::TestDb, tenant: TenantId, name: &str, value: &str) {
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the secret write");
    store::secret::create_secret_tx(&mut tx, tenant, name, value.as_bytes(), "tenant")
        .await
        .expect("create the secret");
    tx.commit().await.expect("commit the secret");
}

async fn open_secret(db: &common::TestDb, tenant: TenantId, name: &str) -> Option<Vec<u8>> {
    let mut tx = store::begin_scoped(&db.runtime, tenant)
        .await
        .expect("scope the secret read");
    let opened = store::secret::open_named_tx(&mut tx, tenant, name).await;
    let _ = tx.rollback().await;
    match opened {
        Ok(value) => Some(value),
        Err(store::secret::SecretError::NotFound) => None,
        Err(error) => panic!("open {name}: {error}"),
    }
}

fn minted_envelope() -> String {
    json!({
        "token": "old-token",
        "expires_at": "2020-01-01T00:00:00Z",
        "source": "licences",
        "licence_id": "lic-1"
    })
    .to_string()
}

/// @verify=token-refresh-minted
/// @verify=IMG.P2.1
#[tokio::test]
async fn minted_tokens_are_rotated_and_byo_rows_are_untouched() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    seed_secret(&db, tenant, "lean4.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "image_gen.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "llm_medium.token", "byo-raw-token").await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.refreshed.len(), 2, "{report:?}");
    assert!(
        report.refreshed.iter().any(|f| f.secret == "lean4.token"),
        "{report:?}"
    );
    assert!(
        report
            .refreshed
            .iter()
            .any(|f| f.secret == "image_gen.token"),
        "the image_gen row is in the refresh walk: {report:?}"
    );
    assert_eq!(report.skipped, vec!["llm_medium.token"]);
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");

    let after: Value = serde_json::from_slice(
        &open_secret(&db, tenant, "lean4.token")
            .await
            .expect("the lean4 row"),
    )
    .expect("a JSON envelope");
    assert_eq!(after["token"], "fresh-token");
    assert_eq!(after["source"], "licences");
    assert_eq!(after["expires_at"], "2030-01-01T00:00:00Z");

    let image_after: Value = serde_json::from_slice(
        &open_secret(&db, tenant, "image_gen.token")
            .await
            .expect("the image_gen row"),
    )
    .expect("a JSON envelope");
    assert_eq!(image_after["token"], "fresh-licence-token");
    assert_eq!(image_after["source"], "licences");
    assert_eq!(image_after["licence_id"], "lic-conveyor");
    assert_eq!(image_after["expires_at"], "2030-01-01T00:00:00Z");

    assert_eq!(
        open_secret(&db, tenant, "llm_medium.token").await,
        Some(b"byo-raw-token".to_vec()),
        "a BYO row is byte-identical"
    );
    assert!(
        open_secret(&db, tenant, "inference.token").await.is_none(),
        "the dropped legacy alias is never created by the refresh"
    );
    assert!(
        open_secret(&db, tenant, "speech.token").await.is_none(),
        "an unused service gains no row"
    );

    let calls = stub.calls();
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/bundle-token") && uri.contains("app=lean4-prover")),
        "the lean4 mint uses its bundle-token app: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/licenses/active") && uri.contains("app_key=conveyor")),
        "the image_gen refresh reads the active conveyor licence: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/licenses/lic-conveyor/tokens")),
        "the image_gen refresh mints on the active licence: {calls:?}"
    );
    assert!(
        !calls
            .iter()
            .any(|uri| uri.contains("/bundle-token") && uri.contains("app=conveyor")),
        "image_gen is never minted through bundle-token: {calls:?}"
    );
    assert!(
        !calls.iter().any(|uri| uri.contains("app=inference-router")),
        "a BYO row is never minted: {calls:?}"
    );
}

/// A minted image_gen envelope expiring in `hours` from now.
fn envelope_expiring_in(hours: i64, token: &str) -> String {
    json!({
        "token": token,
        "expires_at": (chrono::Utc::now() + chrono::Duration::hours(hours)).to_rfc3339(),
        "source": "licences",
        "licence_id": "lic-conveyor"
    })
    .to_string()
}

/// @verify=IMG.P2.2 — a fresh image_gen envelope is left byte-identical on the next tick; a
/// near-expiry one (inside the six-hour window) is re-minted on the licence route.
///
/// A minted licence-token envelope that is still well within its day is left byte-identical:
/// the 15-minute walk must not re-mint ~96 one-day tokens per tenant per day.
#[tokio::test]
async fn a_fresh_image_gen_envelope_is_kept_until_near_expiry() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let fresh = envelope_expiring_in(7, "still-fresh-token");
    seed_secret(&db, tenant, "image_gen.token", &fresh).await;
    seed_secret(&db, tenant, "lean4.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.kept, vec!["image_gen.token"], "{report:?}");
    assert_eq!(report.refreshed.len(), 1, "{report:?}");
    assert_eq!(report.refreshed[0].secret, "lean4.token");
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(
        open_secret(&db, tenant, "image_gen.token").await,
        Some(fresh.into_bytes()),
        "a fresh licence-token row is byte-identical"
    );
    let calls = stub.calls();
    assert!(
        !calls.iter().any(|uri| uri.contains("/licenses/active")),
        "a fresh licence token is not re-minted: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/bundle-token") && uri.contains("app=lean4-prover")),
        "the short-lived bundle token still refreshes every tick: {calls:?}"
    );

    // Inside the six-hour window the same row IS re-minted on the licence route.
    let near_tenant = a_tenant(&db).await;
    let near = envelope_expiring_in(5, "near-expiry-token");
    seed_secret(&db, near_tenant, "image_gen.token", &near).await;
    seed_secret(&db, near_tenant, "lean4.token", &minted_envelope()).await;
    let before = stub.calls().len();

    let near_report = refresh_minted_tokens(&db.runtime, clients, near_tenant).await;

    assert!(near_report.kept.is_empty(), "{near_report:?}");
    assert!(
        near_report
            .refreshed
            .iter()
            .any(|filled| filled.secret == "image_gen.token"),
        "the near-expiry image_gen row is re-minted: {near_report:?}"
    );
    assert!(near_report.failed.is_empty(), "{near_report:?}");
    let image_after: Value = serde_json::from_slice(
        &open_secret(&db, near_tenant, "image_gen.token")
            .await
            .expect("the image_gen row"),
    )
    .expect("a JSON envelope");
    assert_eq!(image_after["token"], "fresh-licence-token");
    assert_eq!(image_after["licence_id"], "lic-conveyor");
    let mut all_calls = stub.calls();
    let new_calls = all_calls.split_off(before);
    assert!(
        new_calls
            .iter()
            .any(|uri| uri.contains("/licenses/active") && uri.contains("app_key=conveyor")),
        "the near-expiry mint reads the active conveyor licence: {new_calls:?}"
    );
    assert!(
        new_calls
            .iter()
            .any(|uri| uri.contains("/licenses/lic-conveyor/tokens")),
        "the near-expiry mint posts to the licence-token route: {new_calls:?}"
    );
}

/// @verify=token-refresh-refused
#[tokio::test]
async fn a_refused_mint_leaves_the_row_unchanged() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let before = minted_envelope();
    seed_secret(&db, tenant, "lean4.token", &before).await;

    let stub = Stub::start(true).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert!(report.refreshed.is_empty(), "{report:?}");
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert_eq!(report.failed[0].0, "lean4.token");
    assert!(
        !format!("{report:?}").contains("old-token"),
        "the report never carries a token"
    );
    assert_eq!(
        open_secret(&db, tenant, "lean4.token").await,
        Some(before.into_bytes()),
        "a refused mint leaves the row unchanged"
    );
}

/// @verify=token-refresh-scheduled
/// @verify=IMG.P3.1
/// @verify=UPSTREAM-REFRESH.P2.4
#[tokio::test]
async fn the_refresh_runs_from_the_schedule_and_the_dispatch_arm() {
    set_kek();
    // The cron is the mechanism: four attempts inside a 60-minute token's life.
    assert!(
        store::DEFAULT_SCHEDULES
            .iter()
            .any(|(kind, cron)| *kind == "upstream_token.refresh" && *cron == "*/15 * * * *"),
        "upstream_token.refresh is not a */15 schedule row"
    );

    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    seed_secret(&db, tenant, "lean4.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "image_gen.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "tts.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "vlm.token", &minted_envelope()).await;
    let other_tenant = a_tenant(&db).await;
    let other_before = minted_envelope();
    seed_secret(&db, other_tenant, "ocr.token", &other_before).await;

    let stub = Stub::start(false).await;
    let config = conveyor_server::Config::from_lookup({
        let base = stub.base.clone();
        let db_url = db.runtime_url.clone();
        move |key| match key {
            "DATABASE_URL" | "DATABASE_LISTEN_URL" | "DATABASE_MIGRATE_URL" => Some(db_url.clone()),
            "LICENCES_BASE_URL" => Some(base.clone()),
            "SERVICE_TOKEN_URL" => Some(format!("{base}/token")),
            "BUNDLE_MINTER_CLIENT_ID" => Some("conveyor-bundle-minter".into()),
            "BUNDLE_MINTER_CLIENT_SECRET" => Some("stub-secret".into()),
            "CONVEYOR_SESSION_CLIENT_ID" => Some("conveyor-channel".into()),
            "CONVEYOR_SESSION_CLIENT_SECRET" => Some("session-secret".into()),
            "APP_KEY" => Some("conveyor".into()),
            _ => None,
        }
    })
    .expect("a test config");

    conveyor_server::worker::run_kind(
        &db.runtime,
        &config,
        None,
        tenant,
        "upstream_token.refresh",
        &json!({}),
    )
    .await
    .expect("the refresh job completes");

    let after: Value = serde_json::from_slice(
        &open_secret(&db, tenant, "lean4.token")
            .await
            .expect("the lean4 row"),
    )
    .expect("a JSON envelope");
    assert_eq!(after["token"], "fresh-token");

    // The same dispatch arm, with the session client configured as the deployed worker carries
    // it, re-mints the standalone conveyor licence token on the licence route.
    let image_after: Value = serde_json::from_slice(
        &open_secret(&db, tenant, "image_gen.token")
            .await
            .expect("the image_gen row"),
    )
    .expect("a JSON envelope");
    assert_eq!(image_after["token"], "fresh-licence-token");
    assert_eq!(image_after["licence_id"], "lic-conveyor");

    // The scheduled tick walks the service_endpoint rows too for its own tenant only.
    for secret in ["tts.token", "vlm.token"] {
        let after: Value = serde_json::from_slice(
            &open_secret(&db, tenant, secret)
                .await
                .expect("the service_endpoint row"),
        )
        .expect("a JSON envelope");
        assert_eq!(after["token"], "fresh-licence-token", "{secret}");
        assert_eq!(after["source"], "licences", "{secret}");
        assert_eq!(after["licence_id"], "lic-conveyor", "{secret}");
    }
    assert_eq!(
        open_secret(&db, other_tenant, "ocr.token").await,
        Some(other_before.into_bytes()),
        "a different tenant's row is untouched by the scheduled tenant's tick"
    );

    let calls = stub.calls();
    assert!(
        calls.iter().any(|uri| uri == "/token"),
        "the licences credentials authenticated: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/bundle-token") && uri.contains("app=lean4-prover")),
        "the dispatch arm minted lean4: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/licenses/active") && uri.contains("app_key=conveyor")),
        "the dispatch arm read the active conveyor licence: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/licenses/lic-conveyor/tokens")),
        "the dispatch arm minted image_gen on the active licence: {calls:?}"
    );
}

const NEW_SERVICE_SECRETS: [&str; 4] = ["tts.token", "asr.token", "vlm.token", "ocr.token"];

/// Existing service paths stay unchanged: the canonical llm_medium row refreshes through its
/// bundle-token app, legacy speech keeps `speech.token` through app `speech`, and a raw canonical
/// decision_model token is skipped untouched because it is not a licences envelope.
#[tokio::test]
async fn canonical_inference_and_legacy_speech_keep_their_bundle_mints_and_raw_decision_model_is_skipped()
 {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    seed_secret(&db, tenant, "llm_medium.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "speech.token", &minted_envelope()).await;
    let raw_decision_model = "raw-decision-model-internal-token";
    seed_secret(&db, tenant, "decision_model.token", raw_decision_model).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.refreshed.len(), 2, "{report:?}");
    for secret in ["llm_medium.token", "speech.token"] {
        assert!(
            report
                .refreshed
                .iter()
                .any(|filled| filled.secret == secret),
            "{secret} keeps its bundle mint path: {report:?}"
        );
        let after: Value = serde_json::from_slice(
            &open_secret(&db, tenant, secret)
                .await
                .expect("the bundle-held row"),
        )
        .expect("a JSON envelope");
        assert_eq!(after["token"], "fresh-token", "{secret}");
        assert_eq!(after["source"], "licences", "{secret}");
    }
    assert_eq!(report.skipped, vec!["decision_model.token"], "{report:?}");
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(
        open_secret(&db, tenant, "decision_model.token").await,
        Some(raw_decision_model.as_bytes().to_vec()),
        "a raw decision_model token is byte-identical and never forced onto a bundle"
    );
    assert!(
        open_secret(&db, tenant, "inference.token").await.is_none()
            && open_secret(&db, tenant, "laya.token").await.is_none(),
        "the dropped legacy aliases are never created"
    );
    let calls = stub.calls();
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/bundle-token") && uri.contains("app=inference-router")),
        "the canonical llm_medium row keeps its bundle-token mint: {calls:?}"
    );
    assert!(
        calls
            .iter()
            .any(|uri| uri.contains("/bundle-token") && uri.contains("app=speech")),
        "legacy speech keeps its speech-app bundle mint: {calls:?}"
    );
    assert!(
        !calls.iter().any(|uri| uri.contains("app=laya")),
        "a raw decision_model row is never minted: {calls:?}"
    );
    assert!(
        !calls.iter().any(|uri| uri.contains("/licenses/active")),
        "no bundle-held or raw row uses the active-licence route: {calls:?}"
    );
}

/// @verify=UPSTREAM-REFRESH.P2.1 — the refresh rotates an old minted envelope for each new
/// service_endpoint secret on the tenant's active conveyor licence, never through bundle-token.
#[tokio::test]
async fn every_new_service_minted_envelope_is_rotated_on_the_conveyor_licence() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    for name in NEW_SERVICE_SECRETS {
        seed_secret(&db, tenant, name, &minted_envelope()).await;
    }

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.refreshed.len(), 4, "{report:?}");
    assert!(report.skipped.is_empty(), "{report:?}");
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    for name in NEW_SERVICE_SECRETS {
        assert!(
            report.refreshed.iter().any(|filled| filled.secret == name),
            "{name} is in the refresh walk: {report:?}"
        );
        let after: Value = serde_json::from_slice(
            &open_secret(&db, tenant, name)
                .await
                .expect("the service_endpoint row"),
        )
        .expect("a JSON envelope");
        assert_eq!(after["token"], "fresh-licence-token", "{name}");
        assert_eq!(after["source"], "licences", "{name}");
        assert_eq!(after["licence_id"], "lic-conveyor", "{name}");
        assert_eq!(after["expires_at"], "2030-01-01T00:00:00Z", "{name}");
    }

    let calls = stub.calls();
    let active: Vec<&String> = calls
        .iter()
        .filter(|uri| uri.contains("/licenses/active"))
        .collect();
    assert_eq!(active.len(), 4, "{calls:?}");
    assert!(
        active.iter().all(|uri| uri.contains("app_key=conveyor")),
        "every new-service refresh reads the active conveyor licence: {calls:?}"
    );
    let tokens: Vec<&String> = calls
        .iter()
        .filter(|uri| uri.contains("/licenses/lic-conveyor/tokens"))
        .collect();
    assert_eq!(tokens.len(), 4, "{calls:?}");
    assert!(
        !calls.iter().any(|uri| uri.contains("/bundle-token")),
        "the new-service rows never mint through bundle-token: {calls:?}"
    );
}

/// @verify=UPSTREAM-REFRESH.P2.2 — raw BYO rows for the new services are skipped and stay
/// byte-identical, with no mint call.
#[tokio::test]
async fn raw_new_service_tokens_are_skipped_byte_identical() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    for (name, raw) in [
        ("tts.token", "raw-tts-token"),
        ("asr.token", "raw-asr-token"),
        ("vlm.token", "raw-vlm-token"),
        ("ocr.token", "raw-ocr-token"),
    ] {
        seed_secret(&db, tenant, name, raw).await;
    }

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert!(report.refreshed.is_empty(), "{report:?}");
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(report.skipped, NEW_SERVICE_SECRETS.to_vec(), "{report:?}");
    for (name, raw) in [
        ("tts.token", "raw-tts-token"),
        ("asr.token", "raw-asr-token"),
        ("vlm.token", "raw-vlm-token"),
        ("ocr.token", "raw-ocr-token"),
    ] {
        assert_eq!(
            open_secret(&db, tenant, name).await,
            Some(raw.as_bytes().to_vec()),
            "{name} is byte-identical"
        );
    }
    assert!(
        stub.calls().is_empty(),
        "a raw row is never sent to the minters: {:?}",
        stub.calls()
    );
}

/// @verify=UPSTREAM-REFRESH.P2.3 — a fresh 365-day envelope for the new services is kept
/// byte-identical and a near-expiry one (inside the six-hour window) is re-minted.
#[tokio::test]
async fn fresh_new_service_envelopes_are_kept_until_near_expiry() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let fresh = envelope_expiring_in(365 * 24, "365-day-token");
    for name in NEW_SERVICE_SECRETS {
        seed_secret(&db, tenant, name, &fresh).await;
    }

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.kept, NEW_SERVICE_SECRETS.to_vec(), "{report:?}");
    assert!(report.refreshed.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    for name in NEW_SERVICE_SECRETS {
        assert_eq!(
            open_secret(&db, tenant, name).await,
            Some(fresh.clone().into_bytes()),
            "{name} stays byte-identical while fresh"
        );
    }
    assert!(
        stub.calls().is_empty(),
        "a fresh active-licence row is not re-minted: {:?}",
        stub.calls()
    );

    // Inside the six-hour window the same rows ARE re-minted on the licence route.
    let near_tenant = a_tenant(&db).await;
    let near = envelope_expiring_in(5, "near-expiry-token");
    for name in NEW_SERVICE_SECRETS {
        seed_secret(&db, near_tenant, name, &near).await;
    }
    let near_report = refresh_minted_tokens(&db.runtime, clients, near_tenant).await;

    assert!(near_report.kept.is_empty(), "{near_report:?}");
    assert!(near_report.failed.is_empty(), "{near_report:?}");
    assert_eq!(near_report.refreshed.len(), 4, "{near_report:?}");
    for name in NEW_SERVICE_SECRETS {
        assert!(
            near_report
                .refreshed
                .iter()
                .any(|filled| filled.secret == name),
            "{name} is re-minted near expiry: {near_report:?}"
        );
        let after: Value = serde_json::from_slice(
            &open_secret(&db, near_tenant, name)
                .await
                .expect("the service_endpoint row"),
        )
        .expect("a JSON envelope");
        assert_eq!(after["token"], "fresh-licence-token", "{name}");
        assert_eq!(after["licence_id"], "lic-conveyor", "{name}");
    }
    let calls = stub.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|uri| uri.contains("/licenses/active"))
            .count(),
        4,
        "{calls:?}"
    );
    assert_eq!(
        calls
            .iter()
            .filter(|uri| uri.contains("/licenses/lic-conveyor/tokens"))
            .count(),
        4,
        "{calls:?}"
    );
}

/// @verify=TOKEN-CANONICAL.P2.1 — the refresh rotates only the canonical llm_medium.token row
/// The refresh rotates only the canonical llm_medium.token row from one bundle-token mint; a
/// stale legacy inference.token row is left untouched.
#[tokio::test]
async fn refresh_rotates_only_the_canonical_inference_row_from_one_mint() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    seed_secret(&db, tenant, "inference.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "llm_medium.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.refreshed.len(), 1, "{report:?}");
    assert_eq!(report.refreshed[0].secret, "llm_medium.token");
    assert_eq!(report.refreshed[0].secrets, vec!["llm_medium.token"]);
    assert!(report.skipped.is_empty(), "{report:?}");
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    let bytes = open_secret(&db, tenant, "llm_medium.token")
        .await
        .expect("the canonical row");
    let after: Value = serde_json::from_slice(&bytes).expect("a JSON envelope");
    assert_eq!(after["token"], "fresh-token");
    assert_eq!(after["source"], "licences");
    assert_eq!(after["expires_at"], "2030-01-01T00:00:00Z");
    assert_eq!(
        open_secret(&db, tenant, "inference.token").await,
        Some(minted_envelope().into_bytes()),
        "the dropped legacy alias is not refreshed"
    );
    let calls = stub.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|uri| uri.contains("/bundle-token") && uri.contains("app=inference-router"))
            .count(),
        1,
        "one mint refreshes the canonical inference row: {calls:?}"
    );
}

/// @verify=TOKEN-CANONICAL.P2.2 — the refresh rotates only the canonical decision_model.token row
/// The refresh rotates only the canonical decision_model.token row from one laya bundle-token
/// mint; a stale legacy laya.token row is left untouched.
#[tokio::test]
async fn refresh_rotates_only_the_canonical_decision_model_row_from_one_mint() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    seed_secret(&db, tenant, "laya.token", &minted_envelope()).await;
    seed_secret(&db, tenant, "decision_model.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.refreshed.len(), 1, "{report:?}");
    assert_eq!(report.refreshed[0].secret, "decision_model.token");
    assert_eq!(report.refreshed[0].secrets, vec!["decision_model.token"]);
    assert!(report.skipped.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    let after: Value = serde_json::from_slice(
        &open_secret(&db, tenant, "decision_model.token")
            .await
            .expect("the canonical row"),
    )
    .expect("a JSON envelope");
    assert_eq!(after["token"], "fresh-token");
    assert_eq!(after["source"], "licences");
    assert_eq!(
        open_secret(&db, tenant, "laya.token").await,
        Some(minted_envelope().into_bytes()),
        "the dropped legacy alias is not refreshed"
    );
    let calls = stub.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|uri| uri.contains("/bundle-token") && uri.contains("app=laya"))
            .count(),
        1,
        "one mint refreshes the canonical decision_model row: {calls:?}"
    );
}

/// @verify=TOKEN-CANONICAL.P2.3 — a raw canonical row is never overwritten; the legacy alias is left alone
/// A raw canonical BYO row is never overwritten and the stale minted legacy alias is left alone;
/// the raw row is reported skipped and stays byte-identical.
#[tokio::test]
async fn refresh_skips_a_raw_canonical_token_and_leaves_the_legacy_alias_alone() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    let raw_canonical = "tenant-byo-llm-medium";
    seed_secret(&db, tenant, "llm_medium.token", raw_canonical).await;
    seed_secret(&db, tenant, "inference.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert!(report.refreshed.is_empty(), "{report:?}");
    assert_eq!(report.skipped, vec!["llm_medium.token"], "{report:?}");
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(
        open_secret(&db, tenant, "llm_medium.token").await,
        Some(raw_canonical.as_bytes().to_vec()),
        "a raw canonical BYO row is byte-identical"
    );
    assert_eq!(
        open_secret(&db, tenant, "inference.token").await,
        Some(minted_envelope().into_bytes()),
        "the dropped legacy alias is left alone"
    );
    let calls = stub.calls();
    assert!(
        calls.is_empty(),
        "a raw canonical row is never minted and the legacy alias is never refreshed: {calls:?}"
    );
}

/// @verify=TOKEN-CANONICAL.P2.4 — a minted canonical row refreshes; the dropped legacy alias is never created
/// A minted canonical row refreshes to the fresh envelope and the dropped legacy alias is never
/// created.
#[tokio::test]
async fn refresh_never_creates_a_legacy_alias_for_a_minted_canonical_row() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    seed_secret(&db, tenant, "llm_medium.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert_eq!(report.refreshed.len(), 1, "{report:?}");
    assert_eq!(report.refreshed[0].secrets, vec!["llm_medium.token"]);
    assert!(report.failed.is_empty(), "{report:?}");
    let canonical = open_secret(&db, tenant, "llm_medium.token")
        .await
        .expect("the canonical row");
    let after: Value = serde_json::from_slice(&canonical).expect("a JSON envelope");
    assert_eq!(after["token"], "fresh-token");
    assert_eq!(after["source"], "licences");
    assert_eq!(after["expires_at"], "2030-01-01T00:00:00Z");
    assert!(
        open_secret(&db, tenant, "inference.token").await.is_none(),
        "the dropped legacy alias is never created"
    );
    let calls = stub.calls();
    assert_eq!(
        calls
            .iter()
            .filter(|uri| uri.contains("/bundle-token") && uri.contains("app=inference-router"))
            .count(),
        1,
        "one mint refreshes the canonical row: {calls:?}"
    );
}

/// The canonical-only refresh: legacy alias rows alone are neither refreshed nor promoted to the
/// canonical names, and no mint is attempted.
#[tokio::test]
async fn legacy_alias_only_rows_are_neither_refreshed_nor_promoted() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db).await;
    for name in ["inference.token", "llm.token", "laya.token"] {
        seed_secret(&db, tenant, name, &minted_envelope()).await;
    }

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");
    let clients = MintClients {
        bundle_minter: Some(&client),
        session_client: Some(&client),
        ..Default::default()
    };

    let report = refresh_minted_tokens(&db.runtime, clients, tenant).await;

    assert!(report.refreshed.is_empty(), "{report:?}");
    assert!(report.skipped.is_empty(), "{report:?}");
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");
    for name in ["llm_medium.token", "decision_model.token"] {
        assert!(
            open_secret(&db, tenant, name).await.is_none(),
            "a legacy alias alone never creates the canonical {name}"
        );
    }
    for name in ["inference.token", "llm.token", "laya.token"] {
        assert_eq!(
            open_secret(&db, tenant, name).await,
            Some(minted_envelope().into_bytes()),
            "the dropped legacy alias {name} is not refreshed"
        );
    }
    let calls = stub.calls();
    assert!(
        calls.is_empty(),
        "legacy alias rows never reach the minters: {calls:?}"
    );
}
