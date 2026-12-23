//! #3491 — gap unit wave2-closures (P4 / #3394 token-canonical): the canonical-only
//! upstream-token contract.
//!
//! #3334 superseded the legacy-alias clause; this dedicated test asserts the surviving
//! canonical-only contract. Migration 0267 dropped the legacy alias rows (`inference.token`,
//! `llm.token`, `laya.token`), so `fill` and `refresh_minted_tokens` manage and refresh only
//! the canonical `<service>.token` rows and never create or refresh a legacy alias.
//!
//! The KEK is the harness's test key; the stub licences service is a literal-loopback HTTP
//! server, which `is_secure_service_url` accepts for the OAuth token URL.

use crate::common;

use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use conveyor_auth::LicenceSyncClient;
use conveyor_domain::TenantId;
use conveyor_server::admin::upstream_tokens::{
    DECISION_MODEL_TOKEN_SECRET, LLM_MEDIUM_TOKEN_SECRET, MintClients, TokenSource,
    UpstreamService, fill, refresh_minted_tokens,
};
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

/// Seed a fresh tenant and return its id with the slug `fill` addresses it by.
async fn a_tenant(db: &common::TestDb) -> (TenantId, String) {
    let slug = format!("tokens-{}", Uuid::now_v7().simple());
    let id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, $2) RETURNING id")
            .bind(&slug)
            .bind("Token canonical test")
            .fetch_one(&db.super_pool)
            .await
            .expect("seed a tenant");
    (TenantId::from_uuid(id).expect("non-nil"), slug)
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

async fn secret_names(db: &common::TestDb, tenant: TenantId) -> Vec<String> {
    sqlx::query_scalar("SELECT name FROM secret WHERE tenant_id = $1 ORDER BY name")
        .bind(tenant.as_uuid())
        .fetch_all(&db.super_pool)
        .await
        .expect("list the tenant's secrets")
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

/// @verify=TOKEN-CANONICAL.P1.1 — each upstream service manages only its declared canonical
/// `<service>.token` row; the legacy aliases dropped by migration 0267 are never managed.
///
/// #3334 superseded the legacy-alias clause; this dedicated test asserts the surviving
/// canonical-only contract.
#[tokio::test]
async fn token_canonical_p1_1_services_manage_only_canonical_secret_rows() {
    assert_eq!(
        UpstreamService::Inference.managed_secrets(),
        &[LLM_MEDIUM_TOKEN_SECRET][..]
    );
    assert_eq!(
        UpstreamService::Laya.managed_secrets(),
        &[DECISION_MODEL_TOKEN_SECRET][..]
    );
    assert_eq!(LLM_MEDIUM_TOKEN_SECRET, "llm_medium.token");
    assert_eq!(DECISION_MODEL_TOKEN_SECRET, "decision_model.token");
    assert_eq!(UpstreamService::Inference.secret(), LLM_MEDIUM_TOKEN_SECRET);
    assert_eq!(UpstreamService::Laya.secret(), DECISION_MODEL_TOKEN_SECRET);

    for service in UpstreamService::ALL {
        assert_eq!(
            service.managed_secrets(),
            &[service.secret()][..],
            "{service:?} manages exactly its one declared canonical row"
        );
        assert_eq!(service.managed_secrets().len(), 1, "{service:?}");
    }

    for legacy in ["inference.token", "llm.token", "laya.token"] {
        for service in UpstreamService::ALL {
            assert!(
                !service.managed_secrets().contains(&legacy),
                "{service:?} must not manage the dropped legacy alias {legacy}"
            );
        }
    }
}

/// @verify=TOKEN-CANONICAL.P1.2 — `fill` mints the canonical `llm_medium.token` row for
/// Inference through one inference-router bundle-token mint, creates no legacy alias row, and
/// never reports the token value.
///
/// #3334 superseded the legacy-alias clause; this dedicated test asserts the surviving
/// canonical-only contract.
#[tokio::test]
async fn token_canonical_p1_2_inference_fill_writes_only_the_canonical_row() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, slug) = a_tenant(&db).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");

    let filled = fill(
        &db.super_pool,
        MintClients {
            bundle_minter: Some(&client),
            session_client: Some(&client),
            ..Default::default()
        },
        &slug,
        UpstreamService::Inference,
        TokenSource::Mint,
    )
    .await
    .expect("mint the canonical inference row");

    assert_eq!(filled.secret, "llm_medium.token");
    assert_eq!(filled.secrets, vec!["llm_medium.token"]);
    assert_eq!(filled.source, "licences");

    let bytes = open_secret(&db, tenant, "llm_medium.token")
        .await
        .expect("the canonical row");
    let envelope: Value = serde_json::from_slice(&bytes).expect("a JSON envelope");
    assert_eq!(envelope["token"], "fresh-token");
    assert_eq!(envelope["source"], "licences");
    assert_eq!(envelope["expires_at"], "2030-01-01T00:00:00Z");

    assert_eq!(
        secret_names(&db, tenant).await,
        vec!["llm_medium.token".to_owned()],
        "the fill creates no legacy alias row"
    );

    let calls = stub.calls();
    let mints: Vec<&String> = calls
        .iter()
        .filter(|uri| uri.contains("/bundle-token"))
        .collect();
    assert_eq!(mints.len(), 1, "{calls:?}");
    assert!(
        mints[0].contains("app=inference-router"),
        "one inference-router mint fills the canonical row: {calls:?}"
    );

    let report = format!("{filled:?}");
    assert!(!report.contains("fresh-token"), "{report}");
}

/// @verify=TOKEN-CANONICAL.P2.1 — the refresh rotates only the canonical `llm_medium.token`
/// row from one inference-router bundle-token mint; a stale legacy `inference.token` row is
/// left unchanged.
///
/// #3334 superseded the legacy-alias clause; this dedicated test asserts the surviving
/// canonical-only contract.
#[tokio::test]
async fn token_canonical_p2_1_refresh_rotates_only_canonical_inference_row() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _slug) = a_tenant(&db).await;
    let legacy_old = minted_envelope();
    seed_secret(&db, tenant, "inference.token", &legacy_old).await;
    seed_secret(&db, tenant, "llm_medium.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");

    let report = refresh_minted_tokens(
        &db.runtime,
        MintClients {
            bundle_minter: Some(&client),
            session_client: Some(&client),
            ..Default::default()
        },
        tenant,
    )
    .await;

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
        Some(legacy_old.into_bytes()),
        "the stale legacy inference.token row is not refreshed"
    );

    let calls = stub.calls();
    let mints: Vec<&String> = calls
        .iter()
        .filter(|uri| uri.contains("/bundle-token"))
        .collect();
    assert_eq!(mints.len(), 1, "{calls:?}");
    assert!(
        mints[0].contains("app=inference-router"),
        "one inference-router mint refreshes the canonical row: {calls:?}"
    );
}

/// @verify=TOKEN-CANONICAL.P2.2 — the refresh rotates only the canonical `decision_model.token`
/// row from one laya bundle-token mint; a stale legacy `laya.token` row is left unchanged.
///
/// #3334 superseded the legacy-alias clause; this dedicated test asserts the surviving
/// canonical-only contract.
#[tokio::test]
async fn token_canonical_p2_2_refresh_rotates_only_canonical_decision_model_row() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _slug) = a_tenant(&db).await;
    let legacy_old = minted_envelope();
    seed_secret(&db, tenant, "laya.token", &legacy_old).await;
    seed_secret(&db, tenant, "decision_model.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");

    let report = refresh_minted_tokens(
        &db.runtime,
        MintClients {
            bundle_minter: Some(&client),
            session_client: Some(&client),
            ..Default::default()
        },
        tenant,
    )
    .await;

    assert_eq!(report.refreshed.len(), 1, "{report:?}");
    assert_eq!(report.refreshed[0].secret, "decision_model.token");
    assert_eq!(report.refreshed[0].secrets, vec!["decision_model.token"]);
    assert!(report.skipped.is_empty(), "{report:?}");
    assert!(report.kept.is_empty(), "{report:?}");
    assert!(report.failed.is_empty(), "{report:?}");

    let bytes = open_secret(&db, tenant, "decision_model.token")
        .await
        .expect("the canonical row");
    let after: Value = serde_json::from_slice(&bytes).expect("a JSON envelope");
    assert_eq!(after["token"], "fresh-token");
    assert_eq!(after["source"], "licences");
    assert_eq!(after["expires_at"], "2030-01-01T00:00:00Z");
    assert_eq!(
        open_secret(&db, tenant, "laya.token").await,
        Some(legacy_old.into_bytes()),
        "the stale legacy laya.token row is not refreshed"
    );

    let calls = stub.calls();
    let mints: Vec<&String> = calls
        .iter()
        .filter(|uri| uri.contains("/bundle-token"))
        .collect();
    assert_eq!(mints.len(), 1, "{calls:?}");
    assert!(
        mints[0].contains("app=laya"),
        "one laya mint refreshes the canonical row: {calls:?}"
    );
}

/// @verify=TOKEN-CANONICAL.P2.3 — a raw canonical `llm_medium.token` row is skipped
/// byte-identical with zero mint calls, and a stale legacy `inference.token` row is untouched.
///
/// #3334 superseded the legacy-alias clause; this dedicated test asserts the surviving
/// canonical-only contract.
#[tokio::test]
async fn token_canonical_p2_3_raw_canonical_is_skipped_and_legacy_alias_untouched() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _slug) = a_tenant(&db).await;
    let raw_canonical = "tenant-byo-llm-medium";
    seed_secret(&db, tenant, "llm_medium.token", raw_canonical).await;
    let legacy_old = minted_envelope();
    seed_secret(&db, tenant, "inference.token", &legacy_old).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");

    let report = refresh_minted_tokens(
        &db.runtime,
        MintClients {
            bundle_minter: Some(&client),
            session_client: Some(&client),
            ..Default::default()
        },
        tenant,
    )
    .await;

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
        Some(legacy_old.into_bytes()),
        "the stale legacy inference.token row is not refreshed"
    );
    let calls = stub.calls();
    assert!(
        calls.is_empty(),
        "a raw canonical row is never minted and the legacy alias is never refreshed: {calls:?}"
    );
}

/// @verify=TOKEN-CANONICAL.P2.4 — refreshing a minted canonical `llm_medium.token` row rotates
/// it from one inference-router mint and never creates the dropped legacy `inference.token` row.
///
/// #3334 superseded the legacy-alias clause; this dedicated test asserts the surviving
/// canonical-only contract.
#[tokio::test]
async fn token_canonical_p2_4_refresh_never_creates_legacy_inference_alias() {
    set_kek();
    let db = common::TestDb::fresh().await;
    let (tenant, _slug) = a_tenant(&db).await;
    seed_secret(&db, tenant, "llm_medium.token", &minted_envelope()).await;

    let stub = Stub::start(false).await;
    let client = LicenceSyncClient::new(&stub.base).expect("the licences client");

    let report = refresh_minted_tokens(
        &db.runtime,
        MintClients {
            bundle_minter: Some(&client),
            session_client: Some(&client),
            ..Default::default()
        },
        tenant,
    )
    .await;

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
    assert!(
        open_secret(&db, tenant, "inference.token").await.is_none(),
        "the dropped legacy inference.token row is never created"
    );

    let calls = stub.calls();
    let mints: Vec<&String> = calls
        .iter()
        .filter(|uri| uri.contains("/bundle-token"))
        .collect();
    assert_eq!(mints.len(), 1, "{calls:?}");
    assert!(
        mints[0].contains("app=inference-router"),
        "one inference-router mint refreshes the canonical row: {calls:?}"
    );
}
